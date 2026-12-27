//! Rounds: an echo that rings the changes. Its loop is a row of four
//! to eight places in time with the song, and every time the sound
//! goes round the places swap in neighbouring pairs, by the next
//! change of Plain Hunt or Plain Bob, as a tower's bells do. So each
//! repeat is the one before it rung one change further, no place
//! moves more than a step at a time, and after a whole course the
//! phrase comes back round to the order it was played in.

mod echo;
mod ring;

use echo::{Echo, Ring};
pub use echo::{LONGEST_ROW_S, NOTES, stroke_of};
use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range, toggle};
use kit_dsp::{BandMix, Bands, Match, Smooth};
pub use ring::{
    BOB, HELD, HUNT, LEAST_BELLS, LONGEST_COURSE, MOST_BELLS, came_from, change, course, row,
};

// Indexes into PARAMS, for `Block`.
pub const METHOD: usize = 0;
pub const BELLS: usize = 1;
pub const STROKE: usize = 2;
pub const STROKE_MS: usize = 3;
pub const FALL: usize = 4;
pub const FREEZE: usize = 5;
pub const EDGES: usize = 6;
pub const OUTPUT: usize = 7;
pub const MIX: usize = 8;
pub const BYPASS: usize = 9;
pub const MATCH: usize = 10;
pub const BANDS: usize = 11;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const ROW_NOW: usize = 2;
pub const PLACE_NOW: usize = 3;
pub const STROKE_NOW: usize = 4;

/// The longest stroke the page is told of, in ms: the meter of the
/// stroke as it is now is a share of this.
pub const LONGEST_STROKE_MS: f64 = 1500.0;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

pub struct Rounds {
    rate: f32,
    echo: Echo,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
}

impl Plugin for Rounds {
    const CATEGORY: kit::Category = kit::Category::Delay;
    const INFO: &'static Info = &Info {
        name: "Rounds",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "An echo that rings the changes on what you play",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.rounds",
        vst3_processor: [0xB7AB_8C7B, 0x9471_676C, 0x3028_2271, 0x48F3_B0C1],
        vst3_controller: [0xB1B5_F0B1, 0x1FB0_20A4, 0xB55C_54B5, 0xB9EF_F53A],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 560),
        min_size: (615, 420),
    };

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        list(
            0,
            "method",
            "Method",
            "Ringing",
            &["Plain hunt", "Plain bob", "Held"],
            HUNT,
        )
        .about("How the places swap each time round: Held swaps none, a plain echo"),
        range(1, "bells", "Bells", "Ringing", (4.0, 8.0, 8.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many places the row has: the echo is this many strokes long"),
        list(
            2,
            "stroke",
            "Stroke",
            "Time",
            &[
                "Free",
                "1/32",
                "1/16",
                "1/8 triplet",
                "1/8",
                "1/4 triplet",
                "1/4",
                "1/2",
            ],
            4,
        )
        .about(
            "How long one place is, as a note of the host's tempo; Free is the time set by hand",
        ),
        range(
            3,
            "stroke_ms",
            "Stroke time",
            "Time",
            (40.0, 1000.0, 250.0),
            "ms",
        )
        .skew(2.0)
        .decimals(0)
        .about("How long one place is with Stroke at Free, or when the host gives no tempo"),
        range(4, "fall", "Fall", "Level", (-24.0, -1.0, -2.0), "dB")
            .decimals(1)
            .about("How much quieter each time round is than the one before it"),
        toggle(5, "freeze", "Freeze", "Level", false).about(
            "Nothing new goes in: what is going round keeps ringing the changes, as loud as it is",
        ),
        range(6, "edges", "Edges", "Time", (1.0, 30.0, 5.0), "ms")
            .decimals(1)
            .about(
                "How long each place takes to give way to the next: short for drums, long for pads",
            ),
        range(7, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::mix(8),
        kit::bypass(9),
        kit::level_match(10),
        kit::band_count(11),
        kit::band_border(12, 1),
        kit::band_border(13, 2),
        kit::band_border(14, 3),
        kit::band_border(15, 4),
        kit::band_border(16, 5),
        kit::band_mix(17, 1),
        kit::band_mix(18, 2),
        kit::band_mix(19, 3),
        kit::band_mix(20, 4),
        kit::band_mix(21, 5),
        kit::band_mix(22, 6),
        // Ids 40 to 44 are the meters'.
    ];

    const METERS: &'static [Param] = &[
        meter(40, "input", "In"),
        meter(41, "level", "Out"),
        // Where in the course the ringing is, as a share of the
        // longest course, and which place is sounding, as a share of
        // the most places: the page works out the rows itself.
        meter(42, "row_now", "Row").fraction(),
        meter(43, "place_now", "Place").fraction(),
        // The stroke as it is now, as a share of the longest: the page
        // cannot know the host's tempo otherwise.
        meter(44, "stroke_now", "Stroke now").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/ring.js", "text/javascript", include_str!("../ui/ring.js")),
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

    // Only a Mix by band is late: the echo answers after the sound.
    fn latency(&self) -> u32 {
        self.bands.delay() as u32
    }

    // The longest row falling at the least Fall to 60 dB under, and
    // a frozen ring never ends: the host is told the longer of what
    // can be said.
    fn tail(&self) -> u32 {
        (LONGEST_ROW_S * 60.0 * self.rate as f64) as u32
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
        let ring = Ring {
            method: block.choice(METHOD),
            bells: (block.value(BELLS).round() as usize).clamp(LEAST_BELLS, MOST_BELLS),
            note: block.choice(STROKE),
            stroke_ms: block.value(STROKE_MS) as f64,
            fall: db_to_gain(block.value(FALL)),
            frozen: block.on(FREEZE),
            edge_ms: block.value(EDGES) as f64,
        };
        self.echo.begin(&ring, &block.transport);
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let output = self.output.next(output);
            let mut dry = [0.0f32; 2];
            for (ch, dry) in dry.iter_mut().enumerate() {
                *dry = block.input(ch).get(i).copied().unwrap_or(0.0);
            }
            let rung = self.echo.next(dry);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate() {
                *out = self.bands.next(ch, dry[ch], dry[ch] + rung[ch]);
                came += self.matcher.came(ch, dry[ch]);
                made += self.matcher.made(ch, *out);
            }
            // What it is matched to waits as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let gain = self.matcher.next(came, made, matching) * output;
            for (ch, out) in outs.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = out * gain;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        let (row, place) = self.echo.now();
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(ROW_NOW, row as f64 / LONGEST_COURSE as f64);
        block.meter(PLACE_NOW, place as f64 / MOST_BELLS as f64);
        block.meter(
            STROKE_NOW,
            (self.echo.stroke_ms() / LONGEST_STROKE_MS).min(1.0),
        );
    }
}

kit_vst3::export!(Rounds);
kit_clap::export!(Rounds);
