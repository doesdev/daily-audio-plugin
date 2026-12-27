//! Hindsight: what the master chain did to a bus, seen, and some of
//! it given back. It sits on the master after whatever squeezes the
//! mix, with one bus sent to each of its two side inputs as the bus
//! left its own channel. It finds each bus in the mix as it sits
//! there after everything (`kit_dsp::TransientSplit::next_fitted`), so
//! it has both ends: the bus as it was sent and the bus as it was
//! found. Back gives a bus again what the chain took off it moment by
//! moment, Edge lifts the top of its hits and nothing else, Level
//! trims it where it sits, and Hear plays it alone, as found or as
//! sent, or everything but it. Nothing but the bus is touched.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::{BandMix, Bands, Eq, EqBand, EqShape, Halved, Match, Smooth, TransientSplit};

/// How many buses it takes: one a side input.
pub const KEYS: usize = kit_dsp::TRANSIENT_KEYS;

// Indexes into PARAMS, for `Block`. The second key's five follow the
// first's in the same order.
pub const BACK: usize = 0;
pub const EDGE: usize = 1;
pub const ABOVE: usize = 2;
pub const LEVEL: usize = 3;
pub const HEAR: usize = 4;
/// How many settings a key has: key `k`'s Back is `BACK + k * PER_KEY`.
pub const PER_KEY: usize = 5;
pub const MIX: usize = 10;
pub const OUTPUT: usize = 11;
pub const BYPASS: usize = 12;
pub const MATCH: usize = 13;
pub const BANDS: usize = 14;
// What a render to a file gets: Best, the full path, or As playing.
pub const RENDER: usize = 26;
// When playing: Light, or As rendered, the render's full path played.
pub const PLAYED: usize = 27;
// Indexes into METERS. Each key's nine follow in the same order.
pub const OUT: usize = 0;
pub const INPUT: usize = 1;
pub const KEY: usize = 2;
pub const FOUND: usize = 3;
pub const SENT: usize = 4;
pub const GIVEN: usize = 5;
pub const STRUCK: usize = 6;
pub const THERE: usize = 7;
pub const READS: usize = 8;
pub const LAG: usize = 9;
pub const MORE: usize = 10;
/// How many meters a key has: key `k`'s found level is `FOUND + k *
/// METERS_PER_KEY`.
pub const METERS_PER_KEY: usize = 9;

// What Hear can be.
pub const HEAR_ALL: usize = 0;
pub const HEAR_FOUND: usize = 1;
pub const HEAR_SENT: usize = 2;
pub const HEAR_REST: usize = 3;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// How a key's lag is told to the page: a half is in time, and each
/// sample ahead of the mix is one part in 2048 more.
pub fn lag_told(lag: isize) -> f64 {
    (0.5 + lag as f64 / 2048.0).clamp(0.0, 1.0)
}

/// The lag the page reads from that.
pub fn lag_read(told: f64) -> isize {
    ((told - 0.5) * 2048.0).round() as isize
}

/// How many dB more the chain takes off a key's hits than off the
/// rest, as told to the page: a half is none, and each dB is one part
/// in 48 more.
pub fn more_told(db: f64) -> f64 {
    (0.5 + db / 48.0).clamp(0.0, 1.0)
}

/// The dB the page reads from that.
pub fn more_read(told: f64) -> f64 {
    (told - 0.5) * 48.0
}

// How late the split may be: 5 ms lets a kick's click be told from
// the note it lands on as low as the split can.
const SPLIT_MS: f32 = 5.0;
// What squeezes a mix is read from each key's own quick gain, which
// the kit works out over the 20 ms before. A hit is squeezed from its
// first millisecond, so everything Hindsight puts out waits this much
// longer than the split needs: by the time a hit goes out, what was
// taken off it has been read.
const LOOK_MS: f32 = 20.0;
// Each key's gain is eased over this long before it moves anything,
// so that a wobble in the reading is not heard as a buzz.
const READ_MS: f64 = 2.0;
// Where the keys sit when nothing is biting: the quick gain's own top
// of late. It comes up to a gain that has stood for about this long,
// so a single wild reading does not move it, and falls back over
// seconds, so a chain that holds everything down all the time is
// taken for the level it is and not for a squeeze.
const RISES_MS: f64 = 60.0;
const FALLS_MS: f64 = 3000.0;
// The most Back ever gives a bus: 12 dB over where it was found.
const MOST_BACK_DB: f64 = 12.0;
// Whether a bus is striking now is read from the bus as sent: its
// power followed twice over 3 ms, against its power over 60 ms. Twice,
// so that a low note's own swing is not taken for a rise. It strikes
// while the one is this many times the other (6 dB), and it is over
// this, about -70 dB. On the owner's drums and 8 of the MDB drum
// tracks, 6% to 61% of the power is in such moments; on the owner's
// bass, 0.4%.
const NOW_MS: f64 = 3.0;
const BEFORE_MS: f64 = 60.0;
const STRIKING: f64 = 4.0;
const SOUNDING: f64 = 1e-7;
// What is said of a key is worked out over this long.
const SAID_MS: f64 = 2000.0;
// And what the chain takes off the hits is the middle of the last few
// hits: each new one counts this much.
const HIT_COUNTS: f64 = 0.15;
// A hit is taken to last this long after it was last striking, so one
// hit is not counted as several.
const HIT_MS: f32 = 40.0;
// A key cannot be told to be further ahead than this: the kit looks
// 10 ms either way.
const EARLIEST_MS: f32 = 10.0;

