//! What a chain puts round each plugin in it, the same for all of
//! them: on or off, the kit's Mix by band, its level matching and a
//! trim. What came into the step waits as long as the plugin is late,
//! so each of these is against the same moment of the song.
//!
//! What an instrument makes is added to what came in, so that nothing
//! before it is lost. Its Mix is how much of it is, its trim turns only
//! what it adds, and it is matched to nothing: how loud it is has
//! nothing to do with what happened to come before it.
//!
//! It also looks at what the plugin makes. One that gives something
//! that is not a number, or is far too loud to be meant, is left out
//! from that sample on, and says so.

use crate::stage::{Plays, Song};
use kit::Event;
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
    /// Whether it is told what is played to the chain.
    pub notes: bool,
}

impl Default for Wear {
    fn default() -> Self {
        Self {
            on: true,
            matched: true,
            trim: 0.0,
            mix: BandMix::plain(1.0),
            notes: true,
        }
    }
}

/// The same, where the audio thread can see it.
pub struct Levers {
    on: AtomicBool,
    matched: AtomicBool,
    notes: AtomicBool,
    trim: AtomicU32,
    count: AtomicU32,
    at_once: AtomicBool,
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
            notes: AtomicBool::new(true),
            trim: AtomicU32::new(0),
            count: AtomicU32::new(1),
            at_once: AtomicBool::new(false),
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
        self.notes.store(wear.notes, Ordering::Relaxed);
        put(&self.trim, wear.trim);
        let borders = self.borders.iter().zip(wear.mix.borders);
        borders.for_each(|(slot, x)| put(slot, x));
        let mixes = self.mixes.iter().zip(wear.mix.mixes);
        mixes.for_each(|(slot, x)| put(slot, x));
        self.count.store(wear.mix.count as u32, Ordering::Relaxed);
        self.at_once.store(wear.mix.at_once, Ordering::Relaxed);
    }

    pub fn wear(&self) -> Wear {
        let get = |slot: &AtomicU32| f32::from_bits(slot.load(Ordering::Relaxed));
        Wear {
            on: self.on.load(Ordering::Relaxed),
            matched: self.matched.load(Ordering::Relaxed),
            notes: self.notes.load(Ordering::Relaxed),
            trim: get(&self.trim),
            mix: BandMix {
                count: self.count.load(Ordering::Relaxed) as usize,
                borders: std::array::from_fn(|k| get(&self.borders[k])),
                mixes: std::array::from_fn(|k| get(&self.mixes[k])),
                at_once: self.at_once.load(Ordering::Relaxed),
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

// What a plugin plays for one lane, and the same Mix round it as round
// the rest.
struct Apart {
    bands: Bands,
    sound: [Vec<f32>; 2],
    // How long there has been nothing in it.
    still: usize,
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
    // Whether it was told what was played in the last block.
    told: bool,
    adds: bool,
    // For each lane from one on, and how each sample of the last block
    // was turned before its Mix and after.
    apart: Vec<Apart>,
    turned: [Vec<f32>; 2],
    rate: f32,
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
            told: wear.notes,
            adds: false,
            apart: Vec::new(),
            turned: std::array::from_fn(|_| vec![0.0; block]),
            rate,
        }
    }

    /// The same round an instrument, which plays apart for `lanes` from
    /// one on.
    pub fn adding(self, lanes: usize) -> Self {
        let mix = self.levers.wear().mix;
        let apart = |_| {
            let mut bands = Bands::new(self.rate, mix.latency_ms());
            bands.start(mix);
            Apart {
                bands,
                sound: std::array::from_fn(|_| vec![0.0; self.came[0].len()]),
                still: usize::MAX,
            }
        };
        Self {
            adds: true,
            apart: (0..lanes).map(apart).collect(),
            ..self
        }
    }

    // What the plugin last played for each lane, as the rest of it was
    // turned.
    fn play_apart(&mut self, n: usize) {
        for (k, apart) in self.apart.iter_mut().enumerate() {
            let came = self.plays.apart(k + 1);
            // Until the last of it is out of the Mix.
            let rings = 4 * apart.bands.delay() + 4 * self.came[0].len();
            if came.is_none() && apart.still > rings {
                continue;
            }
            apart.still = match came {
                Some(_) => 0,
                None => apart.still + n,
            };
            for (ch, into) in apart.sound.iter_mut().enumerate() {
                for (i, y) in into[..n].iter_mut().enumerate() {
                    let x = came.map_or(0.0, |came| came[ch][i]);
                    // One that is left out may have given anything.
                    let x = match self.turned[1][i] == 0.0 && !x.is_finite() {
                        true => 0.0,
                        false => x * self.turned[0][i],
                    };
                    *y = apart.bands.next(ch, 0.0, x) * self.turned[1][i];
                }
            }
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
    // One that is off hears on, as it plays on: what it is brought back
    // to is what it would have been.
    fn hear(&mut self, notes: &[Event], hush: bool) {
        let told = self.levers.notes.load(Ordering::Relaxed);
        let ends = std::mem::replace(&mut self.told, told) && !told;
        self.plays
            .hear(if told { notes } else { &[] }, hush || ends);
    }

    fn play(&mut self, [l, r]: [&mut [f32]; 2], key: [&[f32]; 2], song: &Song) {
        let n = l.len();
        let wear = self.levers.wear();
        self.bands.tend(wear.mix);
        let lanes = self.apart.iter_mut();
        lanes.for_each(|apart| apart.bands.tend(wear.mix));
        let trim = db_to_gain(wear.trim);
        let on = if wear.on { 1.0 } else { 0.0 };
        self.came[0][..n].copy_from_slice(l);
        self.came[1][..n].copy_from_slice(r);
        let mut out = self.levers.is_out();
        self.plays.play([&mut *l, &mut *r], key, song);

        let sound = |x: f32| x.abs() < TOO_LOUD;
        // Where what it plays for a lane first is not sound.
        let bad = (1..=self.apart.len()).filter_map(|lane| {
            let both = self.plays.apart(lane)?;
            let bad = both.map(|ch| ch[..n].iter().position(|x| !sound(*x)));
            bad.into_iter().flatten().min()
        });
        let bad = bad.min().unwrap_or(n);
        let mut last = 1.0;
        for i in 0..n {
            let dry = self.waited([self.came[0][i], self.came[1][i]]);
            let made = [l[i], r[i]];
            if !out && (i >= bad || !made.into_iter().all(sound)) {
                out = true;
                self.levers.out.store(true, Ordering::Relaxed);
            }
            let trim = self.trim.next(trim);
            let wet = match (out, self.adds) {
                (true, _) => dry,
                (false, true) => [0, 1].map(|ch| dry[ch] + made[ch] * trim),
                (false, false) => made,
            };
            let mixed = [0, 1].map(|ch| self.bands.next(ch, dry[ch], wet[ch]));
            let dry = [0, 1].map(|ch| self.bands.wait(ch, dry[ch]));
            let came = self.matcher.came(0, dry[0]) + self.matcher.came(1, dry[1]);
            let went = self.matcher.made(0, mixed[0]) + self.matcher.made(1, mixed[1]);
            let gain = match self.adds {
                true => 1.0,
                false => self.matcher.next(came, went, wear.matched),
            };
            last = gain;
            let gain = if self.adds { gain } else { gain * trim };
            let on = self.on.next(if out { 0.0 } else { on });
            let given = |ch: usize| match on == 1.0 {
                true => mixed[ch] * gain,
                false => dry[ch] + (mixed[ch] * gain - dry[ch]) * on,
            };
            (l[i], r[i]) = (given(0), given(1));
            self.turned[0][i] = if out { 0.0 } else { trim };
            self.turned[1][i] = if out { 0.0 } else { on };
        }
        self.play_apart(n);
        self.levers.gain.store(last.to_bits(), Ordering::Relaxed);
    }

    fn apart(&self, lane: usize) -> Option<[&[f32]; 2]> {
        let apart = self.apart.get(lane.checked_sub(1)?)?;
        let rings = 4 * apart.bands.delay() + 4 * self.came[0].len();
        let [l, r] = &apart.sound;
        (apart.still <= rings).then_some([l, r])
    }

    fn said(&self, tell: &mut dyn FnMut(u32, [u8; 3])) {
        if !self.levers.is_out() {
            self.plays.said(tell);
        }
    }

    fn reset(&mut self) {
        self.plays.reset();
        self.dry.fill([0.0; 2]);
        self.bands.reset();
        for apart in &mut self.apart {
            apart.bands.reset();
            apart.still = usize::MAX;
        }
        self.matcher.reset();
    }
}
