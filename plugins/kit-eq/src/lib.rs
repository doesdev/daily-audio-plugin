//! Kit EQ: the kit's equaliser, alone. Every plugin of this line that
//! shapes tone by bands does it with `kit_dsp::Eq`; this is that
//! equaliser with nothing in front of it and nothing after, so it can
//! be had on its own, and free. Twenty-four bands, as filters with no
//! latency or in linear phase, and a sidechain for a band to listen to.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{
    Asset, Block, EQ_AHEAD_MS, EQ_ANALOG, EQ_BAND_SETTINGS, EQ_BANDS, EQ_EAR, EQ_FOLLOWS, EQ_MORE,
    EQ_MOVED_DB, EQ_ON, EQ_SHAPE, EQ_SLOPE, EqSet, Info, Param, Plugin, Role, eq_mixed_ms,
    eq_moves, eq_ms, eq_render_ms, joined, meter,
};
use kit_dsp::{
    Eq, EqBand, EqCurve, EqMakeUp, EqResolution, EqShape, EqStands, MAKE_UP_OCTAVES, Match,
    MidSide, Smooth, Twice, decode, encode, eq_gentle, eq_lean, eq_slope,
};

// Indexes into PARAMS, for `Block`.
pub const OUTPUT: usize = 0;
pub const BYPASS: usize = 1;
pub const MATCH: usize = 2;
pub const PHASE: usize = 3;
pub const LENGTH: usize = 4;
/// What a render to a file gets.
pub const RENDER: usize = 5;
// Under this rate a render at Best runs the bands at twice the rate.
const TWICE_UNDER: f32 = 50_000.0;
pub const AHEAD: usize = 6;
pub const LISTEN: usize = 7;
pub const BALANCE: usize = 8;
/// The first setting of the first band: each band is
/// `EQ_BAND_SETTINGS` from there.
pub const BANDS: usize = OWN.len();
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
/// How loud the middle and the sides came in, and go out.
pub const MID_IN: usize = 2;
pub const SIDE_IN: usize = 3;
pub const MID: usize = 4;
pub const SIDE: usize = 5;
/// The first of the meters of how far each band has moved.
pub const MOVED: usize = 6;

// How fast a moved output level is followed, in ms.
const EASE_MS: f32 = 20.0;
// The most a sample can come out at: 18 dB over full scale. Bands
// can be stacked to lift by hundreds of dB, which is a mistake when
// it happens and should not be a blown speaker; nothing short of
// that is touched.
const CEILING: f32 = 8.0;

// The ids are fixed for good. A new setting takes the next id and
// goes wherever it reads best; none is ever reused.
const OWN: [Param; 9] = [
    kit::output_level(0),
    kit::bypass(1),
    kit::level_match(2),
    kit::eq_phase(3),
    kit::eq_length(4),
    // Id 5 was how many following bands were linear, lowest first:
    // each band says for itself now, and the id is not used again.
    kit::eq_render(9),
    kit::eq_ahead(6),
    kit::listen_sides(7),
    kit::balance(8),
];
const EQ_SETTINGS: usize = EQ_BANDS * EQ_BAND_SETTINGS;
// The bands have ids from 100, twenty a band.
const fn every_band() -> [Param; EQ_SETTINGS] {
    let mut rows: [Param; EQ_SETTINGS] = kit::eq_bands(EqSet::Main, 100);
    let mut slope = EQ_SLOPE;
    while slope < EQ_SETTINGS {
        rows[slope] = rows[slope].about("How steeply a cut falls or a shelf or a tilt turns, in dB an octave. A shelf or a tilt is held to 12 unless Steep shelves is on");
        slope += EQ_BAND_SETTINGS;
    }
    rows
}
static WITH_BANDS: [Param; 9 + EQ_SETTINGS] = joined(OWN, every_band());
// Whether each band is linear as it follows the level: ids from 800.
static WITH_LINEARS: [Param; 9 + EQ_SETTINGS + EQ_BANDS] =
    joined(WITH_BANDS, kit::eq_linears::<EQ_BANDS>(EqSet::Main, 800));
// And last, what playing gets, so nothing that shipped before it moves.
// Ids 10 to 15 are the meters'.
static WITH_PLAYED: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1] =
    joined(WITH_LINEARS, [kit::play_best(16)]);
