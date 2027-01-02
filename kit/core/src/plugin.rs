//! The one trait a plugin implements, and the spec the format crates
//! and the editor read from it.

use crate::eq::{self, KEY_IDS, KEY_ROWS};
use crate::keep::{Built, Parts};
use crate::look::TryOut;
use crate::param::{BAND_SPLIT, BAND_SPLIT_ID, band_split};
use crate::runner::Block;
use crate::send;
use crate::side::{Common, Side};
use crate::{BANDS, MIX};
use crate::{KEY_FROM, Param};
use kit_dsp::BandMix;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Audio in, audio out.
    Effect,
    /// Notes in, audio out.
    Instrument,
}

/// What kind of thing a plugin is, which is where a host files it:
/// without one, Cubase puts every plugin under "Other". The first
/// group is for effects and the second for instruments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// Not said. The suite every plugin runs refuses this.
    Other,
    Distortion,
    Dynamics,
    Eq,
    Filter,
    Delay,
    Reverb,
    Modulation,
    Spatial,
    PitchShift,
    Mastering,
    Restoration,
    Analyzer,
    Tools,
    Synth,
    Sampler,
    Drum,
    Piano,
}

impl Category {
    /// Whether this is a kind of instrument, not of effect.
    pub const fn plays(self) -> bool {
        matches!(self, Self::Synth | Self::Sampler | Self::Drum | Self::Piano)
    }

    /// The VST3 subcategories: Steinberg's own strings, which Cubase
    /// and Nuendo sort their plugin menus by.
    pub const fn vst3(self, role: Role) -> &'static str {
        match self {
            Self::Distortion => "Fx|Distortion",
            Self::Dynamics => "Fx|Dynamics",
            Self::Eq => "Fx|EQ",
            Self::Filter => "Fx|Filter",
            Self::Delay => "Fx|Delay",
            Self::Reverb => "Fx|Reverb",
            Self::Modulation => "Fx|Modulation",
            Self::Spatial => "Fx|Spatial",
            Self::PitchShift => "Fx|Pitch Shift",
            Self::Mastering => "Fx|Mastering",
            Self::Restoration => "Fx|Restoration",
            Self::Analyzer => "Fx|Analyzer",
            Self::Tools => "Fx|Tools",
            Self::Synth => "Instrument|Synth",
            Self::Sampler => "Instrument|Sampler",
            Self::Drum => "Instrument|Drum",
            Self::Piano => "Instrument|Piano",
            Self::Other => match role {
                Role::Instrument => "Instrument",
                Role::Effect => "Fx",
            },
        }
    }

    /// The CLAP feature that says the same, where CLAP has one.
    pub const fn clap(self) -> Option<&'static str> {
        Some(match self {
            Self::Distortion => "distortion",
            Self::Dynamics => "compressor",
            Self::Eq => "equalizer",
            Self::Filter => "filter",
            Self::Delay => "delay",
            Self::Reverb => "reverb",
            Self::Modulation => "chorus",
            Self::Spatial => "stereo",
            Self::PitchShift => "pitch-shifter",
            Self::Mastering => "mastering",
            Self::Restoration => "restoration",
            Self::Analyzer => "analyzer",
            Self::Tools => "utility",
            Self::Synth => "synthesizer",
            Self::Sampler => "sampler",
            Self::Drum => "drum",
            Self::Piano => "synthesizer",
            Self::Other => return None,
        })
    }
}

/// Who the plugin is. Everything a host or an installer shows comes
/// from here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Info {
    pub name: &'static str,
    pub vendor: &'static str,
    pub url: &'static str,
    /// One line, as a host's plugin list shows it.
    pub description: &'static str,
    /// `env!("CARGO_PKG_VERSION")` of the plugin's crate.
    pub version: &'static str,
    /// The CLAP id, reverse-domain. Fixed for good.
    pub clap_id: &'static str,
    /// The VST3 class ids of the processor and the controller. Fixed
    /// for good: hosts save projects by them.
    pub vst3_processor: [u32; 4],
    pub vst3_controller: [u32; 4],
    pub role: Role,
    /// Channels of the main audio input (0 for none) and output.
    pub audio_in: u32,
    pub audio_out: u32,
    /// Whether it takes notes in and sends MIDI out.
    pub midi_in: bool,
    pub midi_out: bool,
    /// The size the editor is laid out for, and the smallest it may
    /// be made. It opens larger than this: see `opens_at`.
    pub size: (u32, u32),
    pub min_size: (u32, u32),
}

