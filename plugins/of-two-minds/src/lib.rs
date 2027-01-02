//! Of Two Minds: an echo with two crowds of repeats, one on the left
//! and one on the right. Each voice of each crowd answers the sound
//! once a beat, a little early or late, and once a beat moves towards
//! the others: pulled hard by its own crowd, faintly by the other, and
//! hearing them all a little late. Two crowds alike in every way need
//! not end alike: one side can close into a single repeat while the
//! other stays a clatter that swells towards agreeing and falls apart.

mod minds;

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::{BandMix, Bands, EchoTap, Match, Smooth, TAP_PIECE, TapEcho, Taps, tap_share};
pub use minds::{LEFT, MOST_A_SIDE, Minds, RIGHT, Rule, place};
use std::f64::consts::{FRAC_PI_4, SQRT_2};

// Indexes into PARAMS, for `Block`.
pub const VOICES: usize = 0;
pub const PULL: usize = 1;
pub const ACROSS: usize = 2;
pub const LAG: usize = 3;
pub const SYNC: usize = 4;
pub const BEAT: usize = 5;
pub const REPEATS: usize = 6;
pub const SPREAD: usize = 7;
pub const FIRST: usize = 8;
pub const FALL: usize = 9;
pub const TONE: usize = 10;
pub const WIDTH: usize = 11;
pub const OUTPUT: usize = 12;
pub const MIX: usize = 13;
pub const BYPASS: usize = 14;
pub const MATCH: usize = 15;
pub const BANDS: usize = 16;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const AGREED: [usize; 2] = [2, 3];
/// The first of the twelve meters that say where each voice claps:
/// the left crowd's six, then the right's.
pub const PLACES: usize = 4;

/// The most rounds of repeats.
pub const MOST_ROUNDS: usize = 12;
/// The slowest beat, in ms, whether set or taken from the host.
pub const SLOWEST_MS: f64 = 2000.0;
/// The furthest back a clap can be, in seconds: the slowest beat, the
/// most rounds and the latest voice, with room.
pub const LONGEST_S: f64 = 28.0;
/// What each choice of Tempo is, in quarter notes; the first is none.
const NOTES: [f64; 7] = [0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0];

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// The beat in ms: a note of the host's tempo, or with none chosen or
/// no tempo told, the one set by hand.
pub fn beat_ms(sync: usize, by_hand: f64, tempo: Option<f64>) -> f64 {
    let note = NOTES[sync.min(NOTES.len() - 1)];
    match tempo {
        Some(bpm) if note > 0.0 && bpm.is_finite() && bpm > 0.0 => note * 60_000.0 / bpm,
        _ => by_hand,
    }
    .clamp(60.0, SLOWEST_MS)
}

/// What a block's settings ask of the echo, beside where the crowds
/// have got to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Asked {
    pub rule: Rule,
    pub beat_ms: f64,
    pub rounds: usize,
    pub spread: f64,
    pub first_db: f32,
    pub fall_db: f32,
    pub width: f64,
}

/// Every clap there is, for where the crowds stand now: each voice of
/// a crowd claps `spread` of a beat either side of each beat for as
/// far as it is out, a round a beat, every one of a crowd on its side.
pub fn taps(minds: &Minds, asked: &Asked, rate: f32) -> Taps {
    let voices = minds.voices();
    let mut out = Taps {
        voices: 2 * voices,
        rounds: asked.rounds.clamp(1, MOST_ROUNDS),
        ..Taps::NONE
    };
    for side in [LEFT, RIGHT] {
        let off: [f64; MOST_A_SIDE] = std::array::from_fn(|v| asked.spread * minds.placed(side, v));
        let share = tap_share(&off[..voices], asked.beat_ms);
        let pan = if side == LEFT {
            -asked.width
        } else {
            asked.width
        };
        let lean = (pan + 1.0) * FRAC_PI_4;
        for round in 0..out.rounds {
            let level = db_to_gain(asked.first_db + round as f32 * asked.fall_db) as f64 * share;
            for (voice, off) in off[..voices].iter().enumerate() {
                let secs = ((round + 1) as f64 + off) * asked.beat_ms * 0.001;
                out.taps[round][side * voices + voice] = EchoTap {
                    back: (secs.clamp(0.001, LONGEST_S) * rate as f64).round() as usize,
                    gains: [
                        (level * SQRT_2 * lean.cos()) as f32,
                        (level * SQRT_2 * lean.sin()) as f32,
                    ],
                };
            }
        }
    }
    out
}

