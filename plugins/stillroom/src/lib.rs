//! Stillroom: a reverb whose decay follows whether the note is
//! standing still. The pitch of what is played is read as it plays;
//! while one note holds its pitch the room grows from the Moving
//! decay toward the Held one, and the moment the pitch moves it
//! shortens again. A held note blooms and a run stays clear.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{
    Asset, Block, EQ_BAND_SETTINGS, EQ_MOVED_DB, EqSet, Info, Param, Plugin, Role, eq_moves,
    joined, list, meter, range,
};
use kit_dsp::{
    BandMix, Bands, Eq, EqAutoGain, EqBand, Follow, Match, OF_MIDDLE, Predelay, REST_HELD,
    REST_KEEP, REST_MOVING, Reverb, Room, Smooth, StillPitch,
};

// Indexes into PARAMS, for `Block`.
pub const MOVING: usize = 0;
pub const HELD: usize = 1;
pub const SETTLE: usize = 2;
pub const LET_GO: usize = 3;
pub const STEADY: usize = 4;
pub const RESTS: usize = 5;
pub const SIZE: usize = 6;
pub const DARK: usize = 7;
pub const WANDER: usize = 8;
pub const PREDELAY: usize = 9;
pub const MIX: usize = 10;
pub const OUTPUT: usize = 11;
pub const BYPASS: usize = 12;
pub const MATCH: usize = 13;
pub const KEY: usize = 14;
pub const BANDS: usize = 15;
// What a render to a file gets: Best, the full path, or As playing.
pub const RENDER: usize = 303;
// When playing: Light, or As rendered, the render's full path played.
pub const PLAYED: usize = 304;
pub const HEARS: usize = 305;
pub const STRUCK: usize = 306;
/// Whether the level is made up for what the bands of each equaliser do, of
/// the one before the room and then of the one after it.
pub const AUTO_GAIN: usize = 307;
pub const KEY_OF: usize = 27;
pub const KEY_FROM: usize = 28;
pub const KEY_TO: usize = 29;
pub const KEY_HEAR: usize = 30;
/// How many bands each equaliser has.
pub const EQ_EACH: usize = 8;
/// The first setting of the equaliser before the room, and of the
/// one after it: each is `EQ_EACH` bands of `EQ_BAND_SETTINGS`.
pub const EQ_BEFORE: usize = 31;
pub const EQ_AFTER: usize = EQ_BEFORE + EQ_EACH * EQ_BAND_SETTINGS;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const STILL: usize = 2;
pub const NOTE: usize = 3;
pub const ROOM: usize = 4;
/// The first of the meters of how far each band has moved, before
/// the room and after it.
pub const MOVED_BEFORE: usize = 5;
pub const MOVED_AFTER: usize = MOVED_BEFORE + EQ_EACH;

// What a rest does, In rests' choices: the kit's, which reads how
// still the pitch is.
pub const KEEP: usize = REST_KEEP;
pub const AS_HELD: usize = REST_HELD;
pub const AS_MOVING: usize = REST_MOVING;

/// The decays a person can set, shortest and longest, in seconds.
pub const SHORTEST: f32 = 0.2;
pub const LONGEST: f32 = 60.0;

/// The notes listened for: from G2, near the bottom of a baritone,
/// to the top of a soprano. A reading costs in proportion to the
/// square of the longest period, and at 80 Hz one reading took 72
/// microseconds, 43% of a buffer of 16 at 96 kHz on its own; at 100
/// it is about a third less. A note under G2 is read as no note, so
/// it keeps the room as it was (or as In rests says).
pub const LOWEST_HZ: f32 = 100.0;
pub const HIGHEST_HZ: f32 = 1200.0;

/// The Note meter's scale: a pitch as a fraction from `LOWEST_HZ` to
/// `HIGHEST_HZ`, evenly in octaves.
pub fn note_fraction(hz: f32) -> f32 {
    ((hz / LOWEST_HZ).log2() / (HIGHEST_HZ / LOWEST_HZ).log2()).clamp(0.0, 1.0)
}

/// The Room meter's scale: a decay as a fraction from `SHORTEST` to
/// `LONGEST`, evenly in a log.
pub fn room_fraction(seconds: f32) -> f32 {
    ((seconds / SHORTEST).ln() / (LONGEST / SHORTEST).ln()).clamp(0.0, 1.0)
}

