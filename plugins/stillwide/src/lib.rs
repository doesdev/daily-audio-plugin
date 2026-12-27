//! Stillwide: a widener whose width follows whether the note is
//! standing still. The pitch of what is played is read as it plays;
//! while one note holds its pitch the sound opens out from the
//! Moving width toward the Held one, and the moment the pitch moves
//! it closes back toward the middle. The width is made from the
//! middle and put on the sides alone, so mono is the sound as it
//! came in.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::{
    BandMix, Bands, Follow, Match, MidSide, OF_MIDDLE, Pitch, PitchRead, REST_HELD, REST_KEEP,
    REST_MOVING, STILL_SURE, Smooth, Stillness, decode, encode,
};

// Indexes into PARAMS, for `Block`.
pub const MOVING: usize = 0;
pub const HELD: usize = 1;
pub const SETTLE: usize = 2;
pub const LET_GO: usize = 3;
pub const STEADY: usize = 4;
pub const RESTS: usize = 5;
pub const SPREAD: usize = 6;
pub const MIX: usize = 7;
pub const OUTPUT: usize = 8;
pub const BYPASS: usize = 9;
pub const MATCH: usize = 10;
pub const LISTEN: usize = 11;
pub const BALANCE: usize = 12;
pub const GUARD: usize = 13;
pub const KEY: usize = 14;
pub const BANDS: usize = 15;
pub const KEY_OF: usize = 27;
pub const KEY_FROM: usize = 28;
pub const KEY_TO: usize = 29;
pub const KEY_HEAR: usize = 30;
pub const SLOPE: usize = 31;
pub const SIDES_MAKEUP: usize = 32;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const STILL: usize = 2;
pub const NOTE: usize = 3;
pub const WIDTH: usize = 4;

// What a rest does, In rests' choices: the kit's.
pub const KEEP: usize = REST_KEEP;
pub const AS_HELD: usize = REST_HELD;
pub const AS_MOVING: usize = REST_MOVING;

/// The notes listened for, as in Stillroom: from G2 to the top of a
/// soprano. A reading costs in proportion to the square of the
/// longest period, so no lower than is needed.
pub const LOWEST_HZ: f32 = 100.0;
pub const HIGHEST_HZ: f32 = 1200.0;

/// The widest a person can set, in percent: the sides made as loud as
/// the middle they are made from.
pub const WIDEST: f32 = 100.0;

/// The Note meter's scale: a pitch as a fraction from `LOWEST_HZ` to
/// `HIGHEST_HZ`, evenly in octaves.
pub fn note_fraction(hz: f32) -> f32 {
    ((hz / LOWEST_HZ).log2() / (HIGHEST_HZ / LOWEST_HZ).log2()).clamp(0.0, 1.0)
}

/// The width at stillness `still`, 0 (moving) to 1 (held), between
/// `moving` and `held` percent: in a straight line, since a width is
/// heard about in proportion to how loud the sides are made.
pub fn width_at(moving: f32, held: f32, still: f32) -> f32 {
    let still = still.clamp(0.0, 1.0);
    (moving + (held - moving) * still).clamp(0.0, WIDEST)
}

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// The four stages the sides are made through, as fractions of
/// Spread: no two a whole ratio of another, so their echoes do not
/// pile up on one pitch.
pub const STAGES: [f64; 4] = [1.0, 0.732, 0.531, 0.377];
// How much each stage sends round again. An all-pass keeps every
// pitch at its level whatever this is; higher smears longer.
const ROUND: f64 = 0.6;
/// The longest Spread, in ms.
pub const SPREAD_MOST_MS: f32 = 40.0;

/// The middle made into sides: four all-passes one after another, so
/// what comes out has every pitch of the middle at its own level but
/// in a different order in time, and is heard apart from it. Kept in
/// doubles, as anything a plugin keeps between samples is.
///
/// Each stage comes to rest on a whole number of samples: read
/// between two samples, an all-pass loses a little of the top (a
/// sixth of a dB at 3 kHz), so it only does that while Spread is
/// moving, and is exact again once it has arrived.
pub struct Smear {
    lines: [Vec<f64>; 4],
    at: usize,
    // How far back each stage reads now, in samples, and how much of
    // the way to where it is going it goes in a sample.
    lengths: Option<[f64; 4]>,
    ease: f64,
}

