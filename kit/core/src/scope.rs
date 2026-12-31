//! The sound itself, for the editor to draw: the last couple of
//! thousand samples that came in and that went out, each mixed to one
//! channel. The audio thread writes and never waits; whoever draws
//! reads whenever it likes. A read may straddle a write by a sample or
//! two, which a picture does not show.

use crate::beside::Beside;
use crate::calls::Calls;
use crate::look::Looks;
use crate::past::Past;
use crate::send::Sends;
use crate::side::Reach;
use crate::song::Song;
use crate::unheard::Unheard;
use crate::{EqSet, Learn, Links, Param, Spec};
use kit_dsp::Tap;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Told that the plugin's side says it is later or earlier than it was
/// (`Scope::on_later`).
pub type OnLater = Arc<dyn Fn(&Scope) + Send + Sync>;

/// How many samples are kept each way: enough for a wave on the glass
/// and for a spectrum of a thousand bins.
pub const SCOPE: usize = 2048;
/// How far back what went out is kept, its mean and its sides, for
/// what is worked out from more than a glance: how much of each
/// pitch is on the sides needs a third of a second to tell low notes
/// apart.
pub const LONG: usize = 16_384;

/// How many samples are read for the picture of what goes into an
/// equaliser and what comes out, at `rate`: about a third of a second,
/// which tells bass notes apart, as a power of two.
pub fn long_for(rate: f32) -> usize {
    let more = (rate.max(1.0) / 48_000.0).log2().round() as i32;
    match more.clamp(-2, 2) {
        more @ 0.. => LONG << more,
        less => LONG >> -less,
    }
}

// How many lengths `Around` is made in: `LONG`, twice it and four
// times.
const LENGTHS: usize = 3;

/// The sound either side of one of a plugin's equalisers: what went in
/// and what came out, a left and a right of each. Kept only for a
/// plugin that has the kit's equaliser, and made when the rate is
/// first known, as long as `long_for` says.
pub struct Around(Rings<4>);

impl Around {
    fn new(long: usize) -> Self {
        Self(Rings::new(long))
    }

    /// From the audio thread: the sample that is `at` in the count of
    /// all there have been. Never allocates, locks or waits.
    #[inline]
    pub(crate) fn write(&self, at: u64, before: (f32, f32), after: (f32, f32)) {
        self.0.write(at, [before.0, before.1, after.0, after.1]);
    }
}

// The last of a few sounds, the same moment of each in the same place.
pub(crate) struct Rings<const N: usize>([Box<[AtomicU32]>; N]);

impl<const N: usize> Rings<N> {
    fn new(long: usize) -> Self {
        let ring = || (0..long).map(|_| AtomicU32::new(0)).collect();
        Self(std::array::from_fn(|_| ring()))
    }

    // From the audio thread, as `Around::write`.
    #[inline]
    pub(crate) fn write(&self, at: u64, now: [f32; N]) {
        for (ring, x) in self.0.iter().zip(now) {
            // A power of two long, so this is the remainder.
            let slot = at as usize & (ring.len() - 1);
            ring[slot].store(x.to_bits(), Ordering::Relaxed);
        }
    }

    fn latest<'a>(&self, end: u64, n: usize, into: impl IntoIterator<Item = &'a mut Vec<f32>>) {
        for (ring, into) in self.0.iter().zip(into) {
            read(ring, end, n.min(ring.len()).min(end as usize), into);
        }
    }
}

// How long a hold on a control is believed with no word of its end.
const HELD_SECONDS: f32 = 10.0;
// How long the editor's wish to hear one band alone is believed with
// no word of it since.
const HEAR_SECONDS: f32 = 3.0;
// How far back the measure of how alike the two sides are looks, and
// under what there is nothing to compare: 100 dB down. Both as
// `kit_dsp::Correlation` has them.
const ALIKE_SECONDS: f64 = 0.3;
const ALIKE_FLOOR: f64 = 1e-10;
/// The furthest the sound is said to lean, in dB: by then the other
/// side is as good as silent.
pub const MOST_LEANS: f32 = 60.0;

// A band that has said nothing of what it hears.
const UNHEARD: f32 = f32::NEG_INFINITY;

/// The two the picture of an equaliser's sound can be told as, in place
/// of one for both: the middle and the sides, or the left and the right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pair {
    Sides,
    Ears,
}

pub struct Scope {
    /// Which controller moves which setting. It is here because this
    /// is the one thing the audio thread and the editor both hold in
    /// every format: see `kit-vst3`'s `connect`.
    pub learn: Learn,
    /// Which settings are linked to other instances' (`link`).
    pub links: Links,
    /// What this instance sends to others and takes from them (`send`).
    pub sends: Sends,
    /// Its being looked at by another (`look`).
    pub looks: Looks,
    /// What one page of the editor leaves for the next.
    pub steps: Steps,
    /// What every meter was while no editor was open.
    pub past: Past,
    /// What has been changed and the sound has not been told of yet.
    pub unheard: Unheard,
    /// What the host has asked of it, in the order it asked.
    pub calls: Calls,
    /// Where the host's song is, for an editor that shows it.
    pub song: Song,
    // The way to the plugin's own side off the audio thread, for a
    // plugin that has one: here for the reason `learn` is.
    side: OnceLock<Reach>,
    // The loudest each level has been since an editor last read it, as
    // bits, and nought for none: see `level`.
    levels: OnceLock<Box<[AtomicU64]>>,
    input: Box<[AtomicU32]>,
    output: Box<[AtomicU32]>,
    /// Half the left going out less half the right: with `output`,
    /// which is their mean, it is both sides of what is heard.
    apart: Box<[AtomicU32]>,
    /// For a plugin with a sidechain: the one sound it follows, as it
    /// says (`Block::follow`), and whether it has said anything.
    followed: Box<[AtomicU32]>,
    follows: AtomicU32,
    /// Which of the kit's equalisers the plugin has, and what goes
    /// either side of each, once for every length that has been
    /// wanted: a host may change its rate, and the audio thread is
    /// then never handed one that is too short or being made.
    equalised: OnceLock<[bool; 3]>,
    around: [[OnceLock<Around>; LENGTHS]; 3],
    /// For a plugin that is one equaliser and has a sidechain: the left
    /// and the right of that, as it comes, for a sound to be held
    /// against another at every pitch.
    keyed: OnceLock<bool>,
    key: [OnceLock<Rings<2>>; LENGTHS],
    /// Which of the two either side of what the plugin does the editor
    /// has open: `watch_eq`.
    watched: AtomicU32,
    /// Whose sound the editor has beside its own in an equaliser's
    /// picture. A way of looking and no setting, that a project keeps.
    pub beside: Beside,
    // Whether its lowest notes are read from longer: `look_finely`.
    finely: AtomicBool,
    // How the sound that comes out of an equaliser is parted: `part_sound`.
    halves: AtomicU32,
    // Whether every way of the main one is told as two: `match_halves`.
    matching: AtomicBool,
    // The band whose level the editor shows, as `watch_level` has it, and
    // the loudest it has said it hears since that was last looked at, as
    // bits, and `UNHEARD` for nothing.
    levelled: AtomicU32,
    band_level: AtomicU32,
    // And where its threshold is, for one that finds its own.
    band_found: AtomicU32,
    // How loud what came in and what goes out are, as Match has them.
    came_as: AtomicU32,
    goes_as: AtomicU32,
    written: AtomicU64,
    rate: AtomicU32,
    // For a plugin whose latency follows its settings
    // (`Plugin::latency_key`): the key the settings ask for now, the
    // key last prepared, the last one the host was asked to restart
    // for, and how many controls the editor has hold of.
    wanted: AtomicU32,
    settled: AtomicU64,
    asked: AtomicU64,
    // How late the plugin's side has said it is (`Hand::later`), and
    // how whoever can ask the host is told that it has.
    later: AtomicU32,
    on_later: Mutex<Option<OnLater>>,
    held: AtomicU32,
    // How much sound had gone by when a control was last taken hold of.
    held_since: AtomicU64,
    // What the editor has asked to hear alone, nought for nothing,
    // and how much sound had gone by when it last said so.
    hears: AtomicU32,
    hears_since: AtomicU64,
    // How alike the left and the right going out are: the sum of the
    // one times the other, and of each squared, over the last third
    // of a second. Doubles, as bits: each sample adds very little to
    // them (`docs/quality.md`, "Doubles"). `compared` is whether
    // anything has been summed yet.
    both: AtomicU64,
    left: AtomicU64,
    right: AtomicU64,
    compared: AtomicU32,
    // How many samples going out have ever clipped (`level::clips`),
    // each side's counted.
    clipped: AtomicU64,
    // And how many coming in.
    clipped_in: AtomicU64,
    // How loud what comes in and what goes out are on average: the mean
    // square of all their channels over the same third of a second.
    means: [AtomicU64; 2],
    /// The middle and the sides as they go into the guard for bass on
    /// the sides, from a plugin that has one (`Block::guarded`).
    pub guarded: Arc<Tap>,
    // Where the bands the two sides are told apart in part, in hertz as
    // bits, nought for where the kit has them: `part`.
    borders: [AtomicU32; 4],
    // How far back `alike` and `leans` look, in seconds as bits, where
    // an editor says; nought for as they come.
    looks_back: AtomicU32,
}