// The gains are worked out once in this many samples and eased
// between: each is a logarithm or a power, and a reading taken over
// 20 ms has not moved in a sixth of a millisecond.
const EVERY: usize = 8;

fn pole(ms: f64, rate: f32) -> f64 {
    1.0 - (-1.0 / (ms * 0.001 * rate as f64)).exp()
}

// A gain that is told where to be `EVERY` samples on and gets there
// in a straight line.
#[derive(Clone, Copy)]
struct Ramp {
    now: f32,
    to: f32,
    step: f32,
}

impl Ramp {
    fn at(value: f32) -> Self {
        Self {
            now: value,
            to: value,
            step: 0.0,
        }
    }

    fn aim(&mut self, to: f32) {
        self.now = self.to;
        self.to = to;
        self.step = (to - self.now) / EVERY as f32;
    }

    fn next(&mut self) -> f32 {
        self.now += self.step;
        self.now
    }
}

/// What a block's settings ask of one key.
#[derive(Clone, Copy, Default)]
pub struct Asked {
    /// How much of what was taken is given again: 1 is all of it.
    pub back: f32,
    pub edge_db: f32,
    pub above_hz: f32,
    pub level_db: f32,
    pub hear: usize,
}

// One key: what is kept for it between samples.
struct Key {
    // The key as it was sent, kept until the mix it is in comes out.
    sent: [Vec<f32>; 2],
    // The shelf that lifts its strikes.
    edge: Box<Eq>,
    edged: bool,
    back: Smooth,
    level: Smooth,
    // How much of each way of hearing it is in what goes out.
    found: Smooth,
    as_sent: Smooth,
    rest: Smooth,
    // Its strikes and the whole of it as found, as powers, now and
    // over the last seconds; and the key as sent over the same.
    // The bus as sent, followed quickly (twice) and slowly; and how
    // much of its power is in strikes, over the last seconds.
    sent_quick: f64,
    sent_now: f64,
    sent_before: f64,
    new_said: f64,
    found_said: f64,
    sent_said: f64,
    // What the chain takes, in dB: at its deepest under a hit, hit
    // after hit, and while no hit is on. The deepest under the hit
    // that is on now, and whether one is.
    on_hits: f64,
    off_hits: f64,
    deepest: f64,
    hit_for: usize,
    // The loudest of each since the meters were last told.
    tops: [f32; 5],
    // Its own quick gain in dB, read steadily, and that gain's own
    // top of late: where the key sits when nothing is biting.
    read: f64,
    open: f64,
    // That gain itself, and what Back gives it over that.
    own: Ramp,
    given: Ramp,
    // The key as found and its strikes, waiting for the reading.
    waits: [[Vec<f32>; 2]; 2],
}

const TOP_KEY: usize = 0;
const TOP_FOUND: usize = 1;
const TOP_SENT: usize = 2;
const TOP_GIVEN: usize = 3;
const TOP_STRUCK: usize = 4;

impl Key {
    fn new(rate: f32, kept: usize, look: usize) -> Self {
        Self {
            read: 0.0,
            open: 0.0,
            own: Ramp::at(1.0),
            given: Ramp::at(1.0),
            waits: std::array::from_fn(|_| [vec![0.0; look], vec![0.0; look]]),
            sent: [vec![0.0; kept], vec![0.0; kept]],
            edge: Box::new(Eq::new(rate)),
            edged: false,
            back: Smooth::new(0.0, EASE_MS, rate),
            level: Smooth::new(1.0, EASE_MS, rate),
            found: Smooth::new(0.0, EASE_MS, rate),
            as_sent: Smooth::new(0.0, EASE_MS, rate),
            rest: Smooth::new(0.0, EASE_MS, rate),
            sent_quick: 0.0,
            sent_now: 0.0,
            sent_before: 0.0,
            new_said: 0.0,
            found_said: 0.0,
            sent_said: 0.0,
            on_hits: 0.0,
            off_hits: 0.0,
            deepest: 0.0,
            hit_for: 0,
            tops: [0.0; 5],
        }
    }

