//! The phrase: hearing where each note starts, keeping it, measuring
//! it, and playing the notes back in line.

use kit::level::db_to_gain;
use kit_dsp::{Pitch, STILL_SURE, TransientShape, Transients};

/// The most notes a phrase can have.
pub const MOST_NOTES: usize = 8;

// Order by's choices.
pub const PITCH: usize = 0;
pub const BRIGHTNESS: usize = 1;
pub const LOUDNESS: usize = 2;
pub const LENGTH: usize = 3;
// Direction's choices.
pub const UP: usize = 0;
pub const DOWN: usize = 1;
pub const TURN: usize = 2;
// Rhythm's choices.
pub const PHRASES: usize = 0;
pub const EVEN: usize = 1;
pub const OWN: usize = 2;

/// The longest phrase, in seconds: past it the phrase is answered
/// with the notes there are.
pub const LONGEST_S: f64 = 8.0;
// How much sound is kept: the longest phrase and four answers to it,
// and a little over for the notes' ends.
const KEPT_S: f64 = LONGEST_S * 5.0 + 1.0;

// The notes whose pitch is read: from E2. Lower ones are placed by
// the middle of their spectrum, as a sound with no pitch is.
const LOWEST_HZ: f32 = 82.4;
const HIGHEST_HZ: f32 = 1500.0;

// How strongly the reading must strike for a note to start, and how
// far it must have let go before another can.
const STRIKES: f32 = 0.5;
const LETS_GO: f32 = 0.25;
// And how much of the sound must be striking with it. A filter opened
// on a pad strikes band after band with a thousandth of its power; a
// quiet hat over a loud bass has a twentieth.
const SHARES: f32 = 0.04;
// Or else the whole of it must have jumped: the reading is deaf for a
// while to a note near one that has just been loud, so one that comes
// up out of near silence is known by that instead. Eight times the
// power, the quick level over the slow one, and their times in seconds.
const JUMPS: f64 = 8.0;
const QUICK_S: f64 = 0.004;
const SLOW_S: f64 = 0.05;
// How long after the first either may come, in seconds.
const SURE_S: f64 = 0.015;
// A start quieter than this, as a peak, is nothing: -50 dB.
const FLOOR: f32 = 0.003;
// Two starts nearer than this are one, in seconds.
const NEAREST_S: f64 = 0.05;
// How far before it is heard a note is taken to have started, so its
// front is whole, in seconds.
const BEFORE_S: f64 = 0.005;

// How often the pitch is looked at, in seconds, and how many looks
// must agree, to within CLOSE cents, on a pitch STEP cents off the
// note's for it to be a new note.
const LOOK_S: f64 = 0.005;
const AGREE: usize = 5;
const CLOSE: f64 = 50.0;
const STEP: f64 = 80.0;
// The looks kept of one note, for its middle one.
const LOOKS: usize = 64;

// A note sounds until it is this far under its top, as a power: 30 dB.
const DIED: f64 = 1e-3;
// How fast its level is followed, in seconds.
const LEVEL_S: f64 = 0.01;

// The fades at the two ends of a note played back, in seconds.
const IN_S: f64 = 0.0015;
const OUT_S: f64 = 0.006;
// The least a note is given of its own length, in seconds.
const LEAST_S: f64 = 0.03;

const ANSWERS: usize = 8;
const VOICES: usize = 24;

/// One note as it was played: its measures, all times in samples.
#[derive(Debug, Clone, Copy, Default)]
pub struct Measure {
    /// When it started, counted from the last reset.
    pub start: u64,
    /// From its start to the next note's: its place in the rhythm.
    pub gap: f64,
    /// How long it sounded, no longer than its place.
    pub long: f64,
    /// Its pitch, or with none to be read the middle of its spectrum.
    pub hz: f64,
    /// The middle of its spectrum.
    pub bright: f64,
    /// Its loudest moment, as a power.
    pub loud: f64,
}

/// What a block's settings ask for.
#[derive(Debug, Clone, Copy)]
pub struct Asked {
    pub order: usize,
    pub direction: usize,
    pub notes: usize,
    pub wait_ms: f32,
    pub rhythm: usize,
    pub keep: f32,
    pub repeats: usize,
    pub first_db: f32,
    pub fall_db: f32,
    pub fan: f32,
    pub steps: bool,
}

