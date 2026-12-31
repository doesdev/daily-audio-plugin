//! Party Line: the input module of a large console of about 1970. A
//! gain stage with a pad and a transformer on its mic side, then three
//! bands, each a coil and four capacitors, that all meet at one point.
//! On such a line everyone hears everyone: a band turned up beside
//! another is not added to it, and every band moves when one coil
//! fills.
//!
//! Its numbers are in one table (`values`), each with where it came
//! from. The way through is `strip`; the bands are the kit's
//! (`kit_dsp::Arms`), the transformer the kit's, and the whole of it
//! runs through the kit's oversampler since it bends.

pub mod strip;
pub mod values;

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, list, meter, quality, range, toggle};
use kit_dsp::{CoilShape, Delay, Filters, IronShape, LevelPair, Match, Need, Oversampled, Smooth};
use strip::Strip;
use values::PITCHES;

// Indexes into PARAMS, for `Block`.
pub const GAIN_IN: usize = 0;
pub const SOURCE: usize = 1;
pub const PAD: usize = 2;
/// The first setting of the low band: each band is two from there, its
/// gain and its pitch, low, middle and top.
pub const BAND: usize = 3;
/// Its pitch, that many after its gain.
pub const HZ: usize = 1;
pub const DRIVE: usize = 9;
pub const SIZE: usize = 10;
pub const IRON: usize = 11;
pub const IRON_DRIVE: usize = 12;
pub const IRON_SIZE: usize = 13;
pub const IRON_MATERIAL: usize = 14;
pub const IRON_SOURCE: usize = 15;
pub const IRON_GRIP: usize = 16;
pub const IRON_TOP: usize = 17;
pub const IRON_RING: usize = 18;
pub const MIX: usize = 19;
pub const OUTPUT: usize = 20;
pub const BYPASS: usize = 21;
pub const MATCH: usize = 22;
pub const OVERSAMPLING: usize = 23;
pub const RENDER: usize = 24;
pub const LEVEL_LINK: usize = 25;
pub const FILTERS: usize = 26;
pub const PLAYED: usize = 27;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
/// How far up its supply each amplifier is: at one it has run out.
pub const AMP_IN: usize = 2;
pub const AMP_OUT: usize = 3;
/// The first of three: how full each band's coil is.
pub const FULL: usize = 4;
/// How far the transformer's core is filled.
pub const FILL: usize = 7;
/// How full the fullest of the coils is.
pub const CORE: usize = 8;

/// How many bands there are.
pub const BANDS: usize = 3;

// How fast a moved level is followed, in ms.
const EASE_MS: f32 = 20.0;
// How fast a band's gain is followed, in dB a ms. A straight line, so
// that it gets to nothing, which is where it is switched.
const TURNS: f32 = 1.0;
// How long the meters of the cores and the supply take to fall back,
// in seconds.
const FALLS: f32 = 0.3;
// From here up a band near the top of hearing is as the circuit has it
// (`kit_dsp::Arms`); under it, choosing for itself, it is run at twice.
const PLAIN_ENOUGH: f32 = 80_000.0;

const fn gain(
    id: u32,
    key: &'static str,
    title: &'static str,
    group: &'static str,
    at: f64,
) -> Param {
    range(id, key, title, group, (-16.0, 16.0, at), "dB")
        .step(0.1)
        .decimals(1)
        .short("Gain")
        .about("How far the band lifts or cuts. The less it is turned the broader it is")
}

const fn hz(
    id: u32,
    key: &'static str,
    title: &'static str,
    group: &'static str,
    band: usize,
    at: usize,
) -> Param {
    list(id, key, title, group, &PITCHES[band], at)
        .short("Frequency")
        .about("Which of its four pitches the band is at. The higher ones are narrower")
}

pub struct PartyLine {
    rate: f32,
    rendering: bool,
    // As those settings stood when the plugin was last started: whether
    // the filters for playing are the soonest there are, and whether
    // what a render at Best gets is what is played.
    soon: bool,
    played: bool,
    strips: [Oversampled<Strip>; 2],
    needs: [Need; 2],
    // The sound as it came, waiting as long as the oversampler is late.
    waiting: [Delay; 2],
    // How hard it was pushed, for as long as that takes to come out.
    pushes: Delay,
    matcher: Match,
    levels: LevelPair,
    pad: Smooth,
    mic: Smooth,
    mix: Smooth,
    // Each band as it now stands: its gain, and which pitch. None until
    // it has been told.
    hands: [Option<(f32, usize)>; BANDS],
    // The meters that fall back: both amplifiers, three coils, a core.
    held: [f32; 6],
}