    fn reset(&mut self) {
        self.sent.iter_mut().for_each(|side| side.fill(0.0));
        self.edge.reset();
        self.sent_quick = 0.0;
        self.sent_now = 0.0;
        self.sent_before = 0.0;
        self.new_said = 0.0;
        self.found_said = 0.0;
        self.sent_said = 0.0;
        self.on_hits = 0.0;
        self.off_hits = 0.0;
        self.deepest = 0.0;
        self.hit_for = 0;
        self.tops = [0.0; 5];
        self.read = 0.0;
        self.open = 0.0;
        self.own = Ramp::at(1.0);
        self.given = Ramp::at(1.0);
        self.waits.iter_mut().flatten().for_each(|w| w.fill(0.0));
    }

    // Whether the bus as sent is striking now: suddenly louder than
    // it has been. It is read from the bus as sent, which is clean,
    // and not as found, which the chain has squeezed.
    fn striking(&self) -> bool {
        self.sent_now > SOUNDING && self.sent_now > STRIKING * self.sent_before
    }
}

/// One sample out of `Seen`: the mix as it came in, the mix as it
/// goes out, and whatever is being heard alone. All are as late as
/// the split is.
pub struct Frame {
    pub dry: [f32; 2],
    pub wet: [f32; 2],
    pub alone: [f32; 2],
    /// How much of what goes out is the mix: none while a bus is
    /// heard alone.
    pub all: f32,
}

/// The two buses found in the mix, what the chain is taking off them,
/// and what is given back: everything Hindsight does, with the split
/// it reads them from.
pub struct Seen {
    split: Box<TransientSplit>,
    keys: [Key; KEYS],
    at: usize,
    all: Smooth,
    // The mix, waiting for the reading as the keys do.
    waits: [Vec<f32>; 2],
    wait_at: usize,
    // Counting to the next time the gains are worked out, what the
    // chain was taking when they last were, and that undone.
    tick: usize,
    taken: f64,
    unsqueezed: Ramp,
    reads: f64,
    rises: f64,
    falls: f64,
    now: f64,
    before: f64,
    said: f64,
    // How many samples a hit is taken to last once it stops striking.
    hit_lasts: usize,
}

impl Seen {
    pub fn new(rate: f32) -> Self {
        let split = Box::new(TransientSplit::new(rate, SPLIT_MS));
        let look = (LOOK_MS * 0.001 * rate).round().max(1.0) as usize;
        let kept = split.latency() + look + (EARLIEST_MS * 0.001 * rate).ceil() as usize + 2;
        Self {
            split,
            keys: std::array::from_fn(|_| Key::new(rate, kept, look)),
            at: 0,
            all: Smooth::new(1.0, EASE_MS, rate),
            waits: [vec![0.0; look], vec![0.0; look]],
            wait_at: 0,
            tick: 0,
            taken: 0.0,
            unsqueezed: Ramp::at(1.0),
            // These three move once in `EVERY` samples.
            reads: pole(READ_MS, rate / EVERY as f32),
            rises: pole(RISES_MS, rate / EVERY as f32),
            falls: pole(FALLS_MS, rate / EVERY as f32),
            now: pole(NOW_MS, rate),
            before: pole(BEFORE_MS, rate),
            said: pole(SAID_MS, rate),
            hit_lasts: (HIT_MS * 0.001 * rate).round().max(1.0) as usize,
        }
    }

    pub fn latency(&self) -> usize {
        self.split.latency() + self.waits[0].len()
    }

    pub fn reset(&mut self) {
        self.split.reset();
        self.keys.iter_mut().for_each(Key::reset);
        self.waits.iter_mut().for_each(|w| w.fill(0.0));
        self.tick = 0;
        self.taken = 0.0;
        self.unsqueezed = Ramp::at(1.0);
    }

    /// Once a block: the shelf each key's strikes go through.
    pub fn tend(&mut self, asked: &[Asked; KEYS]) {
        // A key's strikes are worked out only for Edge, which lifts
        // them: they are a third of what a key costs to find.
        for (k, asked) in asked.iter().enumerate() {
            self.split.strikes_of(k, asked.edge_db > 0.0);
        }
        for (key, asked) in self.keys.iter_mut().zip(asked) {
            key.edged = asked.edge_db > 0.0;
            key.edge.set(
                0,
                &EqBand {
                    on: key.edged,
                    shape: EqShape::HighShelf,
                    hz: asked.above_hz,
                    gain_db: asked.edge_db,
                    slope: 12,
                    ..EqBand::default()
                },
            );
        }
    }