/// How high a note stands by what they are ordered by, 0 to 1: the
/// notes are lined up by this, and drawn by it.
pub fn height(note: &Measure, order: usize, rate: f32) -> f64 {
    let hz = |hz: f64| (hz.max(20.0) / 20.0).log2() / 1000f64.log2();
    let at = match order {
        BRIGHTNESS => hz(note.bright),
        LOUDNESS => 1.0 + 10.0 * note.loud.max(1e-12).log10() / 60.0,
        LENGTH => (note.long / rate as f64 / 0.01).max(1.0).log10() / 800f64.log10(),
        _ => hz(note.hz),
    };
    at.clamp(0.0, 1.0)
}

/// The notes in line, as indexes into them as played: the lowest
/// first, or with `down` the highest. Two as high as each other stay
/// as they were played. Held to ui/order.js by a test on each side.
pub fn lined_up(heights: &[f64], down: bool) -> [usize; MOST_NOTES] {
    let mut line: [usize; MOST_NOTES] = std::array::from_fn(|k| k);
    let n = heights.len().min(MOST_NOTES);
    // By insertion: eight at most, and nothing allocated.
    for k in 1..n {
        let mut at = k;
        while at > 0 && {
            let (a, b) = (heights[line[at - 1]], heights[line[at]]);
            if down { a < b } else { a > b }
        } {
            line.swap(at - 1, at);
            at -= 1;
        }
    }
    line
}

/// How long each place in the answer lasts, given the notes' gaps and
/// lengths as played and who stands where. Held to ui/order.js too.
pub fn slots(
    rhythm: usize,
    gaps: &[f64],
    longs: &[f64],
    line: &[usize; MOST_NOTES],
) -> [f64; MOST_NOTES] {
    let n = gaps.len().min(MOST_NOTES);
    let whole: f64 = gaps[..n].iter().sum();
    std::array::from_fn(|place| match (place < n, rhythm) {
        (false, _) => 0.0,
        (_, EVEN) => whole / n as f64,
        (_, OWN) => longs[line[place]],
        _ => gaps[place],
    })
}

/// The middle of a sound's spectrum: the pitch of the one tone that
/// would change as much from sample to sample as the sound does, for
/// as much power. A tone's is the tone itself, whatever its level; a
/// hiss's is high and a thump's low. From the sound's power and the
/// power of each sample less the last.
pub fn middle_hz(power: f64, change: f64, rate: f32) -> f64 {
    match power > 0.0 {
        true => {
            let half = ((change / power).sqrt() / 2.0).min(1.0);
            half.asin() * rate as f64 / std::f64::consts::PI
        }
        false => 0.0,
    }
}

/// The phrase last answered.
#[derive(Debug, Clone, Copy, Default)]
pub struct Shown {
    pub notes: [Measure; MOST_NOTES],
    pub count: usize,
    /// Which of them is sounding again, by when it was played.
    pub sounding: Option<usize>,
    /// Whether the answer now sounding runs from the top down.
    pub turned: bool,
}

impl Shown {
    pub fn gaps(&self) -> [f64; MOST_NOTES] {
        std::array::from_fn(|k| {
            if k < self.count {
                self.notes[k].gap
            } else {
                0.0
            }
        })
    }
}

// A note while it is being played: what its measures are made from,
// all kept in doubles as they run on for seconds.
#[derive(Clone, Copy)]
struct Playing {
    start: u64,
    // When it last stood within DIED of its top.
    sounded: u64,
    top: f64,
    power: f64,
    change: f64,
    // Looks at its pitch, in cents, one in every `stride` kept once
    // there have been more than there is room for.
    looks: [f32; LOOKS],
    looked: usize,
    stride: usize,
    skipped: usize,
    // The pitch it settled on, against which a step is measured.
    on: Option<f64>,
}

impl Playing {
    fn new(start: u64) -> Self {
        Self {
            start,
            sounded: start,
            top: 0.0,
            power: 0.0,
            change: 0.0,
            looks: [0.0; LOOKS],
            looked: 0,
            stride: 1,
            skipped: 0,
            on: None,
        }
    }

    fn look(&mut self, cents: f64) {
        self.skipped += 1;
        if self.skipped < self.stride {
            return;
        }
        self.skipped = 0;
        if self.looked == LOOKS {
            // Every other one goes, and from here on half as many are
            // kept: they stay spread over the whole of the note.
            for k in 0..LOOKS / 2 {
                self.looks[k] = self.looks[2 * k];
            }
            self.looked = LOOKS / 2;
            self.stride *= 2;
        }
        self.looks[self.looked] = cents as f32;
        self.looked += 1;
    }