/// What the editor's page would have the next one know: the steps it
/// can undo, and the two sets of settings it compares. It is the
/// page's own to read and write, as text, and is kept here because
/// this is what an instance and its editors share. What the page keeps
/// for the next one lasts as long as the instance does; beside it the
/// page says, shorter, what a project saves (`state::save`), and that
/// is what the first page of an instance opened from one is given.
#[derive(Default)]
pub struct Steps(Mutex<Told>);

#[derive(Default)]
struct Told {
    kept: Option<String>,
    saved: Option<String>,
}

/// The most of it that is kept, in bytes: more is not taken, and what
/// was there stands.
pub const MOST_STEPS: usize = 1 << 20;

/// The most of it that a project saves: with more, it saves none.
pub const MOST_SAVED: usize = 1 << 17;

impl Steps {
    /// What the next page is to be given, and what a project is to
    /// save: nothing where nothing was done.
    pub fn keep(&self, said: String, saved: Option<String>) {
        if said.len() <= MOST_STEPS
            && let Ok(mut told) = self.0.lock()
        {
            told.kept = Some(said);
            told.saved = saved.filter(|saved| saved.len() <= MOST_SAVED);
        }
    }

    pub fn kept(&self) -> Option<String> {
        let told = self.0.lock().ok()?;
        told.kept.as_ref().or(told.saved.as_ref()).cloned()
    }

    pub fn saved(&self) -> Option<String> {
        self.0.lock().ok()?.saved.clone()
    }

    /// Takes what a project had. A page that has been open here since
    /// knows better, and what it said stands; so does what there was,
    /// where this has none, as a preset has none.
    pub fn load(&self, saved: Option<String>) {
        if let (Some(saved), Ok(mut told)) = (saved, self.0.lock())
            && told.kept.is_none()
        {
            told.saved = Some(saved);
        }
    }
}

/// What an editor shows of each setting and meter: as the host has it,
/// but for a level, which is the loudest it has been since the editor
/// last looked, or for a gain the least (`Param::dips`).
pub struct Levels {
    first: usize,
    rows: &'static [Param],
    // For each meter that is a level, how it last was.
    last: Box<[Option<Cell<Last>>]>,
    new: Cell<bool>,
}

#[derive(Clone, Copy)]
struct Last {
    told: f64,
    shown: f64,
}

impl Levels {
    pub fn new(spec: &Spec) -> Self {
        let level = |row: &Param| {
            row.is_level().then(|| {
                Cell::new(Last {
                    told: f64::NAN,
                    shown: 0.0,
                })
            })
        };
        Self {
            first: spec.params.len(),
            rows: spec.meters,
            last: spec.meters.iter().map(level).collect(),
            new: Cell::new(true),
        }
    }

    /// What to show at `index`, settings first and then meters, where
    /// the host has `told`.
    pub fn read(&self, index: usize, told: f64, scope: Option<&Scope>) -> f64 {
        // What was before the editor opened is not news.
        if self.new.take()
            && let Some(scope) = scope
        {
            for k in 0..self.last.len() {
                let _ = scope.kept(k);
            }
        }
        let level = index.checked_sub(self.first);
        let Some((k, last)) = level.and_then(|k| Some((k, self.last.get(k)?.as_ref()?))) else {
            return told;
        };
        let was = last.get();
        // With no block since, it stands, unless the host has news.
        let kept = scope.map_or(0, |scope| scope.kept(k));
        let now = match self.rows[k].from_kept(kept) {
            Some(most) => most,
            None if told != was.told => told,
            None => was.shown,
        };
        last.set(Last { told, shown: now });
        now
    }
}

impl Default for Scope {
    fn default() -> Self {
        let ring = || (0..SCOPE).map(|_| AtomicU32::new(0)).collect();
        let long = || (0..LONG).map(|_| AtomicU32::new(0)).collect();
        Self {
            learn: Learn::default(),
            links: Links::default(),
            sends: Sends::default(),
            looks: Looks::default(),
            steps: Steps::default(),
            past: Past::default(),
            unheard: Unheard::default(),
            calls: Calls::default(),
            song: Song::default(),
            side: OnceLock::new(),
            levels: OnceLock::new(),
            input: ring(),
            output: long(),
            apart: long(),
            followed: long(),
            follows: AtomicU32::new(0),
            equalised: OnceLock::new(),
            around: Default::default(),
            keyed: OnceLock::new(),
            key: Default::default(),
            watched: AtomicU32::new(0),
            beside: Beside::default(),
            finely: AtomicBool::new(false),
            halves: AtomicU32::new(0),
            matching: AtomicBool::new(false),
            levelled: AtomicU32::new(0),
            band_level: AtomicU32::new(UNHEARD.to_bits()),
            band_found: AtomicU32::new(UNHEARD.to_bits()),
            came_as: AtomicU32::new(UNHEARD.to_bits()),
            goes_as: AtomicU32::new(UNHEARD.to_bits()),
            written: AtomicU64::new(0),
            rate: AtomicU32::new(0),
            wanted: AtomicU32::new(0),
            settled: AtomicU64::new(0),
            asked: AtomicU64::new(0),
            later: AtomicU32::new(0),
            on_later: Mutex::new(None),
            held: AtomicU32::new(0),
            held_since: AtomicU64::new(0),
            hears: AtomicU32::new(0),
            hears_since: AtomicU64::new(0),
            both: AtomicU64::new(0),
            left: AtomicU64::new(0),
            right: AtomicU64::new(0),
            compared: AtomicU32::new(0),
            clipped: AtomicU64::new(0),
            clipped_in: AtomicU64::new(0),
            means: Default::default(),
            guarded: Arc::new(Tap::new(LONG)),
            borders: Default::default(),
            looks_back: AtomicU32::new(0),
        }
    }
}