    /// How far ahead of the mix a key arrives, in samples: under
    /// nothing, behind it.
    pub fn lag(&self, key: usize) -> isize {
        self.split.key_lag(key)
    }

    /// What the chain is taking off the mix now, in dB: nothing or
    /// under. Each key says how far under its own top of late it
    /// sits, and the one that says most is believed: a key that only
    /// strikes was fitted on its strikes and says little of what is
    /// taken off them, and a key that holds says it all.
    pub fn taken_db(&self) -> f64 {
        self.taken
    }

    // Once in `EVERY` samples: what the chain is doing to each key,
    // against where that key sits when it is doing least, and the
    // gains that follow from it.
    fn read(&mut self) {
        for (k, key) in self.keys.iter_mut().enumerate() {
            let squeeze = 20.0 * (self.split.squeeze_of(k).max(1e-3) as f64).log10();
            key.read += (squeeze - key.read) * self.reads;
            let pace = if key.read > key.open {
                self.rises
            } else {
                self.falls
            };
            key.open += (key.read - key.open) * pace;
        }
        self.taken = self
            .keys
            .iter()
            .filter(|key| key.found_said > SOUNDING)
            .map(|key| key.read - key.open)
            .fold(0.0, f64::min);
        let gain = |db: f64| 10f64.powf(db / 20.0) as f32;
        self.unsqueezed.aim(gain(-self.taken));
        for key in &mut self.keys {
            key.own.aim(gain(key.read));
            let back = key.back.get() as f64;
            key.given.aim(gain((-self.taken * back).min(MOST_BACK_DB)));
        }
    }

