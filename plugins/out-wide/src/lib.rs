//! Out Wide: a widener that opens only for what the part does not
//! usually do. It learns how loud each place in the bar usually is
//! (the kit's habit, Force of Habit's and Off Script's), and where a
//! moment goes past that by more than Margin it opens that moment out
//! to the Strays width, then closes back over Close. The groove as it
//! always goes stays as wide as Usual. The width is made from the
//! middle and put on the sides alone (the kit's `Widen`, Stillwide's too),
//! so mono is the sound as it came in.

mod side;

pub use kit::round::{Clock, OWN_TEMPO, Place, round_beats};
pub use kit_dsp::{
    AHEAD, Asked, COLUMNS, FLOOR_DB, Habit, MOST_SLACK, SPREAD_MOST_MS, Widen, widen_by,
};
pub use side::{PICTURE_BYTES, picture_json};

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, Side, list, meter, range};
use kit_dsp::{BandMix, Bands, Follow, Match, MidSide, Smooth, decode, encode, pole};

// Indexes into PARAMS, for `Block`.
pub const ROUND: usize = 0;
pub const MARGIN: usize = 1;
pub const FILLS: usize = 2;
pub const MEMORY: usize = 3;
pub const SLACK: usize = 4;
pub const USUAL: usize = 5;
pub const STRAYS: usize = 6;
pub const CLOSE: usize = 7;
pub const SPREAD: usize = 8;
pub const OUTPUT: usize = 9;
pub const MIX: usize = 10;
pub const BYPASS: usize = 11;
pub const MATCH: usize = 12;
pub const LISTEN: usize = 13;
pub const BALANCE: usize = 14;
pub const GUARD: usize = 15;
pub const KEY: usize = 16;
pub const BANDS: usize = 17;
pub const KEY_OF: usize = 29;
pub const KEY_FROM: usize = 30;
pub const KEY_TO: usize = 31;
pub const KEY_HEAR: usize = 32;
pub const SLOPE: usize = 33;
pub const SIDES_MAKEUP: usize = 34;
pub const SIDES_TAKEN: usize = 37;
pub const SIDES_HIGHER: usize = 38;
pub const SIDES_BY: usize = 35;
pub const SIDES_FURTHER: usize = 36;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const PLACE: usize = 2;
pub const WIDTH: usize = 3;

/// How far past Margin a moment goes before it is put the whole way
/// to Strays, in dB.
pub const SPREAD_DB: f32 = 6.0;
/// How fast a moment that strays is opened out, in ms: within a hit's
/// first few milliseconds, with no click.
pub const OPEN_MS: f32 = 2.0;

