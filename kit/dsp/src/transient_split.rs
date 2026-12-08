//! A sound in two parts, what strikes and the rest, a few
//! milliseconds late: the second step of `docs/transients.md`.
//!
//! The rest is the sound, delayed, less the strikes. So the two sum
//! to the sound exactly, by how they are made and not by the luck of
//! any filter.
//!
//! Before anything is split, what of the sound could be foretold
//! from what it was doing is taken out of it (`transient_ongoing`):
//! the strikes are found in, and made from, only what is new.

use crate::transient::{TRANSIENT_BANDS, TransientShape, Transients, hz_at, steps};
use crate::transient_ongoing::Ongoing;

/// One sample of each part, left and right.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TransientParts {
    pub strikes: [f32; 2],
    pub rest: [f32; 2],
}

// How far apart in pitch two crossovers are at the least. Closer and
// each costs delay for a band no narrower: these bands are as wide
// as two octaves whatever is asked.
const APART: f64 = 1.45;
// A smoothing whose spread is `s` samples passes half of a pitch of
// this over `s`, as a share of the rate.
const HALF_AT: f64 = 0.1874;
// The fewest crossovers worth the name.
const FEWEST: usize = 3;
// How long the reading takes to notice a strike in a band, as a share
// of the time its quick reading takes to follow the sound: what its
// two filters hold a strike back by, and a little for the reading
// to rise.
const NOTICES: f64 = 0.4;

// A row of numbers as long as a wait: what goes in comes out that
// many samples later.
#[derive(Debug, Clone)]
struct Wait {
    held: Vec<f64>,
    at: usize,
}

impl Wait {
    fn new(samples: usize) -> Self {
        Self {
            held: vec![0.0; samples],
            at: 0,
        }
    }

    // Puts `x` in and gives back what went in as long ago as this
    // is long. With no length it gives `x` back.
    #[inline(always)]
    fn swap(&mut self, x: f64) -> f64 {
        if self.held.is_empty() {
            return x;
        }
        let out = std::mem::replace(&mut self.held[self.at], x);
        self.at += 1;
        if self.at == self.held.len() {
            self.at = 0;
        }
        out
    }

    fn reset(&mut self) {
        self.held.fill(0.0);
        self.at = 0;
    }
}

// The mean of the last so many samples, kept as a running sum: what
// comes in is added and what falls out the far end is taken off.
#[derive(Debug, Clone)]
struct Mean {
    last: Wait,
    sum: f64,
    over: f64,
}

impl Mean {
    fn new(samples: usize) -> Self {
        Self {
            last: Wait::new(samples),
            sum: 0.0,
            over: 1.0 / samples as f64,
        }
    }

    #[inline(always)]
    fn next(&mut self, x: f64) -> f64 {
        self.sum += x - self.last.swap(x);
        self.sum * self.over
    }

    fn reset(&mut self) {
        self.last.reset();
        self.sum = 0.0;
    }
}

// The most of the last so many numbers, at a cost that does not grow
// with how many: a queue of the ones that could still be the most,
// each smaller than the one before it, so a new number sweeps away
// every one it beats and the oldest falls out when its time is up.
#[derive(Debug, Clone)]
struct Most {
    queue: Vec<(f32, usize)>,
    head: usize,
    held: usize,
}

impl Most {
    fn new(window: usize) -> Self {
        Self {
            queue: vec![(0.0, 0); window.max(1)],
            head: 0,
            held: 0,
        }
    }

    #[inline(always)]
    fn next(&mut self, x: f32, now: usize) -> f32 {
        let room = self.queue.len();
        // The oldest leaves first, so there is always room.
        if self.held > 0 && self.queue[self.head].1 + room <= now {
            self.head = if self.head + 1 == room {
                0
            } else {
                self.head + 1
            };
            self.held -= 1;
        }
        // Where the newest in the queue is, and where the next goes:
        // kept by stepping, since dividing to wrap round would cost
        // more than everything else here.
        let mut back = self.head + self.held;
        if back >= room {
            back -= room;
        }
        while self.held > 0 {
            let newest = if back == 0 { room - 1 } else { back - 1 };
            if self.queue[newest].0 > x {
                break;
            }
            back = newest;
            self.held -= 1;
        }
        self.queue[back] = (x, now);
        self.held += 1;
        self.queue[self.head].0
    }

    fn reset(&mut self) {
        self.head = 0;
        self.held = 0;
    }
}

// A band's share for the strikes, made early and smooth. The most
// the share will be over the time a band opens early, then the mean
// of that over the time it takes to open: a share that jumps up
// comes out as a ramp that is there in full before the jump, and one
// that drops comes out held to the drop and ramping down after it.
// It is never under the share itself at the sample it belongs to.
#[derive(Debug, Clone)]
struct Opening {
    most: Most,
    last: Vec<f32>,
    at: usize,
    sum: f64,
    // How many of the numbers the mean is over are not nothing: at
    // none, the sum is nothing exactly, whatever rounding left.
    some: usize,
    wait: Wait,
}

impl Opening {
    // `early` samples open in full ahead of the share, `ramp` more
    // to get there, in a split `late` samples late.
    fn new(early: usize, ramp: usize, late: usize) -> Self {
        Self {
            most: Most::new(early + ramp + 1),
            last: vec![0.0; ramp + 1],
            at: 0,
            sum: 0.0,
            some: 0,
            wait: Wait::new(late - early - ramp),
        }
    }

    #[inline(always)]
    fn next(&mut self, share: f32, now: usize) -> f32 {
        let most = self.most.next(share, now);
        let gone = std::mem::replace(&mut self.last[self.at], most);
        self.at = if self.at + 1 == self.last.len() {
            0
        } else {
            self.at + 1
        };
        self.some = self.some + (most > 0.0) as usize - (gone > 0.0) as usize;
        self.sum = if self.some == 0 {
            0.0
        } else {
            self.sum + most as f64 - gone as f64
        };
        let mean = (self.sum / self.last.len() as f64).clamp(0.0, 1.0);
        self.wait.swap(mean) as f32
    }

    fn reset(&mut self) {
        self.most.reset();
        self.last.fill(0.0);
        self.at = 0;
        self.sum = 0.0;
        self.some = 0;
        self.wait.reset();
    }
}

// One crossover: two running means that smooth what the crossover
// above it already smoothed, and a wait that brings the result level
// in time with the lowest crossover's.
#[derive(Debug, Clone)]
struct Rung {
    means: [Mean; 2],
    level: Wait,
}

// One side's sound through every crossover: the bands the shares
// are applied to. Any sound put through it with the shares the split
// worked out comes out split as the split's own sound was, which is
// how the tests know what of each thing in a mixture went where.
#[derive(Debug, Clone)]
struct Ladder {
    // The crossovers, from the top down.
    rungs: Vec<Rung>,
    // The sound itself, as late as the lowest rung.
    dry: Wait,
}

impl Ladder {
    fn new(plans: &[Plan], late: usize) -> Self {
        Self {
            rungs: plans
                .iter()
                .map(|rung| Rung {
                    means: [Mean::new(rung.means[0]), Mean::new(rung.means[1])],
                    level: Wait::new(late - rung.late),
                })
                .collect(),
            dry: Wait::new(late),
        }
    }

    // The sound, late, and how much of it the shares send to the
    // strikes.
    //
    // The top band is the sound less the first smoothing of it; each
    // band under is one smoothing less the next; the lowest is the
    // last smoothing. Added up they are the sound, whatever the
    // smoothings are. So with a share for each band, the strikes are
    // the top band's share of the sound, and at each rung the
    // difference between the shares either side of it, times what
    // the rung lets through.
    #[inline(always)]
    fn next(&mut self, x: f64, shares: &[f32; MOST]) -> (f64, f64) {
        let dry = self.dry.swap(x);
        let mut strikes = shares[0] as f64 * dry;
        let mut smooth = x;
        for (r, rung) in self.rungs.iter_mut().enumerate() {
            let once = rung.means[0].next(smooth);
            smooth = rung.means[1].next(once);
            let level = rung.level.swap(smooth);
            strikes += (shares[r + 1] - shares[r]) as f64 * level;
        }
        (dry, strikes)
    }

    fn reset(&mut self) {
        for rung in &mut self.rungs {
            rung.means[0].reset();
            rung.means[1].reset();
            rung.level.reset();
        }
        self.dry.reset();
    }
}

// The plan of one rung: its two means' lengths, how late everything
// down to it is, and the pitch it passes half of.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Plan {
    means: [usize; 2],
    late: usize,
    hz: f64,
}

// The crossovers that fit in `budget` samples, from the top down.
//
// Each is the sound smoothed until half of the crossover's pitch is
// left. Smoothing by running means has no ringing at all, before or
// after: a click comes out as one smooth bump. And of all smoothings
// it is the one that spreads a sound least in time for how sharply
// it parts pitch (a few means in a row are near enough a Gaussian),
// which is why a few milliseconds reach as low as they do. Each rung
// smooths the rung above it, so the low ones cost two means each
// and not their whole length again.
fn plan(rate: f64, centres: &[f64], budget: usize) -> Vec<Plan> {
    let mut rungs: Vec<Plan> = Vec::new();
    let (mut spread, mut late) = (0.0f64, 0usize);
    // Between each pair of the reading's bands, from the top.
    for pair in centres.windows(2).rev() {
        let hz = hz_at((steps(pair[0]) + steps(pair[1])) / 2.0);
        if rungs.last().is_some_and(|above| hz > above.hz / APART) {
            continue;
        }
        let want = (HALF_AT * rate / hz).powi(2) - spread;
        // Two means of two samples spread it by a half: less than
        // that cannot be had.
        if want < 0.4 {
            continue;
        }
        // Two means alike, or two samples apart, whose spread
        // together is nearest what is wanted. Alike, what they let
        // through far above the crossover is 50 dB down; one long
        // mean alone is quicker and lets through 20 dB more.
        let mut best: Option<(f64, [usize; 2])> = None;
        for long in 2..=(12.0 * want).sqrt() as usize + 3 {
            for short in [long, long - 2] {
                if short < 1 {
                    continue;
                }
                let has = ((long * long - 1) + (short * short - 1)) as f64 / 12.0;
                let out = (has - want).abs();
                if best.is_none_or(|(least, _)| out < least) {
                    best = Some((out, [long, short]));
                }
            }
        }
        let Some((_, means)) = best else { continue };
        let takes = (means[0] + means[1] - 2) / 2;
        if late + takes > budget {
            break;
        }
        late += takes;
        spread += ((means[0] * means[0] - 1) + (means[1] * means[1] - 1)) as f64 / 12.0;
        rungs.push(Plan {
            means,
            late,
            hz: HALF_AT * rate / spread.sqrt(),
        });
    }
    rungs
}

