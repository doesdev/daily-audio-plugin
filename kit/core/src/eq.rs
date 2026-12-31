//! The settings of the kit's equaliser, for a plugin that takes it:
//! seventeen for each band, in the order `kit_dsp::EqBand::read` reads
//! them, and four for the whole of it. A plugin may have more than
//! one equaliser (a reverb has one before its room and one after),
//! so each is one of three sets, told apart by its keys.

use crate::param::{Param, list, meter, range, toggle};

/// How many settings one band is.
pub const EQ_BAND_SETTINGS: usize = 17;
/// How many ids one band keeps for itself: more than it has
/// settings, so a band can gain one without any id moving.
pub const EQ_BAND_IDS: u32 = 20;
/// The most bands an equaliser can have.
pub const EQ_BANDS: usize = 24;

// Which setting of a band is which, counted from its first.
pub const EQ_ON: usize = 0;
pub const EQ_SHAPE: usize = 1;
pub const EQ_HZ: usize = 2;
pub const EQ_GAIN: usize = 3;
pub const EQ_Q: usize = 4;
pub const EQ_SLOPE: usize = 5;
pub const EQ_PLACE: usize = 6;
pub const EQ_FOLLOWS: usize = 7;
pub const EQ_THRESHOLD: usize = 8;
pub const EQ_RANGE: usize = 9;
pub const EQ_REACH: usize = 10;
pub const EQ_ATTACK: usize = 11;
pub const EQ_RELEASE: usize = 12;
pub const EQ_BELOW: usize = 13;
pub const EQ_RELATIVE: usize = 14;
pub const EQ_KEYED: usize = 15;
pub const EQ_BYPASS: usize = 16;

/// Which equaliser of a plugin a setting belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqSet {
    /// The plugin's one equaliser: keys `eq1_hz` and on.
    Main,
    /// One before what the plugin does: keys `pre1_hz` and on.
    Before,
    /// One after it: keys `post1_hz` and on.
    After,
    /// The kit's own, in front of what a plugin follows: keys
    /// `key1_hz` and on (`KEY_BANDS`).
    Key,
}

impl EqSet {
    /// Those a plugin has of its own, and a picture is kept for. What
    /// is followed has its own picture (`Block::follow`).
    pub const ALL: [EqSet; 3] = [EqSet::Main, EqSet::Before, EqSet::After];

    /// How the keys of its settings begin, which is also what the page
    /// calls it.
    pub const fn name(self) -> &'static str {
        match self {
            EqSet::Main => "eq",
            EqSet::Before => "pre",
            EqSet::After => "post",
            EqSet::Key => "key",
        }
    }

    // The key a plugin that has it is sure to have.
    pub(crate) const fn first_key(self) -> &'static str {
        match self {
            EqSet::Main => "eq1_on",
            EqSet::Before => "pre1_on",
            EqSet::After => "post1_on",
            EqSet::Key => "key1_on",
        }
    }
}

type Names = (
    [&'static str; EQ_BAND_SETTINGS],
    [&'static str; EQ_BAND_SETTINGS],
);

macro_rules! band_names {
    ($set:literal, $said:literal, [$($n:literal),*]) => {
        [$((
            [
                concat!($set, $n, "_on"),
                concat!($set, $n, "_shape"),
                concat!($set, $n, "_hz"),
                concat!($set, $n, "_gain"),
                concat!($set, $n, "_q"),
                concat!($set, $n, "_slope"),
                concat!($set, $n, "_place"),
                concat!($set, $n, "_follows"),
                concat!($set, $n, "_threshold"),
                concat!($set, $n, "_range"),
                concat!($set, $n, "_reach"),
                concat!($set, $n, "_attack"),
                concat!($set, $n, "_release"),
                concat!($set, $n, "_below"),
                concat!($set, $n, "_relative"),
                concat!($set, $n, "_keyed"),
                concat!($set, $n, "_bypass"),
            ],
            [
                concat!($said, $n),
                concat!($said, $n, " shape"),
                concat!($said, $n, " frequency"),
                concat!($said, $n, " gain"),
                concat!($said, $n, " width"),
                concat!($said, $n, " slope"),
                concat!($said, $n, " part"),
                concat!($said, $n, " follows level"),
                concat!($said, $n, " threshold"),
                concat!($said, $n, " range"),
                concat!($said, $n, " reach"),
                concat!($said, $n, " attack"),
                concat!($said, $n, " release"),
                concat!($said, $n, " over or under"),
                concat!($said, $n, " against the whole sound"),
                concat!($said, $n, " key"),
                concat!($said, $n, " bypass"),
            ],
        )),*]
    };
}

macro_rules! all_bands {
    ($set:literal, $said:literal) => {
        band_names!(
            $set,
            $said,
            [
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
                24
            ]
        )
    };
}

const MAIN: [Names; EQ_BANDS] = all_bands!("eq", "Band ");
const BEFORE: [Names; EQ_BANDS] = all_bands!("pre", "Before, band ");
const AFTER: [Names; EQ_BANDS] = all_bands!("post", "After, band ");
const KEY: [Names; EQ_BANDS] = all_bands!("key", "Followed, band ");

const MOVED: [[&str; EQ_BANDS]; 3] = [
    [
        "eq1_moved",
        "eq2_moved",
        "eq3_moved",
        "eq4_moved",
        "eq5_moved",
        "eq6_moved",
        "eq7_moved",
        "eq8_moved",
        "eq9_moved",
        "eq10_moved",
        "eq11_moved",
        "eq12_moved",
        "eq13_moved",
        "eq14_moved",
        "eq15_moved",
        "eq16_moved",
        "eq17_moved",
        "eq18_moved",
        "eq19_moved",
        "eq20_moved",
        "eq21_moved",
        "eq22_moved",
        "eq23_moved",
        "eq24_moved",
    ],
    [
        "pre1_moved",
        "pre2_moved",
        "pre3_moved",
        "pre4_moved",
        "pre5_moved",
        "pre6_moved",
        "pre7_moved",
        "pre8_moved",
        "pre9_moved",
        "pre10_moved",
        "pre11_moved",
        "pre12_moved",
        "pre13_moved",
        "pre14_moved",
        "pre15_moved",
        "pre16_moved",
        "pre17_moved",
        "pre18_moved",
        "pre19_moved",
        "pre20_moved",
        "pre21_moved",
        "pre22_moved",
        "pre23_moved",
        "pre24_moved",
    ],
    [
        "post1_moved",
        "post2_moved",
        "post3_moved",
        "post4_moved",
        "post5_moved",
        "post6_moved",
        "post7_moved",
        "post8_moved",
        "post9_moved",
        "post10_moved",
        "post11_moved",
        "post12_moved",
        "post13_moved",
        "post14_moved",
        "post15_moved",
        "post16_moved",
        "post17_moved",
        "post18_moved",
        "post19_moved",
        "post20_moved",
        "post21_moved",
        "post22_moved",
        "post23_moved",
        "post24_moved",
    ],
];

/// What a band can be, in the order `kit_dsp::EqShape` has them.
pub const EQ_SHAPES: [&str; 9] = [
    "Bell",
    "Low shelf",
    "High shelf",
    "Low cut",
    "High cut",
    "Notch",
    "Band pass",
    "Tilt",
    "All pass",
];

macro_rules! slopes {
    ($($db:literal)*) => { [$(concat!($db, " dB/oct")),*] };
}

/// How steep a cut or a shelf is: 6 to 96 dB an octave, any whole number of
/// them (`kit_dsp::eq_slope`). A shelf or a tilt keeps to 12 and under. It
/// was the sixteen sixes once: each is where it was between the ends, so a
/// song's automation of one says what it did, and a song keeps the one it
/// had by its name.
#[rustfmt::skip]
pub const EQ_SLOPES: [&str; 91] = slopes!(
    6 7 8 9 10 11 12 13 14 15 16 17 18
    19 20 21 22 23 24 25 26 27 28 29 30 31
    32 33 34 35 36 37 38 39 40 41 42 43 44
    45 46 47 48 49 50 51 52 53 54 55 56 57
    58 59 60 61 62 63 64 65 66 67 68 69 70
    71 72 73 74 75 76 77 78 79 80 81 82 83
    84 85 86 87 88 89 90 91 92 93 94 95 96
);

/// The part of the sound a band works on, in the order
/// `kit_dsp::EqPlace` has them.
pub const EQ_PLACES: [&str; 5] = ["Both", "Left", "Right", "Mid", "Side"];

const OVER_UNDER: [&str; 2] = ["Over", "Under"];

/// The lengths a linear phase equaliser can be, in ms: what it is
/// late by, and what `eq_length` chooses between.
pub const EQ_LENGTHS_MS: [u32; 5] = [40, 85, 170, 340, 680];
const LENGTHS: [&str; 5] = ["40 ms", "85 ms", "170 ms", "340 ms", "680 ms"];
/// The longest there is, which is a setting of its own (`eq_longest`): the
/// list of lengths had shipped, and where each stands along it is what a
/// project has saved.
pub const EQ_LONGEST_MS: u32 = 1500;
/// The lengths a render can ask for in place of a shorter one, by what
/// `eq_render_length` is set to, after the first, which asks for none.
pub const EQ_RENDER_LENGTHS_MS: [u32; 4] = [170, 340, 680, EQ_LONGEST_MS];
const RENDER_LENGTHS: [&str; 5] = ["As set", "170 ms", "340 ms", "680 ms", "1.5 s"];
/// From which pitch up a band is linear in linear phase, by what
/// `eq_linear_from` is set to, after the first, which is every band. It
/// ended at 2 kHz once: a song keeps the one it had by its name.
pub const EQ_FROM_HZ: [f32; 6] = [250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];
const FROM: [&str; 7] = [
    "All", "250 Hz", "500 Hz", "1 kHz", "2 kHz", "4 kHz", "8 kHz",
];
/// The shorter lengths there are where only the bands from a pitch up are
/// linear, by what `eq_mixed_length` is set to, after the first, which is
/// none of them: what a high band needs is short.
pub const EQ_MIXED_LENGTHS_MS: [u32; 5] = [1, 2, 5, 10, 20];
const MIXED_LENGTHS: [&str; 6] = ["As linear", "1 ms", "2 ms", "5 ms", "10 ms", "20 ms"];
/// How far ahead a linear band that follows the level can hear, in
/// ms, by what `eq_ahead` is set to.
pub const EQ_AHEAD_MS: [f32; 4] = [0.0, 5.0, 10.0, 20.0];
const AHEAD: [&str; 4] = ["Nothing", "5 ms", "10 ms", "20 ms"];
const PHASES: [&str; 3] = ["As filters", "Analog", "Linear"];
/// Which of `eq_phase`'s ways has its phase an analog equaliser's
/// (`kit_dsp::Eq::analog`), and which is linear.
pub const EQ_ANALOG: usize = 1;
pub const EQ_LINEAR_PHASE: usize = 2;
const RENDERS: [&str; 2] = ["Best", "As playing"];

/// The keys of the settings of the whole equaliser.
pub const EQ_PHASE: &str = "eq_phase";
pub const EQ_LENGTH: &str = "eq_length";
pub const EQ_LONGEST: &str = "eq_longest";
pub const EQ_AHEAD: &str = "eq_ahead";
pub const EQ_LINEAR_FROM: &str = "eq_linear_from";
pub const EQ_MIXED_LENGTH: &str = "eq_mixed_length";
pub const EQ_RESOLUTION: &str = "eq_resolution";
pub const EQ_SCALE: &str = "eq_scale";
pub const EQ_RESOLUTIONS: [&str; 3] = ["Quick", "Even", "Fine"];

const fn names(set: EqSet, n: usize) -> &'static Names {
    match set {
        EqSet::Main => &MAIN[n - 1],
        EqSet::Before => &BEFORE[n - 1],
        EqSet::After => &AFTER[n - 1],
        EqSet::Key => &KEY[n - 1],
    }
}

// The kit's own set has no meters and is never linear.
const fn of_a_plugin(set: EqSet) -> usize {
    match set {
        EqSet::Key => panic!("not a plugin's own equaliser"),
        _ => set as usize,
    }
}

// What the band all a band's settings are of is called.
const fn band_of(set: EqSet, n: usize) -> &'static str {
    names(set, n).1[EQ_ON]
}