/// How much larger than it is laid out for an editor first opens. At
/// its laid out size it read as a little small on an ordinary screen,
/// and the first thing done with it was to drag it larger.
pub const OPENS_AT: f32 = 1.2;

/// The size a host is first asked for: the laid out size made
/// `OPENS_AT` times larger. The page is scaled to whatever it is
/// given, so nothing in it moves; it is all a fifth bigger.
pub fn opens_at(size: (u32, u32)) -> (u32, u32) {
    let larger = |v: u32| (v as f32 * OPENS_AT).round() as u32;
    (larger(size.0), larger(size.1))
}

/// A file of the editor's page: its path from the root, its MIME type
/// and its text.
pub type Asset = (&'static str, &'static str, &'static str);

/// An audio plugin. `new` and `prepare` may allocate; `process` runs
/// on the audio thread and must not allocate, lock or wait.
pub trait Plugin: Send + 'static {
    const INFO: &'static Info;
    /// The settings, in the order hosts list them. A row's index here
    /// is how `Block` reads it; its `id` is how hosts know it.
    const PARAMS: &'static [Param];
    /// What it reports back, each block: indexes for `Block::meter`.
    const METERS: &'static [Param] = &[];
    /// The editor's own files, beside the kit's (`main.js`, at least).
    const ASSETS: &'static [Asset] = &[];
    /// Channels of a sidechain: a second input the host can route
    /// another track to, read with `Block::key`. 0 for none. Only an
    /// effect has one.
    const KEY_IN: u32 = 0;
    /// How many sidechains, each of `KEY_IN` channels: the second is
    /// read with `Block::key_of(1, ch)`. A host that knows only of
    /// one gives the first and leaves the rest silent.
    const KEYS: u32 = 1;
    /// For a plugin that is a sender and nothing else (Kit Send): it
    /// sends from the start, its mix is against silence and not
    /// against the sound that came in, which is the same sound, and
    /// bypassed it sends nothing. Every other plugin can send too,
    /// with nothing said here.
    const SENDER: bool = false;
    /// What kind of thing it is, for a host's menus. Every plugin in
    /// `plugins/` says: the suite fails one that leaves it at `Other`
    /// or names an instrument's kind for an effect.
    const CATEGORY: Category = Category::Other;
    /// For a plugin with something after its Mix that is not the
    /// effect being mixed, a ceiling above all: the settings, by key
    /// and plain value, that put that stage at rest, so that the suite
    /// can hold the Mix's own path to the sample (`docs/kit.md`). The
    /// plugin's own tests then say what the stage does at no mix.
    /// Empty for a plugin whose Mix is the last thing it does.
    const PAST_THE_MIX: &'static [(&'static str, f64)] = &[];
    /// For a plugin with a side of its own (`side`): how many bytes
    /// of what `process` sends back (`Block::send_back`) may wait to
    /// be heard at once, each message costing four more than its
    /// length. 0 for a plugin that sends nothing back.
    const BACK: usize = 0;

    /// Themes this product ships as its own (`docs/themes.md`), each
    /// the text of a theme file. The first is the look its editor
    /// opens in until a person chooses another; with none it opens
    /// in ours, as the computer has it.
    const THEMES: &'static [&'static str] = &[];

    /// What of its parts goes in a preset with the settings, for a
    /// plugin whose sound is not in its settings alone: the plugins of
    /// a chain, a pattern. It is given back by way of `Side::given`.
    /// What was learned of one song is not for another, and is left
    /// out by saying nothing here.
    const CARRIES: Option<Carries> = None;

    fn new() -> Self;

    /// Called off the audio thread before any processing, and again
    /// whenever the rate or the largest block changes.
    fn prepare(&mut self, rate: f32, max_block: usize);

    /// Whether the host is rendering to a file, not playing. Called
    /// off the audio thread, and `prepare` is called again after it,
    /// so a plugin may be later, and cost more, when rendering.
    fn rendering(&mut self, _on: bool) {}

    /// For a plugin whose latency follows its settings. Before every
    /// `prepare`, off the audio thread, it is told what its settings
    /// are, each from 0 to 1 in the order of `PARAMS`. What it makes
    /// of them here is what it is late by until it is told again:
    /// `process` must not change it, whatever the settings do
    /// meanwhile, since the host has been told a number and lines
    /// every other track up by it.
    fn settle(&mut self, _settings: &[f64]) {}

    /// For the same plugin: a number that differs whenever the
    /// settings would make its latency differ. When it changes while
    /// the plugin runs and nobody has hold of a control, the host is
    /// asked to start the plugin again, and `settle` and `prepare`
    /// follow. A plugin whose latency is always the same leaves this.
    fn latency_key(_settings: &[f64]) -> u32 {
        0
    }

    /// How late the plugin's side has said that what it made is, in
    /// samples (`Hand::later`): told before each `settle`, nought
    /// where it has said nothing. A plugin that is as late as that
    /// keeps it for `prepare` and answers with it in `latency`.
    fn later(&mut self, _frames: u32) {}

    /// Forget what has been heard: the transport jumped or stopped.
    fn reset(&mut self) {}

    /// Samples the output runs behind the input, as last prepared.
    fn latency(&self) -> u32 {
        0
    }

    /// Samples it keeps sounding after the input stops.
    fn tail(&self) -> u32 {
        0
    }

    fn process(&mut self, block: &mut Block);

    /// For a plugin that keeps more with a project than its settings
    /// (`Keep`): what `process` needs of those parts, made here, off
    /// the audio thread, whenever a project is opened or a part is
    /// put. The next block reads it with `Block::kept`. It is read
    /// and never changed there, and whatever was read before is let
    /// go off the audio thread. A plugin with only settings leaves
    /// this.
    fn build(_parts: &Parts) -> Option<Built> {
        None
    }

    /// For a plugin with more to it than settings, a page and
    /// `process`: its own side off the audio thread (`Side`), made
    /// once for an instance and kept as long as it lives. It hears
    /// the page's own words and what `process` sends back, and may
    /// put the parts kept with the project.
    fn side() -> Option<Box<dyn Side>> {
        None
    }

    /// For a plugin whose side holds something in common with it
    /// (`Side::common`): that thing, handed over off the audio thread
    /// straight after `new` and before anything else, every time a
    /// plugin is made for the instance. A host makes one again when
    /// it stops and starts it, and the side outlives them all. Not
    /// called where a plugin runs with no side beside it, as in the
    /// kit's own checks, so a plugin plays without it.
    fn join(&mut self, _common: &Common) {}

    /// For a plugin that was something else before it was built on
    /// the kit: a project saved by that older build, read here. The
    /// kit asks only when the bytes are not a state of its own.
    /// `None` for bytes that are not the plugin's either.
    fn adopt(_bytes: &[u8]) -> Option<Adopted> {
        None
    }

    /// A project this plugin saved on the kit, by this release or an
    /// earlier one, brought up to this one: `settings` as they were
    /// saved, each from 0 to 1 in the order of `PARAMS`, and the parts
    /// saved with them. For a plugin whose settings follow something
    /// it keeps, when a later release moves what they follow. Change
    /// nothing in a project this release saved.
    ///
    /// It is asked before anything reads the project, in every format
    /// and by both halves of a VST3, so what it changes is how the
    /// project opens and no edit that a host is told of. A setting the
    /// project does not name is at its default here.
    fn reopened(_settings: &mut [f64], _parts: &Parts) {}
}

