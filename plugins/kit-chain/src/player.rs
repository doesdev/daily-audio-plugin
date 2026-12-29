//! A held plugin as a stage plays it: the sound and its sidechain put
//! where it looks for them, and its settings moved on the way.

use crate::guests::Beside;
use crate::layout::{GRIPS, HANDS};
use crate::notes::Down;
use crate::outs::Given;
use crate::stage::{Plays, Song};
use kit::{Event, Transport};
use kit_hold::{Moved, Runs};
use std::sync::{Arc, Mutex};

// The most that waits to be told either way. A page that moves more
// than this between two blocks has the rest told in the next.
const MOST: usize = 512;

/// One setting as a Hand moves it, between two values as the plugin is
/// played them (`kit_hold::Held::to_play`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Held {
    pub hand: usize,
    pub id: u32,
    pub from: f64,
    pub to: f64,
    /// How far it is from one of its steps to the next, for one that
    /// has steps.
    pub step: Option<f64>,
}

/// What goes between a plugin that plays and whoever looks after it.
/// The audio thread tries each and never waits.
pub struct Moves {
    /// Settings to be moved, to values as they are played.
    to: Mutex<Vec<(u32, f64)>>,
    /// Those that moved by themselves, as its own editor does it.
    from: Mutex<Vec<Moved>>,
    /// Those that the Hands move, and whether they are not yet taken.
    held: Mutex<(Vec<Held>, bool)>,
}

impl Default for Moves {
    fn default() -> Self {
        Self {
            to: Mutex::new(Vec::with_capacity(MOST)),
            from: Mutex::new(Vec::with_capacity(MOST)),
            held: Mutex::new((Vec::with_capacity(HANDS * GRIPS), false)),
        }
    }
}

impl Moves {
    /// Has a setting moved with the next block. `false` where too many
    /// wait.
    pub fn set(&self, id: u32, value: f64) -> bool {
        let mut to = self.to.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(waits) = to.iter_mut().find(|(has, _)| *has == id) {
            waits.1 = value;
            return true;
        }
        let room = to.len() < MOST;
        if room {
            to.push((id, value));
        }
        room
    }

    /// What has moved by itself since this was last asked.
    pub fn moved(&self) -> Vec<Moved> {
        let mut from = self.from.lock().unwrap_or_else(|e| e.into_inner());
        let all = from.clone();
        from.clear();
        all
    }

    /// What the Hands move from here on.
    pub fn hold(&self, all: &[Held]) {
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        held.0.clear();
        held.0.extend(all.iter().take(HANDS * GRIPS));
        held.1 = true;
    }
}

// Where the song is, as a held plugin is told it: which bar it is by
// the time signature where our own host does not say.
fn told(at: &Transport) -> kit_hold::Song {
    kit_hold::Song {
        playing: at.playing,
        recording: at.recording,
        tempo: at.tempo,
        beats: at.beats,
        sample: at.sample,
        signature: at.signature,
        bar: at.bar_start(),
        bars: at.bars(),
        looping: at.looping,
        cycle: at.cycle,
        frames: at.frames.map(|f| (f.a_second, f.pulled_down, f.drops)),
        clock: at.clock,
    }
}

/// How many channels of sound it takes in, and of its sidechain.
#[derive(Debug, Clone, Copy)]
pub struct Wide {
    pub ins: usize,
    pub key: usize,
    /// Whether what it gives is its own and not the sound with something
    /// done to it: it is an instrument, or gives none at all.
    pub adds: bool,
}

pub struct Player {
    runs: Runs,
    wide: Wide,
    // What is heard of what it gives, or nothing where it has no
    // output at all.
    given: Option<Given>,
    moves: Arc<Moves>,
    held: Vec<Held>,
    // Where each Hand was when what it holds was last moved.
    hands: [f32; HANDS],
    // Whoever looks at it, where it cannot show itself.
    beside: Option<Beside>,
    // All that it gave, for whoever looks at it, where some of it is for
    // a lane.
    whole: [Vec<f32>; 2],
    // The keys it has been told are down.
    down: Down,
    // Whether it played the last block.
    played: bool,
}

impl Player {
    pub fn new(
        runs: Runs,
        wide: Wide,
        given: Option<Given>,
        moves: Arc<Moves>,
        beside: Option<Beside>,
        block: usize,
    ) -> Self {
        let whole = if beside.is_some() { block } else { 0 };
        Self {
            whole: std::array::from_fn(|_| vec![0.0; whole]),
            runs,
            wide,
            given,
            moves,
            held: Vec::with_capacity(HANDS * GRIPS),
            hands: [f32::NAN; HANDS],
            beside,
            down: Down::default(),
            played: false,
        }
    }

