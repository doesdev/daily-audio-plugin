//! Kit Ceiling: the kit's ceiling (`kit_dsp::Held`) on its own. Nothing
//! goes past it, between the samples either, held one of four ways: by
//! a gain that looks ahead, or by the least change that holds it, at
//! three depths. It is what Brimful holds its ceiling with and nothing
//! else, so it can end any chain, and free. The glass shows the peaks
//! as they came to the ceiling and as they went on, what was taken, and
//! the highest true peak since play started.

use kit::aim::{Ear, LIMITER, Learner};
use kit::level::{PEAK_SPAN, db_to_gain, peak, to_fraction, told};
use kit::{Asset, Block, Common, Info, Param, Plugin, Role, Side, list, meter, range};
use kit_dsp::{Depth, Held, Loudness, Match, Release, Smooth, Wait};
use std::sync::Arc;

// Indexes into PARAMS, for `Block`.
pub const PLAYING: usize = 0;
pub const FOLLOW: usize = 1;
pub const FILE: usize = 2;
/// The ceiling, which is the outer ring of the level knob.
pub const OUTPUT: usize = 3;
pub const TRUE_PEAK: usize = 4;
pub const AHEAD: usize = 5;
pub const TONES: usize = 6;
pub const RELEASE: usize = 7;
pub const HEAR: usize = 8;
pub const GAIN_IN: usize = 9;
pub const LINK: usize = 10;
pub const BYPASS: usize = 11;
pub const MATCH: usize = 12;
pub const AUTO: usize = 13;
pub const SIDES: usize = 14;
pub const GAINS: usize = 15;
pub const STRIKES: usize = 16;
/// The mark Learn aims for.
pub const AIM: usize = 17;

// What Hear plays.
pub const HEAR_OUT: usize = 0;
pub const HEAR_TAKEN: usize = 1;

// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
/// The highest that came to the ceiling and that went on under it, at
/// one moment of the sound, before any matching.
pub const CAME: usize = 2;
pub const WENT: usize = 3;
/// The highest true peak since play started, as its share of
/// `kit::level::PEAK_SPAN`.
pub const HIGHEST: usize = 4;

// How fast a moved drive is followed, in ms.
const EASE_MS: f32 = 20.0;

/// How the gain comes back at `ms`: one speed, whatever it was before.
/// At nought it comes back as fast as it fell.
pub fn release_of(ms: f32) -> Option<Release> {
    (ms > 0.0).then_some(Release {
        fast_ms: ms,
        slow_ms: ms,
        after_ms: ms,
        follows: false,
    })
}

pub struct KitCeiling {
    // What the latency follows, as it stood when the plugin was last
    // started, and whether the host is rendering to a file.
    ahead_ms: f32,
    true_peak: bool,
    playing_at: usize,
    follows: bool,
    file_at: usize,
    rendering: bool,
    held: Held,
    // The release last told, and whether it follows the sound.
    release: (f32, bool),
    drive: Smooth,
    matcher: Match,
    // The sound as driven, and how loud it came in, waiting as long as
    // what comes out.
    driven: [Wait; 2],
    heard: Wait,
    // For the highest true peak, and whether the host was playing at
    // the last block: a start of play counts again.
    loudness: Loudness,
    playing: bool,
    // What the side is handed while it learns.
    ear: Option<Arc<Ear>>,
}

// How the ceiling is held, read from a host's list: playing, whether
// a file follows, and a file's own.
fn held_of(settings: &[f64]) -> (usize, bool, usize) {
    let at = |i: usize| KitCeiling::PARAMS[i].plain(settings[i]);
    (
        at(PLAYING).round() as usize,
        at(FOLLOW) >= 0.5,
        at(FILE).round() as usize,
    )
}

// How far it looks ahead and whether it holds by true peak, read from
// a host's list.
fn ahead_of(settings: &[f64]) -> (f32, bool) {
    let at = |i: usize| KitCeiling::PARAMS[i].plain(settings[i]);
    (at(AHEAD) as f32, at(TRUE_PEAK) >= 0.5)
}