// What came later still goes after it: a wall, a straight line and a
// shelf's width for each band, ids from 840, and the gain worked out from
// them all.
const MORES: usize = EQ_BANDS * EQ_MORE;
static WITH_MORE: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES] =
    joined(WITH_PLAYED, kit::eq_mores::<MORES>(EqSet::Main, 840));
static WITH_AUTO: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1] =
    joined(WITH_MORE, [kit::auto_gain(17)]);
// And whether each band goes by what stands out in it.
static WITH_STANDS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + EQ_BANDS] =
    joined(WITH_AUTO, kit::eq_stands::<EQ_BANDS>(EqSet::Main, 920));
// And how far round that each turns with it.
static WITH_SPREADS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 2 * EQ_BANDS] =
    joined(WITH_STANDS, kit::eq_spreads::<EQ_BANDS>(EqSet::Main, 944));
// And whether what is higher in it is reached sooner.
static WITH_LEANS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 3 * EQ_BANDS] =
    joined(WITH_SPREADS, kit::eq_leans::<EQ_BANDS>(EqSet::Main, 968));
// And whether it is what stands out in the sidechain.
static WITH_KEYS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 4 * EQ_BANDS] =
    joined(WITH_LEANS, kit::eq_stand_keys::<EQ_BANDS>(EqSet::Main, 992));
// And whether a bell is flat on top.
static WITH_FLATS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 5 * EQ_BANDS] =
    joined(WITH_KEYS, kit::eq_flats::<EQ_BANDS>(EqSet::Main, 1016));
// And how finely what stands out is found.
static WITH_FINENESS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 5 * EQ_BANDS + 1] =
    joined(WITH_FLATS, [kit::eq_resolution(1040)]);
// And whether a bell narrows with its gain.
static WITH_NARROWS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 6 * EQ_BANDS + 1] =
    joined(
        WITH_FINENESS,
        kit::eq_narrows::<EQ_BANDS>(EqSet::Main, 1041),
    );
// And whether shelves and tilts are as steep as their slopes say.
static WITH_STEEP: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 6 * EQ_BANDS + 2] =
    joined(WITH_NARROWS, [kit::eq_steep(1065)]);
// And whose circuit each shelf is one of.
static WITH_CURVES: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 7 * EQ_BANDS + 2] =
    joined(WITH_STEEP, kit::eq_curves::<EQ_BANDS>(EqSet::Main, 1066));
// And how much gentler than 6 dB an octave each band is.
static WITH_GENTLE: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 8 * EQ_BANDS + 2] =
    joined(WITH_CURVES, kit::eq_gentles::<EQ_BANDS>(EqSet::Main, 1090));
// And from which pitch up bands are linear in linear phase.
static WITH_FROM: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 8 * EQ_BANDS + 3] =
    joined(WITH_GENTLE, [kit::eq_linear_from(1114)]);
// And whether each band's threshold goes on finding itself.
static WITH_FINDS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 9 * EQ_BANDS + 3] =
    joined(WITH_FROM, kit::eq_finds::<EQ_BANDS>(EqSet::Main, 1115));
// And the longest of linear phase's lengths.
static WITH_LONGEST: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 9 * EQ_BANDS + 4] =
    joined(WITH_FINDS, [kit::eq_longest(1139)]);
// And which other unit's curve each band has.
static WITH_UNITS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 10 * EQ_BANDS + 4] =
    joined(WITH_LONGEST, kit::eq_units::<EQ_BANDS>(EqSet::Main, 1140));
// And how long linear phase is in a render at Best.
static WITH_RENDER: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 10 * EQ_BANDS + 5] =
    joined(WITH_UNITS, [kit::eq_render_length(1164)]);
// And how short a mixed phase is.
static WITH_MIXED: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 10 * EQ_BANDS + 6] =
    joined(WITH_RENDER, [kit::eq_mixed_length(1165)]);
// And how much of every band's gain there is.
static WITH_SCALE: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 10 * EQ_BANDS + 7] =
    joined(WITH_MIXED, [kit::eq_scale(1166)]);
// And which side what goes out leans to, and which way up it is.
static WITH_SIDES: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 10 * EQ_BANDS + 9] =
    joined(WITH_SCALE, [kit::pan(1167), kit::polarity(1168)]);