impl Scope {
    /// From the instance, once, before any sound: what it has.
    pub(crate) fn know(&self, spec: &Spec) {
        let none = spec.meters.iter().map(|_| AtomicU64::new(0)).collect();
        let _ = self.levels.set(none);
        let _ = self.equalised.set(EqSet::ALL.map(|set| {
            let first = set.first_key();
            spec.params.iter().any(|row| row.key == first)
        }));
        let _ = self.keyed.set(spec.key_in > 0 && self.has_eq(EqSet::Main));
        self.sends.know(spec);
        self.unheard.know(spec);
        self.calls.is_of(spec.info.name, spec.info.version);
        self.past.know(spec.meters.len());
    }

    /// From the audio thread, once a block: what the level at `index`
    /// is, past 1 for one over full scale. The loudest since it was
    /// last read is what is kept, so a clip a block long is not gone
    /// before an editor has looked.
    /// For a gain (`Param::dips`) it is the least that is kept.
    pub fn level(&self, index: usize, row: &Param, told: f64) {
        if let Some(slot) = self.levels.get().and_then(|all| all.get(index)) {
            slot.fetch_max(row.kept(told), Ordering::Relaxed);
        }
    }

    /// From an editor: what the level at `index` has kept since it was
    /// last asked, for `Param::from_kept`, or nought if no block has
    /// gone by. An editor that opens asks once first, for what was
    /// before it is not news.
    pub fn kept(&self, index: usize) -> u64 {
        let slot = self.levels.get().and_then(|all| all.get(index));
        slot.map_or(0, |slot| slot.swap(0, Ordering::Relaxed))
    }

    /// The same as a number, for a level that is not a gain.
    pub fn loudest(&self, index: usize) -> Option<f64> {
        let bits = self.kept(index);
        (bits != 0).then(|| f64::from_bits(bits))
    }

    /// From the instance, once, when its side is started.
    pub(crate) fn set_side(&self, reach: Reach) {
        let _ = self.side.set(reach);
    }

    /// The way to the plugin's own side, for its editor: `None` for
    /// a plugin without one.
    pub fn side(&self) -> Option<Reach> {
        self.side.get().cloned()
    }

    /// From the instance, when its rate is known and before any sound
    /// at it: never on the audio thread, since what is kept either side
    /// of an equaliser is made here.
    pub fn set_rate(&self, rate: f32) {
        self.rate.store(rate.to_bits(), Ordering::Relaxed);
        for set in EqSet::ALL.into_iter().filter(|set| self.has_eq(*set)) {
            let _ = self.around[set as usize][length_at(rate)]
                .get_or_init(|| Around::new(LONG << length_at(rate)));
        }
        if self.keyed.get() == Some(&true) {
            let _ = self.key[length_at(rate)].get_or_init(|| Rings::new(LONG << length_at(rate)));
        }
    }

    /// Whether the plugin has the kit's equaliser `set`.
    pub fn has_eq(&self, set: EqSet) -> bool {
        self.equalised
            .get()
            .is_some_and(|has| has.get(set as usize) == Some(&true))
    }

    /// From the editor: the equaliser it has open, of the two a plugin
    /// has either side of what it does, or `None` for neither. What
    /// goes into one nobody looks at is not worked out.
    pub fn watch_eq(&self, set: Option<EqSet>) {
        let which = set.map_or(0, |set| 1 << set as u32);
        self.watched.store(which, Ordering::Relaxed);
    }

    /// Whether the picture of the equaliser `set` is on the page: the
    /// one a plugin is always is, and one of two while it is open.
    pub fn watches_eq(&self, set: EqSet) -> bool {
        let open = self.watched.load(Ordering::Relaxed) >> set as u32 & 1 == 1;
        self.has_eq(set) && (open || set == EqSet::Main)
    }

    /// From the editor: whether the lowest notes in an equaliser's
    /// picture are told apart more finely, for over a second to do it in.
    pub fn look_finely(&self, on: bool) {
        self.finely.store(on, Ordering::Relaxed);
    }

    pub fn looks_finely(&self) -> bool {
        self.finely.load(Ordering::Relaxed)
    }

    /// From the editor: whether the sound that comes out of an equaliser is
    /// told as two, and which two.
    pub fn part_sound(&self, halves: Option<Pair>) {
        let which = halves.map_or(0, |halves| halves as u32 + 1);
        self.halves.store(which, Ordering::Relaxed);
    }

    /// From the editor, while a tone is being matched: whether what goes
    /// into the equaliser, what comes out of it and what is on the
    /// sidechain are each told as their middle and their sides, and as their
    /// left and their right, as well.
    pub fn match_halves(&self, on: bool) {
        self.matching.store(on, Ordering::Relaxed);
    }

    pub fn matches_halves(&self) -> bool {
        self.matching.load(Ordering::Relaxed)
    }

    pub fn parts_sound(&self) -> Option<Pair> {
        match self.halves.load(Ordering::Relaxed) {
            1 => Some(Pair::Sides),
            2 => Some(Pair::Ears),
            _ => None,
        }
    }

    /// From the editor: the band of `set` whose level it shows, counted
    /// from nought, one at a time in all; or `None` for no more of that
    /// equaliser's, which leaves another's be.
    pub fn watch_level(&self, set: EqSet, band: Option<usize>) {
        if band.is_none() && self.watches_level(set).is_none() {
            return;
        }
        let which = band.map_or(0, |n| (set as u32 + 1) << 8 | (n as u32 + 1));
        if self.levelled.swap(which, Ordering::Relaxed) != which {
            self.band_level.store(UNHEARD.to_bits(), Ordering::Relaxed);
            self.band_found.store(UNHEARD.to_bits(), Ordering::Relaxed);
        }
    }

    /// The band of `set` whose level is wanted (`Block::levelled`).
    pub fn watches_level(&self, set: EqSet) -> Option<usize> {
        let which = self.levelled.load(Ordering::Relaxed);
        (which >> 8 == set as u32 + 1).then(|| (which & 0xff) as usize - 1)
    }