// The most bands there can be: one more than the crossovers, which
// are fewer than the reading's bands.
const MOST: usize = TRANSIENT_BANDS;

// How the bed answers a strike, learned from the strikes before.
//
// What is foretold for the moments after a strike is the bed as it
// was before the strike. In a mix that has been pushed, or one whose
// bass is pulled down by its kick, the bed that arrives is quieter,
// and the difference would go to the strikes. Whether the bed went
// down cannot be read off the waveform: a kick and a bass note go
// together by chance, hit after hit, as much as the note goes with
// itself. It can be read off the bands. A strike only ever adds
// power to a band, so the band where the sound stands lowest over
// what was foretold, of the bands the bed is in, says the most the
// bed can be. One strike's reading of that is rough and late. But a
// mix that ducks does so every time, so each band's power, of the
// sound and of what was foretold, is summed over the strikes gone
// by for each stretch of time after a strike begins, and the lowest
// band's ratio of those sums is the answer for that stretch. It is
// used only where it is a clear step down, so a mix that does not
// duck is left exactly as it was.
#[derive(Debug, Clone)]
struct Answer {
    // How many samples one stretch is.
    every: usize,
    // This strike's power, band by band, stretch by stretch: of the
    // sound, and of what was foretold.
    sound: Vec<[f64; TRANSIENT_BANDS]>,
    told: Vec<[f64; TRANSIENT_BANDS]>,
    // The least each band has stood over what was foretold for it,
    // over the strikes gone by: it falls at once and climbs slowly,
    // since any strike in a band only adds to it.
    least: Vec<[f64; TRANSIENT_BANDS]>,
    // How many stretches late each band's reading is.
    lags: [usize; TRANSIENT_BANDS],
    // How much of what was foretold to take, stretch by stretch.
    fit: [f64; STRETCHES],
    // How many strikes have been learned from, and how many samples
    // it is since this one began: past the end, none is under way.
    heard: usize,
    at: usize,
    was: bool,
}

// How many stretches after a strike are learned, of 2 ms each: an
// eighth of a second, by which most beds are back.
const STRETCHES: usize = 64;
// How much of the gap each new strike closes, once enough have come.
const ANSWERS: f64 = 1.0 / 6.0;
// How many strikes must have been heard before the answer is used.
const ENOUGH: usize = 3;
// A band counts if it holds this much of what was foretold.
const HOLDS: f64 = 0.05;
// And the answer is used only when it is this far under one: a
// decibel and a half. Nearer than that it is taken as one.
const STEP: f64 = 0.84;

impl Answer {
    fn new(rate: f32, reading: &Transients) -> Self {
        let every = ((rate as f64 * 0.002) as usize).max(1);
        let mut made = Self::bare(every);
        for (b, lag) in made.lags.iter_mut().enumerate() {
            *lag =
                (reading.follows_in(b) as f64 * 3.0 * rate as f64 / every as f64).round() as usize;
        }
        made
    }

    fn bare(every: usize) -> Self {
        Self {
            every,
            sound: vec![[0.0; TRANSIENT_BANDS]; STRETCHES],
            told: vec![[0.0; TRANSIENT_BANDS]; STRETCHES],
            least: vec![[1.0; TRANSIENT_BANDS]; STRETCHES],
            lags: [0; TRANSIENT_BANDS],
            fit: [1.0; STRETCHES],
            heard: 0,
            at: usize::MAX,
            was: false,
        }
    }

    fn reset(&mut self) {
        for row in &mut self.least {
            *row = [1.0; TRANSIENT_BANDS];
        }
        self.fit = [1.0; STRETCHES];
        self.heard = 0;
        self.at = usize::MAX;
        self.was = false;
    }

    // What this strike showed goes into what is known, for as many
    // stretches as it ran.
    fn learn(&mut self, ran: usize) {
        self.heard += 1;
        let share = ANSWERS.max(1.0 / self.heard as f64);
        for k in 0..ran {
            let whole: f64 = self.told[k].iter().sum();
            let mut least = f64::MAX;
            for b in 0..TRANSIENT_BANDS {
                // A band's reading of stretch k came in later.
                let from = (k + self.lags[b]).min(STRETCHES - 1);
                if from >= ran {
                    continue;
                }
                if self.told[from][b] > HOLDS * whole && self.told[from][b] > 0.0 {
                    let stood = self.sound[from][b] / self.told[from][b];
                    let was = self.least[k][b];
                    self.least[k][b] = if stood < was {
                        stood
                    } else {
                        was + share * (stood - was)
                    };
                    least = least.min(self.least[k][b]);
                }
            }
            let fit = if least == f64::MAX { 1.0 } else { least.sqrt() };
            self.fit[k] = if self.heard >= ENOUGH && fit < STEP {
                fit
            } else {
                1.0
            };
        }
    }

    // The readings of the sound and of what was foretold, now, and
    // whether anything is striking: how much of what was foretold to
    // take.
    #[inline(always)]
    fn next(&mut self, striking: bool, sound: &Transients, told: &Transients) -> f64 {
        let whole = STRETCHES * self.every;
        if striking && !self.was {
            // A new strike: what the last one showed so far is kept.
            if self.at < whole {
                self.learn(self.at / self.every);
            }
            self.at = 0;
            for row in self.sound.iter_mut().chain(&mut self.told) {
                *row = [0.0; TRANSIENT_BANDS];
            }
        }
        self.was = striking;
        if self.at >= whole {
            return 1.0;
        }
        let k = self.at / self.every;
        for b in 0..TRANSIENT_BANDS {
            self.sound[k][b] += sound.power(b);
            self.told[k][b] += told.power(b);
        }
        // From one stretch's answer to the next in a line, and back
        // to all of it after the last.
        let along = (self.at % self.every) as f64 / self.every as f64;
        let next = if k + 1 < STRETCHES {
            self.fit[k + 1]
        } else {
            1.0
        };
        let fit = self.fit[k] + along * (next - self.fit[k]);
        self.at += 1;
        if self.at == whole {
            self.learn(STRETCHES);
        }
        fit
    }
}

/// A sound heard alongside that says where the strikes are: the
/// drums of a mix, say, sent to the side input of whatever is
/// working on the whole mix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransientKey {
    /// The key is only a hint of when and where. A band gives the
    /// strikes no more than the key's own strike would be of it, were
    /// the key in the sound at the level given. Nothing of the key
    /// itself reaches either part. What the hint points at is taken
    /// bed and all, so this is no cleaner than the bands are narrow.
    Hint([f32; 2]),
    /// The key is in the sound, sample for sample, as the drums are
    /// in a mix they were summed into with nothing after. Its own
    /// strikes are the strikes, and the rest is the sound less
    /// those: nothing else in the sound can come with them. Given a
    /// key that is not in the sound like that, the rest will hold
    /// the key's strikes upside down.
    Within([f32; 2]),
}

#[derive(Debug, Clone)]
pub struct TransientSplit {
    reading: Transients,
    // What of the sound could be foretold from what it had been
    // doing: the notes already sounding. It is taken off before
    // the sound is split, so that a strike is parted from what is
    // new and not from the whole.
    ongoing: Ongoing,
    foretells: bool,
    answer: Answer,
    // A reading of what was foretold, band by band, to set beside
    // the reading of the sound.
    told: Transients,
    // A second reading, of what is new. The first, of the sound
    // itself, says where and when something strikes; this one says
    // how much of each band the strike is, now that the notes it
    // fell on are out of the way. What is new is not read for
    // strikes of its own: what is left of a note that is still
    // being learned wobbles, and a wobble is not a strike.
    news: Transients,
    // A reading of the key, where there is one: a sound heard
    // alongside that says where the strikes are.
    key: Transients,
    // The sound itself, as late as the split.
    held: [Wait; 2],
    // The highest the sound reaches within the split's lateness
    // either side of the sample now leaving, on each side: neither
    // part is let stand over it.
    tops: [Most; 2],
    // In the tests, two things in the sound can be followed through
    // the split, each in bands of its own.
    #[cfg(test)]
    others: [Ladder; 2],
    late: usize,
    // The bands, for each side.
    sides: [Ladder; 2],
    // Which of the split's bands each of the reading's bands is in.
    within: [usize; TRANSIENT_BANDS],
    bands: usize,
    // Each band's share for the strikes, opened early and smoothly.
    opens: Vec<Opening>,
    now: usize,
    gains: [f32; MOST],
}

