//! Second Wind: the hit comes again each time the ring has fallen as
//! far as Depth. The sound is split into what strikes and what rings
//! (`kit_dsp::TransientSplit`); each strike is kept, and the ring after
//! it is followed down. Each time the ring has fallen Depth below where
//! it last stood, the kept strike is played again over it. A ring that
//! dies fast brings its hit back soon, one that hangs on brings it back
//! late, and one that does not fall never brings it back at all: the
//! pace is the sound's own decay, not a tempo or a clock.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, meter, range};
use kit_dsp::{BandMix, Bands, Halved, Match, Smooth, Svf, TransientShape, TransientSplit};

// Indexes into PARAMS, for `Block`.
pub const DEPTH: usize = 0;
pub const REPEATS: usize = 1;
pub const FIRST: usize = 2;
pub const FALL: usize = 3;
pub const LENGTH: usize = 4;
pub const TONE: usize = 5;
pub const SPREAD: usize = 6;
pub const SENSE: usize = 7;
pub const MIX: usize = 8;
pub const OUTPUT: usize = 9;
pub const BYPASS: usize = 10;
pub const MATCH: usize = 11;
pub const BANDS: usize = 12;
// What a render to a file gets: Best, the full path, or As playing.
pub const RENDER: usize = 24;
// When playing: Light, or As rendered, the render's full path played.
pub const PLAYED: usize = 25;
// Indexes into METERS.
pub const OUT: usize = 0;
pub const INPUT: usize = 1;
pub const RING: usize = 2;
pub const NEXT: usize = 3;
pub const EVENT: usize = 4;

// What the event meter reads for a hit heard and for a hit played
// again, so the picture can tell them apart.
pub const HEARD_HIT: f64 = 1.0;
pub const PLAYED_AGAIN: f64 = 0.5;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

// How late the split may be. Five milliseconds lets it tell a kick's
// body from its click as low as the split can.
const SPLIT_MS: f32 = 5.0;

// From this rate up the strikes are found, kept and played again at
// half of it, which costs what 48 kHz does: the split costs by the
// sample, and at 96 kHz it took most of a core's tenth. Measured on a
// kick, a hat, a burst in a chord and a click, what it takes and
// leaves under 20 kHz is the same either way to half a decibel. What
// is played again loses only what is over 20 kHz. Not at 88.2 kHz:
// the filters that halve the rate would be 0.7 dB down at 20 kHz
// there, where at 96 kHz they are flat to 20 kHz within 0.003 dB.
const HALVES_FROM: f32 = 92_000.0;
// How quickly the strike's own level and the ring's are followed, in
// ms. The ring is followed slowly enough that a single swing of a low
// note is not taken for a fall.
const STRIKE_MS: f64 = 1.0;
const RING_MS: f64 = 10.0;
// A strike quieter than this, as a power, is not kept: about -50 dB.
const STRIKE_FLOOR: f64 = 1e-5;
// Nor one that stands more than 10 dB under the ring it falls on.
const STRIKE_OVER_RING: f64 = 0.1;
// Nor one that is not sudden: its level must have jumped this much,
// as a power (15 dB), within this long. The split gives the first
// tenth of a second of any new note to the strikes, a slow swell's as
// much as a pluck's, and only a pluck's is worth hearing again.
const SUDDEN: f64 = 30.0;
const SUDDEN_MS: f32 = 3.0;
// A strike is over once it is 20 dB under its own top and has lasted
// this long, and only then can the next one be kept.
const STRIKE_DONE: f64 = 0.01;
const STRIKE_LEAST_MS: f64 = 20.0;
// Under this, as a power, the ring has died and nothing more comes
// again: about -70 dB.
const RING_FLOOR: f64 = 1e-7;
// What is kept from just before the strike, so its front is whole.
const BEFORE_MS: f32 = 1.0;
// The longest strike kept, as Length's top.
const LONGEST_MS: f32 = 250.0;
// How many strikes are kept at once, and how many hits can be
// sounding again at once.
const KEPT: usize = 4;
const VOICES: usize = 4;
// What the end of each hit played again fades over, as a share of it,
// and how quickly one cut short by a new strike fades out.
const FADE_SHARE: f32 = 0.25;
const CUT_MS: f32 = 1.5;

// One hit sounding again.
#[derive(Clone, Copy, Default)]
struct Voice {
    on: bool,
    kept: usize,
    at: usize,
    long: usize,
    gains: [f32; 2],
    // Counting down to silence once its strike has been written over.
    cut: Option<usize>,
}

