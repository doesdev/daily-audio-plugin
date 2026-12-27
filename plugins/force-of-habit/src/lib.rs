//! Force of Habit: a compressor with no threshold. It learns how loud
//! the sound usually is at each place in the bar and holds every
//! moment to its own place: a hit louder than that beat usually is
//! comes back to its usual level, one softer is lifted to it, and one
//! that is as it always is passes untouched, however loud. Turned the
//! other way it pushes what is out of the ordinary further out.

mod side;

use kit::level::{db_to_gain, peak, to_fraction};
pub use kit::round::{Clock, OWN_TEMPO, Place, round_beats};
use kit::{
    Asset, Block, Built, Info, Param, Parts, Plugin, Role, Side, list, meter, range, toggle,
};
pub use kit_dsp::{AHEAD, Asked, CELLS, COLUMNS, FLOOR_DB, Habit, MOST_SLACK, STRANGE, gain_db};
use kit_dsp::{BandMix, Bands, Follow, Match, Smooth, pole};
pub use side::{LEARNED_BYTES, PART, PICTURE_BYTES, Saved, picture_json};

// Indexes into PARAMS, for `Block`.
pub const ROUND: usize = 0;
pub const TAME: usize = 1;
pub const LIFT: usize = 2;
pub const RANGE: usize = 3;
pub const NEW_HITS: usize = 4;
pub const MEMORY: usize = 5;
pub const SLACK: usize = 6;
pub const EASE: usize = 7;
pub const KEEP: usize = 8;
pub const OUTPUT: usize = 9;
pub const MIX: usize = 10;
pub const BYPASS: usize = 11;
pub const MATCH: usize = 12;
pub const KEY: usize = 13;
pub const BANDS: usize = 14;
pub const KEY_OF: usize = 26;
pub const KEY_FROM: usize = 27;
pub const KEY_TO: usize = 28;
pub const KEY_HEAR: usize = 29;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const PLACE: usize = 2;
pub const MOVED: usize = 3;

/// The furthest the gain can be asked to go, in dB.
pub const MOST_RANGE: f32 = 24.0;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// How fast the level is heard to rise and to fall, in ms: up within a
// hit's first millisecond, and down slowly enough that a low note is
// one level and not a wave.
const RISE_MS: f32 = 0.3;
const FALL_MS: f32 = 15.0;
// How often a picture is sent, and how long what was learned waits to
// be sent again, in seconds.
const PICTURE_S: f32 = 0.08;
const LEARNED_S: f32 = 0.5;

pub struct ForceOfHabit {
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
    // The gain wanted and the gain there is, in dB.
    wanted: f32,
    moved: f32,
    // The sound, kept as long as the gain is worked out ahead.
    late: Vec<[f32; 2]>,
    late_at: usize,
    // Whether Keep was on in the last block: a reset then forgets
    // the sound and not what was learned of it.
    keeping: bool,
    // Samples since a picture and since what was learned were sent,
    // and whether there is more learned than was sent.
    since_picture: usize,
    since_learned: usize,
    unsent: bool,
    message: Box<[u8; LEARNED_BYTES]>,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
}

// Samples in a tick of about a millisecond.
fn tick_of(rate: f32) -> usize {
    ((rate / 1_000.0).round() as usize).max(1)
}

fn fresh(rate: f32, habit: Box<Habit>) -> ForceOfHabit {
    let tick = tick_of(rate);
    ForceOfHabit {
        rate,
        habit,
        clock: Clock::default(),
        follow: Follow::new(rate),
        power: 0.0,
        loudest: 0.0,
        tick,
        ticked: 0,
        wanted: 0.0,
        moved: 0.0,
        late: vec![[0.0; 2]; tick * AHEAD],
        late_at: 0,
        keeping: false,
        since_picture: 0,
        since_learned: 0,
        unsent: false,
        message: Box::new([0; LEARNED_BYTES]),
        bands: Bands::new(rate, 0),
        band_start: BandMix::plain(1.0),
        matcher: Match::new(rate),
        output: Smooth::new(1.0, EASE_MS, rate),
    }
}