impl Smear {
    /// Room for the longest Spread at `rate`. Allocates.
    pub fn new(rate: f32) -> Self {
        let most = (SPREAD_MOST_MS * 0.001 * rate) as usize + 4;
        Self {
            lines: std::array::from_fn(|_| vec![0.0; most]),
            at: 0,
            lengths: None,
            ease: 1.0 - (-1.0 / (EASE_MS as f64 * 0.001 * rate as f64)).exp(),
        }
    }

    pub fn reset(&mut self) {
        self.lines.iter_mut().for_each(|l| l.fill(0.0));
    }

    /// One sample of the middle through the four, the first stage
    /// going to `spread` samples long and the others to their share
    /// of it.
    #[inline]
    pub fn next(&mut self, x: f64, spread: f64) -> f64 {
        let n = self.lines[0].len();
        let longest = (n - 2) as f64;
        let want = STAGES.map(|k| (spread * k).round().clamp(1.0, longest));
        let ease = self.ease;
        let lengths = self.lengths.get_or_insert(want);
        for (now, want) in lengths.iter_mut().zip(want) {
            // Eased, and then exactly there.
            *now += (want - *now) * ease;
            if (want - *now).abs() < 1e-3 {
                *now = want;
            }
        }
        let at = self.at;
        let out = self
            .lines
            .iter_mut()
            .zip(*lengths)
            .fold(x, |x, (line, back)| {
                let whole = back as usize;
                let part = back - whole as f64;
                let a = line[(at + n - whole) % n];
                let late = match part > 0.0 {
                    true => a + (line[(at + n - whole - 1) % n] - a) * part,
                    false => a,
                };
                let v = x + ROUND * late;
                line[at] = v;
                late - ROUND * v
            });
        self.at = (at + 1) % n;
        out
    }
}

pub struct Stillwide {
    rate: f32,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
    moving: Smooth,
    held: Smooth,
    follow: Follow,
    pitch: Pitch,
    stillness: Stillness,
    smear: Smear,
    halves: MidSide,
    // The latest reading and width, for the meters.
    reading: Option<PitchRead>,
    width: f32,
}

