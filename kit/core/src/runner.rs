//! Runs a plugin a block at a time, whatever the host: the format
//! crates and the tests all go through `Runner`. It owns the buffers,
//! so a plugin's input and output never alias, and it cuts a block
//! longer than the host promised into pieces that fit.

use crate::eq::{KEY_BAND_SETTINGS, KEY_BANDS, KEY_SIDE_AT, KEY_WALL_AT};
use crate::keep::{Keep, Made};
use crate::level;
use crate::loud::{Loud, asked_db};
use crate::plugin::key_rows;
use crate::send::{self, Post};
use crate::side::Back;
use crate::{Around, BANDS, EqSet, KEY_HEAR, Less, Param, Plugin, Scope, Spec, Wants};
use kit_dsp::{
    Alone, BandMix, Bands, EQ_WALL, EqBand, EqShape, FollowBands, OF_LEFT, OF_RIGHT, Part, Tap,
};
use std::any::Any;
use std::sync::Arc;

/// MIDI messages a block may carry each way; more are dropped.
pub const EVENTS: usize = 1024;

/// A MIDI 1.0 message at a sample of its block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub offset: u32,
    pub data: [u8; 3],
}

/// Where the host's transport stood at the start of a block.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Transport {
    pub playing: bool,
    pub tempo: Option<f64>,
    /// Quarter notes from the project's start.
    pub beats: Option<f64>,
    /// Samples from the project's start.
    pub sample: Option<i64>,
    /// Beats in a bar over the note that is one beat, as 6/8.
    pub signature: Option<(u16, u16)>,
    /// Where the bar the block begins in began, in quarter notes from
    /// the project's start.
    pub bar: Option<f64>,
    /// How many bars the song had before that one, by the host's own
    /// count: only a CLAP is ever told. `bars` has the best there is
    /// to be had either way.
    pub bar_number: Option<i32>,
    /// Whether the host goes round its loop.
    pub looping: bool,
    /// Where the loop starts and ends, in quarter notes from the
    /// project's start, whether or not the host goes round it. Never
    /// one that ends where it starts or before.
    pub cycle: Option<(f64, f64)>,
    /// Whether the host is recording, which is how a plugin that
    /// keeps takes knows one began.
    pub recording: bool,
    /// The scale the song is in, once the host has sent one: only a
    /// VST3 is ever sent one, by its event input, and few hosts do. The
    /// last sent holds until another is, from the start of the block it
    /// came in.
    pub scale: Option<Scale>,
    /// How many pictures a second the project is at, for sound that
    /// goes to one. Only a VST3 is ever told.
    pub frames: Option<Frames>,
    /// The clock of the machine at the block's first sample, in
    /// nanoseconds from no moment in particular. Only a VST3 is ever
    /// told.
    pub clock: Option<i64>,
}

/// How many pictures there are to a second, as a host tells of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frames {
    pub a_second: u32,
    /// Whether it is a thousandth part slower than that, as 24 is
    /// 23.976.
    pub pulled_down: bool,
    /// Whether two numbers are left out each minute, so that the count
    /// keeps up with the clock.
    pub drops: bool,
}

impl Frames {
    /// The rate as it runs.
    pub fn rate(&self) -> f64 {
        let slower = if self.pulled_down {
            1000.0 / 1001.0
        } else {
            1.0
        };
        self.a_second as f64 * slower
    }
}

/// A scale as a host tells of one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scale {
    /// The root's pitch class, C as 0.
    pub root: u8,
    /// Its notes as semitones above the root, a bit to each, the root
    /// the first. Never without the root.
    pub steps: u16,
}

impl Transport {
    // How long a bar is, in quarter notes.
    fn bar_long(&self) -> Option<f64> {
        let (top, under) = self.signature?;
        (top > 0 && under > 0).then(|| top as f64 * 4.0 / under as f64)
    }

    /// How many bars the song has had before this one: the host's own
    /// count where it gives one, and otherwise what it would be had
    /// the time signature been the same all along, which is wrong in a
    /// song where it changed. For which bar of a phrase this is, that
    /// is often still enough.
    pub fn bars(&self) -> Option<i32> {
        self.bar_number.or_else(|| {
            let long = self.bar_long()?;
            Some((self.bar_start()? / long).round() as i32)
        })
    }

    /// Where this bar began: as the host says, and otherwise by the
    /// time signature, with the same caution as `bars`.
    pub fn bar_start(&self) -> Option<f64> {
        self.bar.or_else(|| {
            let long = self.bar_long()?;
            Some((self.beats? / long).floor() * long)
        })
    }

    /// Where it stands `frames` later at `rate`: what a piece of a
    /// block is told when the block is longer than the host promised.
    /// A host that gives its place but no tempo is taken at its word
    /// for the whole block.
    fn after(self, frames: usize, rate: f32) -> Self {
        self.moved(frames as i64, rate)
    }

    /// Where it stood `frames` ago, had it been playing until now.
    fn before(self, frames: usize, rate: f32) -> Self {
        self.moved(-(frames as i64), rate)
    }

    fn moved(self, frames: i64, rate: f32) -> Self {
        let on = match (self.playing, self.tempo) {
            (true, Some(tempo)) if tempo.is_finite() => {
                frames as f64 * tempo / (60.0 * rate as f64)
            }
            _ => 0.0,
        };
        let beats = self.beats.map(|beats| beats + on);
        // On into the next bar or back into one before, if it is known
        // how long one is.
        let more = match (beats, self.bar, self.bar_long()) {
            (Some(beats), Some(bar), Some(long)) => {
                let bars = ((beats - bar) / long).floor();
                let bars = if frames < 0 {
                    bars.min(0.0)
                } else {
                    bars.max(0.0)
                };
                (bars, bars * long)
            }
            _ => (0.0, 0.0),
        };
        Self {
            sample: self.sample.map(|s| s + frames),
            beats,
            bar: self.bar.map(|bar| bar + more.1),
            bar_number: self.bar_number.map(|n| n.saturating_add(more.0 as i32)),
            clock: self
                .clock
                .map(|at| at + (frames as f64 * 1e9 / rate as f64) as i64),
            ..self
        }
    }
}

/// One block, as `Plugin::process` sees it.
pub struct Block<'a> {
    frames: usize,
    ins: &'a [Vec<f32>],
    keys: &'a [Vec<f32>],
    key_in: usize,
    outs: &'a mut [Vec<f32>],
    params: &'a [f64],
    read: &'a [f32],
    spec: &'static [Param],
    out: &'a mut Vec<Event>,
    meters: &'a mut [f64],
    told: &'static [Param],
    followed: &'a mut [f32],
    around: [Option<&'a Around>; 2],
    written: u64,
    hearing: u32,
    guarded: Option<&'a Arc<Tap>>,
    scope: Option<&'a Scope>,
    // Where the bands in front of what is followed start, if it has
    // them.
    bands: Option<usize>,
    kept: Option<&'a (dyn Any + Send + Sync)>,
    kept_is_new: bool,
    back: Option<&'a Back>,
    /// Notes and controllers in, in order of their offsets.
    pub events: &'a [Event],
    pub transport: Transport,
    pub rate: f32,
}

