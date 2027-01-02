//! At Odds: the partials of a sound that rub against each other are
//! put on opposite sides of the field, and those that rub with nothing
//! stay in the middle. The partials are found in the middle of the
//! sound a frame at a time, each pair weighed by how roughly it beats
//! as an ear hears it (the kit's `rub::pair`), and each partial taken
//! out from the middle as far as its roughest pair asks, on the side
//! away from what it rubs with (`odds`). What is moved is put on the
//! sides alone, so mono is the sound as it came in.

pub mod odds;

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::{BandMix, Bands, Match, MidSide, Smooth, Wait, decode, encode};
use odds::{Asked, LONG, MOST_SHOWN, Odds};

// Indexes into PARAMS, for `Block`.
pub const APART: usize = 0;
pub const FROM: usize = 1;
pub const TO: usize = 2;
pub const RISE: usize = 3;
pub const FALL: usize = 4;
pub const FRAME: usize = 5;
pub const MIX: usize = 6;
pub const OUTPUT: usize = 7;
pub const BYPASS: usize = 8;
pub const MATCH: usize = 9;
pub const LISTEN: usize = 10;
pub const BALANCE: usize = 11;
pub const GUARD: usize = 12;
pub const BANDS: usize = 13;
pub const SLOPE: usize = 25;
pub const SIDES_MAKEUP: usize = 26;
pub const SIDES_TAKEN: usize = 27;
pub const SIDES_HIGHER: usize = 28;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
/// How much of the middle was put on the sides in the last frame.
pub const MOVED: usize = 2;
/// For each partial shown, lowest first: where it stands, its pitch,
/// how loud it is, and which of the others it rubs with most.
pub const PLACES: usize = 3;
pub const PITCHES: usize = PLACES + MOST_SHOWN;
pub const SIZES: usize = PITCHES + MOST_SHOWN;
pub const PARTNERS: usize = SIZES + MOST_SHOWN;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// A pitch as a meter's fraction, and back: 40 Hz to 5,120 Hz, seven
/// octaves, evenly by octave. The page reads it the same way
/// (`ui/odds.js`).
pub const PITCH_LOW: f64 = 40.0;
pub const PITCH_OCTAVES: f64 = 7.0;

pub fn pitch_fraction(hz: f64) -> f64 {
    ((hz / PITCH_LOW).max(1e-9).log2() / PITCH_OCTAVES).clamp(0.0, 1.0)
}

/// A partner as a meter's fraction: nought for none, and the partner
/// `index` of those shown as `(index + 1) / MOST_SHOWN`.
pub fn partner_fraction(partner: Option<usize>) -> f64 {
    partner.map_or(0.0, |index| (index + 1) as f64 / MOST_SHOWN as f64)
}

pub struct AtOdds {
    // The choice of Frame, as it stood when the plugin was last started.
    frame: usize,
    odds: Box<Odds>,
    wait: [Wait; 2],
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
    halves: MidSide,
}

// The meters of the partials, which no host needs to show a person
// but the page draws from.
macro_rules! partials {
    ($($place_id:expr, $place:expr, $pitch_id:expr, $pitch:expr, $size_id:expr, $size:expr, $with_id:expr, $with:expr;)*) => {
        &[
            meter(60, "input", "In"),
            meter(61, "level", "Out"),
            meter(62, "moved", "Moved").fraction(),
            $(meter($place_id, $place, "Place").fraction(),)*
            $(meter($pitch_id, $pitch, "Pitch").fraction(),)*
            $(meter($size_id, $size, "Size").fraction(),)*
            $(meter($with_id, $with, "Rubs with").fraction(),)*
        ]
    };
}

fn fresh(rate: f32, frame: usize) -> (Box<Odds>, [Wait; 2]) {
    let odds = Box::new(Odds::new(rate, frame));
    let late = odds.delay();
    (odds, [Wait::new(late), Wait::new(late)])
}

impl Plugin for AtOdds {
    const CATEGORY: kit::Category = kit::Category::Spatial;
    const INFO: &'static Info = &Info {
        name: "At Odds",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The partials that rub against each other put on opposite sides",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.at-odds",
        vst3_processor: [0x8F5B_8B78, 0xD7B1_0CFE, 0xEEE1_62F7, 0xF98B_B7D8],
        vst3_controller: [0x6913_AD37, 0x9CD1_9DF4, 0x4ED7_984D, 0xD942_6BBA],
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

