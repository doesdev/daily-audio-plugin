//! Kit Send: the kit's sending, alone. Every plugin of this line can
//! send its sound to another of them to take as its sidechain
//! (`docs/decisions/0017-sound-sent-from-plugin-to-plugin.md`); this
//! is a plugin that does that and nothing else, so a track with none
//! of the others on it can be sent too. The sending itself is the
//! kit's, before and after `process`: here the sound only passes.

pub mod chain;

use kit::level::{peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, Side, meter};

// Index into PARAMS, for `Block`.
pub const BYPASS: usize = 0;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;

pub struct KitSend;

impl Plugin for KitSend {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &Info {
        name: "Kit Send",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Sends a track to any of our plugins as its sidechain",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-send",
        vst3_processor: [0xECBA_E26B, 0x5C94_07EE, 0xE7C1_D8CE, 0xB385_6FA7],
        vst3_controller: [0xEBE3_97F7, 0x14A5_F39F, 0xE662_0FCE, 0x3DE1_00DF],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 560),
        min_size: (615, 420),
    };

    // It sends from the moment it is put on a track, and its mix is
    // how much of each band goes.
    const SENDER: bool = true;

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused. All that
    // is set here is the kit's own, which it puts after these.
    const PARAMS: &'static [Param] = &[
        // Ids 0 and 1 are the meters'.
        kit::bypass(2),
    ];

    const METERS: &'static [Param] = &[meter(0, "level", "Out"), meter(1, "input", "In")];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/flow.js", "text/javascript", include_str!("../ui/flow.js")),
        (
            "/chain.js",
            "text/javascript",
            include_str!("../ui/chain.js"),
        ),
        (
            "/steps.js",
            "text/javascript",
            include_str!("../ui/steps.js"),
        ),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        Self
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(chain::Head::new(kit::defaults::home())))
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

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

kit_vst3::export!(KitSend);
kit_clap::export!(KitSend);
