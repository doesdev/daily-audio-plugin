//! Running a bend at several times the sample rate, so the harmonics
//! it makes above half the rate are filtered off before they can fold
//! back down as tones that were never played (`docs/quality.md`).
//!
//! `Oversampled<T>` holds the thing that bends (a valve, a core) and
//! runs it at 1, 2, 4, 8 or 16 times the rate between two filters.
//! Four things about it are promises, each with a test:
//!
//! - **Only the change goes through the filters.** What the bend
//!   adds, its output less its input, is worked out at the high rate
//!   and brought back down, and that is added to the sound itself,
//!   which is only made late by a whole number of samples. So a bend
//!   that does nothing gives back the very samples it was given, and
//!   no filter's droop near the top of the band ever touches the
//!   sound, only what was added to it. Where a plugin bends one half
//!   of a stereo sound and not the other, this is what keeps the two
//!   halves alike (`docs/mid-side.md`).

//! - **The delay is one whole number of samples whatever the rate.**
//!   A plugin tells its host that number once, and moving between
//!   rates never moves the sound in time.
//! - **Changing rate is not heard.** The new rate is run beside the
//!   old until its filters are full, and then the two are crossed.
//! - **A second signal arrives with the sound.** A bend steered by
//!   something else (Undertow's bias) gets it at the high rate and
//!   as late as the sound itself is by then.
//!
//! Those are filters with no turn of phase, and half their length is
//! their delay. `Filters::Soon` is another set for playing, with next
//! to none: 5 samples, at every rate alike. What it costs is a turn of
//! phase in what the bend adds, nothing to speak of to 5 kHz and more
//! toward the top, and never in the sound itself, which the first
//! promise keeps out of the filters whichever set it is.
//!
//! Each doubling is one half-band filter: every other tap of it is
//! nought, so going up costs one sum a pair of samples and coming
//! down the same. The sums are laid out as eight running totals side
//! by side, which the compiler turns into vector instructions. A
//! second build of them for AVX2, chosen by asking the processor, was
//! written and timed and was no faster at these lengths, so it is
//! not here (`docs/performance.md` has the numbers). What did pay was
//! doing each sum before its newest sample is written.
//!
//! `Need` is what chooses a rate when a person has not: from how hard
//! the bend is driven and how fast the sound going in moves, the
//! lowest rate that keeps what folds under `FLOOR`.

use std::f32::consts::PI;

/// The highest rate, as a power of two: sixteen times.
pub const MOST: usize = 4;
/// The loudest a folded tone may be before a higher rate is chosen,
/// against a curve that tops out at 1: 100 dB down.
pub const FLOOR: f32 = 1e-5;

/// How much of the band, as a part of the sample rate, the filters
/// leave untouched: 20 kHz at 48 kHz. Above it they start to fall.
const EDGE: f64 = 0.417;
/// How far down the filters hold what they stop: when playing, and
/// when rendering.
pub(crate) const PLAYING_DB: f64 = 80.0;
const RENDERING_DB: f64 = 130.0;

// The longest run of taps that are not nought, rounded up to eight.
const TAPS: usize = 56;
const ODD: usize = 32;
const PAD: usize = 128;
const SIDE: usize = 1024;
// How long one rate takes to cross into the next, in samples.
const CROSS: u32 = 32;

/// Something that bends the sound and can be told the rate it now
/// runs at, keeping what it remembers.
pub trait Bend: Copy {
    fn retune(&mut self, rate: f32);

    /// How many samples at the plain rate it has to be given before
    /// what it gives back is right, where part of what it remembers
    /// is kept outside it and does not come over with a copy.
    fn takes_in(&self) -> usize {
        0
    }

    /// Told to a copy as it takes over from the one it was made of,
    /// while that one plays on: where some of it is kept outside it,
    /// the copy must not write over the other's.
    fn copied(&mut self) {}
}

// One half-band filter's taps: those either side of the middle, the
// newest sample's last, with noughts in front to make up eights.
#[derive(Clone, Copy)]
pub(crate) struct Taps {
    coef: [f32; TAPS],
    len: usize,
    // The middle tap is this many low-rate samples back.
    pub(crate) m: usize,
}

fn bessel(x: f64) -> f64 {
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..40 {
        term *= (x / (2.0 * k as f64)).powi(2);
        sum += term;
    }
    sum
}

// A Kaiser-windowed half-band for the stage that doubles from `stage`
// doublings up: steep for the first, where the band's edge is close,
// and short after it, where there is room.
pub(crate) fn design(stage: usize, down_db: f64) -> Taps {
    let width = ((1 << stage) as f64 - 2.0 * EDGE) / (2 << stage) as f64;
    let wanted = (down_db - 7.95) / (14.36 * width) + 1.0;
    let m = (((wanted - 3.0) / 4.0).ceil().max(1.0) as usize).min((TAPS - 2) / 2);
    let beta = 0.1102 * (down_db - 8.7);
    let centre = (2 * m + 1) as f64;
    let side = 2 * m + 2;
    let raw: Vec<f64> = (0..side)
        .map(|k| {
            let off = 2.0 * k as f64 - centre;
            let arg = std::f64::consts::PI * off / 2.0;
            let window = bessel(beta * (1.0 - (off / (centre + 1.0)).powi(2)).sqrt());
            arg.sin() / arg * window
        })
        .collect();
    // The middle tap is a half, so the rest must come to a half for
    // a steady level to pass at its own level.
    let scale = 0.5 / raw.iter().sum::<f64>();
    let len = side.div_ceil(8) * 8;
    let mut coef = [0.0; TAPS];
    for (k, h) in raw.iter().enumerate() {
        coef[len - 1 - k] = (h * scale) as f32;
    }
    Taps { coef, len, m }
}

/// Which filters a bend runs between (`docs/quality.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filters {
    /// No turn of phase, and 80 dB down.
    #[default]
    Playing,
    /// No turn of phase, 130 dB down, and later for it.
    Rendering,
    /// Next to no delay, and 80 dB down: what the bend adds is turned
    /// toward the top.
    Soon,
}

impl Filters {
    /// What a render gets is never the soonest: it has the time.
    pub fn of(rendering: bool, soon: bool) -> Self {
        match (rendering, soon) {
            (true, _) => Self::Rendering,
            (_, true) => Self::Soon,
            _ => Self::Playing,
        }
    }
}

impl From<bool> for Filters {
    fn from(rendering: bool) -> Self {
        Self::of(rendering, false)
    }
}

// The most links a chain has, both its halves together.
const LINKS: usize = 6;
// How long the slowest link takes to forget, in plain samples: to 80 dB.
const FORGETS: u32 = 64;

// One half-band filter with the least delay there is: two chains of
// all-passes, every other link of `coef` in each, one chain a sample
// after the other. Under a quarter of the rate they agree, and over it
// they are opposite and cancel.
#[derive(Clone, Copy)]
struct Chain {
    coef: [f32; LINKS],
    len: usize,
    // How late it is far under its edge, in samples at the higher rate.
    late: f64,
}

// The elliptic one for the stage that doubles from `stage` up, which is
// the shortest there is for how far down it holds what it stops. Its
// poles from the theta functions' own series, after Valenzuela and
// Constantinides, 1983.
fn chain(stage: usize, down_db: f64) -> Chain {
    use std::f64::consts::PI;
    let edge = EDGE / (2 << stage) as f64;
    let k = (PI * edge).tan().powi(2);
    let root = (1.0 - k * k).sqrt().sqrt();
    let e = 0.5 * (1.0 - root) / (1.0 + root);
    let q = e * (1.0 + e.powi(4) * (2.0 + e.powi(4) * (15.0 + 150.0 * e.powi(4))));
    let power = 10f64.powf(-down_db / 10.0);
    let a = power / (1.0 - power);
    let order = ((a * a / 16.0).ln() / q.ln()).ceil().max(3.0) as usize | 1;
    let len = ((order - 1) / 2).min(LINKS);
    let mut coef = [0.0f32; LINKS];
    let mut late = 0.5;
    for (c, coef) in coef.iter_mut().enumerate().take(len) {
        let turn = (c + 1) as f64 * PI / order as f64;
        let sign = |i: i32| if i % 2 == 0 { 1.0 } else { -1.0 };
        let over: f64 = (0..12)
            .map(|i| sign(i) * q.powi(i * (i + 1)) * ((2 * i + 1) as f64 * turn).sin())
            .sum();
        let under: f64 = (1..12)
            .map(|i| sign(i) * q.powi(i * i) * (2.0 * i as f64 * turn).cos())
            .sum();
        let w = (over * q.powf(0.25) / (0.5 + under)).powi(2);
        let x = ((1.0 - w * k) * (1.0 - w / k)).sqrt() / (1.0 + w);
        let at = (1.0 - x) / (1.0 + x);
        *coef = at as f32;
        late += (1.0 - at) / (1.0 + at);
    }
    Chain { coef, len, late }
}

// What one chain remembers, on the way up or the way down: for each
// link what went in last and what came out.
#[derive(Clone, Copy)]
struct Links([[f32; 2]; LINKS]);

impl Links {
    // One sample to each half of the chain.
    #[inline]
    fn next(&mut self, chain: &Chain, first: f32, second: f32) -> (f32, f32) {
        let mut x = [first, second];
        for (k, (coef, kept)) in chain
            .coef
            .iter()
            .zip(&mut self.0)
            .enumerate()
            .take(chain.len)
        {
            let x = &mut x[k & 1];
            let y = coef * (*x - kept[1]) + kept[0];
            *kept = [*x, y];
            *x = y;
        }
        (x[0], x[1])
    }
}

// One doubling through chains: the way up and the way back down.
#[derive(Clone, Copy)]
struct Soon {
    up: Links,
    down: Links,
}

impl Soon {
    const fn new() -> Self {
        Self {
            up: Links([[0.0; 2]; LINKS]),
            down: Links([[0.0; 2]; LINKS]),
        }
    }
}

// Up through each doubling in turn, the bend at the top, and down, as
// `through` does it.
fn through_soon(
    doublings: &mut [Soon],
    chains: &[Chain],
    x: f32,
    bend: &mut impl FnMut(f32) -> f32,
) -> f32 {
    let (Some((it, above)), Some((chain, later))) =
        (doublings.split_first_mut(), chains.split_first())
    else {
        return bend(x);
    };
    let (a, b) = it.up.next(chain, x, x);
    let (a, b) = (
        through_soon(above, later, a, bend),
        through_soon(above, later, b, bend),
    );
    let (b, a) = it.down.next(chain, b, a);
    0.5 * (a + b)
}

#[inline(always)]
fn abreast(a: &[f32], b: &[f32]) -> f32 {
    let mut acc = [0.0f32; 8];
    for (x, y) in a.chunks_exact(8).zip(b.chunks_exact(8)) {
        for i in 0..8 {
            acc[i] += x[i] * y[i];
        }
    }
    ((acc[0] + acc[4]) + (acc[1] + acc[5])) + ((acc[2] + acc[6]) + (acc[3] + acc[7]))
}

/// The sum of `a` times `b`, whose lengths are the same count of
/// eights.
#[inline]
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    abreast(a, b)
}

// A run of samples kept twice over, so the last `len` are always side
// by side for the sum.
#[derive(Clone, Copy)]
struct Kept {
    buf: [f32; 2 * TAPS],
    at: usize,
}

impl Kept {
    const fn new() -> Self {
        Self {
            buf: [0.0; 2 * TAPS],
            at: 0,
        }
    }

