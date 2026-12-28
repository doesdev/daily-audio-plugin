//! Sore Spot: a valve on each of three bands, each pushed by how
//! roughly the notes rub inside its own band. The sound is heard a
//! frame at a time for its partials and how close each pair lies, as
//! an ear finds two close notes rough (`kit_dsp::Ear`), and each pair
//! is counted in the band its lower partial lies in. The rougher a
//! band, the harder its valve is pushed, from Smooth to Rough, and
//! what the push adds in level is taken off again after it. How loud a
//! band is plays no part, so a quiet clash under a loud clean part is
//! still driven.

mod side;

pub use side::{Desk, PICTURE_BYTES, picture_json, write_picture};

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, Side, meter, quality, range};
use kit_dsp::{
    BandRide, Delay, Filters, Follow, Match, Need, OF_MIDDLE, Oversampled, PLAYING_TURNS,
    RENDERING_TURNS, RideShape, Smooth, Tube, TubeShape, pole,
};
pub use kit_dsp::{Ear, RUB_BANDS, WORST, band_of, roughness_by_band};

// Indexes into PARAMS, for `Block`.
pub const SMOOTH: usize = 0;
pub const ROUGH: usize = 1;
pub const FROM: usize = 2;
pub const TO: usize = 3;
pub const RISE: usize = 4;
pub const FALL: usize = 5;
pub const LOW_SPLIT: usize = 6;
pub const HIGH_SPLIT: usize = 7;
pub const GAIN_IN: usize = 8;
pub const TUBE_STAGE: usize = 9;
pub const TUBE_BIAS: usize = 10;
pub const TUBE_GRID: usize = 11;
pub const TUBE_BLOOM: usize = 12;
pub const TUBE_FEEDBACK: usize = 13;
pub const TUBE_SAG: usize = 14;
pub const TUBE_GLOW: usize = 15;
pub const MIX: usize = 16;
pub const OUTPUT: usize = 17;
pub const BYPASS: usize = 18;
pub const MATCH: usize = 19;
pub const OVERSAMPLING: usize = 20;
pub const RENDER: usize = 21;
pub const LEVEL_LINK: usize = 22;
pub const KEY: usize = 23;
pub const KEY_OF: usize = 24;
pub const KEY_FROM: usize = 25;
pub const KEY_TO: usize = 26;
pub const KEY_HEAR: usize = 27;
pub const FILTERS: usize = 28;
pub const PLAYED: usize = 29;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
/// The three bands' readings, low first, then their pushes.
pub const RUB_LOW: usize = 2;
pub const PUSH_LOW: usize = 5;

/// The top of a band's Rough meter and of From and To, in percent of
/// two pure tones at their roughest.
pub const RUB_TOP: f32 = 300.0;

/// The pushes a person can set, in dB: a Push meter's scale.
pub const PUSH_FLOOR: f32 = -12.0;
pub const PUSH_CEILING: f32 = 24.0;

/// Where the low band may meet the middle, and the middle the top, in
/// Hz. They never cross: the ear reads nothing over 6 kHz, and the
/// kit's split holds its second border at 1 kHz or over.
pub const LOW_SPLIT_RANGE: (f64, f64) = (40.0, 900.0);
pub const HIGH_SPLIT_RANGE: (f64, f64) = (1000.0, 6000.0);

/// How far from Smooth toward Rough a reading `rub` (in percent)
/// pushes, for From and To in percent: nothing at From and under, all
/// of it at To and over, in a straight line between. To at or under
/// From is a step at From.
pub fn share_at(rub: f32, from: f32, to: f32) -> f32 {
    match to > from {
        true => ((rub - from) / (to - from)).clamp(0.0, 1.0),
        false => (rub >= from) as u8 as f32,
    }
}

/// The push into a band's valve, in dB, at a reading `rub` in percent.
pub fn push_at(smooth: f32, rough: f32, from: f32, to: f32, rub: f32) -> f32 {
    smooth + (rough - smooth) * share_at(rub, from, to)
}

/// A Push meter's fraction for a push in dB.
pub fn push_fraction(db: f32) -> f32 {
    ((db - PUSH_FLOOR) / (PUSH_CEILING - PUSH_FLOOR)).clamp(0.0, 1.0)
}

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// How often the page's partials are sent, in seconds.
const PICTURE_S: f32 = 0.08;