    pub fn next(
        &mut self,
        left: f32,
        right: f32,
        sent: [[f32; 2]; KEYS],
        asked: &[Asked; KEYS],
    ) -> Frame {
        let parts = self.split.next_fitted(left, right, sent);
        // The mix as the split gives it back, kept until what was
        // taken off it has been read.
        let wait_at = self.wait_at;
        let dry: [f32; 2] = std::array::from_fn(|side| {
            std::mem::replace(
                &mut self.waits[side][wait_at],
                parts.strikes[side] + parts.rest[side],
            )
        });
        if self.tick == 0 {
            self.read();
        }
        self.tick = if self.tick + 1 == EVERY {
            0
        } else {
            self.tick + 1
        };
        let taken = self.taken;
        let unsqueezed = self.unsqueezed.next();

        // What is heard: a bus alone if either asks for one, and
        // otherwise the mix, less any bus it is asked to be without.
        let alone = asked
            .iter()
            .any(|a| a.hear == HEAR_FOUND || a.hear == HEAR_SENT);
        let all = self.all.next(if alone { 0.0 } else { 1.0 });
        // Whether a hit is on: the bus that strikes most is the one
        // whose hits count, and while neither strikes none does. Both
        // lanes then say what the chain does at the same moments.
        let strikes_most = (0..KEYS)
            .filter(|k| {
                let key = &self.keys[*k];
                key.sent_said > SOUNDING && key.new_said > READS_AS_STRIKES * key.sent_said
            })
            .max_by(|a, b| {
                let share = |k: usize| self.keys[k].new_said / self.keys[k].sent_said;
                share(*a).total_cmp(&share(*b))
            });
        let hit = strikes_most.is_some_and(|k| self.keys[k].striking());
        let kept = self.keys[0].sent[0].len();
        let (late, at) = (self.split.latency() + self.waits[0].len(), self.at);
        let mut frame = Frame {
            dry,
            wet: dry,
            alone: [0.0; 2],
            all,
        };
        for (k, (key, asked)) in self.keys.iter_mut().zip(asked).enumerate() {
            // The key as fitted and its strikes, without the one
            // quick gain the kit gives every key: that gain is the
            // loudest key's, and under a kick it leaves the bass as
            // loud as if nothing had pulled it down. Each waits for
            // its own gain to be read, and is given that.
            let plain = 1.0 / self.split.squeeze().max(1e-3);
            let (now_found, now_struck) = (self.split.fitted(k), self.split.fitted_strikes(k));
            let own = key.own.next();
            let found: [f32; 2] = std::array::from_fn(|side| {
                own * std::mem::replace(&mut key.waits[0][side][wait_at], plain * now_found[side])
            });
            let struck: [f32; 2] = std::array::from_fn(|side| {
                own * std::mem::replace(&mut key.waits[1][side][wait_at], plain * now_struck[side])
            });
            // The key as it was sent, as late as the mix it is found
            // in: as late as the split, and as far again as the key
            // came ahead of the mix.
            let ahead = self.split.key_lag(k).clamp(0, (kept - late - 1) as isize) as usize;
            let from = (at + kept - late - ahead) % kept;
            let mut was = [0.0f32; 2];
            for side in 0..2 {
                key.sent[side][at] = sent[k][side];
                was[side] = key.sent[side][from];
            }
            key.back.next(asked.back);
            let given = key.given.next();
            let level = key.level.next(db_to_gain(asked.level_db));
            let lifted = if key.edged {
                let (l, r) = key.edge.next(struck[0], struck[1]);
                [l - struck[0], r - struck[1]]
            } else {
                [0.0; 2]
            };
            let goes = [
                level * given * (found[0] + lifted[0]),
                level * given * (found[1] + lifted[1]),
            ];
            let hears = |which: usize| if asked.hear == which { 1.0 } else { 0.0 };
            let as_found = key.found.next(hears(HEAR_FOUND));
            let as_sent = key.as_sent.next(hears(HEAR_SENT));
            let rest = key.rest.next(if alone { 0.0 } else { hears(HEAR_REST) });
            for side in 0..2 {
                frame.wet[side] += goes[side] - found[side] - rest * goes[side];
                frame.alone[side] += as_found * goes[side] + as_sent * was[side];
            }

            // What is said of it.
            let power = |x: [f32; 2]| 0.5 * (x[0] as f64 * x[0] as f64 + x[1] as f64 * x[1] as f64);
            let heard = power(was);
            key.sent_quick += (heard - key.sent_quick) * self.now;
            key.sent_now += (key.sent_quick - key.sent_now) * self.now;
            key.sent_before += (heard - key.sent_before) * self.before;
            let new = if key.striking() { heard } else { 0.0 };
            key.new_said += (new - key.new_said) * self.said;
            key.found_said += (power(found) - key.found_said) * self.said;
            key.sent_said += (heard - key.sent_said) * self.said;
            // What the chain takes while hits are on, and while none
            // is.
            if hit {
                key.hit_for = self.hit_lasts;
            }
            if key.hit_for > 0 {
                key.hit_for -= 1;
                key.deepest = key.deepest.min(taken);
                if key.hit_for == 0 {
                    key.on_hits += (key.deepest - key.on_hits) * HIT_COUNTS;
                    key.deepest = 0.0;
                }
            } else {
                key.off_hits += (taken - key.off_hits) * self.said;
            }
            let top = |x: [f32; 2]| x[0].abs().max(x[1].abs());
            for (which, now) in [
                (TOP_KEY, top(sent[k])),
                (TOP_FOUND, top(found)),
                (TOP_SENT, top(found) * unsqueezed),
                (TOP_GIVEN, top(goes)),
                (TOP_STRUCK, top(struck)),
            ] {
                key.tops[which] = key.tops[which].max(now);
            }
        }
        self.at = if at + 1 == kept { 0 } else { at + 1 };
        self.wait_at = if wait_at + 1 == self.waits[0].len() {
            0
        } else {
            wait_at + 1
        };
        frame
    }

    /// What the meters are told of a key, in their order from `KEY`,
    /// and its loudest since they were last told forgotten.
    pub fn told(&mut self, key: usize) -> [f64; METERS_PER_KEY] {
        let lag = self.split.key_lag(key);
        let it = &mut self.keys[key];
        let tops = std::mem::take(&mut it.tops);
        let there = if it.sent_said > SOUNDING {
            (it.found_said / it.sent_said).sqrt() as f32
        } else {
            0.0
        };
        let reads = if it.sent_said > SOUNDING {
            (it.new_said / it.sent_said).clamp(0.0, 1.0)
        } else {
            0.0
        };
        [
            to_fraction(tops[TOP_KEY]),
            to_fraction(tops[TOP_FOUND]),
            to_fraction(tops[TOP_SENT]),
            to_fraction(tops[TOP_GIVEN]),
            to_fraction(tops[TOP_STRUCK]),
            to_fraction(there),
            reads,
            lag_told(lag),
            more_told(it.off_hits - it.on_hits),
        ]
    }
}

// From this rate up everything is worked out at half of it. Finding
// two buses in a mix costs by the sample: at 96 kHz whole it is 1.9
// times the work of 48 kHz, over the suite's budget. Halved there, a
// bus turned down is turned down to within 0.02 dB to 20 kHz, with
// what is left beside it 40 dB under where whole it is 60. The mix
// itself never goes through the filters that halve the rate: it waits,
// whole, and what was worked out is added to it. Not at 88.2 kHz: the
// filters would leave 19.5 kHz 0.6 dB and 20 kHz 1.9 dB too loud, as
// they did until 0.1.1, and a mastering plugin works whole there, at
// the same 1.9 times the work of 48 kHz.
const HALVES_FROM: f32 = 92_000.0;