impl Plugin for ForceOfHabit {
    const CATEGORY: kit::Category = kit::Category::Dynamics;
    const INFO: &'static Info = &Info {
        name: "Force of Habit",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A compressor that learns how loud each place in the bar usually is",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.force-of-habit",
        vst3_processor: [0x9AFA_C7F7, 0x0F40_90D6, 0x79C0_EBD3, 0xC079_5915],
        vst3_controller: [0x5620_AF6A, 0xF228_90FE, 0xEE6D_B09F, 0x6D26_2DE2],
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
        list(0, "round", "Round", "Habit", &["1/4", "1/2", "1 bar", "2 bars", "4 bars"], 2)
            .about("How long the part takes to come round again: each place in it is held to the same place before"),
        range(1, "tame", "Tame", "Level", (-100.0, 100.0, 80.0), "%")
            .decimals(0)
            .about("How far what is louder than usual is brought back down; under 0, it is pushed further up"),
        range(2, "lift", "Lift", "Level", (-100.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How far what is softer than usual is brought back up; under 0, it is pushed further down"),
        range(3, "range", "Range", "Level", (0.0, MOST_RANGE as f64, 12.0), "dB")
            .decimals(1)
            .about("The most anything is turned up or down"),
        range(4, "new_hits", "New hits", "Level", (0.0, 100.0, 0.0), "%")
            .decimals(0)
            .about("How much of Tame a hit gets where there usually is none; at 0, a fill is left alone"),
        range(5, "memory", "Memory", "Habit", (1.0, 16.0, 4.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many times round it looks back over for what is usual"),
        range(6, "slack", "Slack", "Habit", (0.0, MOST_SLACK as f64, 8.0), "ms")
            .decimals(0)
            .about("How early or late a hit may land and still be held to its usual place"),
        range(7, "ease", "Ease", "Habit", (1.0, 200.0, 3.0), "ms")
            .step(0.5)
            .skew(3.0)
            .decimals(1)
            .about("How gently the level moves: short holds each hit, long rides the part"),
        toggle(8, "keep_habit", "Keep", "Habit", false)
            .about("Learns no more, and saves what it has learned with the project"),
        range(9, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::mix(10),
        kit::bypass(11),
        kit::level_match(12),
        kit::key(13),
        kit::band_count(14),
        kit::band_border(15, 1),
        kit::band_border(16, 2),
        kit::band_border(17, 3),
        kit::band_border(18, 4),
        kit::band_border(19, 5),
        kit::band_mix(20, 1),
        kit::band_mix(21, 2),
        kit::band_mix(22, 3),
        kit::band_mix(23, 4),
        kit::band_mix(24, 5),
        kit::band_mix(25, 6),
        kit::key_of(26),
        kit::key_from(27),
        kit::key_to(28),
        kit::key_hear(29),
        // Ids 40 to 43 are the meters'.
    ];

    // A sidechain: another track's habit can be what this one is
    // held to.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(40, "input", "In"),
        meter(41, "level", "Out"),
        meter(42, "place", "Place in the round").fraction(),
        // A half is no change, and either end the most there can be.
        meter(43, "moved", "Moved by").fraction(),
    ];
    // Room for what was learned and for a few pictures beside it.
    const BACK: usize = 8192;

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/round.js",
            "text/javascript",
            include_str!("../ui/round.js"),
        ),
    ];

    fn new() -> Self {
        // A rate so low that nothing to speak of is kept until the
        // host says what its rate is.
        fresh(1_000.0, Box::default())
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
        // What is usual belongs to the bar and not to the rate.
        let mut habit = std::mem::take(&mut self.habit);
        match self.keeping {
            true => habit.rest(),
            false => habit.forget(),
        }
        let (start, keeping) = (self.band_start, self.keeping);
        *self = fresh(rate, habit);
        (self.band_start, self.keeping) = (start, keeping);
        self.bands = Bands::new(rate, start.latency_ms());
        self.bands.start(start);
    }

    fn latency(&self) -> u32 {
        (self.late.len() + self.bands.delay()) as u32
    }

    fn reset(&mut self) {
        match self.keeping {
            true => self.habit.rest(),
            false => self.habit.forget(),
        }
        self.clock.reset();
        self.follow.reset();
        self.bands.reset();
        self.late.fill([0.0; 2]);
        self.late_at = 0;
        (self.power, self.loudest, self.ticked) = (0.0, 0.0, 0);
        (self.wanted, self.moved) = (0.0, 0.0);
    }

    fn build(parts: &Parts) -> Option<Built> {
        side::built(parts)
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
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let tick_ms = self.tick as f32 * 1_000.0 / self.rate;
        let asked = Asked {
            tame: block.value(TAME) / 100.0,
            lift: block.value(LIFT) / 100.0,
            range: block.value(RANGE),
            new_hits: block.value(NEW_HITS) / 100.0,
            memory: block.value(MEMORY).round() as u8,
            slack: (block.value(SLACK) / tick_ms).round() as usize,
            kept: block.on(KEEP),
        };
        self.keeping = asked.kept;
        if asked.kept
            && (block.kept_is_new() || !self.habit.any())
            && let Some(saved) = block.kept::<Saved>()
        {
            self.take_up(saved);
        }
        let place = self.clock.place(
            &block.transport,
            block.choice(ROUND),
            block.frames(),
            self.rate,
        );
        let (rise, fall) = (pole(RISE_MS, self.rate), pole(FALL_MS, self.rate));
        let ease = pole(block.value(EASE), self.rate);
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
            // One level for both sides, the louder's, so the picture
            // from left to right stays where it was.
            let now = followed.left.powi(2).max(followed.right.powi(2));
            let pole = if now > self.power { rise } else { fall };
            self.power = now + (self.power - now) * pole;
            self.loudest = self.loudest.max(self.power);
            self.ticked += 1;
            if self.ticked >= self.tick {
                self.wanted = self.look(place, i, &asked);
            }
            self.moved = self.wanted + (self.moved - self.wanted) * ease;
            if self.wanted == 0.0 && self.moved.abs() < 1e-3 {
                self.moved = 0.0;
            }
            let moved = match self.moved == 0.0 {
                true => 1.0,
                false => db_to_gain(self.moved),
            };
            let dry = std::mem::replace(&mut self.late[self.late_at], ins);
            self.late_at = (self.late_at + 1) % self.late.len();
            let output = self.output.next(output);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate() {
                *out = self.bands.next(ch, dry[ch], dry[ch] * moved);
                came += self.matcher.came(ch, dry[ch]);
                made += self.matcher.made(ch, *out);
            }
            // What it is matched to waits as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let gain = self.matcher.next(came, made, matching) * output;
            for (ch, out) in outs.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = match hearing {
                    true => [followed.left, followed.right][ch],
                    false => out * gain,
                };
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
        block.meter(MOVED, 0.5 + (self.moved / MOST_RANGE / 2.0) as f64);
        self.tell(block, place);
    }
}

impl ForceOfHabit {
    // Takes up what was kept, unless it is what is known already: what
    // this very instance sent to be kept comes back to it too.
    fn take_up(&mut self, saved: &Saved) {
        let cells = side::learned_in(&mut self.message, saved.beats);
        self.habit.write(cells);
        if self.habit.beats() != saved.beats || cells[..] != saved.cells[..] {
            self.habit.read(saved.beats, &saved.cells);
        }
    }