/// The strikes kept, the ring followed, and the hits played again:
/// everything Second Wind adds, with the split it reads them from.
pub struct Again {
    rate: f32,
    split: Box<TransientSplit>,
    shape: TransientShape,
    strike_pole: f64,
    ring_pole: f64,
    strike: f64,
    ring: f64,
    // Whether a new strike may be kept, the top of the one being
    // heard and how long it has lasted.
    armed: bool,
    strike_top: f64,
    strike_for: usize,
    // The strike's level over the last few milliseconds, to tell a
    // sudden one from a swell.
    lately: Vec<f64>,
    lately_at: usize,
    // The last few samples of the strikes, so a kept one starts a
    // little before itself.
    recent: [Vec<f32>; 2],
    recent_at: usize,
    // The strikes kept, each as long as it was let be.
    kept: Vec<[Vec<f32>; 2]>,
    kept_long: [usize; KEPT],
    newest: usize,
    writing: Option<usize>,
    // The ring since the last strike: the highest it has stood since
    // the hit last came again, and how many times it has come again.
    waiting: bool,
    stood: f64,
    count: usize,
    voices: [Voice; VOICES],
    // What the meters are told, a block at a time.
    pub event: f64,
}

/// One sample out of `Again`: the sound, late as the split is, and
/// what is added to it, before Tone.
pub struct Frame {
    pub dry: [f32; 2],
    pub added: [f32; 2],
}

/// What a block's settings ask of `Again`.
#[derive(Clone, Copy)]
pub struct Asked {
    pub depth_db: f32,
    pub repeats: usize,
    pub level_db: f32,
    pub fall_db: f32,
    pub length_ms: f32,
    pub tone_hz: f32,
    pub spread: f32,
}

fn pole(ms: f64, rate: f32) -> f64 {
    1.0 - (-1.0 / (ms * 0.001 * rate as f64)).exp()
}

impl Again {
    pub fn new(rate: f32) -> Self {
        let before = (BEFORE_MS * 0.001 * rate).ceil() as usize + 1;
        let longest = (LONGEST_MS * 0.001 * rate).ceil() as usize + before;
        let shape = TransientShape::default();
        let mut split = Box::new(TransientSplit::new(rate, SPLIT_MS));
        split.set(&shape);
        Self {
            rate,
            split,
            shape,
            strike_pole: pole(STRIKE_MS, rate),
            ring_pole: pole(RING_MS, rate),
            strike: 0.0,
            ring: 0.0,
            armed: true,
            strike_top: 0.0,
            strike_for: 0,
            lately: vec![0.0; (SUDDEN_MS * 0.001 * rate).ceil().max(1.0) as usize],
            lately_at: 0,
            recent: [vec![0.0; before], vec![0.0; before]],
            recent_at: 0,
            kept: (0..KEPT)
                .map(|_| [vec![0.0; longest], vec![0.0; longest]])
                .collect(),
            kept_long: [0; KEPT],
            newest: 0,
            writing: None,
            waiting: false,
            stood: 0.0,
            count: 0,
            voices: [Voice::default(); VOICES],
            event: 0.0,
        }
    }

    pub fn latency(&self) -> usize {
        self.split.latency()
    }

    pub fn reset(&mut self) {
        self.split.reset();
        self.strike = 0.0;
        self.ring = 0.0;
        self.armed = true;
        self.strike_top = 0.0;
        self.strike_for = 0;
        self.lately.fill(0.0);
        self.recent.iter_mut().for_each(|r| r.fill(0.0));
        self.writing = None;
        self.waiting = false;
        self.count = 0;
        self.voices = [Voice::default(); VOICES];
    }

    /// How small a rise counts as a strike, 0 to 1.
    pub fn sense(&mut self, sensitivity: f32) {
        if (sensitivity - self.shape.sensitivity).abs() > 1e-6 {
            self.shape.sensitivity = sensitivity;
            self.split.set(&self.shape);
        }
    }

    /// The ring's level now, and where it must fall to for the next
    /// hit to come again (0 while none is waiting), as peaks.
    pub fn levels(&self, asked: &Asked) -> (f32, f32) {
        let next = if self.waiting {
            (2.0 * self.stood * fall_of(asked.depth_db)).sqrt() as f32
        } else {
            0.0
        };
        ((2.0 * self.ring).sqrt() as f32, next)
    }