// What working at half the rate needs: each sound that is read
// brought down, each that is made brought back up, the first of each
// pair of samples kept until the second comes, the second of each
// pair made kept until it is due, and the mix itself kept as long as
// all of that is late.
struct Lower {
    down: [Halved; 2 + 2 * KEYS],
    up: [Halved; 4],
    second: bool,
    held: [f32; 2 + 2 * KEYS],
    due: [f32; 4],
    all: f32,
    dry: [Vec<f32>; 2],
    dry_at: usize,
}

impl Lower {
    fn new(late: usize) -> Self {
        Self {
            down: [Halved::new(); 2 + 2 * KEYS],
            up: [Halved::new(); 4],
            second: false,
            held: [0.0; 2 + 2 * KEYS],
            due: [0.0; 4],
            all: 1.0,
            dry: [vec![0.0; late], vec![0.0; late]],
            dry_at: 0,
        }
    }

    fn reset(&mut self) {
        self.down.iter_mut().for_each(Halved::reset);
        self.up.iter_mut().for_each(Halved::reset);
        self.second = false;
        self.held = [0.0; 2 + 2 * KEYS];
        self.due = [0.0; 4];
        self.dry.iter_mut().for_each(|side| side.fill(0.0));
    }
}

/// `Seen` at the host's rate, or while playing at half of it from
/// 96 kHz up: the same in, the same out, and how late it is.
pub struct Paced {
    seen: Seen,
    lower: Option<Box<Lower>>,
}

impl Paced {
    /// For playing, halved from 96 kHz up.
    pub fn new(rate: f32) -> Self {
        Self::made(rate, false)
    }

    /// For a render, which has no hurry: whole at any rate.
    pub fn whole(rate: f32) -> Self {
        Self::made(rate, true)
    }

    fn made(rate: f32, whole: bool) -> Self {
        if whole || rate < HALVES_FROM {
            return Self {
                seen: Seen::new(rate),
                lower: None,
            };
        }
        let seen = Seen::new(0.5 * rate);
        // A sound brought down and back up is late by the filters,
        // and by one sample more: the pair that comes back up is put
        // out from the second sample of the pair that went down.
        let late = 2 * seen.latency() + Halved::new().delay() + 1;
        Self {
            seen,
            lower: Some(Box::new(Lower::new(late))),
        }
    }

    pub fn latency(&self) -> usize {
        match &self.lower {
            Some(lower) => lower.dry[0].len(),
            None => self.seen.latency(),
        }
    }

    pub fn reset(&mut self) {
        self.seen.reset();
        if let Some(lower) = &mut self.lower {
            lower.reset();
        }
    }

    pub fn tend(&mut self, asked: &[Asked; KEYS]) {
        self.seen.tend(asked);
    }

    pub fn told(&mut self, key: usize) -> [f64; METERS_PER_KEY] {
        self.seen.told(key)
    }

    pub fn next(
        &mut self,
        left: f32,
        right: f32,
        sent: [[f32; 2]; KEYS],
        asked: &[Asked; KEYS],
    ) -> Frame {
        let Some(lower) = &mut self.lower else {
            return self.seen.next(left, right, sent, asked);
        };
        // The mix itself, as late as what is worked out for it.
        let at = lower.dry_at;
        let dry = [
            std::mem::replace(&mut lower.dry[0][at], left),
            std::mem::replace(&mut lower.dry[1][at], right),
        ];
        lower.dry_at = if at + 1 == lower.dry[0].len() {
            0
        } else {
            at + 1
        };
        let now = [left, right, sent[0][0], sent[0][1], sent[1][0], sent[1][1]];
        let made = if lower.second {
            let mut low = [0.0f32; 2 + 2 * KEYS];
            for (i, low) in low.iter_mut().enumerate() {
                *low = lower.down[i].down(lower.held[i], now[i]);
            }
            let frame = self
                .seen
                .next(low[0], low[1], [[low[2], low[3]], [low[4], low[5]]], asked);
            lower.all = frame.all;
            let added = [
                frame.wet[0] - frame.dry[0],
                frame.wet[1] - frame.dry[1],
                frame.alone[0],
                frame.alone[1],
            ];
            let mut first = [0.0f32; 4];
            for (i, added) in added.into_iter().enumerate() {
                (first[i], lower.due[i]) = lower.up[i].up(added);
            }
            first
        } else {
            lower.held = now;
            lower.due
        };
        lower.second = !lower.second;
        Frame {
            dry,
            wet: [dry[0] + made[0], dry[1] + made[1]],
            alone: [made[2], made[3]],
            all: lower.all,
        }
    }
}

