//! Kit Introspect: what any of our plugins, or a chain with anyone
//! else's in it, is doing to the sound
//! (`docs/decisions/0018-looking-at-a-plugin-from-another.md`).
//!
//! The sound of its own track goes through it untouched. What it looks
//! at is another instance, picked from a list: that one writes what
//! comes in and what goes out where this can read it, and tries sounds
//! on a copy of itself when asked. All of it is read off the audio
//! thread, by a thread of its side's that runs only while its editor
//! is open (`watch`).

mod asked;
mod capture;
mod ends;
mod found;
mod live;
mod mine;
mod moves;
mod said;
mod trials;
mod watch;

use kit::level::{peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, Side, list, meter, range, toggle};

pub use capture::{FOLDER, SCHEMA};
pub use trials::{BLOCKS, FAN};

// Indexes into PARAMS.
pub const VIEW: usize = 0;
pub const FROM: usize = 1;
pub const HALVES: usize = 2;
pub const LOOK_BACK: usize = 3;
pub const TEST_LEVEL: usize = 4;
pub const FOLLOW: usize = 5;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;

/// What there is to see, in the order of `VIEW`.
pub const TONE: usize = 0;
pub const LEVELS: usize = 1;
pub const DIRT: usize = 2;
pub const WAVE: usize = 3;
pub const COST: usize = 4;
pub const CHANGES: usize = 5;

pub struct KitIntrospect;

impl Plugin for KitIntrospect {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Analyzer;
    const INFO: &'static Info = &Info {
        name: "Kit Introspect",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Shows what a plugin or a whole chain does to the sound",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-introspect",
        vst3_processor: [0x00D0_36D8, 0xA410_F7B8, 0xD413_EC5F, 0xB51C_CF75],
        vst3_controller: [0xB284_24BE, 0xF691_7C02, 0x6853_7C74, 0xBA48_7A06],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (1040, 760),
        min_size: (780, 570),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused. None of
    // these changes a sound: they are how it is looked at.
    const PARAMS: &'static [Param] = &[
        list(
            0,
            "view",
            "Show",
            "Look",
            &["Tone", "Level", "Distortion", "Wave", "Cost", "Changes"],
            0,
        )
        .about("What the glass shows"),
        list(1, "from", "Read from", "Look", &["The music", "Tests"], 0).about(
            "Whether what is shown is read from what is playing, or a sound of your own, or from sounds put through a copy that nobody hears",
        ),
        list(
            2,
            "halves",
            "Two halves",
            "Look",
            &["Left and right", "Middle and sides"],
            0,
        )
        .about("How the music is parted to be read"),
        range(3, "look_back", "Look back", "Look", (0.3, 20.0, 3.0), "s")
            .step(0.1).skew(2.5)
            .decimals(1)
            .about("How much of the music is averaged: longer is steadier, shorter follows sooner"),
        range(4, "test_level", "Test level", "Tests", (-60.0, 0.0, -18.0), "dB")
            .step(1.0)
            .decimals(0)
            .about("How loud the tests are: what a compressor or a drive does depends on it"),
        toggle(5, "follow", "Test as it changes", "Tests", true)
            .about("Tests again by itself whenever a setting of what is looked at has moved"),
    ];

    // Ids 6 and 7 are the meters'.
    const METERS: &'static [Param] = &[meter(6, "level", "Out"), meter(7, "input", "In")];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/draw.js", "text/javascript", include_str!("../ui/draw.js")),
        ("/deep.js", "text/javascript", include_str!("../ui/deep.js")),
        ("/zoom.js", "text/javascript", include_str!("../ui/zoom.js")),
        ("/mine.js", "text/javascript", include_str!("../ui/mine.js")),
        ("/read.js", "text/javascript", include_str!("../ui/read.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        Self
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(watch::Watch::new(kit::defaults::home())))
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    // The sound goes out as it came in: looking changes nothing.
    fn process(&mut self, block: &mut Block) {
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for ch in 0..block.outputs() {
            let (from, to) = block.io(ch);
            to.copy_from_slice(from);
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(heard));
    }
}

kit_vst3::export!(KitIntrospect);
kit_clap::export!(KitIntrospect);