const fn group(set: EqSet) -> &'static str {
    match set {
        EqSet::Main => "Equaliser",
        EqSet::Before => "Equaliser before",
        EqSet::After => "Equaliser after",
        EqSet::Key => "Followed",
    }
}

/// One setting of band `n` (from 1) of an equaliser: `field` is
/// which, `EQ_ON` to `EQ_BYPASS`. `first_id` is the id the
/// equaliser's first setting has; each band keeps `EQ_BAND_IDS` from
/// there. A band starts off: an equaliser with nothing set does
/// nothing.
pub const fn eq_band(set: EqSet, first_id: u32, n: usize, field: usize) -> Param {
    let id = first_id + (n as u32 - 1) * EQ_BAND_IDS + field as u32;
    let (keys, titles) = names(set, n);
    let (key, title, group) = (keys[field], titles[field], group(set));
    let made = match field {
        EQ_ON => toggle(id, key, title, group, false)
            .short("Band")
            .about("Whether this band is there at all"),
        EQ_SHAPE => list(id, key, title, group, &EQ_SHAPES, 0)
            .short("Shape")
            .about("What the band does: lifts or cuts round a pitch, to one side of it, or takes a side away"),
        EQ_HZ => range(id, key, title, group, (10.0, 30_000.0, 1000.0), "Hz")
            .skew(4.0)
            // Finer than it is said: a hertz is a third of a semitone at
            // the foot of a piano.
            .step(0.1)
            .decimals(0)
            .short("Frequency")
            .about("The pitch the band is at"),
        EQ_GAIN => range(id, key, title, group, (-30.0, 30.0, 0.0), "dB")
            .step(0.1)
            .decimals(1)
            .short("Gain")
            .about("How far the band lifts or cuts"),
        EQ_Q => range(id, key, title, group, (0.1, 40.0, 0.71), "Q")
            .skew(3.0)
            .step(0.01)
            .decimals(2)
            .short("Width")
            .about("How narrow the band is: higher is narrower. On a cut, how much it rings at its corner, flat at 0.71"),
        EQ_SLOPE => list(id, key, title, group, &EQ_SLOPES, 6)
            .short("Slope")
            .about("How steeply a cut falls, or a shelf or a tilt goes from one level to the other, in dB an octave"),
        EQ_PLACE => list(id, key, title, group, &EQ_PLACES, 0)
            .short("Part")
            .about("The part of the sound the band works on: both sides alike, one side, what they share or what differs between them"),
        EQ_FOLLOWS => toggle(id, key, title, group, false)
            .short("Follows level")
            .about("The band's gain moves with how loud the sound is where it listens"),
        EQ_THRESHOLD => range(id, key, title, group, (-80.0, 12.0, -30.0), "dB")
            .step(0.1)
            .decimals(1)
            .short("Threshold")
            .about("The level where the gain starts to move"),
        EQ_RANGE => range(id, key, title, group, (-30.0, 30.0, -6.0), "dB")
            .step(0.1)
            .decimals(1)
            .short("Range")
            .about("How far the gain moves at most, and which way"),
        EQ_REACH => range(id, key, title, group, (1.0, 40.0, 12.0), "dB")
            .step(0.1)
            .decimals(1)
            .short("Reach")
            .about("How far past the threshold the level is when the gain has moved all of its range: small is sudden, large is gentle"),
        EQ_ATTACK => range(id, key, title, group, (0.1, 500.0, 10.0), "ms")
            .skew(3.0)
            .step(0.1)
            .decimals(1)
            .short("Attack")
            .about("How fast the gain moves away"),
        EQ_RELEASE => range(id, key, title, group, (1.0, 5000.0, 150.0), "ms")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .short("Release")
            .about("How fast the gain comes back"),
        EQ_BELOW => list(id, key, title, group, &OVER_UNDER, 0)
            .short("Moves when")
            .about("The gain moves as the level goes over the threshold, or as it falls under it"),
        EQ_RELATIVE => toggle(id, key, title, group, false)
            .short("Against the whole sound")
            .about("The level is taken against the whole sound's, so a loud take and a quiet one are treated alike"),
        EQ_KEYED => toggle(id, key, title, group, false)
            .short("Key")
            .about("Listens to the sidechain and not to the sound itself"),
        EQ_BYPASS => toggle(id, key, title, group, false)
            .short("Bypass")
            .about("The band keeps its place and its numbers and is not heard"),
        _ => panic!("a band has seventeen settings"),
    };
    made.part(band_of(set, n))
}

