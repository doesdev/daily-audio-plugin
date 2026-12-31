//! Kit Chain: several plugins as one. They are held as they are
//! installed, put in any order and changed as they play, each with its
//! own Mix and matched to what went into it.
//!
//! `plan` and `stage` are the half that plays, `turns` how one
//! arrangement becomes another, `crew` who is held and `side` what a
//! project and the page can do with it all.

pub mod channel;
pub mod copies;
pub mod crew;
pub mod guests;
pub mod layout;
pub mod missed;
pub mod notes;
pub mod outs;
pub mod parts;
pub mod plan;
pub mod player;
pub mod river;
pub mod side;
pub mod stage;
pub mod tripwire;
pub mod turns;
pub mod windows;
pub mod worn;

use kit::level::{peak, to_fraction};
use kit::{Asset, Block, Common, Info, Param, Plugin, Role, Side, meter, range};
use kit_dsp::{BandMix, Bands, LevelPair, Match};
use layout::HANDS;
use side::Shared;
use stage::{Song, Stage};
use std::sync::Arc;
use std::sync::atomic::Ordering;

// Indexes into PARAMS, for `Block`: the Hands are the first sixteen.
pub const GAIN_IN: usize = HANDS;
pub const MIX: usize = HANDS + 1;
pub const OUTPUT: usize = HANDS + 2;
pub const BYPASS: usize = HANDS + 3;
pub const MATCH: usize = HANDS + 4;
pub const LINK: usize = HANDS + 5;
pub const BANDS: usize = HANDS + 6;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

pub struct KitChain {
    // What it holds in common with its side, where it has one: without
    // one there is nobody in the chain and the sound goes by.
    shared: Option<Arc<Shared>>,
    stage: Option<Stage>,
    // How late the side has said the chain is, and how late it was
    // made.
    told: usize,
    late: usize,
    tail: u32,
    rendering: bool,
    sound: [Vec<f32>; 2],
    key: [Vec<f32>; 2],
    // What went into the chain and how far it had been pushed, in this
    // block, and for as long as the chain is late.
    pushed: Vec<([f32; 2], f32)>,
    dry: Vec<([f32; 2], f32)>,
    at: usize,
    levels: LevelPair,
    // The output level for each sample of the block, worked out with
    // the input's before the chain plays.
    outs: Vec<f32>,
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
}

const fn hand(id: u32, key: &'static str, title: &'static str) -> Param {
    range(id, key, title, "Hands", (0.0, 100.0, 0.0), "%")
        .decimals(0)
        .about("Moves whatever it has been given inside the chain, each between ends of its own")
}

impl Plugin for KitChain {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &Info {
        name: "Kit Chain",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Several plugins as one, in any order, changed as they play",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: side::OWN_ID,
        vst3_processor: [0xFA76_47BA, 0xDE69_A0DC, 0x9FE3_9A07, 0x3206_B67E],
        vst3_controller: [0x9029_C71B, 0xC9C2_125B, 0x98B6_B017, 0xFA1B_141A],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: true,
        midi_out: false,
        size: (1000, 680),
        min_size: (750, 480),
    };