pub struct SoreSpot {
    rate: f32,
    rendering: bool,
    soon: bool,
    played: bool,
    // A valve a band a side, the low band's two first: on the heap,
    // and made one at a time, as six are too many for a host's stack.
    valves: Vec<Oversampled<Tube>>,
    needs: [[Need; 2]; RUB_BANDS],
    // The sound waits for the ear, less what the split takes, so the
    // reading lies over the moment each valve is working on.
    ear: Box<Ear>,
    held: [Delay; 2],
    split: Box<BandRide>,
    // What the valves are mixed with waits as long as they are late,
    // and so does what each push is taken off by.
    waiting: [Delay; 2],
    ups: [Delay; RUB_BANDS],
    matcher: Match,
    gain_in: Smooth,
    output: Smooth,
    mix: Smooth,
    smooth: Smooth,
    rough: Smooth,
    follow: Follow,
    // Each band's reading eased by Rise and Fall, in percent, and the
    // push it gives, in dB.
    rubs: [f64; RUB_BANDS],
    pushes: [f32; RUB_BANDS],
    since_picture: usize,
    picture: Box<[u8; PICTURE_BYTES]>,
}

fn split_shape(borders: [f32; 2]) -> RideShape {
    // The kit's three bands with nothing ridden: they only part the
    // sound, and sum to it to the sample.
    RideShape {
        borders,
        how_far: 0.0,
        dry: 0.0,
        ..RideShape::default()
    }
}

fn fresh(rate: f32, rendering: bool, soon: bool, played: bool) -> SoreSpot {
    let at = |index: usize| SoreSpot::PARAMS[index].default as f32;
    let valves: Vec<Oversampled<Tube>> = (0..2 * RUB_BANDS)
        .map(|_| {
            Oversampled::new(
                rate,
                Filters::of(rendering || played, soon),
                Tube::new(rate),
            )
        })
        .collect();
    let ear = Box::new(Ear::new(rate));
    let split = Box::new(BandRide::new(
        rate,
        &split_shape([at(LOW_SPLIT), at(HIGH_SPLIT)]),
    ));
    let hold = ear.late().saturating_sub(split.delay());
    let bent = valves_delay(&valves);
    SoreSpot {
        rate,
        rendering,
        soon,
        played,
        valves,
        needs: [[Need::new(rate); 2]; RUB_BANDS],
        ear,
        held: std::array::from_fn(|_| Delay::new(hold + 1)),
        split,
        waiting: std::array::from_fn(|_| Delay::new(bent + 1)),
        ups: std::array::from_fn(|_| Delay::new(bent + 1)),
        matcher: Match::new(rate),
        gain_in: Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate),
        output: Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate),
        mix: Smooth::new(at(MIX) / 100.0, EASE_MS, rate),
        smooth: Smooth::new(at(SMOOTH), EASE_MS, rate),
        rough: Smooth::new(at(ROUGH), EASE_MS, rate),
        follow: Follow::new(rate),
        rubs: [0.0; RUB_BANDS],
        pushes: [at(SMOOTH); RUB_BANDS],
        since_picture: 0,
        picture: Box::new([0; PICTURE_BYTES]),
    }
}

fn valves_delay(valves: &[Oversampled<Tube>]) -> usize {
    valves[0].delay()
}

impl SoreSpot {
    // How long the sound is held before it is split.
    fn hold(&self) -> usize {
        self.ear.late().saturating_sub(self.split.delay())
    }
}