/// A key whose strikes are this much of it or more, as a power over
/// the last seconds, reads as one that strikes; under it, as one that
/// holds. The page says which by the same number (`ui/seen.js`): see
/// `STRIKING` for what it was measured on.
pub const READS_AS_STRIKES: f64 = 0.02;

pub struct Hindsight {
    seen: Paced,
    rate: f32,
    // Whether the host is rendering to a file: the buses are then found
    // and given back at the full rate however high.
    rendering: bool,
    // The When rendering setting as it was when the plugin was last
    // started: Best takes the full path in a render.
    render: usize,
    // When playing, as it stood then: As rendered takes it there too.
    played: usize,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
}

const fn back(id: u32, key: &'static str, title: &'static str, group: &'static str) -> Param {
    range(id, key, title, group, (0.0, 150.0, 0.0), "%")
        .step(1.0)
        .decimals(0)
        .short("Back")
        .about(
            "How much of what the chain took off this bus, moment by moment, it is given \
             again: at 100 it is as loud as it was sent, past that louder",
        )
}

const fn edge(id: u32, key: &'static str, title: &'static str, group: &'static str) -> Param {
    range(id, key, title, group, (0.0, 12.0, 0.0), "dB")
        .decimals(1)
        .short("Edge")
        .about(
            "How far the hits of this bus are raised above the pitch beside it, and nothing else",
        )
}

const fn above(id: u32, key: &'static str, title: &'static str, group: &'static str) -> Param {
    range(id, key, title, group, (1.0, 8.0, 4.0), "kHz")
        .step(0.1)
        .decimals(1)
        .short("Above")
        .about("The pitch Edge raises the hits above")
}

const fn level(id: u32, key: &'static str, title: &'static str, group: &'static str) -> Param {
    range(id, key, title, group, (-12.0, 6.0, 0.0), "dB")
        .decimals(1)
        .short("Level")
        .about("This bus louder or quieter where it sits in the mix, after everything")
}

const fn hear(id: u32, key: &'static str, title: &'static str, group: &'static str) -> Param {
    list(
        id,
        key,
        title,
        group,
        &["All", "As found", "As sent", "The rest"],
        HEAR_ALL,
    )
    .short("Hear")
    .about("The mix, this bus as it was found in it, this bus as it was sent, or everything but it")
}