    pub fn next(&mut self, left: f32, right: f32, asked: &Asked) -> Frame {
        let parts = self.split.next(left, right);
        let (s, r) = (parts.strikes, parts.rest);
        let power = |x: [f32; 2]| (x[0] as f64 * x[0] as f64 + x[1] as f64 * x[1] as f64) * 0.5;
        self.strike += (power(s) - self.strike) * self.strike_pole;
        self.ring += (power(r) - self.ring) * self.ring_pole;

        self.hear_strike(asked);
        self.keep(s);
        self.follow_ring(asked);

        let mut added = [0.0f32; 2];
        for voice in self.voices.iter_mut().filter(|v| v.on) {
            let kept = &self.kept[voice.kept];
            let long = voice.long.min(self.kept_long[voice.kept].max(1));
            let fade_from = long as f32 * (1.0 - FADE_SHARE);
            let mut gain = if voice.at as f32 > fade_from {
                let t = (voice.at as f32 - fade_from) / (long as f32 - fade_from);
                0.5 + 0.5 * (std::f32::consts::PI * t.min(1.0)).cos()
            } else {
                1.0
            };
            if let Some(left) = voice.cut.as_mut() {
                let whole = (CUT_MS * 0.001 * self.rate).max(1.0);
                gain *= *left as f32 / whole;
                *left = left.saturating_sub(1);
            }
            for (side, out) in added.iter_mut().enumerate() {
                *out += kept[side][voice.at] * gain * voice.gains[side];
            }
            voice.at += 1;
            if voice.at >= long || voice.cut == Some(0) {
                voice.on = false;
            }
        }
        Frame {
            dry: [s[0] + r[0], s[1] + r[1]],
            added,
        }
    }

    // Whether a strike starts here, and if so, keeping it.
    fn hear_strike(&mut self, asked: &Asked) {
        let was = self.lately[self.lately_at];
        self.lately[self.lately_at] = self.strike;
        self.lately_at = (self.lately_at + 1) % self.lately.len();
        if self.armed {
            let starts = self.strike > STRIKE_FLOOR
                && self.strike > self.ring * STRIKE_OVER_RING
                && self.strike > was * SUDDEN;
            if starts {
                self.armed = false;
                self.strike_top = self.strike;
                self.strike_for = 0;
                self.start_keeping(asked);
            }
        } else {
            self.strike_top = self.strike_top.max(self.strike);
            self.strike_for += 1;
            let least = (STRIKE_LEAST_MS * 0.001 * self.rate as f64) as usize;
            if self.strike_for > least && self.strike < self.strike_top * STRIKE_DONE {
                self.armed = true;
            }
        }
    }

    fn start_keeping(&mut self, asked: &Asked) {
        // A strike still being kept stops where it is.
        if let Some(at) = self.writing {
            self.kept_long[self.newest] = at;
        }
        self.newest = (self.newest + 1) % KEPT;
        let whole = (CUT_MS * 0.001 * self.rate).max(1.0) as usize;
        for voice in self.voices.iter_mut().filter(|v| v.on) {
            if voice.kept == self.newest && voice.cut.is_none() {
                voice.cut = Some(whole);
            }
        }
        let before = self.recent[0].len();
        for side in 0..2 {
            for i in 0..before {
                let from = (self.recent_at + i) % before;
                self.kept[self.newest][side][i] = self.recent[side][from];
            }
        }
        let length = (asked.length_ms.clamp(1.0, LONGEST_MS) * 0.001 * self.rate) as usize;
        self.kept_long[self.newest] = before + length;
        self.writing = Some(before);
        // The ring after this strike is followed afresh.
        self.waiting = true;
        self.stood = self.ring;
        self.count = 0;
        self.event = self.event.max(HEARD_HIT);
    }

    fn keep(&mut self, s: [f32; 2]) {
        let before = self.recent[0].len();
        for (side, x) in s.iter().enumerate() {
            self.recent[side][self.recent_at] = *x;
        }
        self.recent_at = (self.recent_at + 1) % before;
        if let Some(at) = self.writing {
            for (side, x) in s.iter().enumerate() {
                self.kept[self.newest][side][at] = *x;
            }
            let at = at + 1;
            self.writing = (at < self.kept_long[self.newest]).then_some(at);
        }
    }