pub struct OfTwoMinds {
    rate: f32,
    echo: TapEcho,
    minds: Minds,
    // Samples since the crowds last took a step.
    since: f64,
    // What the pattern playing was made from, and whether the crowds
    // have moved since.
    played: Option<Asked>,
    moved: bool,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
}

impl Plugin for OfTwoMinds {
    const CATEGORY: kit::Category = kit::Category::Delay;
    const INFO: &'static Info = &Info {
        name: "Of Two Minds",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Two crowds of echoes, a side each, that can come to opposite minds",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.of-two-minds",
        vst3_processor: [0xCA8C_FF96, 0x8A12_FF5D, 0x9EDC_4EF5, 0xCAE4_49A2],
        vst3_controller: [0x7177_77BD, 0x3618_92BB, 0xBF16_D444, 0x21AF_C786],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 640),
        min_size: (615, 480),
    };

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        range(0, "voices", "Voices", "Crowds", (2.0, 6.0, 6.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many echoes each side's crowd has, once a beat each"),
        range(1, "pull", "Pull", "Crowds", (0.0, 100.0, 100.0), "%")
            .decimals(0)
            .about("How far each voice moves towards the others every beat"),
        range(2, "across", "Across", "Crowds", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about(
                "How hard each crowd hears the other against its own: low, each goes its own way; \
                 high, they are one crowd",
            ),
        range(3, "lag", "Lag", "Crowds", (0.0, 90.0, 88.0), "°")
            .decimals(1)
            .about(
                "How late the voices hear each other, as a turn of the beat: near a quarter, \
                 one side can agree while the other never does",
            ),
        list(
            4,
            "sync",
            "Tempo",
            "Beat",
            &[
                "Free",
                "1/16",
                "1/8",
                "1/8 dotted",
                "1/4",
                "1/4 dotted",
                "1/2",
            ],
            0,
        )
        .about("Takes the beat from the host's tempo, as a note; Free is the Beat set by hand"),
        range(5, "beat", "Beat", "Beat", (60.0, 1500.0, 400.0), "ms")
            .skew(2.0)
            .decimals(0)
            .about("How long from one round of claps to the next, and from one step of the crowds to the next, with Tempo at Free"),
        range(6, "repeats", "Repeats", "Beat", (1.0, 12.0, 4.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many rounds of claps answer each sound"),
        range(7, "spread", "Spread", "Beat", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How much of a beat a crowd out of step is spread over"),
        range(8, "first", "First", "Level", (-36.0, 0.0, -4.0), "dB")
            .decimals(1)
            .about("How loud the first round is, against the sound that set it off"),
        range(9, "fall", "Fall", "Level", (-12.0, 0.0, -2.0), "dB")
            .decimals(1)
            .about("How much quieter each round is than the one before it"),
        range(10, "tone", "Tone", "Sound", (500.0, 20_000.0, 10_000.0), "Hz")
            .skew(3.0)
            .decimals(0)
            .about("Where each round loses its top, once more than the round before; at the top, none"),
        range(11, "width", "Width", "Sound", (0.0, 100.0, 100.0), "%")
            .decimals(0)
            .about("How far apart the two crowds stand: at the top, one on each side"),
        range(12, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::mix(13),
        kit::bypass(14),
        kit::level_match(15),
        kit::band_count(16),
        kit::band_border(17, 1),
        kit::band_border(18, 2),
        kit::band_border(19, 3),
        kit::band_border(20, 4),
        kit::band_border(21, 5),
        kit::band_mix(22, 1),
        kit::band_mix(23, 2),
        kit::band_mix(24, 3),
        kit::band_mix(25, 4),
        kit::band_mix(26, 5),
        kit::band_mix(27, 6),
        // Ids 40 to 55 are the meters'.
    ];

    const METERS: &'static [Param] = &[
        meter(40, "input", "In"),
        meter(41, "level", "Out"),
        meter(42, "left", "Left agrees").fraction(),
        meter(43, "right", "Right agrees").fraction(),
        // Where in the beat each voice claps, from a half early (0)
        // through the beat (0.5) to a half late (1).
        meter(44, "l1", "Left 1").fraction(),
        meter(45, "l2", "Left 2").fraction(),
        meter(46, "l3", "Left 3").fraction(),
        meter(47, "l4", "Left 4").fraction(),
        meter(48, "l5", "Left 5").fraction(),
        meter(49, "l6", "Left 6").fraction(),
        meter(50, "r1", "Right 1").fraction(),
        meter(51, "r2", "Right 2").fraction(),
        meter(52, "r3", "Right 3").fraction(),
        meter(53, "r4", "Right 4").fraction(),
        meter(54, "r5", "Right 5").fraction(),
        meter(55, "r6", "Right 6").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/minds.js",
            "text/javascript",
            include_str!("../ui/minds.js"),
        ),
    ];

    fn new() -> Self {
        // A rate so low that nothing to speak of is kept until the
        // host says what its rate is.
        let rate = 1_000.0;
        Self {
            rate,
            echo: TapEcho::new(rate, LONGEST_S),
            minds: Minds::new(MOST_A_SIDE),
            since: 0.0,
            played: None,
            moved: true,
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
        }
    }

    fn settle(&mut self, settings: &[f64]) {
        self.band_start = kit::mix_by_band::<Self>(settings);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        kit::mix_by_band::<Self>(settings).latency_ms()
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        self.echo = TapEcho::new(rate, LONGEST_S);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(1.0, EASE_MS, rate);
        self.reset();
    }

    // Only a Mix by band is late: the crowds answer after the sound.
    fn latency(&self) -> u32 {
        self.bands.delay() as u32
    }

    fn tail(&self) -> u32 {
        (LONGEST_S * self.rate as f64) as u32
    }

    fn reset(&mut self) {
        self.echo.reset();
        self.bands.reset();
        self.minds = Minds::new(self.minds.voices());
        self.since = 0.0;
        self.played = None;
        self.moved = true;
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        let share = |i: usize| block.value(i) as f64 / 100.0;
        let asked = Asked {
            rule: Rule {
                voices: block.value(VOICES).round() as usize,
                pull: share(PULL),
                across: share(ACROSS),
                lag_deg: block.value(LAG) as f64,
            },
            beat_ms: beat_ms(
                block.choice(SYNC),
                block.value(BEAT) as f64,
                block.transport.tempo,
            ),
            rounds: block.value(REPEATS).round() as usize,
            spread: share(SPREAD),
            first_db: block.value(FIRST),
            fall_db: block.value(FALL),
            width: share(WIDTH),
        };
        let tone = block.value(TONE);
        if asked.rule.voices.clamp(1, MOST_A_SIDE) != self.minds.voices() {
            // Another crowd altogether: it begins again.
            self.minds = Minds::new(asked.rule.voices);
            self.since = 0.0;
            self.moved = true;
        }
        let beat = asked.beat_ms * 0.001 * self.rate as f64;
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut from = 0;
        while from < block.frames() {
            let n = TAP_PIECE.min(block.frames() - from);
            if self.since >= beat {
                self.minds.step(&asked.rule);
                self.since -= beat;
                self.moved = true;
            }
            self.since += n as f64;
            if (self.moved || self.played != Some(asked)) && !self.echo.changing() {
                self.echo.put(&taps(&self.minds, &asked, self.rate), tone);
                self.played = Some(asked);
                self.moved = false;
            }
            let mut ins = [[0.0f32; TAP_PIECE]; 2];
            for (ch, piece) in ins.iter_mut().enumerate() {
                if let Some(x) = block.input(ch).get(from..from + n) {
                    piece[..n].copy_from_slice(x);
                }
            }
            let claps = self.echo.next(&ins, n, tone);
            for i in 0..n {
                let output = self.output.next(output);
                let (mut came, mut made) = (0.0, 0.0);
                let mut outs = [0.0f32; 2];
                for (ch, out) in outs.iter_mut().enumerate() {
                    let dry = ins[ch][i];
                    *out = self.bands.next(ch, dry, dry + claps[ch][i]);
                    came += self.matcher.came(ch, dry);
                    made += self.matcher.made(ch, *out);
                }
                // What it is matched to waits as long as the Mix is late.
                let came = self.bands.wait(0, came);
                let gain = self.matcher.next(came, made, matching) * output;
                for (ch, out) in outs.iter().enumerate().take(block.outputs()) {
                    block.output(ch)[from + i] = out * gain;
                }
            }
            from += n;
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        let agreed = self.minds.agreed();
        for side in [LEFT, RIGHT] {
            block.meter(AGREED[side], agreed[side]);
            for voice in 0..MOST_A_SIDE {
                let at = match voice < self.minds.voices() {
                    true => self.minds.placed(side, voice) + 0.5,
                    false => 0.5,
                };
                block.meter(PLACES + side * MOST_A_SIDE + voice, at);
            }
        }
    }
}

kit_vst3::export!(OfTwoMinds);
kit_clap::export!(OfTwoMinds);
