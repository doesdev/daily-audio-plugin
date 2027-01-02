//! Elbow Room: a widener that gives the notes room where they rub.
//! The sound is heard a frame at a time for how rough it is, as an ear
//! finds two notes rough (the kit's `Ear`, Rough Patch's): how many of
//! its partials lie close enough to beat fast against each other, and
//! how strongly. The rougher it is, the wider the sound is put, from
//! Smooth to Rough. The width is made from the middle and put on the
//! sides alone (the kit's `Widen`, Out Wide's and Stillwide's), so
//! mono is the sound as it came in. Loudness plays no part.

mod side;

pub use kit_dsp::{
    BY_ECHO, BY_PITCH, BY_SMEAR, Ear, MOST_PARTIALS, SPREAD_MOST_MS, Widen, widen_by,
};
pub use side::{Desk, PICTURE_BYTES, picture_json, write_picture};

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, Side, meter, range};
use kit_dsp::{
    BandMix, Bands, Delay, Follow, Match, MidSide, OF_MIDDLE, Smooth, decode, encode, pole,
};

// Indexes into PARAMS, for `Block`.
pub const SMOOTH: usize = 0;
pub const ROUGH: usize = 1;
pub const FROM: usize = 2;
pub const TO: usize = 3;
pub const RISE: usize = 4;
pub const FALL: usize = 5;
pub const SPREAD: usize = 6;
pub const OUTPUT: usize = 7;
pub const MIX: usize = 8;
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
pub const SIDES_TAKEN: usize = 35;
pub const SIDES_HIGHER: usize = 36;
pub const SIDES_BY: usize = 33;
pub const SIDES_FURTHER: usize = 34;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const RUB: usize = 2;
pub const WIDTH: usize = 3;

/// The top of the Rough meter's scale and of From and To, in percent
/// of two pure tones at their roughest: a chord of several voices can
/// be rougher than any two. Rough Patch's, so that the two read alike.
pub const RUB_TOP: f32 = 300.0;

/// How far from Smooth toward Rough a reading `rub` (in percent)
/// puts the sound, for From and To in percent: nothing at From and
/// under, all of it at To and over, in a straight line between. To at
/// or under From is a step at From.
pub fn share_at(rub: f32, from: f32, to: f32) -> f32 {
    match to > from {
        true => ((rub - from) / (to - from)).clamp(0.0, 1.0),
        false => (rub >= from) as u8 as f32,
    }
}

/// How wide a reading `rub` puts the sound, for Smooth and Rough in
/// percent, as a fraction from nought (the middle alone) to one (the
/// sides made as loud as the middle).
pub fn width_at(smooth: f32, rough: f32, from: f32, to: f32, rub: f32) -> f32 {
    ((smooth + (rough - smooth) * share_at(rub, from, to)) / 100.0).clamp(0.0, 1.0)
}

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// How often the page's partials are sent, in seconds.
const PICTURE_S: f32 = 0.08;

pub struct ElbowRoom {
    rate: f32,
    // The sound waits half a frame, so that the reading is of the
    // moment the width is put on and not of one already gone.
    ear: Box<Ear>,
    held: [Delay; 2],
    widen: Widen,
    halves: MidSide,
    follow: Follow,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
    smooth: Smooth,
    rough: Smooth,
    // The reading eased by Rise and Fall, in percent, and how wide it
    // puts the sound, as a fraction.
    rub: f64,
    width: f32,
    since_picture: usize,
    picture: Box<[u8; PICTURE_BYTES]>,
}

fn fresh(rate: f32) -> ElbowRoom {
    let at = |index: usize| ElbowRoom::PARAMS[index].default as f32;
    let ear = Box::new(Ear::new(rate));
    let late = ear.late();
    ElbowRoom {
        rate,
        ear,
        held: std::array::from_fn(|_| Delay::new(late + 1)),
        widen: Widen::new(rate),
        halves: MidSide::new(rate),
        follow: Follow::new(rate),
        bands: Bands::new(rate, 0),
        band_start: BandMix::plain(1.0),
        matcher: Match::new(rate),
        output: Smooth::new(1.0, EASE_MS, rate),
        smooth: Smooth::new(at(SMOOTH), EASE_MS, rate),
        rough: Smooth::new(at(ROUGH), EASE_MS, rate),
        rub: 0.0,
        width: at(SMOOTH) / 100.0,
        since_picture: 0,
        picture: Box::new([0; PICTURE_BYTES]),
    }
}