    // What a person did in the list comes last, and so stands.
    fn told(&mut self, hands: &[f32; HANDS]) {
        if let Ok(mut held) = self.moves.held.try_lock()
            && std::mem::take(&mut held.1)
        {
            self.held.clear();
            self.held.extend_from_slice(&held.0);
            self.hands = [f32::NAN; HANDS];
        }
        for one in &self.held {
            let at = hands[one.hand];
            if at == self.hands[one.hand] || !at.is_finite() {
                continue;
            }
            let value = one.from + (one.to - one.from) * at as f64;
            let value = match one.step {
                Some(step) if step > 0.0 => (value / step).round() * step,
                _ => value,
            };
            self.runs.set(one.id, value, 0);
        }
        self.hands = *hands;
        if let Ok(mut to) = self.moves.to.try_lock() {
            to.drain(..).for_each(|(id, value)| {
                self.runs.set(id, value, 0);
            });
        }
    }
}

impl Plays for Player {
    // Before its settings are, which can wait where the block has no
    // room for all of it: a key let go of cannot.
    fn hear(&mut self, notes: &[Event], hush: bool) {
        let runs = &mut self.runs;
        let mut tell = |data: [u8; 3], at: u32| {
            runs.midi(data, at);
        };
        if hush {
            self.down.let_go(|data| tell(data, 0));
        }
        for note in notes {
            self.down
                .spell_out(note.data, |data| tell(data, note.offset));
            self.down.follow(note.data);
            tell(note.data, note.offset);
        }
    }

    fn play(&mut self, sound: [&mut [f32]; 2], key: [&[f32]; 2], song: &Song) {
        self.told(&song.hands);
        let [l, r] = sound;
        let n = l.len();
        let runs = &mut self.runs;
        match self.wide.ins {
            0 => (),
            1 => {
                let mono = runs.input(0).iter_mut().zip(l.iter().zip(r.iter()));
                mono.for_each(|(x, (l, r))| *x = 0.5 * (l + r));
            }
            _ => {
                runs.input(0)[..n].copy_from_slice(l);
                runs.input(1)[..n].copy_from_slice(r);
            }
        }
        match self.wide.key {
            0 => (),
            1 => {
                let mono = runs.key(0, 0).iter_mut().zip(key[0].iter().zip(key[1]));
                mono.for_each(|(x, (l, r))| *x = 0.5 * (l + r));
            }
            _ => {
                runs.key(0, 0)[..n].copy_from_slice(key[0]);
                runs.key(0, 1)[..n].copy_from_slice(key[1]);
            }
        }
        let place = &song.at;
        let song = told(place);
        if let Some(beside) = &mut self.beside {
            beside.before([&*l, &*r]);
        }
        // One that would not play leaves the sound as it was, and an
        // instrument makes none.
        self.played = runs.block(n, Some(&song));
        match &mut self.given {
            Some(given) if self.played => given.put(runs, [&mut *l, &mut *r]),
            _ if self.wide.adds => {
                l.fill(0.0);
                r.fill(0.0);
            }
            _ => (),
        }
        if let Some(beside) = &mut self.beside {
            let given = self.given.as_mut().filter(|_| self.played);
            match given.filter(|given| given.is_apart()) {
                Some(given) => {
                    let [wl, wr] = &mut self.whole;
                    let (wl, wr) = (&mut wl[..n], &mut wr[..n]);
                    given.all([&*l, &*r], [&mut *wl, &mut *wr]);
                    beside.after([&mut *wl, &mut *wr], place);
                    // Where it is to be heard as only what it changes, that
                    // is of all of it, and goes down no lane.
                    if !given.is_all([&*l, &*r], [&*wl, &*wr]) {
                        l.copy_from_slice(wl);
                        r.copy_from_slice(wr);
                        given.rest();
                    }
                }
                None => beside.after([l, r], place),
            }
        }
        if !self.runs.moved().is_empty()
            && let Ok(mut from) = self.moves.from.try_lock()
        {
            let room = MOST - from.len();
            from.extend(self.runs.moved().iter().take(room));
        }
    }

    fn apart(&self, lane: usize) -> Option<[&[f32]; 2]> {
        let given = self.given.as_ref().filter(|_| self.played)?;
        given.lane(lane)
    }

    fn said(&self, tell: &mut dyn FnMut(u32, [u8; 3])) {
        let all = self.runs.notes().iter().filter(|_| self.played);
        all.for_each(|note| tell(note.at, note.data));
    }

    fn reset(&mut self) {
        self.runs.reset();
    }
}