/// How much of the way from Usual to Strays a moment `stray` dB over
/// its habit is put, from nought to one: none up to Margin, all of it
/// `SPREAD_DB` past it, and smoothly between.
pub fn stray_share(stray: f32, margin: f32) -> f32 {
    let t = ((stray - margin) / SPREAD_DB).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How wide a moment `stray` dB over its habit is put, as a fraction
/// from nought (the middle alone) to one (the sides made as loud as
/// the middle), for Usual and Strays in percent.
pub fn width_for(usual: f32, strays: f32, stray: f32, margin: f32) -> f32 {
    let share = stray_share(stray, margin);
    ((usual + (strays - usual) * share) / 100.0).clamp(0.0, 1.0)
}

/// How much of the way back to Usual the width has come, `ms` after a
/// stray, for a Close of `close_ms`: Close is how long it takes to come
/// nineteen parts in twenty of the way.
pub fn closed_by(ms: f32, close_ms: f32) -> f32 {
    1.0 - (-3.0 * ms / close_ms.max(1.0)).exp()
}

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// How fast the level is heard to rise and to fall, in ms: Force of
// Habit's, so that the three hear a part alike.
const RISE_MS: f32 = 0.3;
const FALL_MS: f32 = 15.0;
// How often a picture is sent, in seconds.
const PICTURE_S: f32 = 0.08;

pub struct OutWide {
    rate: f32,
    habit: Box<Habit>,
    clock: Clock,
    follow: Follow,
    // The level followed, as a power, and the most it has been since
    // the last tick.
    power: f32,
    loudest: f32,
    // Samples in a tick, and how many of this one have gone by.
    tick: usize,
    ticked: usize,
    // How wide, as a fraction: wanted for the moment now leaving, and
    // as it is.
    wanted: f32,
    width: f32,
    // The sound, kept as long as the habit answers late: the whole of
    // it waits, so that the width lies over the moment it is for.
    late: Vec<[f32; 2]>,
    late_at: usize,
    widen: Widen,
    halves: MidSide,
    // The widest each column of the round was put, this time round.
    shown: [f32; COLUMNS],
    column: usize,
    since_picture: usize,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
    usual: Smooth,
    strays: Smooth,
}

// Samples in a tick of about a millisecond.
fn tick_of(rate: f32) -> usize {
    ((rate / 1_000.0).round() as usize).max(1)
}

fn fresh(rate: f32) -> OutWide {
    let tick = tick_of(rate);
    OutWide {
        rate,
        habit: Box::default(),
        clock: Clock::default(),
        follow: Follow::new(rate),
        power: 0.0,
        loudest: 0.0,
        tick,
        ticked: 0,
        wanted: 0.0,
        width: 0.0,
        late: vec![[0.0; 2]; tick * AHEAD],
        late_at: 0,
        widen: Widen::new(rate),
        halves: MidSide::new(rate),
        shown: [0.0; COLUMNS],
        column: usize::MAX,
        since_picture: 0,
        bands: Bands::new(rate, 0),
        band_start: BandMix::plain(1.0),
        matcher: Match::new(rate),
        output: Smooth::new(1.0, EASE_MS, rate),
        usual: Smooth::new(0.0, EASE_MS, rate),
        strays: Smooth::new(80.0, EASE_MS, rate),
    }
}

impl Plugin for OutWide {
    const CATEGORY: kit::Category = kit::Category::Spatial;
    const INFO: &'static Info = &Info {
        name: "Out Wide",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A widener that opens only for what the part does not usually do",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.out-wide",
        vst3_processor: [0x3ADA_A89E, 0x1861_7C36, 0x9F1A_976F, 0x529C_DD5C],
        vst3_controller: [0xDDF3_09B2, 0x6172_717D, 0x0C63_5ECF, 0xDE46_DC31],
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

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        list(0, "round", "Round", "Habit", &["1/4", "1/2", "1 bar", "2 bars", "4 bars"], 2)
            .about("How long the part takes to come round again: each place in it is held to the same place before"),
        range(1, "margin", "Margin", "Width", (0.0, 24.0, 6.0), "dB")
            .decimals(1)
            .about("How far past what is usual at its place a moment must go before it opens out"),
        range(2, "fills", "Fills", "Width", (0.0, 100.0, 100.0), "%")
            .decimals(0)
            .about("How far a hit opens that is not the usual hit at all, as a fill where there is usually none; at 0, only accents open"),
        range(3, "memory", "Memory", "Habit", (1.0, 16.0, 4.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many times round it looks back over for what is usual"),
        range(4, "slack", "Slack", "Habit", (0.0, MOST_SLACK as f64, 8.0), "ms")
            .decimals(0)
            .about("How early or late a hit may land and still be the usual hit, and so not opened"),
        range(5, "usual", "Usual", "Width", (0.0, 100.0, 0.0), "%")
            .decimals(0)
            .about("How wide the part is where it goes as it always goes: at 0, the middle alone"),
        range(6, "strays", "Strays", "Width", (0.0, 100.0, 80.0), "%")
            .decimals(0)
            .about("How wide a moment opens that goes well past what is usual at its place"),
        range(7, "close", "Close", "Width", (20.0, 2000.0, 300.0), "ms")
            .skew(2.5)
            .decimals(0)
            .about("How long it takes to close back to Usual once a moment that strayed has passed"),
        // Whole milliseconds, as Stillwide's: a tenth of one is not
        // heard in how far apart the echoes that make the sides fall.
        range(8, "spread", "Spread", "Width", (2.0, 40.0, 9.0), "ms")
            .skew(2.0)
            .step(1.0)
            .decimals(0)
            .about("How far apart in time the sides are made; by Pitch, how finely the pitches are parted"),
        // Its own trim, to +12 dB where the kit's goes to +24, as
        // Stillwide's: the sides it makes add to the peak.
        range(9, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::mix(10),
        kit::bypass(11),
        kit::level_match(12),
        kit::listen(13),
        kit::balance(14),
        kit::sides_from(15),
        kit::key(16),
        kit::band_count(17),
        kit::band_border(18, 1),
        kit::band_border(19, 2),
        kit::band_border(20, 3),
        kit::band_border(21, 4),
        kit::band_border(22, 5),
        kit::band_mix(23, 1),
        kit::band_mix(24, 2),
        kit::band_mix(25, 3),
        kit::band_mix(26, 4),
        kit::band_mix(27, 5),
        kit::band_mix(28, 6),
        kit::key_of(29),
        kit::key_from(30),
        kit::key_to(31),
        kit::key_hear(32),
        kit::sides_slope(33),
        kit::sides_makeup(34),
        kit::sides_by(35),
        kit::sides_further(36),
        // Ids 40 to 43 are the meters'.
        kit::sides_taken(37),
        kit::sides_higher(38),
    ];

    // A sidechain: another track's habit can say what strays.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(40, "input", "In"),
        meter(41, "level", "Out"),
        meter(42, "place", "Place in the round").fraction(),
        meter(43, "width", "Width").fraction(),
    ];
    // Room for a few pictures.
    const BACK: usize = 4096;

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/wide.js", "text/javascript", include_str!("../ui/wide.js")),
    ];

    fn new() -> Self {
        fresh(48_000.0)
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

    // The habit's lookahead, and the Mix by band's.
    fn latency(&self) -> u32 {
        (self.late.len() + self.bands.delay()) as u32
    }

    // The sides it makes ring on for a few of Spread after the sound
    // stops, as Stillwide's do.
    fn tail(&self) -> u32 {
        (0.5 * self.rate) as u32
    }

    fn reset(&mut self) {
        self.habit.forget();
        self.clock.reset();
        self.follow.reset();
        self.bands.reset();
        self.widen.reset();
        self.halves.reset();
        self.late.fill([0.0; 2]);
        self.late_at = 0;
        (self.power, self.loudest, self.ticked) = (0.0, 0.0, 0);
        (self.wanted, self.width) = (0.0, 0.0);
        self.shown = [0.0; COLUMNS];
        self.column = usize::MAX;
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(side::Desk::default()))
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
            block.followed_part(block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let tick_ms = self.tick as f32 * 1_000.0 / self.rate;
        let asked = Asked {
            tame: 1.0,
            lift: 0.0,
            range: -FLOOR_DB,
            new_hits: block.value(FILLS) / 100.0,
            memory: block.value(MEMORY).round() as u8,
            slack: (block.value(SLACK) / tick_ms).round() as usize,
            kept: false,
        };
        let margin = block.value(MARGIN);
        let place = self.clock.place(
            &block.transport,
            block.choice(ROUND),
            block.frames(),
            self.rate,
        );
        let (usual, strays) = (block.value(USUAL), block.value(STRAYS));
        let spread = (block.value(SPREAD) * self.rate * 0.001) as f64;
        let (rise, fall) = (pole(RISE_MS, self.rate), pole(FALL_MS, self.rate));
        let opening = pole(OPEN_MS, self.rate);
        // Close is nineteen parts in twenty of the way back.
        let closing = pole(block.value(CLOSE) / 3.0, self.rate);
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let ins = [sample(block, 0, i), sample(block, 1, i)];
            let followed = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, followed.raw);
            // One level for both sides, the louder's.
            let now = followed.left.powi(2).max(followed.right.powi(2));
            let pole = if now > self.power { rise } else { fall };
            self.power = now + (self.power - now) * pole;
            self.loudest = self.loudest.max(self.power);
            let (usual, strays) = (self.usual.next(usual), self.strays.next(strays));
            self.ticked += 1;
            if self.ticked >= self.tick {
                let stray = -self.look(place, i, &asked);
                self.wanted = width_for(usual, strays, stray, margin);
            }
            let ease = if self.wanted > self.width {
                opening
            } else {
                closing
            };
            self.width = self.wanted + (self.width - self.wanted) * ease;
            if self.ticked == 0 {
                self.show(place, i);
            }
            // What the habit has just answered for is the sound as it
            // was a while ago: that is what goes on now.
            let was = std::mem::replace(&mut self.late[self.late_at], ins);
            self.late_at = (self.late_at + 1) % self.late.len();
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
                true => [followed.left, followed.right],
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
        let frames = block.frames();
        let at = place.map_or(0.0, |place| place.at(frames, self.late.len()));
        block.meter(PLACE, at);
        block.meter(WIDTH, self.width as f64);
        self.tell(block, place);
    }
}

impl OutWide {
    // The end of a tick, at sample `i` of the block: how far over its
    // habit the moment now leaving is, in dB, turned round.
    fn look(&mut self, place: Option<Place>, i: usize, asked: &Asked) -> f32 {
        let level = 10.0 * (self.loudest + 1e-12).log10();
        (self.ticked, self.loudest) = (0, 0.0);
        let (at, round, ticks) = match place {
            Some(place) => (
                Some(place.at(i, self.late.len())),
                place.round,
                place.round / (place.step * self.tick as f64),
            ),
            None => (None, 0.0, 1.0),
        };
        self.habit.next(level, at, round, ticks, asked)
    }

    // Keeps how wide the column of the moment now leaving was put, the
    // widest of it, for the picture.
    fn show(&mut self, place: Option<Place>, i: usize) {
        let Some(place) = place else {
            return;
        };
        let at = place.at(i, self.late.len());
        let column = ((at * COLUMNS as f64) as usize).min(COLUMNS - 1);
        if column != self.column {
            self.column = column;
            self.shown[column] = 0.0;
        }
        self.shown[column] = self.shown[column].max(self.width);
    }

    // Sends the picture to the plugin's own side.
    fn tell(&mut self, block: &Block, place: Option<Place>) {
        self.since_picture += block.frames();
        if self.since_picture < (PICTURE_S * self.rate) as usize {
            return;
        }
        self.since_picture = 0;
        let mut picture = [0u8; PICTURE_BYTES];
        let beats = place.map_or(0.0, |p| p.round / p.beat);
        let (habit, shown) = (&self.habit, &self.shown);
        side::write_picture(
            &mut picture,
            habit.rounds_here(),
            place.is_none(),
            beats.round().clamp(0.0, 255.0) as u8,
            |k| (habit.usual_in(k), habit.shown[k].0, shown[k]),
        );
        block.send_back(&picture);
    }
}

// Sample `i` of sidechain channel `ch`: silence if nothing is routed.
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

kit_vst3::export!(OutWide);
kit_clap::export!(OutWide);
