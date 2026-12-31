//! Rough Patch: a valve that grits up where the notes rub. The sound
//! is heard a frame at a time for how rough it is, as an ear finds two
//! notes rough: how many of its partials lie close enough to beat
//! fast against each other, and how strongly. The rougher it is, the
//! harder the valve is pushed, from Smooth to Rough, and what the push
//! adds in level is taken off again after it: a sour chord comes out
//! grittier, not louder. Loudness plays no part in the reading.

mod side;

pub use kit_dsp::{Ear, MOST_PARTIALS, WORST, pair, roughness};
pub use side::{Desk, PICTURE_BYTES, picture_json, write_picture};

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, Side, meter, quality, range};
use kit_dsp::{
    BandMix, Bands, Delay, Filters, Follow, LevelPair, Match, Need, OF_MIDDLE, Oversampled,
    PLAYING_TURNS, RENDERING_TURNS, Smooth, Tube, TubeShape, pole,
};

// Indexes into PARAMS, for `Block`.
pub const SMOOTH: usize = 0;
pub const ROUGH: usize = 1;
pub const FROM: usize = 2;
pub const TO: usize = 3;
pub const RISE: usize = 4;
pub const FALL: usize = 5;
pub const GAIN_IN: usize = 6;
pub const TUBE_STAGE: usize = 7;
pub const TUBE_BIAS: usize = 8;
pub const TUBE_GRID: usize = 9;
pub const TUBE_BLOOM: usize = 10;
pub const TUBE_FEEDBACK: usize = 11;
pub const TUBE_SAG: usize = 12;
pub const TUBE_GLOW: usize = 13;
pub const MIX: usize = 14;
pub const OUTPUT: usize = 15;
pub const BYPASS: usize = 16;
pub const MATCH: usize = 17;
pub const OVERSAMPLING: usize = 18;
pub const RENDER: usize = 19;
pub const LEVEL_LINK: usize = 20;
pub const KEY: usize = 21;
pub const BANDS: usize = 22;
pub const KEY_OF: usize = 34;
pub const KEY_FROM: usize = 35;
pub const KEY_TO: usize = 36;
pub const KEY_HEAR: usize = 37;
pub const FILTERS: usize = 38;
pub const PLAYED: usize = 39;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const RUB: usize = 2;
pub const PUSH: usize = 3;

/// The top of the Rough meter's scale and of From and To, in percent
/// of two pure tones at their roughest: a chord of several voices can
/// be rougher than any two.
pub const RUB_TOP: f32 = 300.0;

/// The pushes a person can set, in dB: the Push meter's scale.
pub const PUSH_LOW: f32 = -12.0;
pub const PUSH_HIGH: f32 = 24.0;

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

/// The push into the valve, in dB, at a reading `rub` in percent.
pub fn push_at(smooth: f32, rough: f32, from: f32, to: f32, rub: f32) -> f32 {
    smooth + (rough - smooth) * share_at(rub, from, to)
}

/// The Push meter's fraction for a push in dB.
pub fn push_fraction(db: f32) -> f32 {
    ((db - PUSH_LOW) / (PUSH_HIGH - PUSH_LOW)).clamp(0.0, 1.0)
}

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// How often the page's partials are sent, in seconds.
const PICTURE_S: f32 = 0.08;

pub struct RoughPatch {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    valves: [Oversampled<Tube>; 2],
    needs: [Need; 2],
    // The sound waits half a frame, so that the reading is of the
    // moment the valve is working on and not of one already gone.
    ear: Box<Ear>,
    held: [Delay; 2],
    // What the valve is mixed with waits as long as the valve is late.
    waiting: [Delay; 2],
    // What the push is taken off by, waiting as long as the valve.
    ups: Delay,
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    levels: LevelPair,
    smooth: Smooth,
    rough: Smooth,
    follow: Follow,
    // The reading eased by Rise and Fall, in percent, and the push it
    // gives, in dB.
    rub: f64,
    push: f32,
    since_picture: usize,
    picture: Box<[u8; PICTURE_BYTES]>,
}