    // Takes `x` in and gives the sum of the last `len` samples, `x`
    // among them, each times its tap. The sum is done before `x` is
    // written, over the sample it will replace, and put right after:
    // reading eight samples at once across one written a moment ago
    // makes a processor wait, and that wait cost more than the sum.
    #[inline]
    fn sum(&mut self, x: f32, taps: &Taps) -> f32 {
        let len = taps.len;
        let next = if self.at + 1 == len { 0 } else { self.at + 1 };
        let stale = self.buf[self.at];
        let sum = dot(&self.buf[next..next + len], &taps.coef[..len]);
        self.buf[self.at] = x;
        self.buf[self.at + len] = x;
        self.at = next;
        sum + (x - stale) * taps.coef[len - 1]
    }

    // The sample taken in `back` samples before the last.
    #[inline]
    fn back(&self, back: usize, len: usize) -> f32 {
        self.buf[self.at + len - 1 - back]
    }
}

// One doubling: the way up and the way back down.
#[derive(Clone, Copy)]
pub(crate) struct Half {
    up: Kept,
    even: Kept,
    odd: [f32; ODD],
    odd_at: usize,
    // One more sample of delay on the way down, where the stages
    // above would otherwise leave this one half a sample out.
    pad: bool,
    held: f32,
}

impl Half {
    pub(crate) const fn new() -> Self {
        Self {
            up: Kept::new(),
            even: Kept::new(),
            odd: [0.0; ODD],
            odd_at: 0,
            pad: false,
            held: 0.0,
        }
    }

    // One sample in, the two that stand for it at twice the rate.
    #[inline]
    pub(crate) fn rise(&mut self, taps: &Taps, x: f32) -> (f32, f32) {
        let sum = self.up.sum(x, taps);
        (2.0 * sum, self.up.back(taps.m, taps.len))
    }

    // Two samples in at twice the rate, one out.
    #[inline]
    pub(crate) fn fall(&mut self, taps: &Taps, first: f32, second: f32) -> f32 {
        let sum = self.even.sum(first, taps);
        self.odd[self.odd_at] = second;
        let middle = self.odd[(self.odd_at + ODD - taps.m - 1) % ODD];
        self.odd_at = (self.odd_at + 1) % ODD;
        let out = sum + 0.5 * middle;
        match self.pad {
            true => std::mem::replace(&mut self.held, out),
            false => out,
        }
    }
}

// Up through each doubling in turn, the bend at the top, and down.
fn through(halves: &mut [Half], taps: &[Taps], x: f32, bend: &mut impl FnMut(f32) -> f32) -> f32 {
    let (Some((half, above)), Some((tap, later))) = (halves.split_first_mut(), taps.split_first())
    else {
        return bend(x);
    };
    let (a, b) = half.rise(tap, x);
    let (a, b) = (
        through(above, later, a, bend),
        through(above, later, b, bend),
    );
    half.fall(tap, a, b)
}

// The filters of every doubling, of whichever kind they are.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy)]
enum Set {
    Straight([Taps; MOST]),
    Soon([Chain; MOST]),
}

// How late a lane is by its filters: the whole delay in samples at the
// plain rate, which doublings pad, how late the newest sample at the top
// is, in samples there, and for chains, which are late by parts of a
// sample, the parts that make those two up to whole ones.
struct Late {
    whole: usize,
    pads: [bool; MOST],
    at_top: usize,
    parts: [f64; 2],
}

impl Set {
    fn new(filters: Filters) -> Self {
        let straight = |down| Self::Straight(std::array::from_fn(|s| design(s, down)));
        match filters {
            Filters::Playing => straight(PLAYING_DB),
            Filters::Rendering => straight(RENDERING_DB),
            Filters::Soon => Self::Soon(std::array::from_fn(|s| chain(s, PLAYING_DB))),
        }
    }

    fn late(&self, log2: usize) -> Late {
        match self {
            Self::Straight(taps) => straight(taps, log2),
            Self::Soon(chains) => soon(&chains[..log2]),
        }
    }

    // The moment of the sound the bend stands at, at every rate: this
    // many plain samples back, as late as the way up to the highest
    // makes it.
    fn stands(&self) -> usize {
        (0..=MOST)
            .map(|k| self.late(k).at_top.div_ceil(1 << k))
            .max()
            .unwrap_or(0)
    }

    // How late the latest lane is, once each has waited for that moment.
    fn latest(&self) -> usize {
        let stands = self.stands();
        (0..=MOST)
            .map(|k| {
                let late = self.late(k);
                late.whole + stands - late.at_top.div_ceil(1 << k)
            })
            .max()
            .unwrap_or(0)
    }
}

fn straight(taps: &[Taps; MOST], log2: usize) -> Late {
    let mut pads = [false; MOST];
    let (mut below, mut at_top) = (0, 0);
    for s in (0..log2).rev() {
        let own = 2 * taps[s].m + 1;
        // What is above must come to an even count here, or halving
        // it would leave half a sample.
        pads[s] = s > 0 && (own + below / 2) % 2 == 1;
        below = own + usize::from(pads[s]) + below / 2;
        at_top += taps[s].m << (log2 - s);
    }
    Late {
        whole: below,
        pads,
        at_top,
        parts: [0.0; 2],
    }
}

fn soon(chains: &[Chain]) -> Late {
    let top = chains.len();
    let mut late = Late {
        whole: 0,
        pads: [false; MOST],
        at_top: 0,
        parts: [0.0; 2],
    };
    if top == 0 {
        return late;
    }
    let (mut all, mut up) = (0.0, 0.0);
    for (s, chain) in chains.iter().enumerate() {
        // Coming down, the later of the two samples is the one that is
        // there, so half a sample of it is had back.
        all += (chain.late - 0.5) / (1 << s) as f64;
        up += chain.late * (1 << (top - 1 - s)) as f64;
    }
    // One link before the way up brings the bend to a whole sample at the
    // top, so that another rate can take over from it there, and one
    // after the way down brings the sound to a whole one at the plain
    // rate. A link does that well for no less than half a sample.
    let turns = (1 << top) as f64;
    let before = ((up + 0.5 * turns).ceil() - up) / turns;
    let whole = (all + before + 0.5).ceil();
    late.parts = [before, whole - all - before];
    late.whole = whole as usize;
    late.at_top = ((up + before * turns).round() as usize + 1).saturating_sub(1 << top);
    late
}

// What the doublings of a lane remember. One kind or the other and not
// both side by side: a plugin holds several of these, and what it holds
// is made on the stack of whoever loads it.
// The larger kind cannot be boxed: a lane is made anew on the audio
// thread at every change of rate.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy)]
enum Doublings {
    Straight([Half; MOST]),
    Soon {
        each: [Soon; MOST],
        // The links that make a chain's delay up to a whole one, before
        // the way up and after the way down: how far each goes, what
        // went in last and what came out.
        parts: [[f32; 3]; 2],
    },
}

// The bend at one rate, with everything it needs to stand in for
// another without a join showing.
#[derive(Clone, Copy)]
struct Lane<T> {
    log2: usize,
    rate: f32,
    doublings: Doublings,
    // How long the sound waits before it goes up, in plain samples, so
    // that at every rate the bend stands at the same moment of it.
    wait: usize,
    // Which of the bend's turns in a sample is at that very moment.
    turn: u32,
    // How long the way up takes to fill, and the way down after it.
    rises: u32,
    falls: u32,
    // The plain-rate delay that makes every lane as late as the
    // latest.
    pad: [f32; PAD],
    pad_at: usize,
    lag: usize,
    // The second signal, at the top rate, held back to meet the sound.
    side: [f32; SIDE],
    side_at: usize,
    side_lag: usize,
    side_was: f32,
    inner: T,
}

impl<T: Bend> Lane<T> {
    fn new(set: &Set, log2: usize, latest: usize, rate: f32, mut inner: T) -> Self {
        let Late {
            whole: delay,
            pads,
            at_top,
            parts,
        } = set.late(log2);
        let up = at_top.div_ceil(1 << log2);
        let wait = set.stands() - up;
        let lag = latest - delay - wait;
        let doublings = match set {
            Set::Straight(_) => Doublings::Straight(pads.map(|pad| Half { pad, ..Half::new() })),
            Set::Soon(_) => Doublings::Soon {
                each: [Soon::new(); MOST],
                parts: parts.map(|part| [((1.0 - part) / (1.0 + part)) as f32, 0.0, 0.0]),
            },
        };
        let rate = rate * (1 << log2) as f32;
        inner.retune(rate);
        // A chain rings on, where a filter with no turn is simply full.
        let rings = match set {
            Set::Soon(_) if log2 > 0 => FORGETS,
            _ => 0,
        };
        Self {
            log2,
            rate,
            doublings,
            pad: [0.0; PAD],
            pad_at: 0,
            wait,
            turn: ((1 << log2) - ((up << log2) - at_top)) as u32,
            rises: 2 * up as u32 + rings,
            falls: (2 * (delay - up) + lag) as u32 + 2 + rings,
            lag,
            side: [0.0; SIDE],
            side_at: 0,
            // Drawing a line to each new value of the second signal
            // already makes it one plain sample late.
            side_lag: at_top.saturating_sub(1),
            side_was: 0.0,
            inner,
        }
    }

    #[inline]
    fn run(
        &mut self,
        set: &Set,
        x: f32,
        side: f32,
        f: &mut impl FnMut(&mut T, f32, f32) -> f32,
    ) -> f32 {
        let log2 = self.log2;
        let bent = match log2 {
            0 => f(&mut self.inner, x, side),
            _ => {
                let step = (side - self.side_was) / (1 << log2) as f32;
                let mut now = self.side_was;
                let Self {
                    doublings,
                    side: ring,
                    side_at,
                    side_lag,
                    inner,
                    ..
                } = self;
                // What comes back down is what the bend added, not
                // the sound: `next` adds it to the sound made late.
                let mut bend = |x: f32| {
                    ring[*side_at] = now;
                    now += step;
                    let met = ring[(*side_at + SIDE - *side_lag) % SIDE];
                    *side_at = (*side_at + 1) % SIDE;
                    f(inner, x, met) - x
                };
                match (doublings, set) {
                    (Doublings::Straight(halves), Set::Straight(taps)) => {
                        through(&mut halves[..log2], &taps[..log2], x, &mut bend)
                    }
                    (Doublings::Soon { each, parts }, Set::Soon(chains)) => {
                        let link = |[go, was, gone]: &mut [f32; 3], x: f32| {
                            let y = *go * (x - *gone) + *was;
                            (*was, *gone) = (x, y);
                            y
                        };
                        let [before, after] = parts;
                        let x = link(before, x);
                        link(
                            after,
                            through_soon(&mut each[..log2], &chains[..log2], x, &mut bend),
                        )
                    }
                    // A lane is made of the set it is run with.
                    _ => bend(x),
                }
            }
        };
        self.side_was = side;
        self.pad[self.pad_at] = bent;
        let out = self.pad[(self.pad_at + PAD - self.lag) % PAD];
        self.pad_at = (self.pad_at + 1) % PAD;
        out
    }
}

// How many samples a handing over takes.
const HANDS: u32 = 3;