    fn follow_ring(&mut self, asked: &Asked) {
        if !self.waiting {
            return;
        }
        self.stood = self.stood.max(self.ring);
        // A ring that has not yet stood over the floor is still to
        // come, or never will: either way nothing is due.
        if self.stood < RING_FLOOR {
            return;
        }
        if self.ring < RING_FLOOR {
            self.waiting = false;
            return;
        }
        if self.ring < self.stood * fall_of(asked.depth_db) {
            let db = asked.level_db + self.count as f32 * asked.fall_db;
            // Leaning left first, then right, then left.
            let lean = if self.count.is_multiple_of(2) {
                -1.0
            } else {
                1.0
            } * asked.spread;
            let gains = [(1.0 - lean).min(1.0), (1.0 + lean).min(1.0)];
            self.play(db_to_gain(db), gains);
            self.count += 1;
            self.stood = self.ring;
            self.event = self.event.max(PLAYED_AGAIN);
            if self.count >= asked.repeats {
                self.waiting = false;
            }
        }
    }

    fn play(&mut self, gain: f32, gains: [f32; 2]) {
        let long = self.kept_long[self.newest];
        // A free voice, or else the one furthest through.
        let free = self
            .voices
            .iter()
            .position(|v| !v.on)
            .unwrap_or_else(|| (0..VOICES).max_by_key(|i| self.voices[*i].at).unwrap_or(0));
        self.voices[free] = Voice {
            on: true,
            kept: self.newest,
            at: 0,
            long,
            gains: [gains[0] * gain, gains[1] * gain],
            cut: None,
        };
    }
}

/// Tone on what is played again, always at the host's rate, so it
/// sounds the same whatever rate the hits are made at.
struct Tone {
    filters: [Svf; 2],
    hz: Smooth,
    set: bool,
}

impl Tone {
    fn new(rate: f32) -> Self {
        Self {
            filters: [Svf::new(rate); 2],
            hz: Smooth::new(20_000.0, 20.0, rate),
            set: false,
        }
    }

    fn reset(&mut self) {
        self.filters.iter_mut().for_each(Svf::reset);
    }

    fn next(&mut self, added: [f32; 2], tone_hz: f32) -> [f32; 2] {
        // The filter's sums are worked out again only while Tone is
        // moving: they cost two tangents a sample otherwise.
        let moving = !self.hz.settled(tone_hz);
        let tone = self.hz.next(tone_hz);
        if moving || !self.set {
            self.filters.iter_mut().for_each(|f| f.set(tone, 0.707));
            self.set = true;
        }
        [
            self.filters[0].next(added[0]).low,
            self.filters[1].next(added[1]).low,
        ]
    }
}

// What working at half the rate needs: the sound brought down, what
// is played again brought back up, the first of each pair of samples
// kept until the second comes, the second of each pair made kept
// until it is due, and the sound itself kept, whole, as long as all
// of that is late. It never goes through the filters.
struct Lower {
    down: [Halved; 2],
    up: [Halved; 2],
    second: bool,
    held: [f32; 2],
    due: [f32; 2],
    dry: [Vec<f32>; 2],
    dry_at: usize,
}

impl Lower {
    fn new(late: usize) -> Self {
        Self {
            down: [Halved::new(); 2],
            up: [Halved::new(); 2],
            second: false,
            held: [0.0; 2],
            due: [0.0; 2],
            dry: [vec![0.0; late], vec![0.0; late]],
            dry_at: 0,
        }
    }

    fn reset(&mut self) {
        self.down.iter_mut().for_each(Halved::reset);
        self.up.iter_mut().for_each(Halved::reset);
        self.second = false;
        self.held = [0.0; 2];
        self.due = [0.0; 2];
        self.dry.iter_mut().for_each(|side| side.fill(0.0));
    }
}

/// `Again` at the host's rate, or while playing at half of it from
/// 96 kHz up, and Tone after it at the host's rate: the same in, the
/// same out, and how late it is.
pub struct Paced {
    again: Again,
    tone: Tone,
    lower: Option<Box<Lower>>,
}

impl Paced {
    /// For playing, halved from 96 kHz up.
    pub fn new(rate: f32) -> Self {
        Self::made(rate, false)
    }

    /// For a render, which has no hurry: whole at any rate.
    pub fn whole(rate: f32) -> Self {
        Self::made(rate, true)
    }