// And where each band that follows the level listens.
const EARS: usize = EQ_BANDS * EQ_EAR;
static WITH_EARS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 10 * EQ_BANDS + 9 + EARS] =
    joined(WITH_SIDES, kit::eq_ears::<EARS>(EqSet::Main, 1169));
// And how much each goes by hits.
static WITH_HITS: [Param; 9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 11 * EQ_BANDS + 9 + EARS] =
    joined(WITH_EARS, kit::eq_hits::<EQ_BANDS>(EqSet::Main, 1289));
// And the sound Auto gain goes by.
static WITH_HEARD: [Param;
    9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 11 * EQ_BANDS + 9 + EARS + kit::HEARD] =
    joined(WITH_HITS, kit::auto_gain_heard(1313));
// And which further unit's curve each band has.
static ALL: [Param;
    9 + EQ_SETTINGS + EQ_BANDS + 1 + MORES + 1 + 12 * EQ_BANDS + 9 + EARS + kit::HEARD] = joined(
    WITH_HEARD,
    kit::eq_furthers::<EQ_BANDS>(EqSet::Main, FURTHER_ID),
);
const FURTHER_ID: u32 = 1313 + kit::HEARD as u32;
/// The first of those: one a band, after every band's settings.
pub const LINEAR: usize = BANDS + EQ_SETTINGS;
/// When playing: Light, or As rendered, a render at Best played.
pub const PLAYED: usize = LINEAR + EQ_BANDS;
/// The first band's wall, straight line and shelf width, and then the
/// next band's.
pub const MORE: usize = PLAYED + 1;
/// Whether what the bands add to how loud it is is taken back.
pub const AUTO_GAIN: usize = MORE + MORES;
/// Whether the first band goes by what stands out in it, and then the
/// next.
pub const STANDS: usize = AUTO_GAIN + 1;
/// How far either side of that the first band turns with it, in octaves,
/// and then the next.
pub const SPREAD: usize = STANDS + EQ_BANDS;
/// Whether the first band's threshold leans with pitch, and then the
/// next's.
pub const LEAN: usize = SPREAD + EQ_BANDS;
/// Whether the first band goes by what stands out in the sidechain, and
/// then the next.
pub const STANDS_KEY: usize = LEAN + EQ_BANDS;
/// Whether the first band, where it is a bell, is flat on top, and then
/// the next.
pub const FLAT: usize = STANDS_KEY + EQ_BANDS;
/// How finely the bands that go by what stands out take the sound apart.
pub const RESOLUTION: usize = FLAT + EQ_BANDS;
/// Whether the first band, where it is a bell, narrows with its gain, and
/// then the next.
pub const NARROWS: usize = RESOLUTION + 1;
/// Whether shelves and tilts are as steep as their slopes say past 12 dB
/// an octave.
pub const STEEP: usize = NARROWS + EQ_BANDS;
/// Which circuit the first band is one of, where it is a shelf, and then
/// the next.
pub const CURVE: usize = STEEP + 1;
/// How much gentler than 6 dB an octave the first band is, and then the
/// next.
pub const GENTLE: usize = CURVE + EQ_BANDS;
/// From which pitch up bands are linear in linear phase.
pub const LINEAR_FROM: usize = GENTLE + EQ_BANDS;
/// Whether the first band's threshold goes on finding itself, and then the
/// next's.
pub const FINDS: usize = LINEAR_FROM + 1;
/// Whether linear phase is as long as can be, whatever its length says.
pub const LONGEST: usize = FINDS + EQ_BANDS;
/// Which other unit's curve the first band has in place of that one's, and
/// then the next.
pub const UNIT: usize = LONGEST + 1;
/// How long linear phase is in a render at Best, where that is longer.
pub const RENDER_LENGTH: usize = UNIT + EQ_BANDS;
/// How late a mixed phase is, where that is less than linear phase can be.
pub const MIXED_LENGTH: usize = RENDER_LENGTH + 1;
/// How much of every band's gain there is, in percent.
pub const SCALE: usize = MIXED_LENGTH + 1;
/// Which side what goes out leans to.
pub const PAN: usize = SCALE + 1;
/// Whether what goes out is upside down.
pub const INVERT: usize = PAN + 1;
/// The first band's five settings for where it listens, and then the next
/// band's.
pub const EAR: usize = INVERT + 1;
/// How much the first band goes by hits, and then the next.
pub const SUDDEN: usize = EAR + EARS;
/// How much there is in each octave of the sound Auto gain goes by, and then
/// how much of each is in the middle.
pub const HEARD: usize = SUDDEN + EQ_BANDS;
/// Which further unit's curve the first band has in place of what the two
/// lists before say, and then the next.
pub const FURTHER: usize = HEARD + kit::HEARD;
// Ids 10 to 15 are the levels'; the bands' meters are from 700.
static METERS: [Param; 6 + EQ_BANDS] = joined(
    [
        meter(10, "level", "Out"),
        meter(11, "input", "In"),
        meter(12, "mid_in", "Middle in"),
        meter(13, "side_in", "Sides in"),
        meter(14, "mid", "Middle"),
        meter(15, "side", "Sides"),
    ],
    eq_moves::<EQ_BANDS>(EqSet::Main, 700),
);