/// Every setting of the first `N / EQ_BAND_SETTINGS` bands of an
/// equaliser, band by band: what a plugin's `PARAMS` has for it, in
/// the order `kit_dsp::EqBand::read` wants.
pub const fn eq_bands<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N.is_multiple_of(EQ_BAND_SETTINGS) && N <= EQ_BANDS * EQ_BAND_SETTINGS);
    let mut out = [eq_band(set, first_id, 1, 0); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_band(
            set,
            first_id,
            i / EQ_BAND_SETTINGS + 1,
            i % EQ_BAND_SETTINGS,
        );
        i += 1;
    }
    out
}

/// How many bands the kit puts in front of what a plugin follows, for
/// one that can narrow it (`KEY_FROM`).
pub const KEY_BANDS: usize = kit_dsp::FOLLOW_BANDS;
/// How many settings each is: the first of a band's, down to the part
/// it works on. None of them follows a level: what they shape is
/// itself what is followed.
pub const KEY_BAND_SETTINGS: usize = EQ_PLACE + 1;
/// Where the setting for one side alone is among the kit's, after all
/// of the bands'.
pub const KEY_SIDE_AT: usize = KEY_BANDS * KEY_BAND_SETTINGS;
/// And after it, for each band, whether its cut is a wall.
pub const KEY_WALL_AT: usize = KEY_SIDE_AT + 1;
/// How many settings that is in all.
pub const KEY_ROWS: usize = KEY_WALL_AT + KEY_BANDS;
/// The first of their ids: the kit's, which no plugin may use.
pub const KEY_IDS: u32 = 0x0054_0000;

// The first id of what is not a band's.
const KEY_OTHER_IDS: u32 = KEY_IDS + 0x80;
/// The key of the setting that has one side alone followed.
pub const KEY_SIDE: &str = "key_side";

const WALLS: [(&str, &str); KEY_BANDS] = [
    ("key1_wall", "Followed, band 1 wall"),
    ("key2_wall", "Followed, band 2 wall"),
    ("key3_wall", "Followed, band 3 wall"),
    ("key4_wall", "Followed, band 4 wall"),
    ("key5_wall", "Followed, band 5 wall"),
    ("key6_wall", "Followed, band 6 wall"),
];

// The two that came after the bands. Each is a setting of its own and
// not one more choice in a list that has shipped: a list is saved, and
// automated, as how far along it is or as which it is, so a choice put
// anywhere in one moves what songs mean by the rest.
const fn key_later_row(k: usize) -> Param {
    if k == KEY_SIDE_AT {
        return list(
            KEY_OTHER_IDS,
            KEY_SIDE,
            "Side followed",
            "Followed",
            &["Both", "Left", "Right"],
            0,
        )
        .about("The left or the right alone is followed, in place of the part chosen. Both leaves it to that");
    }
    let n = k - KEY_WALL_AT;
    let (key, title) = WALLS[n];
    // The room each band keeps past the settings of a plugin's own.
    let id = KEY_IDS + n as u32 * EQ_BAND_IDS + EQ_BAND_SETTINGS as u32;
    toggle(id, key, title, "Followed", false)
        .part(band_of(EqSet::Key, n + 1))
        .short("Wall")
        .about("A cut falls as steeply as can be: all that is three semitones past it is gone, whatever its slope says")
}

/// The setting `k` places into them.
pub(crate) const fn key_row(k: usize) -> Param {
    if k >= KEY_SIDE_AT {
        return key_later_row(k);
    }
    let (n, field) = (k / KEY_BAND_SETTINGS + 1, k % KEY_BAND_SETTINGS);
    let row = eq_band(EqSet::Key, KEY_IDS, n, field);
    match field {
        EQ_PLACE => row.about(
            "The part of what is followed the band works on. The sound itself is not filtered",
        ),
        _ => row,
    }
}

/// How far band `n` (from 1) has moved from where it was set, for a
/// band that follows the level: a meter, half way when it has not
/// moved, the whole of `EQ_MOVED_DB` either way at its ends.
pub const fn eq_moved(set: EqSet, id: u32, n: usize) -> Param {
    meter(id, MOVED[of_a_plugin(set)][n - 1], "Moved").fraction()
}