impl Plugin for KitCeiling {
    const CATEGORY: kit::Category = kit::Category::Mastering;
    const INFO: &'static Info = &Info {
        name: "Kit Ceiling",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The kit's ceiling, alone",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-ceiling",
        vst3_processor: [0xF76B_C7EE, 0x0F19_9BB3, 0x48DA_20C0, 0xC8F6_FF12],
        vst3_controller: [0x171F_411B, 0xC8D4_AC6B, 0xFE3F_0412, 0x89DF_95AE],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (1040, 600),
        min_size: (780, 450),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        kit::held_playing(0),
        kit::held_follow(1),
        kit::held_file(2),
        kit::ceiling(3),
        kit::ceiling_between(4),
        kit::ceiling_ahead(5),
        kit::held_tones(6),
        range(7, "release", "Release", "Ceiling", (0.0, 500.0, 0.0), "ms")
            .skew(2.0)
            .step(1.0)
            .decimals(0)
            .floor("None")
            .about("At Light, how long the gain takes to come back after a peak. With One gain, None lets it back as fast as it fell and keeps the most level; longer is cleaner on a bass, and leaves the sound lower for as long. With Two it is the slow one's, and None is its own 10 ms, slower under a bass"),
        list(8, "hear", "Hear", "Ceiling", &["Out", "Taken"], HEAR_OUT)
            .about("Play what goes out, or only what the ceiling took off"),
        kit::input_level(9).about("How hard the sound is driven into the ceiling"),
        kit::level_link(10),
        kit::bypass(11),
        kit::level_match(12),
        // Ids 13 to 17 are the meters'.
        kit::ceiling_auto(18).about("At Light, let the gain come back by itself: at once after a lone peak, and slowly where the sound keeps it down. Release rests while it is on"),
        kit::ceiling_sides(19),
        kit::ceiling_gains(20),
        kit::ceiling_strikes(21),
        kit::learn_aim(22),
    ];

    const METERS: &'static [Param] = &[
        meter(13, "input", "In"),
        meter(14, "level", "Out"),
        meter(15, "came", "Into the ceiling"),
        meter(16, "went", "Under the ceiling"),
        meter(17, "highest", "True peak").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            ahead_ms: 2.0,
            true_peak: true,
            playing_at: kit::HELD_LIGHT,
            follows: true,
            file_at: kit::HELD_PRISTINE,
            rendering: false,
            held: Held::new(rate, 2.0, true, None, true),
            release: (0.0, false),
            drive: Smooth::new(1.0, EASE_MS, rate),
            matcher: Match::new(rate),
            driven: std::array::from_fn(|_| Wait::new(0)),
            heard: Wait::new(0),
            loudness: Loudness::new(rate),
            playing: false,
            ear: None,
        }
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Learner::<Self>::new(&LIMITER)))
    }

    fn join(&mut self, common: &Common) {
        self.ear = common.clone().downcast().ok();
    }

    fn settle(&mut self, settings: &[f64]) {
        (self.playing_at, self.follows, self.file_at) = held_of(settings);
        (self.ahead_ms, self.true_peak) = ahead_of(settings);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let (ahead, true_peak) = ahead_of(settings);
        // Past Light the depths are as late as each other.
        let (playing, follows, file) = held_of(settings);
        let light = kit::HELD_LIGHT;
        let held = (playing > light) as u32 * 4 + follows as u32 * 2 + (file > light) as u32;
        ((ahead * 10.0).round() as u32 * 2 + true_peak as u32) * 8 + held
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        if let Some(ear) = &self.ear {
            ear.at_rate(rate);
        }
        let way = kit::held_way(self.rendering, self.playing_at, self.follows, self.file_at);
        // A file that follows is made the way it is played, its work
        // spread the same, and so is what was played to the last bit;
        // a file of its own has no one waiting.
        self.held = Held::new(
            rate,
            self.ahead_ms,
            self.true_peak,
            Depth::of_way(way),
            !self.rendering || self.follows,
        );
        self.release = (0.0, false);
        let rest = Self::PARAMS[GAIN_IN].default as f32;
        self.drive = Smooth::new(db_to_gain(rest), EASE_MS, rate);
        self.matcher = Match::new(rate);
        let late = self.held.delay();
        self.driven = std::array::from_fn(|_| Wait::new(late));
        self.heard = Wait::new(late);
        self.loudness = Loudness::new(rate);
    }

    fn latency(&self) -> u32 {
        self.held.delay() as u32
    }

    fn reset(&mut self) {
        self.held.reset();
        self.matcher.reset();
        self.driven.iter_mut().for_each(Wait::reset);
        self.heard.reset();
        // The highest peak is kept: it is counted again when play
        // starts, not when the host stops or jumps.
    }

    fn process(&mut self, block: &mut Block) {
        let playing = block.transport.playing;
        if playing && !self.playing {
            self.loudness.reset();
        }
        self.playing = playing;
        self.held.set_ceiling(db_to_gain(block.value(OUTPUT)));
        self.held.set_tone(block.value(TONES));
        // Between the three depths past Light nothing is later or
        // sooner, so a change of depth is taken at the next frame.
        self.held.set_depth(Depth::of_way(kit::held_way(
            self.rendering,
            block.choice(PLAYING),
            block.on(FOLLOW),
            block.choice(FILE),
        )));
        // Told only when it moves: it starts from where the gain is.
        let release = (block.value(RELEASE), block.on(AUTO));
        if release != self.release {
            self.release = release;
            self.held.set_release(match release {
                (_, true) => Some(Release::FOLLOWS),
                (ms, false) => release_of(ms),
            });
        }
        self.held.set_link(block.value(SIDES) / 100.0);
        self.held
            .set_two(block.choice(GAINS) == 1, block.value(STRIKES) / 100.0);
        let drive = db_to_gain(block.value(GAIN_IN));
        let taken = block.choice(HEAR) == HEAR_TAKEN;
        // Matching rests while something other than the result is
        // heard, and only ever turns it down, so the ceiling holds.
        let matching = block.on(MATCH) && !taken;
        let sides = block.outputs().min(2);

        let mut heard = 0.0f32;
        for ch in 0..block.inputs().min(2) {
            heard = heard.max(peak(block.input(ch)));
        }
        if let Some(ear) = &self.ear {
            ear.listen(block);
        }
        let (mut came, mut went) = (0.0f32, 0.0f32);
        for i in 0..block.frames() {
            let drive = self.drive.next(drive);
            let input = |ch: usize| {
                let ch = ch.min(block.inputs().saturating_sub(1));
                block.input(ch).get(i).copied().unwrap_or(0.0)
            };
            let (left, right) = (input(0), input(1));
            let (l, r) = (left * drive, right * drive);
            let (out_l, out_r) = self.held.next(l, r);
            // How high it goes, before any matching for a listen.
            self.loudness.next(out_l, out_r);
            let driven = [self.driven[0].next(l), self.driven[1].next(r)];
            came = came.max(driven[0].abs()).max(driven[1].abs());
            went = went.max(out_l.abs()).max(out_r.abs());
            let heard_now = self
                .heard
                .next(self.matcher.came(0, left) + self.matcher.came(1, right));
            let made = self.matcher.made(0, out_l) + self.matcher.made(1, out_r);
            let gain = self.matcher.next(heard_now, made, matching).min(1.0);
            let out = match taken {
                true => [driven[0] - out_l, driven[1] - out_r],
                false => [out_l * gain, out_r * gain],
            };
            for (ch, out) in out.iter().enumerate().take(sides) {
                block.output(ch)[i] = *out;
            }
        }

        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(CAME, to_fraction(came));
        block.meter(WENT, to_fraction(went));
        block.meter(HIGHEST, told(self.loudness.true_peak(), PEAK_SPAN));
    }
}

kit_vst3::export!(KitCeiling);
kit_clap::export!(KitCeiling);
