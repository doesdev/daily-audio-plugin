//! Seating Plan: every note of a chord given a seat of its own across
//! the stereo field. The notes are found in the middle of the sound a
//! frame at a time, each with the overtones that belong to it
//! (`seats`), and each is put whole at its place from left to right
//! by its rank among the others. What is moved is put on the sides
//! alone, so mono is the sound as it came in.

pub mod seats;

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::{BandMix, Bands, Match, MidSide, Smooth, decode, encode};
use seats::{Asked, EVEN, MOST_SEATS, Seats};
pub use seats::{FROM_THE_MIDDLE, HIGH_TO_LOW, LOW_TO_HIGH};

// Indexes into PARAMS, for `Block`.
pub const SPREAD: usize = 0;
pub const ORDER: usize = 1;
pub const SEATS: usize = 2;
pub const GLIDE: usize = 3;
pub const FIT: usize = 4;
pub const MIX: usize = 5;
pub const OUTPUT: usize = 6;
pub const BYPASS: usize = 7;
pub const MATCH: usize = 8;
pub const LISTEN: usize = 9;
pub const BALANCE: usize = 10;
pub const GUARD: usize = 11;
pub const BANDS: usize = 12;
pub const SLOPE: usize = 24;
pub const SIDES_MAKEUP: usize = 25;
pub const SIDES_TAKEN: usize = 27;
pub const SIDES_HIGHER: usize = 28;
pub const FRAME: usize = 26;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
/// Where each seated note stands, left to right; then its pitch, and
/// how loud it is, lowest note first.
pub const PLACES: usize = 2;
pub const PITCHES: usize = PLACES + MOST_SEATS;
pub const SIZES: usize = PITCHES + MOST_SEATS;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

// A sound held back by a whole number of samples.
struct Wait {
    held: Vec<[f32; 2]>,
    at: usize,
}

impl Wait {
    fn new(by: usize) -> Self {
        Self {
            held: vec![[0.0; 2]; by.max(1)],
            at: 0,
        }
    }

    fn reset(&mut self) {
        self.held.fill([0.0; 2]);
    }

    #[inline]
    fn next(&mut self, x: [f32; 2]) -> [f32; 2] {
        let out = std::mem::replace(&mut self.held[self.at], x);
        self.at = (self.at + 1) % self.held.len();
        out
    }
}

pub struct SeatingPlan {
    // The choice of Frame, as it stood when the plugin was last started.
    frame: usize,
    seats: Box<Seats>,
    wait: Wait,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
    halves: MidSide,
}

// The meters of the seats, which no host needs to show a person but
// the page draws from.
macro_rules! seats {
    ($($place_id:expr, $place:expr, $pitch_id:expr, $pitch:expr, $size_id:expr, $size:expr;)*) => {
        &[
            meter(60, "input", "In"),
            meter(61, "level", "Out"),
            $(meter($place_id, $place, "Seat").fraction(),)*
            $(meter($pitch_id, $pitch, "Pitch").fraction(),)*
            $(meter($size_id, $size, "Size").fraction(),)*
        ]
    };
}

/// A pitch as a meter's fraction, and back: 40 Hz to 5,120 Hz, seven
/// octaves, evenly by octave. The page reads it the same way
/// (`ui/plan.js`).
pub const PITCH_LOW: f64 = 40.0;
pub const PITCH_OCTAVES: f64 = 7.0;

pub fn pitch_fraction(hz: f64) -> f64 {
    ((hz / PITCH_LOW).max(1e-9).log2() / PITCH_OCTAVES).clamp(0.0, 1.0)
}