// How often the room may be set again: as often as the pitch is read,
// which is every 128 samples at the rate the reading is made, about
// 24 kHz (`kit_dsp::Pitch`), and half way between two readings, so
// the two costs never fall in one small block. Counted in samples,
// not blocks, so the size of a block is not heard. Setting the room
// costs about ten microseconds and a reading a few tens, so it is
// only set when its decay has moved by more than `NUDGE` since: a
// step that small is not heard.
const READ_EVERY: usize = 128;
const READ_HZ: f32 = 24_000.0;
const NUDGE: f32 = 0.01;

// How many of the host's samples apart the readings fall.
fn every(rate: f32) -> usize {
    READ_EVERY * (rate / READ_HZ).round().max(1.0) as usize
}

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// How much louder a held room is than a moving one, as a power of
/// the ratio of their decays. A room's tail carries energy in
/// proportion to its decay, so with nothing done a minute's room
/// would be nearly 20 dB over a short one; the sound going in is
/// turned down so that only this much of the length is heard as
/// loudness: about 4 dB from the shortest room to the longest.
pub const BLOOM: f32 = 0.2;

/// The decay at stillness `still`, 0 (moving) to 1 (held), between
/// `moving` and `held` seconds: evenly in a log, so each part of
/// the way is the same ratio longer.
pub fn decay_at(moving: f32, held: f32, still: f32) -> f32 {
    let (moving, held) = (moving.max(SHORTEST), held.max(SHORTEST));
    moving * (held / moving).powf(still.clamp(0.0, 1.0))
}

/// The decay at each of the room's five pitches, for a decay of
/// `seconds` in the middle and Dark `dark`, 0 to 1: the top two are
/// shorter the darker it is, the bass a little longer, as in a hall.
pub fn tilt(seconds: f32, dark: f32) -> [f32; 5] {
    let top = 1.0 - 0.8 * dark.clamp(0.0, 1.0);
    let lows = 1.0 + 0.15 * dark.clamp(0.0, 1.0);
    let at: [f32; 5] = [lows, lows.sqrt(), 1.0, top.sqrt(), top];
    at.map(|k| seconds * k)
}

/// The gain on what goes into a room of `seconds` (see `BLOOM`),
/// against a room of one second.
pub fn feed(seconds: f32) -> f32 {
    seconds.max(SHORTEST).powf(BLOOM - 1.0).sqrt()
}

const OWN: [Param; EQ_BEFORE] = [
    range(0, "moving", "Moving", "Room", (0.2, 10.0, 0.8), "s")
        .skew(2.0)
        .decimals(2)
        .about("How long the room rings while the pitch is moving: a run, a slide, a new note"),
    range(1, "held", "Held", "Room", (0.5, 60.0, 10.0), "s")
        .skew(2.0)
        .decimals(1)
        .about("How long the room rings once a note has held still for Settle"),
    range(
        2,
        "settle",
        "Settle",
        "Stillness",
        (50.0, 4000.0, 700.0),
        "ms",
    )
    .skew(2.5)
    .decimals(0)
    .about("How long a note must hold before the room has grown all the way to Held"),
    range(
        3,
        "let_go",
        "Let go",
        "Stillness",
        (10.0, 1000.0, 120.0),
        "ms",
    )
    .skew(2.5)
    .decimals(0)
    .about("How quickly the room shortens again once the pitch moves"),
    range(4, "steady", "Steady", "Stillness", (5.0, 300.0, 60.0), "ct")
        .skew(2.0)
        .decimals(1)
        .about("How far the pitch may waver, as vibrato does, and still count as held"),
    list(
        5,
        "rests",
        "In rests",
        "Stillness",
        &["Keep", "Held", "Moving"],
        KEEP,
    )
    .about("What a rest does to the room: keeps it as it was, lets it grow, or shortens it"),
    range(6, "size", "Size", "Room", (25.0, 200.0, 100.0), "%")
        .decimals(0)
        .about("How big the room is: how far apart its echoes fall"),
    range(7, "dark", "Dark", "Room", (0.0, 100.0, 40.0), "%")
        .decimals(0)
        .about("How much sooner the top dies away than the middle"),
    range(8, "wander", "Wander", "Room", (0.0, 100.0, 50.0), "%")
        .decimals(0)
        .about("How far the room's echoes drift, so no pitch rings on in a long tail"),
    range(9, "predelay", "Pre-delay", "Room", (0.0, 200.0, 20.0), "ms")
        .decimals(0)
        .about("How long after the sound the room begins"),
    // All room by default, as a reverb on a send is; the presets
    // set it as one on the track itself would be.
    kit::mix(10),
    kit::output_level(11),
    kit::bypass(12),
    kit::level_match(13),
    kit::key(14),
    kit::band_count(15),
    kit::band_border(16, 1),
    kit::band_border(17, 2),
    kit::band_border(18, 3),
    kit::band_border(19, 4),
    kit::band_border(20, 5),
    kit::band_mix(21, 1),
    kit::band_mix(22, 2),
    kit::band_mix(23, 3),
    kit::band_mix(24, 4),
    kit::band_mix(25, 5),
    kit::band_mix(26, 6),
    kit::key_half(27),
    kit::key_from(28),
    kit::key_to(29),
    kit::key_hear(30),
];