    /// From the audio thread, once a block: how loud what that band
    /// listens to is, in dB. The loudest since an editor last looked is
    /// kept, so a hit between two looks is not lost.
    pub fn heard_level(&self, db: f32) {
        let was = f32::from_bits(self.band_level.load(Ordering::Relaxed));
        self.band_level
            .store(was.max(db).to_bits(), Ordering::Relaxed);
    }

    /// The loudest that band has heard since this was last asked, or
    /// `None` for nothing. Not for the audio thread.
    pub fn level_heard(&self) -> Option<f32> {
        let bits = self.band_level.swap(UNHEARD.to_bits(), Ordering::Relaxed);
        Some(f32::from_bits(bits)).filter(|db| db.is_finite())
    }

    /// From the audio thread, once a block: where that band's threshold has
    /// got to, for one that finds its own, or `None` for any other.
    pub fn found_level(&self, db: Option<f32>) {
        let db = db.unwrap_or(UNHEARD);
        self.band_found.store(db.to_bits(), Ordering::Relaxed);
    }

    /// Where that is, as it was last told. Not for the audio thread.
    pub fn level_found(&self) -> Option<f32> {
        let db = f32::from_bits(self.band_found.load(Ordering::Relaxed));
        Some(db).filter(|db| db.is_finite())
    }

    /// From the audio thread, once a block: how loud what came in and what
    /// goes out are, as mean squares, or `None` while there is nothing to
    /// compare (`Block::matched`).
    pub fn matched(&self, powers: Option<[f32; 2]>) {
        let db = powers.map_or([UNHEARD; 2], |both| both.map(|p| 10.0 * p.log10()));
        self.came_as.store(db[0].to_bits(), Ordering::Relaxed);
        self.goes_as.store(db[1].to_bits(), Ordering::Relaxed);
    }

    /// The two in dB, as they were last told. Not for the audio thread.
    pub fn matches(&self) -> Option<[f32; 2]> {
        let both = [&self.came_as, &self.goes_as];
        let both = both.map(|db| f32::from_bits(db.load(Ordering::Relaxed)));
        Some(both).filter(|both| both.iter().all(|db| db.is_finite()))
    }

    /// Where what goes either side of the equaliser `set` is written:
    /// `None` for a plugin without it, or before the rate is known.
    pub(crate) fn around(&self, set: EqSet) -> Option<&Around> {
        self.around.get(set as usize)?[length_at(self.rate())].get()
    }

    /// The last `n` samples that went into the equaliser `set` and
    /// that came out of it, oldest first, as `[left, right]` of each:
    /// `false` for a plugin without it. The two are of one moment, a
    /// late equaliser's too. Not for the audio thread.
    pub fn heard_around(
        &self,
        set: EqSet,
        n: usize,
        before: &mut [Vec<f32>; 2],
        after: &mut [Vec<f32>; 2],
    ) -> bool {
        self.heard_around_until(self.written(), set, n, before, after)
    }

    /// The same as it stood when `end` samples had been written, for who
    /// puts one reading after another.
    pub fn heard_around_until(
        &self,
        end: u64,
        set: EqSet,
        n: usize,
        before: &mut [Vec<f32>; 2],
        after: &mut [Vec<f32>; 2],
    ) -> bool {
        let Some(around) = self.around(set) else {
            return false;
        };
        let into = before.iter_mut().chain(after);
        around.0.latest(end, n, into);
        true
    }

    /// Where the sidechain of a plugin that is one equaliser is written:
    /// `None` for any other, or before the rate is known.
    pub(crate) fn key(&self) -> Option<&Rings<2>> {
        self.key[length_at(self.rate())].get()
    }

    /// The last `n` samples of the sidechain, a left and a right, oldest
    /// first: `false` for a plugin that is not one equaliser with a
    /// sidechain, and while there is nothing on it. Not for the audio
    /// thread.
    pub fn heard_key(&self, n: usize, key: &mut [Vec<f32>; 2]) -> bool {
        self.heard_key_until(self.written(), n, key)
    }

    /// The same as `heard_around_until` is.
    pub fn heard_key_until(&self, end: u64, n: usize, key: &mut [Vec<f32>; 2]) -> bool {
        let Some(rings) = self.key() else {
            return false;
        };
        rings.latest(end, n, key.iter_mut());
        key.iter().flatten().any(|x| *x != 0.0)
    }

    /// The sample rate of what is kept, or 0 before audio has run.
    pub fn rate(&self) -> f32 {
        f32::from_bits(self.rate.load(Ordering::Relaxed))
    }

    /// From wherever the settings are known: the latency key they ask
    /// for now, and what the plugin was last prepared for, both as
    /// `asks` puts them together.
    pub fn latency(&self, wanted: u32, settled: u64) {
        self.wanted.store(wanted, Ordering::Relaxed);
        // Prepared again, whatever was asked for before is done with.
        if self.settled.swap(settled, Ordering::Relaxed) != settled {
            self.asked.store(settled, Ordering::Relaxed);
        }
    }

    /// What makes one latency another: the key the settings give, and
    /// how late the plugin's side says it is.
    pub fn asks(key: u32, later: u32) -> u64 {
        u64::from(later) << 32 | u64::from(key)
    }

    /// The same with everything that makes the plugin late as it is now,
    /// and `key` what its settings give.
    pub(crate) fn asks_now(&self, key: u32) -> u64 {
        let held = self.sends.waits() + self.sends.holds();
        Self::asks(key ^ self.sends.holds_key(), self.is_later() + held)
    }

    /// Whether a plugin prepared for `settled` has to be prepared again
    /// for `wanted`, both as `asks` has them. Not for a side that is
    /// less late than it was: the plugin goes on waiting as long, and
    /// nobody's song is stopped to save a few milliseconds.
    pub fn is_due(wanted: u64, settled: u64) -> bool {
        wanted as u32 != settled as u32 || wanted >> 32 > settled >> 32
    }

    /// From the plugin's side: how late it now is. Whoever can ask the
    /// host to start the plugin again is told at once.
    pub(crate) fn later(&self, frames: u32) {
        if self.later.swap(frames, Ordering::AcqRel) == frames {
            return;
        }
        self.tell_later();
    }

    /// Has whoever can ask the host to start the plugin again look
    /// whether it should: for one that is later than it was by
    /// something other than a setting.
    pub(crate) fn tell_later(&self) {
        // Not held while it is told: a host may start the plugin again
        // before it answers.
        let tell = self.on_later.lock().ok().and_then(|tell| tell.clone());
        if let Some(tell) = tell {
            tell(self);
        }
    }

    /// How late the plugin's side says it is.
    pub fn is_later(&self) -> u32 {
        self.later.load(Ordering::Acquire)
    }

    /// Has `tell` called when the plugin's side says it is later or
    /// earlier than it was, from the thread it says so on: the side's
    /// own or the host's. The format's wrapper has the host asked, if
    /// `restart_due`, and takes this back before it goes.
    pub fn on_later(&self, tell: Option<OnLater>) {
        if let Ok(mut on_later) = self.on_later.lock() {
            *on_later = tell;
        }
    }