impl PartyLine {
    // Moves band `n` on by a sample toward where it is set, and says
    // whether it moved. A change of pitch goes by way of no gain at all,
    // where the band is not there and nothing is heard of the switch.
    fn turn(&mut self, n: usize, want: (f32, usize)) -> bool {
        let Some((gain, at)) = self.hands[n] else {
            self.hands[n] = Some(want);
            return true;
        };
        if (gain, at) == want {
            return false;
        }
        let at = if gain == 0.0 { want.1 } else { at };
        let to = if at == want.1 { want.0 } else { 0.0 };
        let most = TURNS * 1000.0 / self.rate;
        self.hands[n] = Some((gain + (to - gain).clamp(-most, most), at));
        true
    }
}

impl Plugin for PartyLine {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Eq;
    const INFO: &'static Info = &Info {
        name: "Party Line",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A console's input module, its three bands on one line",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.party-line",
        vst3_processor: [0x0C1A_9BD1, 0x1AC2_D651, 0x8FCE_B7B3, 0xADE2_0940],
        vst3_controller: [0x2125_4BA9, 0xEC10_47E1, 0x96CD_AC49, 0x55CC_917B],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (860, 640),
        min_size: (645, 480),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        kit::input_level(0)
            .about("The module's gain: how hard both its amplifiers are driven. Not the transformer, which comes before it"),
        list(1, "source", "Side", "Input", &["Line", "Mic"], 0)
            .about("Which way in: straight to the first amplifier, or through the transformer the mic side has"),
        toggle(2, "pad", "Pad", "Input", false)
            .about("Takes 20 dB off before anything else. Turned back up by Gain, only the transformer is eased"),
        gain(3, "low_gain", "Low gain", "Low", 4.0),
        hz(4, "low_hz", "Low frequency", "Low", 0, 1),
        gain(5, "mid_gain", "Middle gain", "Middle", -3.0),
        hz(6, "mid_hz", "Middle frequency", "Middle", 1, 0),
        gain(7, "top_gain", "Top gain", "Top", 5.0),
        hz(8, "top_hz", "Top frequency", "Top", 2, 1),
        kit::coil_drive(9).starts_at(30.0),
        kit::coil_size(10).starts_at(200.0),
        kit::coil_iron(11).starts_at(10.0),
        kit::iron_drive(12).starts_at(35.0),
        kit::iron_size(13).starts_at(90.0),
        kit::iron_material(14).starts_at(15.0),
        kit::iron_source(15).starts_at(15.0),
        kit::iron_grip(16),
        kit::iron_top(17).starts_at(10.0),
        kit::iron_ring(18),
        kit::mix(19),
        kit::output_level(20),
        // Ids 21 to 28 are the meters', and 36.
        kit::bypass(29),
        kit::level_match(30),
        kit::oversampling(31),
        kit::render_quality(32),
        kit::level_link(33),
        kit::filters(34),
        kit::play_best(35),
    ];

    const METERS: &'static [Param] = &[
        meter(21, "level", "Out"),
        meter(22, "input", "In"),
        meter(23, "amp_in", "First amplifier").fraction(),
        meter(24, "amp_out", "Last amplifier").fraction(),
        meter(25, "full_low", "Low coil").fraction(),
        meter(26, "full_mid", "Middle coil").fraction(),
        meter(27, "full_top", "Top coil").fraction(),
        meter(28, "fill", "Transformer").fraction(),
        meter(36, "core", "Coils").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/strip.js",
            "text/javascript",
            include_str!("../ui/strip.js"),
        ),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            rendering: false,
            soon: false,
            played: false,
            strips: std::array::from_fn(|_| Oversampled::new(rate, false, Strip::new(rate))),
            needs: [Need::new(rate); 2],
            waiting: std::array::from_fn(|_| Delay::new(1)),
            pushes: Delay::new(1),
            matcher: Match::new(rate),
            levels: LevelPair::new(EASE_MS, rate, 0),
            pad: Smooth::new(1.0, EASE_MS, rate),
            mic: Smooth::new(0.0, EASE_MS, rate),
            mix: Smooth::new(1.0, EASE_MS, rate),
            hands: [None; BANDS],
            held: [0.0; 6],
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5;
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let on = |i: usize| (Self::PARAMS[i].plain(settings[i]) > 0.5) as u32;
        2 * on(PLAYED) + on(FILTERS)
    }

    // The oversampler is late by the same at every rate.
    fn latency(&self) -> u32 {
        self.strips[0].delay() as u32
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.strips = std::array::from_fn(|_| {
            Oversampled::new(
                rate,
                Filters::of(self.rendering || self.played, self.soon),
                Strip::new(rate),
            )
        });
        self.needs = [Need::new(rate); 2];
        let late = self.strips[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.matcher = Match::new(rate);
        // Input is put on inside the oversampler, once the sound is up
        // at its rate, so it is only as late as the way back down.
        let down = self.strips[0].delay_of_made();
        self.levels = LevelPair::new(EASE_MS, rate, down);
        self.pushes = Delay::new(down + 1);
        self.pad = Smooth::new(1.0, EASE_MS, rate);
        self.mic = Smooth::new(0.0, EASE_MS, rate);
        self.mix = Smooth::new(at(MIX) / 100.0, EASE_MS, rate);
        self.hands = [None; BANDS];
        self.held = [0.0; 6];
    }

    fn reset(&mut self) {
        self.levels.reset();
        self.needs.iter_mut().for_each(Need::reset);
        self.strips.iter_mut().for_each(|s| s.reset(Strip::reset));
        self.waiting.iter_mut().for_each(Delay::reset);
        self.pushes.reset();
        self.held = [0.0; 6];
    }

    fn process(&mut self, block: &mut Block) {
        let gain_in = block.value(GAIN_IN);
        let mic = block.choice(SOURCE) as f32;
        let pad = match block.on(PAD) {
            true => db_to_gain(values::PAD.is as f32),
            false => 1.0,
        };
        let mix = block.value(MIX) / 100.0;
        let output = block.value(OUTPUT);
        let matching = block.choice(MATCH) == 1;
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played);
        let coil = CoilShape {
            drive: block.value(DRIVE) / 100.0,
            size: block.value(SIZE),
            iron: block.value(IRON) / 100.0,
        };
        let iron = IronShape {
            drive: block.value(IRON_DRIVE) / 100.0,
            size: block.value(IRON_SIZE),
            iron: block.value(IRON_MATERIAL) / 100.0,
            source: block.value(IRON_SOURCE) / 100.0,
            grip: block.value(IRON_GRIP) / 100.0,
            top: block.value(IRON_TOP) / 100.0,
            ring: block.value(IRON_RING) / 100.0,
        };
        for strip in &mut self.strips {
            strip.each(|s| s.wind(iron, &coil));
        }
        let wants: [(f32, usize); BANDS] = std::array::from_fn(|n| {
            let at = BAND + n * 2;
            (block.value(at), block.choice(at + HZ))
        });
        let least = (self.rate < PLAIN_ENOUGH) as usize;
        let late = self.strips[0].delay();
        let down = self.strips[0].delay_of_made() as f32;

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut most = [0.0f32; 6];
        let sides = block.outputs().min(2);
        for i in 0..block.frames() {
            for (n, want) in wants.into_iter().enumerate() {
                if !self.turn(n, want) {
                    continue;
                }
                let arm = self.hands[n].and_then(|(gain, at)| values::arm(n, at, gain as f64));
                for strip in &mut self.strips {
                    strip.each(|s| s.turn(n, arm));
                }
            }
            let (gain_in, output) = self.levels.next(gain_in, output);
            let (mic, pad) = (self.mic.next(mic), self.pad.next(pad));
            let mix = self.mix.next(mix);
            self.pushes.write(gain_in * pad);
            let pushed = self.pushes.read(down + 1.0);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate().take(sides) {
                let x = block.input(ch).get(i).copied().unwrap_or(0.0);
                let strip = &mut self.strips[ch];
                strip.each(|s| s.lets_in(mic, pad, gain_in));
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => self.needs[ch].next(x, strip.inner().reach()).max(least),
                };
                let bent = strip.next(x, 0.0, rate, |s, x, _| s.next(x));
                let now = strip.inner();
                let [first, last] = now.amps();
                let reads = [
                    first,
                    last,
                    now.coil(0),
                    now.coil(1),
                    now.coil(2),
                    now.core(),
                ];
                for (most, now) in most.iter_mut().zip(reads) {
                    *most = most.max(now);
                }
                // What it is mixed with is the sound pushed in as hard,
                // and waits as long as this is late.
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late as f32 + 1.0);
                *out = dry * pushed + (bent - dry * pushed) * mix;
                came += self.matcher.came(ch, dry);
                made += self.matcher.made(ch, *out);
            }
            let gain = self.matcher.next(came, made, matching) * output;
            for (ch, out) in outs.iter().enumerate().take(sides) {
                block.output(ch)[i] = out * gain;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        let falls = (-(block.frames() as f32) / (FALLS * self.rate)).exp();
        for (kept, now) in self.held.iter_mut().zip(most) {
            *kept = now.max(*kept * falls);
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        for (n, held) in self.held.iter().enumerate() {
            block.meter(AMP_IN + n, held.min(1.0) as f64);
        }
        let coils = &self.held[FULL - AMP_IN..][..BANDS];
        block.meter(CORE, coils.iter().copied().fold(0.0, f32::max) as f64);
    }
}

kit_vst3::export!(PartyLine);
kit_clap::export!(PartyLine);