impl Plugin for SoreSpot {
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Sore Spot",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A valve a band, each pushed where its own notes rub",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.sore-spot",
        vst3_processor: [0xE24A_0C34, 0xCB16_3090, 0x3673_6928, 0x6209_30F6],
        vst3_controller: [0xAD31_5726, 0xF18B_CCF7, 0x0D5A_8C75, 0x1FD9_EA42],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 700),
        min_size: (615, 525),
    };

    // The ids are fixed for good once shipped. A new setting takes the
    // next id and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "smooth", "Smooth", "Push", (-12.0, 24.0, 0.0), "dB")
            .decimals(1)
            .about("How hard a band's valve is pushed while its notes agree: a lone note, a fifth, an octave"),
        range(1, "rough", "Rough", "Push", (-12.0, 24.0, 15.0), "dB")
            .decimals(1)
            .about("How hard a band's valve is pushed once its notes rub as much as To; the level is given back after"),
        range(2, "from", "From", "Reading", (0.0, RUB_TOP as f64, 25.0), "%")
            .decimals(0)
            .about("How rough a band must read before its push starts to move from Smooth"),
        range(3, "to", "To", "Reading", (0.0, RUB_TOP as f64, 125.0), "%")
            .decimals(0)
            .about("How rough a band must read to be pushed all the way to Rough"),
        range(4, "rise", "Rise", "Reading", (5.0, 1000.0, 40.0), "ms")
            .skew(2.5)
            .decimals(0)
            .about("How quickly a band's push follows its notes as they turn rougher"),
        range(5, "fall", "Fall", "Reading", (10.0, 4000.0, 300.0), "ms")
            .skew(2.5)
            .decimals(0)
            .about("How quickly a band lets go as its notes resolve"),
        range(6, "low_split", "Low split", "Bands", (LOW_SPLIT_RANGE.0, LOW_SPLIT_RANGE.1, 250.0), "Hz")
            .skew(2.0)
            .step(5.0)
            .decimals(0)
            .about("Where the low band meets the middle: a rub under it drives the low valve"),
        range(7, "high_split", "High split", "Bands", (HIGH_SPLIT_RANGE.0, HIGH_SPLIT_RANGE.1, 3500.0), "Hz")
            .skew(2.0)
            .step(10.0)
            .decimals(0)
            .about("Where the middle meets the top: a rub over it drives the top valve"),
        kit::input_level(8),
        kit::tube_stage(9),
        kit::tube_bias(10),
        kit::tube_grid(11),
        kit::tube_bloom(12),
        kit::tube_feedback(13),
        kit::tube_sag(14),
        kit::tube_glow(15),
        kit::mix(16),
        kit::output_level(17),
        kit::bypass(18),
        kit::level_match(19),
        kit::oversampling(20),
        kit::render_quality(21),
        kit::level_link(22),
        kit::key(23),
        kit::key_half(24),
        kit::key_from(25),
        kit::key_to(26),
        kit::key_hear(27),
        kit::filters(28),
        kit::play_best(29),
    ];

    // A sidechain: another track's harmony can be what is read.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(30, "input", "In"),
        meter(31, "level", "Out"),
        meter(32, "rub_low", "Low rough").fraction(),
        meter(33, "rub_mid", "Middle rough").fraction(),
        meter(34, "rub_high", "Top rough").fraction(),
        meter(35, "push_low", "Low push").fraction(),
        meter(36, "push_mid", "Middle push").fraction(),
        meter(37, "push_high", "Top push").fraction(),
    ];
    // Room for a few pictures of the partials.
    const BACK: usize = 4096;

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/spot.js", "text/javascript", include_str!("../ui/spot.js")),
    ];

    fn new() -> Self {
        fresh(48_000.0, false, false, false)
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Desk::default()))
    }

    // Late by half the ear's frame and what the valves' oversampling
    // needs, as they stood when the plugin was last started. The split
    // is inside the ear's half frame.
    fn latency(&self) -> u32 {
        (self.hold() + self.split.delay() + valves_delay(&self.valves)) as u32
    }

    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5;
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let soon = (Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5) as u32;
        let played = (Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5) as u32;
        2 * played + soon
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        *self = fresh(rate, self.rendering, self.soon, self.played);
    }

    fn reset(&mut self) {
        self.valves.iter_mut().for_each(|v| v.reset(Tube::reset));
        self.held.iter_mut().for_each(Delay::reset);
        self.waiting.iter_mut().for_each(Delay::reset);
        self.ups.iter_mut().for_each(Delay::reset);
        self.split.reset();
        self.ear.reset();
        self.follow.reset();
        self.rubs = [0.0; RUB_BANDS];
        self.since_picture = 0;
    }

    fn process(&mut self, block: &mut Block) {
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let output = db_to_gain(block.value(OUTPUT));
        let mix = block.value(MIX) / 100.0;
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let hearing = block.on(KEY_HEAR);
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let borders = [block.value(LOW_SPLIT), block.value(HIGH_SPLIT)];
        self.ear.set_borders(borders);
        self.split.set(&split_shape(borders));
        self.split.tend();
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played);
        let turns = match quality.best {
            true => RENDERING_TURNS,
            false => PLAYING_TURNS,
        };
        let shape = TubeShape {
            stage: block.choice(TUBE_STAGE),
            bias: block.value(TUBE_BIAS) / 100.0,
            grid: block.value(TUBE_GRID) / 100.0,
            bloom: block.value(TUBE_BLOOM) / 100.0,
            feedback: block.value(TUBE_FEEDBACK) / 100.0,
            sag: block.value(TUBE_SAG) / 100.0,
            glow: block.value(TUBE_GLOW) / 100.0,
        };
        self.valves.iter_mut().for_each(|valve| {
            valve.each(|tube| {
                tube.set(shape);
                tube.turns(turns);
            })
        });
        let late = valves_delay(&self.valves);
        let hold = self.hold();
        let (smooth, rough) = (block.value(SMOOTH), block.value(ROUGH));
        let (from, to) = (block.value(FROM), block.value(TO));
        let (rise, fall) = (
            pole(block.value(RISE), self.rate) as f64,
            pole(block.value(FALL), self.rate) as f64,
        );

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let (gain_in, output) = (self.gain_in.next(gain_in), self.output.next(output));
            let (smooth, rough) = (self.smooth.next(smooth), self.rough.next(rough));
            let mix = self.mix.next(mix);
            let ins = [sample(block, 0, i), sample(block, 1, i)];
            // What is read is this sound, or with the sidechain on the
            // routed track's, and then none of this sound's: the half
            // asked for, between the pitches asked for.
            let listened = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, listened.raw);
            self.ear.next(listened.one);
            let now = self.ear.banded();
            // Each band's push follows how rough that band is, and
            // what it adds to a quiet band is taken off again as it
            // comes out, as late as its valve.
            let mut ups = [1.0f32; RUB_BANDS];
            for (b, up) in ups.iter_mut().enumerate() {
                let now = now[b] * 100.0;
                let pole = if now > self.rubs[b] { rise } else { fall };
                self.rubs[b] = now + (self.rubs[b] - now) * pole;
                self.pushes[b] = push_at(smooth, rough, from, to, self.rubs[b] as f32);
                self.ups[b].write(db_to_gain(self.pushes[b]));
                *up = self.ups[b].read(late as f32 + 1.0).max(0.25);
            }
            let pushes = self.pushes.map(db_to_gain);
            // The sound waits for the ear, less what the split takes,
            // so each band lies under the reading of it. The input
            // level is the push into every valve.
            for (ch, x) in ins.iter().enumerate() {
                self.held[ch].write(*x * gain_in);
            }
            let held = [0, 1].map(|ch| self.held[ch].read(hold as f32 + 1.0));
            let whole = self.split.next(held[0], held[1]);
            let bands = self.split.bands();
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate() {
                let mut bent = 0.0f32;
                for b in 0..RUB_BANDS {
                    let x = bands[b][ch] * pushes[b];
                    let valve = &mut self.valves[2 * b + ch];
                    let rate = match quality.rate {
                        Rate::Fixed(log2) => log2,
                        Rate::Auto => {
                            let reach = valve.inner().reach(x, 0.0);
                            self.needs[b][ch].next(x, reach)
                        }
                    };
                    bent += valve.next(x, 0.0, rate, |tube, x, swing| tube.next(x, swing)) / ups[b];
                }
                let sound = [whole.0, whole.1][ch];
                let waiting = &mut self.waiting[ch];
                waiting.write(sound);
                let dry = waiting.read(late as f32 + 1.0);
                *out = dry + mix * (bent - dry);
                came += self.matcher.came(ch, dry / gain_in.max(1e-6));
                made += self.matcher.made(ch, *out);
            }
            // Matched to what came in, before it was pushed and before
            // the output trim.
            let gain = self.matcher.next(came, made, matching) * output;
            let outs = match hearing {
                true => [listened.left, listened.right],
                false => [outs[0] * gain, outs[1] * gain],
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
        for b in 0..RUB_BANDS {
            block.meter(RUB_LOW + b, (self.rubs[b] / RUB_TOP as f64).clamp(0.0, 1.0));
            block.meter(PUSH_LOW + b, push_fraction(self.pushes[b]) as f64);
        }
        self.tell(block);
    }
}

impl SoreSpot {
    // The partials the ear last found, for the page, every so often.
    fn tell(&mut self, block: &mut Block) {
        self.since_picture += block.frames();
        if (self.since_picture as f32) < PICTURE_S * self.rate {
            return;
        }
        self.since_picture = 0;
        write_picture(&mut self.picture, self.ear.partials());
        block.send_back(&self.picture[..]);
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

kit_vst3::export!(SoreSpot);
kit_clap::export!(SoreSpot);
