//! Understudy: what usually lands at a place in the bar, played there
//! when it is left out. It learns how loud each place in the round
//! usually is (the kit's habit, Force of Habit's), keeps the last time
//! round as it was heard wherever it was as usual, and where a moment
//! falls further under its habit than Missing, plays what was there
//! the last time it was there. What was played as usual passes as it
//! was, and a part that has changed for good is let go.

mod side;
mod take;

pub use kit::round::{Clock, OWN_TEMPO, Place, round_beats};
pub use kit_dsp::{AHEAD, Asked, CELLS, COLUMNS, FLOOR_DB, Habit, MOST_SLACK};
pub use side::{PICTURE_BYTES, picture_json};
pub use take::{LONGEST_S, SPREAD_DB, Take, level_db, stand_share};

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, Side, list, meter, range};
use kit_dsp::{BandMix, Bands, Follow, Match, Smooth, pole};

// Indexes into PARAMS, for `Block`.
pub const ROUND: usize = 0;
pub const MISSING: usize = 1;
pub const STAND_IN: usize = 2;
pub const MEMORY: usize = 3;
pub const SLACK: usize = 4;
pub const LEARN: usize = 5;
pub const OUTPUT: usize = 6;
pub const MIX: usize = 7;
pub const BYPASS: usize = 8;
pub const MATCH: usize = 9;
pub const KEY: usize = 10;
pub const BANDS: usize = 11;
pub const KEY_OF: usize = 23;
pub const KEY_FROM: usize = 24;
pub const KEY_TO: usize = 25;
pub const KEY_HEAR: usize = 26;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const PLACE: usize = 2;
pub const STANDING: usize = 3;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// How long the stand-in takes to come in and to go, in ms, so that it
// comes and goes without a click.
const STAND_MS: f32 = 2.0;
// Once standing in, it goes on until the moment is no closer than this
// to what is usual there, in dB: so the hit it plays rings out whole,
// and goes when the part is played again.
const HOLD_DB: f32 = 3.0;
// How fast the level is heard to rise and to fall, in ms: Force of
// Habit's, so that the two hear a part alike.
const RISE_MS: f32 = 0.3;
const FALL_MS: f32 = 15.0;
// How often a picture is sent, in seconds.
const PICTURE_S: f32 = 0.08;

pub struct Understudy {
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
    // How much of the stand-in plays: wanted, and as it is.
    wanted: f32,
    standing: f32,
    // The sound, held back as long as the habit answers late, so that
    // what it says of a moment is heard with that moment.
    late: Vec<[f32; 2]>,
    late_at: usize,
    // And held back again for as long as a hit can be late and still
    // be the usual hit, and as the stand-in takes to come in: a hit is
    // known to be missing only once its Slack has gone by, and the
    // stand-in is then all the way in when the hit would have begun.
    lead: Vec<[f32; 2]>,
    lead_at: usize,
    take: Take,
    // The stand-in's loudest in each column of the picture this time
    // round, and the column it was last in.
    stood: [f32; COLUMNS],
    column: Option<usize>,
    since_picture: usize,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
    stand_gain: Smooth,
}

// Samples in a tick of about a millisecond.
fn tick_of(rate: f32) -> usize {
    ((rate / 1_000.0).round() as usize).max(1)
}

// Samples the stand-in takes to come in.
fn ramp_of(rate: f32) -> usize {
    ((STAND_MS * rate / 1_000.0).round() as usize).max(1)
}

// Samples the sound is held back for the stand-in: the most Slack and
// the ramp.
fn lead_of(rate: f32) -> usize {
    MOST_SLACK * tick_of(rate) + ramp_of(rate)
}

fn fresh(rate: f32) -> Understudy {
    let tick = tick_of(rate);
    Understudy {
        rate,
        habit: Box::default(),
        clock: Clock::default(),
        follow: Follow::new(rate),
        power: 0.0,
        loudest: 0.0,
        tick,
        ticked: 0,
        wanted: 0.0,
        standing: 0.0,
        late: vec![[0.0; 2]; tick * AHEAD],
        late_at: 0,
        lead: vec![[0.0; 2]; lead_of(rate)],
        lead_at: 0,
        take: Take::new(rate),
        stood: [FLOOR_DB; COLUMNS],
        column: None,
        since_picture: 0,
        bands: Bands::new(rate, 0),
        band_start: BandMix::plain(1.0),
        matcher: Match::new(rate),
        output: Smooth::new(1.0, EASE_MS, rate),
        stand_gain: Smooth::new(1.0, EASE_MS, rate),
    }
}