impl Plugin for Hindsight {
    const CATEGORY: kit::Category = kit::Category::Mastering;
    // Two side inputs, each a stereo bus.
    const KEY_IN: u32 = 2;
    const KEYS: u32 = KEYS as u32;
    const INFO: &'static Info = &Info {
        name: "Hindsight",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "What the master chain did to a bus, seen, and some of it given back",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.hindsight",
        vst3_processor: [0x2D64_3BB4, 0x2D3E_2465, 0x2B7D_7BBF, 0xF29A_8792],
        vst3_controller: [0x728C_A1E4, 0x5BA1_3A5D, 0x1AF4_7B0A, 0x4C4F_A9D1],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (860, 600),
        min_size: (645, 450),
    };

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        back(0, "back_1", "Key 1 Back", "Key 1"),
        edge(1, "edge_1", "Key 1 Edge", "Key 1"),
        above(2, "above_1", "Key 1 Above", "Key 1"),
        level(3, "level_1", "Key 1 Level", "Key 1"),
        hear(4, "hear_1", "Key 1 Hear", "Key 1"),
        back(5, "back_2", "Key 2 Back", "Key 2"),
        edge(6, "edge_2", "Key 2 Edge", "Key 2"),
        above(7, "above_2", "Key 2 Above", "Key 2"),
        level(8, "level_2", "Key 2 Level", "Key 2"),
        hear(9, "hear_2", "Key 2 Hear", "Key 2"),
        kit::mix(10),
        range(11, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        // Ids 12 to 31 are the meters'.
        kit::bypass(32),
        kit::level_match(33),
        kit::band_count(34),
        kit::band_border(35, 1),
        kit::band_border(36, 2),
        kit::band_border(37, 3),
        kit::band_border(38, 4),
        kit::band_border(39, 5),
        kit::band_mix(40, 1),
        kit::band_mix(41, 2),
        kit::band_mix(42, 3),
        kit::band_mix(43, 4),
        kit::band_mix(44, 5),
        kit::band_mix(45, 6),
        kit::render_best(46),
        kit::play_best(47),
    ];

    const METERS: &'static [Param] = &[
        meter(12, "level", "Out"),
        meter(13, "input", "In"),
        meter(14, "key_1", "Key 1 sent"),
        meter(15, "found_1", "Key 1 found"),
        meter(16, "sent_1", "Key 1 unsqueezed"),
        meter(17, "given_1", "Key 1 out"),
        meter(18, "struck_1", "Key 1 hits"),
        meter(19, "there_1", "Key 1 in the mix"),
        meter(20, "reads_1", "Key 1 strikes").fraction(),
        meter(21, "lag_1", "Key 1 lag").fraction(),
        meter(22, "more_1", "Key 1 squeeze").fraction(),
        meter(23, "key_2", "Key 2 sent"),
        meter(24, "found_2", "Key 2 found"),
        meter(25, "sent_2", "Key 2 unsqueezed"),
        meter(26, "given_2", "Key 2 out"),
        meter(27, "struck_2", "Key 2 hits"),
        meter(28, "there_2", "Key 2 in the mix"),
        meter(29, "reads_2", "Key 2 strikes").fraction(),
        meter(30, "lag_2", "Key 2 lag").fraction(),
        meter(31, "more_2", "Key 2 squeeze").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/seen.js", "text/javascript", include_str!("../ui/seen.js")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            seen: Paced::new(rate),
            rate,
            rendering: false,
            render: 0,
            played: 0,
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
        }
    }

    fn settle(&mut self, settings: &[f64]) {
        self.render = Self::PARAMS[RENDER].plain(settings[RENDER]).round() as usize;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]).round() as usize;
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        let played = Self::PARAMS[PLAYED].plain(settings[PLAYED]).round() as u32;
        BandMix::read(at, MIX, BANDS).latency_ms() * 2 + played
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        self.seen = match kit::takes_best(self.render, self.rendering, self.played) {
            true => Paced::whole(rate),
            false => Paced::new(rate),
        };
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(1.0, EASE_MS, rate);
    }

    fn latency(&self) -> u32 {
        (self.seen.latency() + self.bands.delay()) as u32
    }

    fn reset(&mut self) {
        self.seen.reset();
        self.bands.reset();
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let asked: [Asked; KEYS] = std::array::from_fn(|k| {
            let at = k * PER_KEY;
            Asked {
                back: block.value(BACK + at) / 100.0,
                edge_db: block.value(EDGE + at),
                above_hz: block.value(ABOVE + at) * 1000.0,
                level_db: block.value(LEVEL + at),
                hear: block.choice(HEAR + at),
            }
        });
        // Level matching is for the mix: with a bus heard alone, or
        // the mix heard without one, there is nothing to match.
        let matching = block.choice(MATCH) == 1 && asked.iter().all(|a| a.hear == HEAR_ALL);
        self.seen.tend(&asked);
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let sides = block.outputs().min(2);
        let both = block.inputs() > 1;
        for i in 0..block.frames() {
            let of = |x: &[f32]| x.get(i).copied().unwrap_or(0.0);
            let left = of(block.input(0));
            let right = if both { of(block.input(1)) } else { left };
            let sent: [[f32; 2]; KEYS] = std::array::from_fn(|k| {
                std::array::from_fn(|side| block.key_of(k, side).map_or(0.0, of))
            });
            let frame = self.seen.next(left, right, sent, &asked);
            let output = self.output.next(output);
            let (mut heard_now, mut made) = (0.0, 0.0);
            let mut mixed = [0.0f32; 2];
            for (ch, mixed) in mixed.iter_mut().enumerate().take(sides) {
                *mixed = self.bands.next(ch, frame.dry[ch], frame.wet[ch]);
                heard_now += self.matcher.came(ch, frame.dry[ch]);
                made += self.matcher.made(ch, *mixed);
            }
            // What it is matched to waits as long as the Mix is late,
            // and so does a bus heard alone, which goes out as it is
            // with no gain of the plugin's on it.
            let heard_now = self.bands.wait(0, heard_now);
            let gain = self.matcher.next(heard_now, made, matching) * output * frame.all;
            for (ch, mixed) in mixed.iter().enumerate().take(sides) {
                let alone = self.bands.wait(1 + ch, frame.alone[ch]);
                block.output(ch)[i] = mixed * gain + alone;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(OUT, to_fraction(loudest));
        block.meter(INPUT, to_fraction(heard));
        for key in 0..KEYS {
            for (n, told) in self.seen.told(key).into_iter().enumerate() {
                block.meter(KEY + key * METERS_PER_KEY + n, told);
            }
        }
    }
}

kit_vst3::export!(Hindsight);
kit_clap::export!(Hindsight);