/// `Plugin::reopened`, without the plugin's type.
pub type Reopened = fn(&mut [f64], &Parts);

/// What a plugin's presets carry beside its settings.
#[derive(Debug, Clone, Copy)]
pub struct Carries {
    /// Whether the part of this name is one, of all there are: a
    /// plugin that keeps several and plays one has only that go.
    /// It is asked again of what went, when a preset is read back, so
    /// whatever part it goes by has to go too.
    pub takes: fn(&str, &Parts) -> bool,
    /// What is in them, in a few words for a list of presets.
    pub words: fn(&Parts) -> String,
}

/// What an older build's state holds, in the kit's terms.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Adopted {
    /// Settings by id, each from 0 to 1. One not named is at its
    /// default, and an id this build does not have is ignored.
    pub settings: Vec<(u32, f64)>,
    /// The controller a setting had learned, by the setting's id.
    pub learnt: Vec<(u32, u8)>,
    pub parts: Parts,
}

/// A plugin's spec without its type, for code that serves any plugin.
#[derive(Debug, Clone, Copy)]
pub struct Spec {
    pub info: &'static Info,
    /// The plugin's own settings, and after them the kit's: the bands
    /// in front of what it follows (`KEY_BANDS`), if it can narrow
    /// that, how the bands of its Mix are told apart (`BAND_SPLIT`), if it
    /// has them, then what it sends, and where its sidechains come from
    /// (`send`).
    pub params: &'static [Param],
    /// How many of them are its sound: the plugin's own, and the
    /// bands. The rest are how it sits in a project.
    pub own: usize,
    /// Whether it is a sender and nothing else.
    pub sender: bool,
    pub meters: &'static [Param],
    pub assets: &'static [Asset],
    /// The themes it ships as its own, the first the one it opens in.
    pub themes: &'static [&'static str],
    /// Channels of each sidechain input, 0 for none.
    pub key_in: u32,
    /// How many sidechain inputs, 0 for none.
    pub keys: u32,
    /// What kind of thing it is, for a host's menus.
    pub category: Category,
    /// Brings a project an earlier release saved up to this one.
    pub reopened: Reopened,
    /// Puts a sound through a copy of it made for that (`look`).
    pub try_out: TryOut,
    /// What its presets carry beside the settings.
    pub carries: Option<Carries>,
}