// How the equaliser runs, which is what it is late by: as filters,
// with an analog one's phase, or in linear phase at a length, for every band
// or only those from a pitch up, with so many
// long filters for
// bands that follow the level. And whether any goes by what stands out,
// which is done after it and is late by as much again as it takes. As
// filters, or with an analog one's phase, it is late by how far ahead a band
// that follows the level hears, while there is one, and in linear phase it is
// late enough already.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Run {
    ms: u32,
    analog: bool,
    mixed: bool,
    slots: usize,
    ahead: usize,
    stands: Option<EqResolution>,
}

impl Run {
    // `every` is a render at Best, or that played: long filters for each
    // band that follows the level, whatever the band says of itself, and
    // the length a render asks for where that is longer.
    fn read(at: impl Fn(usize) -> f32, every: bool) -> Self {
        let which = |i: usize| at(i).round().max(0.0) as usize;
        let mixed = linear_from(&at).is_some();
        let set = eq_ms(which(PHASE), which(LENGTH), at(LONGEST) > 0.5);
        let set = eq_mixed_ms(set, mixed, which(MIXED_LENGTH));
        let ms = match every {
            true => eq_render_ms(set, which(RENDER_LENGTH)),
            false => set,
        };
        let follows = |n: usize| {
            let first = BANDS + n * EQ_BAND_SETTINGS;
            // A bell, a shelf or a tilt: the shapes that have a gain.
            let can = matches!(which(first + EQ_SHAPE), 0..=2 | 7);
            let follows = at(first + EQ_ON) > 0.5 && at(first + EQ_FOLLOWS) > 0.5;
            can && follows
        };
        let stands = |n: usize| at(STANDS + n) > 0.5;
        // One that goes by what stands out hears for itself, after the rest.
        let hears = |n: usize| follows(n) && !stands(n);
        // And it has no use for a long filter.
        let wants = |n: &usize| hears(*n) && (every || at(LINEAR + n) > 0.5);
        Self {
            ms,
            analog: which(PHASE) == EQ_ANALOG,
            mixed: ms > 0 && mixed,
            slots: match ms {
                0 => 0,
                _ => (0..EQ_BANDS).filter(wants).count(),
            },
            ahead: match (0..EQ_BANDS).any(hears) {
                true => which(AHEAD),
                false => 0,
            },
            stands: (0..EQ_BANDS)
                .any(|n| follows(n) && stands(n))
                .then(|| EqResolution::of(which(RESOLUTION))),
        }
    }

    // `from` is the pitch bands are linear from, where not every one is, and
    // `times` how many times the rate of the sound the bands are run at.
    fn make(self, rate: f32, times: usize, from: Option<f32>) -> Eq {
        // Whole samples of the sound, so that is what it is late by.
        let ahead = (ahead_ms(self.ahead) * 0.001 * rate).round() as usize * times;
        let rate = rate * times as f32;
        if let (true, Some(hz)) = (self.mixed, from) {
            return Eq::mixed(rate, self.ms, hz, self.slots).hearing_ahead(ahead);
        }
        match (self.ms, self.slots) {
            (0, _) if self.analog => Eq::analog(rate).hearing_ahead(ahead),
            (0, _) => Eq::new(rate).hearing_ahead(ahead),
            (ms, 0) => Eq::linear(rate, ms).hearing_ahead(ahead),
            (ms, slots) => Eq::linear_dynamic(rate, ms, slots).hearing_ahead(ahead),
        }
    }
}