impl Block<'_> {
    pub fn frames(&self) -> usize {
        self.frames
    }

    /// What `Plugin::build` last made of the parts kept with the
    /// project, if it made a `T`. To read, never to change.
    pub fn kept<T: Any>(&self) -> Option<&T> {
        self.kept?.downcast_ref()
    }

    /// Sends `message` to the plugin's own side off the audio thread
    /// (`Side::heard`), whole or not at all: `false` when there is no
    /// room left of `Plugin::BACK`, or the plugin has no side. Never
    /// waits and never allocates.
    pub fn send_back(&self, message: &[u8]) -> bool {
        self.back.is_some_and(|back| back.send(message))
    }

    /// Whether this is the first block to see what `kept` gives: the
    /// moment to take up a new pattern or forget what the old one had
    /// started.
    pub fn kept_is_new(&self) -> bool {
        self.kept_is_new
    }

    /// Input channels this block has; an instrument's has none.
    pub fn inputs(&self) -> usize {
        self.ins.len()
    }

    pub fn outputs(&self) -> usize {
        self.outs.len()
    }

    /// Input channel `ch`; a mono input answers for every channel.
    pub fn input(&self, ch: usize) -> &[f32] {
        match self.ins.get(ch).or(self.ins.last()) {
            Some(buf) => &buf[..self.frames],
            None => &[],
        }
    }

    /// Sidechain channel `ch`, for a plugin with `KEY_IN`: what the
    /// host has routed to it, silent if nothing is. A mono sidechain
    /// answers for every channel. `None` for a plugin without one.
    pub fn key(&self, ch: usize) -> Option<&[f32]> {
        self.key_of(0, ch)
    }

    /// Channel `ch` of sidechain `input`, counted from nought, for
    /// a plugin with more than one (`Plugin::KEYS`). As `key`.
    pub fn key_of(&self, input: usize, ch: usize) -> Option<&[f32]> {
        let width = self.key_in.max(1);
        let all = self.keys.get(input * width..(input + 1) * width)?;
        let buf = all.get(ch).or(all.last())?;
        Some(&buf[..self.frames])
    }

    /// The band of the equaliser `set` the editor wants heard alone,
    /// counted from nought, for `kit_dsp::Eq::hear`: `None` is the
    /// whole sound. Never a setting (`Scope::hear`).
    pub fn hearing(&self, set: EqSet) -> Option<usize> {
        let (which, band) = ((self.hearing >> 8) & 0xff, (self.hearing & 0xff) as usize);
        let own = match set {
            EqSet::Key => HEARS_KEY,
            other => other as u32 + 1,
        };
        (which == own && band >= 1).then(|| band - 1)
    }

    /// Whether the editor wants to hear only what the guard for bass on
    /// the sides takes from them, for `kit_dsp::MidSide::make_up`.
    /// Never a setting (`Scope::hear`).
    pub fn hearing_guard(&self) -> bool {
        (self.hearing >> 8) & 0xff == HEARS_GUARD
    }

    /// Where an editor sees the two halves as they go into the guard for
    /// bass on the sides, for `kit_dsp::MidSide::watch`: nothing in a
    /// render, which nobody is looking at.
    pub fn guarded(&self) -> Option<&Arc<Tap>> {
        self.guarded
    }

    /// Whether what the editor wants heard is not the sound round
    /// that band but only what the band adds or takes away, for
    /// `kit_dsp::Eq::hear_how`.
    pub fn hearing_change(&self) -> bool {
        self.hearing & HEARS_CHANGE != 0
    }

    /// Whether it is what that band goes by as it follows the level, for
    /// `kit_dsp::Eq::hear_ear`.
    pub fn hearing_ear(&self) -> bool {
        self.hearing & HEARS_EAR != 0
    }

    /// Whether it is the sound as it came in, before any band, for
    /// `kit_dsp::Eq::hear_in`.
    pub fn hearing_in(&self) -> bool {
        self.hearing & HEARS_IN != 0
    }

    /// The bands the person has put in front of what the plugin
    /// follows, for `kit_dsp::Follow::shape`, and the one of them their
    /// editor wants heard alone. They are the kit's own settings, there
    /// for any plugin with `kit::key_from`.
    pub fn followed_bands(&self) -> FollowBands {
        let bands: [EqBand; KEY_BANDS] = std::array::from_fn(|n| {
            let first = self.bands.map(|bands| bands + n * KEY_BAND_SETTINGS);
            let at = |k: usize| match (first, k < KEY_BAND_SETTINGS) {
                (Some(first), true) => self.value(first + k),
                _ => 0.0,
            };
            let band = EqBand::read(at, 0, 0.0);
            // Only a cut can be a wall: left on under another shape, it
            // is nothing to it.
            let cut = matches!(band.shape, EqShape::LowCut | EqShape::HighCut);
            let walled = cut && self.bands.is_some_and(|b| self.on(b + KEY_WALL_AT + n));
            EqBand {
                slope: if walled { EQ_WALL } else { band.slope },
                ..band
            }
        });
        FollowBands {
            bands,
            alone: self.hearing(EqSet::Key),
        }
    }

    /// The part of what it follows that the plugin is to listen to, for
    /// `kit_dsp::Follow::set`: `chosen`, which is what the plugin's own
    /// setting says (`kit::key_of`, `kit::key_half`), or one side alone
    /// where the person has asked for that. The setting for it is the
    /// kit's own, there for any plugin with `kit::key_from`.
    pub fn followed_part(&self, chosen: usize) -> usize {
        match self.bands.map_or(0, |b| self.choice(b + KEY_SIDE_AT)) {
            1 => OF_LEFT,
            2 => OF_RIGHT,
            _ => chosen,
        }
    }

    /// For a plugin with a sidechain: sample `i` of the one sound it
    /// follows, before `kit_dsp::Follow`'s edges (`Followed::raw`),
    /// for the editor's picture of what there is to follow.
    #[inline]
    pub fn follow(&mut self, i: usize, raw: f32) {
        if let Some(slot) = self.followed.get_mut(i) {
            *slot = raw;
        }
    }

    /// For a plugin with an equaliser either side of what it does
    /// (`EqSet::Before` and `After`): what goes into one of them at
    /// sample `i` and what comes out of it, a left and a right of
    /// each, for the picture behind its curve. Only the plugin knows
    /// them, and the two have to be of one moment. The one equaliser
    /// of a plugin that is nothing else needs no telling: it is what
    /// came in and what goes out.
    #[inline]
    pub fn around(&self, set: EqSet, i: usize, before: (f32, f32), after: (f32, f32)) {
        let kept = match set {
            EqSet::Main | EqSet::Key => None,
            EqSet::Before => self.around[0],
            EqSet::After => self.around[1],
        };
        if let Some(kept) = kept {
            kept.write(self.written + i as u64, before, after);
        }
    }

    /// The band of the equaliser `set` whose level the editor shows
    /// beside its threshold, counted from nought: once a block, what it
    /// hears (`kit_dsp::Eq::heard_db`) goes to `heard_level`. `None` while
    /// nobody looks, and in a render.
    pub fn levelled(&self, set: EqSet) -> Option<usize> {
        self.scope?.watches_level(set)
    }

    /// How loud what that band listens to is, in dB as its threshold is.
    pub fn heard_level(&self, db: Option<f32>) {
        if let (Some(scope), Some(db)) = (self.scope, db) {
            scope.heard_level(db);
        }
    }

    /// Where that band's threshold has got to, for one that finds its own
    /// (`kit_dsp::Eq::threshold_db`), and `None` for any other.
    pub fn found_level(&self, db: Option<f32>) {
        if let Some(scope) = self.scope {
            scope.found_level(db);
        }
    }

    /// How loud what came in and what goes out are, as `kit_dsp::Match` has
    /// them (`Match::powers`), for an editor to set a level by once.
    /// Nothing while nobody looks, and in a render.
    pub fn matched(&self, powers: Option<[f32; 2]>) {
        if let Some(scope) = self.scope {
            scope.matched(powers);
        }
    }

    /// Output channel `ch`, silent until written.
    pub fn output(&mut self, ch: usize) -> &mut [f32] {
        &mut self.outs[ch][..self.frames]
    }

    /// The sidechain's channel `ch` beside `Block::io`'s pair, for a
    /// plugin that reads it while it writes; empty without one.
    pub fn keyed_io(&mut self, ch: usize) -> (&[f32], &[f32], &mut [f32]) {
        let frames = self.frames;
        fn of(bufs: &[Vec<f32>], ch: usize, frames: usize) -> &[f32] {
            match bufs.get(ch).or(bufs.last()) {
                Some(buf) => &buf[..frames],
                None => &[],
            }
        }
        (
            of(self.ins, ch, frames),
            of(&self.keys[..self.key_in.min(self.keys.len())], ch, frames),
            &mut self.outs[ch][..frames],
        )
    }

    /// The same for sidechain `input`, counted from nought, of a
    /// plugin with more than one (`Plugin::KEYS`).
    pub fn keyed_io_of(&mut self, input: usize, ch: usize) -> (&[f32], &[f32], &mut [f32]) {
        let frames = self.frames;
        let width = self.key_in.max(1);
        let key = self
            .keys
            .get(input * width..(input + 1) * width)
            .and_then(|all| all.get(ch).or(all.last()));
        (
            match self.ins.get(ch).or(self.ins.last()) {
                Some(buf) => &buf[..frames],
                None => &[],
            },
            match key {
                Some(buf) => &buf[..frames],
                None => &[],
            },
            &mut self.outs[ch][..frames],
        )
    }

    /// Channel `ch` in and out together.
    pub fn io(&mut self, ch: usize) -> (&[f32], &mut [f32]) {
        let input = match self.ins.get(ch).or(self.ins.last()) {
            Some(buf) => &buf[..self.frames],
            None => &[],
        };
        (input, &mut self.outs[ch][..self.frames])
    }

    /// Setting `index` as the host holds it, 0 to 1.
    pub fn norm(&self, index: usize) -> f64 {
        self.params.get(index).copied().unwrap_or(0.0)
    }

    /// Setting `index` in its own terms.
    pub fn value(&self, index: usize) -> f32 {
        self.read.get(index).copied().unwrap_or(0.0)
    }

    /// Whether any setting from `first` on is not what `was` has for it,
    /// which has it from then on. For what is worked out of many settings
    /// and only when one has moved: a block where none has costs next to
    /// nothing. Begin with what no setting is, `f64::NAN`.
    pub fn moved(&self, first: usize, was: &mut [f64]) -> bool {
        let mut moved = false;
        each_moved(self.params.get(first..).unwrap_or(&[]), was, |_, _| {
            moved = true;
        });
        moved
    }

    /// Which choice a list is on.
    pub fn choice(&self, index: usize) -> usize {
        self.spec
            .get(index)
            .map_or(0, |p| p.index(self.norm(index)))
    }

    /// Whether a switch is on. Hear (`kit::key_hear`) is for as long as
    /// one of the bands in front of what is followed is heard alone.
    pub fn on(&self, index: usize) -> bool {
        let hears = |p: &Param| p.key == KEY_HEAR && self.hearing(EqSet::Key).is_some();
        self.choice(index) > 0 || self.spec.get(index).is_some_and(hears)
    }

    /// Sends a MIDI message out at `offset`. Past `EVENTS` in a block
    /// it is dropped rather than allocate.
    pub fn send(&mut self, offset: usize, data: [u8; 3]) {
        if self.out.len() < self.out.capacity() {
            let offset = offset.min(self.frames.saturating_sub(1)) as u32;
            self.out.push(Event { offset, data });
        }
    }

    /// Reports meter `index` for this block, 0 to 1, and past 1 for a
    /// level over full scale (`level::to_fraction`).
    pub fn meter(&mut self, index: usize, value: f64) {
        if let (Some(slot), Some(row)) = (self.meters.get_mut(index), self.told.get(index)) {
            *slot = row.told(value);
        }
    }
}

// A new plugin, off the stack. It is on it for a moment as it is made,
// which is why this is never part of what calls it: one that holds
// others makes them as it is prepared, each on what is left of the
// host's stack, and all of them held there at once was more than a
// host has.
#[inline(never)]
fn made<P: Plugin>() -> Box<P> {
    Box::new(P::new())
}

pub struct Runner<P: Plugin> {
    // Off the stack: see `made`.
    plugin: Box<P>,
    rate: f32,
    max: usize,
    ins: Vec<Vec<f32>>,
    keys: Vec<Vec<f32>>,
    outs: Vec<Vec<f32>>,
    /// Every setting, normalized; the host side writes, `run` reads.
    pub params: Vec<f64>,
    // Each setting as it was last read, and what that is in its own terms:
    // worked out again only when it has moved, since that takes a power
    // and a plugin may have hundreds, asked for in every small block.
    was: Vec<f64>,
    read: Vec<f32>,
    pending: Vec<Event>,
    piece: Vec<Event>,
    sent: Vec<Event>,
    meters: Vec<f64>,
    /// What a plugin with a sidechain says it follows (`Block::follow`);
    /// empty for one without.
    followed: Vec<f32>,
    /// The setting that is the bypass, if the plugin has one.
    bypass: Option<usize>,
    /// How much of what goes out is the sound that came in: 0 with
    /// the plugin on, 1 once bypassed, and between while it fades.
    dry: f32,
    /// How far `dry` moves in a sample.
    fade: f32,
    /// Where the sound is copied for an editor to draw, if anywhere.
    scope: Option<Arc<Scope>>,
    /// Where what the plugin builds of its kept parts arrives from,
    /// and the one being read now.
    keep: Option<Arc<Keep>>,
    /// Where `Block::send_back` sends to, for a plugin with a side.
    back: Option<Arc<Back>>,
    kept: Option<Arc<Made>>,
    kept_is_new: bool,
    /// The sound that came in, kept as long as the plugin is late, so
    /// that what is faded to in bypass lines up with what it made.
    lag: Vec<Vec<f32>>,
    lag_at: usize,
    /// The sound that came in, and what was played with it, kept as
    /// long as a sidechain another sends is waited for (`send`).
    held: Vec<Vec<f32>>,
    held_at: usize,
    held_notes: Vec<(u64, Event)>,
    /// What goes out, held back for those that wait for what is sent,
    /// which was taken before this. The host starts this that much
    /// sooner for it, or waits with the rest: either way it is there.
    owed: Vec<Vec<f32>>,
    fine_owed: Vec<Vec<f64>>,
    owed_at: usize,
    owed_notes: Vec<(u64, Event)>,
    heard: u64,
    /// For a host that gives its sound in doubles (`run_fine`): the
    /// block as it came, held back as `lag` is, and what goes out.
    fine: Vec<Vec<f64>>,
    fine_lag: Vec<Vec<f64>>,
    fine_held: Vec<Vec<f64>>,
    fine_out: Vec<Vec<f64>>,
    rendering: bool,
    /// What decided its latency when it was last prepared
    /// (`Scope::asks`).
    settled: u64,
    /// What sends its sound to others and takes theirs, once there is
    /// a `Scope` to say to whom.
    post: Option<Post>,
    /// Where the bands of its Mix start among the settings, if it has
    /// them, and what one of them heard alone is made with.
    bands: Option<usize>,
    alone: Alone,
    /// Takes the sound that came in from what goes out, for only what
    /// the plugin changes to be heard.
    less: Less,
    // What came in, turned as a Mix by band with no latency turns it.
    turned: Box<Bands>,
    turns: bool,
    /// Turns what an editor hears alone up or down.
    loud: Loud,
}

/// What stands for the bands of the Mix in what an editor asks to hear
/// alone (`Scope::hear`), after the three equalisers.
pub const HEARS_MIX: u32 = 4;
/// And for the bands in front of what a plugin follows. One of them
/// asked for turns Hear on for as long, since it is played by it.
pub const HEARS_KEY: u32 = 5;
/// And for what the guard for bass on the sides takes from them, which
/// has no bands: any band asked for is all of it.
pub const HEARS_GUARD: u32 = 6;
/// Put with the Mix's, only what is changed is wanted: of the band, or of the
/// whole sound where no band is asked for.
pub const HEARS_CHANGE: u32 = 0x1_0000;
/// Put with an equaliser's, what the band goes by as it follows the level is
/// wanted.
pub const HEARS_EAR: u32 = 0x2_0000;
/// Put with an equaliser's, the sound as it came in is wanted there, before
/// any band has changed it.
pub const HEARS_IN: u32 = 0x4_0000;

/// What a host's sound comes in: singles or doubles. A format's
/// wrapper is written once for both and this picks the runner's way.
pub trait Sample: Copy + Default + 'static {
    fn run<P: Plugin>(
        runner: &mut Runner<P>,
        frames: usize,
        transport: Transport,
        read: impl FnMut(usize, usize, &mut [Self]),
        write: impl FnMut(usize, usize, &[Self]),
        send: impl FnMut(Event),
    );
}

impl Sample for f32 {
    fn run<P: Plugin>(
        runner: &mut Runner<P>,
        frames: usize,
        transport: Transport,
        read: impl FnMut(usize, usize, &mut [Self]),
        write: impl FnMut(usize, usize, &[Self]),
        send: impl FnMut(Event),
    ) {
        runner.run(frames, transport, read, write, send)
    }
}

impl Sample for f64 {
    fn run<P: Plugin>(
        runner: &mut Runner<P>,
        frames: usize,
        transport: Transport,
        read: impl FnMut(usize, usize, &mut [Self]),
        write: impl FnMut(usize, usize, &[Self]),
        send: impl FnMut(Event),
    ) {
        runner.run_fine(frames, transport, read, write, send)
    }
}

/// Which of a test's channels feeds channel `ch` of a plugin whose own
/// input has `main` channels: a narrower input answers for all of
/// them, and what is past them is the sidechain, silent if not given.
pub fn source(input: &[Vec<f32>], main: usize, ch: usize) -> Option<&Vec<f32>> {
    match ch < main {
        true => input
            .get(ch)
            .or(input.len().min(main).checked_sub(1).map(|i| &input[i])),
        false => input.get(ch),
    }
}

/// The loudest a sample that comes in is taken to mean anything: 120 dB
/// over full scale.
const LOUDEST: f32 = 1e6;

// Not so of what is no number.
fn is_sound(x: f32) -> bool {
    x.abs() <= LOUDEST
}

// Brings `was` up to `is`, and says which were not the same, and what they
// are now. They are looked at a handful at a time, which a processor does
// side by side: nearly always none has moved, and a plugin with hundreds of
// settings asks in every block of sixteen samples.
fn each_moved(is: &[f64], was: &mut [f64], mut moved: impl FnMut(usize, f64)) {
    const AT_ONCE: usize = 16;
    let chunks = is.chunks(AT_ONCE).zip(was.chunks_mut(AT_ONCE));
    for (n, (is, was)) in chunks.enumerate() {
        let apart = |(is, was): (&f64, &f64)| is.to_bits() ^ was.to_bits();
        if is.iter().zip(&*was).map(apart).fold(0, |a, b| a | b) == 0 {
            continue;
        }
        for (k, (is, was)) in is.iter().zip(was).enumerate() {
            if is.to_bits() != was.to_bits() {
                *was = *is;
                moved(n * AT_ONCE + k, *is);
            }
        }
    }
}