// The most settings a plugin may have, the kit's with them.
const MOST_ROWS: usize = 1024;

// How many sidechains: none for a plugin that takes no sound in.
const fn keys_of<P: Plugin>() -> u32 {
    match (P::INFO.audio_in, P::KEY_IN) {
        (0, _) | (_, 0) => 0,
        _ if P::KEYS > 1 => P::KEYS,
        _ => 1,
    }
}

// Whether two keys are one: `==` is not for constants.
const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut k = 0;
    while k < a.len() && k < b.len() && a[k] == b[k] {
        k += 1;
    }
    k == a.len() && k == b.len()
}

/// How many settings the bands in front of what `P` follows are: none
/// for one that cannot narrow what it follows.
pub(crate) const fn key_rows<P: Plugin>() -> usize {
    let mut k = 0;
    while k < P::PARAMS.len() {
        if same(P::PARAMS[k].key, KEY_FROM) {
            return KEY_ROWS;
        }
        k += 1;
    }
    0
}

// Where the setting with this key is among a plugin's own.
const fn own_at<P: Plugin>(key: &str) -> Option<usize> {
    let mut k = 0;
    while k < P::PARAMS.len() {
        if same(P::PARAMS[k].key, key) {
            return Some(k);
        }
        k += 1;
    }
    None
}

// Where `kit::BAND_SPLIT` is among all of a plugin's settings, if its Mix can
// be set by band: after its own and the bands in front of what it follows.
pub(crate) const fn split_at<P: Plugin>() -> Option<usize> {
    match own_at::<P>(BANDS) {
        Some(_) => Some(P::PARAMS.len() + key_rows::<P>()),
        None => None,
    }
}

// The same three, worked out once for each plugin.
struct ByBand<P>(std::marker::PhantomData<P>);

impl<P: Plugin> ByBand<P> {
    const MIX: Option<usize> = own_at::<P>(MIX);
    const FIRST: Option<usize> = own_at::<P>(BANDS);
    const SPLIT: Option<usize> = split_at::<P>();
}