    // Its measures, if its place ends at `end`.
    fn measured(&self, end: u64, rate: f32) -> Measure {
        let gap = end.saturating_sub(self.start) as f64;
        let bright = middle_hz(self.power, self.change, rate);
        let hz = match self.looked {
            0 => bright,
            n => {
                let mut looks = self.looks;
                looks[..n].sort_unstable_by(f32::total_cmp);
                hz_of(looks[n / 2] as f64)
            }
        };
        let long = (self.sounded.saturating_sub(self.start) as f64)
            .max(LEAST_S * rate as f64)
            .min(gap);
        Measure {
            start: self.start,
            gap,
            long,
            hz,
            bright,
            loud: self.top,
        }
    }
}

// Cents over 20 Hz, and back.
fn cents_of(hz: f32) -> f64 {
    1200.0 * (hz as f64 / 20.0).log2()
}

fn hz_of(cents: f64) -> f64 {
    20.0 * 2f64.powf(cents / 1200.0)
}

// Whether a step of this many cents, either way, is to a whole number
// of times the pitch or a whole part of it, two to eight.
fn whole_times(cents: f64) -> bool {
    let times = 2f64.powf(cents.abs() / 1200.0);
    let near = times.round();
    (2.0..=8.0).contains(&near) && (1200.0 * (times / near).log2()).abs() < CLOSE * 0.7
}

// A phrase being answered.
#[derive(Clone, Copy)]
struct Answer {
    on: bool,
    notes: [Measure; MOST_NOTES],
    count: usize,
    // The next place to be played, which time round it is, and when.
    place: usize,
    round: usize,
    due: f64,
}

// A note sounding again.
#[derive(Clone, Copy)]
struct Voice {
    on: bool,
    from: u64,
    at: usize,
    long: usize,
    gains: [f32; 2],
}

/// Everything Pecking Order adds to a sound.
pub struct Phrases {
    rate: f32,
    // The sound as it came, going round; how many samples have come
    // since the last reset says what of it is there.
    kept: Vec<[f32; 2]>,
    write: usize,
    now: u64,
    detector: Transients,
    shape: TransientShape,
    armed: bool,
    // When a band struck, while it is not yet sure to be a note.
    maybe: Option<u64>,
    quick: f64,
    slow: f64,
    quick_pole: f64,
    slow_pole: f64,
    // The peak of what is listened to for starts, let fall over
    // LEVEL_S.
    heard: f32,
    let_fall: f32,
    last_start: Option<u64>,
    pitch: Pitch,
    look_every: usize,
    since_look: usize,
    // The run of looks that stand off the note being played: how
    // many, the first one's pitch, and when it was.
    off: (usize, f64, u64),
    level: f64,
    level_pole: f64,
    last: [f64; 2],
    // The phrase so far: the notes that are over, and the one being
    // played.
    notes: [Measure; MOST_NOTES],
    count: usize,
    playing: Option<Playing>,
    answers: [Answer; ANSWERS],
    next_answer: usize,
    voices: [Voice; VOICES],
    shown: Shown,
    shown_for: usize,
}

const NO_ANSWER: Answer = Answer {
    on: false,
    notes: [Measure {
        start: 0,
        gap: 0.0,
        long: 0.0,
        hz: 0.0,
        bright: 0.0,
        loud: 0.0,
    }; MOST_NOTES],
    count: 0,
    place: 0,
    round: 0,
    due: 0.0,
};

const NO_VOICE: Voice = Voice {
    on: false,
    from: 0,
    at: 0,
    long: 0,
    gains: [0.0; 2],
};

