//! Well Timed: an instrument whose chords beat in time with the song.
//! Two notes nearly in tune swell where their overtones nearly meet.
//! Each note above another is moved a few cents (`tuning`) so that it
//! swells a whole number of times in a whole note, and is kept in step
//! (`voice`) so that the swells land on the beat.

pub mod tuning;
mod voice;

use kit::level::{db_to_gain, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::Smooth;
use tuning::{MOST, PARTIALS, cents, count, hz_of, meeting, tuned, twin_count};
use voice::{Pair, Shape, Voice};

// Indexes into PARAMS, for `Block`.
pub const BEATS: usize = 0;
pub const ABOVE: usize = 1;
pub const AGAINST: usize = 2;
pub const REACH: usize = 3;
pub const LANDS: usize = 4;
pub const MEET: usize = 5;
pub const TWIN: usize = 6;
pub const TONE: usize = 7;
pub const APART: usize = 8;
pub const ATTACK: usize = 9;
pub const RELEASE: usize = 10;
pub const OUTPUT: usize = 11;
pub const BYPASS: usize = 12;
// Indexes into METERS: the level, where the song is, and four for each
// of the pairs shown.
pub const LEVEL: usize = 0;
pub const PLACE: usize = 1;
pub const TEMPO: usize = 2;
pub const PAIRS_AT: usize = 3;
pub const SHOWN: usize = 6;
/// What a meter at its most is, to the picture.
pub const MOST_KEY: f64 = 127.0;
pub const MOST_TEMPO: f64 = 999.0;
pub const MOST_COUNT: f64 = 256.0;
pub const MOST_CENTS: f64 = 50.0;

/// How many notes sound at once.
pub const VOICES: usize = 16;
/// Every note is put in its place once in this many samples, and the
/// gains drawn straight between.
pub const TICK: usize = 32;
/// Swells in a whole note for each choice of Beats; the first is the
/// nearest to what each interval does by itself.
const COUNTS: [Option<f64>; 9] = [
    None,
    Some(1.0),
    Some(2.0),
    Some(4.0),
    Some(6.0),
    Some(8.0),
    Some(12.0),
    Some(16.0),
    Some(24.0),
];
/// What a second string is asked for when Beats is at Nearest.
const TWIN_NEAREST: f64 = 8.0;
/// A host that says no tempo is taken to be at this.
const NO_TEMPO: f64 = 120.0;
const EASE_MS: f32 = 20.0;

/// All that the tuning follows from but the keys.
#[derive(Clone, Copy, PartialEq)]
struct Wanted {
    count: Option<f64>,
    above: usize,
    neighbours: bool,
    reach: f64,
    whole_hz: f64,
}

impl Wanted {
    // What the `nth` note up is asked for.
    fn of(&self, nth: usize) -> Option<f64> {
        let first = self.count?;
        let step = |at: f64| match self.above {
            0 => at,
            1 => at * 2.0,
            2 => at / 2.0,
            _ => at * 1.5,
        };
        let mut at = first;
        for _ in 0..nth {
            let next = step(at);
            if next.fract() != 0.0 || !(1.0..=MOST).contains(&next) {
                break;
            }
            at = next;
        }
        Some(at)
    }
}

pub struct WellTimed {
    rate: f32,
    voices: Vec<Voice>,
    // The voices held, lowest first.
    order: [usize; VOICES],
    held: usize,
    // What the notes were last tuned for, None when the keys changed.
    tuned_for: Option<Wanted>,
    sustain: bool,
    into: usize,
    // Whole notes since the song began.
    wholes: f64,
    output: Smooth,
}

impl WellTimed {
    fn hear(&mut self, data: [u8; 3]) {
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
        self.tuned_for = None;
    }

    fn press(&mut self, key: u8, velocity: u8) {
        let least = |held: bool| {
            (0..self.voices.len())
                .filter(|i| self.voices[*i].held() == held)
                .min_by(|a, b| self.voices[*a].gain.total_cmp(&self.voices[*b].gain))
        };
        let slot = (self.voices.iter().position(|v| v.on && v.key == key))
            .or_else(|| self.voices.iter().position(|v| !v.on))
            .or_else(|| least(false))
            .or_else(|| least(true));
        if let Some(slot) = slot {
            self.voices[slot].strike(key, velocity);
        }
    }

    // Says of every key held which it beats against and how fast, and
    // so where it stands. The lowest stands where it was played. One
    // let go stays where it was, so that it rings out in time.
    fn tune(&mut self, want: &Wanted) {
        self.tuned_for = Some(*want);
        self.held = 0;
        for i in 0..self.voices.len() {
            if self.voices[i].held() {
                self.order[self.held] = i;
                self.held += 1;
            }
        }
        let held = &mut self.order[..self.held];
        held.sort_unstable_by_key(|i| self.voices[*i].key);
        let twin = want.count.unwrap_or(TWIN_NEAREST);
        for nth in 0..self.held {
            let i = self.order[nth];
            let tempered = hz_of(self.voices[i].key);
            let below = |n: usize| {
                let low = self.order[n];
                let semis = self.voices[i].key as i32 - self.voices[low].key as i32;
                meeting(semis).map(|at| (low, at))
            };
            let first = (nth > 0 && !want.neighbours).then(|| below(0)).flatten();
            let found = first.or_else(|| nth.checked_sub(1).and_then(below));
            let pair = found.map(|(low, (p, q))| {
                let low_hz = self.voices[low].target;
                let asked = want.of(nth - 1);
                let count = count(low_hz, tempered, (p, q), want.whole_hz, asked, want.reach);
                Pair { low, p, q, count }
            });
            let target = match pair {
                Some(at) => {
                    let low = self.voices[at.low].target;
                    tuned(low, (at.p, at.q), at.count, want.whole_hz)
                }
                None => tempered,
            };
            let voice = &mut self.voices[i];
            voice.pair = pair;
            voice.target = target;
            voice.twin_count = twin_count(target, want.whole_hz, twin, want.reach);
            voice.twin_hz = voice.twin_count * want.whole_hz;
            voice.met = [0.0; PARTIALS];
            if let Some(at) = pair {
                self.voices[i].meets(at.q);
                self.voices[at.low].meets(at.p);
            }
        }
    }

    fn tick(&mut self, s: &Shape, want: &Wanted, wholes: f64) {
        if self.tuned_for != Some(*want) {
            self.tune(want);
        }
        let dt = TICK as f64 / self.rate as f64;
        // Lowest first, so each comes after the one it beats against.
        for n in 0..self.held {
            let i = self.order[n];
            let low = self.voices[i]
                .pair
                .map_or(0.0, |p| self.voices[p.low].began);
            self.voices[i].tick(s, low, wholes, dt);
        }
        for v in self.voices.iter_mut().filter(|v| v.on && !v.held()) {
            v.tick(s, 0.0, wholes, dt);
        }
    }

    fn show(&self, block: &mut Block, tempo: f64, twin: bool) {
        block.meter(PLACE, self.wholes.rem_euclid(1.0));
        block.meter(TEMPO, (tempo / MOST_TEMPO).clamp(0.0, 1.0));
        let mut rows = [[0.0; 4]; SHOWN];
        let mut n = 0;
        let mut row = |key: u8, low: u8, count: f64, off: f64| {
            if n < SHOWN {
                rows[n] = [
                    key as f64 / MOST_KEY,
                    low as f64 / MOST_KEY,
                    (count.abs() / MOST_COUNT).min(1.0),
                    (0.5 + off / (2.0 * MOST_CENTS)).clamp(0.0, 1.0),
                ];
                n += 1;
            }
        };
        // The second string of the lowest note comes first, as a note
        // that beats against itself.
        for (nth, i) in self.order[..self.held].iter().enumerate() {
            let v = &self.voices[*i];
            if nth == 0 && twin {
                let second = v.target + v.twin_count * self.whole_hz(tempo);
                row(v.key, v.key, v.twin_count, cents(second, v.target));
            }
            if let Some(at) = v.pair {
                let off = cents(v.target, hz_of(v.key));
                row(v.key, self.voices[at.low].key, at.count, off);
            } else if nth == 0 && self.held == 1 && !twin {
                row(v.key, v.key, 0.0, 0.0);
            }
        }
        for (n, row) in rows.iter().enumerate() {
            for (k, x) in row.iter().enumerate() {
                block.meter(PAIRS_AT + 4 * n + k, *x);
            }
        }
    }

    fn whole_hz(&self, tempo: f64) -> f64 {
        tempo / 240.0
    }
}

impl Plugin for WellTimed {
    const CATEGORY: kit::Category = kit::Category::Synth;
    const INFO: &'static Info = &Info {
        name: "Well Timed",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "An instrument whose chords beat in time with the song",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.well-timed",
        vst3_processor: [0x5BF6_4508, 0x37B7_24A9, 0xFC90_4F34, 0x4F52_0691],
        vst3_controller: [0xF2F5_9F73, 0x38B7_5D90, 0x4543_3FBC, 0x80E3_865D],
        role: Role::Instrument,
        audio_in: 0,
        audio_out: 2,
        midi_in: true,
        midi_out: false,
        size: (900, 620),
        min_size: (675, 465),
    };

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        list(
            0,
            "beats",
            "Beats",
            "Beating",
            &[
                "Nearest", "1/1", "1/2", "1/4", "1/4T", "1/8", "1/8T", "1/16", "1/16T",
            ],
            5,
        )
        .about("How often each interval swells, or the note value nearest what it does by itself"),
        list(
            1,
            "above",
            "Each above",
            "Beating",
            &["Same", "Double", "Half", "3 for 2"],
            0,
        )
        .about("How the swells of each note further up compare with the one before it"),
        list(
            2,
            "against",
            "Against",
            "Beating",
            &["The bass", "The note below"],
            0,
        )
        .about("Which note each is tuned against: the lowest one held, or the next one down"),
        range(3, "reach", "Reach", "Beating", (2.0, 50.0, 22.0), "ct")
            .decimals(0)
            .about("How far a note may be moved to beat as asked; past it, it beats half as often"),
        range(4, "lands", "Lands", "Beating", (-50.0, 50.0, 0.0), "%")
            .decimals(0)
            .about(
                "Where in its turn each swell is loudest: 0 is on the beat, 50 halfway to the next",
            ),
        range(5, "meet", "Meet", "Sound", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How far the overtones that beat are brought out over the rest of each note"),
        range(6, "twin", "Second string", "Sound", (0.0, 100.0, 0.0), "%")
            .decimals(0)
            .about("A second string on every key, so that one note alone beats in time too"),
        range(7, "tone", "Tone", "Sound", (0.0, 100.0, 45.0), "%")
            .decimals(0)
            .about("How bright a note is: at 0 nearly a sine"),
        range(8, "apart", "Apart", "Sound", (0.0, 100.0, 30.0), "%")
            .decimals(0)
            .about("How much later the right side swells than the left: at 100 the two take turns"),
        range(9, "attack", "Attack", "Level", (2.0, 5000.0, 45.0), "ms")
            .skew(3.0)
            .decimals(0)
            .about("How long a note takes to come up"),
        range(
            10,
            "release",
            "Release",
            "Level",
            (20.0, 10_000.0, 670.0),
            "ms",
        )
        .skew(3.0)
        .decimals(0)
        .about("How long a note takes to fade once it is let go, still in time"),
        kit::output_level(11),
        kit::bypass(12),
        // Ids 40 to 66 are the meters'.
    ];

    const METERS: &'static [Param] = &[
        meter(40, "level", "Out"),
        meter(41, "place", "Place").fraction(),
        meter(42, "tempo", "Tempo").fraction(),
        meter(43, "key1", "Key 1").fraction(),
        meter(44, "low1", "Against 1").fraction(),
        meter(45, "count1", "Swells 1").fraction(),
        meter(46, "moved1", "Moved 1").fraction(),
        meter(47, "key2", "Key 2").fraction(),
        meter(48, "low2", "Against 2").fraction(),
        meter(49, "count2", "Swells 2").fraction(),
        meter(50, "moved2", "Moved 2").fraction(),
        meter(51, "key3", "Key 3").fraction(),
        meter(52, "low3", "Against 3").fraction(),
        meter(53, "count3", "Swells 3").fraction(),
        meter(54, "moved3", "Moved 3").fraction(),
        meter(55, "key4", "Key 4").fraction(),
        meter(56, "low4", "Against 4").fraction(),
        meter(57, "count4", "Swells 4").fraction(),
        meter(58, "moved4", "Moved 4").fraction(),
        meter(59, "key5", "Key 5").fraction(),
        meter(60, "low5", "Against 5").fraction(),
        meter(61, "count5", "Swells 5").fraction(),
        meter(62, "moved5", "Moved 5").fraction(),
        meter(63, "key6", "Key 6").fraction(),
        meter(64, "low6", "Against 6").fraction(),
        meter(65, "count6", "Swells 6").fraction(),
        meter(66, "moved6", "Moved 6").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/meeting.js",
            "text/javascript",
            include_str!("../ui/meeting.js"),
        ),
    ];

    fn new() -> Self {
        let mut me = Self {
            rate: 48_000.0,
            voices: Vec::new(),
            order: [0; VOICES],
            held: 0,
            tuned_for: None,
            sustain: false,
            into: 0,
            wholes: 0.0,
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
        self.held = 0;
        self.tuned_for = None;
        self.sustain = false;
        self.into = 0;
        self.wholes = 0.0;
    }

    fn tail(&self) -> u32 {
        // Down to nothing is twice as far as the 60 dB Release is.
        (2.0 * 10.0 * self.rate) as u32
    }

    fn process(&mut self, block: &mut Block) {
        let share = |i: usize| block.value(i) as f64 / 100.0;
        let asked = block.transport.tempo.filter(|t| t.is_finite() && *t > 0.0);
        let tempo = asked.unwrap_or(NO_TEMPO).clamp(10.0, MOST_TEMPO);
        let want = Wanted {
            count: COUNTS[block.choice(BEATS).min(COUNTS.len() - 1)],
            above: block.choice(ABOVE),
            neighbours: block.choice(AGAINST) == 1,
            reach: block.value(REACH) as f64,
            whole_hz: self.whole_hz(tempo),
        };
        let shape = Shape {
            meet: share(MEET),
            tone: share(TONE),
            apart: share(APART) / 2.0,
            twin: share(TWIN),
            land: share(LANDS),
            attack_s: block.value(ATTACK) as f64 / 1000.0,
            release_s: block.value(RELEASE) as f64 / 1000.0,
        };
        // Where the song is, while it plays; on from there by itself
        // while it does not.
        let beats = block.transport.beats.filter(|b| b.is_finite());
        if let Some(beats) = beats.filter(|_| block.transport.playing) {
            self.wholes = beats / 4.0;
        }
        let a_sample = want.whole_hz / self.rate as f64;
        let output = db_to_gain(block.value(OUTPUT));
        let frames = block.frames();
        let mut loudest = 0.0f32;
        let mut next_event = 0;
        let mut i = 0;
        while i < frames {
            while next_event < block.events.len() && block.events[next_event].offset as usize <= i {
                self.hear(block.events[next_event].data);
                next_event += 1;
            }
            if self.into == 0 {
                self.tick(&shape, &want, self.wholes + i as f64 * a_sample);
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
            let gains: [f32; TICK] = std::array::from_fn(|k| match k < n {
                true => self.output.next(output),
                false => 0.0,
            });
            for (ch, made) in made.iter().enumerate().take(block.outputs()) {
                let out = &mut block.output(ch)[i..i + n];
                for ((out, x), gain) in out.iter_mut().zip(made).zip(gains) {
                    *out = *x as f32 * gain;
                    loudest = loudest.max(out.abs());
                }
            }
            i += n;
            self.into = (self.into + n) % TICK;
        }
        while next_event < block.events.len() {
            self.hear(block.events[next_event].data);
            next_event += 1;
        }
        self.wholes += frames as f64 * a_sample;
        block.meter(LEVEL, to_fraction(loudest));
        self.show(block, tempo, shape.twin > 0.0);
    }
}

kit_vst3::export!(WellTimed);
kit_clap::export!(WellTimed);