    const KEY_IN: u32 = 2;

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        hand(0, "hand_1", "Hand 1"),
        hand(1, "hand_2", "Hand 2"),
        hand(2, "hand_3", "Hand 3"),
        hand(3, "hand_4", "Hand 4"),
        hand(4, "hand_5", "Hand 5"),
        hand(5, "hand_6", "Hand 6"),
        hand(6, "hand_7", "Hand 7"),
        hand(7, "hand_8", "Hand 8"),
        hand(8, "hand_9", "Hand 9"),
        hand(9, "hand_10", "Hand 10"),
        hand(10, "hand_11", "Hand 11"),
        hand(11, "hand_12", "Hand 12"),
        hand(12, "hand_13", "Hand 13"),
        hand(13, "hand_14", "Hand 14"),
        hand(14, "hand_15", "Hand 15"),
        hand(15, "hand_16", "Hand 16"),
        kit::input_level(16),
        kit::mix(17),
        kit::output_level(18),
        // Ids 19 and 20 are the meters'.
        kit::bypass(21),
        kit::level_match(22),
        kit::level_link(23),
        kit::band_count(24),
        kit::band_border(25, 1),
        kit::band_border(26, 2),
        kit::band_border(27, 3),
        kit::band_border(28, 4),
        kit::band_border(29, 5),
        kit::band_mix(30, 1),
        kit::band_mix(31, 2),
        kit::band_mix(32, 3),
        kit::band_mix(33, 4),
        kit::band_mix(34, 5),
        kit::band_mix(35, 6),
    ];

    const METERS: &'static [Param] = &[meter(19, "level", "Out"), meter(20, "input", "In")];

    const CARRIES: Option<kit::Carries> = Some(side::CARRIES);

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        (
            "/chain.js",
            "text/javascript",
            include_str!("../ui/chain.js"),
        ),
        (
            "/river.js",
            "text/javascript",
            include_str!("../ui/river.js"),
        ),
        (
            "/panels.js",
            "text/javascript",
            include_str!("../ui/panels.js"),
        ),
        (
            "/whole.js",
            "text/javascript",
            include_str!("../ui/whole.js"),
        ),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            shared: None,
            stage: None,
            told: 0,
            late: 0,
            tail: 0,
            rendering: false,
            sound: Default::default(),
            key: Default::default(),
            pushed: Vec::new(),
            dry: Vec::new(),
            at: 0,
            levels: LevelPair::new(EASE_MS, rate, 0),
            outs: Vec::new(),
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
        }
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(side::Keeper::new(side::shop())))
    }

    fn join(&mut self, common: &Common) {
        self.shared = common.clone().downcast().ok();
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn later(&mut self, frames: u32) {
        self.told = frames as usize;
    }

    // The Mix by band is late by what its bands need, and only as
    // they stood when the plugin was last started.
    fn settle(&mut self, settings: &[f64]) {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        BandMix::read(at, MIX, BANDS).latency_ms()
    }

    fn prepare(&mut self, rate: f32, max_block: usize) {
        let block = max_block.max(1);
        let was = self.stage.take();
        self.stage = self.shared.as_ref().map(|shared| {
            let (stage, tail) = shared.prepare(was, rate, block, self.told, self.rendering);
            self.tail = tail;
            stage
        });
        self.late = self.stage.as_ref().map_or(0, Stage::late);
        self.dry = vec![([0.0; 2], 1.0); self.late];
        self.pushed = vec![([0.0; 2], 1.0); block];
        self.at = 0;
        self.sound = std::array::from_fn(|_| vec![0.0; block]);
        self.key = std::array::from_fn(|_| vec![0.0; block]);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.levels = LevelPair::new(EASE_MS, rate, self.latency() as usize);
        self.outs = vec![1.0; block];
    }

    fn latency(&self) -> u32 {
        (self.late + self.bands.delay()) as u32
    }

    fn tail(&self) -> u32 {
        self.tail
    }

    fn reset(&mut self) {
        self.levels.reset();
        self.bands.reset();
        self.dry.fill(([0.0; 2], 1.0));
        if let Some(stage) = &mut self.stage {
            stage.reset();
        }
    }

    fn process(&mut self, block: &mut Block) {
        let n = block.frames();
        let sides = block.outputs().min(2);
        let gain_in = block.value(GAIN_IN);
        let output = block.value(OUTPUT);
        let matching = block.choice(MATCH) == 1;
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));

        let mut heard = 0.0f32;
        for ch in 0..2 {
            // A host with one channel has it heard on both sides.
            let from = ch.min(block.inputs().saturating_sub(1));
            self.sound[ch][..n].copy_from_slice(&block.input(from)[..n]);
            heard = heard.max(peak(block.input(from)));
            match block.key(ch) {
                Some(key) => self.key[ch][..n].copy_from_slice(&key[..n]),
                None => self.key[ch][..n].fill(0.0),
            }
        }
        // The input level is the push into the chain, and what is mixed
        // with the chain is what went into it.
        let [l, r] = self.sound.each_mut().map(|sound| &mut sound[..n]);
        for i in 0..n {
            let (gain, out) = self.levels.next(gain_in, output);
            self.outs[i] = out;
            (l[i], r[i]) = (l[i] * gain, r[i] * gain);
            self.pushed[i] = ([l[i], r[i]], gain);
        }
        if let (Some(stage), Some(shared)) = (&mut self.stage, &self.shared) {
            let song = Song {
                at: block.transport,
                hands: std::array::from_fn(|k| block.value(k) / 100.0),
            };
            let key = [&self.key[0][..n], &self.key[1][..n]];
            stage.hear(block.events);
            stage.play(&shared.post, [&mut *l, &mut *r], key, &song);
        }
        for i in 0..n {
            let (dry, gain) = match self.dry.get_mut(self.at) {
                Some(slot) => std::mem::replace(slot, self.pushed[i]),
                None => self.pushed[i],
            };
            self.at = match self.at + 1 >= self.dry.len() {
                true => 0,
                false => self.at + 1,
            };
            let wet = [l[i], r[i]];
            let mixed = [0, 1].map(|ch| self.bands.next(ch, dry[ch], wet[ch]));
            // Matched to what came in, before it was pushed and before
            // the output level, which is the person's own on top.
            let came = self.matcher.came(0, dry[0]) + self.matcher.came(1, dry[1]);
            let came = came / (gain * gain).max(1e-12);
            let came = self.bands.wait(0, came);
            let made = self.matcher.made(0, mixed[0]) + self.matcher.made(1, mixed[1]);
            let gain = self.matcher.next(came, made, matching);
            let gain = gain * self.outs[i];
            for (ch, mixed) in mixed.iter().enumerate().take(sides) {
                block.output(ch)[i] = mixed * gain;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(INPUT, to_fraction(heard));
    }
}

impl Drop for KitChain {
    // A host makes the plugin again whenever it starts it: whoever is
    // playing waits for the next one.
    fn drop(&mut self) {
        if let (Some(shared), Some(stage)) = (&self.shared, self.stage.take())
            && !shared.closed.load(Ordering::Acquire)
        {
            shared.park(stage);
        }
    }
}

kit_vst3::export!(KitChain);
kit_clap::export!(KitChain);