const EQ_SETTINGS: usize = EQ_EACH * EQ_BAND_SETTINGS;
// The equaliser before the room has ids from 100 and the one after
// from 300, twenty a band; their meters are from 500 and 520.
const fn before() -> [Param; EQ_SETTINGS] {
    kit::eq_bands(EqSet::Before, 100)
}
const fn after() -> [Param; EQ_SETTINGS] {
    kit::eq_bands(EqSet::After, 300)
}
// And last, what a render gets and what playing gets, each after every
// setting that shipped before it, so none of theirs moves.
static ALL: [Param; EQ_BEFORE + 2 * EQ_SETTINGS + 6] = joined(
    joined::<EQ_BEFORE, { 2 * EQ_SETTINGS }, { EQ_BEFORE + 2 * EQ_SETTINGS }>(
        OWN,
        joined::<EQ_SETTINGS, EQ_SETTINGS, { 2 * EQ_SETTINGS }>(before(), after()),
    ),
    [
        kit::render_best(36),
        kit::play_best(37),
        kit::hears(60),
        kit::struck(61),
        kit::auto_gain_of(EqSet::Before, 62),
        kit::auto_gain_of(EqSet::After, 63),
    ],
);
static METERS: [Param; 5 + 2 * EQ_EACH] = joined(
    [
        meter(31, "input", "In"),
        meter(32, "level", "Out"),
        meter(33, "still", "Still").fraction(),
        meter(34, "note", "Note").fraction(),
        meter(35, "room", "Room").fraction(),
    ],
    joined::<EQ_EACH, EQ_EACH, { 2 * EQ_EACH }>(
        eq_moves(EqSet::Before, 500),
        eq_moves(EqSet::After, 520),
    ),
);

// The bands of the equaliser whose settings start at `first`, each in
// its own terms as `at` gives them.
fn eq_bands(at: impl Fn(usize) -> f32, first: usize) -> [EqBand; EQ_EACH] {
    std::array::from_fn(|n| EqBand::read(&at, first + n * EQ_BAND_SETTINGS, 0.0))
}

pub struct Stillroom {
    rate: f32,
    // Whether the host is rendering to a file: the room then runs at
    // the host's own rate, which playing halves over 64 kHz.
    rendering: bool,
    // The When rendering setting as it was when the plugin was last
    // started: Best takes the full path in a render.
    render: usize,
    // When playing, as it stood then: As rendered takes it there too.
    played: usize,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
    feed: Smooth,
    follow: Follow,
    still: StillPitch,
    reverb: Reverb,
    // What is let into the room and what is let out of it, and their
    // bands as they stood when the plugin was last started.
    before: Eq,
    after: Eq,
    eq_start: [[EqBand; EQ_EACH]; 2],
    // The level made up for what each one's bands do, and whether each was
    // when the plugin was last started.
    made_up: [EqAutoGain; 2],
    makes_up: [bool; 2],
    predelay: Predelay,
    // Samples since the plugin was started or reset, counted round
    // the readings' spacing.
    since: usize,
    every: usize,
    // The room as last set: its decay, and its size, Dark and Wander,
    // or none, to have it set on the next sample.
    decay: f32,
    shape: Option<(f32, f32, f32)>,
    tail_secs: f32,
}

impl Plugin for Stillroom {
    const CATEGORY: kit::Category = kit::Category::Reverb;
    const INFO: &'static Info = &Info {
        name: "Stillroom",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A reverb whose room grows while the note holds still",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.stillroom",
        vst3_processor: [0xBAAF_54CB, 0x43F7_9B71, 0x4F7F_9134, 0x61FD_C61F],
        vst3_controller: [0xBE43_6BD1, 0xA92E_05C3, 0xD4BC_24A5, 0x6D85_E7C2],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        // Taller than most: the sheet has tabs, and the picture needs
        // the height to show a room growing.
        size: (860, 700),
        min_size: (645, 525),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    // Its own settings, then the equaliser before the room and the
    // one after it.
    const PARAMS: &'static [Param] = &ALL;

