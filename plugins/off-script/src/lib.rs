//! Off Script: an echo that answers only what the part does not
//! usually do. It learns how loud each place in the bar usually is
//! (the kit's habit, Force of Habit's), and sends to its echo only
//! what goes past that by more than Margin: a fill where there is
//! usually nothing, an accent harder than its beat usually is. The
//! groove as it always goes passes dry, however loud.

mod echo;
mod side;

pub use echo::{LONGEST_S, NOTES, SPREAD_DB, echo_samples, repeat_db, sent_share};
pub use kit::round::{Clock, OWN_TEMPO, Place, round_beats};
pub use kit_dsp::{AHEAD, Asked, CELLS, COLUMNS, FLOOR_DB, Habit, MOST_SLACK};
pub use side::{PICTURE_BYTES, picture_json};

use echo::Echo;
use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, Side, list, meter, range};
use kit_dsp::{BandMix, Bands, Follow, Match, Smooth, pole};

// Indexes into PARAMS, for `Block`.
pub const ROUND: usize = 0;
pub const MARGIN: usize = 1;
pub const FILLS: usize = 2;
pub const MEMORY: usize = 3;
pub const SLACK: usize = 4;
pub const TIME: usize = 5;
pub const FEEDBACK: usize = 6;
pub const TONE: usize = 7;
pub const OUTPUT: usize = 8;
pub const MIX: usize = 9;
pub const BYPASS: usize = 10;
pub const MATCH: usize = 11;
pub const KEY: usize = 12;
pub const BANDS: usize = 13;
pub const KEY_OF: usize = 25;
pub const KEY_FROM: usize = 26;
pub const KEY_TO: usize = 27;
pub const KEY_HEAR: usize = 28;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const PLACE: usize = 2;
pub const SENT: usize = 3;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// How fast the send opens and closes, in ms: within a hit's first
// few milliseconds, and without a click.
const SEND_MS: f32 = 2.0;
// How fast the level is heard to rise and to fall, in ms: Force of
// Habit's, so that the two hear a part alike.
const RISE_MS: f32 = 0.3;
const FALL_MS: f32 = 15.0;
// How often a picture is sent, in seconds.
const PICTURE_S: f32 = 0.08;