    fn made(rate: f32, whole: bool) -> Self {
        let tone = Tone::new(rate);
        if whole || rate < HALVES_FROM {
            return Self {
                again: Again::new(rate),
                tone,
                lower: None,
            };
        }
        let again = Again::new(0.5 * rate);
        // A sound brought down and back up is late by the filters,
        // and by one sample more: the pair that comes back up is put
        // out from the second sample of the pair that went down.
        let late = 2 * again.latency() + Halved::new().delay() + 1;
        Self {
            again,
            tone,
            lower: Some(Box::new(Lower::new(late))),
        }
    }

    pub fn latency(&self) -> usize {
        match &self.lower {
            Some(lower) => lower.dry[0].len(),
            None => self.again.latency(),
        }
    }

    pub fn reset(&mut self) {
        self.again.reset();
        self.tone.reset();
        if let Some(lower) = &mut self.lower {
            lower.reset();
        }
    }

    pub fn sense(&mut self, sensitivity: f32) {
        self.again.sense(sensitivity);
    }

    pub fn levels(&self, asked: &Asked) -> (f32, f32) {
        self.again.levels(asked)
    }

    /// What the event meter is told since it was last asked, and
    /// nothing until something new is heard or played again.
    pub fn event(&mut self) -> f64 {
        std::mem::take(&mut self.again.event)
    }

    pub fn next(&mut self, left: f32, right: f32, asked: &Asked) -> Frame {
        let Some(lower) = &mut self.lower else {
            let frame = self.again.next(left, right, asked);
            return Frame {
                dry: frame.dry,
                added: self.tone.next(frame.added, asked.tone_hz),
            };
        };
        // The sound itself, as late as what is played again over it.
        let at = lower.dry_at;
        let dry = [
            std::mem::replace(&mut lower.dry[0][at], left),
            std::mem::replace(&mut lower.dry[1][at], right),
        ];
        lower.dry_at = if at + 1 == lower.dry[0].len() {
            0
        } else {
            at + 1
        };
        let now = [left, right];
        let made = if lower.second {
            let low = [
                lower.down[0].down(lower.held[0], now[0]),
                lower.down[1].down(lower.held[1], now[1]),
            ];
            let frame = self.again.next(low[0], low[1], asked);
            let mut first = [0.0f32; 2];
            for (side, added) in frame.added.into_iter().enumerate() {
                (first[side], lower.due[side]) = lower.up[side].up(added);
            }
            first
        } else {
            lower.held = now;
            lower.due
        };
        lower.second = !lower.second;
        Frame {
            dry,
            added: self.tone.next(made, asked.tone_hz),
        }
    }
}

// How far the ring's power must fall, as a share, for `depth_db`.
fn fall_of(depth_db: f32) -> f64 {
    10f64.powf(-depth_db as f64 / 10.0)
}

pub struct SecondWind {
    again: Paced,
    rate: f32,
    // Whether the host is rendering to a file: the strikes are then
    // found, kept and played again at the full rate however high.
    rendering: bool,
    // The When rendering setting as it was when the plugin was last
    // started: Best takes the full path in a render.
    render: usize,
    // When playing, as it stood then: As rendered takes it there too.
    played: usize,
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
}