    /// From the editor: a control has been taken hold of (`true`) or
    /// let go. A plugin is not started again while one is held, so a
    /// drag is not cut into by it.
    pub fn hold(&self, on: bool) {
        if on {
            let now = self.written.load(Ordering::Relaxed);
            self.held_since.store(now, Ordering::Relaxed);
        }
        match on {
            true => self.held.fetch_add(1, Ordering::Relaxed),
            false => self
                .held
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                    Some(n.saturating_sub(1))
                })
                .unwrap_or(0),
        };
    }

    /// From the editor: what it wants heard alone, as a number the
    /// plugin knows the meaning of (`Block::hearing`), or nought for
    /// the whole sound. It is never a setting, so it is not saved,
    /// not automated and not in a preset. The editor says it again
    /// every second for as long as it wants it.
    pub fn hear(&self, what: u32) {
        let now = self.written.load(Ordering::Relaxed);
        self.hears_since.store(now, Ordering::Relaxed);
        self.hears.store(what, Ordering::Relaxed);
    }

    /// What the editor wants heard alone, nought for nothing. It is
    /// believed for three seconds of sound after it was last said: an
    /// editor that is shut never says it has stopped listening, and
    /// that must not leave a plugin playing one band for good.
    pub fn hearing(&self) -> u32 {
        let since = self.hears_since.load(Ordering::Relaxed);
        let gone = self.written.load(Ordering::Relaxed).saturating_sub(since);
        let rate = f32::from_bits(self.rate.load(Ordering::Relaxed)).max(1.0);
        match gone as f32 <= HEAR_SECONDS * rate {
            true => self.hears.load(Ordering::Relaxed),
            false => 0,
        }
    }

    /// Whether the editor has hold of a control. A hold is believed
    /// for ten seconds of sound and no longer: an editor shut in the
    /// middle of a drag never says it let go, and that must not keep
    /// a plugin from its new latency for good.
    pub fn is_held(&self) -> bool {
        let since = self.held_since.load(Ordering::Relaxed);
        let gone = self.written.load(Ordering::Relaxed).saturating_sub(since);
        let rate = f32::from_bits(self.rate.load(Ordering::Relaxed)).max(1.0);
        self.held.load(Ordering::Relaxed) > 0 && gone as f32 <= HELD_SECONDS * rate
    }

    /// Whether the host should now be asked to start the plugin again
    /// for a new latency: the settings ask for one it was not prepared
    /// with, nothing is held, and it has not been asked for this one
    /// already. Asking is the caller's to do; this only says once.
    pub fn restart_due(&self) -> bool {
        let wanted = self.asks_now(self.wanted.load(Ordering::Relaxed));
        let settled = self.settled.load(Ordering::Relaxed);
        if !Self::is_due(wanted, settled) {
            // Nothing to ask for, so the next change is asked afresh.
            self.asked.store(settled, Ordering::Relaxed);
            return false;
        }
        !self.is_held() && self.asked.swap(wanted, Ordering::Relaxed) != wanted
    }

    /// From the audio thread: one sample each way, and the sides of
    /// what went out. Never allocates, locks or waits.
    pub fn push(&self, input: f32, output: f32, apart: f32) {
        let at = self.written.load(Ordering::Relaxed);
        let (slot, long) = ((at % SCOPE as u64) as usize, (at % LONG as u64) as usize);
        self.input[slot].store(input.to_bits(), Ordering::Relaxed);
        self.output[long].store(output.to_bits(), Ordering::Relaxed);
        self.apart[long].store(apart.to_bits(), Ordering::Relaxed);
        self.written.store(at + 1, Ordering::Release);
    }

    /// From the audio thread, before the `push` of the same sample:
    /// what a plugin with a sidechain follows. Never allocates, locks
    /// or waits.
    pub fn follow(&self, raw: f32) {
        let at = (self.written.load(Ordering::Relaxed) % LONG as u64) as usize;
        self.followed[at].store(raw.to_bits(), Ordering::Relaxed);
        self.follows.store(1, Ordering::Relaxed);
    }

    /// The last `n` samples of what the plugin follows, up to `LONG`,
    /// oldest first, and whether it follows anything at all: one
    /// without a sidechain never does. Not for the audio thread.
    pub fn followed(&self, n: usize, into: &mut Vec<f32>) -> bool {
        let end = self.written();
        read(&self.followed, end, n.min(LONG).min(end as usize), into);
        self.follows.load(Ordering::Relaxed) > 0
    }

    /// From the audio thread, once a block: each frame that went out
    /// as its mean and its sides (half the left less half the right),
    /// for how alike the two sides are. The same sum as
    /// `kit_dsp::Correlation`, over the same third of a second, and
    /// from every sample, so it is a measurement and not a glance at
    /// the last few. Never allocates, locks or waits.
    pub fn compare(&self, frames: impl Iterator<Item = (f32, f32)>) {
        let seconds = match f32::from_bits(self.looks_back.load(Ordering::Relaxed)) {
            set if set > 0.0 => set as f64,
            _ => ALIKE_SECONDS,
        };
        let take = 1.0 - (-1.0 / (seconds * self.rate().max(1.0) as f64)).exp();
        let read = |sum: &AtomicU64| f64::from_bits(sum.load(Ordering::Relaxed));
        let (mut both, mut left, mut right) =
            (read(&self.both), read(&self.left), read(&self.right));
        for (mean, apart) in frames {
            let (l, r) = ((mean + apart) as f64, (mean - apart) as f64);
            both += (l * r - both) * take;
            left += (l * l - left) * take;
            right += (r * r - right) * take;
        }
        self.both.store(both.to_bits(), Ordering::Relaxed);
        self.left.store(left.to_bits(), Ordering::Relaxed);
        self.right.store(right.to_bits(), Ordering::Relaxed);
        self.compared.store(1, Ordering::Release);
    }

    /// How far back `alike` and `leans` look from now on, as an editor
    /// was told: from a twentieth of a second to ten. Anything else is
    /// not heeded.
    pub fn look_back(&self, seconds: f32) {
        if (0.05..=10.0).contains(&seconds) {
            self.looks_back.store(seconds.to_bits(), Ordering::Relaxed);
        }
    }

    /// How alike the left and the right going out are, from minus
    /// one, the same sound upside down on one side, through nought,
    /// nothing in common, to one, the same on both. Silence, and one
    /// side alone, are nought. None until something has been
    /// compared, which a plugin with one channel out never is.
    pub fn alike(&self) -> Option<f32> {
        if self.compared.load(Ordering::Acquire) == 0 {
            return None;
        }
        let read = |sum: &AtomicU64| f64::from_bits(sum.load(Ordering::Relaxed));
        let size = (read(&self.left) * read(&self.right)).sqrt();
        Some(match size > ALIKE_FLOOR {
            true => (read(&self.both) / size).clamp(-1.0, 1.0) as f32,
            false => 0.0,
        })
    }

    /// Which way the sound going out leans: how much louder the right
    /// is than the left over the same third of a second, in dB, under
    /// nought where the left is the louder. Silence leans neither way,
    /// and one side alone as far as is told (`MOST_LEANS`). None until
    /// something has been compared, as `alike`.
    pub fn leans(&self) -> Option<f32> {
        self.alike()?;
        let power = |sum: &AtomicU64| {
            let sum = f64::from_bits(sum.load(Ordering::Relaxed));
            sum.max(ALIKE_FLOOR)
        };
        let db = 10.0 * (power(&self.right) / power(&self.left)).log10();
        Some((db as f32).clamp(-MOST_LEANS, MOST_LEANS))
    }

    /// From the audio thread, once a block: how many samples of what
    /// came in clipped, and how many of what goes out. Never allocates,
    /// locks or waits.
    pub fn clip(&self, came: u64, went: u64) {
        for (count, more) in [(&self.clipped_in, came), (&self.clipped, went)] {
            if more > 0 {
                count.fetch_add(more, Ordering::Relaxed);
            }
        }
    }

    /// From the audio thread, once a block: each frame's mean square,
    /// of what came in and of what goes out, for how loud they are on
    /// average. Never allocates, locks or waits.
    pub fn average(&self, frames: impl Iterator<Item = [f32; 2]>) {
        let take = 1.0 - (-1.0 / (ALIKE_SECONDS * self.rate().max(1.0) as f64)).exp();
        let mut sums = [0, 1].map(|k| f64::from_bits(self.means[k].load(Ordering::Relaxed)));
        for frame in frames {
            for (sum, now) in sums.iter_mut().zip(frame) {
                *sum += (now as f64 - *sum) * take;
            }
        }
        for (kept, sum) in self.means.iter().zip(sums) {
            kept.store(sum.to_bits(), Ordering::Relaxed);
        }
    }

    /// How loud what comes in and what goes out are on average over the
    /// last third of a second, in dB under full scale, as a square wave
    /// at it is nought. No less than -120.
    pub fn averages(&self) -> [f32; 2] {
        [0, 1].map(|k| {
            let mean = f64::from_bits(self.means[k].load(Ordering::Relaxed));
            (10.0 * mean.max(1e-12).log10()) as f32
        })
    }

    /// How many samples coming in have ever clipped, as `clipped`.
    pub fn clipped_in(&self) -> u64 {
        self.clipped_in.load(Ordering::Relaxed)
    }

    /// From the editor: where the five bands it tells the two sides
    /// apart in part, in hertz. Taken only if they rise and are in what
    /// is heard; how it is looked at, and no setting.
    pub fn part(&self, borders: [f32; 4]) {
        let rises = borders.windows(2).all(|pair| pair[0] < pair[1]);
        if rises && borders.iter().all(|hz| (20.0..=20_000.0).contains(hz)) {
            for (kept, hz) in self.borders.iter().zip(borders) {
                kept.store(hz.to_bits(), Ordering::Relaxed);
            }
        }
    }

    /// Where they part, or `None` for where the kit has them.
    pub fn parted(&self) -> Option<[f32; 4]> {
        let at = |k: usize| f32::from_bits(self.borders[k].load(Ordering::Relaxed));
        let borders = [0, 1, 2, 3].map(at);
        borders.iter().all(|hz| *hz > 0.0).then_some(borders)
    }

    /// How many samples going out have ever clipped. An editor takes it
    /// from what it was when it opened.
    pub fn clipped(&self) -> u64 {
        self.clipped.load(Ordering::Relaxed)
    }

    /// How many samples have ever been written: it moves while audio
    /// runs, so a reader can tell there is something new.
    pub fn written(&self) -> u64 {
        self.written.load(Ordering::Acquire)
    }

    /// The last `n` samples each way, oldest first, into `input` and
    /// `output`. Fewer if fewer have been written. Not for the audio
    /// thread: it may grow the vectors.
    pub fn latest(&self, n: usize, input: &mut Vec<f32>, output: &mut Vec<f32>) {
        let mut apart = Vec::new();
        self.latest_wide(n, input, output, &mut apart);
    }

    /// As `latest`, with the sides of what went out as well.
    pub fn latest_wide(
        &self,
        n: usize,
        input: &mut Vec<f32>,
        output: &mut Vec<f32>,
        apart: &mut Vec<f32>,
    ) {
        let end = self.written();
        let n = n.min(SCOPE).min(end as usize);
        read(&self.input, end, n, input);
        read(&self.output, end, n, output);
        read(&self.apart, end, n, apart);
    }

    /// The last `n` samples of what went out, up to `LONG` of them:
    /// its mean and its sides, oldest first. Fewer if fewer have been
    /// written. Not for the audio thread.
    pub fn long(&self, n: usize, output: &mut Vec<f32>, apart: &mut Vec<f32>) {
        let end = self.written();
        let n = n.min(LONG).min(end as usize);
        read(&self.output, end, n, output);
        read(&self.apart, end, n, apart);
    }
}