pub struct OffScript {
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
    // How much of the sound goes to the echo: wanted, and as it is.
    wanted: f32,
    send: f32,
    // The sound, kept as long as the habit answers late.
    late: Vec<[f32; 2]>,
    late_at: usize,
    echo: Echo,
    since_picture: usize,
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

fn fresh(rate: f32) -> OffScript {
    let tick = tick_of(rate);
    OffScript {
        rate,
        habit: Box::default(),
        clock: Clock::default(),
        follow: Follow::new(rate),
        power: 0.0,
        loudest: 0.0,
        tick,
        ticked: 0,
        wanted: 0.0,
        send: 0.0,
        late: vec![[0.0; 2]; tick * AHEAD],
        late_at: 0,
        echo: Echo::new(rate, tick * AHEAD),
        since_picture: 0,
        bands: Bands::new(rate, 0),
        band_start: BandMix::plain(1.0),
        matcher: Match::new(rate),
        output: Smooth::new(1.0, EASE_MS, rate),
    }
}

impl Plugin for OffScript {
    const CATEGORY: kit::Category = kit::Category::Delay;
    const INFO: &'static Info = &Info {
        name: "Off Script",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "An echo that answers only what the part does not usually do",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.off-script",
        vst3_processor: [0xA500_AE80, 0x33EE_9695, 0xEA74_EEA0, 0x7002_6048],
        vst3_controller: [0x9A2E_4F80, 0x456B_3C4F, 0x6C26_08EA, 0xF357_2C59],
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
        range(1, "margin", "Margin", "Answer", (0.0, 24.0, 6.0), "dB")
            .decimals(1)
            .about("How far past what is usual at its place a moment must go before it is echoed"),
        range(2, "fills", "Fills", "Answer", (0.0, 100.0, 100.0), "%")
            .decimals(0)
            .about("How much of an echo a hit gets that is not the usual hit at all, as a fill where there is usually none; at 0, only accents are echoed"),
        range(3, "memory", "Memory", "Habit", (1.0, 16.0, 4.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many times round it looks back over for what is usual"),
        range(4, "slack", "Slack", "Habit", (0.0, MOST_SLACK as f64, 8.0), "ms")
            .decimals(0)
            .about("How early or late a hit may land and still be the usual hit, and so not echoed"),
        list(5, "time", "Time", "Echo", &["1/16", "1/8T", "1/8", "1/8D", "1/4", "1/4D", "1/2"], 3)
            .about("How long after what strayed its echo comes, as a note of the song's tempo"),
        range(6, "feedback", "Repeats", "Echo", (0.0, 90.0, 45.0), "%")
            .step(1.0)
            .decimals(0)
            .about("How much of each echo comes round again: at 0, one echo"),
        range(7, "tone", "Tone", "Echo", (500.0, 20_000.0, 6_500.0), "Hz")
            .skew(3.0)
            .decimals(0)
            .about("Where each echo starts to lose its top, a little more each time round"),
        range(8, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::mix(9),
        kit::bypass(10),
        kit::level_match(11),
        kit::key(12),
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
        kit::key_of(25),
        kit::key_from(26),
        kit::key_to(27),
        kit::key_hear(28),
        // Ids 40 to 43 are the meters'.
    ];

    // A sidechain: another track's habit can say what strays.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(40, "input", "In"),
        meter(41, "level", "Out"),
        meter(42, "place", "Place in the round").fraction(),
        meter(43, "sent", "Sent to the echo").fraction(),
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
        self.bands.delay() as u32
    }

    fn tail(&self) -> u32 {
        // The longest echo, at the most Repeats, falling 60 dB.
        let rounds = -60.0 / repeat_db(90.0, 1);
        (LONGEST_S * rounds as f64 * self.rate as f64) as u32
    }

    fn reset(&mut self) {
        self.habit.forget();
        self.clock.reset();
        self.follow.reset();
        self.bands.reset();
        self.echo.reset();
        self.late.fill([0.0; 2]);
        self.late_at = 0;
        (self.power, self.loudest, self.ticked) = (0.0, 0.0, 0);
        (self.wanted, self.send) = (0.0, 0.0);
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
        let tempo = block
            .transport
            .tempo
            .filter(|t| t.is_finite() && *t > 0.0)
            .unwrap_or(OWN_TEMPO);
        self.echo.set(
            echo_samples(block.choice(TIME), tempo, self.rate),
            block.value(FEEDBACK) / 100.0,
            block.value(TONE),
        );
        let (rise, fall) = (pole(RISE_MS, self.rate), pole(FALL_MS, self.rate));
        let easing = pole(SEND_MS, self.rate);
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
            // One level for both sides, the louder's, so both are sent
            // alike.
            let now = followed.left.powi(2).max(followed.right.powi(2));
            let pole = if now > self.power { rise } else { fall };
            self.power = now + (self.power - now) * pole;
            self.loudest = self.loudest.max(self.power);
            self.ticked += 1;
            if self.ticked >= self.tick {
                let stray = -self.look(place, i, &asked);
                self.wanted = sent_share(stray, margin);
            }
            self.send = self.wanted + (self.send - self.wanted) * easing;
            if self.wanted == 0.0 && self.send < 1e-5 {
                self.send = 0.0;
            }
            // What the habit has just answered for is the sound as it
            // was a while ago; the echo puts it back where it was.
            let was = std::mem::replace(&mut self.late[self.late_at], ins);
            self.late_at = (self.late_at + 1) % self.late.len();
            let echoed = self.echo.next([was[0] * self.send, was[1] * self.send]);
            let output = self.output.next(output);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate() {
                *out = self.bands.next(ch, ins[ch], ins[ch] + echoed[ch]);
                came += self.matcher.came(ch, ins[ch]);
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
        block.meter(SENT, self.send as f64);
        self.tell(block, place);
    }
}

impl OffScript {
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

    // Sends the picture to the plugin's own side.
    fn tell(&mut self, block: &Block, place: Option<Place>) {
        self.since_picture += block.frames();
        if self.since_picture < (PICTURE_S * self.rate) as usize {
            return;
        }
        self.since_picture = 0;
        let mut picture = [0u8; PICTURE_BYTES];
        let beats = place.map_or(0.0, |p| p.round / p.beat);
        let habit = &self.habit;
        side::write_picture(
            &mut picture,
            habit.rounds_here(),
            place.is_none(),
            beats.round().clamp(0.0, 255.0) as u8,
            |k| (habit.usual_in(k), habit.shown[k].0, -habit.shown[k].1),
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

kit_vst3::export!(OffScript);
kit_clap::export!(OffScript);
