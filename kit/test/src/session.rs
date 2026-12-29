//! A plugin put through what a host once asked of one, call by call:
//! the scripts in `kit/test/hosts`, each a `kit::Record`
//! (`docs/decisions/0029-what-a-host-asks-of-a-plugin.md`).
//!
//! What is asked is the script's. What a person would mind is held to
//! here, whatever the script:
//!
//! - Before every save a setting is moved in the editor, and the save
//!   has it, sound or no sound.
//! - What was saved is what a project opened again has.
//! - Each time the sound begins again it is, to the bit, that of
//!   another of the same settings that was never asked anything else.
//!   A plugin that left something behind, or lost it, is not.
//! - It is so though the host's own thread comes round half way, and
//!   what the plugin's side was waiting to do there is done.

use crate::checks::{Direct, notes};
use crate::signals;
use kit::{Call, Called, Event, Plugin, Record, Spec, state};
use std::time::Duration;

/// What each script is called, and the script.
pub const SCRIPTS: &[(&str, &str)] = &[
    ("export", include_str!("../hosts/export.txt")),
    ("no sound", include_str!("../hosts/no-sound.txt")),
    ("changes", include_str!("../hosts/changes.txt")),
    ("cubase", include_str!("../hosts/cubase.txt")),
];

// The most blocks of one run that are played: a host played thousands.
const MOST: usize = 12;

// How long a plugin's side has to ask for the host's own thread.
const ASKS: Duration = Duration::from_millis(30);

// A plugin run as a host runs it, in one format or the other.
trait Driven: Direct {
    // Whether stopping it and starting it again is a fresh start.
    const FORGETS_WHEN_STOPPED: bool;
    const FORMAT: &'static str;
    fn made<P: Plugin>() -> Self;
    fn ask(&mut self, called: &Called);
    fn save(&self) -> Vec<u8>;
    fn open(&self, bytes: &[u8], shown: bool) -> bool;
    // Moved in the editor, and what a host does with that.
    fn edit(&self, id: u32, norm: f64);
    fn pass_on(&mut self, id: u32, norm: f64);
}

impl Driven for kit_vst3::testing::Host {
    const FORGETS_WHEN_STOPPED: bool = true;
    const FORMAT: &'static str = "VST3";
    fn made<P: Plugin>() -> Self {
        Self::made::<P>()
    }
    fn ask(&mut self, called: &Called) {
        self.ask(called);
    }
    fn save(&self) -> Vec<u8> {
        self.save()
    }
    fn open(&self, bytes: &[u8], shown: bool) -> bool {
        self.restore_half(bytes, shown)
    }
    fn edit(&self, id: u32, norm: f64) {
        self.edit_unanswered(id, norm);
    }
    fn pass_on(&mut self, id: u32, norm: f64) {
        self.set(id, norm);
    }
}

impl Driven for kit_clap::testing::Host {
    const FORGETS_WHEN_STOPPED: bool = false;
    const FORMAT: &'static str = "CLAP";
    fn made<P: Plugin>() -> Self {
        Self::made::<P>()
    }
    fn ask(&mut self, called: &Called) {
        self.ask(called);
    }
    fn save(&self) -> Vec<u8> {
        self.save()
    }
    // There is one of it, and it is told once.
    fn open(&self, bytes: &[u8], shown: bool) -> bool {
        shown || self.restore(bytes)
    }
    fn edit(&self, id: u32, norm: f64) {
        self.edit(id, norm);
    }
    // Its editor has told it already.
    fn pass_on(&mut self, _: u32, _: f64) {}
}

// A host's audio thread is not the one that made the plugin, and the
// two take turns here.
struct Across<T>(T);
unsafe impl<T> Send for Across<T> {}

impl<T> Across<T> {
    // By a call, so that a thread is handed all of it.
    fn here(self) -> T {
        self.0
    }
}

// What is played to it all along: one sound, and notes where it takes
// them, each at the sample it falls on.
struct Tune {
    sung: Vec<f32>,
    notes: Vec<Event>,
    wide: [usize; 2],
}