impl Plugin for SecondWind {
    const CATEGORY: kit::Category = kit::Category::Delay;
    const INFO: &'static Info = &Info {
        name: "Second Wind",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The hit comes again each time the ring has fallen as far as Depth",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.second-wind",
        vst3_processor: [0x8500_043F, 0xFF81_37F0, 0xA2E5_8507, 0x05E0_F9F4],
        vst3_controller: [0x230C_6038, 0x6539_1324, 0xD74E_A709, 0xD922_2849],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 500),
        min_size: (615, 375),
    };

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        range(0, "depth", "Depth", "Again", (1.0, 40.0, 9.0), "dB")
            .decimals(1)
            .about("How far the ring falls below where it last stood before the hit comes again"),
        range(1, "repeats", "Repeats", "Again", (1.0, 16.0, 4.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many times a hit comes again before it waits for the next real one"),
        range(2, "first", "First", "Again", (-36.0, 6.0, -3.0), "dB")
            .decimals(1)
            .about("How loud the first hit again is, against the hit as it was played"),
        range(3, "fall", "Fall", "Again", (-24.0, 0.0, -3.0), "dB")
            .decimals(1)
            .about("How much quieter each hit again is than the one before it"),
        range(4, "length", "Length", "Hit", (5.0, 250.0, 60.0), "ms")
            .skew(2.0)
            .decimals(1)
            .about("How much of each strike is kept to be played again"),
        range(5, "tone", "Tone", "Hit", (500.0, 20_000.0, 20_000.0), "Hz")
            .skew(3.0)
            .decimals(0)
            .about("Where a low-pass on the hits played again starts to cut"),
        range(6, "spread", "Spread", "Hit", (0.0, 100.0, 40.0), "%")
            .decimals(0)
            .about("How far the hits played again lean left and right in turn"),
        range(7, "sense", "Sensitivity", "Hit", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How small a rise counts as a strike to keep"),
        kit::mix(8),
        range(9, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        // Ids 10 to 14 are the meters'.
        kit::bypass(15),
        kit::level_match(16),
        kit::band_count(17),
        kit::band_border(18, 1),
        kit::band_border(19, 2),
        kit::band_border(20, 3),
        kit::band_border(21, 4),
        kit::band_border(22, 5),
        kit::band_mix(23, 1),
        kit::band_mix(24, 2),
        kit::band_mix(25, 3),
        kit::band_mix(26, 4),
        kit::band_mix(27, 5),
        kit::band_mix(28, 6),
        kit::render_best(29),
        kit::play_best(30),
    ];

    const METERS: &'static [Param] = &[
        meter(10, "level", "Out"),
        meter(11, "input", "In"),
        meter(12, "ring", "Ring"),
        meter(13, "next", "Next"),
        meter(14, "event", "Hits").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/wind.js", "text/javascript", include_str!("../ui/wind.js")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            again: Paced::new(rate),
            rate,
            rendering: false,
            render: 0,
            played: 0,
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
        }
    }

    fn settle(&mut self, settings: &[f64]) {
        self.render = Self::PARAMS[RENDER].plain(settings[RENDER]).round() as usize;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]).round() as usize;
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        let played = Self::PARAMS[PLAYED].plain(settings[PLAYED]).round() as u32;
        BandMix::read(at, MIX, BANDS).latency_ms() * 2 + played
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        self.again = match kit::takes_best(self.render, self.rendering, self.played) {
            true => Paced::whole(rate),
            false => Paced::new(rate),
        };
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(1.0, EASE_MS, rate);
    }

    fn latency(&self) -> u32 {
        (self.again.latency() + self.bands.delay()) as u32
    }

    // A hit can come again a little after the sound has stopped: the
    // longest kept strike, and the ring's last fall.
    fn tail(&self) -> u32 {
        (0.5 * self.rate) as u32
    }

    fn reset(&mut self) {
        self.again.reset();
        self.bands.reset();
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        let asked = Asked {
            depth_db: block.value(DEPTH),
            repeats: block.value(REPEATS).round().max(1.0) as usize,
            level_db: block.value(FIRST),
            fall_db: block.value(FALL),
            length_ms: block.value(LENGTH),
            tone_hz: block.value(TONE),
            spread: block.value(SPREAD) / 100.0,
        };
        self.again.sense(block.value(SENSE) / 100.0);
        // What was heard before this block was told with the last.
        self.again.event();
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let sides = block.outputs().min(2);
        let both = block.inputs() > 1;
        for i in 0..block.frames() {
            let left = block.input(0).get(i).copied().unwrap_or(0.0);
            let right = if both {
                block.input(1).get(i).copied().unwrap_or(0.0)
            } else {
                left
            };
            let frame = self.again.next(left, right, &asked);
            let output = self.output.next(output);
            let (mut heard_now, mut made) = (0.0, 0.0);
            let mut mixed = [0.0f32; 2];
            for (ch, mixed) in mixed.iter_mut().enumerate().take(sides) {
                let dry = frame.dry[ch];
                *mixed = self.bands.next(ch, dry, dry + frame.added[ch]);
                heard_now += self.matcher.came(ch, dry);
                made += self.matcher.made(ch, *mixed);
            }
            // What it is matched to waits as long as the Mix is late.
            let heard_now = self.bands.wait(0, heard_now);
            let gain = self.matcher.next(heard_now, made, matching) * output;
            for (ch, mixed) in mixed.iter().enumerate().take(sides) {
                block.output(ch)[i] = mixed * gain;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        let (ring, next) = self.again.levels(&asked);
        block.meter(OUT, to_fraction(loudest));
        block.meter(INPUT, to_fraction(heard));
        block.meter(RING, to_fraction(ring));
        block.meter(NEXT, to_fraction(next));
        block.meter(EVENT, self.again.event());
    }
}

kit_vst3::export!(SecondWind);
kit_clap::export!(SecondWind);