impl Phrases {
    pub fn new(rate: f32) -> Self {
        let shape = TransientShape::default();
        let mut detector = Transients::new(rate);
        detector.set(&shape);
        // What share of a step a level takes in one sample.
        let pole = |seconds: f64| 1.0 - (-1.0 / (seconds * rate as f64)).exp();
        Self {
            rate,
            kept: vec![[0.0; 2]; (KEPT_S * rate as f64) as usize + 8],
            write: 0,
            now: 0,
            detector,
            shape,
            armed: true,
            maybe: None,
            quick: 0.0,
            slow: 0.0,
            quick_pole: pole(QUICK_S),
            slow_pole: pole(SLOW_S),
            heard: 0.0,
            let_fall: (-1.0 / (LEVEL_S * rate as f64)).exp() as f32,
            last_start: None,
            pitch: Pitch::new(rate, LOWEST_HZ, HIGHEST_HZ),
            look_every: ((LOOK_S * rate as f64) as usize).max(1),
            since_look: 0,
            off: (0, 0.0, 0),
            level: 0.0,
            level_pole: pole(LEVEL_S),
            last: [0.0; 2],
            notes: [Measure::default(); MOST_NOTES],
            count: 0,
            playing: None,
            answers: [NO_ANSWER; ANSWERS],
            next_answer: 0,
            voices: [NO_VOICE; VOICES],
            shown: Shown::default(),
            shown_for: 0,
        }
    }

    /// Forty seconds of sound are not cleared, only marked as gone:
    /// nothing from before the count began is ever played.
    pub fn reset(&mut self) {
        (self.write, self.now) = (0, 0);
        self.detector.reset();
        self.armed = true;
        self.maybe = None;
        (self.quick, self.slow) = (0.0, 0.0);
        self.heard = 0.0;
        self.last_start = None;
        self.pitch.reset();
        self.since_look = 0;
        self.off = (0, 0.0, 0);
        self.level = 0.0;
        self.last = [0.0; 2];
        self.count = 0;
        self.playing = None;
        self.answers = [NO_ANSWER; ANSWERS];
        self.voices = [NO_VOICE; VOICES];
        self.shown = Shown::default();
        self.shown_for = 0;
    }

    pub fn listen(&mut self, shape: &TransientShape) {
        if *shape != self.shape {
            self.shape = *shape;
            self.detector.set(shape);
        }
    }

    /// How many notes of the next phrase have started.
    pub fn gathered(&self) -> usize {
        self.count + self.playing.is_some() as usize
    }

    pub fn shown(&self) -> &Shown {
        &self.shown
    }

    fn samples(&self, seconds: f64) -> f64 {
        seconds * self.rate as f64
    }

    /// One sample of the sound, and of what is listened to for where
    /// its notes start; the answer, both sides, out.
    pub fn next(&mut self, x: [f32; 2], followed: [f32; 2], asked: &Asked) -> [f32; 2] {
        self.kept[self.write] = x;
        self.write = match self.write + 1 == self.kept.len() {
            true => 0,
            false => self.write + 1,
        };
        self.now += 1;

        let before = self.samples(BEFORE_S) as u64;
        if let Some(at) = self.strikes(followed) {
            self.start(at.saturating_sub(before), asked);
        }
        // Measured as late as a start can be put back, so the front
        // of a note is never taken for the end of the one before.
        let back = before + self.samples(SURE_S) as u64;
        if self.now > back {
            let n = self.kept.len();
            let x = self.kept[(self.write + n - 1 - back as usize) % n];
            self.measure(x, self.now - back, asked);
        }
        self.wait(asked);
        self.call(asked);
        self.sing()
    }

    // When a note that is now sure to have started did, by its hit: a
    // band strikes first, and enough of the sound has to follow.
    fn strikes(&mut self, followed: [f32; 2]) -> Option<u64> {
        let struck = self.detector.next(followed[0], followed[1]);
        let peak = followed[0].abs().max(followed[1].abs());
        self.heard = peak.max(self.heard * self.let_fall);
        let power = followed.iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
        self.quick += (power - self.quick) * self.quick_pole;
        // Down at once with the quick one and up slowly after it, so it
        // is how near to silence the sound has just been.
        self.slow = match self.quick < self.slow {
            true => self.quick,
            false => self.slow + (self.quick - self.slow) * self.slow_pole,
        };
        if !self.armed {
            self.armed = struck.most < LETS_GO;
            return None;
        }
        if self.maybe.is_none() && struck.most >= STRIKES && self.heard >= FLOOR {
            self.maybe = Some(self.now);
        }
        let since = self.maybe?;
        let sure = struck.share >= SHARES || self.quick > self.slow * JUMPS;
        if !sure && self.now - since < self.samples(SURE_S) as u64 {
            return None;
        }
        self.armed = false;
        self.maybe = None;
        let nearest = self.samples(NEAREST_S) as u64;
        let clear = self
            .last_start
            .is_none_or(|last| since.saturating_sub(last) > nearest);
        (sure && clear).then_some(since)
    }

