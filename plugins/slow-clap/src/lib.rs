//! Slow Clap: an echo that falls into step with itself. Every sound is
//! answered by a crowd of echoes, each with a pace of its own, that
//! start scattered across the beat. Each hears the others and moves
//! towards them between one repeat and the next, as an audience's
//! clapping does, so a loose clatter closes up, repeat by repeat, into
//! one beat; or two, three or four camps of them round it. How hard
//! they pull against how unlike their paces are decides whether they
//! ever agree.

mod crowd;
mod echo;

pub use crowd::{Crowd, MOST_ROUNDS, MOST_VOICES, Rule, crowd, places};
use echo::{Asked, Echo, PIECE};
pub use echo::{LONGEST_S, share};
use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::{BandMix, Bands, Match, Smooth};

// Indexes into PARAMS, for `Block`.
pub const VOICES: usize = 0;
pub const SCATTER: usize = 1;
pub const PULL: usize = 2;
pub const PACE: usize = 3;
pub const SYNC: usize = 4;
pub const BEAT: usize = 5;
pub const REPEATS: usize = 6;
pub const LEAD: usize = 7;
pub const CAMPS: usize = 8;
pub const FIRST: usize = 9;
pub const FALL: usize = 10;
pub const TONE: usize = 11;
pub const WIDTH: usize = 12;
pub const GATHER: usize = 13;
pub const OUTPUT: usize = 14;
pub const MIX: usize = 15;
pub const BYPASS: usize = 16;
pub const MATCH: usize = 17;
pub const BANDS: usize = 18;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const BEAT_NOW: usize = 2;

/// The slowest beat, in ms, whether set or taken from the host.
pub const SLOWEST_MS: f64 = 2000.0;
/// What each choice of Tempo is, in quarter notes; the first is none.
const NOTES: [f64; 7] = [0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0];

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

pub struct SlowClap {
    rate: f32,
    echo: Echo,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
}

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

impl Plugin for SlowClap {
    const CATEGORY: kit::Category = kit::Category::Delay;
    const INFO: &'static Info = &Info {
        name: "Slow Clap",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A crowd of echoes that starts out of step and falls into it",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.slow-clap",
        vst3_processor: [0x00BE_7010, 0x6097_92E2, 0x7E83_3B7F, 0x8395_7F86],
        vst3_controller: [0xDB98_F00F, 0x32F6_777B, 0x06D1_C5EA, 0x6323_B866],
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
        range(0, "voices", "Voices", "Crowd", (2.0, 12.0, 8.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many echoes answer each sound, once a beat each"),
        range(1, "scatter", "Scatter", "Crowd", (0.0, 100.0, 70.0), "%")
            .decimals(0)
            .about("How much of a beat the first claps are spread over"),
        range(2, "pull", "Pull", "Crowd", (-100.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How hard each voice is drawn into step with the rest; under 0, out of it"),
        range(3, "pace", "Own pace", "Crowd", (0.0, 8.0, 2.0), "%")
            .decimals(1)
            .about(
                "How unlike the voices' own speeds are: too much for Pull, and they never agree",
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
            .about("How long from one round of claps to the next, with Tempo at Free"),
        range(6, "repeats", "Repeats", "Beat", (1.0, 12.0, 8.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many rounds of claps there are"),
        range(7, "lead", "Lead", "Beat", (0.0, 100.0, 20.0), "%")
            .decimals(0)
            .about("How much the voices listen to the beat you set and not to each other"),
        list(
            8,
            "camps",
            "Camps",
            "Crowd",
            &["Together", "Twos", "Threes", "Fours"],
            0,
        )
        .about(
            "How many camps they fall into, spaced evenly round the beat: one, two, three or four",
        ),
        range(9, "first", "First", "Level", (-36.0, 0.0, -4.0), "dB")
            .decimals(1)
            .about("How loud the first round is, against the sound that set it off"),
        range(10, "fall", "Fall", "Level", (-12.0, 0.0, -1.5), "dB")
            .decimals(1)
            .about("How much quieter each round is than the one before it"),
        range(
            11,
            "tone",
            "Tone",
            "Sound",
            (500.0, 20_000.0, 10_000.0),
            "Hz",
        )
        .skew(3.0)
        .decimals(0)
        .about("Where each round loses its top, once more than the round before; at the top, none"),
        range(12, "width", "Width", "Sound", (0.0, 100.0, 80.0), "%")
            .decimals(0)
            .about("How far apart the voices stand from left to right"),
        range(13, "gather", "Gather", "Sound", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How far the voices come in to the middle as they fall into step"),
        range(14, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::mix(15),
        kit::bypass(16),
        kit::level_match(17),
        kit::band_count(18),
        kit::band_border(19, 1),
        kit::band_border(20, 2),
        kit::band_border(21, 3),
        kit::band_border(22, 4),
        kit::band_border(23, 5),
        kit::band_mix(24, 1),
        kit::band_mix(25, 2),
        kit::band_mix(26, 3),
        kit::band_mix(27, 4),
        kit::band_mix(28, 5),
        kit::band_mix(29, 6),
        // Ids 40 to 42 are the meters'.
    ];

    const METERS: &'static [Param] = &[
        meter(40, "input", "In"),
        meter(41, "level", "Out"),
        // The beat as it is now, as a share of the slowest: the page
        // cannot know the host's tempo otherwise.
        meter(42, "beat_now", "Beat now").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/crowd.js",
            "text/javascript",
            include_str!("../ui/crowd.js"),
        ),
    ];

    fn new() -> Self {
        // A rate so low that nothing to speak of is kept until the
        // host says what its rate is.
        let rate = 1_000.0;
        Self {
            rate,
            echo: Echo::new(rate),
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
        }
    }

    fn settle(&mut self, settings: &[f64]) {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        BandMix::read(at, MIX, BANDS).latency_ms()
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        self.echo = Echo::new(rate);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(1.0, EASE_MS, rate);
    }

    // Only a Mix by band is late: the crowd answers after the sound.
    fn latency(&self) -> u32 {
        self.bands.delay() as u32
    }

    fn tail(&self) -> u32 {
        (LONGEST_S * self.rate as f64) as u32
    }

    fn reset(&mut self) {
        self.echo.reset();
        self.bands.reset();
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
                rounds: block.value(REPEATS).round() as usize,
                scatter: share(SCATTER),
                pull: share(PULL),
                pace: share(PACE),
                lead: share(LEAD),
                camps: block.choice(CAMPS) + 1,
            },
            beat_ms: beat_ms(
                block.choice(SYNC),
                block.value(BEAT) as f64,
                block.transport.tempo,
            ),
            first_db: block.value(FIRST),
            fall_db: block.value(FALL),
            width: share(WIDTH),
            gather: share(GATHER),
            tone_hz: block.value(TONE),
        };
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut from = 0;
        while from < block.frames() {
            let n = PIECE.min(block.frames() - from);
            let mut ins = [[0.0f32; PIECE]; 2];
            for (ch, piece) in ins.iter_mut().enumerate() {
                if let Some(x) = block.input(ch).get(from..from + n) {
                    piece[..n].copy_from_slice(x);
                }
            }
            self.echo.ask(&asked);
            let claps = self.echo.next(&ins, n, asked.tone_hz);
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
        block.meter(BEAT_NOW, asked.beat_ms / SLOWEST_MS);
    }
}

kit_vst3::export!(SlowClap);
kit_clap::export!(SlowClap);