// Has silence in place of every sample that is no number, or is past
// all sense. One of them, from whatever plays before this, would stay
// for good in all that remembers what it heard.
fn only_sound(buf: &mut [f32]) {
    for x in buf {
        *x = if is_sound(*x) { *x } else { 0.0 };
    }
}

// Swaps each block with what was put in its ring as long ago as the
// ring is long.
fn swap<T>(rings: &mut [Vec<T>], blocks: &mut [Vec<T>], from: usize, n: usize) {
    for (ring, buf) in rings.iter_mut().zip(blocks.iter_mut()) {
        let mut at = from;
        for sample in buf[..n].iter_mut() {
            std::mem::swap(&mut ring[at], sample);
            at = if at + 1 == ring.len() { 0 } else { at + 1 };
        }
    }
}

/// How long going into and out of bypass takes: long enough not to
/// click, short enough to feel like a switch.
pub const BYPASS_FADE_SECONDS: f32 = 0.01;

impl<P: Plugin> Runner<P> {
    /// A prepared plugin. Allocates, so never on the audio thread.
    pub fn new(rate: f32, max_block: usize) -> Self {
        Self::joined(rate, max_block, None)
    }

    /// A prepared plugin, joined to what its side holds in common
    /// with it (`Desk::common`), where it has a side that does.
    pub fn joined(rate: f32, max_block: usize, common: Option<&crate::Common>) -> Self {
        let max = max_block.max(1);
        let mut plugin = made::<P>();
        if let Some(common) = common {
            plugin.join(common);
        }
        let params = Spec::of::<P>().defaults();
        plugin.settle(&params);
        plugin.prepare(rate, max);
        fn buffers<T: Clone + Default>(n: u32, max: usize) -> Vec<Vec<T>> {
            (0..n).map(|_| vec![T::default(); max]).collect()
        }
        let buffers_of = buffers::<f32>;
        Self {
            plugin,
            rate,
            max,
            ins: buffers_of(P::INFO.audio_in, max),
            keys: buffers_of(Spec::of::<P>().key_in * Spec::of::<P>().keys, max),
            outs: buffers_of(P::INFO.audio_out, max),
            settled: Scope::asks(P::latency_key(&params), 0),
            read: params
                .iter()
                .zip(Spec::of::<P>().params)
                .map(|(norm, param)| param.plain(*norm) as f32)
                .collect(),
            was: params.clone(),
            params,
            pending: Vec::with_capacity(EVENTS),
            piece: Vec::with_capacity(EVENTS),
            sent: Vec::with_capacity(EVENTS),
            meters: vec![0.0; P::METERS.len()],
            followed: vec![0.0; if Spec::of::<P>().key_in > 0 { max } else { 0 }],
            bypass: P::PARAMS.iter().position(Param::is_bypass),
            dry: 0.0,
            fade: 1.0 / (BYPASS_FADE_SECONDS * rate).max(1.0),
            scope: None,
            keep: None,
            back: None,
            kept: None,
            kept_is_new: false,
            lag: Vec::new(),
            lag_at: 0,
            held: Vec::new(),
            held_at: 0,
            held_notes: Vec::with_capacity(EVENTS),
            owed: Vec::new(),
            fine_owed: Vec::new(),
            owed_at: 0,
            owed_notes: Vec::with_capacity(EVENTS),
            heard: 0,
            fine: buffers(P::INFO.audio_in, max),
            fine_lag: Vec::new(),
            fine_held: Vec::new(),
            fine_out: buffers(P::INFO.audio_out, max),
            rendering: false,
            post: None,
            bands: P::PARAMS.iter().position(|p| p.key == BANDS),
            alone: Alone::new(rate, P::INFO.audio_out as usize),
            less: Less::new(rate),
            turned: Box::new(Bands::new(rate, 0)),
            turns: false,
            loud: Loud::new(rate),
        }
        .lagged()
    }

    // Room for the input to wait as long as the plugin is late.
    fn lagged(mut self) -> Self {
        self.keep_lag();
        self
    }

    fn keep_lag(&mut self) {
        let late = self.plugin.latency() as usize;
        self.lag = self.ins.iter().map(|_| vec![0.0; late]).collect();
        self.fine_lag = self.ins.iter().map(|_| vec![0.0; late]).collect();
        self.lag_at = 0;
    }

    /// Tells the plugin the host is rendering to a file, or playing
    /// again, and prepares it afresh. Allocates, so never on the
    /// audio thread.
    pub fn set_rendering(&mut self, on: bool) {
        if on == self.rendering {
            return;
        }
        self.rendering = on;
        self.plugin.rendering(on);
        self.settle();
    }

    // Any setting that has moved since the last block, in its own terms.
    fn reread(&mut self) {
        let (params, read) = (Spec::of::<P>().params, &mut self.read);
        each_moved(&self.params, &mut self.was, |k, norm| {
            read[k] = params[k].plain(norm) as f32;
        });
    }

    /// Prepares the plugin afresh for the settings as they are now in
    /// `params`: its latency may be different after. Allocates, so
    /// never on the audio thread; a host does it between stopping the
    /// plugin and starting it again.
    pub fn settle(&mut self) {
        let later = self.is_later();
        self.plugin.later(later);
        self.plugin.settle(&self.params);
        self.plugin.prepare(self.rate, self.max);
        self.keep_lag();
        self.settle_post();
    }

    // How late the plugin's side says it is.
    fn is_later(&self) -> u32 {
        self.scope.as_ref().map_or(0, |scope| scope.is_later())
    }

    // What is sent and taken, made ready for the settings as they are,
    // and with it how long the sound that comes in is held back for a
    // sidechain to come.
    fn settle_post(&mut self) {
        let (mut waits, mut holds) = (0, 0);
        if let (Some(post), Some(scope)) = (self.post.as_mut(), &self.scope) {
            let (sends, own) = (&scope.sends, self.plugin.latency());
            (waits, holds) = post.reckon(&self.params, self.rendering, self.max, own, sends);
            post.settle(&self.params, waits + own, sends);
        }
        self.held = self.ins.iter().map(|_| vec![0.0; waits as usize]).collect();
        self.fine_held = self.ins.iter().map(|_| vec![0.0; waits as usize]).collect();
        self.held_at = 0;
        self.held_notes.clear();
        self.owed = self
            .outs
            .iter()
            .map(|_| vec![0.0; holds as usize])
            .collect();
        self.fine_owed = self
            .outs
            .iter()
            .map(|_| vec![0.0; holds as usize])
            .collect();
        self.owed_at = 0;
        self.owed_notes.clear();
        let key = self.latency_key();
        self.settled = match &self.scope {
            Some(scope) => scope.asks_now(key),
            None => Scope::asks(key, 0),
        };
        self.tell_latency();
    }

    // What the settings ask for that only a fresh start can give: the
    // plugin's own, and whether a sidechain is waited for at all.
    fn latency_key(&self) -> u32 {
        let sends = self.scope.as_ref().map(|scope| &scope.sends);
        let waits = self.post.as_ref().zip(sends).is_some_and(|(post, sends)| {
            // Asked of each block.
            post.is_waiting(&self.params, self.rendering, sends)
        });
        P::latency_key(&self.params) ^ (waits as u32) << 31
    }

    // How long the sound that comes in is held back before the plugin
    // has it.
    fn waits(&self) -> usize {
        self.held.first().map_or(0, Vec::len)
    }

    /// Whether the settings, or the plugin's side, now ask for a latency
    /// the plugin has to be prepared again for (`Scope::is_due`).
    pub fn unsettled(&self) -> bool {
        let key = self.latency_key();
        let wanted = match &self.scope {
            Some(scope) => scope.asks_now(key),
            None => Scope::asks(key, 0),
        };
        Scope::is_due(wanted, self.settled)
    }

    /// Lets whoever watches know what latency the settings ask for
    /// and what was last prepared. Each block does it; a host does it
    /// too when it changes `params` between blocks.
    pub fn tell_latency(&self) {
        if let Some(scope) = &self.scope {
            scope.latency(self.latency_key(), self.settled);
        }
    }

    pub fn rendering(&self) -> bool {
        self.rendering
    }

    /// Takes every setting as the sound is to have it
    /// (`Shared::sounding`).
    pub fn hear(&mut self, shared: &crate::Shared) {
        shared.sounding(&mut self.params, self.rendering);
    }

    // Swaps the block that came in for the one that came in as long
    // ago as the plugin is late, and with `fine` the same block in
    // doubles for its own.
    fn hold_back(&mut self, n: usize, fine: bool) {
        let late = self.lag.first().map_or(0, Vec::len);
        if late == 0 {
            return;
        }
        swap(&mut self.lag, &mut self.ins, self.lag_at, n);
        if fine {
            swap(&mut self.fine_lag, &mut self.fine, self.lag_at, n);
        }
        self.lag_at = (self.lag_at + n) % late;
    }

    // The same for a sidechain that is waited for, before the plugin
    // has any of it.
    fn wait_for_the_key(&mut self, n: usize, fine: bool) {
        let waits = self.waits();
        if waits == 0 {
            return;
        }
        swap(&mut self.held, &mut self.ins, self.held_at, n);
        if fine {
            swap(&mut self.fine_held, &mut self.fine, self.held_at, n);
        }
        self.held_at = (self.held_at + n) % waits;
    }

    // How long what goes out is held back once it has been sent.
    fn holds(&self) -> usize {
        self.owed.first().map_or(0, Vec::len)
    }

    // Puts aside what is played in this block until its sound is
    // there. One there is no room for goes at once: early, and not
    // lost.
    fn hold_notes(&mut self) {
        let waits = self.waits() as u64;
        if waits == 0 {
            return;
        }
        let (heard, held) = (self.heard, &mut self.held_notes);
        self.pending.retain(|e| {
            let room = held.len() < held.capacity();
            if room {
                held.push((heard + waits + u64::from(e.offset), *e));
            }
            !room
        });
    }

    /// Has what `process` sends back go to `back`, which the plugin's
    /// side is served from. Off the audio thread.
    pub fn send_back_to(&mut self, back: Arc<Back>) {
        self.back = Some(back);
    }

    /// Has `process` read what the plugin builds of the parts in
    /// `keep`, starting with what they build now. Off the audio
    /// thread, when the runner is made.
    pub fn keep(&mut self, keep: Arc<Keep>) {
        keep.hand_again();
        self.kept = keep.take();
        self.kept_is_new = self.kept.is_some();
        self.keep = Some(keep);
    }

    /// Has every block copied to `scope`, in and out, as it is heard:
    /// after the bypass, each mixed to one channel.
    pub fn watch(&mut self, scope: Arc<Scope>) {
        scope.set_rate(self.rate);
        self.scope = Some(scope);
        self.post = Some(Post::new(&Spec::of::<P>(), self.rate, self.max));
        self.settle_post();
    }

    fn show(&self, n: usize) {
        let Some(scope) = &self.scope else {
            return;
        };
        let mixed = |bufs: &[Vec<f32>], k: usize| match bufs.len() {
            0 => 0.0,
            count => bufs.iter().map(|buf| buf[k]).sum::<f32>() / count as f32,
        };
        // The sides of what goes out, for a picture of left against
        // right: nothing where there is one channel.
        let apart = |k: usize| match self.outs.len() {
            2 => (self.outs[0][k] - self.outs[1][k]) * 0.5,
            _ => 0.0,
        };
        // The one equaliser of a plugin: what came in, held back as
        // long as the plugin is late, and what goes out.
        if let Some(around) = scope.around(EqSet::Main) {
            let pair = |bufs: &[Vec<f32>], k: usize| {
                let of = |ch: usize| bufs.get(ch).or(bufs.last()).map_or(0.0, |buf| buf[k]);
                (of(0), of(1))
            };
            let at = scope.written();
            (0..n).for_each(|k| {
                around.write(at + k as u64, pair(&self.ins, k), pair(&self.outs, k));
            });
        }
        // And its sidechain, where it has one: the first of them.
        if let Some(rings) = scope.key() {
            let width = Spec::of::<P>().key_in as usize;
            let key = &self.keys[..width.min(self.keys.len())];
            let of = |ch: usize, k: usize| key.get(ch).or(key.last()).map_or(0.0, |buf| buf[k]);
            let at = scope.written();
            (0..n).for_each(|k| rings.write(at + k as u64, [of(0, k), of(1, k)]));
        }
        let follows = !self.followed.is_empty();
        (0..n).for_each(|k| {
            if follows {
                scope.follow(self.followed[k]);
            }
            scope.push(mixed(&self.ins, k), mixed(&self.outs, k), apart(k))
        });
        let clipped = |bufs: &[Vec<f32>]| {
            let of = |buf: &Vec<f32>| buf[..n].iter().filter(|x| level::clips(**x)).count();
            bufs.iter().map(of).sum::<usize>() as u64
        };
        scope.clip(clipped(&self.ins), clipped(&self.outs));
        let square = |bufs: &[Vec<f32>], k: usize| {
            let sum: f32 = bufs.iter().map(|buf| buf[k] * buf[k]).sum();
            sum / bufs.len().max(1) as f32
        };
        scope.average((0..n).map(|k| [square(&self.ins, k), square(&self.outs, k)]));
        if self.outs.len() == 2 {
            scope.compare((0..n).map(|k| (mixed(&self.outs, k), apart(k))));
        }
        scope.latency(self.latency_key(), self.settled);
    }