    // A note starts at `at`: the one before it is over, and so is the
    // phrase if it has all its notes.
    fn start(&mut self, at: u64, asked: &Asked) {
        self.over(at);
        let full = self.count >= asked.notes.clamp(1, MOST_NOTES);
        if full {
            self.answer(at as f64);
        }
        self.playing = Some(Playing::new(at));
        self.last_start = Some(at);
        self.off.0 = 0;
    }

    // The note being played is over at `at`, and joins the phrase.
    fn over(&mut self, at: u64) {
        if let Some(note) = self.playing.take() {
            let at = at.max(note.start + 1);
            if self.count < MOST_NOTES {
                self.notes[self.count] = note.measured(at, self.rate);
                self.count += 1;
            }
        }
    }

    // The phrase is over, and is answered from `from` on.
    fn answer(&mut self, from: f64) {
        self.answers[self.next_answer] = Answer {
            on: true,
            notes: self.notes,
            count: self.count,
            place: 0,
            round: 0,
            due: from,
        };
        self.next_answer = (self.next_answer + 1) % ANSWERS;
        self.shown = Shown {
            notes: self.notes,
            count: self.count,
            ..Shown::default()
        };
        self.count = 0;
    }

    fn measure(&mut self, x: [f32; 2], now: u64, asked: &Asked) {
        let (l, r) = (x[0] as f64, x[1] as f64);
        let power = (l * l + r * r) * 0.5;
        let (dl, dr) = (l - self.last[0], r - self.last[1]);
        self.last = [l, r];
        self.level += (power - self.level) * self.level_pole;
        let read = self.pitch.next((x[0] + x[1]) * 0.5);
        self.since_look += 1;
        let look = self.since_look >= self.look_every;
        if look {
            self.since_look = 0;
        }
        let late = self.pitch.late() as u64;
        let Some(note) = self.playing.as_mut() else {
            return;
        };
        // What is measured has yet to come to where it starts.
        if now < note.start {
            return;
        }
        note.power += power;
        note.change += (dl * dl + dr * dr) * 0.5;
        note.top = note.top.max(self.level);
        // By the sample and not by the level, which takes as long to
        // fall as it is slow.
        if power > note.top * DIED {
            note.sounded = now;
        }
        // The pitch is of the last `late` samples: until that many
        // have gone by it is partly the note before.
        if !look || now < note.start + late {
            return;
        }
        let Some(read) = read.filter(|r| r.sure >= STILL_SURE) else {
            self.off.0 = 0;
            return;
        };
        let cents = cents_of(read.hz);
        let same = note.on.is_some_and(|on| (cents - on).abs() < STEP);
        if same {
            self.off.0 = 0;
            note.look(cents);
            return;
        }
        // Off the note, or no note yet: enough looks in a row must
        // agree before it is one.
        let (run, first, _) = self.off;
        match run > 0 && (cents - first).abs() < CLOSE {
            true => self.off.0 += 1,
            false => self.off = (1, cents, now),
        }
        if self.off.0 < AGREE {
            return;
        }
        let (_, pitch, since) = self.off;
        self.off.0 = 0;
        let from = note.on;
        if from.is_none_or(|on| !asked.steps || whole_times(pitch - on)) {
            // The first pitch it settled on, or the same note heard
            // clearer: one still ringing under it makes the two read
            // as a deeper one that both are whole multiples of.
            if from.is_none_or(|on| pitch > on) {
                note.on = Some(pitch);
                note.looked = 0;
                (0..AGREE).for_each(|_| note.look(pitch));
            }
        } else {
            // The step was about half a reading before it was read.
            let at = since.saturating_sub(late / 2).max(note.start + 1);
            self.start(at, asked);
            if let Some(note) = self.playing.as_mut() {
                // What has gone by since is this note's already.
                note.on = Some(pitch);
                note.look(pitch);
                note.top = self.level;
                note.sounded = now;
            }
        }
    }