impl Plugin for SeatingPlan {
    const CATEGORY: kit::Category = kit::Category::Spatial;
    const INFO: &'static Info = &Info {
        name: "Seating Plan",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Every note of a chord given a seat of its own across the stereo field",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.seating-plan",
        vst3_processor: [0xC04B_074F, 0x85ED_0F4D, 0x83D1_13A8, 0x2A1E_DB28],
        vst3_controller: [0x6A8E_B2CF, 0x523E_D017, 0xB059_6DA7, 0xDEB8_3B37],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        // The listen pills, their line and the meters stand on the
        // glass beside the picture: 536 tall at 820 wide.
        size: (820, 680),
        min_size: (615, 510),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "spread", "Spread", "Seats", (0.0, 100.0, 80.0), "%")
            .decimals(0)
            .about("How far from the middle the outermost notes sit: at 100 the end seats are hard left and hard right"),
        list(
            1,
            "order",
            "Order",
            "Seats",
            &["Low to high", "High to low", "From the middle"],
            LOW_TO_HIGH,
        )
        .about("Which note sits where: lowest on the left, lowest on the right, or lowest in the middle with the rest opening out either side of it"),
        range(2, "seats", "Seats", "Seats", (2.0, 8.0, 6.0), "")
            .step(1.0)
            .decimals(0)
            .about("The most notes given a seat at once: the loudest are seated, and the rest stay in the middle"),
        range(3, "glide", "Glide", "Seats", (0.0, 2000.0, 250.0), "ms")
            .skew(2.0)
            .step(5.0)
            .decimals(0)
            .about("How long a note takes to walk to its new seat when the chord changes; a note that has just begun sits straight down"),
        range(4, "fit", "Fit", "Notes", (5.0, 80.0, 30.0), "cents")
            .step(1.0)
            .decimals(0)
            .about("How far from a whole multiple of a note an overtone may be and still go with it: more for a piano or a bell, less to keep two close notes apart"),
        kit::mix(5),
        range(6, "output", "Output", "Level", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::bypass(7),
        kit::level_match(8),
        kit::listen(9),
        kit::balance(10),
        kit::sides_from(11),
        kit::band_count(12),
        kit::band_border(13, 1),
        kit::band_border(14, 2),
        kit::band_border(15, 3),
        kit::band_border(16, 4),
        kit::band_border(17, 5),
        kit::band_mix(18, 1),
        kit::band_mix(19, 2),
        kit::band_mix(20, 3),
        kit::band_mix(21, 4),
        kit::band_mix(22, 5),
        kit::band_mix(23, 6),
        kit::sides_slope(24),
        kit::sides_makeup(25),
        list(26, "frame", "Frame", "Notes", &["43 ms", "85 ms", "170 ms"], EVEN)
            .about("How long a stretch of the sound the notes are read from. Longer tells low notes that lie close together apart; shorter is sooner, and keeps up with a quick part"),
        // Ids 60 and up are the meters'.
        kit::sides_taken(27),
        kit::sides_higher(28),
    ];

    const METERS: &'static [Param] = seats! {
        70, "place_1", 80, "pitch_1", 90, "size_1";
        71, "place_2", 81, "pitch_2", 91, "size_2";
        72, "place_3", 82, "pitch_3", 92, "size_3";
        73, "place_4", 83, "pitch_4", 93, "size_4";
        74, "place_5", 84, "pitch_5", 94, "size_5";
        75, "place_6", 85, "pitch_6", 95, "size_6";
        76, "place_7", 86, "pitch_7", 96, "size_7";
        77, "place_8", 87, "pitch_8", 97, "size_8";
    };

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/plan.js", "text/javascript", include_str!("../ui/plan.js")),
    ];

    fn new() -> Self {
        // A rate so low that little is kept until the host says what
        // its rate is.
        let rate = 1_000.0;
        let seats = Box::new(Seats::new(rate, EVEN));
        Self {
            frame: EVEN,
            wait: Wait::new(seats.delay()),
            seats,
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            halves: MidSide::new(rate),
        }
    }

    fn latency(&self) -> u32 {
        (self.seats.delay() + self.bands.delay()) as u32
    }

    // Nothing rings on: the last of the sound is as late as the rest.
    fn tail(&self) -> u32 {
        self.latency()
    }

    // The Mix by band is late by what its bands need and the seats by
    // the frame they are read in, and only as they stood when the plugin was last started.
    fn settle(&mut self, settings: &[f64]) {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = kit::mix_by_band::<Self>(settings);
        self.frame = at(FRAME).round() as usize;
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        4 * kit::mix_by_band::<Self>(settings).latency_ms() + at(FRAME).round() as u32
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        *self.seats = Seats::new(rate, self.frame);
        self.wait = Wait::new(self.seats.delay());
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(1.0, EASE_MS, rate);
        self.halves = MidSide::new(rate);
    }

    fn reset(&mut self) {
        self.seats.reset();
        self.wait.reset();
        self.bands.reset();
        self.halves.reset();
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        let makeup = block.value(SIDES_MAKEUP) / 100.0;
        self.halves.make_up(makeup, block.hearing_guard());
        self.halves.watch(block.guarded());
        self.halves.take(block.value(SIDES_TAKEN) / 100.0);
        let corner = kit::sides_corner(block.value(GUARD), block.value(SIDES_HIGHER));
        self.halves.guard(corner, block.choice(SLOPE));
        // The seats are worked a frame at a time, so a moved setting
        // is faded to by the frames themselves.
        let asked = Asked {
            spread: block.value(SPREAD) as f64 / 100.0,
            order: block.choice(ORDER),
            seats: block.value(SEATS).round() as usize,
            glide: block.value(GLIDE) as f64 * 0.001,
            fit: block.value(FIT) as f64,
        };

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let output = self.output.next(output);
            let ins = [sample(block, 0, i), sample(block, 1, i)];
            let (mid, _) = encode(ins[0], ins[1]);
            let to_side = self.seats.next(mid, &asked) as f32;
            // The sound itself is only made to wait. Each note's seat
            // is added to the sides, opposite on the two, so it is
            // gone in mono.
            let dry = self.wait.next(ins);
            let wet = [dry[0] + to_side, dry[1] - to_side];
            let came = self.matcher.came(0, dry[0]) + self.matcher.came(1, dry[1]);
            let mut outs = [0.0f32; 2];
            let mut sent = 0.0;
            for ch in 0..2 {
                outs[ch] = self.bands.next(ch, dry[ch], wet[ch]);
                sent += self.matcher.made(ch, outs[ch]);
            }
            // Matched to what came in before the output trim, which is
            // then the person's own to set on top.
            let came = self.bands.wait(0, came);
            let output = output * self.matcher.next(came, sent, matching);
            // Soloing and weighing the halves come last, after the
            // level is matched on the whole: a solo is for hearing.
            let (mid, side) = encode(outs[0], outs[1]);
            let (mid, side) = self.halves.weigh(mid, side, balance, listen);
            let (left, right) = decode(mid, side);
            let outs = [left * output, right * output];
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
        // The seated notes, lowest first; an empty seat reads nought
        // for its size, which a note that is heard never does.
        for index in 0..MOST_SEATS {
            let (place, pitch, size) = match self.seats.seated(index) {
                Some(seat) => (
                    0.5 + 0.5 * seat.place * asked.spread,
                    pitch_fraction(seat.hz),
                    to_fraction(seat.size as f32).max(0.01),
                ),
                None => (0.5, 0.0, 0.0),
            };
            block.meter(PLACES + index, place);
            block.meter(PITCHES + index, pitch);
            block.meter(SIZES + index, size);
        }
    }
}

// Sample `i` of input `ch`; a mono input answers for both sides.
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(SeatingPlan);
kit_clap::export!(SeatingPlan);