    pub fn rate(&self) -> f32 {
        self.rate
    }

    pub fn max_block(&self) -> usize {
        self.max
    }

    pub fn latency(&self) -> u32 {
        self.plugin.latency() + (self.waits() + self.holds()) as u32
    }

    pub fn tail(&self) -> u32 {
        let held = (self.waits() + self.holds()) as u32;
        self.plugin.tail().saturating_add(held)
    }

    pub fn reset(&mut self) {
        self.plugin.reset();
    }

    /// What the plugin last reported, by meter index.
    pub fn meters(&self) -> &[f64] {
        &self.meters
    }

    /// A MIDI message for the next `run`, at an offset in its block.
    pub fn push(&mut self, event: Event) {
        if self.pending.len() < self.pending.capacity() {
            self.pending.push(event);
        }
    }

    /// Runs `frames` of audio. `read(ch, start, into)` fills a piece of
    /// input channel `ch` from the host's block; `write(ch, start,
    /// from)` takes a piece of output; `send` takes each MIDI message
    /// out, its offset counted from the block's start. No allocation.
    pub fn run(
        &mut self,
        frames: usize,
        transport: Transport,
        mut read: impl FnMut(usize, usize, &mut [f32]),
        mut write: impl FnMut(usize, usize, &[f32]),
        mut send: impl FnMut(Event),
    ) {
        // For the whole block, and put back when it is done: a tail
        // dying away must not cost more than the sound did.
        let _flushed = crate::denormal::Flushed::new();
        self.pending.sort_unstable_by_key(|e| e.offset);
        self.hold_notes();
        let mut start = 0;
        let mut transport = transport;
        while start < frames {
            let n = (frames - start).min(self.max);
            for (ch, buf) in self.ins.iter_mut().enumerate() {
                read(ch, start, &mut buf[..n]);
            }
            // The sidechain's channels are numbered after the input's.
            let main = self.ins.len();
            for (k, buf) in self.keys.iter_mut().enumerate() {
                read(main + k, start, &mut buf[..n]);
            }
            self.piece(n, start, frames, transport, false, &mut send);
            if self.holds() > 0 {
                swap(&mut self.owed, &mut self.outs, self.owed_at, n);
                self.owed_at = (self.owed_at + n) % self.holds();
            }
            for (ch, buf) in self.outs.iter().enumerate() {
                write(ch, start, &buf[..n]);
            }
            transport = transport.after(n, self.rate);
            start += n;
        }
        self.pending.clear();
    }

    /// The same for a host that gives its sound in doubles. The
    /// plugin works in singles, and what it did to the sound, the
    /// difference between what it was given and what it gave, is
    /// added to the sound in doubles. So whatever the plugin leaves
    /// alone comes back to the bit, bypassed or on, and whatever it
    /// changes is as fine as it is in singles. The sidechain is only
    /// listened to, so it is given in singles. No allocation.
    pub fn run_fine(
        &mut self,
        frames: usize,
        transport: Transport,
        mut read: impl FnMut(usize, usize, &mut [f64]),
        mut write: impl FnMut(usize, usize, &[f64]),
        mut send: impl FnMut(Event),
    ) {
        let _flushed = crate::denormal::Flushed::new();
        self.pending.sort_unstable_by_key(|e| e.offset);
        self.hold_notes();
        let mut start = 0;
        let mut transport = transport;
        while start < frames {
            let n = (frames - start).min(self.max);
            for (ch, (fine, buf)) in self.fine.iter_mut().zip(&mut self.ins).enumerate() {
                read(ch, start, &mut fine[..n]);
                for (single, x) in buf[..n].iter_mut().zip(&mut fine[..n]) {
                    *single = *x as f32;
                    // The one goes out with the other's change in it.
                    if !is_sound(*single) {
                        *x = 0.0;
                    }
                }
            }
            let main = self.ins.len();
            for (k, buf) in self.keys.iter_mut().enumerate() {
                // The output's room is free until the plugin has run.
                let Some(lent) = self.fine_out.first_mut() else {
                    break;
                };
                read(main + k, start, &mut lent[..n]);
                for (single, x) in buf[..n].iter_mut().zip(&lent[..n]) {
                    *single = *x as f32;
                }
            }
            self.piece(n, start, frames, transport, true, &mut send);
            // Both now hold the sound as it came in, as long ago as
            // the plugin is late: the single is the double rounded.
            let (ins, fine) = (&self.ins, &self.fine);
            for (ch, (out, made)) in self.fine_out.iter_mut().zip(&self.outs).enumerate() {
                let given = ins.get(ch).or(ins.last()).zip(fine.get(ch).or(fine.last()));
                match given {
                    Some((single, double)) => {
                        for k in 0..n {
                            out[k] = double[k] + (made[k] as f64 - single[k] as f64);
                        }
                    }
                    // An instrument: there is only what it made.
                    None => {
                        for k in 0..n {
                            out[k] = made[k] as f64;
                        }
                    }
                }
            }
            if self.holds() > 0 {
                swap(&mut self.fine_owed, &mut self.fine_out, self.owed_at, n);
                self.owed_at = (self.owed_at + n) % self.holds();
            }
            for (ch, out) in self.fine_out.iter().enumerate() {
                write(ch, start, &out[..n]);
            }
            transport = transport.after(n, self.rate);
            start += n;
        }
        self.pending.clear();
    }

    // One piece of a block, no longer than the plugin was promised:
    // the input is in `ins` and `keys`, and what goes out is left in
    // `outs`, with `ins` then holding the input as late as the plugin
    // is.
    fn piece(
        &mut self,
        n: usize,
        start: usize,
        frames: usize,
        transport: Transport,
        fine: bool,
        send: &mut impl FnMut(Event),
    ) {
        let last = start + n >= frames;
        self.ins
            .iter_mut()
            .for_each(|buf| only_sound(&mut buf[..n]));
        self.outs.iter_mut().for_each(|buf| buf[..n].fill(0.0));

        self.piece.clear();
        self.sent.clear();
        let here = |e: &&Event| {
            let at = e.offset as usize;
            at >= start && (at < start + n || last)
        };
        for e in self.pending.iter().filter(here) {
            let offset = (e.offset as usize - start).min(n - 1) as u32;
            self.piece.push(Event { offset, ..*e });
        }
        let until = self.heard + n as u64;
        let due = self.held_notes.iter().take_while(|(at, _)| *at < until);
        let due = due.count();
        for (at, e) in self.held_notes.drain(..due) {
            if self.piece.len() < self.piece.capacity() {
                let offset = at.saturating_sub(self.heard) as u32;
                self.piece.push(Event { offset, ..e });
            }
        }
        self.heard = until;

        // One pointer swapped. The one read until now is let go by
        // counting down: the host's side still holds it, and frees it.
        if let Some(newer) = self.keep.as_ref().and_then(|keep| keep.take()) {
            self.kept = Some(newer);
            self.kept_is_new = true;
        }
        let at = send::where_it_stands(&transport);
        let waits = self.waits();
        // What it hears was played that long ago.
        let place = match waits {
            0 => transport,
            _ => transport.before(waits, self.rate),
        };
        if let Some(scope) = &self.scope {
            scope.song.note(&transport);
        }
        if let (Some(post), Some(scope)) = (self.post.as_mut(), &self.scope) {
            let width = Spec::of::<P>().key_in as usize;
            post.take(
                n,
                at,
                &self.params,
                &mut self.keys,
                width,
                waits,
                &scope.sends,
                &place,
                &self.piece,
            );
            post.level(n, &self.params, &mut self.keys, width);
        }
        // Once all of it is there: another plugin may have sent it.
        self.keys
            .iter_mut()
            .for_each(|buf| only_sound(&mut buf[..n]));
        // Notes played to an effect are for its sidechain alone.
        if !Spec::of::<P>().info.midi_in {
            self.piece.clear();
        }
        self.wait_for_the_key(n, fine);
        // Timed only while someone is looking.
        let began = self.scope.as_ref().and_then(|s| s.looks.clock());
        self.reread();
        self.plugin.process(&mut Block {
            frames: n,
            ins: &self.ins,
            keys: &self.keys,
            key_in: Spec::of::<P>().key_in as usize,
            outs: &mut self.outs,
            params: &self.params,
            read: &self.read,
            spec: Spec::of::<P>().params,
            out: &mut self.sent,
            meters: &mut self.meters,
            told: P::METERS,
            followed: &mut self.followed[..],
            around: [EqSet::Before, EqSet::After]
                .map(|set| self.scope.as_ref().and_then(|scope| scope.around(set))),
            written: self.scope.as_ref().map_or(0, |scope| scope.written()),
            // A render to a file is the whole sound, whatever an
            // editor left open is listening to.
            guarded: match (&self.scope, self.rendering) {
                (Some(scope), false) => Some(&scope.guarded),
                _ => None,
            },
            scope: self.scope.as_deref().filter(|_| !self.rendering),
            hearing: match (&self.scope, self.rendering) {
                (Some(scope), false) => scope.hearing(),
                _ => 0,
            },
            bands: (key_rows::<P>() > 0).then_some(P::PARAMS.len()),
            kept: self.kept.as_deref().map(Made::what),
            kept_is_new: self.kept_is_new,
            back: self.back.as_deref(),
            events: &self.piece,
            transport: place,
            rate: self.rate,
        });
        self.kept_is_new = false;
        let took = began.map(|began| began.elapsed());

        self.hold_back(n, fine);
        self.fade_to_dry(n);
        self.show(n);
        if let Some(scope) = &self.scope {
            for (i, (row, told)) in P::METERS.iter().zip(&self.meters).enumerate() {
                if row.is_level() {
                    scope.level(i, row, *told);
                }
            }
            if !self.rendering {
                scope.past.note(n, self.rate, P::METERS, &self.meters);
            }
        }
        if let (Some(post), Some(scope)) = (self.post.as_mut(), &self.scope) {
            let late = (self.lag.first().map_or(0, Vec::len) + waits) as u32;
            post.send(
                n,
                at,
                &self.params,
                &self.ins,
                &self.outs,
                late,
                &scope.sends,
            );
            if P::SENDER {
                let outs = &mut self.outs;
                scope.looks.play(n, self.rate, self.rendering, outs);
            }
            scope.looks.write(
                n,
                self.rate,
                at,
                late,
                self.rendering,
                took,
                [&self.ins, &self.outs],
                [&self.params, &self.meters],
            );
        }
        // Last, so that who takes its sound or looks at it has the whole.
        self.leave_the_change(n);
        let part = self.hears_part();
        self.alone.process(part, &mut self.outs, n);
        self.turn_what_is_heard(n);
        let holds = self.holds() as u64;
        let from = until - n as u64;
        for e in &self.sent {
            let room = self.owed_notes.len() < self.owed_notes.capacity();
            match holds > 0 && room {
                true => self
                    .owed_notes
                    .push((from + holds + u64::from(e.offset), *e)),
                false => send(Event {
                    offset: e.offset + start as u32,
                    ..*e
                }),
            }
        }
        self.owed_notes.retain(|(at, e)| {
            if *at >= until {
                return true;
            }
            let offset = at.saturating_sub(from) as u32 + start as u32;
            send(Event { offset, ..*e });
            false
        });
    }

    /// Takes the sound that came in away from what goes out while only
    /// what the plugin changes is wanted, by its editor or by one that
    /// looks at it. What came in is as late as what goes out by now. An
    /// instrument is all change.
    fn leave_the_change(&mut self, n: usize) {
        if self.rendering {
            return self.less.stop();
        }
        let wants = self.scope.as_ref().and_then(|scope| {
            let hearing = scope.hearing();
            let own = hearing >> 8 & 0xff == HEARS_MIX && hearing & HEARS_CHANGE != 0;
            own.then_some(Wants::AsItIs).or(scope.looks.differs())
        });
        self.turn_what_came(n, wants.is_some() || self.less.is_on());
        self.less.take(n, wants, &self.ins, &mut self.outs);
    }