/// What `P`'s Mix is set to, by band or not, from its settings as they come
/// to `Plugin::settle` and `Plugin::latency_key`. It has how the bands are to
/// be told apart as well, so what it says of latency
/// (`BandMix::latency_ms`) is right: a plugin reads it with this in both.
/// The Mix a block asks for needs only `BandMix::read`.
pub fn mix_by_band<P: Plugin>(settings: &[f64]) -> BandMix {
    let at = |i: usize| P::PARAMS[i].plain(settings[i]) as f32;
    match (ByBand::<P>::MIX, ByBand::<P>::FIRST) {
        (Some(mix), Some(first)) => BandMix {
            at_once: ByBand::<P>::SPLIT
                .and_then(|i| settings.get(i))
                .is_some_and(|split| *split > 0.5),
            ..BandMix::read(at, mix, first)
        },
        (Some(mix), None) => BandMix::plain(at(mix) / 100.0),
        _ => BandMix::plain(1.0),
    }
}

// A plugin's settings with the kit's own after them. They are laid in
// `LONG` rows, as a constant's length cannot be worked out from `P`.
struct Rows<P, const LONG: usize>(std::marker::PhantomData<P>);

impl<P: Plugin, const LONG: usize> Rows<P, LONG> {
    const KEYED: usize = P::PARAMS.len() + key_rows::<P>();
    const OWN: usize = Self::KEYED + split_at::<P>().is_some() as usize;
    const COUNT: usize = Self::OWN + send::rows(keys_of::<P>() as usize);
    const ALL: [Param; LONG] = {
        let mut all = [send::row(0, false, 0); LONG];
        let mut k = 0;
        while k < Self::COUNT && k < LONG {
            all[k] = if k < P::PARAMS.len() {
                P::PARAMS[k]
            } else if k < Self::KEYED {
                eq::key_row(k - P::PARAMS.len())
            } else if k < Self::OWN {
                band_split()
            } else {
                send::row(k - Self::OWN, P::SENDER, keys_of::<P>() as usize)
            };
            k += 1;
        }
        all
    };
    const SLICE: &'static [Param] = {
        let all: &'static [Param; LONG] = &Self::ALL;
        match Self::COUNT <= LONG {
            true => all.split_at(Self::COUNT).0,
            false => &[],
        }
    };
}

const fn rows<P: Plugin>() -> &'static [Param] {
    match Rows::<P, 64>::COUNT {
        0..=64 => Rows::<P, 64>::SLICE,
        65..=128 => Rows::<P, 128>::SLICE,
        129..=MOST_ROWS => Rows::<P, MOST_ROWS>::SLICE,
        _ => panic!("more settings than there is room for"),
    }
}

impl Spec {
    pub const fn of<P: Plugin>() -> Self {
        Self {
            info: P::INFO,
            params: rows::<P>(),
            own: Rows::<P, 64>::OWN,
            sender: P::SENDER,
            meters: P::METERS,
            assets: P::ASSETS,
            themes: P::THEMES,
            key_in: match P::INFO.audio_in {
                0 => 0,
                _ => P::KEY_IN,
            },
            keys: keys_of::<P>(),
            category: P::CATEGORY,
            reopened: P::reopened,
            try_out: crate::look::try_out::<P>,
            carries: P::CARRIES,
        }
    }

    /// Those of `parts` that a preset carries: `None` for a plugin
    /// whose presets are its settings, and where there are none.
    pub fn carried(&self, parts: &Parts) -> Option<Parts> {
        let takes = self.carries?.takes;
        let mut carried = parts.clone();
        for (name, _) in parts.iter().filter(|(name, _)| !takes(name, parts)) {
            carried.remove(name);
        }
        (!carried.is_empty()).then_some(carried)
    }

    /// What is in those, in words: nothing where there are none.
    pub fn carried_words(&self, parts: &Parts) -> String {
        let words = self.carries.zip(self.carried(parts));
        words.map_or(String::new(), |(how, carried)| (how.words)(&carried))
    }

    /// Settings and meters together.
    pub fn total(&self) -> usize {
        self.params.len() + self.meters.len()
    }