// One sample through both lanes, the `step`th of the few in which the
// coming one takes the bend from the one now running.
//
// What a core has summed up is the sound to half a step past the last
// sample it was given, and a step is longer at a lower rate. So the two
// are joined where the edge of a step in one is the edge of a step in
// the other, or half way through one of the faster lane's: that one is
// given as half a step, by a bend told for the once that it runs twice
// as fast. A core given a stretch of the sound twice, or made to miss
// one, would carry it for most of a second.
#[inline(never)]
fn hand_over<T: Bend>(
    (now, coming): (&mut Lane<T>, &mut Lane<T>),
    set: &Set,
    step: u32,
    here: (f32, f32),
    there: (f32, f32),
    f: &mut impl FnMut(&mut T, f32, f32) -> f32,
) -> f32 {
    // Turns are counted from the first of these samples. In the second
    // each lane comes to the one moment they share.
    let shared = |lane: &Lane<T>| (1 << lane.log2) + lane.turn;
    let slower = coming.log2 < now.log2;
    let half = 1 << (now.log2.abs_diff(coming.log2) - 1);
    let (rate, to) = (now.rate, coming.rate);

    let copy_at = shared(now) - if slower { half } else { 0 };
    let mut turn = step << now.log2;
    let mut copy = None;
    let heard = now.run(set, here.0, here.1, &mut |inner, x, side| {
        turn += 1;
        if slower && turn == copy_at {
            let mut stood = *inner;
            stood.retune(2.0 * rate);
            f(&mut stood, x, side);
            copy = Some(stood);
        }
        let bent = f(inner, x, side);
        if !slower && turn == copy_at {
            copy = Some(*inner);
        }
        bent
    });
    if let Some(mut stood) = copy {
        stood.copied();
        stood.retune(to);
        coming.inner = stood;
    }

    let begin_at = shared(coming) + if slower { 0 } else { half };
    let mut turn = step << coming.log2;
    coming.run(set, there.0, there.1, &mut |inner, x, side| {
        turn += 1;
        if turn < begin_at {
            return x;
        }
        if slower || turn > begin_at {
            return f(inner, x, side);
        }
        inner.retune(2.0 * to);
        let bent = f(inner, x, side);
        inner.retune(to);
        bent
    });
    heard
}

#[derive(Clone, Copy)]
enum Phase {
    Steady,
    // The coming lane's way up is run, this many samples more, and
    // nothing is bent there yet.
    Rising(u32),
    // The bend itself goes over, in this many samples more.
    Handing(u32),
    // The coming lane is run whole and not heard, this many more.
    Filling(u32),
    // The two are crossed, this many samples more.
    Crossing(u32),
}

/// A bend, run at whatever rate it is asked for.
#[derive(Clone, Copy)]
pub struct Oversampled<T: Bend> {
    rate: f32,
    set: Set,
    latest: usize,
    now: Lane<T>,
    coming: Lane<T>,
    phase: Phase,
    // The sound itself, kept as long as every lane is late, and the
    // second signal beside it.
    dry: [f32; PAD],
    beside: [f32; PAD],
    // Nothing has come yet: the second signal's first value is taken
    // as what it had been all along, and not as a jump from nought.
    fresh: bool,
    dry_at: usize,
}

impl<T: Bend> Oversampled<T> {
    /// `inner` as made for `rate`, run between `filters`: true is a
    /// render's, which keep more out and are later for it, and false
    /// those for playing. Works them out here, so never on the audio
    /// thread.
    pub fn new(rate: f32, filters: impl Into<Filters>, inner: T) -> Self {
        let set = Set::new(filters.into());
        let latest = set.latest();
        let now = Lane::new(&set, 0, latest, rate, inner);
        Self {
            rate,
            set,
            latest,
            now,
            coming: now,
            phase: Phase::Steady,
            dry: [0.0; PAD],
            beside: [0.0; PAD],
            fresh: true,
            dry_at: 0,
        }
    }

    /// Samples the sound comes out late by, at every rate alike.
    pub fn delay(&self) -> usize {
        self.latest
    }

    /// Samples a sound comes out late by that is made in here, by
    /// something struck through `each`, at every rate alike. It never
    /// comes up through the filters and only goes down through them, so
    /// it is sooner than one sent in, and an instrument that says
    /// `delay` has its notes laid too soon by the difference.
    pub fn delay_of_made(&self) -> usize {
        self.latest - self.set.stands()
    }

    /// The rate now running, as a power of two.
    pub fn log2(&self) -> usize {
        self.now.log2
    }

    /// The bend as it now runs.
    pub fn inner(&self) -> &T {
        &self.now.inner
    }

    /// Does `f` to the bend, at whichever rates it is running.
    pub fn each(&mut self, f: impl Fn(&mut T)) {
        f(&mut self.now.inner);
        f(&mut self.coming.inner);
    }

    /// Forgets the sound so far, and starts at the rate it is next asked
    /// for.
    pub fn reset(&mut self, f: impl Fn(&mut T)) {
        let inner = self.now.inner;
        self.now = Lane::new(&self.set, self.now.log2, self.latest, self.rate, inner);
        f(&mut self.now.inner);
        self.coming = self.now;
        self.phase = Phase::Steady;
        self.dry = [0.0; PAD];
        self.beside = [0.0; PAD];
        self.fresh = true;
    }

    /// One sample through the bend at two to the `log2` times the
    /// rate. `f` is the bend itself: given the thing that bends, a
    /// sample, and `side` as it stands when that sample gets there.
    #[inline]
    pub fn next(
        &mut self,
        x: f32,
        side: f32,
        log2: usize,
        mut f: impl FnMut(&mut T, f32, f32) -> f32,
    ) -> f32 {
        let log2 = log2.min(MOST);
        if self.fresh {
            self.fresh = false;
            // With nothing heard yet there is nothing to fade from.
            if log2 != self.now.log2 {
                self.now = Lane::new(&self.set, log2, self.latest, self.rate, self.now.inner);
                self.coming = self.now;
            }
            self.beside.fill(side);
            self.now.side.fill(side);
            self.now.side_was = side;
        }
        if matches!(self.phase, Phase::Steady) && log2 != self.now.log2 {
            self.coming = Lane::new(&self.set, log2, self.latest, self.rate, self.now.inner);
            self.phase = match self.coming.rises {
                0 => Phase::Handing(HANDS),
                rises => Phase::Rising(rises),
            };
        }
        let set = &self.set;
        self.dry[self.dry_at] = x;
        self.beside[self.dry_at] = side;
        let back = |by: usize| (self.dry_at + PAD - by) % PAD;
        let late = self.dry[back(self.latest)];
        let met = |lane: &Lane<T>| {
            let at = back(lane.wait);
            (self.dry[at], self.beside[at])
        };
        let (here, there) = (met(&self.now), met(&self.coming));
        self.dry_at = (self.dry_at + 1) % PAD;
        // At the plain rate a lane gives the bent sound whole; above
        // it, what the bend added, to go on the sound made late.
        let whole = |lane: &Lane<T>, out: f32| match lane.log2 {
            0 => out,
            _ => late + out,
        };
        if let Phase::Handing(left) = self.phase {
            let lanes = (&mut self.now, &mut self.coming);
            let heard = hand_over(lanes, set, HANDS - left, here, there, &mut f);
            self.phase = match left {
                0 | 1 => Phase::Filling(self.coming.falls + self.coming.inner.takes_in() as u32),
                _ => Phase::Handing(left - 1),
            };
            return whole(&self.now, heard);
        }
        let heard = self.now.run(set, here.0, here.1, &mut f);
        let heard = whole(&self.now, heard);
        match self.phase {
            Phase::Steady | Phase::Handing(_) => heard,
            Phase::Rising(left) => {
                self.coming.run(set, there.0, there.1, &mut |_, x, _| x);
                self.phase = match left {
                    0 | 1 => Phase::Handing(HANDS),
                    _ => Phase::Rising(left - 1),
                };
                heard
            }
            Phase::Filling(left) => {
                self.coming.run(set, there.0, there.1, &mut f);
                self.phase = match left {
                    0 | 1 => Phase::Crossing(CROSS),
                    _ => Phase::Filling(left - 1),
                };
                heard
            }
            Phase::Crossing(left) => {
                let next = self.coming.run(set, there.0, there.1, &mut f);
                let next = whole(&self.coming, next);
                let across = 1.0 - left as f32 / CROSS as f32;
                self.phase = match left {
                    0 | 1 => {
                        self.now = self.coming;
                        Phase::Steady
                    }
                    _ => Phase::Crossing(left - 1),
                };
                heard + (next - heard) * across
            }
        }
    }
}

/// One sound brought down to half the rate, for something that is
/// worked out there, and what was made there brought back up: the
/// other way round from everything else here. It is for work that
/// costs by the sample and has nothing to say above 20 kHz, in a
/// plugin run at 88.2 kHz or more: the sound itself is not sent
/// through it, only what the work reads and what the work adds.
/// `down` takes two samples and gives one; `up` takes one and gives
/// two. A sound that goes down and comes back up is `Halved::DELAY`
/// samples late at the full rate, the same to 20 kHz at 96 kHz, and
/// what would fold is held 80 dB down.
#[derive(Clone, Copy)]
pub struct Halved {
    taps: Taps,
    half: Half,
}

impl Halved {
    /// How late a sound is that has gone down and come back up, in
    /// samples at the full rate.
    pub fn delay(&self) -> usize {
        4 * self.taps.m + 2
    }

    pub fn new() -> Self {
        Self {
            taps: design(0, PLAYING_DB),
            half: Half::new(),
        }
    }

    pub fn reset(&mut self) {
        self.half = Half::new();
    }

    /// Two samples at the full rate in, one at half the rate out.
    #[inline]
    pub fn down(&mut self, first: f32, second: f32) -> f32 {
        self.half.fall(&self.taps, first, second)
    }

    /// One sample at half the rate in, two at the full rate out.
    #[inline]
    pub fn up(&mut self, x: f32) -> (f32, f32) {
        self.half.rise(&self.taps, x)
    }
}

impl Default for Halved {
    fn default() -> Self {
        Self::new()
    }
}

/// Two sounds taken to twice the rate together and brought back,
/// for what works on a pair at once and bends nothing: an equaliser
/// whose bands may be on the middle or the sides, whose curve is
/// nearer the one drawn when it is not close under half the rate.
/// As with a bend, only what was done to the sound goes through the
/// filters; the sound itself waits, whole, and the two are added.
/// So the top of the sound is never lost, only what was done to it
/// past where the filters end. Works out its filter when made, so
/// never on the audio thread.
#[derive(Clone, Copy)]
pub struct Twice {
    taps: Taps,
    halves: [Half; 2],
    dry: [[f32; PAD]; 2],
    at: usize,
    lag: usize,
}

impl Twice {
    /// `rendering` picks the steeper filter, which keeps more out
    /// and is later for it.
    pub fn new(rendering: bool) -> Self {
        let taps = design(0, if rendering { RENDERING_DB } else { PLAYING_DB });
        Self {
            taps,
            halves: [Half::new(); 2],
            dry: [[0.0; PAD]; 2],
            at: 0,
            lag: 2 * taps.m + 1,
        }
    }

    /// Samples the sound comes out late by.
    pub fn delay(&self) -> usize {
        self.lag
    }

    /// Forgets the sound so far.
    pub fn reset(&mut self) {
        *self = Self {
            taps: self.taps,
            lag: self.lag,
            ..Self::new(false)
        };
    }

    /// One sample of each sound through `f`, which is given a pair
    /// at twice the rate and so is called twice.
    #[inline]
    pub fn next(
        &mut self,
        (left, right): (f32, f32),
        mut f: impl FnMut(f32, f32) -> (f32, f32),
    ) -> (f32, f32) {
        let (l, r) = (
            self.halves[0].rise(&self.taps, left),
            self.halves[1].rise(&self.taps, right),
        );
        let (first, second) = (f(l.0, r.0), f(l.1, r.1));
        // What comes back down is what was done, not the sound.
        let done = (
            self.halves[0].fall(&self.taps, first.0 - l.0, second.0 - l.1),
            self.halves[1].fall(&self.taps, first.1 - r.0, second.1 - r.1),
        );
        self.dry[0][self.at] = left;
        self.dry[1][self.at] = right;
        let late = (self.at + PAD - self.lag) % PAD;
        let out = (self.dry[0][late] + done.0, self.dry[1][late] + done.1);
        self.at = (self.at + 1) % PAD;
        out
    }
}