impl TransientSplit {
    /// A split that is no later than `within_ms`. The longer it may
    /// wait, the lower down it can tell one band from the next.
    pub fn new(rate: f32, within_ms: f32) -> Self {
        let reading = Transients::new(rate);
        let centres: Vec<f64> = (0..TRANSIENT_BANDS)
            .map(|b| reading.centre(b) as f64)
            .collect();
        let budget = (within_ms.max(0.0) as f64 * 0.001 * rate as f64) as usize;
        let mut plans = plan(rate as f64, &centres, budget);
        if plans.len() < FEWEST {
            // Asked for less than the top few take, it takes them.
            plans = plan(rate as f64, &centres, usize::MAX);
            plans.truncate(FEWEST);
        }
        let late = plans.last().map_or(0, |low| low.late);
        let bands = plans.len() + 1;
        let mut within = [0; TRANSIENT_BANDS];
        for (b, centre) in centres.iter().enumerate() {
            within[b] = plans.iter().filter(|rung| rung.hz >= *centre).count();
        }
        // A band opens ahead of its strike, for two reasons. The
        // band's own smoothing has spread the strike a little before
        // itself, so the band opens gradually over half the
        // smoothing's wait. And the reading takes a moment to notice
        // a strike, the longer the lower the band, so the band is
        // open in full that long before the reading says so, as far
        // as the split's own wait allows. What is let through early
        // is only what was new in a band about to strike: the notes
        // already sounding there have been foretold and taken out.
        let opens = (0..bands)
            .map(|band| {
                let spread = plans[band.min(plans.len() - 1)].late.div_ceil(2);
                let ramp = spread.clamp(1, late.div_ceil(2));
                let lowest = within.iter().position(|of| *of == band);
                let follows = lowest.map_or(0.0, |b| reading.follows_in(b) * rate);
                let notices = (NOTICES * follows as f64) as usize;
                Opening::new(notices.min(late - ramp), ramp, late)
            })
            .collect();
        Self {
            ongoing: Ongoing::new(
                rate,
                &std::array::from_fn(|b| reading.centre(b)),
                2 + OTHERS,
                2,
            ),
            foretells: true,
            answer: Answer::new(rate, &reading),
            told: Transients::new(rate),
            news: {
                let mut news = Transients::new(rate);
                news.forgets(8.0);
                news
            },
            key: Transients::new(rate),
            held: [Wait::new(late), Wait::new(late)],
            tops: [Most::new(2 * late + 1), Most::new(2 * late + 1)],
            #[cfg(test)]
            others: [Ladder::new(&plans, late), Ladder::new(&plans, late)],
            reading,
            late,
            sides: [Ladder::new(&plans, late), Ladder::new(&plans, late)],
            within,
            bands,
            opens,
            now: 0,
            gains: [0.0; MOST],
        }
    }

    /// How many samples late both parts are.
    pub fn latency(&self) -> usize {
        self.late
    }

    /// How many bands the sound is split in.
    pub fn bands(&self) -> usize {
        self.bands
    }

    /// The share of band `index`, counted from the top, that went to
    /// the strikes at the last sample.
    pub fn gain(&self, index: usize) -> f32 {
        self.gains[index]
    }

    /// The reading the split is steered by, which is `latency()`
    /// samples ahead of the parts.
    pub fn reading(&self) -> &Transients {
        &self.reading
    }

    pub fn set(&mut self, shape: &TransientShape) {
        self.reading.set(shape);
        self.news.set(shape);
        self.key.set(shape);
    }

    pub fn reset(&mut self) {
        self.reading.reset();
        for side in &mut self.sides {
            side.reset();
        }
        self.ongoing.reset();
        self.answer.reset();
        self.told.reset();
        self.news.reset();
        self.key.reset();
        for held in &mut self.held {
            held.reset();
        }
        for top in &mut self.tops {
            top.reset();
        }
        #[cfg(test)]
        for other in &mut self.others {
            other.reset();
        }
        for opening in &mut self.opens {
            opening.reset();
        }
        self.now = 0;
        self.gains = [0.0; MOST];
    }

    // Each band's share by what is new in the sound, given how surely
    // something is striking. A band of the split is one or more of
    // the reading's: its share is theirs, each by its power. What is
    // new says where the strike is and how much of each band it is,
    // since it can see the strike in bands where the sound itself
    // shows only the note the strike fell on.
    #[inline(always)]
    fn by_what_is_new(&self, sure: f32) -> [f32; MOST] {
        let (mut of, mut all) = ([0.0f64; MOST], [0.0f64; MOST]);
        for b in 0..TRANSIENT_BANDS {
            let power = self.news.power(b);
            let share = sure.min(self.news.part(b));
            of[self.within[b]] += power * share as f64;
            all[self.within[b]] += power;
        }
        let mut share = [0.0f32; MOST];
        for band in 0..self.bands {
            if all[band] > 0.0 {
                share[band] = (of[band] / all[band]) as f32;
            }
        }
        share
    }

    // Each band's share by a key: so much of `whole`'s power in the
    // band as the key's strike is, and no more than the key has.
    #[inline(always)]
    fn by_the_key(&self, whole: &Transients) -> [f32; MOST] {
        let (mut of, mut all) = ([0.0f64; MOST], [0.0f64; MOST]);
        for b in 0..TRANSIENT_BANDS {
            let power = whole.power(b);
            of[self.within[b]] += self.key.power(b).min(power) * self.key.part(b) as f64;
            all[self.within[b]] += power;
        }
        let mut share = [0.0f32; MOST];
        for band in 0..self.bands {
            if all[band] > 0.0 {
                share[band] = (of[band] / all[band]) as f32;
            }
        }
        share
    }

    // The most open any band of a reading is: how surely it says
    // something is striking.
    #[inline(always)]
    fn sure(of: &Transients) -> f32 {
        (0..TRANSIENT_BANDS).fold(0.0, |most, b| most.max(of.open(b)))
    }

    // Each band's share for the strikes at the sample now leaving.
    // `key` is whether a key is striking and whether it is within
    // the sound, where there is a key.
    #[inline(always)]
    fn steer(&mut self, striking: bool, key: Option<(bool, bool)>) {
        let share = match key {
            // The sound itself says whether anything is striking.
            None if striking => self.by_what_is_new(Self::sure(&self.reading)),
            // The key's own strikes: each band's share is the key's.
            Some((true, true)) => self.by_the_key(&self.key),
            // A hint says when and where, in place of the sound's
            // own reading. How much is what is new, as without a
            // key, or what the key's strike would be of the band
            // were it in the sound, whichever is more.
            Some((true, false)) => {
                let (new, keys) = (
                    self.by_what_is_new(Self::sure(&self.key)),
                    self.by_the_key(&self.reading),
                );
                std::array::from_fn(|band| new[band].max(keys[band]))
            }
            _ => [0.0; MOST],
        };
        for (band, opening) in self.opens.iter_mut().enumerate() {
            self.gains[band] = opening.next(share[band], self.now);
        }
        self.now += 1;
    }

    pub fn next(&mut self, left: f32, right: f32) -> TransientParts {
        self.step(left, right, [0.0; 2]).0
    }

    /// The same, steered by a key. Going from one kind of key to
    /// another, or to none, is a jump in what the bands are fed:
    /// `reset` first.
    pub fn next_keyed(&mut self, left: f32, right: f32, key: TransientKey) -> TransientParts {
        self.step_keyed(left, right, Some(key), [0.0; 2]).0
    }

    // One sample of the sound, and of two things in it that are
    // followed through it (silence, outside the tests): the two
    // parts, and how much of each thing went to the strikes.
    #[inline(always)]
    fn step(&mut self, left: f32, right: f32, others: [f32; 2]) -> (TransientParts, [f64; 2]) {
        self.step_keyed(left, right, None, others)
    }

    #[inline(always)]
    fn step_keyed(
        &mut self,
        left: f32,
        right: f32,
        key: Option<TransientKey>,
        others: [f32; 2],
    ) -> (TransientParts, [f64; 2]) {
        let sound = [left, right];
        let foretold: [f64; 2] = std::array::from_fn(|side| {
            if self.foretells {
                self.ongoing.foretold(side)
            } else {
                0.0
            }
        });
        let striking = self.reading.next(left, right).most > 0.0;
        // How much of what was foretold is taken to be there: all of
        // it, unless the strikes before this one taught otherwise.
        self.told.next(foretold[0] as f32, foretold[1] as f32);
        let fit = self.answer.next(striking, &self.reading, &self.told);
        // What is new: the sound less what was foretold for it.
        let new: [f64; 2] = std::array::from_fn(|side| sound[side] as f64 - fit * foretold[side]);
        self.news.next(new[0] as f32, new[1] as f32);
        let key_striking = key.map(|key| {
            let (heard, within) = match key {
                TransientKey::Hint(heard) => (heard, false),
                TransientKey::Within(heard) => (heard, true),
            };
            (self.key.next(heard[0], heard[1]).most > 0.0, within)
        });
        self.steer(striking, key_striking);
        // What the bands are fed: what is new in the sound, or the
        // key itself where the key is in the sound.
        let fed = match key {
            Some(TransientKey::Within(heard)) => [heard[0] as f64, heard[1] as f64],
            _ => new,
        };
        let mut parts = TransientParts::default();
        for side in 0..2 {
            let (_, strikes) = self.sides[side].next(fed[side], &self.gains);
            let dry = self.held[side].swap(sound[side] as f64);
            // Neither part may stand over the sound around it. What
            // was foretold can be wrong: a note that stops as a hit
            // lands is foretold to go on, and would come back in the
            // rest where the sound no longer has it. So the rest is
            // kept within the highest the sound reaches nearby, and
            // within that much of the sound itself, which keeps the
            // strikes within it too. Where the foretelling is right
            // this does nothing.
            let top = self.tops[side].next(sound[side].abs(), self.now) as f64;
            // A key that is within the sound is trusted as it is:
            // its strikes are its own, whatever they fell on.
            let free = dry - strikes;
            let rest = if matches!(key, Some(TransientKey::Within(_))) {
                free
            } else {
                free.clamp((dry - top).max(-top), (dry + top).min(top))
            };
            // Untouched, the strikes are exactly what they were.
            let strikes = if rest == free { strikes } else { dry - rest } as f32;
            parts.strikes[side] = strikes;
            // The rest is the sound, as late, less the strikes as
            // they leave: the two sum to the sound.
            parts.rest[side] = (dry - strikes as f64) as f32;
        }
        #[allow(unused_mut)]
        let mut of_others = [0.0; 2];
        #[cfg(test)]
        for (i, other) in self.others.iter_mut().enumerate() {
            let foretold = if self.foretells {
                self.ongoing.foretold(2 + i)
            } else {
                0.0
            };
            of_others[i] = other.next(others[i] as f64 - fit * foretold, &self.gains).1;
        }
        // What the next samples are foretold from: the sound, and
        // which bands are striking in it now.
        let mut struck = [false; TRANSIENT_BANDS];
        if striking {
            for (b, struck) in struck.iter_mut().enumerate() {
                *struck = self.reading.open(b) > 0.0 || self.news.open(b) > 0.0;
            }
        }
        // Nor is anything learned from a band the key strikes in.
        if matches!(key_striking, Some((true, _))) {
            for (b, struck) in struck.iter_mut().enumerate() {
                *struck |= self.key.open(b) > 0.0;
            }
        }
        let mut all = [0.0f32; 2 + OTHERS];
        all[..2].copy_from_slice(&sound);
        all[2..].copy_from_slice(&others[..OTHERS]);
        self.ongoing.next(&all, &struck);
        (parts, of_others)
    }
}