// As loud as a mix is, so that what works harder on a loud sound does.
fn loud(mut sung: Vec<f32>) -> Vec<f32> {
    let peak = sung.iter().fold(1e-9f32, |peak, x| peak.max(x.abs()));
    sung.iter_mut().for_each(|x| *x *= 0.9 / peak);
    sung
}

impl Tune {
    fn of<P: Plugin>() -> Self {
        const RATE: f32 = 48_000.0;
        Self {
            sung: loud(signals::sung(RATE)),
            notes: notes::<P>(RATE),
            wide: [P::INFO.audio_in, P::INFO.audio_out].map(|n| n as usize),
        }
    }

    // The block of `n` from `at`, round again at the end.
    fn play(&self, to: &mut impl Direct, at: usize, n: usize) {
        let long = self.sung.len();
        for ch in 0..self.wide[0] {
            for (i, x) in to.input(ch)[..n].iter_mut().enumerate() {
                *x = self.sung[(at + i) % long];
            }
        }
        for e in &self.notes {
            let offset = (e.offset as usize + long - at % long) % long;
            if offset < n {
                let offset = offset as u32;
                to.send(Event { offset, ..*e });
            }
        }
        to.block(n);
    }
}

/// Puts plugin `P` through every script, in each format: at its
/// defaults, or from `project` where what it saved is there.
pub fn run<P: Plugin>(project: Option<&[u8]>) {
    for (name, script) in SCRIPTS {
        let record = Record::read(script).unwrap_or_else(|| panic!("{name} is no script"));
        run_one::<P>(name, &record, project);
    }
}

/// The same with a script of one's own.
pub fn run_one<P: Plugin>(name: &str, record: &Record, project: Option<&[u8]>) {
    through::<P, kit_vst3::testing::Host>(name, record, project);
    through::<P, kit_clap::testing::Host>(name, record, project);
}

// One instance, and the one it is held against.
struct Life<D> {
    host: D,
    twin: Option<D>,
    set_up: Option<Called>,
    // Whether it has just begun again.
    fresh: bool,
}

fn made<P: Plugin, D: Driven>() -> Life<D> {
    Life {
        host: D::made::<P>(),
        twin: None,
        set_up: None,
        fresh: false,
    }
}

fn through<P: Plugin, D: Driven>(name: &str, record: &Record, project: Option<&[u8]>) {
    let spec = Spec::of::<P>();
    let read = |bytes: &[u8]| {
        let loaded = state::load(&spec, P::adopt, bytes);
        loaded.expect("what it saved is its own").values
    };
    let tune = Tune::of::<P>();
    let mut kept: Option<Vec<u8>> = project.map(<[u8]>::to_vec);
    let mut life: Option<Life<D>> = None;
    let (mut at, mut saves) = (0, 0);
    for (nth, called) in record.calls.iter().enumerate() {
        let when = format!(
            "{}, {name}, call {} ({})",
            D::FORMAT,
            nth + 1,
            called.call.word()
        );
        if called.call == Call::End && !called.shown {
            life = None;
            continue;
        }
        let here = life.get_or_insert_with(made::<P, D>);
        match called.call {
            Call::Save => {
                let (id, norm) = another::<P>(&spec, &read(&here.host.save()), saves);
                saves += 1;
                here.host.edit(id, norm);
                let bytes = here.host.save();
                let index = spec.index_of(id).expect("a setting");
                let is = read(&bytes)[index];
                assert!(
                    (is - norm).abs() < 1e-9,
                    "{when}: {} was moved to {norm} and saved as {is}",
                    spec.params[index].key
                );
                here.host.pass_on(id, norm);
                here.twin = None;
                kept = Some(bytes);
            }
            Call::Load | Call::LoadShown => {
                let Some(bytes) = &kept else { continue };
                assert!(here.host.open(bytes, called.shown), "{when}: refused");
                if !called.shown {
                    assert_eq!(read(&here.host.save()), read(bytes), "{when}");
                    here.twin = None;
                }
            }
            Call::Blocks => {
                if std::mem::take(&mut here.fresh) {
                    here.twin = Some(twin::<P, D>(here));
                }
                let has_side = P::side().is_some();
                at = play(here, called, &tune, at, has_side, &when);
            }
            call => {
                here.host.ask(called);
                if call == Call::Setup {
                    here.set_up = Some(called.clone());
                }
                let again = match call {
                    Call::Setup | Call::Reset => true,
                    Call::Active => called.numbers[0] != 0.0,
                    Call::Processing => D::FORGETS_WHEN_STOPPED && called.numbers[0] != 0.0,
                    _ => false,
                };
                if again {
                    (here.fresh, here.twin) = (true, None);
                }
            }
        }
    }
}