/// What a bend tells `Need` of itself. A bend that is only a smooth
/// curve gives how far up it the sound reaches, as a plain number.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Reach {
    /// How far up its curve the sound reaches (`f32::INFINITY` for a
    /// curve with a corner in reach).
    pub up: f32,
    // The jumps it lately makes in the sound, each rounded off as
    // `Lag` rounds them: the sum of their squares in a second. Nought
    // for a smooth curve. Kept squared, so that two bends are added
    // every sample and a root is taken only when the rate is thought
    // about.
    pub(crate) jumps: f64,
    // The same of the corners it makes: the jumps in the sound's
    // slope, in full scales a second. Not rounded.
    pub(crate) corners: f64,
    // Corners that `Lag` has rounded, as a coil makes them.
    pub(crate) rounded: f64,
    // The bends it makes: the jumps in how fast the slope changes, in
    // full scales a second a second. Not rounded.
    pub(crate) bends: f64,
}

impl Reach {
    /// Two bends on one sound: the furthest either reaches, and the
    /// jumps, corners and bends of both.
    #[inline]
    pub fn with(self, other: Self) -> Self {
        Self {
            up: self.up.max(other.up),
            jumps: self.jumps + other.jumps,
            corners: self.corners + other.corners,
            rounded: self.rounded + other.rounded,
            bends: self.bends + other.bends,
        }
    }
}

impl Reach {
    // Whether there is nothing in it but a smooth curve.
    fn is_smooth(&self) -> bool {
        self.jumps + self.corners + self.rounded + self.bends <= 0.0
    }
}

impl From<f32> for Reach {
    fn from(up: f32) -> Self {
        Self {
            up,
            ..Self::default()
        }
    }
}

// How loud what folds of a bend's jumps and corners is, from the band
// that is heard, at the running rate `rate`.
//
// A jump holds every pitch, falling only as the pitch rises, a corner
// falls as its square and a bend as its cube; so unlike a smooth
// curve's harmonics they never run out, and each doubling buys a set
// amount. What folds into hearing starts at the rate less the top of
// hearing and is loudest there. What comes out of `Lag` has been
// smoothed over a sample twice and sharpened a little, and a
// transformer's difference between samples smooths its jump a third
// time, which leaves a deep hole at the rate itself. Mostly over what
// is measured, and by up to 6 dB on a core.
fn folded(rate: f32, heard: f32, reach: &Reach) -> f32 {
    let first = 2.0 * PI * (rate - heard);
    let near = PI * heard / rate;
    let hole = near.sin() / (PI - near);
    let sharp = 1.0 + 0.5 * near.sin() * near.sin();
    let jumps =
        reach.jumps.sqrt() as f32 * hole.powi(3) * sharp / first * (2.0 * heard / 7.0).sqrt();
    let corners = reach.corners.sqrt() as f32 / (first * first) * (2.0 * heard).sqrt();
    let rounded = reach.rounded.sqrt() as f32 * hole.powi(2) * sharp / (first * first)
        * (2.0 * heard / 5.0).sqrt();
    let bends = reach.bends.sqrt() as f32 / (first * first * first) * (2.0 * heard).sqrt();
    jumps.hypot(corners).hypot(rounded.hypot(bends))
}

/// Chooses a rate from the sound: `next` is given each sample going
/// into the bend and what the bend says of itself (`Reach`), and
/// answers with the lowest rate, as a power of two, that keeps what
/// folds under `FLOOR`.
///
/// A curve as smooth as `tanh` makes harmonics that fall away by a
/// steady ratio from one to the next, and how fast depends on how far
/// up the curve the sound reaches: gently driven, each is a small
/// part of the last; driven hard, they barely fall at all. The first
/// harmonic that can fold into hearing is the one that reaches past
/// the running rate less the top of hearing, so the faster the sound
/// moves and the harder it is driven, the higher the rate has to be.
/// A bend that is not smooth, as steel is not, says what jumps and
/// corners it makes, and the rate is high enough for those too.
/// A rate is taken up at once and let go slowly.
#[derive(Debug, Clone, Copy)]
pub struct Need {
    rate: f32,
    reach: Reach,
    size: f32,
    slope: f32,
    last: f32,
    fall: f32,
    log2: usize,
    calm: u32,
    hold: u32,
    tick: u32,
}

// How often the rate is thought about again, in samples.
const THINK: u32 = 16;

