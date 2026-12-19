//! Roshambo: a held chord that plays rock, paper, scissors. The notes
//! held stand in a ring, each able to overthrow the one before it and
//! no other (`game`), so whichever leads is already losing to the next
//! and the chord plays itself. How hard a key was struck is how fast
//! its note grows, silence can have hands of its own, and inside each
//! note its overtones play the same game in three. With a tempo, each
//! turn is hurried or held back so that it falls on the beat.

pub mod game;
mod voice;

use game::{MOST_HANDS, floor_of, play, turn_of};
use kit::level::{db_to_gain, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::Smooth;
use voice::{Shape, Voice};

// Indexes into PARAMS, for `Block`.
pub const TURN: usize = 0;
pub const SYNC: usize = 1;
pub const OVERLAP: usize = 2;
pub const ORDER: usize = 3;
pub const RESTS: usize = 4;
pub const WEIGHT: usize = 5;
pub const LOSERS: usize = 6;
pub const STRIKE: usize = 7;
pub const RELEASE: usize = 8;
pub const OVERTONES: usize = 9;
pub const INNER: usize = 10;
pub const TONE: usize = 11;
pub const WIDTH: usize = 12;
pub const DRIFT: usize = 13;
pub const OUTPUT: usize = 14;
pub const BYPASS: usize = 15;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const OVERTONES_AT: usize = 1;
pub const HANDS_AT: usize = 4;
pub const LEVELS_AT: usize = HANDS_AT + SHOWN;

/// How many hands of the ring the picture is told of.
pub const SHOWN: usize = 12;
/// How many notes sound at once.
pub const VOICES: usize = 16;
/// The game and every gain are worked out once in this many samples,
/// and the gains drawn straight between.
pub const TICK: usize = 16;
/// What a rest is called to the picture, where a note is its key.
pub const REST_HAND: u8 = 129;

/// What each choice of Tempo is, in quarter notes; the first is none.
const NOTES: [f64; 8] = [0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 4.0];
/// How much of the way back to the beat the next turn makes up.
const PULL: f64 = 0.8;
/// How much faster than even the hardest key could grow at all Weight.
const MOST_WEIGHT: f64 = 1.5;
/// The fewest hands that can go round: with two, each stands twice.
const FEWEST: usize = 3;

const EASE_MS: f32 = 20.0;

/// Who a hand is.
#[derive(Clone, Copy, PartialEq)]
enum Who {
    Note(usize),
    Rest(usize),
}

#[derive(Clone, Copy)]
struct Hand {
    who: Who,
    // With two hands each stands in the ring twice.
    copy: usize,
}

/// The hands in their order, and how each stands.
struct Ring {
    hands: [Hand; MOST_HANDS],
    x: [f64; MOST_HANDS],
    grow: [f64; MOST_HANDS],
    n: usize,
    // How many there are before any stands twice.
    apart: usize,
    lead: usize,
}

impl Ring {
    fn new() -> Self {
        Self {
            hands: [Hand {
                who: Who::Rest(0),
                copy: 0,
            }; MOST_HANDS],
            x: [0.0; MOST_HANDS],
            grow: [1.0; MOST_HANDS],
            n: 0,
            apart: 0,
            lead: 0,
        }
    }

    // How a hand stands, all its places together.
    fn standing(&self, who: Who) -> f64 {
        (0..self.n)
            .filter(|i| self.hands[*i].who == who)
            .map(|i| self.x[i])
            .sum()
    }
}

#[derive(Clone, Copy)]
struct Asked {
    turn_ms: f64,
    notes: f64,
    overlap: f64,
    order: usize,
    rests: usize,
    weight: f64,
    shape: Shape,
    inner_ms: f64,
}

pub struct Roshambo {
    rate: f32,
    voices: Vec<Voice>,
    ring: Ring,
    // What the ring was last put in order for.
    stood: (usize, usize),
    sustain: bool,
    presses: u64,
    // Samples into the current tick.
    into: usize,
    // How much faster than set this turn is run, to land on the beat.
    hurry: f64,
    output: Smooth,
}

impl Roshambo {
    fn asked(block: &Block) -> Asked {
        let share = |i: usize| block.value(i) as f64 / 100.0;
        Asked {
            turn_ms: block.value(TURN) as f64,
            notes: NOTES[block.choice(SYNC).min(NOTES.len() - 1)],
            overlap: share(OVERLAP),
            order: block.choice(ORDER),
            rests: block.value(RESTS).round() as usize,
            weight: share(WEIGHT),
            shape: Shape {
                losers: db_to_gain(block.value(LOSERS)) as f64,
                strike: share(STRIKE),
                release_s: block.value(RELEASE) as f64 / 1000.0,
                overtones: share(OVERTONES),
                tone: share(TONE),
                width: share(WIDTH),
                drift: block.value(DRIFT) as f64,
            },
            inner_ms: block.value(INNER) as f64,
        }
    }

    // Puts everyone held in the ring, in order, each standing as it
    // stood. One that has gone leaves its place to the next after it,
    // so letting go of the leader does not leave a hole.
    fn stand(&mut self, order: usize, rests: usize) {
        self.stood = (order, rests);
        let mut held = [0usize; VOICES];
        let mut n = 0;
        for (i, v) in self.voices.iter().enumerate() {
            if v.held() {
                held[n] = i;
                n += 1;
            }
        }
        let held = &mut held[..n];
        match order {
            0 => held.sort_unstable_by_key(|i| self.voices[*i].key),
            1 => held.sort_unstable_by_key(|i| 255 - self.voices[*i].key),
            _ => held.sort_unstable_by_key(|i| self.voices[*i].pressed),
        }
        let mut next = Ring::new();
        if n > 0 {
            let rests = rests.min(MOST_HANDS - VOICES);
            next.apart = n + rests;
            let copies = match next.apart {
                1 => 1,
                few if few < FEWEST => 2,
                _ => 1,
            };
            for copy in 0..copies {
                let notes = held.iter().map(|i| Who::Note(*i));
                for who in notes.chain((0..rests).map(Who::Rest)) {
                    next.hands[next.n] = Hand { who, copy };
                    next.x[next.n] = match (self.find(who, copy), who) {
                        (Some(i), _) => self.ring.x[i],
                        (None, Who::Note(v)) if copy == 0 => self.voices[v].starts,
                        _ => 0.0,
                    };
                    next.n += 1;
                }
            }
            self.leave_places(&mut next);
        }
        let notes = n.max(1) as f64;
        for (place, i) in held.iter().enumerate() {
            self.voices[*i].place = match n {
                1 => 0.0,
                _ => 2.0 * place as f64 / (notes - 1.0) - 1.0,
            };
        }
        next.lead = (0..next.n)
            .max_by(|a, b| next.x[*a].total_cmp(&next.x[*b]))
            .unwrap_or(0);
        self.ring = next;
    }

    fn find(&self, who: Who, copy: usize) -> Option<usize> {
        let ring = &self.ring;
        (0..ring.n).find(|i| ring.hands[*i].who == who && ring.hands[*i].copy == copy)
    }

    fn leave_places(&self, next: &mut Ring) {
        let old = &self.ring;
        let at = |next: &Ring, hand: Hand| {
            (0..next.n).find(|i| next.hands[*i].who == hand.who && next.hands[*i].copy == hand.copy)
        };
        for i in 0..old.n {
            if at(next, old.hands[i]).is_some() {
                continue;
            }
            let heir = (1..old.n).find_map(|k| at(next, old.hands[(i + k) % old.n]));
            if let Some(h) = heir {
                next.x[h] = (next.x[h] + old.x[i]).min(1.0);
            }
        }
    }

    fn hear(&mut self, data: [u8; 3], s: &Asked) {
        let (kind, key, value) = (data[0] & 0xF0, data[1] & 0x7F, data[2]);
        match (kind, value) {
            (0x90, v) if v > 0 => self.press(key, v),
            (0x80, _) | (0x90, _) => {
                let sustain = self.sustain;
                for v in self.voices.iter_mut().filter(|v| v.down && v.key == key) {
                    v.down = false;
                    v.pedalled = sustain;
                }
            }
            (0xB0, _) if key == 64 => {
                self.sustain = value >= 64;
                if !self.sustain {
                    self.voices.iter_mut().for_each(|v| v.pedalled = false);
                }
            }
            (0xB0, _) if key == 120 || key == 123 => {
                self.sustain = false;
                for v in &mut self.voices {
                    v.down = false;
                    v.pedalled = false;
                }
            }
            _ => return,
        }
        self.stand(s.order, s.rests);
    }

    fn press(&mut self, key: u8, velocity: u8) {
        let least = |held: bool| {
            (0..self.voices.len())
                .filter(|i| self.voices[*i].held() == held)
                .min_by(|a, b| self.voices[*a].gain.total_cmp(&self.voices[*b].gain))
        };
        let same = self.voices.iter().position(|v| v.on && v.key == key);
        let free = || self.voices.iter().position(|v| !v.on);
        let Some(slot) = same
            .or_else(free)
            .or_else(|| least(false))
            .or_else(|| least(true))
        else {
            return;
        };
        // The first of a chord leads, and each after it starts half as
        // far up, so that a chord struck at once has an order to begin
        // in and does not stand level.
        let before = (0..self.voices.len())
            .filter(|i| *i != slot && self.voices[*i].held())
            .count();
        let starts = 0.5f64.powi(before as i32);
        // A voice taken from another key is not that hand any more.
        if self.voices[slot].held() && self.voices[slot].key != key {
            for i in 0..self.ring.n {
                if self.ring.hands[i].who == Who::Note(slot) {
                    self.ring.x[i] = starts;
                }
            }
        }
        self.voices[slot].strike(key, velocity, starts, self.presses);
        self.presses += 1;
    }

    // Moves the game on by a tick, and every note's gains with it.
    // `beats` is where the host is, in quarter notes, if it says.
    fn tick(&mut self, s: &Asked, beats: Option<f64>, tempo: Option<f64>) {
        let dt = TICK as f64 / self.rate as f64;
        let synced = match tempo {
            Some(bpm) if s.notes > 0.0 && bpm.is_finite() && bpm > 0.0 => {
                Some(s.notes * 60.0 / bpm)
            }
            _ => None,
        };
        let turn_s = synced.unwrap_or(s.turn_ms / 1000.0);
        let (floor, turn) = (floor_of(s.overlap), turn_of(s.overlap));
        let ring = &mut self.ring;
        let n = ring.n;
        let (mut sum, mut notes) = (0.0, 0.0f64);
        for v in self.voices.iter().filter(|v| v.held()) {
            sum += v.velocity;
            notes += 1.0;
        }
        let mean = sum / notes.max(1.0);
        for i in 0..n {
            ring.grow[i] = match ring.hands[i].who {
                Who::Note(v) => {
                    let over = self.voices[v].velocity - mean;
                    (1.0 + MOST_WEIGHT * s.weight * over).clamp(0.3, 1.7)
                }
                Who::Rest(_) => 1.0,
            };
        }
        let time = turn * self.hurry * dt / turn_s;
        play(&mut ring.x[..n], &ring.grow[..n], floor, time);
        let lead = (0..n).fold(ring.lead.min(n.max(1) - 1), |a, b| {
            if ring.x[b] > ring.x[a] { b } else { a }
        });
        match (synced, beats) {
            (Some(_), Some(at)) if at.is_finite() => {
                if lead != ring.lead {
                    let at = at / s.notes;
                    self.hurry = 1.0 / (1.0 - PULL * (at - at.round()));
                }
            }
            _ => self.hurry = 1.0,
        }
        ring.lead = lead;

        let inner = turn_of(voice::INNER_OVERLAP) * dt / (s.inner_ms / 1000.0);
        for i in 0..self.voices.len() {
            if self.voices[i].on {
                let stands = self.ring.standing(Who::Note(i));
                self.voices[i].tick(&s.shape, stands, inner, dt);
            }
        }
    }

    fn show(&self, block: &mut Block) {
        let ring = &self.ring;
        for i in 0..SHOWN {
            let (hand, level) = match i < ring.apart {
                true => {
                    let who = ring.hands[i].who;
                    let hand = match who {
                        Who::Note(v) => self.voices[v].key.max(1),
                        Who::Rest(_) => REST_HAND,
                    };
                    (hand, ring.standing(who))
                }
                false => (0, 0.0),
            };
            block.meter(HANDS_AT + i, hand as f64 / REST_HAND as f64);
            block.meter(LEVELS_AT + i, level.clamp(0.0, 1.0));
        }
        let led = match (ring.n, ring.hands[ring.lead].who) {
            (1.., Who::Note(v)) => self.voices[v].inner,
            _ => [0.0; 3],
        };
        for (k, x) in led.iter().enumerate() {
            block.meter(OVERTONES_AT + k, x.clamp(0.0, 1.0));
        }
    }
}

impl Plugin for Roshambo {
    const CATEGORY: kit::Category = kit::Category::Synth;
    const INFO: &'static Info = &Info {
        name: "Roshambo",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A held chord that plays rock, paper, scissors with itself",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.roshambo",
        vst3_processor: [0xC210_C0B1, 0xF13F_B4CA, 0x2992_1696, 0x5ABD_DA28],
        vst3_controller: [0xD1A8_C7D4, 0x76FD_99E3, 0x6DCE_FE54, 0xDC26_DBB5],
        role: Role::Instrument,
        audio_in: 0,
        audio_out: 2,
        midi_in: true,
        midi_out: false,
        size: (900, 640),
        min_size: (675, 480),
    };

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        range(0, "turn", "Turn", "Turns", (60.0, 8000.0, 410.0), "ms")
            .skew(3.0)
            .decimals(0)
            .about("How long each note leads before the next overthrows it, with Tempo at Free"),
        list(
            1,
            "sync",
            "Tempo",
            "Turns",
            &[
                "Free",
                "1/16",
                "1/8",
                "1/8 dotted",
                "1/4",
                "1/4 dotted",
                "1/2",
                "1/1",
            ],
            0,
        )
        .about("Takes the turn from the host's tempo, and leans on the game so turns fall on it"),
        range(2, "overlap", "Overlap", "Turns", (0.0, 100.0, 45.0), "%")
            .decimals(0)
            .about(
                "How much of a turn is spent changing over: low, one at a time; high, they melt",
            ),
        list(
            3,
            "order",
            "Order",
            "Turns",
            &["Up", "Down", "As played"],
            0,
        )
        .about("Who beats whom: each note is overthrown by the next one up, down, or struck"),
        range(4, "rests", "Rests", "Turns", (0.0, 4.0, 0.0), "")
            .step(1.0)
            .decimals(0)
            .about(
                "How many hands silence has: each wins a turn as a note does, after the last note",
            ),
        range(5, "weight", "Weight", "Notes", (0.0, 100.0, 30.0), "%")
            .decimals(0)
            .about(
                "How much a harder key holds its turn longer; a lot, and a soft one never gets its",
            ),
        range(6, "losers", "Losers", "Notes", (-60.0, 0.0, -36.0), "dB")
            .decimals(0)
            .about("How far down a beaten note drops while it waits; at 0 the chord just sounds"),
        range(7, "strike", "Strike", "Notes", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How much of a key is heard as it is struck, whoever's turn it is"),
        range(
            8,
            "release",
            "Release",
            "Notes",
            (20.0, 10_000.0, 670.0),
            "ms",
        )
        .skew(3.0)
        .decimals(0)
        .about("How long a note takes to fade once it is let go and out of the game"),
        range(
            9,
            "overtones",
            "Overtones",
            "Sound",
            (0.0, 100.0, 40.0),
            "%",
        )
        .decimals(0)
        .about("How much each note's overtones play the same game inside it, in three hands"),
        range(
            10,
            "inner",
            "Inner turn",
            "Sound",
            (60.0, 8000.0, 1150.0),
            "ms",
        )
        .skew(3.0)
        .decimals(0)
        .about("How long each hand of overtones leads inside a note"),
        range(11, "tone", "Tone", "Sound", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How bright a note is when it leads: at 0 nearly a sine"),
        range(12, "width", "Width", "Sound", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How far apart the notes stand, left to right in the order they take turns"),
        range(13, "drift", "Drift", "Sound", (0.0, 30.0, 5.0), "ct")
            .decimals(1)
            .about("How far apart in pitch the overtones are on the two sides; the note itself never parts"),
        kit::output_level(14),
        kit::bypass(15),
        // Ids 40 to 67 are the meters'.
    ];

    const METERS: &'static [Param] = &[
        meter(40, "level", "Out"),
        meter(41, "overtone1", "Overtones 1").fraction(),
        meter(42, "overtone2", "Overtones 2").fraction(),
        meter(43, "overtone3", "Overtones 3").fraction(),
        meter(44, "hand1", "Hand 1").fraction(),
        meter(45, "hand2", "Hand 2").fraction(),
        meter(46, "hand3", "Hand 3").fraction(),
        meter(47, "hand4", "Hand 4").fraction(),
        meter(48, "hand5", "Hand 5").fraction(),
        meter(49, "hand6", "Hand 6").fraction(),
        meter(50, "hand7", "Hand 7").fraction(),
        meter(51, "hand8", "Hand 8").fraction(),
        meter(52, "hand9", "Hand 9").fraction(),
        meter(53, "hand10", "Hand 10").fraction(),
        meter(54, "hand11", "Hand 11").fraction(),
        meter(55, "hand12", "Hand 12").fraction(),
        meter(56, "stands1", "Stands 1").fraction(),
        meter(57, "stands2", "Stands 2").fraction(),
        meter(58, "stands3", "Stands 3").fraction(),
        meter(59, "stands4", "Stands 4").fraction(),
        meter(60, "stands5", "Stands 5").fraction(),
        meter(61, "stands6", "Stands 6").fraction(),
        meter(62, "stands7", "Stands 7").fraction(),
        meter(63, "stands8", "Stands 8").fraction(),
        meter(64, "stands9", "Stands 9").fraction(),
        meter(65, "stands10", "Stands 10").fraction(),
        meter(66, "stands11", "Stands 11").fraction(),
        meter(67, "stands12", "Stands 12").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/ring.js", "text/javascript", include_str!("../ui/ring.js")),
    ];

    fn new() -> Self {
        let mut me = Self {
            rate: 48_000.0,
            voices: Vec::new(),
            ring: Ring::new(),
            stood: (0, 0),
            sustain: false,
            presses: 0,
            into: 0,
            hurry: 1.0,
            output: Smooth::new(1.0, EASE_MS, 48_000.0),
        };
        me.prepare(48_000.0, 512);
        me
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        self.voices = (0..VOICES).map(|_| Voice::new(rate as f64)).collect();
        self.output = Smooth::new(1.0, EASE_MS, rate);
        self.reset();
    }

    fn reset(&mut self) {
        self.voices.iter_mut().for_each(Voice::reset);
        self.ring = Ring::new();
        self.sustain = false;
        self.presses = 0;
        self.into = 0;
        self.hurry = 1.0;
    }

    fn tail(&self) -> u32 {
        // Down to nothing is twice as far as the 60 dB Release is.
        (2.0 * 10.0 * self.rate) as u32
    }

    fn process(&mut self, block: &mut Block) {
        let s = Self::asked(block);
        let output = db_to_gain(block.value(OUTPUT));
        if self.stood != (s.order, s.rests) {
            self.stand(s.order, s.rests);
        }
        let tempo = block.transport.tempo;
        let playing = block.transport.playing;
        let beats = block.transport.beats.filter(|_| playing);
        let a_sample = tempo.unwrap_or(0.0) / 60.0 / self.rate as f64;
        let frames = block.frames();
        let mut loudest = 0.0f32;
        let mut next_event = 0;
        let mut i = 0;
        while i < frames {
            while next_event < block.events.len() && block.events[next_event].offset as usize <= i {
                let data = block.events[next_event].data;
                self.hear(data, &s);
                next_event += 1;
            }
            if self.into == 0 {
                self.tick(&s, beats.map(|b| b + i as f64 * a_sample), tempo);
            }
            let till = block
                .events
                .get(next_event)
                .map_or(frames, |e| (e.offset as usize).min(frames));
            let n = (TICK - self.into).min(till.max(i + 1) - i);
            let mut made = [[0.0f64; TICK]; 2];
            for v in self.voices.iter_mut().filter(|v| v.on) {
                v.sound(&mut made, n);
            }
            for k in 0..n {
                let gain = self.output.next(output);
                for (ch, made) in made.iter().enumerate().take(block.outputs()) {
                    let x = made[k] as f32 * gain;
                    loudest = loudest.max(x.abs());
                    block.output(ch)[i + k] = x;
                }
            }
            i += n;
            self.into = (self.into + n) % TICK;
        }
        while next_event < block.events.len() {
            let data = block.events[next_event].data;
            self.hear(data, &s);
            next_event += 1;
        }
        block.meter(LEVEL, to_fraction(loudest));
        self.show(block);
    }
}

kit_vst3::export!(Roshambo);
kit_clap::export!(Roshambo);