    // A sidechain: another track's notes can be the ones listened to.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &METERS;

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/still.js",
            "text/javascript",
            include_str!("../ui/still.js"),
        ),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            feed: Smooth::new(1.0, EASE_MS, rate),
            follow: Follow::new(rate),
            still: StillPitch::new(rate, LOWEST_HZ, HIGHEST_HZ),
            rendering: false,
            render: 0,
            played: 0,
            reverb: Reverb::new(rate),
            before: Eq::new(rate),
            after: Eq::new(rate),
            eq_start: [[EqBand::default(); EQ_EACH]; 2],
            made_up: std::array::from_fn(|_| EqAutoGain::new(rate)),
            makes_up: [false; 2],
            predelay: Predelay::new(48_000.0),
            since: 0,
            every: every(rate),
            decay: 0.8,
            shape: None,
            tail_secs: 15.0,
        }
    }

    fn latency(&self) -> u32 {
        self.bands.delay() as u32
    }

    // Long enough for the longest the room can be at these settings
    // to fall 60 dB, after the pre-delay.
    fn tail(&self) -> u32 {
        (self.tail_secs * self.rate) as u32
    }

    // The Mix by band is late by what its bands need, and only as
    // they stood when the plugin was last started.
    fn settle(&mut self, settings: &[f64]) {
        self.render = Self::PARAMS[RENDER].plain(settings[RENDER]).round() as usize;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]).round() as usize;
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
        let longest = at(MOVING).max(at(HELD)) * tilt(1.0, at(DARK))[0];
        self.tail_secs = longest + at(PREDELAY) * 0.001;
        self.eq_start = [EQ_BEFORE, EQ_AFTER].map(|first| eq_bands(at, first));
        self.makes_up = [0, 1].map(|k| at(AUTO_GAIN + k) > 0.5);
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
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.feed = Smooth::new(feed(at(MOVING)), EASE_MS, rate);
        self.follow = Follow::new(rate);
        self.still = StillPitch::new(rate, LOWEST_HZ, HIGHEST_HZ);
        self.reverb = match kit::takes_best(self.render, self.rendering, self.played) {
            true => Reverb::whole(rate),
            false => Reverb::new(rate),
        };
        self.before = Eq::new(rate);
        self.after = Eq::new(rate);
        for (eq, start) in [&mut self.before, &mut self.after]
            .into_iter()
            .zip(&self.eq_start)
        {
            for (n, band) in start.iter().enumerate() {
                eq.set(n, band);
            }
            eq.settle();
        }
        for (k, start) in self.eq_start.iter().enumerate() {
            let mut gain = EqAutoGain::new(rate);
            for (n, band) in start.iter().enumerate() {
                gain.set(n, band);
            }
            gain.turn(self.makes_up[k]);
            gain.settle();
            self.made_up[k] = gain;
        }
        self.predelay = Predelay::new(rate);
        self.since = 0;
        self.every = every(rate);
        self.decay = at(MOVING);
        self.shape = None;
    }

    fn reset(&mut self) {
        self.bands.reset();
        self.follow.reset();
        self.still.reset();
        self.reverb.reset();
        self.before.reset();
        self.after.reset();
        self.predelay.reset();
        self.since = 0;
        self.shape = None;
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        // The equalisers are set once a block: a band that has not
        // moved costs a comparison.
        let sets = [
            (EqSet::Before, &mut self.before, EQ_BEFORE),
            (EqSet::After, &mut self.after, EQ_AFTER),
        ];
        for (k, (set, eq, first)) in sets.into_iter().enumerate() {
            for (n, band) in eq_bands(|i| block.value(i), first).iter().enumerate() {
                eq.set(n, band);
                self.made_up[k].set(n, band);
            }
            // A band heard by itself is heard as it is.
            let on = block.on(AUTO_GAIN + k) && block.hearing(set).is_none();
            self.made_up[k].turn(on);
        }
        // One band alone, while the editor asks for it: of what goes
        // into the room, or of what comes out of it.
        let change = block.hearing_change();
        self.before.hear_how(block.hearing(EqSet::Before), change);
        self.after.hear_how(block.hearing(EqSet::After), change);
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let hearing = block.on(KEY_HEAR);
        // What is listened to is set and left: once a block.
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        self.still.set(
            block.value(SETTLE),
            block.value(LET_GO),
            block.value(STEADY),
            block.choice(RESTS),
        );
        self.still.listen(block.choice(HEARS), block.choice(STRUCK));
        let (moving, held) = (block.value(MOVING), block.value(HELD));
        let dark = block.value(DARK) / 100.0;
        let size = block.value(SIZE) / 100.0;
        let wander = block.value(WANDER) / 100.0;
        self.predelay.ask(block.value(PREDELAY));

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let output = self.output.next(output);
            let ins = [sample(block, 0, i), sample(block, 1, i)];
            let came = self.matcher.came(0, ins[0]) + self.matcher.came(1, ins[1]);
            // The notes listened to are this sound's own, or with the
            // sidechain on the routed track's, and then none of this
            // sound's: the half asked for, between the pitches asked
            // for.
            let listened = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, listened.raw);
            let still = self.still.next(listened.one);
            // The room is set again on a count of samples, half way
            // between two readings.
            let decay = decay_at(moving, held, still);
            let shape = Some((size, dark, wander));
            let moved = (decay / self.decay - 1.0).abs() > NUDGE || shape != self.shape;
            if self.since == self.every / 2 && moved {
                (self.decay, self.shape) = (decay, shape);
                self.reverb.set(&Room {
                    size,
                    decay: tilt(self.decay, dark).into(),
                    wander,
                    ..Room::default()
                });
            }
            self.since = (self.since + 1) % self.every;
            let feed = self.feed.next(feed(self.decay));
            let (left, right) = self.predelay.next(ins[0] * feed, ins[1] * feed, false);
            // Only what goes into the room is equalised before it,
            // and only what comes out of it after: the sound itself,
            // and what its pitch is read from, are as they came.
            let let_in = self.before.next(left, right);
            let up = self.made_up[0].gain();
            let let_in = (let_in.0 * up, let_in.1 * up);
            let rung = self.reverb.next(let_in.0, let_in.1);
            // For the picture behind each one's curve.
            block.around(EqSet::Before, i, (left, right), let_in);
            let (left, right) = self.after.next(rung.0, rung.1);
            let up = self.made_up[1].gain();
            let (left, right) = (left * up, right * up);
            block.around(EqSet::After, i, rung, (left, right));
            let wet = [left, right];
            let mut outs = [0.0f32; 2];
            let mut made = 0.0;
            for ch in 0..2 {
                // The Mix, plain or by band: by band it is late by
                // what the bands need.
                outs[ch] = self.bands.next(ch, ins[ch], wet[ch]);
                made += self.matcher.made(ch, outs[ch]);
            }
            // Matched to what came in before the output trim, which is
            // then the person's own to set on top. What it is matched
            // to waits as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let output = output * self.matcher.next(came, made, matching);
            // Hearing what is followed is for setting it by ear: it
            // is played as it is, in place of what was made.
            let outs = match hearing {
                true => [listened.left, listened.right],
                false => [outs[0] * output, outs[1] * output],
            };
            for (ch, value) in outs.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = *value;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(STILL, self.still.get() as f64);
        block.meter(
            NOTE,
            self.still
                .pitch()
                .map_or(0.0, |r| note_fraction(r.hz) as f64),
        );
        block.meter(ROOM, room_fraction(self.decay) as f64);
        for (set, eq) in [(EqSet::Before, &self.before), (EqSet::After, &self.after)] {
            if let Some(n) = block.levelled(set) {
                block.heard_level(eq.heard_db(n));
            }
        }
        for (eq, first) in [(&self.before, MOVED_BEFORE), (&self.after, MOVED_AFTER)] {
            for n in 0..EQ_EACH {
                let moved = eq.moved_db(n) / (2.0 * EQ_MOVED_DB);
                block.meter(first + n, 0.5 + moved as f64);
            }
        }
    }
}

// Sample `i` of sidechain channel `ch`: silence if nothing is routed.
// A mono sidechain answers for both sides.
#[inline]
fn key_sample(block: &Block, ch: usize, i: usize) -> f32 {
    block
        .key(ch)
        .map_or(0.0, |buf| buf.get(i).copied().unwrap_or(0.0))
}

// Sample `i` of input `ch`; a mono input answers for both sides.
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(Stillroom);
kit_clap::export!(Stillroom);