fn fresh(rate: f32, rendering: bool, soon: bool, played: bool) -> RoughPatch {
    let at = |index: usize| RoughPatch::PARAMS[index].default as f32;
    let valves = std::array::from_fn(|_| {
        Oversampled::new(
            rate,
            Filters::of(rendering || played, soon),
            Tube::new(rate),
        )
    });
    let ear = Box::new(Ear::new(rate));
    let late = ear.late();
    let bent = valves_delay(&valves);
    RoughPatch {
        rate,
        rendering,
        soon,
        played,
        valves,
        needs: [Need::new(rate); 2],
        ear,
        held: std::array::from_fn(|_| Delay::new(late + 1)),
        waiting: std::array::from_fn(|_| Delay::new(bent + 1)),
        ups: Delay::new(bent + 1),
        bands: Bands::new(rate, 0),
        band_start: BandMix::plain(1.0),
        matcher: Match::new(rate),
        levels: LevelPair::new(EASE_MS, rate, 0),
        smooth: Smooth::new(at(SMOOTH), EASE_MS, rate),
        rough: Smooth::new(at(ROUGH), EASE_MS, rate),
        follow: Follow::new(rate),
        rub: 0.0,
        push: at(SMOOTH),
        since_picture: 0,
        picture: Box::new([0; PICTURE_BYTES]),
    }
}

fn valves_delay(valves: &[Oversampled<Tube>; 2]) -> usize {
    valves[0].delay()
}

