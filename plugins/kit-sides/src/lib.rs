//! Kit Sides: the kit's middle and sides, alone. Every plugin of this
//! line that works on the middle and the sides apart ends in
//! `kit_dsp::MidSide`: hear either half alone, weigh one against the
//! other, and keep the bass off the sides. This is that and nothing
//! else, so it can be had on its own, and free.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, meter};
use kit_dsp::{MidSide, Smooth, decode, encode};

// Indexes into PARAMS, for `Block`.
pub const LISTEN: usize = 0;
pub const BALANCE: usize = 1;
pub const GUARD: usize = 2;
pub const OUTPUT: usize = 3;
pub const BYPASS: usize = 4;
pub const SLOPE: usize = 5;
pub const SIDES_MAKEUP: usize = 6;
pub const SIDES_TAKEN: usize = 7;
pub const SIDES_HIGHER: usize = 8;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
pub const MID: usize = 2;
pub const SIDE: usize = 3;
pub const MID_OUT: usize = 4;
pub const SIDE_OUT: usize = 5;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

pub struct KitSides {
    halves: MidSide,
    output: Smooth,
}

impl Plugin for KitSides {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Spatial;
    const INFO: &'static Info = &Info {
        name: "Kit Sides",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The kit's middle and sides, alone",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-sides",
        vst3_processor: [0x6945_1314, 0x9AFD_5258, 0x3550_9299, 0x266C_27B2],
        vst3_controller: [0x6F8E_B58B, 0x8651_DF6B, 0x86D9_7060, 0x8D3B_D864],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 536),
        min_size: (615, 402),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused. The first
    // three are the kit's own, as every plugin that works on the
    // middle and the sides has them.
    const PARAMS: &'static [Param] = &[
        kit::listen(0),
        kit::balance(1),
        kit::sides_from(2),
        kit::output_level(3),
        // Ids 4 to 7, 9 and 10 are the meters'.
        kit::bypass(8),
        kit::sides_slope(11),
        kit::sides_makeup(12),
        kit::sides_taken(13),
        kit::sides_higher(14),
    ];

    const METERS: &'static [Param] = &[
        meter(4, "level", "Out"),
        meter(5, "input", "In"),
        meter(6, "mid", "Mid"),
        meter(7, "side", "Side"),
        meter(9, "mid_out", "Mid out"),
        meter(10, "side_out", "Side out"),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/halves.js",
            "text/javascript",
            include_str!("../ui/halves.js"),
        ),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            halves: MidSide::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
        }
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.halves = MidSide::new(rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
    }

    fn reset(&mut self) {
        self.halves.reset();
    }

    fn process(&mut self, block: &mut Block) {
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        let output = db_to_gain(block.value(OUTPUT));
        // The guard for bass on the sides is set and left: once a block.
        let makeup = block.value(SIDES_MAKEUP) / 100.0;
        self.halves.make_up(makeup, block.hearing_guard());
        self.halves.watch(block.guarded());
        self.halves.take(block.value(SIDES_TAKEN) / 100.0);
        let corner = kit::sides_corner(block.value(GUARD), block.value(SIDES_HIGHER));
        self.halves.guard(corner, block.choice(SLOPE));

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        // Each half's peak as it came in and as it goes out, for the
        // picture: soft as far as the first, solid as far as the second.
        let (mut most_mid, mut most_side) = (0.0f32, 0.0f32);
        let (mut mid_out, mut side_out) = (0.0f32, 0.0f32);
        for i in 0..block.frames() {
            let at = |ch: usize| block.input(ch).get(i).copied().unwrap_or(0.0);
            let (mid, side) = encode(at(0), at(1));
            most_mid = most_mid.max(mid.abs());
            most_side = most_side.max(side.abs());
            let (mid, side) = self.halves.weigh(mid, side, balance, listen);
            let (left, right) = decode(mid, side);
            let output = self.output.next(output);
            // What goes out is read once everything is done to it, the
            // guard and the Output with the rest.
            mid_out = mid_out.max((mid * output).abs());
            side_out = side_out.max((side * output).abs());
            for (ch, value) in [left, right].iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = value * output;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(MID, to_fraction(most_mid));
        block.meter(SIDE, to_fraction(most_side));
        // Bypassed, what goes out is what came in: the kit fades to it
        // after this, while the work above goes on unheard.
        if block.on(BYPASS) {
            (mid_out, side_out) = (most_mid, most_side);
        }
        block.meter(MID_OUT, to_fraction(mid_out));
        block.meter(SIDE_OUT, to_fraction(side_out));
    }
}

kit_vst3::export!(KitSides);
kit_clap::export!(KitSides);