impl Plugin for Stillwide {
    const CATEGORY: kit::Category = kit::Category::Spatial;
    const INFO: &'static Info = &Info {
        name: "Stillwide",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A widener that opens out while the note holds still",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.stillwide",
        vst3_processor: [0xD558_3B65, 0x7C11_B508, 0x9163_061B, 0xE77D_3DAC],
        vst3_controller: [0x894E_8927, 0xF94E_CA25, 0x07A1_00B2, 0xA9CE_4F6F],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        // The listen pills, their line and the meters stand on the
        // glass beside the picture: 536 tall at 820 wide.
        size: (820, 620),
        min_size: (615, 465),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "moving", "Moving", "Width", (0.0, 100.0, 0.0), "%")
            .decimals(0)
            .about("How wide it is while the pitch is moving: a run, a slide, a new note"),
        range(1, "held", "Held", "Width", (0.0, 100.0, 70.0), "%")
            .decimals(0)
            .about("How wide it opens once a note has held still for Settle"),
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
        .about("How long a note must hold before it has opened all the way to Held"),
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
        .about("How quickly it closes toward Moving once the pitch moves"),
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
        .about("What a rest does to the width: keeps it as it was, lets it open, or closes it"),
        // Whole milliseconds: "24.0 ms" is too wide for its column in a
        // row of six, and the kit wraps the unit under it. A tenth of a
        // millisecond is not heard in how far apart the echoes fall.
        range(6, "spread", "Spread", "Width", (2.0, 40.0, 9.0), "ms")
            .skew(2.0)
            .step(1.0)
            .decimals(0)
            .about("How far apart the echoes that make the sides fall: short is a shimmer, long a smear"),
        kit::mix(7),
        // Its own trim, to +12 dB where the kit's goes to +24: the
        // sides it makes add to the peak of a sound in the middle
        // (about three and a half times, on full-scale noise at its
        // widest), and a widener has no use for 24 dB of make-up on
        // top of that. The key is the kit's, so it links with every
        // other Output.
        range(8, "output", "Output", "Level", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::bypass(9),
        kit::level_match(10),
        kit::listen(11),
        kit::balance(12),
        kit::sides_from(13),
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
        kit::sides_slope(36),
        kit::sides_makeup(37),
    ];

    // A sidechain: another track's notes can be the ones listened to.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(31, "input", "In"),
        meter(32, "level", "Out"),
        meter(33, "still", "Still").fraction(),
        meter(34, "note", "Note").fraction(),
        meter(35, "width", "Width").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/wide.js", "text/javascript", include_str!("../ui/wide.js")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            moving: Smooth::new(0.0, EASE_MS, rate),
            held: Smooth::new(0.7, EASE_MS, rate),
            follow: Follow::new(rate),
            pitch: Pitch::new(rate, LOWEST_HZ, HIGHEST_HZ),
            stillness: Stillness::new(rate),
            smear: Smear::new(rate),
            halves: MidSide::new(rate),
            reading: None,
            width: 0.0,
        }
    }

    fn latency(&self) -> u32 {
        self.bands.delay() as u32
    }

    // The sides it makes ring on for a few of Spread after the sound
    // stops: four stages, each sending six tenths round again.
    fn tail(&self) -> u32 {
        (0.5 * self.rate) as u32
    }

    // The Mix by band is late by what its bands need, and only as
    // they stood when the plugin was last started.
    fn settle(&mut self, settings: &[f64]) {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        BandMix::read(at, MIX, BANDS).latency_ms()
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.moving = Smooth::new(at(MOVING) / 100.0, EASE_MS, rate);
        self.held = Smooth::new(at(HELD) / 100.0, EASE_MS, rate);
        self.follow = Follow::new(rate);
        self.pitch = Pitch::new(rate, LOWEST_HZ, HIGHEST_HZ);
        self.stillness = Stillness::new(rate);
        self.smear = Smear::new(rate);
        self.halves = MidSide::new(rate);
        self.reading = None;
        self.width = 0.0;
    }

    fn reset(&mut self) {
        self.bands.reset();
        self.follow.reset();
        self.pitch.reset();
        self.stillness.reset();
        self.smear.reset();
        self.halves.reset();
        self.reading = None;
        self.width = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let hearing = block.on(KEY_HEAR);
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        // What is listened to, and the guard, are set and left: once
        // a block.
        let makeup = block.value(SIDES_MAKEUP) / 100.0;
        self.halves.make_up(makeup, block.hearing_guard());
        self.halves.watch(block.guarded());
        self.halves.guard(block.value(GUARD), block.choice(SLOPE));
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        self.stillness.set(
            block.value(SETTLE),
            block.value(LET_GO),
            block.value(STEADY),
            block.choice(RESTS),
        );
        let (moving, held) = (block.value(MOVING) / 100.0, block.value(HELD) / 100.0);
        let spread = (block.value(SPREAD) * self.rate * 0.001) as f64;

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let output = self.output.next(output);
            let (moving, held) = (self.moving.next(moving), self.held.next(held));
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
            self.reading = self.pitch.next(listened.one);
            let still = self.stillness.next(self.reading);
            self.width = width_at(moving, held, still);
            let (mid, side) = encode(ins[0], ins[1]);
            // The middle, smeared in time, is put on the sides alone:
            // it comes out opposite on the two, so it is gone in mono.
            let made = self.smear.next(mid as f64, spread) as f32;
            let side_wet = side + made * self.width;
            let (left, right) = decode(mid, side_wet);
            let wet = [left, right];
            let mut outs = [0.0f32; 2];
            let mut sent = 0.0;
            for ch in 0..2 {
                // The Mix, plain or by band: by band it is late by
                // what the bands need.
                outs[ch] = self.bands.next(ch, ins[ch], wet[ch]);
                sent += self.matcher.made(ch, outs[ch]);
            }
            // Matched to what came in before the output trim, which is
            // then the person's own to set on top. What it is matched
            // to waits as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let output = output * self.matcher.next(came, sent, matching);
            // Soloing and weighing the halves come last, after the
            // level is matched on the whole: a solo is for hearing.
            let (mid, side) = encode(outs[0], outs[1]);
            let (mid, side) = self.halves.weigh(mid, side, balance, listen);
            let (left, right) = decode(mid, side);
            // Hearing what is followed is for setting it by ear: it
            // is played as it is, in place of what was made.
            let outs = match hearing {
                true => [listened.left, listened.right],
                false => [left * output, right * output],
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
        block.meter(STILL, self.stillness.get() as f64);
        block.meter(
            NOTE,
            self.reading
                .filter(|r| r.sure >= STILL_SURE)
                .map_or(0.0, |r| note_fraction(r.hz) as f64),
        );
        block.meter(WIDTH, self.width as f64);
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

kit_vst3::export!(Stillwide);
kit_clap::export!(Stillwide);