impl Plugin for RoughPatch {
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Rough Patch",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A valve that grits up where the notes rub",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.rough-patch",
        vst3_processor: [0x2AD7_0819, 0x6D82_92CB, 0x1C1C_4790, 0x43A4_DF24],
        vst3_controller: [0x7BC5_6870, 0x0E70_FA91, 0xD278_B7DA, 0x3FBF_AD62],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 620),
        min_size: (615, 465),
    };

    // The ids are fixed for good once shipped. A new setting takes the
    // next id and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "smooth", "Smooth", "Push", (-12.0, 24.0, 0.0), "dB")
            .decimals(1)
            .about("How hard the valve is pushed while the notes agree: a lone note, a fifth, an octave"),
        range(1, "rough", "Rough", "Push", (-12.0, 24.0, 15.0), "dB")
            .decimals(1)
            .about("How hard it is pushed once the notes rub as much as To; the level is given back after"),
        range(2, "from", "From", "Reading", (0.0, RUB_TOP as f64, 25.0), "%")
            .decimals(0)
            .about("How rough the sound must read before the push starts to move from Smooth"),
        range(3, "to", "To", "Reading", (0.0, RUB_TOP as f64, 125.0), "%")
            .decimals(0)
            .about("How rough it must read to be pushed all the way to Rough"),
        range(4, "rise", "Rise", "Reading", (5.0, 1000.0, 40.0), "ms")
            .skew(2.5)
            .decimals(0)
            .about("How quickly the push follows the sound as it turns rougher"),
        range(5, "fall", "Fall", "Reading", (10.0, 4000.0, 300.0), "ms")
            .skew(2.5)
            .decimals(0)
            .about("How quickly it lets go as the notes resolve"),
        kit::input_level(6),
        kit::tube_stage(7),
        kit::tube_bias(8),
        kit::tube_grid(9),
        kit::tube_bloom(10),
        kit::tube_feedback(11),
        kit::tube_sag(12),
        kit::tube_glow(13),
        kit::mix(14),
        kit::output_level(15),
        kit::bypass(16),
        kit::level_match(17),
        kit::oversampling(18),
        kit::render_quality(19),
        kit::level_link(20),
        kit::key(21),
        kit::band_count(22),
        kit::band_border(23, 1),
        kit::band_border(24, 2),
        kit::band_border(25, 3),
        kit::band_border(26, 4),
        kit::band_border(27, 5),
        kit::band_mix(28, 1),
        kit::band_mix(29, 2),
        kit::band_mix(30, 3),
        kit::band_mix(31, 4),
        kit::band_mix(32, 5),
        kit::band_mix(33, 6),
        kit::key_half(34),
        kit::key_from(35),
        kit::key_to(36),
        kit::key_hear(37),
        kit::filters(42),
        kit::play_best(43),
    ];

    // A sidechain: another track's harmony can be what is read.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(38, "input", "In"),
        meter(39, "level", "Out"),
        meter(40, "rub", "Rough").fraction(),
        meter(41, "push", "Push").fraction(),
    ];
    // Room for a few pictures of the partials.
    const BACK: usize = 4096;

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/rub.js", "text/javascript", include_str!("../ui/rub.js")),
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

    // Late by half the ear's frame, what the valve's oversampling
    // needs and what the Mix by band needs, as they stood when the
    // plugin was last started.
    fn latency(&self) -> u32 {
        (self.ear.late() + self.valves[0].delay() + self.bands.delay()) as u32
    }

    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5;
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        let soon = (Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5) as u32;
        let played = (Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5) as u32;
        4 * (BandMix::read(at, MIX, BANDS).latency_ms()) + 2 * played + soon
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let start = self.band_start;
        *self = fresh(rate, self.rendering, self.soon, self.played);
        self.band_start = start;
        self.bands = Bands::new(rate, start.latency_ms());
        self.bands.start(start);
        // Input is put on the sound once it has waited for the ear.
        let late = self.valves[0].delay() + self.bands.delay();
        self.levels = LevelPair::new(EASE_MS, rate, late);
    }

    fn reset(&mut self) {
        self.levels.reset();
        self.valves.iter_mut().for_each(|v| v.reset(Tube::reset));
        self.held.iter_mut().for_each(Delay::reset);
        self.waiting.iter_mut().for_each(Delay::reset);
        self.ups.reset();
        self.ear.reset();
        self.bands.reset();
        self.follow.reset();
        self.rub = 0.0;
        self.since_picture = 0;
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let gain_in = block.value(GAIN_IN);
        let output = block.value(OUTPUT);
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let hearing = block.on(KEY_HEAR);
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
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
        let late = self.valves[0].delay();
        let held = self.ear.late();
        let (smooth, rough) = (block.value(SMOOTH), block.value(ROUGH));
        let (from, to) = (block.value(FROM), block.value(TO));
        let (rise, fall) = (
            pole(block.value(RISE), self.rate),
            pole(block.value(FALL), self.rate),
        );

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let (gain_in, output) = self.levels.next(gain_in, output);
            let (smooth, rough) = (self.smooth.next(smooth), self.rough.next(rough));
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
            let now = self.ear.next(listened.one) * 100.0;
            let pole = if now > self.rub { rise } else { fall } as f64;
            self.rub = now + (self.rub - now) * pole;
            // How hard the valve is pushed follows how rough the sound
            // is; what that adds to a quiet sound is taken off again as
            // it comes out, as late as the valve is.
            self.push = push_at(smooth, rough, from, to, self.rub as f32);
            let push = db_to_gain(self.push);
            self.ups.write(push);
            let up = self.ups.read(late as f32 + 1.0).max(0.25);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate() {
                // The sound waits for the ear, so the reading lies over
                // what it pushes. The input level is the push into the
                // valve, and it is the pushed sound the valve is mixed
                // with and matched to.
                self.held[ch].write(ins[ch]);
                let x = self.held[ch].read(held as f32 + 1.0) * gain_in;
                let valve = &mut self.valves[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => {
                        let reach = valve.inner().reach(x * push, 0.0);
                        self.needs[ch].next(x * push, reach)
                    }
                };
                let bent =
                    valve.next(x * push, 0.0, rate, |tube, x, swing| tube.next(x, swing)) / up;
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late as f32 + 1.0);
                *out = self.bands.next(ch, dry, bent);
                let unpushed = dry / gain_in.max(1e-6);
                came += self.matcher.came(ch, unpushed);
                made += self.matcher.made(ch, *out);
            }
            // Matched to what came in, before it was pushed and before
            // the output trim. What it is matched to waits as long as
            // the Mix.
            let came = self.bands.wait(0, came);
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
        block.meter(RUB, (self.rub / RUB_TOP as f64).clamp(0.0, 1.0));
        block.meter(PUSH, push_fraction(self.push) as f64);
        self.tell(block);
    }
}

impl RoughPatch {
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

kit_vst3::export!(RoughPatch);
kit_clap::export!(RoughPatch);