    // The ids are fixed for good once shipped. A new setting takes the
    // next id and goes wherever it reads best; none is ever reused.
    // From and To are not Rough Patch's: they weigh one pair, not the
    // whole sound, so they have keys of their own.
    const PARAMS: &'static [Param] = &[
        range(0, "apart", "Apart", "Partials", (0.0, 100.0, 80.0), "%")
            .decimals(0)
            .about("How far apart two partials that rub as much as To are put, one each side: at 100 one is hard left and the other hard right"),
        range(1, "pair_from", "From", "Rub", (0.0, 100.0, 15.0), "%")
            .decimals(0)
            .about("How roughly a pair must beat before its partials start to part: 100 is two partials as loud as each other at the spacing where they rub most"),
        range(2, "pair_to", "To", "Rub", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How roughly a pair must beat to be put all the way apart"),
        range(3, "part_rise", "Rise", "Rub", (5.0, 1000.0, 40.0), "ms")
            .skew(2.5)
            .decimals(0)
            .about("How quickly a partial goes out to its side once it starts to rub"),
        range(4, "part_fall", "Fall", "Rub", (10.0, 4000.0, 300.0), "ms")
            .skew(2.5)
            .decimals(0)
            .about("How quickly it comes back to the middle once it rubs with nothing"),
        list(5, "frame", "Frame", "Partials", &["85 ms", "170 ms"], LONG)
            .about("How long a stretch of the sound the partials are read from. Longer tells close partials apart lower down; shorter is sooner, and keeps up with a quick part"),
        kit::mix(6),
        range(7, "output", "Output", "Level", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::bypass(8),
        kit::level_match(9),
        kit::listen(10),
        kit::balance(11),
        kit::sides_from(12),
        kit::band_count(13),
        kit::band_border(14, 1),
        kit::band_border(15, 2),
        kit::band_border(16, 3),
        kit::band_border(17, 4),
        kit::band_border(18, 5),
        kit::band_mix(19, 1),
        kit::band_mix(20, 2),
        kit::band_mix(21, 3),
        kit::band_mix(22, 4),
        kit::band_mix(23, 5),
        kit::band_mix(24, 6),
        kit::sides_slope(25),
        kit::sides_makeup(26),
        // Ids 60 and up are the meters'.
        kit::sides_taken(27),
        kit::sides_higher(28),
    ];

    const METERS: &'static [Param] = partials! {
        70, "place_1", 82, "pitch_1", 94, "size_1", 106, "with_1";
        71, "place_2", 83, "pitch_2", 95, "size_2", 107, "with_2";
        72, "place_3", 84, "pitch_3", 96, "size_3", 108, "with_3";
        73, "place_4", 85, "pitch_4", 97, "size_4", 109, "with_4";
        74, "place_5", 86, "pitch_5", 98, "size_5", 110, "with_5";
        75, "place_6", 87, "pitch_6", 99, "size_6", 111, "with_6";
        76, "place_7", 88, "pitch_7", 100, "size_7", 112, "with_7";
        77, "place_8", 89, "pitch_8", 101, "size_8", 113, "with_8";
        78, "place_9", 90, "pitch_9", 102, "size_9", 114, "with_9";
        79, "place_10", 91, "pitch_10", 103, "size_10", 115, "with_10";
        80, "place_11", 92, "pitch_11", 104, "size_11", 116, "with_11";
        81, "place_12", 93, "pitch_12", 105, "size_12", 117, "with_12";
    };

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/odds.js", "text/javascript", include_str!("../ui/odds.js")),
    ];

    fn new() -> Self {
        // A rate so low that little is kept until the host says what
        // its rate is.
        let rate = 1_000.0;
        let (odds, wait) = fresh(rate, LONG);
        Self {
            frame: LONG,
            odds,
            wait,
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            halves: MidSide::new(rate),
        }
    }

    fn latency(&self) -> u32 {
        (self.odds.delay() + self.bands.delay()) as u32
    }

    // Nothing rings on: the last of the sound is as late as the rest.
    fn tail(&self) -> u32 {
        self.latency()
    }

    // The Mix by band is late by what its bands need and the partials
    // by the frame they are read in, as they stood when the plugin was
    // last started.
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
        (self.odds, self.wait) = fresh(rate, self.frame);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(1.0, EASE_MS, rate);
        self.halves = MidSide::new(rate);
    }

    fn reset(&mut self) {
        self.odds.reset();
        self.wait.iter_mut().for_each(Wait::reset);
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
        // The partials are worked a frame at a time, so a moved
        // setting is faded to by the frames themselves.
        let asked = Asked {
            apart: block.value(APART) as f64 / 100.0,
            from: block.value(FROM) as f64 / 100.0,
            to: block.value(TO) as f64 / 100.0,
            rise: block.value(RISE) as f64 * 0.001,
            fall: block.value(FALL) as f64 * 0.001,
        };

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let output = self.output.next(output);
            let ins = [sample(block, 0, i), sample(block, 1, i)];
            let (mid, _) = encode(ins[0], ins[1]);
            let to_side = self.odds.next(mid, &asked) as f32;
            // The sound itself is only made to wait. Each partial's
            // place is added to the sides, opposite on the two, so it
            // is gone in mono.
            let dry = [self.wait[0].next(ins[0]), self.wait[1].next(ins[1])];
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
        block.meter(MOVED, self.odds.moved());
        // The partials shown, lowest first; an empty place reads nought
        // for its size, which a partial that is heard never does.
        for index in 0..MOST_SHOWN {
            let (place, pitch, size, with) = match self.odds.shown(index) {
                Some(p) => (
                    0.5 + 0.5 * p.place * asked.apart,
                    pitch_fraction(p.hz),
                    to_fraction(p.size as f32).max(0.01),
                    partner_fraction(p.partner),
                ),
                None => (0.5, 0.0, 0.0, 0.0),
            };
            block.meter(PLACES + index, place);
            block.meter(PITCHES + index, pitch);
            block.meter(SIZES + index, size);
            block.meter(PARTNERS + index, with);
        }
    }
}

// Sample `i` of input `ch`; a mono input answers for both sides.
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(AtOdds);
kit_clap::export!(AtOdds);