// How many things in a sound can be followed through it: two in the
// tests, none outside them.
const OTHERS: usize = if cfg!(test) { 2 } else { 0 };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transient::made::*;
    use std::f64::consts::PI;

    const WITHIN_MS: f32 = 5.0;

    // Both parts of a sound that is the same on both sides, and how
    // late they are.
    fn split(sound: &[f32]) -> (Vec<f32>, Vec<f32>, usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        made.foretells = foretelling();
        let (mut strikes, mut rest) = (Vec::new(), Vec::new());
        for x in sound {
            let parts = made.next(*x, *x);
            strikes.push(parts.strikes[0]);
            rest.push(parts.rest[0]);
        }
        (strikes, rest, made.latency())
    }

    // What became of a mixture of two things, both sides alike: how
    // much of the first and of the second went to the strikes, each
    // as late as the split, with the split's lateness.
    fn followed(
        first: &[f32],
        second: &[f32],
        shape: &TransientShape,
    ) -> (Vec<f32>, Vec<f32>, usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        made.foretells = foretelling();
        made.set(shape);
        let (mut of_first, mut of_second) = (Vec::new(), Vec::new());
        for (a, b) in first.iter().zip(second) {
            let (_, of) = made.step(a + b, a + b, [*a, *b]);
            of_first.push(of[0] as f32);
            of_second.push(of[1] as f32);
        }
        (of_first, of_second, made.latency())
    }

    // The tables can be printed without the foretelling, to see what
    // it is worth: `FORETELL=0`.
    fn foretelling() -> bool {
        std::env::var("FORETELL").map_or(true, |v| v != "0")
    }

    // How much of `whole` is `part`, which is `late`, between two
    // places in the whole: one power over the other, in dB.
    fn share_db(part: &[f32], whole: &[f32], late: usize, from: usize, to: usize) -> f64 {
        db(energy(&part[from + late..to + late]) / energy(&whole[from..to]))
    }

    // How much of `whole` is not in `part`, the same way.
    fn left_db(part: &[f32], whole: &[f32], late: usize, from: usize, to: usize) -> f64 {
        db(energy(&off(part, whole, late, from, to)) / energy(&whole[from..to]))
    }

    fn energy(sound: &[f32]) -> f64 {
        sound.iter().map(|x| (*x as f64).powi(2)).sum()
    }

    fn db(ratio: f64) -> f64 {
        10.0 * ratio.max(1e-30).log10()
    }

    // `part` less `truth` as late as the split is, between two
    // places in the truth.
    fn off(part: &[f32], truth: &[f32], late: usize, from: usize, to: usize) -> Vec<f32> {
        (from..to).map(|i| part[i + late] - truth[i]).collect()
    }

    #[test]
    fn the_two_parts_sum_to_the_sound_delayed_exactly() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            for within in [1.0, 4.0] {
                let mut made = TransientSplit::new(rate, within);
                let late = made.latency();
                let mut noise = Noise(7);
                let snare = hit(2, 1800.0, 30.0, 0.6, 6_000);
                let n = rate as usize / 2;
                let sound: Vec<[f32; 2]> = (0..n)
                    .map(|i| {
                        let t = i as f64 / rate as f64;
                        let bed = 0.2 * (2.0 * PI * 220.0 * t).sin() as f32;
                        let click = if i % 9_000 == 4_000 { 0.9 } else { 0.0 };
                        let s = snare[i % 6_000] * if (i / 6_000) % 2 == 1 { 1.0 } else { 0.0 };
                        [bed + s + click + 0.05 * noise.next(), bed - 0.7 * s]
                    })
                    .collect();
                let mut worst = 0.0f64;
                let mut moved = 0.0f64;
                for i in 0..n {
                    let parts = made.next(sound[i][0], sound[i][1]);
                    if i < late {
                        continue;
                    }
                    let was = sound[i - late];
                    for (side, was) in was.iter().enumerate() {
                        let sum = parts.strikes[side] as f64 + parts.rest[side] as f64;
                        worst = worst.max((sum - *was as f64).abs());
                        moved = moved.max(parts.strikes[side].abs() as f64);
                    }
                }
                // 140 dB under full.
                assert!(worst <= 1e-7, "{rate} Hz within {within} ms: {worst:e}");
                assert!(moved > 0.1, "{rate} Hz: the strikes hold something");
            }
        }
    }

    #[test]
    fn it_is_as_late_as_it_says_and_no_later_than_asked() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            for within in [1.0f32, 2.0, 4.0, 5.0] {
                let mut made = TransientSplit::new(rate, within);
                let late = made.latency();
                assert!(late > 0);
                assert!(late as f32 <= within * 0.001 * rate, "{rate} {within}");
                for i in 0..2 * late + 10 {
                    let parts = made.next(if i == 0 { 1.0 } else { 0.0 }, 0.0);
                    let sum = parts.strikes[0] as f64 + parts.rest[0] as f64;
                    let want = if i == late { 1.0 } else { 0.0 };
                    assert!((sum - want).abs() < 1e-7, "{rate} {within}: sample {i}");
                }
            }
        }
    }

    #[test]
    fn waiting_longer_it_tells_more_bands_apart() {
        let (short, long) = (
            TransientSplit::new(RATE, 1.0),
            TransientSplit::new(RATE, 4.0),
        );
        assert!(short.bands() >= 4, "{}", short.bands());
        assert!(long.bands() > short.bands());
        assert!(long.latency() > short.latency());
    }

    #[test]
    fn a_steady_tone_is_all_in_the_rest() {
        for hz in [40.0, 110.0, 440.0, 1000.0, 3300.0, 10_000.0] {
            for level in [0.01, 0.1, 1.0] {
                let sound = sine(hz, level, 24_000);
                let (strikes, rest, late) = split(&sound);
                // Its start is a strike. A third of a second on,
                // nothing is.
                assert!(strikes[16_000..].iter().all(|x| *x == 0.0), "{hz} Hz");
                for i in 16_000..24_000 {
                    assert_eq!(rest[i], sound[i - late]);
                }
            }
        }
    }

    #[test]
    fn a_click_on_a_tone_goes_to_the_strikes_and_the_tone_stays() {
        let at = 20_000;
        let bed = sine(440.0, 0.25, 30_000);
        let click = lone(&hit(3, 6000.0, 2.0, 0.6, 2_000), at, 30_000);
        let (of_bed, of_click, late) = followed(&bed, &click, &TransientShape::default());
        // Five milliseconds either side of where it starts.
        let (from, to) = (at - 240, at + 240);
        let left = left_db(&of_click, &click, late, from, to);
        assert!(left <= -20.0, "{left} dB of the click is left in the rest");
        // The tone was foretold and taken out before the split, so
        // next to none of it comes with the click.
        let came = share_db(&of_bed, &bed, late, from, to);
        assert!(came <= -80.0, "{came} dB of the tone came with it");
    }

    #[test]
    fn a_click_of_one_sample_on_a_tone_is_taken_whole() {
        let at = 20_000;
        let bed = sine(440.0, 0.25, 30_000);
        let mut click = vec![0.0f32; 30_000];
        click[at] = 0.8;
        let (of_bed, of_click, late) = followed(&bed, &click, &TransientShape::default());
        let (from, to) = (at - 240, at + 240);
        let left = left_db(&of_click, &click, late, from, to);
        let came = share_db(&of_bed, &bed, late, from, to);
        assert!(left <= -40.0, "{left} dB of the click is left in the rest");
        assert!(came <= -80.0, "{came} dB of the tone came with it");
    }

    #[test]
    fn a_kick_over_a_bass_note_in_its_own_band_is_taken_and_the_bass_is_left() {
        let at = 20_000;
        let bass = sine(55.0, 0.4, 30_000);
        let thud = lone(&kick(0.9, 9_000), at, 30_000);
        let (of_bass, of_kick, late) = followed(&bass, &thud, &TransientShape::default());
        // The 30 ms from where the kick starts.
        let left = left_db(&of_kick, &thud, late, at, at + 1_440);
        let came = share_db(&of_bass, &bass, late, at, at + 1_440);
        assert!(left <= -18.0, "{left} dB of the kick is left in the rest");
        assert!(came <= -50.0, "{came} dB of the bass came with the kick");
    }

    #[test]
    fn a_burst_among_the_notes_of_a_chord_is_taken_and_the_chord_is_left() {
        // Twelve notes from 110 Hz up, and a burst at 300 Hz in the
        // thick of them.
        let n = 48_000;
        let chord: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                (0..12)
                    .map(|k| {
                        let hz = 110.0 * 2f64.powf((k * 7 % 24) as f64 / 12.0 + k as f64 / 5.0);
                        0.04 * (2.0 * PI * hz * t + k as f64).sin()
                    })
                    .sum::<f64>() as f32
            })
            .collect();
        let burst = lone(&hit(3, 300.0, 20.0, 6.0, 4_000), 24_000, n);
        let (of_chord, of_burst, late) = followed(&chord, &burst, &TransientShape::default());
        let (from, to) = (24_000 - 240, 24_000 + 480);
        let left = left_db(&of_burst, &burst, late, from, to);
        let came = share_db(&of_chord, &chord, late, from, to);
        assert!(left <= -18.0, "{left} dB of the burst is left in the rest");
        assert!(came <= -24.0, "{came} dB of the chord came with it");
    }

    #[test]
    fn over_a_note_that_cannot_be_foretold_it_does_no_worse_than_without() {
        // Vibrato, which three hundredths of a second on is not
        // where it was foretold to be: the split falls back on the
        // bands' shares, and is none the worse for having tried.
        let n = 48_000;
        let mut turn = 0.0f64;
        let bed: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                turn += 2.0 * PI * 440.0 * 2f64.powf(0.5 / 12.0 * (2.0 * PI * 6.0 * t).sin())
                    / RATE as f64;
                (0.25 * turn.sin()) as f32
            })
            .collect();
        let click = lone(&hit(3, 6000.0, 2.0, 0.6, 2_000), 24_000, n);
        let (from, to) = (24_000 - 240, 24_000 + 240);
        let split = |foretells: bool| {
            let mut made = TransientSplit::new(RATE, WITHIN_MS);
            made.foretells = foretells;
            let (mut of_bed, mut of_click) = (Vec::new(), Vec::new());
            for (a, b) in bed.iter().zip(&click) {
                let (_, of) = made.step(a + b, a + b, [*a, *b]);
                of_bed.push(of[0] as f32);
                of_click.push(of[1] as f32);
            }
            let late = made.latency();
            (
                left_db(&of_click, &click, late, from, to),
                share_db(&of_bed, &bed, late, from, to),
            )
        };
        let ((left, came), (left_without, came_without)) = (split(true), split(false));
        assert!(
            left <= left_without + 1.0,
            "{left} dB left, {left_without} without"
        );
        assert!(
            came <= came_without + 1.0,
            "{came} dB came, {came_without} without"
        );
    }

    #[test]
    fn nothing_of_a_strike_is_heard_ahead_of_it() {
        for (bed_hz, hz, ms) in [
            (440.0, 6000.0, 2.0),
            (110.0, 1800.0, 30.0),
            (880.0, 300.0, 40.0),
        ] {
            let at = 20_000;
            let bed = sine(bed_hz, 0.25, 30_000);
            // As loud as the bed, whatever its pitch.
            let strike = hit(5, hz, ms, 1.0, 4_000);
            let level = (0.03 * 4_000.0 / energy(&strike)).sqrt() as f32;
            let strike: Vec<f32> = strike.iter().map(|x| x * level * 4.0).collect();
            let sound = mixed(&[(&bed, 0), (&strike, at)], 30_000);
            let (strikes, _, late) = split(&sound);
            // The most the strikes hold in any millisecond, and the
            // most in any from 20 ms to 2 ms before the strike.
            let most = |from: usize, to: usize| {
                (from..to - 48)
                    .map(|i| energy(&strikes[i..i + 48]))
                    .fold(0.0f64, f64::max)
            };
            let (peak, ahead) = (
                most(at + late, at + late + 4_000),
                most(at + late - 960, at + late - 96 + 48),
            );
            assert!(peak > 0.0, "a strike at {hz} Hz is found");
            assert!(
                db(ahead / peak) <= -40.0,
                "a strike at {hz} Hz over {bed_hz}: {} dB ahead of it",
                db(ahead / peak)
            );
        }
    }

    #[test]
    fn the_same_sound_forty_decibels_down_splits_the_same() {
        let bed = sine(220.0, 0.3, 48_000);
        let snare = hit(11, 1800.0, 30.0, 0.8, 9_000);
        let sound = mixed(&[(&bed, 0), (&snare, 12_000), (&snare, 30_000)], 48_000);
        let quiet: Vec<f32> = sound.iter().map(|x| x * 0.01).collect();
        let (loud, soft) = (split(&sound), split(&quiet));
        for (name, a, b) in [("strikes", &loud.0, &soft.0), ("rest", &loud.1, &soft.1)] {
            let apart = db(energy(&b[4_800..]) * 1e4 / energy(&a[4_800..]));
            assert!(apart.abs() <= 0.1, "the {name} are {apart} dB apart");
        }
    }

    #[test]
    fn each_part_keeps_the_sound_where_it_was_between_the_sides() {
        let bed = sine(330.0, 0.2, 24_000);
        let snare = hit(51, 2000.0, 30.0, 0.7, 6_000);
        let sound = mixed(&[(&bed, 0), (&snare, 12_000)], 24_000);
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let mut heard = 0.0f32;
        for x in &sound {
            // The same sound, twice as loud on the left.
            let parts = made.next(*x, 0.5 * x);
            for part in [parts.strikes, parts.rest] {
                assert!((part[1] - 0.5 * part[0]).abs() <= 1e-6, "{part:?}");
            }
            heard = heard.max(parts.strikes[0].abs());
        }
        assert!(heard > 0.1, "the snare is in the strikes");
    }

    #[test]
    fn vibrato_tremolo_and_a_sweep_stay_in_the_rest() {
        let n = 96_000;
        let glide = |f: &dyn Fn(f64) -> f64| -> Vec<f32> {
            let mut at = 0.0f64;
            (0..n)
                .map(|i| {
                    at += 2.0 * PI * f(i as f64 / RATE as f64) / RATE as f64;
                    (0.5 * at.sin()) as f32
                })
                .collect()
        };
        let vibrato = glide(&|t| 440.0 * 2f64.powf(0.5 / 12.0 * (2.0 * PI * 6.0 * t).sin()));
        let tremolo: Vec<f32> = sine(440.0, 0.5, n)
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let t = i as f64 / RATE as f64;
                (*x as f64 * 10f64.powf(-3.0 / 20.0 * (1.0 + (2.0 * PI * 6.0 * t).sin()))) as f32
            })
            .collect();
        let sweep = glide(&|t| 60.0 * 2f64.powf(5.0 * t.min(1.6)));
        for (name, sound) in [
            ("vibrato", vibrato),
            ("tremolo", tremolo),
            ("a sweep", sweep),
        ] {
            let (strikes, _, _) = split(&sound);
            let came = db(energy(&strikes[14_400..]) / energy(&sound[14_400..]));
            assert!(came <= -30.0, "{name}: {came} dB of it is in the strikes");
        }
    }

    #[test]
    fn a_kick_goes_to_the_strikes_and_more_of_its_body_the_longer_a_strike_lasts() {
        let sound = lone(&kick(0.9, 12_000), 4_800, 24_000);
        let kept = |length_ms: f32| {
            let shape = TransientShape {
                length_ms,
                ..TransientShape::default()
            };
            let (strikes, _, late) = split_with(&sound, &shape);
            // The quarter of a second it lasts.
            energy(&strikes[4_800 + late..16_800 + late]) / energy(&sound[4_800..16_800])
        };
        let (short, long) = (kept(15.0), kept(30.0));
        assert!(short >= 0.6, "{short} of the kick is in the strikes");
        assert!(
            long >= 0.8,
            "{long} of the kick with a strike twice as long"
        );
    }

    #[test]
    fn a_hat_over_a_bass_note_is_taken_and_the_bass_is_left() {
        let at = 20_000;
        let bass = sine(55.0, 0.9, 30_000);
        let hat = lone(&hit(41, 9000.0, 10.0, 0.05, 3_000), at, 30_000);
        let (of_bass, of_hat, late) = followed(&bass, &hat, &TransientShape::default());
        // The hat's strike is its first 5 ms; the 20 ms it is loud
        // for is where the bass could come with it.
        let left = left_db(&of_hat, &hat, late, at, at + 240);
        let came = share_db(&of_bass, &bass, late, at, at + 960);
        assert!(
            left <= -15.0,
            "{left} dB of the hat's strike is left in the rest"
        );
        assert!(came <= -60.0, "{came} dB of the bass came with the hat");
    }

    #[test]
    fn a_longer_length_takes_more_of_a_hit_as_it_dies_away() {
        let at = 20_000;
        let bass = sine(55.0, 0.9, 30_000);
        let hat = lone(&hit(41, 9000.0, 10.0, 0.05, 3_000), at, 30_000);
        let left = |length_ms: f32| {
            let shape = TransientShape {
                length_ms,
                ..TransientShape::default()
            };
            let (_, of_hat, late) = followed(&bass, &hat, &shape);
            // All of the 30 ms it lasts.
            left_db(&of_hat, &hat, late, at, at + 1_440)
        };
        let (short, long) = (left(15.0), left(60.0));
        assert!(long <= short - 6.0, "{short} dB left, then {long}");
    }

    // How far a part is from what it should be, as the ratio of the
    // truth to what is wrong, in dB: more is better.
    fn true_to(part: &[f32], truth: &[f32], late: usize, from: usize) -> f64 {
        let to = truth.len() - late;
        db(energy(&truth[from..to]) / energy(&off(part, truth, late, from, to)))
    }

    #[test]
    fn hits_on_a_chord_come_apart_from_it() {
        let (chord, hits, starts) = chord_and_hits();
        let (of_chord, of_hits, late) = followed(&chord, &hits, &TransientShape::default());
        let n = chord.len() - late;
        let came = share_db(&of_chord, &chord, late, 9_600, n);
        assert!(came <= -35.0, "{came} dB of the chord is in the strikes");
        // Each hit's first 5 ms.
        for at in starts {
            let left = left_db(&of_hits, &hits, late, at, at + 240);
            assert!(left <= -7.0, "the hit at {at}: {left} dB of it is left");
        }
    }

    // A limiter is fed mixes that have been pushed already: turned
    // up into another limiter, so that the hits no longer stand
    // clear and everything under a hit is pulled down as it lands.
    // The hits are still struck at and still mostly taken. The chord
    // is not kept out as it is in a mix left alone (42 dB there, 19
    // here): what was foretold for it is louder than what arrives
    // once the mix is pulled down, and the difference goes to the
    // strikes. These are what it does today, held so it gets no
    // worse; `docs/transients.md`, step 6, is to make it better.
    #[test]
    fn hits_on_a_chord_pushed_into_a_limiter_still_come_apart_from_it() {
        let (chord, hits, starts) = chord_and_hits();
        for push in [6.0, 12.0, 18.0] {
            let (chord, hits) = pushed(&chord, &hits, push);
            let mut made = TransientSplit::new(RATE, WITHIN_MS);
            made.foretells = foretelling();
            let late = made.latency();
            let (mut of_chord, mut of_hits, mut struck) = (Vec::new(), Vec::new(), Vec::new());
            for (a, b) in chord.iter().zip(&hits) {
                let (_, of) = made.step(a + b, a + b, [*a, *b]);
                of_chord.push(of[0] as f32);
                of_hits.push(of[1] as f32);
                struck.push((0..TRANSIENT_BANDS).any(|band| made.reading.open(band) > 0.0));
            }
            let n = chord.len() - late;
            let came = share_db(&of_chord, &chord, late, 9_600, n);
            let mut worst = f64::MIN;
            for at in &starts {
                // The reading strikes within 15 ms of every hit.
                assert!(
                    struck[*at..*at + 720].iter().any(|s| *s),
                    "pushed {push} dB: the hit at {at} was not struck at"
                );
                worst = worst.max(left_db(&of_hits, &hits, late, *at, *at + 240));
            }
            assert!(
                came <= -17.0,
                "pushed {push} dB: {came} dB of the chord is in the strikes"
            );
            assert!(
                worst <= -6.0,
                "pushed {push} dB: {worst} dB of a hit's first 5 ms is left"
            );
        }
    }

    // A mixture of two things split by a key: how much of each went
    // to the strikes, and how late.
    fn hinted(first: &[f32], second: &[f32], key: &[f32]) -> (Vec<f32>, Vec<f32>, usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        made.foretells = foretelling();
        let (mut of_first, mut of_second) = (Vec::new(), Vec::new());
        for ((a, b), k) in first.iter().zip(second).zip(key) {
            let key = Some(TransientKey::Hint([*k, *k]));
            let (_, of) = made.step_keyed(a + b, a + b, key, [*a, *b]);
            of_first.push(of[0] as f32);
            of_second.push(of[1] as f32);
        }
        (of_first, of_second, made.latency())
    }

    // The case a key is for: a mix pushed until its hits no longer
    // stand clear, and the hits alone, heard alongside, to say where
    // they are.
    #[test]
    fn a_hint_in_a_pushed_mix_takes_the_hits_and_keeps_most_of_the_chord_out() {
        let (chord, hits, starts) = chord_and_hits();
        let (chord, hits) = pushed(&chord, &hits, 12.0);
        let (of_chord, of_hits, late) = hinted(&chord, &hits, &hits);
        let came = share_db(&of_chord, &chord, late, 9_600, chord.len() - late);
        // With no key, 19 dB of the chord is kept out and 10.5 dB of
        // the worst hit's first 5 ms is taken. A hint takes a little
        // more of the hits and lets a little more of the chord come:
        // it is a hint, and the bands are as wide as they were.
        assert!(came <= -15.5, "{came} dB of the chord is in the strikes");
        for at in starts {
            let left = left_db(&of_hits, &hits, late, at, at + 240);
            assert!(left <= -10.0, "the hit at {at}: {left} dB of it is left");
        }
    }

    // The strikes of a key that is within the sound.
    fn within(sound: &[f32], key: &[f32]) -> (Vec<f32>, Vec<f32>, usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let (mut strikes, mut rest) = (Vec::new(), Vec::new());
        for (x, k) in sound.iter().zip(key) {
            let parts = made.next_keyed(*x, *x, TransientKey::Within([*k, *k]));
            strikes.push(parts.strikes[0]);
            rest.push(parts.rest[0]);
        }
        (strikes, rest, made.latency())
    }

    #[test]
    fn a_key_within_the_sound_has_its_strikes_taken_out_and_nothing_else() {
        let (chord, hits, starts) = chord_and_hits();
        let (chord, hits) = pushed(&chord, &hits, 12.0);
        let mix: Vec<f32> = chord.iter().zip(&hits).map(|(a, b)| a + b).collect();
        let (strikes, rest, late) = within(&mix, &hits);
        // The strikes are the same whatever the hits fell on: none
        // of the chord is in them.
        let (alone, _, _) = within(&hits, &hits);
        let apart = strikes
            .iter()
            .zip(&alone)
            .fold(0.0f32, |most, (a, b)| most.max((a - b).abs()));
        assert!(
            apart == 0.0,
            "the strikes differ by {apart} with the chord there"
        );
        // And every hit is taken as it would be with nothing under
        // it: 18 dB of its first 5 ms or more, where the mix alone
        // gives up 10.5 of the worst.
        for at in starts {
            let left = left_db(&strikes, &hits, late, at, at + 240);
            assert!(left <= -16.0, "the hit at {at}: {left} dB of it is left");
        }
        for i in late..mix.len() {
            let sum = strikes[i] as f64 + rest[i] as f64;
            assert!((sum - mix[i - late] as f64).abs() < 1e-6);
        }
    }

    #[test]
    fn a_silent_key_lets_nothing_strike() {
        let (chord, hits, _) = chord_and_hits();
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let late = made.latency();
        let mut rests = Vec::new();
        for (a, b) in chord.iter().zip(&hits) {
            let key = if rests.len() % 2 == 0 {
                TransientKey::Hint([0.0; 2])
            } else {
                TransientKey::Within([0.0; 2])
            };
            let parts = made.next_keyed(a + b, a - b, key);
            assert_eq!(parts.strikes, [0.0; 2]);
            rests.push(parts.rest);
        }
        for i in late..chord.len() {
            let (a, b) = (chord[i - late], hits[i - late]);
            assert_eq!(rests[i], [a + b, a - b]);
        }
    }

    #[test]
    fn the_two_parts_of_a_keyed_split_sum_to_the_sound_delayed() {
        let (chord, hits, _) = chord_and_hits();
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let late = made.latency();
        let mut sums = Vec::new();
        let mut any = 0.0f32;
        for (a, b) in chord.iter().zip(&hits) {
            let parts = made.next_keyed(a + b, a + 0.5 * b, TransientKey::Hint([*b, 0.5 * b]));
            any = any.max(parts.strikes[0].abs());
            sums.push([
                parts.strikes[0] as f64 + parts.rest[0] as f64,
                parts.strikes[1] as f64 + parts.rest[1] as f64,
            ]);
        }
        assert!(any > 0.05, "the key took nothing: {any}");
        for i in late..chord.len() {
            let (a, b) = (chord[i - late] as f64, hits[i - late] as f64);
            assert!((sums[i][0] - (a + b)).abs() < 1e-6);
            assert!((sums[i][1] - (a + 0.5 * b)).abs() < 1e-6);
        }
    }

    // How far a part goes over the sound around it: the most any
    // sample of it stands over the highest the sound itself reaches
    // within the split's own lateness either side, as a ratio.
    fn over_the_sound(part: &[f32], sound: &[f32], late: usize) -> f32 {
        let mut worst = 0.0f32;
        for i in 2 * late..sound.len() {
            let around = sound[i - 2 * late..=i]
                .iter()
                .fold(0.0f32, |most, x| most.max(x.abs()));
            worst = worst.max(part[i].abs() - around);
        }
        worst
    }

    // A note the split expects to go on, that stops or is pulled
    // down just as a hit lands, was once given back to the rest
    // where the sound no longer had it: the rest peaked over the
    // sound it was split from. Found on a finished mix, at a Length
    // of 60 ms. Neither part may ever stand over the sound around
    // it, whatever was foretold.
    #[test]
    fn neither_part_is_ever_over_the_sound_around_it() {
        let n = 48_000;
        let shape = TransientShape {
            length_ms: 60.0,
            ..TransientShape::default()
        };
        for (name, after) in [
            ("stops", 0.0f32),
            ("is pulled down", 0.2),
            ("turns over", -1.0),
        ] {
            for at in [24_000usize, 24_137, 24_301] {
                let bass = sine(70.0, 0.8, n);
                let mut sound: Vec<f32> = bass
                    .iter()
                    .enumerate()
                    .map(|(i, x)| if i < at { *x } else { after * x })
                    .collect();
                for (i, x) in hit(3, 1500.0, 20.0, 0.5, 4_000).iter().enumerate() {
                    sound[at + i] += x;
                }
                let (strikes, rest, late) = split_with(&sound, &shape);
                for (part, of) in [(&rest, "the rest"), (&strikes, "the strikes")] {
                    let over = over_the_sound(part, &sound, late);
                    assert!(
                        over <= 1e-6,
                        "a note that {name} at {at}: {of} is {over} over the sound"
                    );
                }
            }
        }
    }

    // A mix that was pushed pulls its bed down at every hit, and
    // does so every time. Once a few hits have shown how, what was
    // foretold is taken down as far before it is taken off.
    #[test]
    fn a_pushed_mix_is_parted_better_once_its_hits_have_been_heard() {
        let (chord, hits, starts) = chord_and_hits();
        let (chord, hits) = pushed(&chord, &hits, 12.0);
        let (of_chord, of_hits, late) = followed(&chord, &hits, &TransientShape::default());
        // From the ninth hit on.
        let from = starts[8] - 480;
        let came = share_db(&of_chord, &chord, late, from, chord.len() - late);
        let mut worst = f64::MIN;
        for at in &starts[8..] {
            worst = worst.max(left_db(&of_hits, &hits, late, *at, *at + 240));
        }
        // Before the hits had been heard it was 19 dB, and 12.5.
        assert!(came <= -21.5, "{came} dB of the chord is in the strikes");
        assert!(worst <= -10.0, "{worst} dB of a hit's first 5 ms is left");
    }

    // A bass pulled down 12 dB at each kick and let back over 80 ms,
    // as a compressor keyed from the kick does it.
    #[test]
    fn a_bass_that_ducks_at_every_kick_is_left_out_of_the_strikes() {
        let n = 5 * RATE as usize;
        let hit = kick(0.9, 12_000);
        let starts: Vec<usize> = (0..11).map(|k| 14_000 + k * 19_200).collect();
        let kicks = mixed(
            &starts
                .iter()
                .map(|at| (hit.as_slice(), *at))
                .collect::<Vec<_>>(),
            n,
        );
        let note: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                (1..=6)
                    .map(|h| 0.4 / h as f64 * (2.0 * PI * 110.3 * h as f64 * t + h as f64).sin())
                    .sum::<f64>() as f32
            })
            .collect();
        let bass: Vec<f32> = note
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let since = starts.iter().rev().find(|at| **at <= i).map(|at| i - at);
                let down = since.map_or(0.0, |d| 12.0 * (-(d as f64) / (0.08 * RATE as f64)).exp());
                x * 10f64.powf(-down / 20.0) as f32
            })
            .collect();
        let (of_bass, _, late) = followed(&bass, &kicks, &TransientShape::default());
        let (mut come, mut under) = (0.0, 0.0);
        for at in &starts[8..] {
            come += energy(&of_bass[at + late..at + 1_440 + late]);
            under += energy(&bass[*at..at + 1_440]);
        }
        let came = db(come / under);
        // With nothing learned, more of the bass came with the kicks
        // than there was bass: what was foretold stood 12 dB over
        // what arrived, and the difference went to the strikes.
        assert!(came <= -10.0, "{came} dB of the bass came with the kicks");
    }

    #[test]
    fn silence_in_is_silence_in_both_parts() {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        for _ in 0..4_800 {
            assert_eq!(made.next(0.0, 0.0), TransientParts::default());
        }
        let snare = hit(71, 2000.0, 20.0, 0.8, 4_800);
        let mut heard = 0.0f32;
        for x in &snare {
            heard = heard.max(made.next(*x, *x).strikes[0].abs());
        }
        assert!(heard > 0.1);
        let mut last = TransientParts::default();
        for _ in 0..48_000 {
            last = made.next(0.0, 0.0);
        }
        assert_eq!(last, TransientParts::default());
    }

    #[test]
    fn reset_it_is_as_new() {
        let snare = hit(81, 2000.0, 20.0, 0.8, 4_800);
        let (mut used, mut fresh) = (
            TransientSplit::new(RATE, WITHIN_MS),
            TransientSplit::new(RATE, WITHIN_MS),
        );
        for x in &snare {
            used.next(*x, -*x);
        }
        used.reset();
        for x in &snare {
            assert_eq!(used.next(*x, -*x), fresh.next(*x, -*x));
        }
    }
    fn split_with(sound: &[f32], shape: &TransientShape) -> (Vec<f32>, Vec<f32>, usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        made.foretells = foretelling();
        made.set(shape);
        let (mut strikes, mut rest) = (Vec::new(), Vec::new());
        for x in sound {
            let parts = made.next(*x, *x);
            strikes.push(parts.strikes[0]);
            rest.push(parts.rest[0]);
        }
        (strikes, rest, made.latency())
    }

    // What it does to played sound, where there is some to hand: the
    // drums of a recording, and everything else in it, as two files
    // of one side each at 48 kHz, 32 bit floats, in the directory
    // `PLAYED` names (`drums.f32` and `rest.f32`). None is kept here.
    // The same again pushed into a limiter, as a mix is that reaches
    // one: louder, flatter, its hits no longer standing clear.
    // `PLAYED=/dir cargo test --release -p kit-dsp what_the_split_does_to_played_sound -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_split_does_to_played_sound() {
        let Some((drums, rest)) = played() else {
            println!("no played sound: set PLAYED");
            return;
        };
        // Where the hits are, and what the key is, are the drums
        // themselves unless the recording says otherwise. A key of
        // its own is not pushed with the mix: only the first lines,
        // of the mix as recorded, mean anything with one.
        let starts = onsets(&played_too("hits.f32").unwrap_or(drums.clone()));
        let own_key = played_too("key.f32");
        println!(
            "{} drum hits found in {:.1} s",
            starts.len(),
            drums.len() as f32 / RATE
        );
        println!(
            "each line: peak over mean of the mix (dB) | hits the reading struck at, strikes a second away from any hit | over a hit's first 10 ms, the middle hit of them all: drums left in the rest, the rest come with the strikes (dB) | over the whole: left, come"
        );
        for push in [None, Some(6.0), Some(12.0), Some(18.0)] {
            let (drums, rest) = match push {
                Some(db) => pushed(&drums, &rest, db),
                None => (drums.clone(), rest.clone()),
            };
            let mix: Vec<f32> = drums.iter().zip(&rest).map(|(a, b)| a + b).collect();
            let peak = mix.iter().fold(0.0f32, |most, x| most.max(x.abs())) as f64;
            let crest = db(peak * peak * mix.len() as f64 / energy(&mix));
            match push {
                Some(db) => println!("pushed {db} dB into a limiter: {crest:.1}"),
                None => println!("as recorded: {crest:.1}"),
            }
            let key_of = |i: usize, drum: f32| own_key.as_ref().map_or(drum, |key| key[i]);
            for (length, keyed) in [(15.0f32, 0), (60.0, 0), (15.0, 1), (15.0, 2)] {
                let mut made = TransientSplit::new(RATE, WITHIN_MS);
                made.foretells = foretelling();
                made.set(&TransientShape {
                    length_ms: length,
                    ..TransientShape::default()
                });
                let late = made.latency();
                let (mut of_rest, mut of_drums) = (Vec::new(), Vec::new());
                // Where the reading starts to strike.
                let (mut struck, mut was) = (Vec::new(), false);
                for (i, (a, b)) in rest.iter().zip(&drums).enumerate() {
                    // Keyed, the drums themselves say where they are.
                    let k = key_of(i, *b);
                    let key = match keyed {
                        1 => Some(TransientKey::Hint([k, k])),
                        2 => Some(TransientKey::Within([k, k])),
                        _ => None,
                    };
                    let (parts, of) = made.step_keyed(a + b, a + b, key, [*a, *b]);
                    if keyed == 2 {
                        // The strikes are the key's and nothing
                        // else: all of them are counted as the
                        // drums', right or wrong.
                        of_rest.push(0.0);
                        of_drums.push(parts.strikes[0]);
                    } else {
                        of_rest.push(of[0] as f32);
                        of_drums.push(of[1] as f32);
                    }
                    let is = (0..TRANSIENT_BANDS).any(|band| made.reading.open(band) > 0.0);
                    if is && !was {
                        struck.push(i);
                    }
                    was = is;
                }
                let (from, to) = (12_000, drums.len() - late);
                let hits: Vec<usize> = starts
                    .iter()
                    .copied()
                    .filter(|at| *at >= from && *at + 480 < to)
                    .collect();
                // A hit is struck at if the reading starts within
                // 2 ms before it and 15 ms after.
                let heard = hits
                    .iter()
                    .filter(|at| struck.iter().any(|s| *s + 96 >= **at && *s <= **at + 720))
                    .count();
                let away = struck
                    .iter()
                    .filter(|s| **s >= from && **s < to)
                    .filter(|s| {
                        !starts
                            .iter()
                            .any(|at| **s + 240 >= *at && **s <= *at + 2_880)
                    })
                    .count();
                // Hit by hit, and the middle one of them: one loud
                // hit does not speak for the rest.
                let mut left: Vec<f64> = hits
                    .iter()
                    .map(|at| left_db(&of_drums, &drums, late, *at, *at + 480))
                    .collect();
                let mut come: Vec<f64> = hits
                    .iter()
                    .map(|at| share_db(&of_rest, &rest, late, *at, *at + 480))
                    .collect();
                println!(
                    "  {length} ms{} | {heard} of {}, {:.1} | {:.1}, {:.1} | {:.1}, {:.1}",
                    ["", ", the drums as a hint", ", the drums as a key within"][keyed],
                    hits.len(),
                    away as f32 * RATE / (to - from) as f32,
                    middle(&mut left),
                    middle(&mut come),
                    left_db(&of_drums, &drums, late, from, to),
                    share_db(&of_rest, &rest, late, from, to),
                );
                // For a closer look outside: what went to the
                // strikes of each, as late as the split is.
                if let (Ok(dir), None, 0) = (std::env::var("PLAYED_OUT"), push, keyed) {
                    for (name, part) in [("rest", &of_rest), ("drums", &of_drums)] {
                        let bytes: Vec<u8> =
                            part[late..].iter().flat_map(|x| x.to_le_bytes()).collect();
                        let path =
                            std::path::Path::new(&dir).join(format!("of_{name}_{length}.f32"));
                        std::fs::write(path, bytes).ok();
                    }
                }
            }
        }
    }

    // What it does, beyond what the tests hold it to: the table in
    // `docs/transients.md`.
    // `cargo test --release -p kit-dsp what_the_split_does -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_split_does() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            for within in [1.0, 2.0, 5.0] {
                let made = TransientSplit::new(rate, within);
                println!(
                    "at {rate} within {within} ms: {} samples late ({:.2} ms), {} bands",
                    made.latency(),
                    made.latency() as f32 * 1000.0 / rate,
                    made.bands()
                );
            }
        }
        let lengths = [15.0f32, 30.0, 60.0];
        let shape = |length_ms: f32| TransientShape {
            length_ms,
            ..TransientShape::default()
        };
        let at = 20_000;
        println!(
            "a click on a 440 Hz tone, 5 ms either side: left in the rest, tone come with it (dB)"
        );
        let bed = sine(440.0, 0.25, 30_000);
        let mut one = vec![0.0f32; 4];
        one[0] = 0.8;
        for (name, click) in [
            ("a burst at 6 kHz", hit(3, 6000.0, 2.0, 0.6, 2_000)),
            ("a burst at 1.5 kHz", hit(3, 1500.0, 4.0, 1.5, 2_000)),
            ("one sample", one),
        ] {
            let click = lone(&click, at, 30_000);
            let (of_bed, of_click, late) = followed(&bed, &click, &shape(15.0));
            let (from, to) = (at - 240, at + 240);
            println!(
                "  {name}: {:.1}, {:.1}",
                left_db(&of_click, &click, late, from, to),
                share_db(&of_bed, &bed, late, from, to)
            );
        }
        println!(
            "a burst at 6 kHz, and at 300 Hz, on other beds: left of it, bed come with it (dB)"
        );
        let n = 48_000;
        let glide = |f: &dyn Fn(f64) -> f64, level: &dyn Fn(f64) -> f64| -> Vec<f32> {
            let mut turn = 0.0f64;
            (0..n)
                .map(|i| {
                    let t = i as f64 / RATE as f64;
                    turn += 2.0 * PI * f(t) / RATE as f64;
                    (level(t) * turn.sin()) as f32
                })
                .collect()
        };
        let mut hiss = Noise(17);
        let beds: Vec<(&str, Vec<f32>)> = vec![
            ("a steady tone at 440 Hz", glide(&|_| 440.0, &|_| 0.25)),
            (
                "the same with vibrato, 6 Hz, half a semitone",
                glide(
                    &|t| 440.0 * 2f64.powf(0.5 / 12.0 * (2.0 * PI * 6.0 * t).sin()),
                    &|_| 0.25,
                ),
            ),
            (
                "the same with tremolo, 6 Hz, 6 dB",
                glide(&|_| 440.0, &|t| {
                    0.25 * 10f64.powf(-3.0 / 20.0 * (1.0 + (2.0 * PI * 6.0 * t).sin()))
                }),
            ),
            (
                "a note dying away, a third in 200 ms",
                glide(&|_| 440.0, &|t| 0.5 * (-t / 0.2).exp()),
            ),
            (
                "a tone gliding an octave a second",
                glide(&|t| 220.0 * 2f64.powf(t), &|_| 0.25),
            ),
            (
                "a chord of twelve notes",
                (0..n)
                    .map(|i| {
                        let t = i as f64 / RATE as f64;
                        (0..12)
                            .map(|k| {
                                let hz =
                                    110.0 * 2f64.powf((k * 7 % 24) as f64 / 12.0 + k as f64 / 5.0);
                                0.04 * (2.0 * PI * hz * t + k as f64).sin()
                            })
                            .sum::<f64>() as f32
                    })
                    .collect(),
            ),
            ("steady noise", (0..n).map(|_| 0.1 * hiss.next()).collect()),
        ];
        for (name, bed) in &beds {
            let mut row = format!("  {name}:");
            for (hz, ms, level) in [(6000.0, 2.0, 0.6), (300.0, 20.0, 6.0)] {
                let click = lone(&hit(3, hz, ms, level, 4_000), 24_000, n);
                let (of_bed, of_click, late) = followed(bed, &click, &shape(15.0));
                let (from, to) = (24_000 - 240, 24_000 + 480);
                row += &format!(
                    " {:.1}, {:.1} |",
                    left_db(&of_click, &click, late, from, to),
                    share_db(&of_bed, bed, late, from, to)
                );
            }
            println!("{row}");
        }
        // One stretch of noise says little: twelve of them.
        let mut sums = [0.0f64; 4];
        for seed in 0..12u64 {
            let mut hiss = Noise(100 + seed);
            let bed: Vec<f32> = (0..n).map(|_| 0.1 * hiss.next()).collect();
            for (j, (hz, ms, level)) in [(6000.0, 2.0, 0.6), (300.0, 20.0, 6.0)]
                .into_iter()
                .enumerate()
            {
                let click = lone(&hit(3 + seed, hz, ms, level, 4_000), 24_000, n);
                let (of_bed, of_click, late) = followed(&bed, &click, &shape(15.0));
                let (from, to) = (24_000 - 240, 24_000 + 480);
                sums[2 * j] += left_db(&of_click, &click, late, from, to) / 12.0;
                sums[2 * j + 1] += share_db(&of_bed, &bed, late, from, to) / 12.0;
            }
        }
        println!(
            "  steady noise, twelve times over: {:.1}, {:.1} | {:.1}, {:.1} |",
            sums[0], sums[1], sums[2], sums[3]
        );
        println!(
            "a hat 25 dB under a bass note, by length: left of its first 5 ms, of its 30 ms, bass come with it"
        );
        let bass = sine(55.0, 0.9, 30_000);
        let hat = lone(&hit(41, 9000.0, 10.0, 0.05, 3_000), at, 30_000);
        for length in lengths {
            let (of_bass, of_hat, late) = followed(&bass, &hat, &shape(length));
            println!(
                "  {length} ms: {:.1}, {:.1}, {:.1}",
                left_db(&of_hat, &hat, late, at, at + 240),
                left_db(&of_hat, &hat, late, at, at + 1_440),
                share_db(&of_bass, &bass, late, at, at + 960)
            );
        }
        println!("a kick alone, by length: how much of its power is in the strikes");
        let sound = lone(&kick(0.9, 12_000), 4_800, 24_000);
        for length in lengths {
            let (strikes, _, late) = split_with(&sound, &shape(length));
            let kept =
                energy(&strikes[4_800 + late..16_800 + late]) / energy(&sound[4_800..16_800]);
            println!("  {length} ms: {kept:.2}");
        }
        println!(
            "a kick over a bass note at 55 Hz, by length: kick left (first 30 ms), bass come with it"
        );
        let low = sine(55.0, 0.4, 30_000);
        let thud = lone(&kick(0.9, 9_000), at, 30_000);
        for length in lengths {
            let (of_bass, of_kick, late) = followed(&low, &thud, &shape(length));
            println!(
                "  {length} ms: {:.1}, {:.1}",
                left_db(&of_kick, &thud, late, at, at + 1_440),
                share_db(&of_bass, &low, late, at, at + 1_440)
            );
        }
        println!(
            "a note at 1 kHz swelling in over a 220 Hz one: how much of its power goes to the strikes"
        );
        for ms in [3.0, 10.0, 30.0, 100.0, 300.0] {
            let n = 48_000;
            let under: Vec<f32> = sine(220.0, 0.2, n);
            let swell: Vec<f32> = (0..n)
                .map(|i| {
                    let t = i as f64 / RATE as f64;
                    let since = (t - 0.4) * 1000.0;
                    let up = match since {
                        x if x <= 0.0 => 0.0,
                        x if x >= ms => 1.0,
                        x => 0.5 - 0.5 * (PI * x / ms).cos(),
                    };
                    (0.3 * up * (2.0 * PI * 1000.0 * (t - 0.4)).sin()) as f32
                })
                .collect();
            let (_, of_swell, late) = followed(&under, &swell, &shape(15.0));
            // The half second from where it starts.
            println!(
                "  over {ms} ms: {:.1} dB",
                share_db(&of_swell, &swell, late, 19_200, 43_200)
            );
        }
        println!("kicks, snares and hats on a chord, by length: the chord in the strikes;");
        println!("left of each kind's first 10 ms; how true the rest is to the chord and");
        println!("the strikes to the hits, with what they were before in brackets");
        let (chord, hits, starts) = chord_and_hits();
        let sound: Vec<f32> = chord.iter().zip(&hits).map(|(a, b)| a + b).collect();
        for length in lengths {
            let (of_chord, of_hits, late) = followed(&chord, &hits, &shape(length));
            let (strikes, rest, _) = split_with(&sound, &shape(length));
            let n = sound.len() - late;
            let mut left = [0.0f64; 3];
            let mut count = [0.0f64; 3];
            for (k, at) in starts.iter().enumerate() {
                left[k % 3] += left_db(&of_hits, &hits, late, *at, at + 480);
                count[k % 3] += 1.0;
            }
            println!(
                "  {length} ms: {:.1} dB | kick {:.1} snare {:.1} hat {:.1} dB | chord {:.1} ({:.1}) hits {:.1} ({:.1})",
                share_db(&of_chord, &chord, late, 9_600, n),
                left[0] / count[0],
                left[1] / count[1],
                left[2] / count[2],
                true_to(&rest, &chord, late, 9_600),
                true_to(&sound, &chord, 0, 9_600),
                true_to(&strikes, &hits, late, 9_600),
                true_to(&sound, &hits, 0, 9_600),
            );
        }
        println!("what the strikes hold from 20 to 2 ms ahead of a strike, against their most:");
        for (bed_hz, hz, ms) in [
            (440.0, 6000.0, 2.0),
            (110.0, 1800.0, 30.0),
            (880.0, 300.0, 40.0),
        ] {
            let bed = sine(bed_hz, 0.25, 30_000);
            let strike = hit(5, hz, ms, 1.0, 4_000);
            let level = (0.03 * 4_000.0 / energy(&strike)).sqrt() as f32;
            let strike: Vec<f32> = strike.iter().map(|x| x * level * 4.0).collect();
            let sound = mixed(&[(&bed, 0), (&strike, at)], 30_000);
            let (strikes, _, late) = split(&sound);
            let most = |from: usize, to: usize| {
                (from..to - 48)
                    .map(|i| energy(&strikes[i..i + 48]))
                    .fold(0.0f64, f64::max)
            };
            println!(
                "  a strike at {hz} Hz over {bed_hz}: {:.1} dB",
                db(most(at + late - 960, at + late - 96 + 48) / most(at + late, at + late + 4_000))
            );
        }
    }

    // `cargo test --release -p kit-dsp what_the_split_costs -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_split_costs() {
        let mut noise = Noise(3);
        let sound: Vec<f32> = (0..RATE as usize).map(|_| 0.3 * noise.next()).collect();
        let snare = hit(11, 1800.0, 30.0, 0.8, 9_000);
        let busy: Vec<f32> = (0..RATE as usize).map(|i| snare[i % 9_000]).collect();
        for (name, sound) in [("steady noise", &sound), ("a hit every 190 ms", &busy)] {
            for within in [1.0, 5.0] {
                let mut made = TransientSplit::new(RATE, within);
                let mut sum = 0.0f32;
                let (mut best, mut worst) = (f64::MAX, f64::MAX);
                for _ in 0..20 {
                    let began = std::time::Instant::now();
                    let mut slowest = 0.0f64;
                    for block in sound.chunks(16) {
                        let at = std::time::Instant::now();
                        for x in block {
                            sum += made.next(*x, -*x * 0.5).strikes[0];
                        }
                        slowest = slowest.max(at.elapsed().as_secs_f64());
                    }
                    best = best.min(began.elapsed().as_secs_f64());
                    // The machine pauses a test now and then: the
                    // pass it paused least in is the split's own.
                    worst = worst.min(slowest);
                }
                println!(
                    "{name}, within {within} ms: {:.0} ns a sample, {:.2}% of a core at 48 kHz; the slowest 16 samples {:.1}% of their time ({sum})",
                    best * 1e9 / sound.len() as f64,
                    best * 100.0,
                    worst * 100.0 * RATE as f64 / 16.0
                );
            }
        }
    }
}