macro_rules! linear_names {
    ($set:literal, $said:literal, [$($n:literal),*]) => {
        [$((concat!($set, $n, "_linear"), concat!($said, $n, " linear"))),*]
    };
}
const LINEAR: [[(&str, &str); EQ_BANDS]; 3] = [
    linear_names!(
        "eq",
        "Band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
    linear_names!(
        "pre",
        "Before, band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
    linear_names!(
        "post",
        "After, band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
];

/// Whether band `n` (from 1), when it follows the level, is linear
/// too where the equaliser is in linear phase: a setting beside the
/// band's own, for a plugin whose equaliser can be linear. What it
/// says goes in `kit_dsp::EqDynamic::linear`.
pub const fn eq_linear(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = LINEAR[of_a_plugin(set)][n - 1];
    toggle(id, key, title, group(set), false)
        .part(band_of(set, n))
        .short("Linear")
        .about("In linear phase, this band is linear too as it follows the level, for about what all the bands that stay as set cost together")
}

/// One such setting for each of the first `N` bands, ids counting up
/// from `first_id`.
pub const fn eq_linears<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_linear(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_linear(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

macro_rules! more_names {
    ($set:literal, $said:literal, [$($n:literal),*]) => {
        [$([
            (concat!($set, $n, "_wall"), concat!($said, $n, " wall")),
            (concat!($set, $n, "_straight"), concat!($said, $n, " straight line")),
            (concat!($set, $n, "_shelf"), concat!($said, $n, " shelf width")),
        ]),*]
    };
}
const MORE: [[[(&str, &str); EQ_MORE]; EQ_BANDS]; 3] = [
    more_names!(
        "eq",
        "Band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
    more_names!(
        "pre",
        "Before, band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
    more_names!(
        "post",
        "After, band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
];

/// How many settings a band has in `eq_mores`: whether a cut is a wall,
/// whether a tilt is a straight line, and how wide the bend of a shelf is,
/// in that order, which is the order `kit_dsp::EqBand::with` takes them.
pub const EQ_MORE: usize = 3;

/// What bands could not do when the first of them shipped, as settings
/// beside each band's own: each is nothing where it starts, and nothing
/// to a band of another shape. They are not choices in the lists that
/// shipped, since a list is saved as how far along it is. `N` is
/// `EQ_MORE` for each band, from the first, ids counting up from
/// `first_id`.
pub const fn eq_mores<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N.is_multiple_of(EQ_MORE) && N <= EQ_MORE * EQ_BANDS);
    let mut out = [eq_more(set, first_id, 1, 0); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_more(set, first_id + i as u32, i / EQ_MORE + 1, i % EQ_MORE);
        i += 1;
    }
    out
}

const fn eq_more(set: EqSet, id: u32, n: usize, k: usize) -> Param {
    let (key, title) = MORE[of_a_plugin(set)][n - 1][k];
    match k {
        0 => toggle(id, key, title, group(set), false)
        .part(band_of(set, n))
            .short("Wall")
            .about("A cut falls as steeply as can be: all that is three semitones past it is gone, whatever its slope says. It rings at its pitch for about 57 turns of it"),
        1 => toggle(id, key, title, group(set), false)
        .part(band_of(set, n))
            .short("Straight")
            .about("A tilt is one straight line across the whole range, a fifth of its gain for every octave"),
        _ => range(id, key, title, group(set), (0.2, 2.0, 0.71), "Q")
            .part(band_of(set, n))
            .skew(2.0)
            .step(0.01)
            .decimals(2)
            .short("Width")
            .about("How narrow the bend of a 12 dB an octave shelf is: higher is sharper, with a dip on one side of it and a rise on the other"),
    }
}

macro_rules! ear_names {
    ($set:literal, $said:literal, [$($n:literal),*]) => {
        [$([
            (concat!($set, $n, "_ear"), concat!($said, $n, " listens elsewhere")),
            (concat!($set, $n, "_ear_hz"), concat!($said, $n, " listens at")),
            (concat!($set, $n, "_ear_q"), concat!($said, $n, " listening width")),
            (concat!($set, $n, "_ear_place"), concat!($said, $n, " listens to")),
            (concat!($set, $n, "_ear_share"), concat!($said, $n, " share of the whole sound")),
        ]),*]
    };
}
static EARS: [[[(&str, &str); EQ_EAR]; EQ_BANDS]; 3] = [
    ear_names!(
        "eq",
        "Band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
    ear_names!(
        "pre",
        "Before, band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
    ear_names!(
        "post",
        "After, band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
];

/// How many settings a band has in `eq_ears`, in the order
/// `kit_dsp::EqBand::ears` reads them.
pub const EQ_EAR: usize = 5;
/// Where a band that follows the level listens: at its own pitch, or at one
/// of its own choosing.
pub const EQ_EAR_AT: [&str; 2] = ["Where it is", "Elsewhere"];
/// The part of the sound a band that follows the level listens to: its own,
/// or one of `EQ_PLACES`.
pub const EQ_EAR_PLACES: [&str; 6] = ["As the band", "Both", "Left", "Right", "Mid", "Side"];

/// Where bands that follow the level listen, for `kit_dsp::EqBand::ears`
/// after the rest is read: whether at another pitch than their own, which
/// one and how narrowly, on which part of the sound, and how much of the
/// whole sound's level one that goes against it goes by. As they start they
/// are nothing to a band. `N` is `EQ_EAR` for each band, from the first, ids
/// counting up from `first_id`.
pub const fn eq_ears<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N.is_multiple_of(EQ_EAR) && N <= EQ_EAR * EQ_BANDS);
    let mut out = [eq_ear(set, first_id, 1, 0); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_ear(set, first_id + i as u32, i / EQ_EAR + 1, i % EQ_EAR);
        i += 1;
    }
    out
}

const fn eq_ear(set: EqSet, id: u32, n: usize, k: usize) -> Param {
    let (key, title) = EARS[of_a_plugin(set)][n - 1][k];
    let made = match k {
        0 => list(id, key, title, group(set), &EQ_EAR_AT, 0)
            .short("Listens")
            .about("The band goes by how loud the sound is at another pitch than its own, so a kick can move the bass or an S the whole top"),
        1 => range(id, key, title, group(set), (10.0, 30_000.0, 1000.0), "Hz")
            .skew(4.0)
            .step(1.0)
            .decimals(0)
            .short("Listens at")
            .about("The pitch it listens round, where that is not its own"),
        2 => range(id, key, title, group(set), (0.1, 40.0, 1.0), "Q")
            .skew(3.0)
            .step(0.01)
            .decimals(2)
            .short("Width")
            .about("How narrow what it hears there is: higher is narrower"),
        3 => list(id, key, title, group(set), &EQ_EAR_PLACES, 0)
            .short("Listens to")
            .about("The part of the sound it goes by, which need not be the one it works on: the sides can be turned down by how loud the middle is"),
        _ => range(id, key, title, group(set), (0.0, 100.0, 100.0), "%")
            .step(1.0)
            .decimals(0)
            .short("Whole sound")
            .about("How much of the whole sound's level is taken off what it hears, with Whole sound on: at 100% a loud take and a quiet one are treated alike, and at 50% a take 10 dB louder is 5 dB louder to it"),
    };
    made.part(band_of(set, n))
}

macro_rules! stands_names {
    ($set:literal, $said:literal, [$($n:literal),*]) => {
        [$([
            (concat!($set, $n, "_stands"), concat!($said, $n, " stands out")),
            (concat!($set, $n, "_spread"), concat!($said, $n, " spread")),
            (concat!($set, $n, "_lean"), concat!($said, $n, " highs sooner")),
            (concat!($set, $n, "_stands_key"), concat!($said, $n, " stands out by the key")),
            (concat!($set, $n, "_flat"), concat!($said, $n, " flat top")),
            (concat!($set, $n, "_narrows"), concat!($said, $n, " narrows with gain")),
            (concat!($set, $n, "_curve"), concat!($said, $n, " curve")),
            (concat!($set, $n, "_gentle"), concat!($said, $n, " gentler slope")),
            (concat!($set, $n, "_finds"), concat!($said, $n, " finds its threshold")),
            (concat!($set, $n, "_unit"), concat!($said, $n, " other unit")),
            (concat!($set, $n, "_sudden"), concat!($said, $n, " only hits")),
            (concat!($set, $n, "_further"), concat!($said, $n, " further unit")),
        ]),*]
    };
}
static STANDS: [[[(&str, &str); 12]; EQ_BANDS]; 3] = [
    stands_names!(
        "eq",
        "Band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
    stands_names!(
        "pre",
        "Before, band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
    stands_names!(
        "post",
        "After, band ",
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24
        ]
    ),
];

/// Whether band `n` (from 1), when it follows the level, turns only what
/// stands out in it. What it says goes in `kit_dsp::EqDynamic::stands`,
/// for a plugin that has a `kit_dsp::EqStands` after its equaliser. That
/// is late, so a plugin that offers this tells the host so while a band
/// asks for it, and starts again when one first does or the last stops.
pub const fn eq_stand(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][0];
    toggle(id, key, title, group(set), false)
        .part(band_of(set, n))
        .short("Stands out")
        .about("This band follows each pitch in it by itself, and turns only those that stand out from what is round them. About 100 ms late, for as long as any band is set so")
}

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_stands<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_stand(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_stand(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// How far either side of what stands out band `n` (from 1) turns with it,
/// for a plugin that has `eq_stand`. What it says goes in
/// `kit_dsp::EqDynamic::spread`. None to begin with.
pub const fn eq_spread(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][1];
    range(id, key, title, group(set), (0.0, 2.0, 0.0), "oct")
        .part(band_of(set, n))
        .step(0.05)
        .decimals(2)
        .short("Spread")
        .about("How much of what is round a pitch that stands out is turned with it: half as deep this far either side, and less from there. At 0 only what stands out is turned")
}

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_spreads<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_spread(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_spread(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// Whether the threshold of band `n` (from 1), where it goes by what
/// stands out, leans with pitch, for a plugin that has `eq_stand`. What it
/// says goes in `kit_dsp::EqDynamic::lean`. Off to begin with.
pub const fn eq_lean(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][2];
    toggle(id, key, title, group(set), false)
        .part(band_of(set, n))
        .short("Highs sooner")
        .about("With Stands out, the threshold is 3 dB lower for every octave over the band's own pitch and as much higher under it, as most music falls")
}

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_leans<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_lean(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_lean(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// Whether the threshold of band `n` (from 1) goes on finding itself as the
/// sound goes by. What it says goes in `kit_dsp::EqDynamic::finds`, and
/// where the threshold has got to (`kit_dsp::Eq::threshold_db`) in
/// `Block::found_level`, for the page to show. Off to begin with.
pub const fn eq_find(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][8];
    toggle(id, key, title, group(set), false)
        .part(band_of(set, n))
        .short("Keeps finding")
        .about("The threshold follows what this band hears: the loudest of it moves the band all the way, and what is usual does not move it. For a band that moves under it, the quietest")
}

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_finds<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_find(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_find(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// Whether band `n` (from 1), where it goes by what stands out, goes by
/// what stands out in the plugin's sidechain, for a plugin that has
/// `eq_stand` and a sidechain. What it says goes in
/// `kit_dsp::EqDynamic::keyed` for as long as the band stands out. It is
/// not the band's `EQ_KEYED`: a band could stand out before it could go by
/// a key, and one saved with both on goes by itself.
pub const fn eq_stand_key(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][3];
    toggle(id, key, title, group(set), false)
        .part(band_of(set, n))
        .short("Key")
        .about("With Stands out, this band turns the pitches that stand out in the plugin's sidechain, whether or not they do in the sound itself")
}

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_stand_keys<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_stand_key(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_stand_key(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// Whether band `n` (from 1), where it is a bell, is level across its top,
/// with sides as steep as its slope says, or where it is a notch or a band
/// pass has such sides. What it says is for `kit_dsp::EqBand::flat_at`, after
/// `with`. Off to begin with.
pub const fn eq_flat(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][4];
    toggle(id, key, title, group(set), false)
        .part(band_of(set, n))
        .short("Flat top")
        .about("A bell is level across its top and falls away as fast as its Slope says, 12 to 48 dB an octave, as wide as it was. A notch or a band pass has sides as steep as its Slope says")
}

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_flats<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_flat(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_flat(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// Whether band `n` (from 1), where it is a bell, is narrower the further
/// it turns the sound. What it says is for `kit_dsp::EqBand::narrowing`,
/// after `flat`. Off to begin with.
pub const fn eq_narrow(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][5];
    toggle(id, key, title, group(set), false)
        .part(band_of(set, n))
        .short("Narrows")
        .about("A bell is wide for a little gain and narrow for a lot: as wide as it says at 6 dB, twice as wide near nothing, 1.4 times as narrow at 12")
}

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_narrows<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_narrow(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_narrow(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// Whose circuit a shelf or a bell is, in the order `kit_dsp::EqCurve` has them.
pub const EQ_CURVES: [&str; 4] = ["Clean", "Passive", "Feedback", "Console"];

/// Which circuit band `n` (from 1) is one of, where it is a shelf, a bell of a
/// passive one or the console, or the console's low cut. What it says is for `kit_dsp::EqBand::curved`, after all the rest. Clean to
/// begin with.
pub const fn eq_curve(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][6];
    list(id, key, title, group(set), &EQ_CURVES, 0)
        .part(band_of(set, n))
        .short("Curve")
        .about("Whose circuit a shelf is. Passive: an old passive equaliser's, reaching further the less it is turned, and Width turns up its cut for a dip past a lift. A bell of one is broadest turned some of the way. Feedback: an old tone control's. Console: an old desk's, for a bell too, which narrows as it goes further, and for a low cut. Each has its own slope")
}

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_curves<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_curve(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_curve(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// Which other unit's curve band `n` (from 1) has in place of the one
/// `eq_curve` says: none, or one of `EQ_UNITS`. The two together are for
/// `kit_dsp::EqCurve::chosen`, with `eq_further`. It is a setting of its own because `EQ_CURVES`
/// has shipped, and one more at its foot would make every song's Passive a
/// Feedback. The page has one pill for the two. And since it will ship as
/// well, whatever is to be in it is in it before it does.
pub const fn eq_unit(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][9];
    list(id, key, title, group(set), &EQ_UNITS, 0)
        .part(band_of(set, n))
        .short("Unit")
        .about("Another old unit's curve for a shelf or a bell, in place of the one Curve says. Steady: a later desk's, whose bells keep their width as you turn them. Broad: the same desk switched over, its bells broad until they are turned a long way and its shelves dipping before they rise. Sliding, for a shelf: the first tone control of its kind, whose highs go on rising past their pitch and slide up as you turn them down")
}
/// How much band `n` (from 1) goes by how sudden what it hears is, where it
/// follows the level: what it says over a hundred goes in
/// `kit_dsp::EqDynamic::sudden`. None of it to begin with.
pub const fn eq_hit(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][10];
    range(id, key, title, group(set), (0.0, 100.0, 0.0), "%")
        .step(1.0)
        .decimals(0)
        .part(band_of(set, n))
        .short("Only hits")
        .about("How much the band goes by what has just begun and not by how loud it is: at 100% a hit moves it and what rings on after does not")
}

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_hits<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_hit(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_hit(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// What `eq_unit` chooses between, after `EQ_CURVES` in the order
/// `kit_dsp::EqCurve` has them.
pub const EQ_UNITS: [&str; 4] = ["As its curve", "Steady", "Broad", "Sliding"];

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_units<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_unit(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_unit(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// What `eq_further` chooses between, after `EQ_UNITS` in the order
/// `kit_dsp::EqCurve` has them. The rest are for units to come: a list that
/// has shipped cannot grow, so this one has room in it. A place kept is the
/// first one's until then, and the page offers none of them.
pub const EQ_FURTHER: [&str; 8] = [
    "As its unit",
    "Lifting",
    "Opened",
    "Channel",
    "Kept for later 1",
    "Kept for later 2",
    "Kept for later 3",
    "Kept for later 4",
];

/// Which further unit's curve band `n` (from 1) has in place of what
/// `eq_curve` and `eq_unit` say: none, or one of `EQ_FURTHER`. The page has
/// one pill for the three.
pub const fn eq_further(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][11];
    list(id, key, title, group(set), &EQ_FURTHER, 0)
        .part(band_of(set, n))
        .short("Further unit")
        .about("A further old unit's curve, in place of those Curve and Unit say. Lifting, for a high shelf or a bell: one whose top only lifts, never steep, more of it reaching further down, with a bell three octaves wide. Opened, for a shelf or a bell: the first to have a pitch, a width and a gain for every band. Its bells are as wide at any gain, and its shelves are bells opened out on one side, never steep and reaching further the more they are turned. Channel, for a shelf, a bell or a cut: a whole console channel. Its shelves dip a little before they rise, and the shelf's width brings them back down past their top, as broad peaks. Its bells are broader turned part of the way and narrowest all the way round, and the broader one is set the less it can lift before it narrows. Its cuts are 18 dB an octave, and a pitch is all they have to set")
}

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_furthers<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_further(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_further(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// How much gentler than 6 dB an octave band `n` (from 1) is, where it is a
/// cut, a shelf or a tilt: none, or the slope it has instead. What it says
/// is for `kit_dsp::EqBand::gentle`, by `kit_dsp::eq_gentle`. It is a
/// setting of its own because the list of slopes begins at 6, and one more
/// at its foot would move every song's automation of it. The page has one
/// number for the two.
pub const fn eq_gentle(set: EqSet, id: u32, n: usize) -> Param {
    let (key, title) = STANDS[of_a_plugin(set)][n - 1][7];
    list(id, key, title, group(set), &EQ_GENTLE, 0)
        .part(band_of(set, n))
        .short("Gentler")
        .about("A slope under 6 dB an octave, for a cut, a shelf or a tilt, in place of the one Slope says. A cut then has no corner to ring")
}
/// What `eq_gentle` chooses between.
pub const EQ_GENTLE: [&str; 6] = [
    "As its slope",
    "5 dB/oct",
    "4 dB/oct",
    "3 dB/oct",
    "2 dB/oct",
    "1 dB/oct",
];

/// One such setting for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_gentles<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_gentle(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_gentle(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// Whether an equaliser's shelves and tilts are as steep as their slopes
/// say past 12 dB an octave. What it says is for `kit_dsp::EqBand::steep`,
/// after `with`. It is one setting for them all, and off to begin with,
/// because a shelf was held to 12 before there were steeper and one saved
/// with more is to be as it was. The page switches it on where a person
/// chooses such a slope, and sets what was held to the 12 it was.
pub const fn eq_steep(id: u32) -> Param {
    toggle(id, "eq_steep", "Steep shelves", "Equaliser", false)
        .short("Steep")
        .about("Shelves and tilts are as steep as their slopes say, to 96 dB an octave, and not held to 12")
}

/// What a render to a file gets, for a plugin whose equaliser can be
/// linear. Best makes every band that follows the level linear
/// where the equaliser is, whatever each is set to: that costs time
/// and no latency, and a render has the time.
pub const fn eq_render(id: u32) -> Param {
    list(id, "eq_render", "When rendering", "Equaliser", &RENDERS, 0)
        .about("What a render to a file gets. Best: in linear phase every band that follows the level is linear too, where the parts allow, and it is no later; as filters, at 44.1 and 48 kHz, the bands run at twice the rate, where their curves are truer at the top, 53 samples late")
}

/// How long linear phase is in a render at Best, where that is longer than
/// it is set to: nobody waits for a file, so a short one can be worked with
/// and the longest be what is kept. For `eq_render_ms`. A plugin that has it
/// is later in a render, which a host asks about when it starts one.
pub const fn eq_render_length(id: u32) -> Param {
    list(id, "eq_render_length", "Linear length when rendering", "Equaliser", &RENDER_LENGTHS, 0)
        .short("Length of a render")
        .about("How late it is in a render at Best, where Length is shorter. The bass of the file can differ from what you hear")
}

/// How many dB a band has moved when its meter is at either end.
pub const EQ_MOVED_DB: f32 = 30.0;

/// One meter for each of the first `N` bands, ids counting up from
/// `first_id`.
pub const fn eq_moves<const N: usize>(set: EqSet, first_id: u32) -> [Param; N] {
    assert!(N <= EQ_BANDS);
    let mut out = [eq_moved(set, first_id, 1); N];
    let mut i = 0;
    while i < N {
        out[i] = eq_moved(set, first_id + i as u32, i + 1);
        i += 1;
    }
    out
}

/// Two lists of settings as one, for a plugin's `PARAMS`: its own,
/// then an equaliser's. `N` is the two lengths together.
pub const fn joined<const A: usize, const B: usize, const N: usize>(
    a: [Param; A],
    b: [Param; B],
) -> [Param; N] {
    assert!(A + B == N && N > 0);
    let mut out = [if A > 0 { a[0] } else { b[0] }; N];
    let mut i = 0;
    while i < N {
        out[i] = if i < A { a[i] } else { b[i - A] };
        i += 1;
    }
    out
}

/// As filters, with an analog equaliser's phase, or in linear phase.
/// Linear, every pitch is equally late and the curve is exactly as drawn
/// to the top, at the price of latency (`docs/eq.md`). Analog came between
/// the two that were, so what a project or a host's automation has either
/// end of the list is what it was.
pub const fn eq_phase(id: u32) -> Param {
    list(id, EQ_PHASE, "Phase", "Equaliser", &PHASES, 0)
        .about("As filters there is no latency, unless bands hear ahead. Analog, the top is turned in time as well as in level as an analog equaliser would, 64 samples late. Linear, every pitch is equally late")
}

/// How long the linear phase equaliser is, which is what it is late
/// by: longer is right further down.
pub const fn eq_length(id: u32) -> Param {
    list(id, EQ_LENGTH, "Linear length", "Equaliser", &LENGTHS, 1)
        .short("Length")
        .about("How late it is. Longer, and narrow bands are right further down")
}

/// Whether it is as long as can be instead, whatever `eq_length` says: right
/// lower down than any other, and late enough to feel. On the page it is one
/// more of the lengths. For `eq_ms`.
pub const fn eq_longest(id: u32) -> Param {
    toggle(id, EQ_LONGEST, "Longest linear length", "Equaliser", false)
        .short("Longest")
        .about("Linear phase is 1.5 seconds late, whatever Linear length says, and right for the lowest and narrowest bands")
}

/// From which pitch up a band is linear, where not every one is to be: a
/// phase between a linear one and an analog one's. For `kit_dsp::Eq::mixed`,
/// by `eq_linear_from_hz`.
pub const fn eq_linear_from(id: u32) -> Param {
    list(id, EQ_LINEAR_FROM, "Linear from", "Equaliser", &FROM, 0)
        .about("Which bands it is for. One an octave lower turns time as an analog equaliser would, with nothing before its sound")
}

/// The pitch that is, or `None` where every band is linear.
pub fn eq_linear_from_hz(setting: usize) -> Option<f32> {
    let n = setting.checked_sub(1)?;
    Some(EQ_FROM_HZ[n.min(EQ_FROM_HZ.len() - 1)])
}

/// How late a mixed phase is, where that is to be less than linear phase can
/// be. On the page it is one row with `eq_length`. For `eq_mixed_ms`.
pub const fn eq_mixed_length(id: u32) -> Param {
    list(
        id,
        EQ_MIXED_LENGTH,
        "Mixed length",
        "Equaliser",
        &MIXED_LENGTHS,
        0,
    )
    .about("How late a mixed phase is. The higher Linear from is, the shorter it can be")
}

/// What `eq_ms` gave where bands are linear only from a pitch up, by
/// `eq_mixed_length`. `mixed` is whether they are.
pub const fn eq_mixed_ms(ms: u32, mixed: bool, setting: usize) -> u32 {
    if ms == 0 || !mixed || setting == 0 {
        return ms;
    }
    let last = EQ_MIXED_LENGTHS_MS.len();
    EQ_MIXED_LENGTHS_MS[if setting < last { setting } else { last } - 1]
}

/// How much of every band's gain there is, in percent, with how far each
/// moves where it follows the level: for `kit_dsp::EqBand::scaled`, on every
/// band before the rest is asked of it. Under nought each does the opposite.
pub const fn eq_scale(id: u32) -> Param {
    range(
        id,
        EQ_SCALE,
        "Gain scale",
        "Equaliser",
        (-100.0, 200.0, 100.0),
        "%",
    )
    .decimals(0)
    .short("Scale")
    .about("Turns the gain of every band up or down at once: at 50% each does half of what it is set to, at 0 nothing, and under 0 the opposite")
}

/// How finely the bands that go by what stands out take the sound apart,
/// for `kit_dsp::EqResolution::of`. What they make a plugin late by goes
/// with it, so it belongs in the plugin's `latency_key` while one is on.
pub const fn eq_resolution(id: u32) -> Param {
    list(id, EQ_RESOLUTION, "Stands out resolution", "Equaliser", &EQ_RESOLUTIONS, 1)
        .short("What stands out")
        .about("How finely bands that turn what stands out take the sound apart. Fine tells close notes apart and is later. Quick is sooner and catches short low notes")
}

/// How far ahead of the sound a band that follows the level hears. In
/// linear phase that is part of what it is late by, and as filters it is
/// all of it (`kit_dsp::Eq::hearing_ahead`).
pub const fn eq_ahead(id: u32) -> Param {
    list(id, EQ_AHEAD, "Hears ahead", "Equaliser", &AHEAD, 0)
        .short("They hear ahead by")
        .about("How far ahead bands that follow the level listen, so they have moved by the time a hit is heard. As filters, the sound is later by as much")
}

/// The latency of an equaliser by its two settings, each as a list's
/// index: nothing as filters, the length in linear phase. With an analog
/// phase it is `kit_dsp::EQ_ANALOG_WAIT` samples, whatever the rate, which
/// is not here.
pub const fn eq_latency_ms(phase: usize, length: usize) -> u32 {
    match phase {
        0 | EQ_ANALOG => 0,
        _ => EQ_LENGTHS_MS[if length < 5 { length } else { 4 }],
    }
}

/// `eq_latency_ms` with `eq_longest` too.
pub const fn eq_ms(phase: usize, length: usize, longest: bool) -> u32 {
    match eq_latency_ms(phase, length) {
        0 => 0,
        _ if longest => EQ_LONGEST_MS,
        ms => ms,
    }
}

/// What `eq_ms` gave as a render at Best has it, by `eq_render_length`: the
/// longer of the two, so a render is never less right than what was heard.
/// As filters there is no length to change.
pub const fn eq_render_ms(ms: u32, setting: usize) -> u32 {
    if ms == 0 || setting == 0 {
        return ms;
    }
    let last = EQ_RENDER_LENGTHS_MS.len();
    let asked = EQ_RENDER_LENGTHS_MS[if setting < last { setting } else { last } - 1];
    if asked > ms { asked } else { ms }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit_dsp::EqCurve;

    static EIGHT: [Param; 8 * EQ_BAND_SETTINGS] = eq_bands(EqSet::After, 300);

    #[test]
    fn a_slope_from_when_there_were_sixteen_is_where_it_was() {
        // A song has how far along the list its choice is and what that is
        // called, and automation only how far.
        let [row]: [Param; 1] = [eq_bands::<EQ_BAND_SETTINGS>(EqSet::Main, 0)[EQ_SLOPE]];
        for was in 0..16 {
            let norm = f64::from(was) / 15.0;
            assert_eq!(row.display(norm), format!("{} dB/oct", 6 * was + 6));
            assert!((row.normalized(f64::from(6 * was)) - norm).abs() < 1e-12);
        }
        assert_eq!(row.display(row.normalized(row.default)), "12 dB/oct");
        assert_eq!(row.display(row.normalized(27.0)), "33 dB/oct");
    }

    #[test]
    fn every_setting_of_a_band_is_with_its_band_in_a_hosts_list() {
        let later: [Vec<Param>; 10] = [
            eq_linears::<8>(EqSet::Before, 500).to_vec(),
            eq_mores::<{ 8 * EQ_MORE }>(EqSet::Before, 520).to_vec(),
            eq_stands::<8>(EqSet::Before, 560).to_vec(),
            eq_spreads::<8>(EqSet::Before, 570).to_vec(),
            eq_leans::<8>(EqSet::Before, 580).to_vec(),
            eq_stand_keys::<8>(EqSet::Before, 590).to_vec(),
            eq_flats::<8>(EqSet::Before, 600).to_vec(),
            eq_narrows::<8>(EqSet::Before, 610).to_vec(),
            eq_finds::<8>(EqSet::Before, 620).to_vec(),
            eq_ears::<{ 8 * EQ_EAR }>(EqSet::Before, 630).to_vec(),
        ];
        let ours = eq_bands::<{ 8 * EQ_BAND_SETTINGS }>(EqSet::Before, 100);
        let ours = ours.into_iter().chain(later.into_iter().flatten());
        let keys = (0..KEY_ROWS).filter(|k| *k != KEY_SIDE_AT).map(key_row);
        for row in ours.chain(keys) {
            // "Before, band 3 wall" is with "Before, band 3".
            let of = row.part;
            assert!(!of.is_empty() && row.title.starts_with(of), "{}", row.key);
            let rest = &row.title[of.len()..];
            assert!(rest.is_empty() || rest.starts_with(' '), "{}", row.key);
            assert_eq!(row.path(), format!("{}/{of}", row.group));
        }
        assert_eq!(key_row(KEY_SIDE_AT).path(), "Followed");
    }

    #[test]
    fn where_a_band_listens_is_read_in_the_order_the_kit_lists_it() {
        let rows: [Param; 2 * EQ_EAR] = eq_ears(EqSet::Main, 0);
        assert_eq!(rows[EQ_EAR + 3].key, "eq2_ear_place");
        let follows = kit_dsp::EqBand {
            dynamic: Some(kit_dsp::EqDynamic::default()),
            ..kit_dsp::EqBand::default()
        };
        // As they start it is the band it was.
        assert_eq!(follows.ears(|i| rows[i].default as f32, 0), follows);
        let set = [1.0, 250.0, 3.0, 5.0, 40.0];
        let heard = follows.ears(|i| set[i - EQ_EAR], EQ_EAR).dynamic.unwrap();
        assert_eq!((heard.listen_hz, heard.listen_q), (Some(250.0), Some(3.0)));
        assert_eq!(heard.listen_place, Some(kit_dsp::EqPlace::Side));
        assert_eq!(heard.share, 0.4);
        // And one that does not follow the level listens to nothing.
        let still = kit_dsp::EqBand::default();
        assert_eq!(still.ears(|i| set[i], 0), still);
    }

    #[test]
    fn what_came_after_the_bands_in_front_moved_none_of_them() {
        // The ids, and the order, songs were made with: seven settings
        // for each of six bands. What is newer is after all of them,
        // and starts at what there was before it.
        for k in 0..KEY_SIDE_AT {
            let (n, field) = (k / KEY_BAND_SETTINGS, k % KEY_BAND_SETTINGS);
            let want = KEY_IDS + n as u32 * EQ_BAND_IDS + field as u32;
            assert_eq!(key_row(k).id, want, "setting {k}");
        }
        let later: Vec<_> = (KEY_SIDE_AT..KEY_ROWS).map(key_row).collect();
        let keys: Vec<_> = later.iter().map(|p| p.key).collect();
        assert_eq!(
            keys,
            [
                "key_side",
                "key1_wall",
                "key2_wall",
                "key3_wall",
                "key4_wall",
                "key5_wall",
                "key6_wall"
            ]
        );
        for (k, row) in later.iter().enumerate() {
            assert_eq!(row.default, 0.0, "{}", row.key);
            assert!((0..KEY_SIDE_AT + k).all(|i| key_row(i).id != row.id));
        }
    }

    #[test]
    fn every_band_of_every_set_has_keys_and_ids_of_its_own() {
        for set in [EqSet::Main, EqSet::Before, EqSet::After] {
            let all: [Param; EQ_BANDS * EQ_BAND_SETTINGS] = eq_bands(set, 100);
            for (i, p) in all.iter().enumerate() {
                assert!(all[..i].iter().all(|q| q.id != p.id && q.key != p.key));
                assert!(!p.about.is_empty() && !p.title.is_empty(), "{}", p.key);
            }
        }
        let main: [Param; EQ_BAND_SETTINGS] = eq_bands(EqSet::Main, 0);
        let before: [Param; EQ_BAND_SETTINGS] = eq_bands(EqSet::Before, 0);
        assert!(main.iter().zip(&before).all(|(a, b)| a.key != b.key));
    }

    #[test]
    fn a_band_keeps_room_among_its_ids_for_a_setting_it_has_not_got_yet() {
        assert_eq!(EIGHT[0].id, 300);
        assert_eq!(EIGHT[EQ_BAND_SETTINGS - 1].id, 316);
        assert_eq!(EIGHT[EQ_BAND_SETTINGS].id, 320);
        assert_eq!(EIGHT[EQ_BAND_SETTINGS + EQ_HZ].key, "post2_hz");
        assert_eq!(
            EIGHT[EQ_BAND_SETTINGS + EQ_HZ].title,
            "After, band 2 frequency"
        );
        assert_eq!(EIGHT[EQ_BAND_SETTINGS + EQ_HZ].short, "Frequency");
    }

    #[test]
    fn a_band_starts_off_and_every_default_is_a_value_it_holds_exactly() {
        for p in EIGHT {
            // To the last bit: a host is told the default, and then
            // told the value, and the two must be one number.
            assert_eq!(p.plain(p.default_norm()), p.default, "{}", p.key);
        }
        assert_eq!(EIGHT[EQ_ON].default, 0.0);
        assert_eq!(EIGHT[EQ_FOLLOWS].default, 0.0);
        assert_eq!(EIGHT[EQ_BYPASS].default, 0.0);
    }

    #[test]
    fn a_band_has_a_bypass_that_is_not_whether_it_is_there() {
        let (on, bypass) = (EIGHT[EQ_ON], EIGHT[EQ_BYPASS]);
        assert_eq!((on.key, bypass.key), ("post1_on", "post1_bypass"));
        assert_eq!(bypass.title, "After, band 1 bypass");
        // It took an id the band had kept free: none moved for it.
        assert_eq!(bypass.id, on.id + 16);
        assert!(bypass.id < on.id + EQ_BAND_IDS);
    }

    #[test]
    fn a_render_takes_the_longer_of_its_length_and_the_one_set() {
        let length = eq_render_length(3);
        assert_eq!((length.key, length.default), ("eq_render_length", 0.0));
        assert_eq!(length.display(0.0), "As set");
        assert_eq!(length.display(1.0), "1.5 s");
        // What is set, the choice, and what a render has.
        for (ms, setting, want) in [
            (85, 0, 85),
            (85, 1, 170),
            (85, 4, 1500),
            (680, 1, 680),
            (680, 3, 680),
            (1500, 2, 1500),
            (0, 4, 0),
        ] {
            assert_eq!(eq_render_ms(ms, setting), want, "{ms} at {setting}");
        }
        for (n, ms) in EQ_RENDER_LENGTHS_MS.iter().enumerate() {
            assert_eq!(eq_render_ms(40, n + 1), *ms);
        }
    }

    #[test]
    fn each_band_can_say_whether_it_is_linear_and_a_render_can_ask_for_all() {
        let eight: [Param; 8] = eq_linears(EqSet::Main, 800);
        assert_eq!((eight[0].key, eight[0].id), ("eq1_linear", 800));
        assert_eq!((eight[7].key, eight[7].id), ("eq8_linear", 807));
        assert_eq!(eight[2].title, "Band 3 linear");
        // Off to begin with: a long filter each is not spent unasked.
        assert!(eight.iter().all(|p| p.default == 0.0));
        assert_eq!(eq_linear(EqSet::After, 0, 24).key, "post24_linear");
        let render = eq_render(9);
        assert_eq!(render.key, "eq_render");
        assert_eq!(render.default, 0.0);
        assert!(
            matches!(render.kind, crate::param::Kind::List(names) if names == ["Best", "As playing"])
        );
    }

    #[test]
    fn what_bands_gained_later_is_beside_them_and_nothing_until_it_is_set() {
        let two: [Param; 2 * EQ_MORE] = eq_mores(EqSet::Main, 840);
        let said: Vec<_> = two.iter().map(|p| (p.key, p.id)).collect();
        assert_eq!(
            said,
            [
                ("eq1_wall", 840),
                ("eq1_straight", 841),
                ("eq1_shelf", 842),
                ("eq2_wall", 843),
                ("eq2_straight", 844),
                ("eq2_shelf", 845),
            ]
        );
        assert_eq!(two[5].title, "Band 2 shelf width");
        let at = |i: usize| two[i].default as f32;
        for shape in [
            kit_dsp::EqShape::LowCut,
            kit_dsp::EqShape::Tilt,
            kit_dsp::EqShape::HighShelf,
        ] {
            let band = kit_dsp::EqBand {
                shape,
                ..kit_dsp::EqBand::default()
            };
            assert_eq!(band.with(at(0) > 0.5, at(1) > 0.5, at(2)), band);
        }
        let last: [Param; EQ_MORE * EQ_BANDS] = eq_mores(EqSet::After, 0);
        assert_eq!(last[EQ_MORE * EQ_BANDS - 1].key, "post24_shelf");
    }

    #[test]
    fn each_band_can_go_by_what_stands_out_and_none_does_to_begin_with() {
        let four: [Param; 4] = eq_stands(EqSet::Main, 920);
        assert_eq!((four[0].key, four[0].id), ("eq1_stands", 920));
        assert_eq!((four[3].key, four[3].id), ("eq4_stands", 923));
        assert_eq!(four[1].title, "Band 2 stands out");
        assert!(four.iter().all(|p| p.default == 0.0));
        assert_eq!(eq_stand(EqSet::After, 0, 24).key, "post24_stands");
        // And how far round it goes with it, which is none of it.
        let four: [Param; 4] = eq_spreads(EqSet::Main, 944);
        assert_eq!((four[3].key, four[3].id), ("eq4_spread", 947));
        assert_eq!(four[1].title, "Band 2 spread");
        assert!(four.iter().all(|p| p.default == 0.0));
        // And whether what is higher is reached sooner, which it is not.
        let four: [Param; 4] = eq_leans(EqSet::Main, 968);
        assert_eq!((four[3].key, four[3].id), ("eq4_lean", 971));
        assert_eq!(four[1].title, "Band 2 highs sooner");
        assert!(four.iter().all(|p| p.default == 0.0));
        // And whether the threshold goes on finding itself, which it does
        // not.
        let four: [Param; 4] = eq_finds(EqSet::Main, 1115);
        assert_eq!((four[3].key, four[3].id), ("eq4_finds", 1118));
        assert_eq!(four[1].title, "Band 2 finds its threshold");
        assert!(four.iter().all(|p| p.default == 0.0));
        // And whether it is the sidechain's that count, which they do not.
        let four: [Param; 4] = eq_stand_keys(EqSet::Main, 992);
        assert_eq!((four[3].key, four[3].id), ("eq4_stands_key", 995));
        assert_eq!(four[1].title, "Band 2 stands out by the key");
        assert!(four.iter().all(|p| p.default == 0.0));
        // And whether a bell is flat on top, which none is.
        let four: [Param; 4] = eq_flats(EqSet::Main, 1016);
        assert_eq!((four[3].key, four[3].id), ("eq4_flat", 1019));
        assert_eq!(four[1].title, "Band 2 flat top");
        assert!(four.iter().all(|p| p.default == 0.0));
        // And whether one narrows with its gain, which none does.
        let four: [Param; 4] = eq_narrows(EqSet::Main, 1041);
        assert_eq!((four[3].key, four[3].id), ("eq4_narrows", 1044));
        assert_eq!(four[1].title, "Band 2 narrows with gain");
        assert!(four.iter().all(|p| p.default == 0.0));
        // And whose circuit a shelf is, which is none's.
        let four: [Param; 4] = eq_curves(EqSet::Main, 1066);
        assert_eq!((four[3].key, four[3].id), ("eq4_curve", 1069));
        assert_eq!(four[1].title, "Band 2 curve");
        for (k, curve) in [
            EqCurve::Clean,
            EqCurve::Passive,
            EqCurve::Feedback,
            EqCurve::Console,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(EqCurve::of(k as f32), curve);
            assert_eq!(EQ_CURVES[k], format!("{curve:?}"));
            assert_eq!(EqCurve::chosen(k as f32, 0.0, 0.0), curve);
        }
        // And which other unit's, in its place, which is none's.
        let four: [Param; 4] = eq_hits(EqSet::Main, 1289);
        assert_eq!((four[3].key, four[3].id), ("eq4_sudden", 1292));
        assert_eq!(four[1].title, "Band 2 only hits");
        assert!(four.iter().all(|p| p.default == 0.0));
        let four: [Param; 4] = eq_units(EqSet::Main, 1140);
        assert_eq!((four[3].key, four[3].id), ("eq4_unit", 1143));
        assert_eq!(four[1].title, "Band 2 other unit");
        assert!(four.iter().all(|p| p.default == 0.0));
        let units = [EqCurve::Steady, EqCurve::Broad, EqCurve::Sliding];
        for (k, curve) in units.into_iter().enumerate() {
            assert_eq!(EqCurve::chosen(1.0, k as f32 + 1.0, 0.0), curve);
            assert_eq!(EQ_UNITS[k + 1], format!("{curve:?}"));
        }
        // And which further one's, in place of both. A place kept for a
        // later one is none of them.
        let four: [Param; 4] = eq_furthers(EqSet::Main, 1337);
        assert_eq!((four[3].key, four[3].id), ("eq4_further", 1340));
        assert_eq!(four[1].title, "Band 2 further unit");
        assert!(four.iter().all(|p| p.default == 0.0));
        for (k, name) in EQ_FURTHER.iter().enumerate().skip(1) {
            let curve = EqCurve::chosen(1.0, 2.0, k as f32);
            match name.starts_with("Kept") {
                true => assert_eq!(curve, EqCurve::Broad),
                false => assert_eq!(*name, format!("{curve:?}")),
            }
        }
        assert!(four.iter().all(|p| p.default == 0.0));
        // And how much gentler than 6 one is, which none is.
        let four: [Param; 4] = eq_gentles(EqSet::Main, 1090);
        assert_eq!((four[3].key, four[3].id), ("eq4_gentle", 1093));
        assert_eq!(four[1].title, "Band 2 gentler slope");
        assert!(four.iter().all(|p| p.default == 0.0));
        for (k, says) in EQ_GENTLE.iter().enumerate().skip(1) {
            let slope = kit_dsp::eq_gentle(k as f32).unwrap();
            assert_eq!(*says, format!("{slope} dB/oct"));
        }
        assert_eq!(kit_dsp::eq_gentle(0.0), None);
        // And whether a shelf is as steep as it says, which none is.
        assert_eq!(eq_steep(1065).default, 0.0);
    }

    #[test]
    fn two_lists_of_settings_join_in_order() {
        let own = [crate::mix(1), crate::bypass(2)];
        let all: [Param; 2 + 8 * EQ_BAND_SETTINGS] = joined(own, EIGHT);
        assert_eq!(all[0].key, "mix");
        assert_eq!(all[2].key, "post1_on");
        assert_eq!(all[all.len() - 1].key, "post8_bypass");
    }

    #[test]
    fn a_band_has_a_meter_of_how_far_it_has_moved() {
        let moves: [Param; 8] = eq_moves(EqSet::Before, 900);
        assert_eq!(moves[7].key, "pre8_moved");
        assert_eq!(moves[7].id, 907);
        assert!(
            moves
                .iter()
                .all(|p| p.read_only() && matches!(p.kind, crate::Kind::Fraction))
        );
    }

    #[test]
    fn a_mixed_phase_can_be_shorter_than_a_linear_one() {
        for (ms, mixed, setting, want) in [
            (85, true, 0, 85),
            (85, true, 1, 1),
            (1500, true, 5, 20),
            (85, true, 9, 20),
            (85, false, 1, 85),
            (0, true, 1, 0),
        ] {
            assert_eq!(
                eq_mixed_ms(ms, mixed, setting),
                want,
                "{ms} {mixed} {setting}"
            );
        }
        let scale = eq_scale(4);
        assert_eq!(scale.default, 100.0);
        assert_eq!(scale.display(0.0), "-100 %");
        let row = eq_mixed_length(3);
        assert_eq!((row.default, row.display(1.0)), (0.0, "20 ms".to_owned()));
    }

    #[test]
    fn linear_phase_is_late_by_its_length_and_filters_by_nothing() {
        assert_eq!(eq_latency_ms(0, 3), 0);
        assert_eq!(eq_latency_ms(EQ_ANALOG, 3), 0);
        assert_eq!(eq_latency_ms(EQ_LINEAR_PHASE, 1), 85);
        assert_eq!(eq_latency_ms(EQ_LINEAR_PHASE, 9), 680);
        assert_eq!(eq_ms(EQ_LINEAR_PHASE, 1, false), 85);
        assert_eq!(eq_ms(EQ_LINEAR_PHASE, 1, true), 1500);
        assert_eq!(eq_ms(0, 1, true), 0);
        assert_eq!(eq_ms(EQ_ANALOG, 1, true), 0);
        // The ends of the list are what they were when it was of two.
        assert_eq!(eq_phase(3).index(0.0), 0);
        assert_eq!(eq_phase(3).index(1.0), EQ_LINEAR_PHASE);
        assert_eq!(eq_phase(3).display(0.5), "Analog");
        // Every band is, unless a pitch is chosen.
        let from = eq_linear_from(3);
        assert_eq!(eq_linear_from_hz(from.default as usize), None);
        assert_eq!(from.display(1.0), "8 kHz");
        assert_eq!(eq_linear_from_hz(from.index(1.0)), Some(8000.0));
        assert_eq!(eq_linear_from_hz(2), Some(500.0));
    }
}