impl Need {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            reach: Reach::default(),
            size: 0.0,
            slope: 0.0,
            last: 0.0,
            fall: crate::pole(50.0, rate),
            log2: 0,
            calm: 0,
            hold: (rate * 0.25) as u32,
            tick: 0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.rate);
    }

    /// The lowest rate that would do for a sound reaching `reach` up
    /// the curve whose fastest part moves like a sine at `hz`.
    pub fn wanted(rate: f32, reach: impl Into<Reach>, hz: f32) -> usize {
        let reach = reach.into();
        let smooth = Self::smooth(rate, reach.up, hz);
        if reach.is_smooth() {
            return smooth;
        }
        let heard = (rate * 0.45).min(20_000.0);
        (smooth..MOST)
            .find(|k| folded(rate * (1 << k) as f32, heard, &reach) <= FLOOR)
            .unwrap_or(MOST)
    }

    // The same for a smooth curve alone.
    fn smooth(rate: f32, reach: f32, hz: f32) -> usize {
        if !reach.is_finite() {
            return MOST;
        }
        if reach <= 0.0 || hz <= 0.0 {
            return 0;
        }
        // How fast the harmonics fall, and so how many it takes to
        // get under the floor: `tanh` stops being smooth a quarter
        // turn up the imaginary axis, and that is what sets it.
        let falls = (PI / (2.0 * reach)).asinh();
        let orders = (1.0 / FLOOR).ln() / falls;
        let heard = (rate * 0.45).min(20_000.0);
        let room = orders * hz + heard;
        (0..MOST)
            .find(|k| rate * (1 << k) as f32 >= room)
            .unwrap_or(MOST)
    }

    #[inline]
    pub fn next(&mut self, x: f32, reach: impl Into<Reach>) -> usize {
        let reach = reach.into();
        // The jumps and corners come already eased.
        self.reach = Reach {
            up: reach.up.max(self.reach.up * self.fall),
            ..reach
        };
        self.size = x.abs().max(self.size * self.fall);
        self.slope = (x - self.last).abs().max(self.slope * self.fall);
        self.last = x;
        self.tick += 1;
        if self.tick < THINK {
            return self.log2;
        }
        self.tick = 0;
        let want = match self.size > 1e-9 {
            // A sine's biggest step is its size times twice the sine
            // of half the angle it turns in a sample.
            true => {
                let turn = (self.slope / (2.0 * self.size)).min(1.0).asin();
                Self::wanted(self.rate, self.reach, self.rate / PI * turn)
            }
            false => 0,
        };
        if want > self.log2 {
            self.log2 = want;
            self.calm = 0;
        } else if want < self.log2 {
            self.calm += THINK;
            if self.calm >= self.hold {
                self.log2 -= 1;
                self.calm = 0;
            }
        } else {
            self.calm = 0;
        }
        self.log2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CoilBand, CoilKind, CoilShape, Coils, ValveLoop};

    const RATE: f32 = 48_000.0;

    // Nothing at all: what goes in comes out.
    #[derive(Clone, Copy)]
    struct Wire;

    // Struck, it gives a hump two milliseconds long, whatever its rate.
    #[derive(Clone, Copy)]
    struct Struck {
        rate: f32,
        since: Option<f32>,
    }

    impl Bend for Struck {
        fn retune(&mut self, rate: f32) {
            self.rate = rate;
        }
    }

    impl Struck {
        fn next(&mut self) -> f32 {
            let Some(at) = self.since else { return 0.0 };
            self.since = Some(at + 1.0 / self.rate);
            match at < 0.002 {
                true => 0.5 - 0.5 * (std::f32::consts::TAU * at / 0.002).cos(),
                false => 0.0,
            }
        }
    }

    #[test]
    fn what_is_struck_inside_comes_out_as_late_as_it_says_at_every_rate() {
        // An instrument's notes begin inside and only go down through
        // the filters. Told as late as a sound sent in, they were laid
        // nineteen samples early, and thirty-two in a render.
        for filters in [Filters::Playing, Filters::Rendering, Filters::Soon] {
            for log2 in 0..=MOST {
                let inner = Struck {
                    rate: 48_000.0,
                    since: None,
                };
                let mut bank = Oversampled::new(48_000.0, filters, inner);
                let next = |bank: &mut Oversampled<Struck>| {
                    bank.next(0.0, 0.0, log2, |inner, _, _| inner.next())
                };
                (0..200).for_each(|_| _ = next(&mut bank));
                bank.each(|inner| inner.since = Some(0.0));
                let out: Vec<f32> = (0..300).map(|_| next(&mut bank)).collect();
                let all: f32 = out.iter().sum();
                let middle: f32 = out.iter().zip(0..).map(|(x, i)| x * i as f32).sum::<f32>() / all;
                let late = middle - 48.0;
                let told = bank.delay_of_made() as f32;
                assert!(
                    (late - told).abs() <= 1.0,
                    "{filters:?} at {}x: {late} samples late, told {told}",
                    1 << log2
                );
            }
        }
    }

    impl Bend for Wire {
        fn retune(&mut self, _rate: f32) {}
    }

    fn db(x: f32) -> f32 {
        20.0 * x.max(1e-9).log10()
    }

    fn sine(hz: f32, n: usize) -> Vec<f32> {
        // Worked out in doubles: a float loses count of the angle long
        // before the end, and that would be heard as noise.
        (0..n)
            .map(|i| (std::f64::consts::TAU * hz as f64 * i as f64 / RATE as f64).sin() as f32)
            .collect()
    }

    #[test]
    fn a_sound_brought_to_half_the_rate_and_back_is_itself_late_as_far_up_as_is_heard() {
        // The full rate here is 96 kHz: tones to 20 kHz come back as
        // they went, `delay` samples late.
        // 71 dB under itself at 20 kHz is the worst of them, and 62
        // samples the delay.
        let mut worst = f64::NEG_INFINITY;
        for hz in [50.0, 1000.0, 10_000.0, 19_000.0, 20_000.0] {
            let mut halved = Halved::new();
            let late = halved.delay();
            let n = 9600;
            let x: Vec<f32> = (0..n)
                .map(|i| (std::f64::consts::TAU * hz * i as f64 / 96_000.0).sin() as f32)
                .collect();
            let mut out = Vec::with_capacity(n);
            for pair in x.as_chunks::<2>().0.iter() {
                let low = halved.down(pair[0], pair[1]);
                let (a, b) = halved.up(low);
                out.extend([a, b]);
            }
            let (mut off, mut was) = (0.0f64, 0.0f64);
            for i in 2000..n {
                off += (out[i] as f64 - x[i - late] as f64).powi(2);
                was += (x[i - late] as f64).powi(2);
            }
            worst = worst.max(10.0 * (off / was).log10());
        }
        assert!(worst <= -60.0, "a tone comes back {worst} dB off itself");
        // And a tone that would fold is held down: 30 kHz at 96 kHz
        // would come back as 18 kHz.
        let mut halved = Halved::new();
        let (mut left, mut was) = (0.0f64, 0.0f64);
        for i in 0..4800 {
            let at =
                |k: usize| (std::f64::consts::TAU * 30_000.0 * k as f64 / 96_000.0).sin() as f32;
            let low = halved.down(at(2 * i), at(2 * i + 1));
            if i >= 1000 {
                left += (low as f64).powi(2);
                was += 0.5;
            }
        }
        let folded = 10.0 * (left / was).log10();
        assert!(folded <= -75.0, "what would fold is {folded} dB down");
    }

    #[test]
    fn a_pair_at_twice_the_rate_with_nothing_done_is_the_pair_late_and_whole() {
        for rendering in [false, true] {
            let mut twice = Twice::new(rendering);
            let late = twice.delay();
            assert!(late > 0 && late < PAD);
            // Noise to the very top: nothing of it is lost.
            let mut seed = 3u32;
            let x: Vec<(f32, f32)> = (0..4000)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let a = (seed >> 8) as f32 / (1 << 23) as f32 - 1.0;
                    (a, -0.5 * a)
                })
                .collect();
            for (i, pair) in x.iter().enumerate() {
                let out = twice.next(*pair, |l, r| (l, r));
                if i >= late {
                    assert_eq!(out, x[i - late], "sample {i}");
                }
            }
        }
    }

    #[test]
    fn what_is_done_to_a_pair_at_twice_the_rate_comes_back_done_and_as_late() {
        let mut twice = Twice::new(true);
        let late = twice.delay();
        let tone = sine(1000.0, 8000);
        let mut worst = 0.0f32;
        for (i, x) in tone.iter().enumerate() {
            // The left doubled, and the right made of the left: what
            // works on a pair sees both at once.
            let out = twice.next((*x, 0.0), |l, _| (2.0 * l, -l));
            if i >= late + 200 {
                let was = tone[i - late];
                worst = worst.max((out.0 - 2.0 * was).abs().max((out.1 + was).abs()));
            }
        }
        assert!(worst < 1e-4, "{worst}");
        // Reset, it has forgotten: silence in is silence out at once.
        twice.reset();
        assert_eq!(twice.next((0.0, 0.0), |l, r| (l, r)), (0.0, 0.0));
        assert_eq!(twice.delay(), late);
    }

    // How far `out` is from `input` made `delay` late, at worst, once
    // the first `skip` samples are past.
    fn apart(input: &[f32], out: &[f32], delay: usize, skip: usize) -> f32 {
        (skip..out.len())
            .map(|i| (out[i] - input[i - delay]).abs())
            .fold(0.0, f32::max)
    }

    // How much of `hz` is in `x`, as the size of a sine.
    fn part(x: &[f32], hz: f32) -> f32 {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, v) in x.iter().enumerate() {
            let turn = 2.0 * std::f64::consts::PI * hz as f64 * i as f64 / RATE as f64;
            // A Hann window, so a tone between bins does not smear.
            let w = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / x.len() as f64).cos();
            re += *v as f64 * w * turn.cos();
            im += *v as f64 * w * turn.sin();
        }
        (4.0 * (re * re + im * im).sqrt() / x.len() as f64) as f32
    }

    const SETS: [Filters; 3] = [Filters::Playing, Filters::Rendering, Filters::Soon];

    #[test]
    fn a_bend_that_does_nothing_gives_back_the_very_samples_late() {
        // Not nearly: bit for bit, at every rate and through a change
        // of rate, since only what a bend adds meets a filter.
        let input = sine(1000.0, 6000);
        for rendering in SETS {
            for log2 in 0..=MOST {
                let mut over = Oversampled::new(RATE, rendering, Wire);
                let late = over.delay();
                let out: Vec<f32> = input
                    .iter()
                    .map(|x| over.next(*x, 0.0, log2, |_, x, _| x))
                    .collect();
                for i in late..out.len() {
                    assert_eq!(
                        out[i].to_bits(),
                        input[i - late].to_bits(),
                        "{rendering:?}, log2 {log2}, sample {i}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_bend_is_as_late_and_as_level_at_every_rate_to_the_top_of_the_band() {
        // A gain is the plainest bend. At 21 kHz, past where the
        // filters start to fall, the sound is still its true level:
        // the filters only ever had the difference.
        for hz in [1000.0, 21_000.0] {
            let input = sine(hz, 6000);
            for log2 in 0..=MOST {
                let mut over = Oversampled::new(RATE, false, Wire);
                let out: Vec<f32> = input
                    .iter()
                    .map(|x| over.next(*x, 0.0, log2, |_, x, _| x * 0.98))
                    .collect();
                let wanted: Vec<f32> = input.iter().map(|x| x * 0.98).collect();
                let off = apart(&wanted, &out, over.delay(), 2000);
                assert!(off < 0.021, "{hz} Hz, log2 {log2}: {off}");
                if hz < 2000.0 {
                    assert!(off < 1e-4, "{hz} Hz, log2 {log2}: {off}");
                }
            }
        }
    }

    #[test]
    fn the_delay_is_short_when_playing_and_longer_when_rendering() {
        let playing = Oversampled::new(RATE, false, Wire).delay();
        let rendering = Oversampled::new(RATE, true, Wire).delay();
        assert!(playing < 48, "playing: {playing}");
        assert!(
            rendering > playing && rendering < PAD,
            "rendering: {rendering}"
        );
    }

    #[test]
    fn the_soonest_filters_have_next_to_no_delay_at_any_rate() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            assert_eq!(Oversampled::new(rate, Filters::Soon, Wire).delay(), 5);
        }
    }

    // How loud what a bend adds comes out and how far round it is, in
    // degrees, against the sound as late as it is told: a gain is the
    // plainest bend, and what it adds is the sound itself, less.
    fn added(filters: Filters, log2: usize, hz: f32) -> (f32, f32) {
        let n = 48_000;
        let input = sine(hz, n);
        let mut over = Oversampled::new(RATE, filters, Wire);
        let out: Vec<f32> = input
            .iter()
            .map(|x| over.next(*x, 0.0, log2, |_, x, _| x * 0.5))
            .collect();
        let late = over.delay();
        let (re, im) = (n / 2..n).fold((0.0f64, 0.0f64), |(re, im), i| {
            let turn = std::f64::consts::TAU * hz as f64 * (i - late) as f64 / RATE as f64;
            let more = (input[i - late] - out[i]) as f64;
            (re + more * turn.sin(), im + more * turn.cos())
        });
        let level = 2.0 * re.hypot(im) / (n / 4) as f64;
        (db(level as f32), im.atan2(re).to_degrees() as f32)
    }

    #[test]
    fn with_the_soonest_filters_what_is_added_is_level_and_turned_only_at_the_top() {
        // How far round it may be, at each pitch: what is told of it in
        // `docs/quality.md`.
        let cases = [(100.0, 0.1), (1000.0, 0.2), (5000.0, 3.0), (10_000.0, 20.0)];
        for log2 in 1..=MOST {
            for (hz, most) in cases {
                let (level, turned) = added(Filters::Soon, log2, hz);
                assert!(level.abs() < 0.02, "log2 {log2}, {hz} Hz: {level} dB");
                assert!(
                    turned.abs() < most,
                    "log2 {log2}, {hz} Hz: {turned} degrees"
                );
            }
            // To the top of the band it is at its level all the same.
            let (level, _) = added(Filters::Soon, log2, 20_000.0);
            assert!(level.abs() < 0.02, "log2 {log2}, 20 kHz: {level} dB");
        }
    }

    #[test]
    fn mixed_with_the_dry_the_soonest_filters_leave_no_dips() {
        // Half of the sound and half of it bent, as a Mix does it, the
        // sound waiting as long as is told: at no pitch is it off by
        // more than what is turned of what was added, and that with a
        // full tone driven well into the curve, where a filter the sound
        // went through whole would take a bite out of the top of any.
        for log2 in 0..=MOST {
            for hz in [60.0, 1000.0, 5000.0, 10_000.0, 15_000.0, 20_000.0] {
                let level = |filters: Filters| {
                    let input = sine(hz, 24_000);
                    let mut over = Oversampled::new(RATE, filters, Wire);
                    let late = over.delay();
                    let out: Vec<f32> = (0..input.len())
                        .map(|i| {
                            let bent =
                                over.next(input[i], 0.0, log2, |_, x, _| (1.5 * x).tanh() / 1.5);
                            let dry = if i < late { 0.0 } else { input[i - late] };
                            0.5 * dry + 0.5 * bent
                        })
                        .collect();
                    db(part(&out[8000..], hz))
                };
                let off = level(Filters::Soon) - level(Filters::Playing);
                let most = [(20_000.0, 3.0), (15_000.0, 1.5), (0.0, 0.2)]
                    .into_iter()
                    .find(|(from, _)| hz >= *from)
                    .map_or(0.0, |(_, most)| most);
                assert!(off.abs() < most, "log2 {log2}, {hz} Hz: {off:.2} dB");
            }
        }
    }

    #[test]
    fn a_second_signal_arrives_with_the_sound() {
        // The bend gives back the second signal alone, so what comes
        // out shows when it got there.
        let side = sine(300.0, 6000);
        for (log2, filters) in (0..=MOST).flat_map(|k| SETS.map(|set| (k, set))) {
            let mut over = Oversampled::new(RATE, filters, Wire);
            let out: Vec<f32> = side
                .iter()
                .map(|s| over.next(0.0, *s, log2, |_, _, side| side))
                .collect();
            let off = apart(&side, &out, over.delay(), 2000);
            // Met to a part of a sample at the top rate.
            let most = if filters == Filters::Soon { 0.02 } else { 2e-3 };
            assert!(off < most, "{filters:?}, log2 {log2}: {off}");
        }
    }

    #[test]
    fn changing_rate_is_not_heard() {
        let input = sine(1000.0, 32_000);
        let mut over = Oversampled::new(RATE, false, Wire);
        let rates = [0, 3, 1, 4, 2, 0, 4, 0];
        let out: Vec<f32> = input
            .iter()
            .enumerate()
            .map(|(i, x)| over.next(*x, 0.0, rates[(i / 4000) % rates.len()], |_, x, _| x))
            .collect();
        let off = apart(&input, &out, over.delay(), 2000);
        assert!(off < 2e-3, "{off}");
        assert_eq!(over.log2(), 0);
    }

    // The most a bend that changes rate part way is off one that ran at
    // the new rate all along, in dB, over the twentieth of a second from
    // when the two have crossed: the worst of every change there is.
    fn thrown<T: Bend>(bend: T, input: &[f32], f: impl Fn(&mut T, f32) -> f32) -> (f32, String) {
        let at = input.len() - 2_800;
        let run = |rendering: Filters, first: usize, to: usize| -> Vec<f32> {
            let mut over = Oversampled::new(RATE, rendering, bend);
            let out = input.iter().enumerate().map(|(i, x)| {
                // All from one start, so that what is ringing before the
                // first sample is at one moment in every one.
                let log2 = match i {
                    0 => 0,
                    i if i < at => first,
                    _ => to,
                };
                over.next(*x, 0.0, log2, |bend, x, _| f(bend, x))
            });
            out.collect()
        };
        let mut worst = (f32::MIN, String::new());
        for rendering in SETS {
            for to in 0..=MOST {
                let held = run(rendering, to, to);
                for from in (0..=MOST).filter(|from| *from != to) {
                    let changed = run(rendering, from, to);
                    let off = (at + 400..held.len())
                        .map(|i| (changed[i] - held[i]).abs())
                        .fold(0.0, f32::max);
                    if db(off) > worst.0 {
                        worst = (db(off), format!("{rendering:?}, {from} to {to}"));
                    }
                }
            }
        }
        worst
    }

    // A bend with a memory has to be handed over at the very moment of
    // the sound it stands at. A core sums the sound up, so one that is
    // given a stretch of it twice, or misses one, is off by that much
    // until it has leaked away, most of a second later.
    #[test]
    fn a_core_that_changes_rate_goes_on_from_where_it_stood() {
        for (drive, iron) in [(0.5, 0.0), (1.0, 0.0), (1.0, 1.0)] {
            let mut core = crate::Transformer::new(RATE);
            core.set(crate::IronShape {
                drive,
                iron,
                ..crate::IronShape::default()
            });
            for hz in [50.0, 110.0] {
                let input: Vec<f32> = sine(hz, 15_123).iter().map(|x| 0.7 * x).collect();
                let (off, which) = thrown(core, &input, |core, x| core.next(x));
                assert!(
                    off < -70.0,
                    "drive {drive}, iron {iron}, {hz} Hz, {which}: {off:.1} dB"
                );
            }
        }
    }

    #[test]
    fn coils_and_valves_that_change_rate_go_on_from_where_they_stood() {
        let low: Vec<f32> = sine(60.0, 15_123).iter().map(|x| 0.7 * x).collect();
        for kind in [CoilKind::Bell, CoilKind::LowShelf] {
            for iron in [0.0, 1.0] {
                let mut coils = Coils::<2>::new(RATE);
                let coil = CoilShape {
                    drive: 0.7,
                    size: 100.0,
                    iron,
                };
                for (index, hz) in [80.0, 1500.0].into_iter().enumerate() {
                    let band = CoilBand {
                        kind,
                        hz,
                        gain_db: 9.0,
                        q: 1.0,
                    };
                    coils.set(index, &band, &coil);
                }
                let (off, which) = thrown(coils, &low, |coils, x| coils.next(x));
                assert!(off < -60.0, "{kind:?}, iron {iron}, {which}: {off:.1} dB");
            }
        }
        for stage in 0..3 {
            let mut tube = Tube::new(RATE);
            tube.set(TubeShape {
                stage,
                bias: 0.4,
                grid: 0.5,
                bloom: 0.5,
                feedback: 0.3,
                sag: 0.5,
                glow: 0.5,
            });
            let (off, which) = thrown(tube, &low, |tube, x| tube.next(2.0 * x, 0.0));
            assert!(off < -60.0, "stage {stage}, {which}: {off:.1} dB");
        }
    }

    // A setting that has stood at one since before the first sample is
    // one from the first sample, whatever the rate.
    #[test]
    fn it_starts_at_the_rate_it_is_asked_for_whatever_it_ran_at_before() {
        let x = sine(3000.0, 2000);
        let run = |bend: &mut Oversampled<Wire>, log2: usize| -> Vec<u32> {
            let one = |x: &f32| bend.next(2.0 * x, 0.0, log2, |_, x, _| x.tanh()).to_bits();
            x.iter().map(one).collect()
        };
        for (was, asked) in [(2, 2), (0, 2), (3, 1), (2, 0)] {
            let made = || Oversampled::new(RATE, false, Wire);
            let mut new = made();
            let first = run(&mut new, asked);
            assert_eq!(new.log2(), asked);
            let mut again = made();
            run(&mut again, was);
            again.reset(|_| {});
            assert_eq!(run(&mut again, asked), first, "{was} then {asked}");
            // Nothing had been heard, so there was nothing to fade from.
            let mut one = made();
            one.next(0.0, 0.0, asked, |_, x, _| x);
            assert_eq!(one.log2(), asked);
        }
    }

    #[test]
    fn what_goes_beside_the_sound_was_there_from_the_start() {
        for log2 in 0..=MOST {
            let mut over = Oversampled::new(RATE, false, Wire);
            for again in [false, true] {
                let mut least = f32::MAX;
                for x in sine(1000.0, 1_000) {
                    over.next(x, 1.0, log2, |_, x, beside| {
                        least = least.min(beside);
                        x
                    });
                }
                assert_eq!(least, 1.0, "log2 {log2}, after a reset {again}");
                over.reset(|_| {});
            }
        }
    }

    // A tank struck once and left to ring: were it handed over a moment
    // out, the two would cross out of step with one another.
    #[test]
    fn a_tank_that_rings_through_a_change_of_rate_stays_in_step() {
        let mut struck = ValveLoop::new(RATE, 7);
        struck.set_note(1760.0, 200.0);
        struck.set_tube(TubeShape::default(), 1);
        struck.strike(0.5);
        let nothing = vec![0.0; 4_800];
        let (off, which) = thrown(struck, &nothing, |tank, x| tank.next(x as f64, 0.5) as f32);
        assert!(off < -50.0, "{which}: {off:.1} dB");
    }

    // A sine at 5 kHz driven four times over into `tanh`: its ninth
    // harmonic is at 45 kHz, which at the plain rate folds to 3 kHz.
    fn folded(log2: usize, rendering: impl Into<Filters>) -> f32 {
        let input = sine(5000.0, 48_000);
        let mut over = Oversampled::new(RATE, rendering, Wire);
        let out: Vec<f32> = input
            .iter()
            .map(|x| over.next(*x * 4.0, 0.0, log2, |_, x, _| x.tanh()))
            .collect();
        part(&out[8000..], 3000.0)
    }

    #[test]
    fn what_folds_at_the_plain_rate_is_gone_at_a_higher_one() {
        let plain = folded(0, true);
        assert!(plain > 1e-2, "the test has nothing to find: {plain}");
        // The ninth is clear at four times; what is left there is
        // the twenty-ninth and up.
        let cases = [(2, false, 3e-4), (3, false, 1e-4), (4, false, 1e-4)];
        // With the steeper filters what is left is no longer folding
        // but the last of the filters' own images, beating with the
        // harmonics: under the floor all the same.
        let fine = [(2, true, 3e-4), (3, true, FLOOR), (4, true, FLOOR)];
        for (log2, rendering, most) in cases.into_iter().chain(fine) {
            let left = folded(log2, rendering);
            assert!(left < most, "log2 {log2}, rendering {rendering}: {left}");
        }
        // The soonest keep as much out as the others for playing.
        for (log2, _, most) in cases {
            let left = folded(log2, Filters::Soon);
            assert!(left < most, "log2 {log2}, the soonest: {left}");
        }
    }

    #[test]
    fn the_sum_abreast_is_the_sum() {
        let a: Vec<f32> = (0..TAPS).map(|i| (i as f32 * 0.37).sin()).collect();
        let b: Vec<f32> = (0..TAPS).map(|i| (i as f32 * 1.91).cos()).collect();
        let straight: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
        assert!((dot(&a, &b) - straight).abs() < 1e-4);
    }

    // What a rate leaves that the highest does not: the folded part.
    fn left_by(log2: usize, hz: f32, drive: f32) -> f32 {
        let input = sine(hz, 24_000);
        let run = |log2: usize| -> Vec<f32> {
            let mut over = Oversampled::new(RATE, true, Wire);
            input
                .iter()
                .map(|x| over.next(*x * drive, 0.0, log2, |_, x, _| x.tanh()))
                .collect()
        };
        let (got, best) = (run(log2), run(MOST));
        let sum: f32 = (4000..got.len()).map(|i| (got[i] - best[i]).powi(2)).sum();
        (sum / (got.len() - 4000) as f32).sqrt()
    }

    #[test]
    fn the_rate_chosen_keeps_what_folds_under_the_floor() {
        for hz in [100.0, 1000.0, 3000.0, 7000.0, 12_000.0, 17_000.0] {
            for drive in [0.05, 0.3, 1.0, 3.0, 8.0] {
                let log2 = Need::wanted(RATE, drive, hz);
                let left = left_by(log2, hz, drive);
                assert!(
                    left < 3.0 * FLOOR,
                    "{hz} Hz driven {drive}: chose {log2}, left {left}"
                );
            }
        }
    }

    #[test]
    fn nothing_is_spent_where_it_adds_nothing() {
        // A bass driven hard, and anything at all barely driven.
        let cases = [(60.0, 8.0), (200.0, 3.0), (17_000.0, 0.002), (1000.0, 0.1)];
        for (hz, drive) in cases {
            assert_eq!(Need::wanted(RATE, drive, hz), 0, "{hz} Hz driven {drive}");
        }
        // And the plain rate there is as good as the highest.
        assert!(left_by(0, 200.0, 3.0) < FLOOR);
    }

    #[test]
    fn a_rate_is_taken_up_at_once_and_let_go_slowly() {
        let mut need = Need::new(RATE);
        let bright = sine(9000.0, 4800);
        let dull = sine(80.0, 48_000);
        let up = bright
            .iter()
            .map(|x| need.next(*x * 4.0, 4.0))
            .max()
            .unwrap();
        let after_16: Vec<usize> = dull.iter().map(|x| need.next(*x * 4.0, 4.0)).collect();
        assert!(up >= 3, "a bright sound driven hard chose {up}");
        assert_eq!(after_16[2000], up, "let go within 40 ms");
        assert_eq!(*after_16.last().unwrap(), 0);
    }

    #[test]
    fn a_corner_in_reach_asks_for_the_most() {
        assert_eq!(Need::wanted(RATE, f32::INFINITY, 50.0), MOST);
    }

    use crate::{IronShape, PENTODE, STRAPPED, TRIODE, Transformer, Tube, TubeShape};

    // A valve set as `shape`, a sine at `hz` driven by `drive`, at
    // the rate `log2` or, with `None`, whatever `Need` chooses.
    fn valve(shape: TubeShape, hz: f32, drive: f32, log2: Option<usize>) -> (Vec<f32>, usize) {
        let mut tube = Tube::new(RATE);
        tube.set(shape);
        let mut over = Oversampled::new(RATE, true, tube);
        let mut need = Need::new(RATE);
        let mut top = 0;
        // A whole second, so that the offset a biased valve starts with
        // has gone: while it is still going it is no harmonic of the
        // note, and would be taken for something folded.
        let out = sine(hz, 48_000)
            .iter()
            .map(|x| {
                let x = x * drive;
                let chosen = need.next(x, tube.reach(x, 0.0));
                top = top.max(chosen);
                over.next(x, 0.0, log2.unwrap_or(chosen), |t, x, s| t.next(x, s))
            })
            .collect();
        (out, top)
    }

    #[test]
    fn the_rate_chosen_for_a_valve_keeps_what_folds_under_the_floor() {
        let shapes = [
            ("at rest", TubeShape::default()),
            (
                "a triode",
                TubeShape {
                    stage: TRIODE,
                    ..TubeShape::default()
                },
            ),
            (
                "strapped, with feedback",
                TubeShape {
                    stage: STRAPPED,
                    feedback: 0.6,
                    ..TubeShape::default()
                },
            ),
            (
                "a hard grid, biased, glowing",
                TubeShape {
                    stage: PENTODE,
                    grid: 0.8,
                    bias: 0.4,
                    glow: 0.7,
                    ..TubeShape::default()
                },
            ),
        ];
        for (name, shape) in shapes {
            for hz in [175.0, 2025.0, 9025.0, 16_025.0] {
                for drive in [0.1, 0.7, 3.0] {
                    let (got, chose) = valve(shape, hz, drive, None);
                    let left = strays(&got, hz);
                    // Where even the most is asked for, the most is
                    // what there is: a hard grid lifted and driven
                    // at the very top still leaves 80 dB down.
                    let allowed = if chose == MOST { 30.0 } else { 3.0 };
                    assert!(
                        left < allowed * FLOOR,
                        "{name}, {hz} Hz driven {drive}: chose {chose}, left {left}"
                    );
                }
            }
        }
        // And the test can tell: the same, held at the plain rate.
        let (plain, _) = valve(TubeShape::default(), 9025.0, 3.0, Some(0));
        assert!(strays(&plain, 9025.0) > 100.0 * FLOOR);
    }

    // What is in the last 1920 samples of `x` that can be heard and is
    // not `hz` or a harmonic of it. Every multiple of 25 Hz fits that
    // many samples a whole number of times, so a tone at one can be
    // taken out exactly, and what folds lands between its harmonics.
    // What lies above 20 kHz is taken out too: the filters are made
    // to let the fold fall there, where it is not heard.
    fn strays(x: &[f32], hz: f32) -> f32 {
        let tail = &x[x.len() - 1920..];
        let mut left: Vec<f64> = tail.iter().map(|v| *v as f64).collect();
        let mean = left.iter().sum::<f64>() / 1920.0;
        left.iter_mut().for_each(|v| *v -= mean);
        let harmonics = (1..)
            .map(|n| n as f64 * hz as f64)
            .take_while(|f| *f < 20_000.0);
        let above = (800..960).map(|bin| bin as f64 * 25.0);
        for tone in harmonics.chain(above) {
            let turn = |i: usize| std::f64::consts::TAU * tone * i as f64 / RATE as f64;
            let re = (0..1920).map(|i| left[i] * turn(i).cos()).sum::<f64>() / 960.0;
            let im = (0..1920).map(|i| left[i] * turn(i).sin()).sum::<f64>() / 960.0;
            (0..1920).for_each(|i| left[i] -= re * turn(i).cos() + im * turn(i).sin());
        }
        // And the very top, which has a cosine and no sine.
        let top = (0..1920)
            .map(|i| left[i] * if i % 2 == 0 { 1.0 } else { -1.0 })
            .sum::<f64>()
            / 1920.0;
        (0..1920).for_each(|i| left[i] -= top * if i % 2 == 0 { 1.0 } else { -1.0 });
        (left.iter().map(|v| v * v).sum::<f64>() / 1920.0).sqrt() as f32
    }

    // A tone at `hz` through a bend held at `log2` or, with `None`, at
    // whatever is chosen: what folds, and the highest rate asked for.
    // Two seconds, so that the lean a core starts with has leaked away.
    fn folds<T: Bend>(
        bend: T,
        (hz, level): (f32, f32),
        log2: Option<usize>,
        f: impl Fn(&mut T, f32) -> f32,
        choose: impl Fn(&mut Need, f32, &T) -> usize,
    ) -> (f32, usize) {
        let mut over = Oversampled::new(RATE, true, bend);
        let mut need = Need::new(RATE);
        let mut top = 0;
        let out: Vec<f32> = sine(hz, 96_000)
            .iter()
            .map(|x| {
                let x = x * level;
                let chosen = choose(&mut need, x, over.inner());
                top = top.max(chosen);
                over.next(x, 0.0, log2.unwrap_or(chosen), |b, x, _| f(b, x))
            })
            .collect();
        (strays(&out, hz), top)
    }

    fn core(drive: f32, size: f32, iron: f32) -> Transformer {
        let mut core = Transformer::new(RATE);
        core.set(IronShape {
            drive,
            size,
            iron,
            ..IronShape::default()
        });
        core
    }

    fn core_folds(core: Transformer, tone: (f32, f32), log2: Option<usize>) -> (f32, usize) {
        folds(
            core,
            tone,
            log2,
            |core, x| core.next(x),
            |need, x, core| need.next(x, core.reach()),
        )
    }

    fn bell(hz: f32, drive: f32, iron: f32) -> crate::Inductor {
        let mut coil = crate::Inductor::new(RATE);
        let band = CoilBand {
            kind: CoilKind::Bell,
            hz,
            gain_db: 15.0,
            q: 3.0,
        };
        let size = 100.0;
        coil.set(&band, &CoilShape { drive, size, iron });
        coil
    }

    fn bell_folds(coil: crate::Inductor, tone: (f32, f32), log2: Option<usize>) -> (f32, usize) {
        folds(
            coil,
            tone,
            log2,
            |coil, x| coil.next(x),
            |need, x, coil| need.next(x, coil.reach()),
        )
    }

    // Steel's lag lets go at a corner each time the flux has turned,
    // which no smooth curve does, whether it is driven or not.
    #[test]
    fn the_rate_chosen_for_a_steel_core_keeps_what_folds_under_the_floor() {
        // (drive, size, iron, hz, level)
        let cases = [
            (0.0, 60.0, 1.0, 175.0, 0.7),
            (0.5, 60.0, 1.0, 325.0, 0.7),
            (0.5, 60.0, 1.0, 1525.0, 0.7),
            (1.0, 60.0, 0.3, 4025.0, 0.7),
            (0.5, 400.0, 1.0, 6025.0, 0.7),
            (0.5, 60.0, 0.1, 425.0, 0.2),
        ];
        for (drive, size, iron, hz, level) in cases {
            let core = core(drive, size, iron);
            let (left, chose) = core_folds(core, (hz, level), None);
            assert!(
                left < 3.0 * FLOOR,
                "drive {drive}, size {size}, iron {iron}, {hz} Hz: chose {chose}, left {:.0} dB",
                db(left)
            );
        }
    }

    #[test]
    fn the_rate_chosen_for_a_coil_on_steel_keeps_what_folds_under_the_floor() {
        // (band, drive, iron, hz, level)
        let cases = [
            (150.0, 0.3, 1.0, 175.0, 0.5),
            (1000.0, 0.3, 1.0, 1025.0, 0.5),
            (1000.0, 1.0, 0.3, 1025.0, 0.5),
            (3000.0, 0.7, 1.0, 3025.0, 0.5),
            (5000.0, 0.7, 1.0, 5025.0, 0.5),
            (5000.0, 1.0, 1.0, 5025.0, 0.7),
            (8000.0, 1.0, 1.0, 6025.0, 0.7),
        ];
        for (band, drive, iron, hz, level) in cases {
            let (left, chose) = bell_folds(bell(band, drive, iron), (hz, level), None);
            assert!(
                left <= FLOOR,
                "band {band}, drive {drive}, iron {iron}: chose {chose}, left {:.0} dB",
                db(left)
            );
        }
    }

    // Not a test of anything: prints what a coil on steel folds held at
    // each rate, and where it is left at the rate chosen, for
    // `docs/quality.md`.
    // `cargo test --release -p kit-dsp what_a_coil_on_steel_folds -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_a_coil_on_steel_folds() {
        // (band, drive, iron, hz, level)
        let cases = [
            (150.0, 0.3, 1.0, 175.0, 0.5),
            (1000.0, 0.3, 1.0, 1025.0, 0.5),
            (1000.0, 1.0, 0.3, 1025.0, 0.5),
            (3000.0, 0.7, 1.0, 3025.0, 0.5),
            (5000.0, 0.7, 1.0, 5025.0, 0.5),
            (5000.0, 1.0, 1.0, 1525.0, 0.7),
            (5000.0, 1.0, 1.0, 5025.0, 0.7),
            (8000.0, 1.0, 1.0, 6025.0, 0.7),
        ];
        for (band, drive, iron, hz, level) in cases {
            let coil = bell(band, drive, iron);
            let held: Vec<String> = (0..=MOST)
                .map(|k| format!("{:.0}", db(bell_folds(coil, (hz, level), Some(k)).0)))
                .collect();
            let (left, chose) = bell_folds(coil, (hz, level), None);
            println!(
                "{band} Hz, drive {drive}, iron {iron}, a tone at {hz}: {} dB; chose {}x, {:.0} dB",
                held.join(" "),
                1 << chose,
                db(left)
            );
        }
    }

    // Worked between samples, the lag folds no more at 4 times the
    // rate than it did at 16 worked at them, which was 95 dB down here.
    #[test]
    fn a_steel_core_folds_little_at_four_times_the_rate() {
        let held = |log2| db(core_folds(core(0.5, 60.0, 1.0), (1525.0, 0.7), Some(log2)).0);
        assert!(held(0) < -52.0, "1x: {:.0} dB", held(0));
        assert!(held(1) < -80.0, "2x: {:.0} dB", held(1));
        assert!(held(2) < -100.0, "4x: {:.0} dB", held(2));
    }

    // And a coil's less at 8 times than it did at 16, which was 100 dB
    // down in the first of these and 91 in the second.
    #[test]
    fn a_coil_on_steel_folds_little_at_eight_times_the_rate() {
        for (band, hz) in [(5000.0, 5025.0), (8000.0, 6025.0)] {
            let held = |log2| db(bell_folds(bell(band, 1.0, 1.0), (hz, 0.7), Some(log2)).0);
            assert!(held(1) < -68.0, "{band} Hz at 2x: {:.0} dB", held(1));
            assert!(held(2) < -88.0, "{band} Hz at 4x: {:.0} dB", held(2));
            assert!(held(3) < -108.0, "{band} Hz at 8x: {:.0} dB", held(3));
        }
    }

    // A tone that never moves the flux through the lag's play has no
    // corner in it, and none is to be guessed at.
    #[test]
    fn a_tone_too_small_for_the_lag_folds_nothing_at_any_rate() {
        for hz in [9025.0, 15_025.0] {
            for log2 in [0, 1] {
                let left = db(core_folds(core(0.5, 60.0, 0.3), (hz, 0.5), Some(log2)).0);
                assert!(left < -130.0, "{hz} Hz, log2 {log2}: {left:.0} dB");
            }
        }
    }

    // Steel as it was when its lag was worked at the samples, with
    // nothing between them: what a core at 16 times is to sound like.
    #[derive(Clone, Copy)]
    struct Plainly {
        rate: f64,
        flux: f64,
        lag: f64,
        bent: f64,
    }
    impl Bend for Plainly {
        fn retune(&mut self, rate: f32) {
            self.rate = rate as f64;
        }
    }
    impl Plainly {
        fn next(&mut self, x: f32) -> f32 {
            let scale = std::f64::consts::TAU * 60.0 / self.rate;
            let leak = (-std::f64::consts::TAU * 1.5 / self.rate).exp();
            self.flux = self.flux * leak + x as f64 * scale;
            self.lag = self.lag.clamp(self.flux - 0.02, self.flux + 0.02);
            let felt = 0.5 * (self.flux + self.lag);
            let bent = (felt * 2.0).tanh() / 2.0 - self.flux;
            let out = x as f64 + (bent - self.bent) / scale;
            self.bent = bent;
            out as f32
        }
    }

    #[test]
    fn at_sixteen_times_a_steel_core_sounds_as_it_did() {
        let input: Vec<f32> = (sine(41.0, 48_000).iter())
            .zip(sine(330.0, 48_000).iter().zip(&sine(2100.0, 48_000)))
            .map(|(low, (mid, high))| 0.5 * low + 0.2 * mid + 0.1 * high)
            .collect();
        let was = Plainly {
            rate: RATE as f64,
            flux: 0.0,
            lag: 0.0,
            bent: 0.0,
        };
        let mut was = Oversampled::new(RATE, true, was);
        let mut is = Oversampled::new(RATE, true, core(0.5, 60.0, 1.0));
        let mut off = 0.0f64;
        for (i, x) in input.iter().enumerate() {
            let a = was.next(*x, 0.0, MOST, |core, x, _| core.next(x));
            let b = is.next(*x, 0.0, MOST, |core, x, _| core.next(x));
            if i >= 4_800 {
                off += (a as f64 - b as f64).powi(2);
            }
        }
        let off = 10.0 * (off / 43_200.0).log10();
        assert!(off < -90.0, "{off:.0} dB");
    }

    // A bell of 15 dB at 1 kHz on a coil of steel, with its lag worked
    // at the samples: what a coil at 16 times is to sound like.
    #[derive(Clone, Copy)]
    struct PlainCoil {
        rate: f64,
        flux: f64,
        charge: f64,
        full: f64,
        lag: f64,
    }
    impl Bend for PlainCoil {
        fn retune(&mut self, rate: f32) {
            self.rate = rate as f64;
        }
    }
    impl PlainCoil {
        fn next(&mut self, x: f32) -> f32 {
            let x = x as f64;
            let amp = 10f64.powf(15.0 / 40.0);
            let g = (std::f64::consts::PI * 1000.0 / self.rate).tan();
            let damped = 1.0 / (3.0 * amp);
            let push = crate::coil_push(&PLAIN_COIL, 1000.0);
            let (mut full, mut lag, mut flux, mut current) = (self.full, self.lag, 0.0, 0.0);
            for _ in 0..2 {
                let hard = (1.0 + (1.0 / crate::COIL_FLOOR as f64 - 1.0) * full + 0.5) / 1.5;
                let k = damped + 0.6 * full;
                let held = -lag / 3.0;
                flux = (g * (x - self.charge - (k + g) * held) + self.flux)
                    / (1.0 + g * hard * (k + g));
                full = crate::coil_fill((flux * push) as f32, 1.0) as f64;
                lag = self.lag.clamp(flux - 0.12 / push, flux + 0.12 / push);
                current = hard * flux - lag / 3.0;
            }
            self.flux = 2.0 * flux - self.flux;
            self.charge += 2.0 * g * current;
            (self.full, self.lag) = (full, lag);
            (x + damped * (amp * amp - 1.0) * current) as f32
        }
    }
    const PLAIN_COIL: CoilShape = CoilShape {
        drive: 1.0,
        size: 100.0,
        iron: 1.0,
    };

    #[test]
    fn at_sixteen_times_a_coil_on_steel_sounds_as_it_did() {
        let input: Vec<f32> = (sine(41.0, 48_000).iter())
            .zip(sine(330.0, 48_000).iter().zip(&sine(1100.0, 48_000)))
            .map(|(low, (mid, high))| 0.5 * low + 0.2 * mid + 0.2 * high)
            .collect();
        let was = PlainCoil {
            rate: RATE as f64,
            flux: 0.0,
            charge: 0.0,
            full: 0.0,
            lag: 0.0,
        };
        let mut was = Oversampled::new(RATE, true, was);
        let mut is = Oversampled::new(RATE, true, bell(1000.0, 1.0, 1.0));
        let (mut off, mut size) = (0.0f64, 0.0f64);
        for (i, x) in input.iter().enumerate() {
            let a = was.next(*x, 0.0, MOST, |coil, x, _| coil.next(x)) as f64;
            let b = is.next(*x, 0.0, MOST, |coil, x, _| coil.next(x)) as f64;
            if i >= 4_800 {
                off += (a - b).powi(2);
                size += (b - *x as f64).powi(2);
            }
        }
        let off = 10.0 * (off / size).log10();
        assert!(off < -90.0, "{off:.0} dB");
        // And the lag is in it to be told: the two are not one coil.
        assert!(off > -200.0, "{off:.0} dB");
    }

    // Iron turned down in the middle of a sound: what steel did is not
    // held against nickel.
    #[test]
    fn a_core_or_a_coil_turned_to_nickel_wants_no_more_for_having_been_steel() {
        let mut core = core(0.5, 60.0, 1.0);
        let mut coil = bell(1000.0, 0.5, 1.0);
        for x in sine(1025.0, 9_600) {
            core.next(0.7 * x);
            coil.next(0.7 * x);
        }
        assert!(core.reach().jumps > 0.0 && coil.reach().rounded > 0.0);
        core.set(IronShape {
            drive: 0.5,
            ..IronShape::default()
        });
        coil.set(&CoilBand::default(), &CoilShape::default());
        for reach in [core.reach(), coil.reach()] {
            assert!(reach.is_smooth(), "{reach:?}");
        }
    }

    // Four bends that break the sound alike fold twice as loud as one,
    // and are given the rate one breaking it twice as hard would be.
    #[test]
    fn bends_together_want_the_rate_of_one_that_breaks_as_hard_as_all_of_them() {
        let made: [fn(f64) -> Reach; 4] = [
            |jumps| Reach {
                jumps,
                ..Reach::from(0.2)
            },
            |corners| Reach {
                corners,
                ..Reach::from(0.2)
            },
            |rounded| Reach {
                rounded,
                ..Reach::from(0.2)
            },
            |bends| Reach {
                bends,
                ..Reach::from(0.2)
            },
        ];
        for (kind, make) in made.into_iter().enumerate() {
            let mut given = std::collections::BTreeSet::new();
            for tens in -16..=32 {
                let one = 10f64.powi(tens);
                let four = (0..4)
                    .map(|_| make(one))
                    .fold(Reach::default(), Reach::with);
                let hard = Need::wanted(RATE, make(4.0 * one), 440.0);
                assert_eq!(Need::wanted(RATE, four, 440.0), hard, "{kind} at 1e{tens}");
                given.insert(hard);
            }
            assert_eq!(
                (given.first(), given.last()),
                (Some(&0), Some(&MOST)),
                "{kind}"
            );
        }
    }

    // Nickel has no lag, so nothing about its rate is changed by what
    // steel wants.
    #[test]
    fn nickel_is_given_the_rate_its_curve_wants_and_no_more() {
        let cases = [
            // (drive, size, hz, the rate)
            (0.0, 60.0, 60.0, 0),
            (0.5, 60.0, 60.0, 0),
            (1.0, 60.0, 35.0, 0),
            (1.0, 60.0, 8025.0, 0),
            (1.0, 1000.0, 4025.0, 1),
            (1.0, 1000.0, 8025.0, 1),
        ];
        for (drive, size, hz, want) in cases {
            let (_, chose) = core_folds(core(drive, size, 0.0), (hz, 0.9), None);
            assert_eq!(chose, want, "core, drive {drive}, size {size}, {hz} Hz");
        }
        for (band, drive, hz, want) in [(100.0, 1.0, 100.0, 0), (5000.0, 1.0, 5025.0, 1)] {
            let (_, chose) = bell_folds(bell(band, drive, 0.0), (hz, 0.5), None);
            assert_eq!(chose, want, "coil at {band}, drive {drive}");
        }
    }

    #[test]
    fn a_valve_at_rest_fed_a_gentle_bass_runs_at_the_plain_rate() {
        let (_, chose) = valve(TubeShape::default(), 80.0, 2.0, None);
        assert_eq!(chose, 0);
    }

    #[test]
    fn a_core_sounds_the_same_at_any_rate_where_nothing_folds() {
        // A bass into a driven core: its harmonics are far below any
        // rate's half, so every rate should give the same sound.
        let shape = IronShape {
            drive: 0.7,
            iron: 0.5,
            ..IronShape::default()
        };
        let run = |log2: usize| -> Vec<f32> {
            let mut core = Transformer::new(RATE);
            core.set(shape);
            let mut over = Oversampled::new(RATE, true, core);
            over.each(|c| c.set(shape));
            sine(70.0, 24_000)
                .iter()
                .map(|x| over.next(x * 0.8, 0.0, log2, |c, x, _| c.next(x)))
                .collect()
        };
        let plain = run(0);
        assert!(
            apart(&sine(70.0, 24_000), &plain, 0, 12_000) > 1e-3,
            "nothing bent"
        );
        for log2 in 1..=MOST {
            let got = run(log2);
            let off = (12_000..got.len())
                .map(|i| (got[i] - plain[i]).abs())
                .fold(0.0, f32::max);
            assert!(off < 2e-3, "log2 {log2}: {off}");
        }
    }

    // Not a test of anything: prints how far the filters' sums in
    // singles are from the same sums in doubles, for
    // `docs/quality.md`.
    // `cargo test --release -p kit-dsp what_singles_cost_the_filters -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_singles_cost_the_filters() {
        for (name, down) in [("playing", 100.0), ("rendering", 140.0)] {
            for stage in 0..MOST {
                let taps = design(stage, down);
                let sound: Vec<f32> = (0..48_000 + taps.len)
                    .map(|i| 0.5 * (i as f32 * 0.131).sin() + 0.3 * (i as f32 * 0.0041).sin())
                    .collect();
                let (mut off, mut size) = (0.0f64, 0.0f64);
                for at in 0..48_000 {
                    let run = &sound[at..at + taps.len];
                    let single = abreast(&taps.coef[..taps.len], run) as f64;
                    let double: f64 = taps.coef[..taps.len]
                        .iter()
                        .zip(run)
                        .map(|(a, b)| *a as f64 * *b as f64)
                        .sum();
                    off += (single - double).powi(2);
                    size += double.powi(2);
                }
                println!(
                    "{name}, doubling {stage}: {} taps, the sum in singles is off by {:.0} dB",
                    taps.len,
                    10.0 * (off / size).log10()
                );
            }
        }
    }

    // Not a test of anything: prints what three coils cost at the rate
    // chosen for them, on a made mix with and without a bright tone in it,
    // for `docs/performance.md`.
    // `cargo test --release -p kit-dsp what_three_coils_cost -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_three_coils_cost() {
        const N: usize = 192_000;
        let mut seed = 5u32;
        let mut slow = [0.0f32; 2];
        let plain: Vec<f32> = (0..N)
            .map(|i| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let hiss = (seed >> 8) as f32 / (1 << 24) as f32 - 0.5;
                slow[0] += 0.01 * (hiss - slow[0]);
                slow[1] += 0.1 * (hiss - slow[1]);
                let beat = (-((i % 24_000) as f32) / 6_000.0).exp();
                let tone = |hz: f32| (2.0 * PI * hz * i as f32 / RATE).sin();
                slow[0]
                    + 0.4 * slow[1]
                    + 0.025 * hiss
                    + 0.5 * beat * tone(55.0)
                    + 0.1 * tone(1100.0)
            })
            .collect();
        let bright: Vec<f32> = (plain.iter().zip(sine(5100.0, N)))
            .map(|(x, tone)| x + 0.2 * tone)
            .collect();
        for iron in [0.0, 0.3, 1.0] {
            let mut coils: Coils<3> = Coils::new(RATE);
            let coil = CoilShape {
                drive: 0.7,
                size: 100.0,
                iron,
            };
            for (i, (hz, gain_db)) in [(80.0, 6.0), (700.0, 5.0), (5000.0, 6.0)]
                .into_iter()
                .enumerate()
            {
                let (kind, q) = (CoilKind::Bell, 1.0);
                #[rustfmt::skip]
                coils.set(i, &CoilBand { kind, hz, gain_db, q }, &coil);
            }
            for (name, input) in [("a mix", &plain), ("a bright mix", &bright)] {
                let mut best = f64::MAX;
                let mut rates = [0; MOST + 1];
                for _ in 0..9 {
                    let mut over = Oversampled::new(RATE, false, coils);
                    let mut need = Need::new(RATE);
                    rates = [0; MOST + 1];
                    let began = std::time::Instant::now();
                    for x in input {
                        let log2 = need.next(*x, over.inner().reach());
                        rates[log2] += 1;
                        std::hint::black_box(over.next(*x, 0.0, log2, |c, x, _| c.next(x)));
                    }
                    best = best.min(began.elapsed().as_secs_f64());
                }
                println!(
                    "iron {iron}, {name}: {:.2}% of a core, rates {:?}% of the time",
                    best * RATE as f64 / N as f64 * 100.0,
                    rates.map(|r| r * 100 / N)
                );
            }
        }
    }

    #[test]
    #[ignore = "prints how far round the soonest filters turn what is added"]
    fn how_far_round_the_soonest_turn() {
        for log2 in 1..=MOST {
            for hz in [
                500.0, 2000.0, 5000.0, 8000.0, 10_000.0, 12_000.0, 15_000.0, 20_000.0,
            ] {
                let (level, turned) = added(Filters::Soon, log2, hz);
                println!(
                    "x{}, {hz} Hz: {level:.3} dB, {turned:.1} degrees",
                    1 << log2
                );
            }
        }
    }

    // Not a test of anything: prints what each rate costs, for
    // `docs/performance.md`.
    // `cargo test --release -p kit-dsp what_each_rate_costs -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_each_rate_costs() {
        let input = sine(1000.0, 480_000);
        for rendering in SETS {
            for log2 in 0..=MOST {
                let cost = |valve: bool| {
                    let mut over = Oversampled::new(RATE, rendering, Tube::new(RATE));
                    let began = std::time::Instant::now();
                    let sum: f32 = input
                        .iter()
                        .map(|x| {
                            over.next(*x, 0.0, log2, |t, x, s| match valve {
                                true => t.next(x, s),
                                false => x,
                            })
                        })
                        .sum();
                    std::hint::black_box(sum);
                    began.elapsed().as_secs_f64() / 10.0 * 100.0
                };
                println!(
                    "{rendering:?}, x{}: filters {:.3}% of a core; with a valve {:.3}%",
                    1 << log2,
                    cost(false),
                    cost(true)
                );
            }
        }
    }
}