    /// The setting or meter at `index`: settings first, then meters.
    pub fn row(&self, index: usize) -> Option<&'static Param> {
        self.params
            .get(index)
            .or_else(|| self.meters.get(index.checked_sub(self.params.len())?))
    }

    pub fn rows(&self) -> impl Iterator<Item = &'static Param> {
        self.params.iter().chain(self.meters)
    }

    /// The index of the setting or meter a host knows as `id`.
    pub fn index_of(&self, id: u32) -> Option<usize> {
        self.rows().position(|p| p.id == id)
    }

    /// The index of the setting alone a host knows as `id`.
    pub fn setting_of(&self, id: u32) -> Option<usize> {
        self.params.iter().position(|p| p.id == id)
    }

    pub fn by_id(&self, id: u32) -> Option<&'static Param> {
        self.rows().find(|p| p.id == id)
    }

    pub fn by_key(&self, key: &str) -> Option<&'static Param> {
        self.rows().find(|p| p.key == key)
    }

    /// Every setting at its default, normalized.
    pub fn defaults(&self) -> Vec<f64> {
        self.params.iter().map(Param::default_norm).collect()
    }

    /// Every setting as it is where what was saved says nothing of it,
    /// normalized.
    pub fn unsaid(&self) -> Vec<f64> {
        self.params.iter().map(Param::unsaid_norm).collect()
    }

    /// What is wrong with the spec, if anything: a host would trip on
    /// each of these, or a later build would break saved projects.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let rows: Vec<_> = self.rows().collect();
        for (i, p) in rows.iter().enumerate() {
            if rows[..i].iter().any(|q| q.id == p.id) {
                out.push(format!("{}: id {} is used twice", p.key, p.id));
            }
            if rows[..i].iter().any(|q| q.key == p.key) {
                out.push(format!("{}: key is used twice", p.key));
            }
            if p.key.is_empty() || p.title.is_empty() {
                out.push(format!("id {}: needs a key and a title", p.id));
            }
            // What a project says of a setting beside its value is told
            // by the top of its id (`crate::state`).
            if !p.read_only() && p.id > 0x00FF_FFFF {
                out.push(format!(
                    "{}: id {} is past what a setting may have",
                    p.key, p.id
                ));
            }
            // And a choice is found again by what it is called.
            let mut sums: Vec<_> = p
                .choices()
                .iter()
                .map(|name| crate::name_sum(name))
                .collect();
            sums.sort_unstable();
            if sums.windows(2).any(|two| two[0] == two[1]) {
                out.push(format!("{}: two of its choices are called the same", p.key));
            }
            let starts = [("default", Some(p.default)), ("before", p.before)];
            for (what, at) in starts {
                let Some(at) = at.filter(|_| !p.read_only()) else {
                    continue;
                };
                if (p.plain(p.normalized(at)) - at).abs() > 1e-6 {
                    out.push(format!("{}: {what} {at} is not a value it can hold", p.key));
                }
            }
        }
        let bands = |p: &Param| {
            p.id & !0xff == KEY_IDS && p.group == "Followed"
                || p.id == BAND_SPLIT_ID && p.key == BAND_SPLIT
        };
        let own = self.params.iter().take(self.own).chain(self.meters);
        let kits = |p: &&Param| [send::SEND_IDS, KEY_IDS, BAND_SPLIT_ID].contains(&(p.id & !0xff));
        for p in own.filter(|p| !bands(p)).filter(kits) {
            out.push(format!("{}: id {} is one of the kit's", p.key, p.id));
        }
        for p in self.params.iter().filter(|p| p.read_only()) {
            out.push(format!("{}: a meter among the settings", p.key));
        }
        for p in self.meters.iter().filter(|p| !p.read_only()) {
            out.push(format!("{}: a setting among the meters", p.key));
        }
        let info = self.info;
        if info.vst3_processor == info.vst3_controller {
            out.push("the VST3 processor and controller share a class id".into());
        }
        if !info.clap_id.contains('.') || info.clap_id.contains(' ') {
            out.push(format!("CLAP id {:?} is not reverse-domain", info.clap_id));
        }
        if info.audio_out == 0 {
            out.push("no audio output".into());
        }
        if info.role == Role::Instrument && !info.midi_in {
            out.push("an instrument that takes no notes".into());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_editor_opens_a_fifth_larger_than_it_is_laid_out_for() {
        assert_eq!(opens_at((820, 500)), (984, 600));
        assert_eq!(opens_at((820, 536)), (984, 643));
    }
}