// Whose circuit band `n` is.
fn curve(at: impl Fn(usize) -> f32, n: usize) -> EqCurve {
    EqCurve::chosen(at(CURVE + n), at(UNIT + n), at(FURTHER + n))
}

// How steep band `n` is where it is to be steeper than a shelf was, in dB
// an octave. One of a circuit's says its own.
fn steepness(at: impl Fn(usize) -> f32, n: usize) -> Option<u32> {
    let shape = match at(BANDS + n * EQ_BAND_SETTINGS + EQ_SHAPE).round() as i32 {
        1 => EqShape::LowShelf,
        2 => EqShape::HighShelf,
        _ => EqShape::Tilt,
    };
    if curve(&at, n).has(shape) {
        return None;
    }
    let slope = eq_slope(at(BANDS + n * EQ_BAND_SETTINGS + EQ_SLOPE));
    (at(STEEP) > 0.5 && slope > 12).then_some(slope)
}

// From which pitch up bands are linear, or `None` for every one.
fn linear_from(at: impl Fn(usize) -> f32) -> Option<f32> {
    kit::eq_linear_from_hz(at(LINEAR_FROM).round().max(0.0) as usize)
}

// How far ahead a band that follows the level hears, in ms, by which it is.
fn ahead_ms(which: usize) -> f32 {
    EQ_AHEAD_MS[which.min(EQ_AHEAD_MS.len() - 1)]
}

// The bands, each in its own terms as `at` gives them.
// `every` is a render at Best, or that played, where each that follows
// the level is linear whatever it says of itself.
fn bands(at: impl Fn(usize) -> f32, every: bool) -> [EqBand; EQ_BANDS] {
    let ahead = ahead_ms(at(AHEAD).round().max(0.0) as usize);
    let scale = at(SCALE) / 100.0;
    let mut bands = std::array::from_fn(|n| {
        let more = |k: usize| at(MORE + n * EQ_MORE + k);
        let first = BANDS + n * EQ_BAND_SETTINGS;
        let flat = at(FLAT + n) > 0.5;
        let mut band = EqBand::read(&at, first, ahead)
            .ears(&at, EAR + n * EQ_EAR)
            .scaled(scale)
            .with(more(0) > 0.5, more(1) > 0.5, more(2))
            .steep(steepness(&at, n))
            .gentle(eq_gentle(at(GENTLE + n)))
            .flat_at(flat.then(|| eq_slope(at(first + EQ_SLOPE))))
            // An old unit's says for itself what its gain does to its width.
            .narrowing(at(NARROWS + n) > 0.5 && !curve(&at, n).has(EqShape::Bell))
            .curved(curve(&at, n), more(2));
        if let Some(dynamic) = &mut band.dynamic {
            dynamic.linear = every || at(LINEAR + n) > 0.5;
            dynamic.stands = at(STANDS + n) > 0.5;
            dynamic.spread = at(SPREAD + n);
            dynamic.lean = at(LEAN + n) > 0.5;
            dynamic.finds = at(FINDS + n) > 0.5;
            dynamic.sudden = at(SUDDEN + n) / 100.0;
            if dynamic.stands {
                dynamic.keyed = at(STANDS_KEY + n) > 0.5;
            }
        }
        band
    });
    eq_lean(&mut bands);
    bands
}

pub struct KitEq {
    rate: f32,
    eq: Eq,
    // The bands that go by what stands out, after the rest, while there
    // are any.
    stands: Option<Box<EqStands>>,
    // The sidechain, kept for as long as the bands before those are late,
    // so that they hear it with the sound it came with.
    keys: Vec<(f32, f32)>,
    key_at: usize,
    // How it runs and its bands as they stood when the plugin was
    // last started: it is late by that until it is started again,
    // and its bands are there from the first sample.
    // Every setting, in its own terms, as it stood then.
    settled: Vec<f32>,
    // Whether the host is rendering to a file.
    rendering: bool,
    // At Best as filters, in a render or played: the way to twice the
    // rate and back.
    twice: Option<Twice>,
    matcher: Match,
    output: Smooth,
    // What each side is times at the very end: which it leans to, and which
    // way up it is.
    sides: [Smooth; 2],
    // What the bands add to how loud it is, worked out from them, and the
    // gain that takes it back as it is eased to.
    make_up: EqMakeUp,
    // How far what stands out is left as it is, for what came in to be
    // heard.
    as_it_is: Smooth,
    auto: Smooth,
    // The kit's balance and solo of the two halves, after the bands.
    halves: MidSide,
    // How loud what came in was, kept for as long as the equaliser
    // is late, so that Match sets like against like.
    came: Vec<f32>,
    at: usize,
}