impl Plugin for Understudy {
    const CATEGORY: kit::Category = kit::Category::Restoration;
    const INFO: &'static Info = &Info {
        name: "Understudy",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Plays a hit that was left out, as it was played there last time",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.understudy",
        vst3_processor: [0x2411_EFB0, 0x5BD0_4F93, 0x980C_E99A, 0xF9B2_8D46],
        vst3_controller: [0x297E_CCF2, 0xC26B_4EAF, 0x879C_282F, 0x4276_16CF],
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
        range(1, "missing", "Missing", "Stand in", (6.0, 48.0, 10.0), "dB")
            .decimals(1)
            .about("How far under what is usual at its place a moment must fall before something is played in its place"),
        range(2, "stand_in", "Stand-in", "Stand in", (-24.0, 6.0, 0.0), "dB")
            .decimals(1)
            .about("How loud what is played in a missing hit's place is, against how it was played last time"),
        range(3, "memory", "Memory", "Habit", (1.0, 16.0, 4.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many times round it looks back over for what is usual"),
        range(4, "slack", "Slack", "Habit", (0.0, MOST_SLACK as f64, 8.0), "ms")
            .decimals(0)
            .about("How early or late a hit may land and still be the usual hit, and so not missing"),
        list(5, "learn", "Learn", "Habit", &["Learning", "Held"], 0)
            .about("Learning: a hit left out twice running is the part changing, and from the third time it is let go. Held: nothing more is learned, so a hit is stood in for every time it is left out"),
        range(6, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::mix(7),
        kit::bypass(8),
        kit::level_match(9),
        kit::key(10),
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
        kit::key_of(23),
        kit::key_from(24),
        kit::key_to(25),
        kit::key_hear(26),
        // Ids 40 to 43 are the meters'.
    ];

    // A sidechain: another track can say what is missing, a close mic
    // for the room it is on.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(40, "input", "In"),
        meter(41, "level", "Out"),
        meter(42, "place", "Place in the round").fraction(),
        meter(43, "standing", "Standing in").fraction(),
    ];
    // Room for a few pictures.
    const BACK: usize = 4096;

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/script.js",
            "text/javascript",
            include_str!("../ui/script.js"),
        ),
    ];

    fn new() -> Self {
        // A rate so low that nothing to speak of is kept until the
        // host says what its rate is.
        fresh(1_000.0)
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

    fn latency(&self) -> u32 {
        (self.late.len() + self.lead.len() + self.bands.delay()) as u32
    }

    fn tail(&self) -> u32 {
        // Learning, a part gone quiet is stood in for twice round and
        // then let go: twice the longest round there is a take of.
        let held = self.late.len() + self.lead.len();
        held as u32 + (2.0 * LONGEST_S * self.rate) as u32
    }

    fn reset(&mut self) {
        self.habit.forget();
        self.clock.reset();
        self.follow.reset();
        self.bands.reset();
        // The take is not cleared, which is seconds of sound and too
        // long for a reset: the habit has forgotten, so nothing is
        // stood in for until a whole round has been heard, and in that
        // round every place in the take is kept again first.
        self.late.fill([0.0; 2]);
        self.late_at = 0;
        self.lead.fill([0.0; 2]);
        self.lead_at = 0;
        (self.power, self.loudest, self.ticked) = (0.0, 0.0, 0);
        (self.wanted, self.standing) = (0.0, 0.0);
        (self.stood, self.column) = ([FLOOR_DB; COLUMNS], None);
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(side::Desk::default()))
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let stand_gain = db_to_gain(block.value(STAND_IN));
        let missing = block.value(MISSING);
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
        // Nothing of the gain is asked for: only how far under its
        // habit a moment is.
        let asked = Asked {
            tame: 0.0,
            lift: 0.0,
            range: -FLOOR_DB,
            new_hits: 0.0,
            memory: block.value(MEMORY).round() as u8,
            slack: (block.value(SLACK) / tick_ms).round() as usize,
            kept: block.choice(LEARN) == 1,
        };
        let place = self.clock.place(
            &block.transport,
            block.choice(ROUND),
            block.frames(),
            self.rate,
        );
        let late = self.late.len();
        let lead = self.lead.len();
        let step = 1.0 / ramp_of(self.rate) as f32;
        let samples = place.map_or(0.0, |p| p.round / p.step);
        let (rise, fall) = (pole(RISE_MS, self.rate), pole(FALL_MS, self.rate));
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
            // One level for both sides, the louder's, so both are
            // stood in for alike.
            let now = followed.left.powi(2).max(followed.right.powi(2));
            let pole = if now > self.power { rise } else { fall };
            self.power = now + (self.power - now) * pole;
            self.loudest = self.loudest.max(self.power);
            self.ticked += 1;
            if self.ticked >= self.tick {
                self.look(place, i, &asked);
                // A stand-in begins only where a hit usually begins, so
                // it is never begun partway down a hit's tail because
                // what else is played there has died away first; once
                // begun, it holds.
                let under = self.habit.under();
                let may = self.wanted > 0.0 || self.habit.starting();
                self.wanted = match place {
                    Some(_) if under > HOLD_DB && may => {
                        self.wanted.max(stand_share(under, missing))
                    }
                    _ => 0.0,
                };
            }
            // What is wanted of a moment is known `lead` samples before
            // that moment goes out, and the stand-in moves to it in as
            // many, so it is there in full when the moment is.
            self.standing += (self.wanted - self.standing).clamp(-step, step);
            // What the habit has just answered for is the sound as it
            // was a while ago, and what goes out is older again.
            let answered = std::mem::replace(&mut self.late[self.late_at], ins);
            self.late_at = (self.late_at + 1) % late;
            let was = std::mem::replace(&mut self.lead[self.lead_at], answered);
            self.lead_at = (self.lead_at + 1) % lead;
            let at = place.map(|p| p.at(i, late + lead));
            let kept = at.and_then(|at| self.take.place(at, samples));
            // The stand-in takes the moment's place, and does not go
            // over it: what is still played there, a hat over a snare
            // left out, is in the take already.
            let gain = self.stand_gain.next(stand_gain);
            let (stand, wet) = match kept {
                Some(k) if self.standing > 0.0 => {
                    let played = self.take.played(k).map(|x| x * gain);
                    let s = self.standing;
                    (
                        played.map(|x| x * s),
                        [0, 1].map(|ch| was[ch] + (played[ch] - was[ch]) * s),
                    )
                }
                _ => ([0.0; 2], was),
            };
            // Only what was heard as usual is kept, so a hit left out
            // twice is stood in for twice by the same one.
            let usual = self.wanted == 0.0 && self.standing == 0.0;
            if let (Some(k), true) = (kept, usual) {
                self.take.keep(k, was);
            }
            if let Some(at) = at {
                self.mark(at, stand[0].abs().max(stand[1].abs()));
            }
            let output = self.output.next(output);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate() {
                *out = self.bands.next(ch, was[ch], wet[ch]);
                came += self.matcher.came(ch, was[ch]);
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
        let at = place.map_or(0.0, |place| place.at(frames, late + lead));
        block.meter(PLACE, at);
        block.meter(STANDING, self.standing as f64);
        self.tell(block, place);
    }
}

impl Understudy {
    // The end of a tick, at sample `i` of the block: the habit hears
    // the loudest of it, and answers for the moment now leaving.
    fn look(&mut self, place: Option<Place>, i: usize, asked: &Asked) {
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
        self.habit.next(level, at, round, ticks, asked);
    }

    // The stand-in's loudest in the column `at` is in, for the picture:
    // a column is begun again each time round.
    fn mark(&mut self, at: f64, played: f32) {
        let column = ((at * COLUMNS as f64) as usize).min(COLUMNS - 1);
        if self.column != Some(column) {
            self.stood[column] = FLOOR_DB;
            self.column = Some(column);
        }
        self.stood[column] = self.stood[column].max(level_db(played));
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
        let (habit, stood) = (&self.habit, &self.stood);
        side::write_picture(
            &mut picture,
            habit.rounds_here(),
            place.is_none(),
            beats.round().clamp(0.0, 255.0) as u8,
            |k| {
                let played = (stood[k] > FLOOR_DB + 1.0).then_some(stood[k]);
                (habit.usual_in(k), habit.shown[k].0, played)
            },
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

kit_vst3::export!(Understudy);
kit_clap::export!(Understudy);