    // With no new note for long enough, or a phrase too long to keep,
    // the phrase is answered with what there is.
    fn wait(&mut self, asked: &Asked) {
        let Some(note) = self.playing.as_ref() else {
            return;
        };
        let first = match self.count {
            0 => note.start,
            _ => self.notes[0].start,
        };
        let waited = self.now.saturating_sub(note.start) as f64;
        let long = self.now.saturating_sub(first) as f64;
        if waited < self.samples(asked.wait_ms as f64 * 0.001) && long < self.samples(LONGEST_S) {
            return;
        }
        let now = self.now;
        self.over(now);
        // The last note has no next one to say how long its place is:
        // it gets the mean of the others', or alone its own length.
        let n = self.count;
        let others = self.notes[..n - 1].iter().map(|m| m.gap).sum::<f64>();
        let last = &mut self.notes[n - 1];
        last.gap = match n {
            1 => last.long,
            _ => others / (n - 1) as f64,
        };
        last.long = last.long.min(last.gap);
        self.answer(now as f64);
    }

    // Starts whichever notes of the answers are due.
    fn call(&mut self, asked: &Asked) {
        for k in 0..ANSWERS {
            let mut a = self.answers[k];
            if !a.on || (self.now as f64) < a.due {
                continue;
            }
            let heights: [f64; MOST_NOTES] =
                std::array::from_fn(|i| height(&a.notes[i], asked.order, self.rate));
            let down = match asked.direction {
                DOWN => true,
                TURN => a.round % 2 == 1,
                _ => false,
            };
            let line = lined_up(&heights[..a.count], down);
            let gaps: [f64; MOST_NOTES] = std::array::from_fn(|i| a.notes[i].gap);
            let longs: [f64; MOST_NOTES] = std::array::from_fn(|i| a.notes[i].long);
            let places = slots(asked.rhythm, &gaps[..a.count], &longs[..a.count], &line);
            let played = line[a.place];
            let note = a.notes[played];
            // Where it stands in the line, from -1 to 1, whichever
            // way the line is being called.
            let rank = if down { a.count - 1 - a.place } else { a.place };
            let stands = match a.count {
                1 => 0.0,
                n => 2.0 * rank as f32 / (n - 1) as f32 - 1.0,
            };
            let gain = db_to_gain(asked.first_db + a.round as f32 * asked.fall_db);
            let room = places[a.place] * asked.keep as f64;
            // Its own sound, and a little of what came after it so it
            // dies as it did, but never into the next note.
            let long = note.gap.min(room).max(1.0);
            self.sound(note.start, long as usize, stands * asked.fan, gain);
            if a.notes[0].start == self.shown.notes[0].start {
                self.shown.sounding = Some(played);
                self.shown.turned = down;
                self.shown_for = places[a.place] as usize;
            }
            a.due += places[a.place].max(1.0);
            a.place += 1;
            if a.place >= a.count {
                a.place = 0;
                a.round += 1;
                a.on = a.round < asked.repeats;
            }
            self.answers[k] = a;
        }
        if self.shown.sounding.is_some() {
            self.shown_for = self.shown_for.saturating_sub(1);
            if self.shown_for == 0 {
                self.shown.sounding = None;
            }
        }
    }

    fn sound(&mut self, from: u64, long: usize, lean: f32, gain: f32) {
        // Gone round and written over, it is not played.
        if self.now - from + 1 > self.kept.len() as u64 {
            return;
        }
        let free = self
            .voices
            .iter()
            .position(|v| !v.on)
            .unwrap_or_else(|| (0..VOICES).max_by_key(|&v| self.voices[v].at).unwrap_or(0));
        self.voices[free] = Voice {
            on: true,
            from,
            at: 0,
            long,
            gains: [(1.0 - lean).min(1.0) * gain, (1.0 + lean).min(1.0) * gain],
        };
    }

    fn sing(&mut self) -> [f32; 2] {
        let n = self.kept.len();
        let (fade_in, fade_out) = (
            self.samples(IN_S).max(1.0) as f32,
            self.samples(OUT_S).max(1.0) as f32,
        );
        let mut out = [0.0f32; 2];
        for v in self.voices.iter_mut().filter(|v| v.on) {
            let at = v.from + v.at as u64;
            // The newest sample is one behind the count.
            let back = (self.now - at) as usize;
            if back == 0 || back > n {
                v.on = false;
                continue;
            }
            let x = self.kept[(self.write + n - back) % n];
            let left = (v.long - v.at) as f32;
            let up = (v.at as f32 / fade_in).min(1.0);
            let down = (left / fade_out).min(1.0);
            let gain = up * down * down * (3.0 - 2.0 * down);
            out[0] += x[0] * gain * v.gains[0];
            out[1] += x[1] * gain * v.gains[1];
            v.at += 1;
            v.on = v.at < v.long;
        }
        out
    }
}
