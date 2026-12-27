//! What a chain puts round each plugin in it, the same for all of
//! them: on or off, the kit's Mix by band, its level matching and a
//! trim. What came into the step waits as long as the plugin is late,
//! so each of these is against the same moment of the song.
//!
//! It also looks at what the plugin makes. One that gives something
//! that is not a number, or is far too loud to be meant, is left out
//! from that sample on, and says so.

use crate::stage::{Plays, Song};
use kit::level::db_to_gain;
use kit_dsp::{BandMix, Bands, Match, Smooth};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

// How fast a moved lever is followed, in ms.
const EASE_MS: f32 = 20.0;
// The loudest anything is taken to mean: 40 dB over full scale.
const TOO_LOUD: f32 = 100.0;
const BORDERS: usize = kit_dsp::MOST_BANDS - 1;

/// How a step is set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wear {
    pub on: bool,
    pub matched: bool,
    /// In dB, after the matching.
    pub trim: f32,
    pub mix: BandMix,
}

impl Default for Wear {
    fn default() -> Self {
        Self {
            on: true,
            matched: true,
            trim: 0.0,
            mix: BandMix::plain(1.0),
        }
    }
}

/// The same, where the audio thread can see it.
pub struct Levers {
    on: AtomicBool,
    matched: AtomicBool,
    trim: AtomicU32,
    count: AtomicU32,
    borders: [AtomicU32; BORDERS],
    mixes: [AtomicU32; kit_dsp::MOST_BANDS],
    out: AtomicBool,
    // How much the matching last turned it up by.
    gain: AtomicU32,
}

impl Levers {
    pub fn new(wear: Wear) -> Self {
        let levers = Self {
            on: AtomicBool::new(true),
            matched: AtomicBool::new(true),
            trim: AtomicU32::new(0),
            count: AtomicU32::new(1),
            borders: Default::default(),
            mixes: Default::default(),
            out: AtomicBool::new(false),
            gain: AtomicU32::new(1f32.to_bits()),
        };
        levers.set(wear);
        levers
    }

    pub fn set(&self, wear: Wear) {
        let put = |slot: &AtomicU32, x: f32| slot.store(x.to_bits(), Ordering::Relaxed);
        self.on.store(wear.on, Ordering::Relaxed);
        self.matched.store(wear.matched, Ordering::Relaxed);
        put(&self.trim, wear.trim);
        let borders = self.borders.iter().zip(wear.mix.borders);
        borders.for_each(|(slot, x)| put(slot, x));
        let mixes = self.mixes.iter().zip(wear.mix.mixes);
        mixes.for_each(|(slot, x)| put(slot, x));
        self.count.store(wear.mix.count as u32, Ordering::Relaxed);
    }

    pub fn wear(&self) -> Wear {
        let get = |slot: &AtomicU32| f32::from_bits(slot.load(Ordering::Relaxed));
        Wear {
            on: self.on.load(Ordering::Relaxed),
            matched: self.matched.load(Ordering::Relaxed),
            trim: get(&self.trim),
            mix: BandMix {
                count: self.count.load(Ordering::Relaxed) as usize,
                borders: std::array::from_fn(|k| get(&self.borders[k])),
                mixes: std::array::from_fn(|k| get(&self.mixes[k])),
            },
        }
    }

    /// What the matching last did, as a gain.
    pub fn gain(&self) -> f32 {
        f32::from_bits(self.gain.load(Ordering::Relaxed))
    }

    /// Whether the plugin has been left out for what it gave.
    pub fn is_out(&self) -> bool {
        self.out.load(Ordering::Relaxed)
    }

    pub fn try_again(&self) {
        self.out.store(false, Ordering::Relaxed);
    }
}

/// A plugin with all that round it.
pub struct Worn {
    plays: Box<dyn Plays>,
    levers: Arc<Levers>,
    // What came in, for as long as the plugin is late, and where in it
    // the next goes.
    dry: Vec<[f32; 2]>,
    at: usize,
    came: [Vec<f32>; 2],
    bands: Bands,
    matcher: Match,
    trim: Smooth,
    on: Smooth,
}

impl Worn {
    /// `plays` with `levers` round it, itself `late` samples late. It
    /// is later by what its bands need as they are now set, for good.
    /// It plays blocks of up to `block`.
    pub fn new(
        rate: f32,
        plays: Box<dyn Plays>,
        late: usize,
        levers: Arc<Levers>,
        block: usize,
    ) -> Self {
        let wear = levers.wear();
        let mut bands = Bands::new(rate, wear.mix.latency_ms());
        bands.start(wear.mix);
        Self {
            plays,
            levers,
            dry: vec![[0.0; 2]; late],
            at: 0,
            came: std::array::from_fn(|_| vec![0.0; block]),
            bands,
            matcher: Match::new(rate),
            trim: Smooth::new(db_to_gain(wear.trim), EASE_MS, rate),
            on: Smooth::new(if wear.on { 1.0 } else { 0.0 }, EASE_MS, rate),
        }
    }

    pub fn late(&self) -> usize {
        self.dry.len() + self.bands.delay()
    }

    // What came in as long ago as the plugin is late.
    fn waited(&mut self, now: [f32; 2]) -> [f32; 2] {
        let long = self.dry.len();
        let Some(slot) = self.dry.get_mut(self.at) else {
            return now;
        };
        self.at = (self.at + 1) % long;
        std::mem::replace(slot, now)
    }
}

impl Plays for Worn {
    fn play(&mut self, [l, r]: [&mut [f32]; 2], key: [&[f32]; 2], song: &Song) {
        let n = l.len();
        let wear = self.levers.wear();
        self.bands.tend(wear.mix);
        let trim = db_to_gain(wear.trim);
        let on = if wear.on { 1.0 } else { 0.0 };
        self.came[0][..n].copy_from_slice(l);
        self.came[1][..n].copy_from_slice(r);
        let mut out = self.levers.is_out();
        self.plays.play([&mut *l, &mut *r], key, song);

        let mut last = 1.0;
        for i in 0..n {
            let dry = self.waited([self.came[0][i], self.came[1][i]]);
            let made = [l[i], r[i]];
            let sound = |x: f32| x.abs() < TOO_LOUD;
            if !out && !made.into_iter().all(sound) {
                out = true;
                self.levers.out.store(true, Ordering::Relaxed);
            }
            let wet = if out { dry } else { made };
            let mixed = [0, 1].map(|ch| self.bands.next(ch, dry[ch], wet[ch]));
            let dry = [0, 1].map(|ch| self.bands.wait(ch, dry[ch]));
            let came = self.matcher.came(0, dry[0]) + self.matcher.came(1, dry[1]);
            let went = self.matcher.made(0, mixed[0]) + self.matcher.made(1, mixed[1]);
            let gain = self.matcher.next(came, went, wear.matched);
            last = gain;
            let gain = gain * self.trim.next(trim);
            let on = self.on.next(if out { 0.0 } else { on });
            let given = |ch: usize| match on == 1.0 {
                true => mixed[ch] * gain,
                false => dry[ch] + (mixed[ch] * gain - dry[ch]) * on,
            };
            (l[i], r[i]) = (given(0), given(1));
        }
        self.levers.gain.store(last.to_bits(), Ordering::Relaxed);
    }

    fn reset(&mut self) {
        self.plays.reset();
        self.dry.fill([0.0; 2]);
        self.bands.reset();
        self.matcher.reset();
    }
}