// Another setting each time, and somewhere it is not.
fn another<P: Plugin>(spec: &Spec, now: &[f64], nth: usize) -> (u32, f64) {
    let own = match P::PARAMS.len() {
        0 => spec.params.len(),
        own => own,
    };
    // By a step that shares nothing with most counts of them.
    let index = nth * 7 % own;
    let p = &spec.params[index];
    let places = [0.23, 0.71, 0.0, 1.0].map(|norm| p.normalized(p.plain(norm)));
    let far = |norm: &f64| (norm - now[index]).abs() > 0.05;
    let norm = places.into_iter().find(far).expect("somewhere else");
    (p.id, norm)
}

// One that has the same settings and was only ever set up once.
fn twin<P: Plugin, D: Driven>(life: &Life<D>) -> D {
    let bytes = life.host.save();
    let mut twin = D::made::<P>();
    for shown in [false, true] {
        assert!(twin.open(&bytes, shown), "another opens with what it saved");
    }
    let one = |call| Called {
        nth: 0,
        shown: false,
        call,
        at: 0,
        took: None,
        thread: 0,
        numbers: [1.0, 0.0, 0.0, 0.0],
    };
    if let Some(set_up) = &life.set_up {
        twin.ask(set_up);
    }
    twin.ask(&one(Call::Active));
    twin.ask(&one(Call::Processing));
    twin
}

// Plays a run, from `at` in the tune, and says where it got to. The
// host's own thread comes round half way where a side may want it, and
// only for the one: the other is as if nothing had been waiting.
fn play<D: Driven>(
    life: &mut Life<D>,
    called: &Called,
    tune: &Tune,
    at: usize,
    has_side: bool,
    when: &str,
) -> usize {
    let [count, least, most, _] = called.numbers.map(|n| n as usize);
    let set_up = life.set_up.as_ref();
    let promised = set_up.map_or(1, |set_up| set_up.numbers[1] as usize);
    let sizes = [most, least].map(|n| n.clamp(1, promised.max(1)));
    let count = count.min(MOST);
    let sizes = sizes.into_iter().cycle().take(count).enumerate();
    let half = count / 2;
    let at = stretch(life, sizes.clone().take(half), tune, at, when);
    if has_side {
        std::thread::sleep(ASKS);
        life.host.save();
    }
    stretch(life, sizes.skip(half), tune, at, when)
}

fn stretch<D: Driven>(
    life: &mut Life<D>,
    sizes: impl Iterator<Item = (usize, usize)> + Send,
    tune: &Tune,
    at: usize,
    when: &str,
) -> usize {
    let both = Across((&mut life.host, life.twin.as_mut()));
    let run = move || {
        let (host, mut twin) = both.here();
        let mut at = at;
        for (nth, n) in sizes {
            tune.play(host, at, n);
            if let Some(twin) = &mut twin {
                tune.play(*twin, at, n);
            }
            at += n;
            for ch in 0..tune.wide[1] {
                let which = format!("{when}, block {}, channel {ch}", nth + 1);
                let out = &host.output(ch)[..n];
                assert!(out.iter().all(|x| x.is_finite()), "{which}: no number");
                let Some(twin) = &twin else { continue };
                let pairs = out.iter().zip(&twin.output(ch)[..n]);
                let off = pairs
                    .into_iter()
                    .position(|(a, b)| a.to_bits() != b.to_bits());
                assert_eq!(
                    off, None,
                    "{which}: not what another with the same settings plays"
                );
            }
        }
        at
    };
    std::thread::scope(|s| {
        let done = s.spawn(run).join();
        done.unwrap_or_else(|why| std::panic::resume_unwind(why))
    })
}