    // A Mix by band with no latency turns the phase of the whole sound. That
    // is no change to be heard, so what came in is turned as it is before it
    // is taken away. Nothing reads what came in after this.
    fn turn_what_came(&mut self, n: usize, heard: bool) {
        let mix = crate::plugin::mix_by_band::<P>(&self.params);
        if !heard || !mix.at_once {
            self.turns = false;
            return;
        }
        if !std::mem::replace(&mut self.turns, true) {
            self.turned.reset();
            self.turned.start(mix);
        }
        self.turned.tend(mix);
        let [left, rest @ ..] = &mut self.ins[..] else {
            return;
        };
        for i in 0..n {
            left[i] = self.turned.next(0, left[i], left[i]);
            if let Some(right) = rest.first_mut() {
                right[i] = self.turned.next(1, right[i], right[i]);
            }
        }
    }

    /// Turns the one thing an editor is listening to up or down by as much
    /// as it asks, which is nothing for the whole sound.
    fn turn_what_is_heard(&mut self, n: usize) {
        if self.rendering {
            return self.loud.stop();
        }
        let hearing = self.scope.as_ref().map_or(0, |scope| scope.hearing());
        self.loud.turn(n, asked_db(hearing), &mut self.outs);
    }

    /// The band of the Mix the editor wants heard alone, by its edges:
    /// `None` for the whole sound, and in a render.
    fn hears_part(&mut self) -> Option<Part> {
        if self.rendering {
            self.alone.reset();
            return None;
        }
        let hearing = self.scope.as_ref()?.hearing();
        let (first, band) = (self.bands?, (hearing & 0xff) as usize);
        if hearing >> 8 & 0xff != HEARS_MIX {
            return None;
        }
        let at = |k: usize| P::PARAMS[k].plain(self.params[k]) as f32;
        BandMix::read(at, first, first).part(band, self.rate)
    }

    /// Mixes the sound that came in over what the plugin made, by how
    /// far into bypass it is. The plugin runs all the while, so its
    /// tails and smoothers are where they should be when it comes back.
    /// An instrument, with nothing coming in, fades to silence. The dry
    /// sound has been held back as long as the plugin is late, so the
    /// two line up, and a host making up for the lateness is right in
    /// bypass too.
    fn fade_to_dry(&mut self, n: usize) {
        let Some(index) = self.bypass else {
            return;
        };
        let target = if self.params[index] > 0.5 { 1.0 } else { 0.0 };
        if self.dry == target && target == 0.0 {
            return;
        }
        let (from, fade) = (self.dry, self.fade);
        let step = |dry: f32| match target > dry {
            true => (dry + fade).min(1.0),
            false => (dry - fade).max(target),
        };
        let ins = &self.ins;
        for (ch, out) in self.outs.iter_mut().enumerate() {
            let input = ins.get(ch).or(ins.last());
            let mut dry = from;
            for (k, sample) in out[..n].iter_mut().enumerate() {
                dry = step(dry);
                let through = input.map_or(0.0, |buf| buf[k]);
                *sample = *sample * (1.0 - dry) + through * dry;
            }
        }
        self.dry = (0..n).fold(from, |dry, _| step(dry));
    }

    /// Runs interleaved-by-channel buffers, for tests and tools:
    /// `input[ch]` in, the same shape out. Channels past the plugin's
    /// own input are its sidechain. Allocates the result.
    pub fn render(&mut self, input: &[Vec<f32>], frames: usize, block: usize) -> Vec<Vec<f32>> {
        let mut out = vec![vec![0.0; frames]; P::INFO.audio_out as usize];
        let mut start = 0;
        while start < frames {
            let n = (frames - start).min(block.max(1));
            let at = start;
            self.run(
                n,
                Transport::default(),
                |ch, s, into| match source(input, P::INFO.audio_in as usize, ch) {
                    Some(buf) => into.copy_from_slice(&buf[at + s..at + s + into.len()]),
                    None => into.fill(0.0),
                },
                |ch, s, from| out[ch][at + s..at + s + from.len()].copy_from_slice(from),
                |_| {},
            );
            start += n;
        }
        out
    }

    /// The same in doubles, as `run_fine` runs it.
    pub fn render_fine(
        &mut self,
        input: &[Vec<f64>],
        frames: usize,
        block: usize,
    ) -> Vec<Vec<f64>> {
        let mut out = vec![vec![0.0; frames]; P::INFO.audio_out as usize];
        let main = P::INFO.audio_in as usize;
        let mut start = 0;
        while start < frames {
            let n = (frames - start).min(block.max(1));
            let at = start;
            self.run_fine(
                n,
                Transport::default(),
                |ch, s, into| {
                    let from = match ch < main {
                        true => input.get(ch).or(input.get(..main).and_then(<[_]>::last)),
                        false => input.get(ch),
                    };
                    match from {
                        Some(buf) => into.copy_from_slice(&buf[at + s..at + s + into.len()]),
                        None => into.fill(0.0),
                    }
                },
                |ch, s, from| out[ch][at + s..at + s + from.len()].copy_from_slice(from),
                |_| {},
            );
            start += n;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{fraction_to_db, peak, to_fraction};
    use crate::{Info, Role, meter, range};

    // Doubles what it hears, echoes each note a sample late, and
    // reports the block's length as a meter.
    struct Double;

    impl Plugin for Double {
        const INFO: &'static Info = &Info {
            name: "Double",
            vendor: "kit",
            url: "",
            description: "",
            version: "0.0.0",
            clap_id: "dev.kit.double",
            vst3_processor: [1, 2, 3, 4],
            vst3_controller: [5, 6, 7, 8],
            role: Role::Effect,
            audio_in: 2,
            audio_out: 2,
            midi_in: true,
            midi_out: true,
            size: (400, 300),
            min_size: (200, 100),
        };
        const PARAMS: &'static [Param] = &[range(0, "gain", "Gain", "", (0.0, 4.0, 2.0), "")];
        const METERS: &'static [Param] =
            &[meter(1, "len", "Length").fraction(), meter(2, "out", "Out")];

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, block: &mut Block) {
            let gain = block.value(0);
            for ch in 0..block.outputs() {
                let (input, output) = block.io(ch);
                output
                    .iter_mut()
                    .zip(input)
                    .for_each(|(o, i)| *o = i * gain);
            }
            for i in 0..block.events.len() {
                let e = block.events[i];
                block.send(e.offset as usize + 1, e.data);
            }
            let frames = block.frames();
            block.meter(0, frames as f64 / 100.0);
            let out = to_fraction(peak(block.output(0)));
            block.meter(1, out);
        }
    }

    #[test]
    fn what_the_meters_were_is_kept_for_an_editor_and_a_render_is_not() {
        let mut runner = Runner::<Double>::new(48_000.0, 480);
        let scope = Arc::new(Scope::default());
        scope.know(&Spec::of::<Double>());
        runner.watch(scope.clone());
        let second = |runner: &mut Runner<Double>| {
            for _ in 0..100 {
                runner.run(
                    480,
                    Transport::default(),
                    |_, _, into| into.fill(0.25),
                    |_, _, _| {},
                    |_| {},
                );
            }
        };

        second(&mut runner);
        let kept = scope.past.all();
        assert!((29..=30).contains(&kept.len()), "{}", kept.len());
        let last = kept.last().unwrap();
        let told: Vec<f32> = runner.meters().iter().map(|m| *m as f32).collect();
        assert_eq!(last.meters, told);

        runner.set_rendering(true);
        second(&mut runner);
        assert_eq!(scope.past.all().len(), kept.len());
    }

    #[test]
    fn a_long_block_goes_through_in_pieces_with_its_notes_in_place() {
        let mut runner = Runner::<Double>::new(48_000.0, 16);
        let input: Vec<f32> = (0..40).map(|i| i as f32).collect();
        let mut out = vec![vec![0.0; 40]; 2];
        let mut sent = Vec::new();
        for offset in [35, 3, 16] {
            runner.push(Event {
                offset,
                data: [0x90, 60, 100],
            });
        }

        runner.run(
            40,
            Transport::default(),
            |_, start, into| into.copy_from_slice(&input[start..start + into.len()]),
            |ch, start, from| out[ch][start..start + from.len()].copy_from_slice(from),
            |e| sent.push(e.offset),
        );

        let want: Vec<f32> = input.iter().map(|s| s * 2.0).collect();
        assert_eq!(out, vec![want.clone(), want]);
        assert_eq!(sent, vec![4, 17, 36], "each a sample late, in order");
        assert_eq!(runner.meters()[0], 0.08, "the last piece was 8 long");
    }

    #[test]
    fn a_level_over_full_scale_is_reported_by_how_far_and_a_share_stops_at_the_whole() {
        let mut runner = Runner::<Double>::new(48_000.0, 200);
        runner.render(&vec![vec![1.0; 200]; 2], 200, 200);

        let [share, level] = runner.meters() else {
            panic!("two meters");
        };
        assert_eq!(*share, 1.0);
        assert!((fraction_to_db(*level) - 6.02).abs() < 0.01, "{level}");
    }

    // Says back where each piece it was given stood, as meters.
    struct Told;