// Which of the lengths of `Around` is long enough at `rate`.
fn length_at(rate: f32) -> usize {
    (long_for(rate) / LONG).max(1).trailing_zeros() as usize
}

// The `n` samples before `end` of a ring, whatever its length.
fn read(ring: &[AtomicU32], end: u64, n: usize, into: &mut Vec<f32>) {
    into.clear();
    into.extend(
        (end - n as u64..end).map(|at| {
            f32::from_bits(ring[(at % ring.len() as u64) as usize].load(Ordering::Relaxed))
        }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latest(scope: &Scope, n: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut input, mut output) = (Vec::new(), Vec::new());
        scope.latest(n, &mut input, &mut output);
        (input, output)
    }

    #[test]
    fn the_bands_part_where_they_are_told_to_and_nowhere_senseless() {
        let scope = Scope::default();
        assert_eq!(scope.parted(), None);
        for odd in [
            [100.0, 90.0, 1000.0, 2000.0],
            [10.0, 90.0, 1000.0, 2000.0],
            [100.0, 200.0, 1000.0, f32::NAN],
            [100.0, 200.0, 1000.0, 30_000.0],
        ] {
            scope.part(odd);
            assert_eq!(scope.parted(), None, "{odd:?}");
        }
        scope.part([60.0, 200.0, 2_000.0, 8_000.0]);
        assert_eq!(scope.parted(), Some([60.0, 200.0, 2_000.0, 8_000.0]));
    }

    #[test]
    fn what_is_followed_is_kept_beside_the_sample_it_came_with() {
        let scope = Scope::default();
        let mut seen = Vec::new();
        scope.push(0.0, 0.0, 0.0);
        assert!(!scope.followed(4, &mut seen), "nothing has said it follows");
        for k in 1..=3 {
            scope.follow(k as f32 * 0.1);
            scope.push(0.0, 0.0, 0.0);
        }
        assert!(scope.followed(3, &mut seen));
        assert_eq!(seen, [0.1, 0.2, 0.3]);
    }

    #[test]
    fn the_latest_samples_come_back_oldest_first() {
        let scope = Scope::default();
        (0..5).for_each(|i| scope.push(i as f32, -(i as f32), 0.0));

        assert_eq!(scope.written(), 5);
        assert_eq!(
            latest(&scope, 3),
            (vec![2.0, 3.0, 4.0], vec![-2.0, -3.0, -4.0])
        );
        // No more than there is.
        assert_eq!(latest(&scope, 99).0, [0.0, 1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn it_keeps_only_the_newest_once_it_is_full() {
        let scope = Scope::default();
        let total = SCOPE + 10;
        (0..total).for_each(|i| scope.push(i as f32, 0.0, 0.0));

        let (input, _) = latest(&scope, SCOPE + 500);
        assert_eq!(input.len(), SCOPE);
        assert_eq!(input[0], 10.0);
        assert_eq!(input[SCOPE - 1], (total - 1) as f32);
    }

    #[test]
    fn the_sides_of_what_went_out_are_kept_beside_it() {
        let scope = Scope::default();
        scope.push(0.0, 0.5, 0.25);
        scope.push(0.0, 0.1, -0.1);
        let (mut i, mut o, mut a) = (Vec::new(), Vec::new(), Vec::new());
        scope.latest_wide(2, &mut i, &mut o, &mut a);
        assert_eq!((o, a), (vec![0.5, 0.1], vec![0.25, -0.1]));
    }

    #[test]
    fn what_went_out_is_kept_a_good_deal_longer_than_what_is_drawn() {
        let scope = Scope::default();
        (0..LONG + 100).for_each(|i| scope.push(i as f32, i as f32, -(i as f32)));
        let (mut output, mut apart) = (Vec::new(), Vec::new());
        scope.long(LONG + 5000, &mut output, &mut apart);
        assert_eq!(output.len(), LONG);
        assert_eq!((output[0], output[LONG - 1]), (100.0, (LONG + 99) as f32));
        assert_eq!(apart[LONG - 1], -((LONG + 99) as f32));
        // And what is drawn is still the last of it.
        let mut input = Vec::new();
        scope.latest_wide(3, &mut input, &mut output, &mut apart);
        let end = (LONG + 99) as f32;
        assert_eq!(input, [end - 2.0, end - 1.0, end]);
        assert_eq!(output, input);
        assert_eq!(apart, [2.0 - end, 1.0 - end, -end]);
    }

    #[test]
    fn what_is_read_for_a_picture_of_pitch_is_as_long_in_time_at_any_rate() {
        for rate in [44_100.0, 48_000.0, 88_200.0, 96_000.0, 192_000.0] {
            let long = long_for(rate);
            assert!(long.is_power_of_two());
            let ms = long as f32 / rate * 1000.0;
            assert!((340.0..375.0).contains(&ms), "{rate}: {ms} ms");
            assert!(LONG << length_at(rate) >= long, "{rate}");
        }
        // And always something, whatever a host says its rate is.
        assert_eq!(long_for(0.0), LONG / 4);
        assert_eq!(long_for(1e9), LONG * 4);
        assert_eq!(long_for(f32::NAN), LONG / 4);
    }

    #[test]
    fn how_alike_the_two_sides_are_is_measured_from_every_sample() {
        let tone = |hz: f32, i: usize| (std::f32::consts::TAU * hz * i as f32 / 48_000.0).sin();
        // What the left and the right are at each sample, and what
        // that comes to after a second.
        type Sides = fn(f32, f32) -> (f32, f32);
        let cases: [(&str, Sides, f32); 5] = [
            ("the same on both", |a, _| (a, a), 1.0),
            ("one upside down", |a, _| (a, -a), -1.0),
            ("nothing in common", |a, b| (a, b), 0.0),
            ("one side alone", |a, _| (a, 0.0), 0.0),
            ("silence", |_, _| (0.0, 0.0), 0.0),
        ];
        for (name, sides, want) in cases {
            let scope = Scope::default();
            scope.set_rate(48_000.0);
            // Nothing is said until something has been compared.
            assert_eq!(scope.alike(), None, "{name}");
            for block in 0..750 {
                scope.compare((0..64).map(|k| {
                    let i = block * 64 + k;
                    let (left, right) = sides(tone(440.0, i), tone(1130.0, i));
                    ((left + right) * 0.5, (left - right) * 0.5)
                }));
            }
            let got = scope.alike().expect("compared");
            assert!((got - want).abs() < 0.02, "{name}: {got}");
        }
    }

    #[test]
    fn which_side_is_louder_is_measured_from_every_sample() {
        // The left's level and the right's, and how far that leans.
        let cases = [
            ("the same on both", 0.5, 0.5, 0.0),
            ("the right twice as high", 0.25, 0.5, 6.02),
            ("the left twice as high", 0.5, 0.25, -6.02),
            ("the right alone", 0.0, 0.5, MOST_LEANS),
            ("the left alone", 0.5, 0.0, -MOST_LEANS),
            ("silence", 0.0, 0.0, 0.0),
        ];
        for (name, left, right, want) in cases {
            let scope = Scope::default();
            scope.set_rate(48_000.0);
            assert_eq!(scope.leans(), None, "{name}");
            // Two tones with nothing in common: it is of how loud each
            // side is, not of what is on it.
            scope.compare((0..48_000).map(|i| {
                let l = left * (i as f32 * 0.05).sin();
                let r = right * (i as f32 * 0.13).sin();
                ((l + r) * 0.5, (l - r) * 0.5)
            }));
            let got = scope.leans().expect("compared");
            assert!((got - want).abs() < 0.1, "{name}: {got}");
        }
    }

    #[test]
    fn how_alike_looks_back_a_third_of_a_second() {
        // The same on both for a second, then one upside down: a
        // twentieth of a second on it is still well above nought, and
        // by a third of a second it has crossed.
        let scope = Scope::default();
        scope.set_rate(48_000.0);
        let tone = |i: usize| (i as f32 * 0.05).sin();
        scope.compare((0..48_000).map(|i| (tone(i), 0.0)));
        assert!(scope.alike().unwrap() > 0.99);
        scope.compare((0..2_400).map(|i| (0.0, tone(i))));
        assert!(scope.alike().unwrap() > 0.5, "{:?}", scope.alike());
        scope.compare((0..12_000).map(|i| (0.0, tone(i))));
        assert!(scope.alike().unwrap() < -0.2, "{:?}", scope.alike());
    }

    #[test]
    fn how_far_back_the_readings_look_is_a_persons_to_say() {
        // The same on both, then a quarter of a second upside down on
        // one: soon believed, or hardly noticed.
        let after = |seconds: Option<f32>| {
            let scope = Scope::default();
            scope.set_rate(48_000.0);
            if let Some(seconds) = seconds {
                scope.look_back(seconds);
            }
            let tone = |i: usize| (i as f32 * 0.05).sin();
            scope.compare((0..960_000).map(|i| (tone(i), 0.0)));
            scope.compare((0..12_000).map(|i| (0.0, tone(i))));
            scope.alike().unwrap()
        };
        assert!(after(Some(0.1)) < -0.7);
        assert!(after(Some(3.0)) > 0.8);
        // As it comes is a third of a second, and what makes no sense
        // leaves it so.
        assert!((after(Some(0.3)) - after(None)).abs() < 1e-3);
        for senseless in [0.0, -1.0, 60.0, f32::NAN] {
            assert_eq!(after(Some(senseless)), after(None));
        }
    }

    #[test]
    fn a_restart_is_due_once_for_each_new_latency_and_never_mid_drag() {
        let scope = Scope::default();
        assert!(!scope.restart_due());
        // The settings ask for another latency while a control is held.
        scope.hold(true);
        scope.latency(20, 0);
        assert!(!scope.restart_due());
        // Let go: due, once.
        scope.hold(false);
        assert!(scope.restart_due());
        assert!(!scope.restart_due());
        // Another asked for before the host has acted: due again.
        scope.latency(40, 0);
        assert!(scope.restart_due());
        // The host started it again: nothing due.
        scope.latency(40, 40);
        assert!(!scope.restart_due());
        // Back to what it was, and to 40 again: each is asked afresh.
        scope.latency(0, 40);
        assert!(scope.restart_due());
        scope.latency(40, 40);
        assert!(!scope.restart_due());
        scope.latency(0, 40);
        assert!(scope.restart_due());
        // Letting go more often than taking hold does not stick.
        scope.hold(false);
        scope.hold(true);
        scope.latency(20, 40);
        assert!(!scope.restart_due());
    }

    #[test]
    fn a_side_that_says_it_is_later_is_asked_for_as_a_setting_is() {
        let scope = Arc::new(Scope::default());
        let told = Arc::new(AtomicU32::new(0));
        let count = told.clone();
        scope.on_later(Some(Arc::new(move |scope: &Scope| {
            assert!(scope.restart_due());
            count.fetch_add(1, Ordering::Relaxed);
        })));
        scope.latency(5, Scope::asks(5, 0));
        scope.later(30);
        scope.later(30);
        assert_eq!(told.load(Ordering::Relaxed), 1);
        assert!(!scope.restart_due(), "it has been asked for");
        scope.latency(5, Scope::asks(5, 30));
        assert!(!scope.restart_due(), "it has what it asked for");
        // Thirty by the settings is not thirty by the side.
        scope.latency(30, Scope::asks(5, 30));
        assert!(scope.restart_due());
        // Less late than it was is no matter to stop a song for.
        scope.latency(5, Scope::asks(5, 30));
        scope.on_later(None);
        scope.later(10);
        assert!(!scope.restart_due());
        scope.later(30);
        assert!(!scope.restart_due(), "it is as late as that still");
        // Taken up when the host next starts it. Later again before a
        // block has gone by, it is asked for all the same.
        scope.later(10);
        scope.latency(5, Scope::asks(5, 10));
        scope.later(30);
        assert!(scope.restart_due());
        assert_eq!(told.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn a_level_is_shown_as_loud_as_it_has_been_since_the_last_look() {
        const INFO: crate::Info = crate::Info {
            name: "Linked",
            vendor: "",
            url: "",
            description: "",
            version: "",
            clap_id: "",
            vst3_processor: [0; 4],
            vst3_controller: [0; 4],
            role: crate::Role::Effect,
            audio_in: 2,
            audio_out: 2,
            midi_in: false,
            midi_out: false,
            size: (1, 1),
            min_size: (1, 1),
        };
        const METERS: &[Param] = &[
            crate::meter(5, "level", "Level"),
            crate::meter(6, "less", "Less").fraction(),
            crate::meter(7, "taken", "Taken").dips(),
        ];
        let spec = Spec {
            info: &INFO,
            params: &[],
            own: 0,
            sender: false,
            meters: METERS,
            assets: &[],
            themes: &[],
            key_in: 0,
            keys: 0,
            category: crate::Category::Other,
            reopened: |_, _| {},
            try_out: |_, _| None,
            carries: None,
        };
        let scope = Scope::default();
        scope.know(&spec);
        scope.level(0, &METERS[0], 1.2);
        scope.level(2, &METERS[2], 0.1);
        let levels = Levels::new(&spec);
        let first = spec.params.len();
        let look = |told: f64| levels.read(first, told, Some(&scope));

        assert_eq!(look(0.5), 0.5, "what was before it opened is not news");
        for told in [0.4, 1.05, 0.3] {
            scope.level(0, &METERS[0], told);
            scope.level(2, &METERS[2], told);
        }
        assert!((look(0.3) - 1.05).abs() < 1e-9);
        // A gain is news when it falls: what was taken in one block
        // of three is not lost to the two in which nothing was.
        let gain = levels.read(first + 2, 0.4, Some(&scope));
        assert!((gain - 0.3).abs() < 1e-9, "{gain}");
        scope.level(0, &METERS[0], 0.3);
        assert!((look(0.3) - 0.3).abs() < 1e-9);
        // With no block since, it stands where it was.
        assert!((look(0.3) - 0.3).abs() < 1e-9);
        // What is no level, and a setting, are as the host has them.
        assert_eq!(levels.read(first + 1, 0.7, Some(&scope)), 0.7);
        // With no way to the processor, the host's word is all there is.
        assert_eq!(levels.read(first, 0.6, None), 0.6);
    }

    #[test]
    fn what_the_editor_wants_heard_alone_is_believed_for_three_seconds_and_no_longer() {
        let scope = Scope::default();
        scope.set_rate(1000.0);
        assert_eq!(scope.hearing(), 0);
        scope.hear(0x103);
        (0..2_500).for_each(|_| scope.push(0.0, 0.0, 0.0));
        assert_eq!(scope.hearing(), 0x103);
        // Said again, it is believed from then.
        scope.hear(0x103);
        (0..2_500).for_each(|_| scope.push(0.0, 0.0, 0.0));
        assert_eq!(scope.hearing(), 0x103);
        // An editor shut while listening says nothing more.
        (0..1_000).for_each(|_| scope.push(0.0, 0.0, 0.0));
        assert_eq!(scope.hearing(), 0);
        // And it can say it has stopped.
        scope.hear(0x103);
        scope.hear(0);
        assert_eq!(scope.hearing(), 0);
    }

    #[test]
    fn a_hold_nobody_ends_is_let_go_after_ten_seconds_of_sound() {
        let scope = Scope::default();
        scope.set_rate(1000.0);
        scope.hold(true);
        scope.latency(20, 0);
        (0..9_000).for_each(|_| scope.push(0.0, 0.0, 0.0));
        assert!(scope.is_held());
        assert!(!scope.restart_due());
        (0..2_000).for_each(|_| scope.push(0.0, 0.0, 0.0));
        assert!(!scope.is_held());
        assert!(scope.restart_due());
    }

    #[test]
    fn nothing_written_is_nothing_read_and_the_rate_is_kept() {
        let scope = Scope::default();

        assert_eq!(latest(&scope, 8), (vec![], vec![]));
        assert_eq!(scope.rate(), 0.0);
        scope.set_rate(44_100.0);
        assert_eq!(scope.rate(), 44_100.0);
    }
}
