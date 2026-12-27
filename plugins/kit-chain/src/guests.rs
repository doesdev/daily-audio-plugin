//! The steps that are not ours, shown to whoever looks as one of ours
//! shows itself (`kit::look::Guest`): what goes through them, what they
//! are set to, what they cost, and what they make of a test.
//!
//! Nothing here is done until somebody looks.

use kit::look::{Copier, Guest, GuestIs, GuestSetting};
use kit::{Less, Transport};
use kit_hold::{Held, Setting};
use std::sync::Arc;
use std::time::Instant;

// The most a setting has to choose from and be told as a list.
const CHOICES: f64 = 40.0;
// The most settings of one step that are told of.
const MOST: usize = 700;
// How many of the values a setting has lately had are kept with what
// the plugin calls them: enough for a move, from where to where.
const WORDS: usize = 8;

/// The words of each step of a setting that has few.
pub fn choices(held: &Held, setting: &Setting) -> Option<Vec<String>> {
    let many = setting.hi - setting.lo;
    if !setting.stepped || !(1.0..CHOICES).contains(&many) {
        return None;
    }
    let words = |k: usize| held.words(setting.id, setting.lo + k as f64);
    (0..=many as usize).map(words).collect()
}

/// The settings a person can turn, as many as are told of.
pub fn shown(held: &Held) -> impl Iterator<Item = Setting> {
    let all = held.settings().into_iter();
    all.filter(|one| !one.hidden && one.can_be_moved).take(MOST)
}

// One setting as it is told of: which it is, and between what.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Row {
    id: u32,
    lo: f64,
    hi: f64,
}

impl Row {
    fn norm(&self, value: f64) -> f64 {
        let wide = self.hi - self.lo;
        match wide > 0.0 {
            true => ((value - self.lo) / wide).clamp(0.0, 1.0),
            false => 0.0,
        }
    }

    // The value at `norm`, in the plugin's own units.
    fn plain(&self, norm: f64) -> f64 {
        self.lo + norm.clamp(0.0, 1.0) * (self.hi - self.lo)
    }
}

/// One of them, with what it was last told as.
pub struct Seen {
    pub guest: Arc<Guest>,
    is: GuestIs,
    rows: Vec<Row>,
    values: Vec<f64>,
}

impl Seen {
    pub fn new(copier: Copier) -> Self {
        Self {
            guest: Guest::new(copier),
            is: GuestIs::default(),
            rows: Vec::new(),
            values: Vec::new(),
        }
    }

    /// Its settings are not what they were.
    pub fn forget(&mut self) {
        self.rows.clear();
    }

    /// Which settings are to be turned for it to stand at `values`,
    /// and to where in its own units.
    pub fn turns(&self, held: &Held, values: &[f64]) -> Vec<(u32, f64)> {
        let each = self.rows.iter().zip(values);
        let away = |(row, at): &(&Row, &f64)| {
            let now = held.value(row.id).map_or(**at, |value| row.norm(value));
            (now - **at).abs() > 1e-9
        };
        each.filter(away)
            .map(|(row, at)| (row.id, row.plain(*at)))
            .collect()
    }

    // Everything that is asked of the plugin once and not each time.
    fn meet(&mut self, held: &Held) {
        let settings: Vec<Setting> = shown(held).collect();
        let row = |one: &Setting| Row {
            id: one.id,
            lo: one.lo,
            hi: one.hi,
        };
        self.rows = settings.iter().map(row).collect();
        self.values = vec![f64::NAN; self.rows.len()];
        let told = |one: Setting| GuestSetting {
            choices: choices(held, &one).unwrap_or_default(),
            key: one.id.to_string(),
            title: one.title,
            group: one.group,
            lo: one.lo,
            hi: one.hi,
            default: one.default,
            words: Vec::new(),
        };
        self.is.settings = settings.into_iter().map(told).collect();
    }

    /// Tells whoever looks how it is now: on the host's own thread.
    /// `is` is who it is, but for its settings.
    pub fn tend(&mut self, held: &Held, is: GuestIs, rate: f32) {
        if !self.guest.is_wanted() {
            return;
        }
        if self.rows.is_empty() {
            self.meet(held);
        }
        self.is = GuestIs {
            settings: std::mem::take(&mut self.is.settings),
            ..is
        };
        let settings = self.is.settings.iter_mut();
        for ((row, was), told) in self.rows.iter().zip(&mut self.values).zip(settings) {
            let Some(value) = held.value(row.id) else {
                continue;
            };
            let at = row.norm(value);
            if at == *was {
                continue;
            }
            *was = at;
            if told.choices.is_empty() {
                told.words.retain(|(had, _)| *had != at);
                let words = held.words(row.id, value).unwrap_or_default();
                told.words.push((at, words));
                let over = told.words.len().saturating_sub(WORDS);
                told.words.drain(..over);
            }
        }
        let saves = || held.save().unwrap_or_default();
        self.guest.tend(&self.is, &self.values, rate, saves);
    }
}

/// The half of it that plays: what goes into a plugin, held back as
/// long as that is late, to lie beside what comes out.
pub struct Beside {
    guest: Arc<Guest>,
    rate: f32,
    late: usize,
    // The last of what came in, how far round it has been written, and
    // how much of it is there since somebody began to look.
    line: [Vec<f32>; 2],
    at: usize,
    there: usize,
    came: [Vec<f32>; 2],
    began: Option<Instant>,
    less: Less,
}

impl Beside {
    /// For a plugin `late` by as much, in blocks of up to `block`.
    pub fn new(guest: Arc<Guest>, rate: f32, late: usize, block: usize) -> Self {
        Self {
            guest,
            rate,
            late,
            line: std::array::from_fn(|_| vec![0.0; late + block]),
            at: 0,
            there: 0,
            came: std::array::from_fn(|_| vec![0.0; block]),
            began: None,
            less: Less::new(rate),
        }
    }

    /// Before it plays `sound`.
    pub fn before(&mut self, sound: [&[f32]; 2]) {
        self.began = None;
        if self.guest.clock().is_none() {
            (self.at, self.there) = (0, 0);
            self.less.stop();
            return;
        }
        let long = self.line[0].len();
        for ((line, came), sound) in self.line.iter_mut().zip(&mut self.came).zip(sound) {
            for (i, x) in sound.iter().enumerate() {
                line[(self.at + i) % long] = *x;
            }
            for (i, y) in came[..sound.len()].iter_mut().enumerate() {
                *y = line[(self.at + i + long - self.late) % long];
            }
        }
        let n = sound[0].len();
        self.at = (self.at + n) % long;
        self.there = (self.there + n).min(self.late + n);
        // Last, so that none of this is taken for the plugin's time.
        self.began = self.guest.clock();
    }

    /// And after, with what it made of it.
    pub fn after(&mut self, sound: [&mut [f32]; 2], song: &Transport) {
        let Some(took) = self.began.map(|began| began.elapsed()) else {
            return;
        };
        let n = sound[0].len();
        // What came in before anybody looked is not there.
        if self.there < self.late + n {
            return;
        }
        let at = song.sample.filter(|_| song.playing);
        let [cl, cr] = &self.came;
        let came = [&cl[..n], &cr[..n]];
        let [l, r] = sound;
        self.guest
            .write(self.rate, at, self.late as u32, took, came, [l, r]);
        match self.guest.is_rendering() {
            true => self.less.stop(),
            false => self
                .less
                .take(n, self.guest.differs(), &came, &mut [&mut *l, &mut *r]),
        }
    }
}