impl Plugin for ElbowRoom {
    const CATEGORY: kit::Category = kit::Category::Spatial;
    const INFO: &'static Info = &Info {
        name: "Elbow Room",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A widener that gives the notes room where they rub",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.elbow-room",
        vst3_processor: [0xA64E_1C80, 0x42C8_BEFF, 0xF69E_2A46, 0x4382_184C],
        vst3_controller: [0xF4AA_63C4, 0xE3B7_D1A8, 0x73B2_2B67, 0x323E_DBBA],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        // The listen pills, their line and the meters stand on the
        // glass beside the picture: 536 tall at 820 wide.
        size: (820, 700),
        min_size: (615, 525),
    };

    // The ids are fixed for good once shipped. A new setting takes the
    // next id and goes wherever it reads best; none is ever reused.
    // From, To, Rise and Fall have Rough Patch's keys, since they mean
    // the same reading there: linked, the two follow one harmony alike.
    const PARAMS: &'static [Param] = &[
        range(0, "smooth_width", "Smooth", "Width", (0.0, 100.0, 0.0), "%")
            .decimals(0)
            .about("How wide the sound is put while the notes agree: a lone note, a fifth, an octave"),
        range(1, "rough_width", "Rough", "Width", (0.0, 100.0, 80.0), "%")
            .decimals(0)
            .about("How wide it is put once the notes rub as much as To: a cluster, a minor second, voices out of tune"),
        range(2, "from", "From", "Reading", (0.0, RUB_TOP as f64, 25.0), "%")
            .decimals(0)
            .about("How rough the sound must read before the width starts to move from Smooth"),
        range(3, "to", "To", "Reading", (0.0, RUB_TOP as f64, 125.0), "%")
            .decimals(0)
            .about("How rough it must read to be put all the way to Rough"),
        range(4, "rise", "Rise", "Reading", (5.0, 1000.0, 40.0), "ms")
            .skew(2.5)
            .decimals(0)
            .about("How quickly the width follows the sound as it turns rougher"),
        range(5, "fall", "Fall", "Reading", (10.0, 4000.0, 300.0), "ms")
            .skew(2.5)
            .decimals(0)
            .about("How quickly it comes back as the notes resolve"),
        // Whole milliseconds, as Out Wide's and Stillwide's.
        range(6, "spread", "Spread", "Width", (2.0, 40.0, 9.0), "ms")
            .skew(2.0)
            .step(1.0)
            .decimals(0)
            .about("How far apart in time the sides are made; by Pitch, how finely the pitches are parted"),
        // Its own trim, to +12 dB, as Out Wide's: the sides it makes add
        // to the peak.
        range(7, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::mix(8),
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
        kit::sides_slope(31),
        kit::sides_makeup(32),
        kit::sides_by(33),
        kit::sides_further(34),
        // Ids 40 to 43 are the meters'.
        kit::sides_taken(35),
        kit::sides_higher(36),
    ];

    // A sidechain: another track's harmony can be what is read.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(40, "input", "In"),
        meter(41, "level", "Out"),
        meter(42, "rub", "Rough").fraction(),
        meter(43, "width", "Width").fraction(),
    ];
    // Room for a few pictures of the partials.
    const BACK: usize = 4096;

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/room.js", "text/javascript", include_str!("../ui/room.js")),
    ];

    fn new() -> Self {
        fresh(48_000.0)
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Desk::default()))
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
        let start = self.band_start;
        *self = fresh(rate);
        self.band_start = start;
        self.bands = Bands::new(rate, start.latency_ms());
        self.bands.start(start);
    }

    // Half the ear's frame, and the Mix by band's.
    fn latency(&self) -> u32 {
        (self.ear.late() + self.bands.delay()) as u32
    }

    // The sides it makes ring on for a few of Spread after the sound
    // stops, as Out Wide's do.
    fn tail(&self) -> u32 {
        (0.5 * self.rate) as u32
    }

    fn reset(&mut self) {
        self.ear.reset();
        self.held.iter_mut().for_each(Delay::reset);
        self.widen.reset();
        self.halves.reset();
        self.follow.reset();
        self.bands.reset();
        self.rub = 0.0;
        self.width = self.smooth.get() / 100.0;
        self.since_picture = 0;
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
        let way = widen_by(block.choice(SIDES_BY), block.choice(SIDES_FURTHER));
        let makeup = block.value(SIDES_MAKEUP) / 100.0;
        self.halves.make_up(makeup, block.hearing_guard());
        self.halves.watch(block.guarded());
        self.halves.take(block.value(SIDES_TAKEN) / 100.0);
        let corner = kit::sides_corner(block.value(GUARD), block.value(SIDES_HIGHER));
        self.halves.guard(corner, block.choice(SLOPE));
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let held = self.ear.late();
        let (smooth, rough) = (block.value(SMOOTH), block.value(ROUGH));
        let (from, to) = (block.value(FROM), block.value(TO));
        let (rise, fall) = (
            pole(block.value(RISE), self.rate),
            pole(block.value(FALL), self.rate),
        );
        let spread = (block.value(SPREAD) * self.rate * 0.001) as f64;

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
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
            self.width = width_at(smooth, rough, from, to, self.rub as f32);
            // The sound waits for the ear, so the width lies over the
            // moment it was read from.
            let was: [f32; 2] = std::array::from_fn(|ch| {
                self.held[ch].write(ins[ch]);
                self.held[ch].read(held as f32 + 1.0)
            });
            let mid = (was[0] + was[1]) * 0.5;
            // What is made of the middle is put on the sides alone: it
            // comes out opposite on the two, so it is gone in mono.
            let made = self.widen.next(mid as f64, spread, way) as f32;
            // By a quarter turn what it is put on is turned as well, and
            // is as loud as it was.
            let dry = self.widen.sound(was);
            let (mid, side) = encode(dry[0], dry[1]);
            let (left, right) = decode(mid, side + made * self.width);
            let wet = [left, right];
            let output = self.output.next(output);
            let (mut came, mut sent) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate() {
                *out = self.bands.next(ch, dry[ch], wet[ch]);
                came += self.matcher.came(ch, was[ch]);
                sent += self.matcher.made(ch, *out);
            }
            // What it is matched to waits as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let gain = self.matcher.next(came, sent, matching) * output;
            // Soloing and weighing the halves come last, after the
            // level is matched on the whole: a solo is for hearing.
            let (mid, side) = encode(outs[0], outs[1]);
            let (mid, side) = self.halves.weigh(mid, side, balance, listen);
            let (left, right) = decode(mid, side);
            let outs = match hearing {
                true => [listened.left, listened.right],
                false => [left * gain, right * gain],
            };
            for (ch, out) in outs.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = *out;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(RUB, (self.rub / RUB_TOP as f64).clamp(0.0, 1.0));
        block.meter(WIDTH, self.width as f64);
        self.tell(block);
    }
}

impl ElbowRoom {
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
#[inline]
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(ElbowRoom);
kit_clap::export!(ElbowRoom);