    // The end of a tick, at sample `i` of the block: what the moment
    // now leaving is to be moved by.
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

    // Sends the picture, and what was learned while it is to be kept,
    // to the plugin's own side.
    fn tell(&mut self, block: &Block, place: Option<Place>) {
        let long = |seconds: f32| (seconds * self.rate) as usize;
        self.since_picture += block.frames();
        if self.since_picture >= long(PICTURE_S) {
            self.since_picture = 0;
            let mut picture = [0u8; PICTURE_BYTES];
            let beats = place.map_or(0.0, |p| p.round / p.beat);
            let habit = &self.habit;
            let tick_ms = self.tick as f32 * 1_000.0 / self.rate;
            side::write_picture(
                &mut picture,
                habit.rounds_here(),
                match place {
                    None => 1,
                    Some(place) if self.keeping && habit.is_of_another(place.round) => 2,
                    Some(_) => 0,
                },
                beats.round().clamp(0.0, 255.0) as u8,
                |k| (habit.usual_in(k), habit.shown[k].0, habit.shown[k].1),
                habit
                    .hits()
                    .map(|(at, late)| (at, late.map(|late| late * tick_ms))),
            );
            block.send_back(&picture);
        }
        self.since_learned = self.since_learned.saturating_add(block.frames());
        if !self.keeping {
            // Switched on, everything is sent, whenever it was learned.
            self.unsent = true;
            return;
        }
        self.unsent |= self.habit.take_changed();
        if self.unsent && self.habit.any() && self.since_learned >= long(LEARNED_S) {
            let beats = self.habit.beats();
            self.habit.write(side::learned_in(&mut self.message, beats));
            self.unsent = !block.send_back(&self.message[..]);
            self.since_learned = 0;
        }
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

kit_vst3::export!(ForceOfHabit);
kit_clap::export!(ForceOfHabit);