// The sound Auto gain goes by, as `EqMakeUp::goes_by` is told it.
fn heard(at: impl Fn(usize) -> f32) -> ([f32; MAKE_UP_OCTAVES], [f32; MAKE_UP_OCTAVES]) {
    (
        std::array::from_fn(|k| at(HEARD + k)),
        std::array::from_fn(|k| at(HEARD + kit::HEARD_OCTAVES + k) / 100.0),
    )
}

impl Plugin for KitEq {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Eq;
    const INFO: &'static Info = &Info {
        name: "Kit EQ",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The kit's equaliser, alone",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-eq",
        vst3_processor: [0x2029_F26A, 0xD3CD_667D, 0x3523_7F26, 0xE54A_5D49],
        vst3_controller: [0x1941_9E3D, 0xF905_04A2, 0x6D0B_A7B2, 0x09F9_A88D],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (960, 720),
        min_size: (720, 540),
    };

    const PARAMS: &'static [Param] = &ALL;
    const METERS: &'static [Param] = &METERS;
    // A band that follows the level can listen here instead.
    const KEY_IN: u32 = 2;

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/presets.js",
            "text/javascript",
            include_str!("../ui/presets.js"),
        ),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            eq: Eq::new(rate),
            stands: None,
            keys: Vec::new(),
            key_at: 0,
            settled: Self::PARAMS.iter().map(|p| p.default as f32).collect(),
            rendering: false,
            twice: None,
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            sides: std::array::from_fn(|_| Smooth::new(1.0, EASE_MS, rate)),
            make_up: EqMakeUp::default(),
            as_it_is: Smooth::new(0.0, EASE_MS, rate),
            auto: Smooth::new(1.0, EASE_MS, rate),
            halves: MidSide::new(rate),
            came: vec![0.0; 1],
            at: 0,
        }
    }

    fn latency(&self) -> u32 {
        let stands = self.stands.as_ref().map_or(0, |stands| stands.latency());
        // At twice the rate its samples are half as long.
        let bands = match self.twice {
            Some(twice) => self.eq.latency() / 2 + twice.delay(),
            None => self.eq.latency(),
        };
        (bands + stands) as u32
    }

    fn settle(&mut self, settings: &[f64]) {
        let plain = |(p, norm): (&Param, &f64)| p.plain(*norm) as f32;
        self.settled = Self::PARAMS.iter().zip(settings).map(plain).collect();
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    // Differs whenever the equaliser would have to be made again:
    // for another length, or another count of long filters, or to hear
    // another way ahead, or where bands first go by what stands out or the last of them stops, or
    // they do so at another resolution.
    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        let played = at(PLAYED) > 0.5;
        let run = Run::read(at, played);
        let stands = run.stands.map_or(0, |each| each as u32 + 1);
        // Which pitch is chosen can change as it plays; whether one is, not.
        let ways = (run.ms * 2 + run.analog as u32) * 2 + run.mixed as u32;
        let how = ways * 32 + run.slots as u32;
        ((how * 2 + played as u32) * 4 + stands) * 4 + run.ahead as u32
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        let at = |i: usize| self.settled[i];
        // A render at Best has long filters for every band that
        // follows the level, and so has playing As rendered. It is
        // made here, off the audio thread: the host starts the plugin
        // again for either.
        let every = kit::takes_best(at(RENDER) as usize, self.rendering, at(PLAYED) as usize);
        let run = Run::read(at, every);
        // And as filters, at 44.1 and 48 kHz, it runs the bands at
        // twice the rate, where their curves are the ones drawn to
        // 19 kHz and more. In linear phase and with an analog one's they
        // are that already.
        let filters = run.ms == 0 && !run.analog;
        self.twice = (every && filters && rate < TWICE_UNDER).then(|| Twice::new(true));
        let times = 1 + self.twice.is_some() as usize;
        self.eq = run.make(rate, times, linear_from(at));
        self.stands = run
            .stands
            .map(|each| Box::new(EqStands::at(self.rate, each)));
        for (n, band) in bands(at, every).iter().enumerate() {
            self.eq.set(n, band);
            self.make_up.set(n, band);
            if let Some(stands) = &mut self.stands {
                stands.set(n, band);
            }
        }
        self.eq.settle();
        if let Some(stands) = &mut self.stands {
            stands.settle();
        }
        let (more, middle) = heard(at);
        self.make_up.goes_by(more, middle);
        // There from the first sample, as the bands are.
        let auto = match self.settled[AUTO_GAIN] > 0.5 {
            true => db_to_gain(self.make_up.db()),
            false => 1.0,
        };
        self.auto = Smooth::new(auto, EASE_MS, self.rate);
        let sides = kit::sides_out(self.settled[PAN], self.settled[INVERT] > 0.5);
        self.sides = sides.map(|by| Smooth::new(by, EASE_MS, self.rate));
        let rate = self.rate;
        self.matcher = Match::new(rate);
        self.as_it_is = Smooth::new(0.0, EASE_MS, rate);
        self.halves = MidSide::new(rate);
        self.output = Smooth::new(
            db_to_gain(Self::PARAMS[OUTPUT].default as f32),
            EASE_MS,
            rate,
        );
        let before = self.latency() as usize - self.stands.as_ref().map_or(0, |s| s.latency());
        self.keys = vec![(0.0, 0.0); before];
        self.key_at = 0;
        self.came = vec![0.0; self.latency() as usize + 1];
        self.at = 0;
    }

    fn reset(&mut self) {
        self.eq.reset();
        if let Some(stands) = &mut self.stands {
            stands.reset();
        }
        self.matcher.reset();
        self.halves.reset();
        self.keys.fill((0.0, 0.0));
        self.came.fill(0.0);
    }

    fn process(&mut self, block: &mut Block) {
        // Set once a block: a band that has not moved costs a
        // comparison.
        let played = self.settled[PLAYED] as usize;
        let every = kit::takes_best(block.choice(RENDER), self.rendering, played);
        for (n, band) in bands(|i| block.value(i), every).iter().enumerate() {
            self.eq.set(n, band);
            self.make_up.set(n, band);
            if let Some(stands) = &mut self.stands {
                stands.set(n, band);
            }
        }
        if let Some(hz) = linear_from(|i| block.value(i)) {
            self.eq.linear_from(hz);
        }
        let (more, middle) = heard(|i| block.value(i));
        self.make_up.goes_by(more, middle);
        // One band alone, while the editor asks for it. Match stands
        // aside meanwhile: a narrow window is far quieter than what
        // came in, and matched to it would be turned up to no purpose.
        let alone = block.hearing(EqSet::Main);
        // What one that goes by what stands out changes is done after the
        // rest, which are then all left to play.
        let change = block.hearing_change();
        let after = |n: &usize| self.stands.is_some() && block.value(STANDS + n) > 0.5;
        let taken = alone.filter(after).filter(|_| change);
        if let Some(stands) = &mut self.stands {
            stands.hear_change(taken);
        }
        // What a band goes by, and what came in, are heard as they are:
        // what stands out in them is left too.
        let ear = block.hearing_ear();
        let asked = alone.is_some() && (ear || block.hearing_in());
        let asked = if asked { 1.0 } else { 0.0 };
        match (block.hearing_in(), ear) {
            (true, _) => self.eq.hear_in(alone),
            (_, true) => self.eq.hear_ear(alone),
            _ if taken.is_some() => self.eq.hear_how(None, false),
            _ => self.eq.hear_how(alone, change),
        }
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1 && alone.is_none();
        let auto = match block.choice(AUTO_GAIN) == 1 && alone.is_none() {
            true => db_to_gain(self.make_up.db()),
            false => 1.0,
        };

        let only = kit::listened(block.choice(LISTEN));
        let sides = kit::sides_out(block.value(PAN), block.choice(INVERT) == 1);
        let sides = [sides[0] * only[0], sides[1] * only[1]];
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        let mut most = [0.0f32; 4];
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let at = |ch: usize| block.input(ch).get(i).copied().unwrap_or(0.0);
            let key = |ch: usize| block.key(ch).and_then(|k| k.get(i)).copied().unwrap_or(0.0);
            let ins = [at(0), at(1)];
            let keys = (key(0), key(1));
            // For the editor, which draws it behind a band that
            // listens there.
            block.follow(i, (keys.0 + keys.1) * 0.5);
            let eq = &mut self.eq;
            let (left, right) = match &mut self.twice {
                // The key is not taken up with the sound: a band
                // that listens to it hears each sample of it twice.
                Some(twice) => {
                    twice.next((ins[0], ins[1]), |l, r| eq.next_keyed(l, r, keys.0, keys.1))
                }
                None => eq.next_keyed(ins[0], ins[1], keys.0, keys.1),
            };
            let (left, right) = match &mut self.stands {
                Some(stands) => {
                    let (l, r) = match self.keys.get_mut(self.key_at) {
                        Some(kept) => std::mem::replace(kept, keys),
                        None => keys,
                    };
                    self.key_at = (self.key_at + 1) % self.keys.len().max(1);
                    let made = stands.next_keyed(left, right, l, r);
                    let by = self.as_it_is.next(asked);
                    (
                        made.0 + by * (left - made.0),
                        made.1 + by * (right - made.1),
                    )
                }
                None => (left, right),
            };
            // What the bands add is taken back first, so what is left for
            // Match to do is only what this sound has of its own.
            let auto = self.auto.next(auto);
            let (left, right) = (left * auto, right * auto);
            // Matched to what came in, which waits as long as the
            // equaliser is late, before the output trim, which is
            // the person's own on top.
            let slot = &mut self.came[self.at];
            let came = std::mem::replace(
                slot,
                self.matcher.came(0, ins[0]) + self.matcher.came(1, ins[1]),
            );
            self.at = (self.at + 1) % self.came.len();
            let made = self.matcher.made(0, left) + self.matcher.made(1, right);
            let gain = self.output.next(output) * self.matcher.next(came, made, matching);
            // The two halves weighed and soloed last, after Match,
            // which is matching the bands and not this. With nothing
            // asked of them the sound is not taken apart at all, so
            // it is the equaliser's to the last bit.
            let (mid_gain, side_gain) = self.halves.next(balance, listen);
            let (mid, side) = encode(left, right);
            let (left, right) = match mid_gain == 1.0 && side_gain == 1.0 {
                true => (left, right),
                false => decode(mid * mid_gain, side * side_gain),
            };
            // Last of all, so nothing before it goes by a side turned down
            // or over.
            let left = left * self.sides[0].next(sides[0]);
            let right = right * self.sides[1].next(sides[1]);
            let (mid, side) = encode(left, right);
            let (mid_in, side_in) = encode(ins[0], ins[1]);
            most[0] = most[0].max(mid_in.abs());
            most[1] = most[1].max(side_in.abs());
            most[2] = most[2].max((mid * gain).abs());
            most[3] = most[3].max((side * gain).abs());
            for (ch, out) in [left, right].iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = (out * gain).clamp(-CEILING, CEILING);
            }
        }
        for (k, level) in most.into_iter().enumerate() {
            block.meter(MID_IN + k, to_fraction(level));
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        // For Output to be set by once: not while one band is heard alone.
        block.matched(self.matcher.powers().filter(|_| alone.is_none()));
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        if let Some(n) = block.levelled(EqSet::Main) {
            // One that goes by what stands out is not `Eq`'s to move.
            let stands = self.stands.as_ref().and_then(|s| s.heard_db(n));
            block.heard_level(stands.or(self.eq.heard_db(n)));
            let stands = self.stands.as_ref().and_then(|s| s.threshold_db(n));
            block.found_level(stands.or(self.eq.threshold_db(n)));
        }
        for n in 0..EQ_BANDS {
            let stands = self.stands.as_ref().map_or(0.0, |s| s.moved_db(n));
            let moved = (self.eq.moved_db(n) + stands) / (2.0 * EQ_MOVED_DB);
            block.meter(MOVED + n, 0.5 + moved as f64);
        }
    }
}

kit_vst3::export!(KitEq);
kit_clap::export!(KitEq);