    impl Plugin for Told {
        const INFO: &'static Info = Double::INFO;
        const PARAMS: &'static [Param] = &[];
        const METERS: &'static [Param] = &[
            meter(1, "beats", "Beats").fraction(),
            meter(2, "bar", "Bar").fraction(),
            meter(3, "bars", "Bars").fraction(),
        ];

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, block: &mut Block) {
            let t = block.transport;
            block.meter(0, t.beats.unwrap_or(0.0) / 100.0);
            block.meter(1, t.bar.unwrap_or(0.0) / 100.0);
            block.meter(2, t.bar_number.unwrap_or(0) as f64 / 100.0);
        }
    }

    #[test]
    fn each_piece_of_a_long_block_is_told_where_the_song_stands_at_it() {
        // Half a second a beat and a tenth of a second a piece, so
        // the last of eleven pieces starts two beats on.
        let told = |playing: bool, signature| {
            let mut runner = Runner::<Told>::new(1_000.0, 100);
            let transport = Transport {
                playing,
                tempo: Some(120.0),
                beats: Some(11.0),
                sample: Some(0),
                signature,
                bar: Some(8.0),
                bar_number: Some(2),
                ..Transport::default()
            };
            runner.run(1_100, transport, |_, _, _| {}, |_, _, _| {}, |_| {});
            [0, 1, 2].map(|k| runner.meters()[k] * 100.0)
        };
        let cases = [
            (true, Some((4, 4)), [13.0, 12.0, 3.0]),
            (true, Some((3, 4)), [13.0, 11.0, 3.0]),
            (true, None, [13.0, 8.0, 2.0]),
            (false, Some((4, 4)), [11.0, 8.0, 2.0]),
        ];
        for (playing, signature, want) in cases {
            let got = told(playing, signature);
            assert!(
                got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-9),
                "{playing} {signature:?}: {got:?} for {want:?}"
            );
        }
    }

    // Each sample and all those before it, and its sidechain: once it
    // has heard what is no number, that is all it ever gives.
    struct Sums([f32; 2]);

    impl Plugin for Sums {
        const INFO: &'static Info = &Info {
            name: "Sums",
            clap_id: "dev.kit.sums",
            midi_in: false,
            midi_out: false,
            ..*Double::INFO
        };
        const PARAMS: &'static [Param] = &[];
        const METERS: &'static [Param] = &[];
        const KEY_IN: u32 = 2;

        fn new() -> Self {
            Self([0.0; 2])
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, block: &mut Block) {
            for (ch, sum) in self.0.iter_mut().enumerate() {
                let (input, key, output) = block.keyed_io(ch);
                for (i, out) in output.iter_mut().enumerate() {
                    *sum += input[i] + key[i];
                    *out = *sum;
                }
            }
        }
    }

    #[test]
    fn what_is_no_number_never_reaches_a_plugin_from_its_input_or_its_sidechain() {
        let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30];
        for (bad, ch) in bad.into_iter().flat_map(|bad| [(bad, 0), (bad, 2)]) {
            let mut sound = vec![vec![1.0f32; 40]; 4];
            sound[ch][20] = bad;
            // That one sample is silence, and the rest as they came.
            let want = |i: usize| 2.0 * (i + 1) as f32 - f32::from(i >= 20);
            let out = Runner::<Sums>::new(48_000.0, 16).render(&sound, 40, 40);
            assert_eq!(out[0], (0..40).map(want).collect::<Vec<_>>(), "{bad} {ch}");

            let fine: Vec<Vec<f64>> = sound
                .iter()
                .map(|ch| ch.iter().map(|x| f64::from(*x)).collect())
                .collect();
            let out = Runner::<Sums>::new(48_000.0, 16).render_fine(&fine, 40, 40);
            let want = (0..40).map(|i| f64::from(want(i))).collect::<Vec<_>>();
            assert_eq!(out[0], want, "{bad} {ch} in doubles");
        }
    }

    #[test]
    fn a_later_piece_is_told_a_later_time_and_a_rate_as_it_runs() {
        let at = Transport {
            clock: Some(1_000),
            ..Transport::default()
        };
        assert_eq!(at.after(480, 48_000.0).clock, Some(10_001_000));
        let film = Frames {
            a_second: 24,
            pulled_down: true,
            drops: false,
        };
        assert!((film.rate() - 23.976).abs() < 1e-3);
    }

    #[test]
    fn bars_are_counted_by_the_host_or_else_by_the_time_signature() {
        let at = |bar_number, signature, bar, beats| Transport {
            bar_number,
            signature,
            bar,
            beats,
            ..Transport::default()
        };
        let four = Some((4, 4));
        let cases = [
            (
                "the host's own",
                at(Some(7), four, Some(16.0), None),
                Some(7),
            ),
            (
                "by where it began",
                at(None, four, Some(16.0), None),
                Some(4),
            ),
            (
                "in six eight",
                at(None, Some((6, 8)), Some(12.0), None),
                Some(4),
            ),
            ("by the place", at(None, four, None, Some(18.5)), Some(4)),
            (
                "before the start",
                at(None, four, None, Some(-0.5)),
                Some(-1),
            ),
            ("no signature", at(None, None, Some(16.0), Some(18.5)), None),
            ("no place", at(None, four, None, None), None),
        ];
        for (what, at, want) in cases {
            assert_eq!(at.bars(), want, "{what}");
        }
        assert_eq!(at(None, four, None, Some(18.5)).bar_start(), Some(16.0));
        assert_eq!(
            at(None, four, Some(17.0), Some(18.5)).bar_start(),
            Some(17.0)
        );
    }

    #[test]
    fn what_has_moved_is_found_wherever_it_stands_and_once() {
        // More than are looked at at once, and a few over.
        for count in [0, 1, 15, 16, 17, 40] {
            let mut is: Vec<f64> = (0..count).map(|k| k as f64 / 40.0).collect();
            let mut was = vec![f64::NAN; count];
            let moved = |is: &[f64], was: &mut [f64]| {
                let mut out = Vec::new();
                each_moved(is, was, |k, norm| out.push((k, norm)));
                out
            };
            let all: Vec<_> = is.iter().copied().enumerate().collect();
            assert_eq!(moved(&is, &mut was), all, "{count} at first");
            assert_eq!(moved(&is, &mut was), [], "{count} where none has");
            for k in 0..count {
                is[k] += 0.5;
                assert_eq!(moved(&is, &mut was), [(k, is[k])], "{k} of {count}");
                assert_eq!(was, is);
            }
        }
    }

    #[test]
    fn a_plugin_is_told_whether_any_of_a_run_of_its_settings_has_moved() {
        struct Asks([f64; 1], usize);
        impl Plugin for Asks {
            const INFO: &'static Info = Double::INFO;
            const PARAMS: &'static [Param] = Double::PARAMS;
            const METERS: &'static [Param] = Double::METERS;
            fn new() -> Self {
                Self([f64::NAN], 0)
            }
            fn prepare(&mut self, _rate: f32, _max: usize) {}
            fn process(&mut self, block: &mut Block) {
                self.1 += block.moved(0, &mut self.0) as usize;
                // Past the last there is nothing, and so nothing moves.
                assert!(!block.moved(99, &mut [0.5]));
            }
        }
        let mut runner = Runner::<Asks>::new(48_000.0, 64);
        for (norm, times) in [(0.25, 1), (0.25, 1), (0.5, 2), (0.5, 2)] {
            runner.params[0] = norm;
            runner.render(&[vec![1.0; 4]], 4, 4);
            assert_eq!(runner.plugin.1, times, "at {norm}");
        }
    }

    #[test]
    fn a_setting_moved_between_blocks_is_read_as_it_is_now() {
        let mut runner = Runner::<Double>::new(48_000.0, 64);
        let mut heard = |norm: f64| {
            runner.params[0] = norm;
            runner.render(&[vec![1.0; 4]], 4, 4)[0][3]
        };
        let fresh = |norm: f64| {
            let mut runner = Runner::<Double>::new(48_000.0, 64);
            runner.params[0] = norm;
            runner.render(&[vec![1.0; 4]], 4, 4)[0][3]
        };
        for norm in [0.25, 0.25, 0.9, 0.0, 1.0, 0.25] {
            assert_eq!(heard(norm), fresh(norm), "at {norm}");
        }
        assert_ne!(fresh(0.25), fresh(0.9));
    }

    #[test]
    fn follows_its_settings_and_forgets_sent_notes() {
        let mut runner = Runner::<Double>::new(48_000.0, 64);
        runner.params[0] = 0.25;
        let out = runner.render(&[vec![1.0; 10]], 10, 4);

        assert_eq!(out[1], vec![1.0; 10], "a mono input feeds both, at gain 1");
        let mut sent = 0;
        runner.run(
            4,
            Transport::default(),
            |_, _, _| {},
            |_, _, _| {},
            |_| sent += 1,
        );
        assert_eq!(sent, 0);
    }

    // Doubles what it hears, and can be bypassed.
    struct Switched;

    impl Plugin for Switched {
        const INFO: &'static Info = Double::INFO;
        const PARAMS: &'static [Param] = &[crate::bypass(0)];
        const METERS: &'static [Param] = &[];

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, block: &mut Block) {
            for ch in 0..block.outputs() {
                let (input, output) = block.io(ch);
                output.iter_mut().zip(input).for_each(|(o, i)| *o = i * 2.0);
            }
        }
    }

    #[test]
    fn bypass_fades_to_the_sound_coming_in_and_back_without_a_step() {
        let rate = 48_000.0;
        let fade = (BYPASS_FADE_SECONDS * rate) as usize;
        let mut runner = Runner::<Switched>::new(rate, 64);
        let ones = vec![vec![1.0_f32; 2000]];
        let on = runner.render(&ones, 2000, 64);
        assert!(on[0].iter().all(|&s| s == 2.0));

        runner.params[0] = 1.0;
        let going = runner.render(&ones, 2000, 64);
        runner.params[0] = 0.0;
        let back = runner.render(&ones, 2000, 64);

        let cases = [("going", &going[0], 2.0, 1.0), ("back", &back[0], 1.0, 2.0)];
        for (name, heard, from, to) in cases {
            // It starts where it was, ends where it is going, takes the
            // whole fade to get there, and never moves by more than a
            // sample's share of the way.
            assert!(
                (heard[0] - from).abs() < 0.01,
                "{name} starts at {}",
                heard[0]
            );
            assert!(heard[fade + 1..].iter().all(|&s| s == to), "{name} arrives");
            assert!((heard[fade / 2] - 1.5).abs() < 0.05, "{name} is half way");
            let step = heard
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0, f32::max);
            assert!(step <= 1.0 / fade as f32 + 1e-6, "{name} steps by {step}");
        }
    }

    // Late by seven samples when playing and nineteen when rendering,
    // and silent, so whatever is heard in bypass is the runner's.
    struct Late(bool);

    impl Plugin for Late {
        const INFO: &'static Info = Double::INFO;
        const PARAMS: &'static [Param] = &[crate::bypass(0)];

        fn new() -> Self {
            Self(false)
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn rendering(&mut self, on: bool) {
            self.0 = on;
        }

        fn latency(&self) -> u32 {
            if self.0 { 19 } else { 7 }
        }

        fn process(&mut self, _block: &mut Block) {}
    }

    #[test]
    fn bypassed_a_late_plugin_gives_the_sound_as_late_as_it_said() {
        let ramp = vec![(1..=600).map(|i| i as f32).collect::<Vec<f32>>()];
        for (rendering, late) in [(false, 7), (true, 19)] {
            let mut runner = Runner::<Late>::new(48_000.0, 64);
            runner.set_rendering(rendering);
            assert_eq!(runner.latency(), late);
            runner.params[0] = 1.0;
            // Blocks that do not divide the lateness, on purpose.
            let out = runner.render(&ramp, 600, 50);
            for i in 520..600 {
                assert_eq!(out[0][i], ramp[0][i - late as usize], "sample {i}");
            }
        }
    }

    // An eighth of a megabyte, which says how far down the stack it was
    // made ready.
    struct Large([f32; 1 << 15]);

    fn here() -> usize {
        let on_the_stack = 0u8;
        std::hint::black_box(&raw const on_the_stack) as usize
    }

    impl Plugin for Large {
        const INFO: &'static Info = Double::INFO;
        const PARAMS: &'static [Param] = &[crate::bypass(0)];

        fn new() -> Self {
            Self([0.0; 1 << 15])
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {
            self.0[0] = f32::from_bits(here() as u32);
        }

        fn process(&mut self, _block: &mut Block) {}
    }

    // One that holds others makes them in its `prepare`, on what is left
    // of the host's stack.
    #[test]
    fn a_large_plugin_is_off_the_stack_by_the_time_it_is_made_ready() {
        let runner = Runner::<Large>::new(48_000.0, 64);
        let deep = (here() as u32).wrapping_sub(runner.plugin.0[0].to_bits());
        assert!(deep < 16 * 1024, "{deep} bytes down");
        assert!(size_of::<Runner<Large>>() < 4096, "it is moved whole");
    }

    // A sound no single can hold: every sample has more to it than a
    // single's 24 bits.
    fn fine_sound(frames: usize) -> Vec<Vec<f64>> {
        let side = |turn: f64| (0..frames).map(|i| 0.3 * (i as f64 * turn).sin()).collect();
        let sound: Vec<Vec<f64>> = vec![side(0.0171), side(0.0233)];
        let lost = sound[0].iter().filter(|x| **x as f32 as f64 != **x).count();
        assert!(lost > frames * 9 / 10, "the sound fits in singles");
        sound
    }

    #[test]
    fn in_doubles_what_a_plugin_leaves_alone_comes_back_to_the_bit() {
        // Bypassed, a host's sound in doubles comes back exactly as
        // it went in, as late as the plugin said: not rounded to a
        // single on the way.
        let sound = fine_sound(2400);
        for (rendering, late) in [(false, 7), (true, 19)] {
            let mut runner = Runner::<Late>::new(48_000.0, 64);
            runner.set_rendering(rendering);
            runner.params[0] = 1.0;
            let out = runner.render_fine(&sound, 2400, 50);
            for ch in 0..2 {
                for i in 2000..2400 {
                    assert_eq!(out[ch][i], sound[ch][i - late], "channel {ch}, sample {i}");
                }
            }
        }
        // And so does a sound the plugin passes untouched while on.
        let mut runner = Runner::<Double>::new(48_000.0, 64);
        runner.params[0] = 0.25;
        let out = runner.render_fine(&sound, 2400, 64);
        assert_eq!(out, sound);
    }

    #[test]
    fn in_doubles_what_a_plugin_changes_is_as_fine_as_it_is_in_singles() {
        // Doubled: what comes back is the sound in doubles and the
        // plugin's change to it, the change worked in singles. So it
        // is off the true doubling by no more than a single rounds.
        let sound = fine_sound(2400);
        let mut runner = Runner::<Double>::new(48_000.0, 64);
        let out = runner.render_fine(&sound, 2400, 64);
        for ch in 0..2 {
            for i in 0..2400 {
                let (got, want) = (out[ch][i], 2.0 * sound[ch][i]);
                assert!((got - want).abs() <= 6e-8 * want.abs(), "{got} for {want}");
            }
        }
    }

    #[test]
    fn in_doubles_or_singles_a_plugin_is_run_the_same() {
        // The same notes, meters and sound, to what a single holds.
        let sound = fine_sound(600);
        let single: Vec<Vec<f32>> = sound
            .iter()
            .map(|side| side.iter().map(|x| *x as f32).collect())
            .collect();
        let (mut a, mut b) = (
            Runner::<Double>::new(48_000.0, 64),
            Runner::<Double>::new(48_000.0, 64),
        );
        let (plain, fine) = (a.render(&single, 600, 64), b.render_fine(&sound, 600, 64));
        assert_eq!(a.meters(), b.meters());
        for ch in 0..2 {
            for i in 0..600 {
                assert!((plain[ch][i] as f64 - fine[ch][i]).abs() < 1e-7);
            }
        }
    }

    // Late by as many samples as its one setting says, a delay and
    // nothing else: but only as it was last settled.
    struct Follows {
        late: usize,
        kept: Vec<f32>,
        at: usize,
    }

    impl Plugin for Follows {
        const INFO: &'static Info = Double::INFO;
        const PARAMS: &'static [Param] =
            &[crate::range(0, "late", "Late", "", (0.0, 100.0, 0.0), "").step(1.0)];

        fn new() -> Self {
            Self {
                late: 0,
                kept: Vec::new(),
                at: 0,
            }
        }

        fn settle(&mut self, settings: &[f64]) {
            self.late = Self::latency_key(settings) as usize;
        }

        fn latency_key(settings: &[f64]) -> u32 {
            Self::PARAMS[0].plain(settings[0]) as u32
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {
            self.kept = vec![0.0; self.late.max(1)];
            self.at = 0;
        }

        fn latency(&self) -> u32 {
            self.late as u32
        }

        fn process(&mut self, block: &mut Block) {
            let (input, output) = block.io(0);
            for (o, i) in output.iter_mut().zip(input) {
                match self.late {
                    0 => *o = *i,
                    _ => {
                        *o = std::mem::replace(&mut self.kept[self.at], *i);
                        self.at = (self.at + 1) % self.late;
                    }
                }
            }
        }
    }

    #[test]
    fn a_latency_that_follows_the_settings_changes_only_when_settled() {
        let ramp = vec![(1..=400).map(|i| i as f32).collect::<Vec<f32>>()];
        let scope = Arc::new(Scope::default());
        let mut runner = Runner::<Follows>::new(48_000.0, 64);
        runner.watch(scope.clone());
        assert_eq!(runner.latency(), 0);
        assert!(!runner.unsettled());

        // The setting moves while it runs: it is not late by more
        // yet, the host having been told nothing, but it is known to
        // want to be, and whoever watches is told so.
        runner.params[0] = 0.3;
        let out = runner.render(&ramp, 400, 64);
        assert_eq!(out[0], ramp[0]);
        assert_eq!(runner.latency(), 0);
        assert!(runner.unsettled());
        assert!(scope.restart_due());

        // Settled, it is, and what it is bypassed to waits as long.
        runner.settle();
        assert_eq!(runner.latency(), 30);
        assert!(!runner.unsettled());
        let out = runner.render(&ramp, 400, 64);
        assert_eq!(out[0][30..], ramp[0][..370]);
        assert!(!scope.restart_due());
    }

    #[test]
    fn least_delay_everywhere_is_asked_of_the_host_and_never_of_a_render() {
        // `Follows` is as many samples late as its one setting says.
        const LIST: &[Param] = &[crate::filters(0)];
        let shared = crate::Shared::new(&crate::link::tests::spec(LIST));
        let scope = shared.scope();
        for rendering in [false, true] {
            let mut runner = Runner::<Follows>::new(48_000.0, 64);
            runner.watch(scope.clone());
            runner.set_rendering(rendering);
            for on in [true, false] {
                scope.links.everywhere.set(crate::Rule::PlaysSoon, on);
                runner.hear(&shared);
                assert_eq!(runner.unsettled(), on && !rendering, "{on} {rendering}");
            }
        }
        // The instance's own is where it was.
        assert_eq!(shared.value(0), Some(0.0));
    }

    #[test]
    fn the_two_quality_settings_come_to_a_rate() {
        use crate::{Quality, Rate, quality};
        let cases = [
            // playing, render, rendering, rate, best
            (0, 0, false, Rate::Auto, false),
            (1, 0, false, Rate::Fixed(0), false),
            (5, 0, false, Rate::Fixed(4), false),
            (0, 0, true, Rate::Fixed(4), true),
            (0, 1, true, Rate::Auto, false),
            (3, 1, true, Rate::Fixed(2), false),
            (0, 2, true, Rate::Fixed(0), false),
            (0, 6, true, Rate::Fixed(4), false),
        ];
        for (playing, render, rendering, rate, best) in cases {
            assert_eq!(
                quality(playing, render, rendering),
                Quality { rate, best },
                "{playing} {render} {rendering}"
            );
            // Played as rendered, it is the whole of it whatever is
            // chosen, and playing or rendering alike.
            let whole = Quality {
                rate: Rate::Fixed(4),
                best: true,
            };
            assert_eq!(quality(playing, render, rendering).as_rendered(true), whole);
            assert_eq!(
                quality(playing, render, rendering).as_rendered(false),
                Quality { rate, best }
            );
        }
    }

    // Late by 40 samples and half as loud, as a plugin that is one
    // equaliser may be; and the one below stands between two, and says
    // what goes either side of each.
    struct Equalises([Vec<f32>; 2], usize);
    static MAIN: [Param; crate::EQ_BAND_SETTINGS] = crate::eq_bands(EqSet::Main, 100);

    impl Plugin for Equalises {
        const INFO: &'static Info = &Info {
            audio_in: 2,
            audio_out: 2,
            ..*Double::INFO
        };
        const PARAMS: &'static [Param] = &MAIN;

        fn new() -> Self {
            Self([vec![0.0; 40], vec![0.0; 40]], 0)
        }

        fn latency(&self) -> u32 {
            40
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, block: &mut Block) {
            for i in 0..block.frames() {
                for (ch, held) in self.0.iter_mut().enumerate() {
                    let x = block.input(ch)[i];
                    block.output(ch)[i] = std::mem::replace(&mut held[self.1], x) * 0.5;
                }
                self.1 = (self.1 + 1) % 40;
            }
        }
    }

    struct Between;
    static EITHER: [Param; 2 * crate::EQ_BAND_SETTINGS] = crate::joined(
        crate::eq_bands::<{ crate::EQ_BAND_SETTINGS }>(EqSet::Before, 100),
        crate::eq_bands::<{ crate::EQ_BAND_SETTINGS }>(EqSet::After, 200),
    );

    impl Plugin for Between {
        const INFO: &'static Info = Equalises::INFO;
        const PARAMS: &'static [Param] = &EITHER;

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, block: &mut Block) {
            for i in 0..block.frames() {
                let x = (block.input(0)[i], block.input(1)[i]);
                let times = |by: f32| (x.0 * by, x.1 * by);
                block.around(EqSet::Before, i, x, times(2.0));
                block.around(EqSet::After, i, times(3.0), times(4.0));
                // Not one it has: nothing comes of saying so.
                block.around(EqSet::Main, i, x, x);
            }
        }
    }

    // What goes into `set` and what comes out, a left and a right of
    // each.
    fn around(scope: &Scope, set: EqSet, n: usize) -> Option<[[Vec<f32>; 2]; 2]> {
        let (mut before, mut after) = Default::default();
        scope
            .heard_around(set, n, &mut before, &mut after)
            .then_some([before, after])
    }

    #[test]
    fn what_goes_into_an_equaliser_is_kept_beside_what_comes_out_of_it() {
        let shared = crate::Shared::new(&Spec::of::<Equalises>());
        let scope = shared.scope();
        assert!(scope.has_eq(EqSet::Main) && !scope.has_eq(EqSet::After));
        // Nowhere to keep it until the rate is known.
        assert!(around(&scope, EqSet::Main, 4).is_none());
        for rate in [48_000.0, 192_000.0] {
            let mut runner = Runner::<Equalises>::new(rate, 64);
            runner.watch(scope.clone());
            let input: Vec<Vec<f32>> = [1.0, -3.0]
                .map(|by| (1..=1000).map(|i| i as f32 * by).collect())
                .into();
            runner.render(&input, 1000, 64);
            let [before, after] = around(&scope, EqSet::Main, 100).expect("it has one");
            // Of one moment, late as the plugin is.
            for (ch, input) in input.iter().enumerate() {
                assert_eq!(before[ch], input[860..960], "{rate}");
                let half: Vec<f32> = before[ch].iter().map(|x| x * 0.5).collect();
                assert_eq!(after[ch], half, "{rate}");
            }
        }
        assert!(around(&scope, EqSet::Before, 4).is_none());
    }

    // One equaliser with a sidechain it does nothing with.
    struct Listens;

    impl Plugin for Listens {
        const INFO: &'static Info = Equalises::INFO;
        const PARAMS: &'static [Param] = &MAIN;
        const KEY_IN: u32 = 2;

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, _block: &mut Block) {}
    }

    #[test]
    fn the_sidechain_of_an_equaliser_is_kept_both_sides_of_it() {
        let shared = crate::Shared::new(&Spec::of::<Listens>());
        let scope = shared.scope();
        let mut key = <[Vec<f32>; 2]>::default();
        assert!(!scope.heard_key(4, &mut key), "no rate is known");
        for rate in [48_000.0, 192_000.0] {
            let mut runner = Runner::<Listens>::new(rate, 64);
            runner.watch(scope.clone());
            let quiet = vec![0.0; 1000];
            let input = [vec![0.5; 1000], vec![0.5; 1000], quiet.clone(), quiet];
            runner.render(&input, 1000, 64);
            assert!(!scope.heard_key(100, &mut key), "nothing is on it");
            let input: Vec<Vec<f32>> = [0.0, 0.0, 1.0, -3.0]
                .map(|by| (1..=1000).map(|i| i as f32 * by).collect())
                .into();
            runner.render(&input, 1000, 64);
            assert!(scope.heard_key(100, &mut key), "{rate}");
            assert_eq!(key[0], input[2][900..], "{rate}");
            assert_eq!(key[1], input[3][900..], "{rate}");
        }
        // One with no sidechain keeps none.
        let shared = crate::Shared::new(&Spec::of::<Equalises>());
        let scope = shared.scope();
        let mut runner = Runner::<Equalises>::new(48_000.0, 64);
        runner.watch(scope.clone());
        runner.render(&[vec![1.0; 100], vec![1.0; 100]], 100, 64);
        assert!(!scope.heard_key(4, &mut key));
    }

    #[test]
    fn a_plugin_between_two_equalisers_says_what_goes_either_side_of_each() {
        let shared = crate::Shared::new(&Spec::of::<Between>());
        let scope = shared.scope();
        let mut runner = Runner::<Between>::new(48_000.0, 32);
        let input = [vec![0.25f32; 100], vec![0.5f32; 100]];
        // Watched by nobody, saying so is nothing.
        runner.render(&input, 100, 100);
        runner.watch(scope.clone());
        runner.render(&input, 100, 100);
        for (set, went_in, came_out) in [(EqSet::Before, 1.0, 2.0), (EqSet::After, 3.0, 4.0)] {
            // No more than there has been.
            let [before, after] = around(&scope, set, 5000).expect("it has it");
            for (ch, x) in [0.25, 0.5].into_iter().enumerate() {
                assert_eq!(before[ch], [x * went_in; 100], "{set:?}");
                assert_eq!(after[ch], [x * came_out; 100], "{set:?}");
            }
        }
        assert!(around(&scope, EqSet::Main, 4).is_none());
    }

    // Writes which band of the equaliser after it the editor wants
    // heard alone, counted from one, nought for none.
    struct Hears;

    impl Plugin for Hears {
        const INFO: &'static Info = Double::INFO;
        const PARAMS: &'static [Param] = Double::PARAMS;

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, block: &mut Block) {
            let after = block.hearing(crate::EqSet::After).map_or(0, |n| n + 1);
            // Asked of another equaliser, it is not this one's.
            assert_eq!(block.hearing(crate::EqSet::Before), None);
            // Half more where it is what the band changes that is wanted.
            let change = if block.hearing_change() { 0.5 } else { 0.0 };
            block.output(0).fill(after as f32 + change);
        }
    }

    #[test]
    fn a_plugin_is_told_the_band_the_editor_wants_heard_alone_and_never_in_a_render() {
        let scope = Arc::new(Scope::default());
        let mut runner = Runner::<Hears>::new(48_000.0, 16);
        let input = [vec![0.0; 4], vec![0.0; 4]];
        // With no editor there is nothing to hear alone.
        assert_eq!(runner.render(&input, 4, 4)[0][0], 0.0);
        runner.watch(scope.clone());
        // The third equaliser's fifth band.
        scope.hear(3 << 8 | 5);
        assert_eq!(runner.render(&input, 4, 4)[0][0], 5.0);
        // The same band, as what it changes: still that band.
        scope.hear(0x1_0000 | 3 << 8 | 5);
        assert_eq!(runner.render(&input, 4, 4)[0][0], 5.5);
        // A render to a file is the whole sound.
        runner.set_rendering(true);
        assert_eq!(runner.render(&input, 4, 4)[0][0], 0.0);
        runner.set_rendering(false);
        scope.hear(0);
        assert_eq!(runner.render(&input, 4, 4)[0][0], 0.0);
    }

    #[test]
    fn what_is_heard_alone_is_as_loud_as_the_editor_asks_and_a_render_is_not() {
        let scope = Arc::new(Scope::default());
        let mut runner = Runner::<Double>::new(48_000.0, 64);
        runner.watch(scope.clone());
        let given = [vec![0.05; 9600], vec![0.05; 9600]];
        let last = |runner: &mut Runner<Double>| runner.render(&given, 9600, 64)[0][9599];
        for (what, want) in [
            (3 << 8 | 5, 0.1),
            (crate::hears_db(12.0) | 3 << 8 | 5, 0.398),
            (crate::hears_db(-12.0) | HEARS_IN | 3 << 8 | 5, 0.0251),
            // The whole sound again is as it was, to the last bit.
            (0, 0.1),
        ] {
            scope.hear(what);
            let got = last(&mut runner);
            assert!((got - want).abs() < 0.001, "{what:x}: {got}");
        }
        assert_eq!(last(&mut runner), 0.1);
        scope.hear(crate::hears_db(12.0) | 3 << 8 | 5);
        runner.set_rendering(true);
        assert_eq!(last(&mut runner), 0.1);
    }

    // Gives back what it is given, and has a Mix set by band.
    struct Banded;

    impl Plugin for Banded {
        const INFO: &'static Info = Double::INFO;
        const PARAMS: &'static [Param] = {
            const SET: [Param; crate::BAND_SETTINGS + 1] = {
                let mut all = [crate::mix(1); crate::BAND_SETTINGS + 1];
                all[1] = crate::band_count(2);
                let mut n = 1;
                while n <= crate::MOST_BANDS {
                    if n < crate::MOST_BANDS {
                        all[1 + n] = crate::band_border(2 + n as u32, n);
                    }
                    all[6 + n] = crate::band_mix(7 + n as u32, n);
                    n += 1;
                }
                all
            };
            &SET
        };

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, block: &mut Block) {
            for ch in 0..block.outputs() {
                let (given, out) = block.io(ch);
                out.copy_from_slice(given);
            }
        }
    }

    #[test]
    fn a_band_of_the_mix_is_heard_alone_and_never_in_a_render_or_a_picture() {
        let scope = Arc::new(Scope::default());
        let mut runner = Runner::<Banded>::new(48_000.0, 64);
        runner.watch(scope.clone());
        let set = |runner: &mut Runner<Banded>, key: &str, plain: f64| {
            let k = Banded::PARAMS.iter().position(|p| p.key == key).unwrap();
            runner.params[k] = Banded::PARAMS[k].normalized(plain);
        };
        set(&mut runner, "bands", 3.0);
        set(&mut runner, "border_1", 200.0);
        set(&mut runner, "border_2", 2000.0);
        let tone = |hz: f64| -> Vec<f32> {
            let turn = std::f64::consts::TAU * hz / 48_000.0;
            (0..9600).map(|i| (turn * i as f64).sin() as f32).collect()
        };
        let loud = |heard: &[f32]| heard[4800..].iter().fold(0.0f32, |a, s| a.max(s.abs()));
        // Of 60 Hz, 632 Hz and 10 kHz, which are heard with each band.
        let cases = [
            (0, [true, true, true]),
            (1, [true, false, false]),
            (2, [false, true, false]),
            (3, [false, false, true]),
            // There is no fourth: the whole.
            (4, [true, true, true]),
        ];
        for fine in [false, true] {
            for (band, want) in cases {
                for (hz, heard) in [60.0, 632.0, 10_000.0].into_iter().zip(want) {
                    scope.hear(HEARS_MIX << 8 | band);
                    let given = [tone(hz), tone(hz)];
                    let most = match fine {
                        false => loud(&runner.render(&given, 9600, 64)[0]),
                        true => {
                            let given = given.map(|ch| ch.iter().map(|s| *s as f64).collect());
                            let out = runner.render_fine(&given, 9600, 64);
                            let out: Vec<f32> = out[0].iter().map(|s| *s as f32).collect();
                            loud(&out)
                        }
                    };
                    assert_eq!(most > 0.9, heard, "band {band}, {hz} Hz: {most}");
                    assert!(heard || most < 0.02, "band {band}, {hz} Hz: {most}");
                    // Drawn and sent on, it is still the whole sound.
                    let mut drawn = Vec::new();
                    scope.latest(512, &mut Vec::new(), &mut drawn);
                    assert!(drawn.iter().any(|s| s.abs() > 0.9), "{band} {hz}");
                }
            }
        }

        scope.hear(HEARS_CHANGE | HEARS_MIX << 8 | 1);
        runner.set_rendering(true);
        let given = [tone(10_000.0), tone(10_000.0)];
        assert_eq!(runner.render(&given, 9600, 64)[0], given[0]);
        // One band is the plain Mix, with none to hear alone.
        runner.set_rendering(false);
        set(&mut runner, "bands", 1.0);
        scope.hear(HEARS_MIX << 8 | 1);
        assert_eq!(runner.render(&given, 9600, 64)[0], given[0]);
    }

    #[test]
    fn only_what_a_plugin_changes_is_heard_when_asked_and_never_in_a_render() {
        let given = [vec![0.25f32; 4800], vec![-0.5f32; 4800]];
        let fine = given
            .clone()
            .map(|ch| ch.iter().map(|s| *s as f64).collect());
        let end = |out: &[Vec<f32>]| [out[0][4799], out[1][4799]];
        let scope = Arc::new(Scope::default());
        let mut runner = Runner::<Double>::new(48_000.0, 64);
        runner.watch(scope.clone());
        assert_eq!(end(&runner.render(&given, 4800, 64)), [0.5, -1.0]);

        scope.hear(HEARS_CHANGE | HEARS_MIX << 8);
        assert_eq!(end(&runner.render(&given, 4800, 64)), [0.25, -0.5]);
        let out = runner.render_fine(&fine, 4800, 64);
        assert_eq!([out[0][4799], out[1][4799]], [0.25, -0.5]);
        // Drawn, it is still the whole sound.
        let mut drawn = Vec::new();
        scope.latest(1, &mut Vec::new(), &mut drawn);
        assert_eq!(drawn, [-0.25]);

        runner.set_rendering(true);
        assert_eq!(end(&runner.render(&given, 4800, 64)), [0.5, -1.0]);
        runner.set_rendering(false);
        scope.hear(0);
        assert_eq!(end(&runner.render(&given, 4800, 64)), [0.5, -1.0]);
    }

    // A Mix by band with no latency, round something that does nothing.
    struct Split(Bands, BandMix);

    impl Plugin for Split {
        const INFO: &'static Info = Double::INFO;
        const PARAMS: &'static [Param] = Banded::PARAMS;

        fn new() -> Self {
            Self(Bands::new(48_000.0, 0), BandMix::plain(1.0))
        }

        fn settle(&mut self, settings: &[f64]) {
            self.1 = crate::mix_by_band::<Self>(settings);
        }

        fn prepare(&mut self, rate: f32, _max_block: usize) {
            self.0 = Bands::new(rate, self.1.latency_ms());
            self.0.start(self.1);
        }

        fn latency(&self) -> u32 {
            self.0.delay() as u32
        }

        fn process(&mut self, block: &mut Block) {
            for i in 0..block.frames() {
                for ch in 0..2 {
                    let x = block.input(ch)[i];
                    block.output(ch)[i] = self.0.next(ch, x, x);
                }
            }
        }
    }

    #[test]
    fn how_the_bands_are_told_apart_comes_after_a_plugins_own_and_is_read_with_them() {
        let params = Spec::of::<Split>().params;
        let at = Split::PARAMS.len();
        assert_eq!(
            (params[at].key, params[at].id),
            (crate::BAND_SPLIT, crate::BAND_SPLIT_ID)
        );
        assert_eq!(Spec::of::<Split>().own, at + 1);
        assert!(
            Spec::of::<Double>()
                .params
                .iter()
                .all(|p| p.key != crate::BAND_SPLIT)
        );
        let mut runner = Runner::<Split>::new(48_000.0, 64);
        let bands = Split::PARAMS.iter().position(|p| p.key == BANDS).unwrap();
        runner.params[bands] = params[bands].normalized(3.0);
        runner.settle();
        assert!(runner.latency() > 0);
        runner.params[at] = 1.0;
        runner.settle();
        assert_eq!(runner.latency(), 0);
        assert!(crate::mix_by_band::<Split>(&runner.params).at_once);
    }

    #[test]
    fn a_turn_of_phase_is_no_change_to_be_heard() {
        let scope = Arc::new(Scope::default());
        let mut runner = Runner::<Split>::new(48_000.0, 64);
        runner.watch(scope.clone());
        for (key, plain) in [("bands", 2.0), ("border_1", 400.0), ("mix_1", 0.0)] {
            let k = Split::PARAMS.iter().position(|p| p.key == key).unwrap();
            runner.params[k] = Split::PARAMS[k].normalized(plain);
        }
        runner.params[Split::PARAMS.len()] = 1.0;
        runner.settle();
        let tone: Vec<f32> = (0..9600).map(|i| (i as f32 * 0.05).sin()).collect();
        let given = [tone.clone(), tone.clone()];
        let loud = |out: &[Vec<f32>]| out[0][7200..].iter().fold(0.0f32, |a, x| a.max(x.abs()));
        let out = runner.render(&given, 9600, 64);
        assert!((loud(&out) - 1.0).abs() < 0.01);
        // It has been turned: it is not what came in.
        let off = (7200..9600).fold(0.0f32, |off, i| off.max((out[0][i] - tone[i]).abs()));
        assert!(off > 1.0, "{off}");
        scope.hear(HEARS_CHANGE | HEARS_MIX << 8);
        let out = runner.render(&given, 9600, 64);
        assert!(loud(&out) < 1e-4, "{} of a change in nothing", loud(&out));
    }

    #[test]
    fn a_watched_runner_copies_what_came_in_and_what_went_out() {
        let scope = Arc::new(Scope::default());
        let mut runner = Runner::<Double>::new(48_000.0, 16);
        runner.watch(scope.clone());
        // Left and right differ, so the mix to one channel shows.
        let input = [vec![1.0, 2.0, 3.0, 4.0], vec![3.0, 4.0, 5.0, 6.0]];
        runner.render(&input, 4, 3);

        let (mut seen_in, mut seen_out) = (Vec::new(), Vec::new());
        scope.latest(4, &mut seen_in, &mut seen_out);
        assert_eq!(seen_in, [2.0, 3.0, 4.0, 5.0]);
        assert_eq!(seen_out, [4.0, 6.0, 8.0, 10.0]);
        assert_eq!(scope.rate(), 48_000.0);
    }

    #[test]
    fn a_watched_runner_measures_how_alike_its_two_sides_are() {
        let scope = Arc::new(Scope::default());
        let mut runner = Runner::<Double>::new(48_000.0, 64);
        runner.watch(scope.clone());
        assert_eq!(scope.alike(), None);
        // The right is the left upside down, for a second.
        let left: Vec<f32> = (0..48_000)
            .map(|i| (i as f32 * 0.05).sin() * 0.25)
            .collect();
        let right: Vec<f32> = left.iter().map(|x| -x).collect();
        runner.render(&[left.clone(), right], 48_000, 64);
        assert!(scope.alike().expect("measured") < -0.99);
        // And then the same on both.
        runner.render(&[left.clone(), left], 48_000, 64);
        assert!(scope.alike().expect("measured") > 0.9);
    }

    #[test]
    fn a_watched_runner_counts_every_sample_that_clips_on_each_side() {
        // `Double` doubles: over half of full scale clips.
        let mut left = vec![0.1; 1000];
        let mut right = vec![0.5; 1000];
        (left[3], left[4], left[999]) = (0.51, -0.7, 3.0);
        right[4] = 0.6;
        for block in [16, 64] {
            let scope = Arc::new(Scope::default());
            let mut runner = Runner::<Double>::new(48_000.0, 64);
            runner.watch(scope.clone());
            assert_eq!(scope.clipped(), 0);
            runner.render(&[left.clone(), right.clone()], 1000, block);
            assert_eq!(scope.clipped(), 4, "in blocks of {block}");
            // One of them was over as it came in.
            assert_eq!(scope.clipped_in(), 1, "in blocks of {block}");
            // And on from there.
            runner.render(&[left.clone(), right.clone()], 1000, block);
            assert_eq!(scope.clipped(), 8, "in blocks of {block}");
            assert_eq!(scope.clipped_in(), 2, "in blocks of {block}");
        }
    }

    #[test]
    fn how_loud_it_is_on_average_is_measured_both_ways_from_every_sample() {
        // A tone at half of full scale is 9 dB under a square wave at
        // it, and one side alone 3 less. `Double` puts 6 on.
        let tone: Vec<f32> = (0..96_000).map(|i| 0.5 * (i as f32 * 0.05).sin()).collect();
        let quiet = vec![0.0; 96_000];
        for (right, want) in [(&tone, -9.03), (&quiet, -12.04)] {
            for block in [16, 64] {
                let scope = Arc::new(Scope::default());
                let mut runner = Runner::<Double>::new(48_000.0, 64);
                runner.watch(scope.clone());
                runner.render(&[tone.clone(), right.clone()], 96_000, block);
                let [came, went] = scope.averages();
                assert!((came - want).abs() < 0.1, "{came} coming in");
                assert!((went - want - 6.02).abs() < 0.1, "{went} going out");
                // And silence is as far down as is told.
                runner.render(&[quiet.clone(), quiet.clone()], 96_000, block);
                assert!(scope.averages().iter().all(|db| *db < -30.0));
            }
        }
    }

    #[test]
    fn a_plugin_without_a_bypass_is_left_alone() {
        let mut runner = Runner::<Double>::new(48_000.0, 16);
        let out = runner.render(&[vec![1.0; 64]], 64, 16);

        assert!(out[0].iter().all(|&s| s == 2.0));
    }

    #[test]
    fn test_channels_past_the_input_are_the_sidechain() {
        let ch = |v: f32| vec![v; 4];
        let four = [ch(1.0), ch(2.0), ch(3.0), ch(4.0)];
        let picked = |input: &[Vec<f32>], at| source(input, 2, at).map(|c| c[0]);

        assert_eq!(picked(&four, 1), Some(2.0));
        assert_eq!(picked(&four, 3), Some(4.0));
        // A mono input answers for both of its channels and for no
        // part of the sidechain.
        assert_eq!(picked(&four[..1], 1), Some(1.0));
        assert_eq!(picked(&four[..1], 2), None);
        assert_eq!(picked(&four[..2], 2), None);
        assert_eq!(picked(&[], 0), None);
    }
}
