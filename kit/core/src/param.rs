//! One row of a plugin's spec: a setting the host can automate, or a
//! meter it can only read. Hosts and the editor deal in normalized
//! values, 0 to 1; `plain` is the value in the setting's own terms.

use crate::{level, typed};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// One of a few named choices. A toggle is a list of Off and On.
    List(&'static [&'static str]),
    /// A number from `lo` to `hi` in steps of `step` (0 for any), shown
    /// with `decimals` and `unit`. A `skew` over 1 gives the low end
    /// more of the travel, as a frequency wants.
    Range {
        lo: f64,
        hi: f64,
        step: f64,
        decimals: usize,
        unit: &'static str,
        skew: f64,
    },
    /// A meter: a level along `level::to_fraction`. Read-only. An
    /// editor is told it past 1 where the sound is past full scale; a
    /// host, to which it is a parameter, never is.
    Level,
    /// A meter: any fraction the plugin reports. Read-only.
    Fraction,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Param {
    /// The host's id: never reused or renumbered once a build has
    /// shipped, since hosts save automation by it.
    pub id: u32,
    /// What the editor, the scenes and the docs call it.
    pub key: &'static str,
    pub title: &'static str,
    pub short: &'static str,
    /// Where the editor puts it.
    pub group: &'static str,
    /// Which of several alike in that group it belongs to, one band of
    /// an equaliser or one point of many, for a host to list by. Empty
    /// where there is one of everything.
    pub part: &'static str,
    /// One line on what it does, for the editor and the manual.
    pub about: &'static str,
    pub kind: Kind,
    /// The default, in the setting's own terms.
    pub default: f64,
    /// What it was before there was such a setting, where that is not
    /// its default (`Param::before`).
    pub before: Option<f64>,
    /// For a range: what it is called at its lowest value, where that
    /// is not a number but the thing being off. Empty for none.
    pub floor: &'static str,
    /// For a level meter: whether it is a gain, which is news when it
    /// falls (`Param::dips`).
    pub dips: bool,
}

const OFF_ON: [&str; 2] = ["Off", "On"];

/// A number from `lo` to `hi`, any value between, shown to 2 places.
pub const fn range(
    id: u32,
    key: &'static str,
    title: &'static str,
    group: &'static str,
    (lo, hi, default): (f64, f64, f64),
    unit: &'static str,
) -> Param {
    let kind = Kind::Range {
        lo,
        hi,
        step: 0.0,
        decimals: 2,
        unit,
        skew: 1.0,
    };
    Param {
        id,
        key,
        title,
        short: title,
        group,
        part: "",
        about: "",
        kind,
        default,
        floor: "",
        dips: false,
        before: None,
    }
}

/// One of `choices`, starting at `default`.
pub const fn list(
    id: u32,
    key: &'static str,
    title: &'static str,
    group: &'static str,
    choices: &'static [&'static str],
    default: usize,
) -> Param {
    Param {
        id,
        key,
        title,
        short: title,
        group,
        part: "",
        about: "",
        kind: Kind::List(choices),
        default: default as f64,
        floor: "",
        dips: false,
        before: None,
    }
}

pub const fn toggle(
    id: u32,
    key: &'static str,
    title: &'static str,
    group: &'static str,
    on: bool,
) -> Param {
    list(id, key, title, group, &OFF_ON, on as usize)
}

/// The key of the setting that is the plugin's own bypass.
pub const BYPASS: &str = "bypass";

/// The plugin's own bypass: Off, On. While it is on the runner fades
/// to the sound coming in, and both formats tell the host that this is
/// the bypass, so the host's own button and the plugin's are one.
pub const fn bypass(id: u32) -> Param {
    toggle(id, BYPASS, "Bypass", "", false).about("Passes the sound through unchanged")
}

/// The key of the setting that blends the effect with the sound that
/// came in.
pub const MIX: &str = "mix";

/// The key of the setting that holds how loud the sound goes out to how
/// loud it came in.
pub const MATCH: &str = "match";

/// How much of what goes out is the effect, 0 to 100%: every effect
/// it makes sense for has one, with this key, so a person finds it in
/// the same place and by the same name. The plugin does the blending,
/// since only it knows what its dry signal is.
pub const fn mix(id: u32) -> Param {
    range(id, MIX, "Mix", "Output", (0.0, 100.0, 100.0), "%")
        .decimals(0)
        .about("How much of what goes out is the effect, against the sound that came in")
}

/// The key of the count of bands the Mix is set by.
pub const BANDS: &str = "bands";
/// How many settings a mix by band is: the count, five borders and
/// six mixes, in that order, which is the order `kit_dsp::BandMix`
/// reads them in.
pub const BAND_SETTINGS: usize = 12;

const BORDER_KEYS: [&str; 5] = ["border_1", "border_2", "border_3", "border_4", "border_5"];
const BORDER_TITLES: [&str; 5] = ["Border 1", "Border 2", "Border 3", "Border 4", "Border 5"];
const BORDER_STARTS: [f64; 5] = [120.0, 500.0, 2000.0, 6000.0, 12_000.0];
const BAND_KEYS: [&str; 6] = ["mix_1", "mix_2", "mix_3", "mix_4", "mix_5", "mix_6"];
const BAND_TITLES: [&str; 6] = [
    "Band 1 mix",
    "Band 2 mix",
    "Band 3 mix",
    "Band 4 mix",
    "Band 5 mix",
    "Band 6 mix",
];

/// How many bands the Mix is set by, 1 to 6: an effect with a Mix has
/// this and the eleven settings after it (`band_border` 1 to 5, then
/// `band_mix` 1 to 6), with these keys. One band is the plain Mix,
/// with no latency. More, and each band of the spectrum has a mix of
/// its own, at the price of latency that follows the bands
/// (`docs/multiband.md`). `kit_dsp::Bands` does the work; the
/// editor's place for it is the sheet the button beside Mix opens.
pub const fn band_count(id: u32) -> Param {
    range(id, BANDS, "Bands", "Mix by band", (1.0, 6.0, 1.0), "")
        .step(1.0)
        .decimals(0)
        .about("How many bands the Mix is set by. One is the plain Mix, with no latency")
}

/// Where band `n` ends and the next begins, `n` from 1 to 5.
pub const fn band_border(id: u32, n: usize) -> Param {
    range(
        id,
        BORDER_KEYS[n - 1],
        BORDER_TITLES[n - 1],
        "Mix by band",
        (25.0, 20_000.0, BORDER_STARTS[n - 1]),
        "Hz",
    )
    .skew(3.0)
    .step(1.0)
    .decimals(0)
    .about("Where one band of the Mix ends and the next begins")
}

/// The mix of band `n`, from 1 to 6, counted from the bottom.
pub const fn band_mix(id: u32, n: usize) -> Param {
    range(
        id,
        BAND_KEYS[n - 1],
        BAND_TITLES[n - 1],
        "Mix by band",
        (0.0, 100.0, 100.0),
        "%",
    )
    .decimals(0)
    .about("How much of this band is the effect, against the sound that came in")
}

/// The key of the setting that says how the bands are told apart.
pub const BAND_SPLIT: &str = "band_split";
/// Its id: the kit's, which no plugin may use.
pub const BAND_SPLIT_ID: u32 = 0x0055_0000;

/// How the bands of a mix by band are told apart: in linear phase, which
/// leaves the sound that came in as it was and has latency, or with none,
/// which turns the phase of the whole sound round each border. The kit adds
/// it to every plugin with `band_count`, after the plugin's own settings, so
/// none lists it; `mix_by_band` reads it with the rest.
pub(crate) const fn band_split() -> Param {
    list(
        BAND_SPLIT_ID,
        BAND_SPLIT,
        "Band split",
        "Mix by band",
        &["Linear phase", "No latency"],
        0,
    )
    .about("How the bands of the Mix are told apart. Linear phase leaves the sound that came in untouched and adds latency. No latency turns the phase of the whole sound round each border, and its borders slope at 24 dB an octave")
}

/// Level matching, Off or On: every effect it makes sense for has one,
/// with this key. On, how loud it goes out is held to how loud it came
/// in, so a change is judged by its tone. `kit_dsp::Match` does the
/// work in the plugin's `process`, before its output trim; the header
/// shows it beside the bypass.
pub const fn level_match(id: u32) -> Param {
    toggle(id, MATCH, "Match", "Output", false).about(
        "Holds how loud it goes out to how loud it came in, so a change is heard as tone, not as louder",
    )
}

/// A gain worked out from an equaliser's bands and not from the sound, Off
/// or On, with this key: it takes back at once what they add to how loud a
/// sound is on average. `kit_dsp::EqMakeUp` works it out, and the plugin
/// turns what comes out of the bands by it before `Match` measures that, so
/// the two can both be on.
pub const fn auto_gain(id: u32) -> Param {
    toggle(id, "auto_gain", "Auto gain", "Output", false).about(
        "Turns the sound by as much as the bands make it louder or quieter, worked out from the bands as they are set. It is there at once and never moves with the sound; Match measures, and is nearer for the sound that is playing",
    )
}

/// The same for one of two equalisers either side of what a plugin does. Each
/// has its own, since what goes in is one sound and what comes out another;
/// `kit_dsp::EqAutoGain` plays it. The page has it where that one is open.
pub const fn auto_gain_of(set: crate::EqSet, id: u32) -> Param {
    use crate::EqSet;
    let (key, title, group) = match set {
        EqSet::Before => ("pre_auto_gain", "Before, auto gain", "Equaliser before"),
        EqSet::After => ("post_auto_gain", "After, auto gain", "Equaliser after"),
        _ => panic!("one of two either side has it"),
    };
    toggle(id, key, title, group, false).short("Auto gain").about(
        "Turns what this equaliser gives by as much as its bands make it louder or quieter, worked out from the bands as they are set. So a change is heard as tone, and the sound itself is left alone",
    )
}

/// How many octaves a sound is told in for that gain to go by it, the first
/// round 31 Hz and the last round 16 kHz.
pub const HEARD_OCTAVES: usize = 10;
/// How many settings that is: for each octave how much there is, and then
/// for each how much of it the two sides share.
pub const HEARD: usize = 2 * HEARD_OCTAVES;

// Each octave's two keys and two names.
const HEARD_AT: [[&str; 4]; HEARD_OCTAVES] = [
    [
        "heard_31",
        "heard_mid_31",
        "Sound at 31 Hz",
        "Middle at 31 Hz",
    ],
    [
        "heard_63",
        "heard_mid_63",
        "Sound at 63 Hz",
        "Middle at 63 Hz",
    ],
    [
        "heard_125",
        "heard_mid_125",
        "Sound at 125 Hz",
        "Middle at 125 Hz",
    ],
    [
        "heard_250",
        "heard_mid_250",
        "Sound at 250 Hz",
        "Middle at 250 Hz",
    ],
    [
        "heard_500",
        "heard_mid_500",
        "Sound at 500 Hz",
        "Middle at 500 Hz",
    ],
    [
        "heard_1k",
        "heard_mid_1k",
        "Sound at 1 kHz",
        "Middle at 1 kHz",
    ],
    [
        "heard_2k",
        "heard_mid_2k",
        "Sound at 2 kHz",
        "Middle at 2 kHz",
    ],
    [
        "heard_4k",
        "heard_mid_4k",
        "Sound at 4 kHz",
        "Middle at 4 kHz",
    ],
    [
        "heard_8k",
        "heard_mid_8k",
        "Sound at 8 kHz",
        "Middle at 8 kHz",
    ],
    [
        "heard_16k",
        "heard_mid_16k",
        "Sound at 16 kHz",
        "Middle at 16 kHz",
    ],
];

/// The sound `auto_gain` goes by, ids counting up from `first_id`: how much
/// more of it there is at each octave than music has on average, and then
/// how much of that is in what its two sides share. As they start they are
/// music's average. The editor sets them all at once from what it hears,
/// they go with the song, and no preset moves them
/// (`kit_dsp::EqMakeUp::goes_by`).
pub const fn auto_gain_heard(first_id: u32) -> [Param; HEARD] {
    let mut out = [auto_gain(first_id); HEARD];
    let mut k = 0;
    while k < HEARD_OCTAVES {
        let [much, middle, much_title, middle_title] = HEARD_AT[k];
        out[k] = range(
            first_id + k as u32,
            much,
            much_title,
            "Output",
            (-60.0, 20.0, 0.0),
            "dB",
        )
        .decimals(1)
        .part("Auto gain")
        .about(
            "How much more there is here than music has on average, in the sound Auto gain goes by. By this sound sets it",
        );
        out[HEARD_OCTAVES + k] = range(
            first_id + (HEARD_OCTAVES + k) as u32,
            middle,
            middle_title,
            "Output",
            (0.0, 100.0, 80.0),
            "%",
        )
        .decimals(0)
        .part("Auto gain")
        .about(
            "How much of what is here is in the middle, in the sound Auto gain goes by. By this sound sets it",
        );
        k += 1;
    }
    out
}

// ---- settings every plugin of a kind shares, so they mean the same
// thing and sit in the same place everywhere

const fn share(id: u32, key: &'static str, title: &'static str, group: &'static str) -> Param {
    range(id, key, title, group, (0.0, 100.0, 0.0), "%").decimals(0)
}

/// Mid and side, for any effect that works on them apart: one control
/// that turns the other half down, and a solo for each. The work is
/// `kit_dsp::MidSide`.
pub const fn balance(id: u32) -> Param {
    range(
        id,
        "balance",
        "Balance",
        "Output",
        (-100.0, 100.0, 0.0),
        "%",
    )
    .decimals(0)
    .about("Toward the middle or the sides: the other is turned down, neither is turned up")
}

pub const fn listen(id: u32) -> Param {
    list(
        id,
        "listen",
        "Listen",
        "Output",
        &["Both", "Mid", "Side"],
        0,
    )
    .about("Hear both, the middle alone, or the sides alone")
}

/// The same with the left and the right by themselves as well, for a plugin
/// whose settings can be each side's own. After the rest, so that a project
/// from before has what it had. `kit::listened` is what each side is then
/// times.
pub const fn listen_sides(id: u32) -> Param {
    list(
        id,
        "listen",
        "Listen",
        "Output",
        &["Both", "Mid", "Side", "Left", "Right"],
        0,
    )
    .about("Hear both, the middle, the sides, the left or the right alone")
}

/// What the left and the right are times for `listen_sides`: both all there
/// but for the one that is not listened to. The middle and the sides are
/// `kit_dsp::MidSide`'s.
pub fn listened(listen: usize) -> [f32; 2] {
    [
        f32::from(u8::from(listen != 4)),
        f32::from(u8::from(listen != 3)),
    ]
}

/// A guard for bass on the sides, for any effect that works on the
/// middle and the sides: below this the sides are taken away, so the
/// low end is in the middle and survives mono and a cutting lathe.
/// Off at its lowest. The work is `kit_dsp::SideCut`, which gives the
/// middle the same turn of phase (`docs/mid-side.md`); the editor's
/// place for it is the Stereo sheet (`stereo` in the page).
pub const fn sides_from(id: u32) -> Param {
    range(
        id,
        SIDES_FROM,
        "Sides from",
        "Output",
        (0.0, 300.0, 0.0),
        "Hz",
    )
    .step(5.0)
    .decimals(0)
    .floor("Off")
    .about("Below this the sides are taken away, so the bass is in the middle alone")
}

/// The key of the guard for bass on the sides.
pub const SIDES_FROM: &str = "sides_from";

/// How fast the guard falls: what it was before there was a choice,
/// twice as fast, or four times. The middle is turned to match either way
/// (`kit_dsp::MidSide::guard`). Every plugin with the guard has it, and
/// the page's place for it is beside the guard in the Stereo sheet.
/// Three choices for good: a list is saved as how far along it is, so one
/// more would move what songs hold.
pub const fn sides_slope(id: u32) -> Param {
    list(
        id,
        SIDES_SLOPE,
        "Sides slope",
        "Output",
        &["12 dB/oct", "24 dB/oct", "48 dB/oct"],
        0,
    )
    .about("How fast the sides fall away below Sides from")
}

/// The key of how fast that guard falls.
pub const SIDES_SLOPE: &str = "sides_slope";

/// How much of the bass the guard takes from the sides is put into the
/// middle: at 100% the bass is as strong over both speakers as it was
/// before the guard, wherever it stood, and a bass that is opposite on
/// the two sides, which one speaker alone would lose, is kept
/// (`kit_dsp::MidSide::make_up`). At none, where it starts, nothing is
/// done. Every plugin with the guard has it, and the page's place for it
/// is beside the guard in the Stereo sheet.
pub const fn sides_makeup(id: u32) -> Param {
    range(
        id,
        SIDES_MAKEUP,
        "Sides makeup",
        "Output",
        (0.0, 200.0, 0.0),
        "%",
    )
    .step(1.0)
    .decimals(0)
    .about("How much of the bass taken from the sides goes into the middle")
}

/// The key of how much of what that guard takes the middle gets.
pub const SIDES_MAKEUP: &str = "sides_makeup";

/// How much of the bass on the sides the guard takes: all of it, where it
/// starts and what every song from before it has, or part of it, so that
/// the sides under the corner are turned down that far and are still
/// there (`kit_dsp::MidSide::take`). Every plugin with the guard has it,
/// and the page's place for it is beside the guard in the Stereo sheet.
pub const fn sides_taken(id: u32) -> Param {
    range(
        id,
        SIDES_TAKEN,
        "Sides taken",
        "Output",
        (0.0, 100.0, 100.0),
        "%",
    )
    .step(1.0)
    .decimals(0)
    .about("How much of the bass on the sides is taken: all of it, or turned down part of the way")
}

/// The key of how much that guard takes.
pub const SIDES_TAKEN: &str = "sides_taken";

/// Where the guard sits when that is past where `sides_from` ends. A
/// range is saved as how far along it is, so the one that shipped could
/// not be made longer without moving every corner that songs hold. The
/// page shows the two as one; `sides_corner` is where the guard is.
pub const fn sides_higher(id: u32) -> Param {
    range(
        id,
        SIDES_HIGHER,
        "Sides from, higher",
        "Output",
        (0.0, 20_000.0, 0.0),
        "Hz",
    )
    .skew(4.0)
    .step(10.0)
    .decimals(0)
    .floor("Off")
    .about("Sides from, for a corner over 300 Hz. Off, and Sides from says where it is")
}

/// The key of that.
pub const SIDES_HIGHER: &str = "sides_higher";

/// The guard's corner by the two settings that say it: the higher, so
/// that neither jumps as one is left for the other.
pub fn sides_corner(from: f32, higher: f32) -> f32 {
    from.max(higher)
}

/// How an effect that widens makes the sides out of the middle, for
/// `kit_dsp::Widen`, whose `BY_SMEAR`, `BY_PITCH` and `BY_ECHO` these
/// are, in that order. Every way keeps every pitch at its own level and
/// is gone in mono. A plugin's place for it is beside its Spread, as a
/// menu. Three
/// choices for good: a list is saved as how far along it is, so one more
/// would move what is saved.
pub const fn sides_by(id: u32) -> Param {
    list(id, SIDES_BY, "Sides by", "Width", &["Smear", "Pitch", "Echo"], 0).about(
        "How the sides are made: smeared in time, parted by pitch so that hits stay tight, or one echo",
    )
}

/// The key of that choice.
pub const SIDES_BY: &str = "sides_by";

/// What `sides_further` chooses between, the first being whatever
/// `sides_by` says. The rest are for ways to come: a list that has shipped
/// cannot grow, so this one has room in it. A place kept is the first
/// one's until then, and the page offers none of them.
pub const SIDES_FURTHER: [&str; 8] = [
    "As Sides by",
    "Turn",
    "Room",
    "Kept for later 1",
    "Kept for later 2",
    "Kept for later 3",
    "Kept for later 4",
    "Kept for later 5",
];

/// A further way to make the sides, in place of what `sides_by` says, for
/// `kit_dsp::widen_by`. The page has one menu for the two (`sidesBy`), and
/// a plugin that has the one has the other.
pub const fn sides_further(id: u32) -> Param {
    list(id, "sides_further", "Sides by, further", "Width", &SIDES_FURTHER, 0)
        .short("Further way")
        .about("A further way to make the sides, in place of what Sides by says: a quarter turn, as wide at every pitch and with no time in it, or the walls of a small room")
}

/// For an effect steered by how still what it hears is standing
/// (`kit_dsp::StillPitch`): whether it listens for one note or for all
/// that sound at once. The choices are `HEARS_ONE` and `HEARS_CHORDS`, in
/// that order. The editor's place for it, and for `struck`, is its foot,
/// beside In rests (`stands` in the page's kit).
pub const fn hears(id: u32) -> Param {
    list(id, HEARS, "Hears", "Stillness", &["One note", "Chords"], 0).about(
        "One note is told by its pitch. Chords are held while most of what sounds stays where it is",
    )
}

/// The key of that choice.
pub const HEARS: &str = "hears";

/// With it, whether a note struck again on the pitch it had is one held
/// on or one that starts again, and how much louder it must come for that:
/// `kit_dsp::STRIKES_DB`, in its order.
pub const fn struck(id: u32) -> Param {
    list(
        id,
        STRUCK,
        "Struck again",
        "Stillness",
        &["Holds on", "12 dB", "6 dB", "3 dB"],
        0,
    )
    .about(
        "How much louder than it had been a note must come to count as a new one on the same pitch",
    )
}

/// The key of that choice.
pub const STRUCK: &str = "struck";

/// For an effect with a sidechain (`Plugin::KEY_IN`): whether what it
/// follows is its own input or the sidechain. Off by default, since a
/// host hands an unrouted sidechain over as silence.
pub const fn key(id: u32) -> Param {
    toggle(id, "key", "Sidechain", "Input", false)
        .about("Follows the track routed to the sidechain in place of its own sound")
}

/// The key of the setting that says which part of it is followed.
pub const KEY_OF: &str = "key_of";
/// The keys of the two edges of what is followed.
pub const KEY_FROM: &str = "key_from";
pub const KEY_TO: &str = "key_to";
/// The key of the switch that plays what is followed.
pub const KEY_HEAR: &str = "key_hear";

/// With `key`, for an effect each side of which follows its own:
/// which part of what it follows it listens to, all of it, its
/// middle or its sides. The choices are `kit_dsp::Follow`'s, in its
/// order. The editor's place for it, and for the three settings
/// after it, is the Sidechain sheet (`follows` in the page).
pub const fn key_of(id: u32) -> Param {
    list(
        id,
        KEY_OF,
        "Part followed",
        "Input",
        &["Stereo", "Middle", "Sides"],
        0,
    )
    .about("Which part of what it follows the effect listens to")
}

/// As `key_of`, for an effect that follows one sound: the middle or
/// the sides, which are `kit_dsp::OF_MIDDLE` and the one after it.
pub const fn key_half(id: u32) -> Param {
    list(
        id,
        KEY_OF,
        "Part followed",
        "Input",
        &["Middle", "Sides"],
        0,
    )
    .about("Which half of what it follows the effect listens to")
}

/// The low edge of what is followed: under it the effect hears
/// nothing, 24 dB an octave. At its lowest it is off.
pub const fn key_from(id: u32) -> Param {
    range(
        id,
        KEY_FROM,
        "Followed from",
        "Input",
        (20.0, 20_000.0, 20.0),
        "Hz",
    )
    .skew(4.0)
    .decimals(0)
    .about("Under this the effect does not listen. The sound itself is not filtered")
}

/// The high edge of what is followed. At its highest it is off.
pub const fn key_to(id: u32) -> Param {
    range(
        id,
        KEY_TO,
        "Followed to",
        "Input",
        (20.0, 20_000.0, 20_000.0),
        "Hz",
    )
    .skew(4.0)
    .decimals(0)
    .about("Over this the effect does not listen. The sound itself is not filtered")
}

/// Plays what the effect follows in place of what it makes, for
/// setting the three above by ear. For hearing with, like Listen:
/// not a part of the sound.
pub const fn key_hear(id: u32) -> Param {
    toggle(id, KEY_HEAR, "Hear followed", "Input", false)
        .about("Plays what the effect follows, in place of what it makes")
}

/// The two levels a plugin that bends the sound is worked by, which
/// the editor shows as one knob of two rings (`levels` in the page):
/// how hard the sound goes in, how loud it comes out, and whether the
/// two move as one. The link is the editor's: with it on, a move of
/// one in the editor moves the other the same amount the other way.
/// A host that automates one moves that one alone. A plugin that has
/// shipped an output of its own keeps it, with its id and its range:
/// the knob goes by the keys `gain_in` and `output`. (`input` is the
/// key of the meter beside it, in every plugin that has one.)
pub const fn input_level(id: u32) -> Param {
    range(id, "gain_in", "Input", "Level", (-24.0, 24.0, 0.0), "dB")
        .decimals(1)
        .about("How hard the sound is pushed in, before anything else")
}

pub const fn output_level(id: u32) -> Param {
    range(id, "output", "Output", "Level", (-24.0, 24.0, 0.0), "dB")
        .decimals(1)
        .about("Level after everything else")
}

/// Whether what goes out is upside down: every push a pull. By itself
/// nothing is heard of it, and against another microphone on the same thing
/// it can be the difference between thin and full. `sides_out` has what each
/// side is then times.
pub const fn polarity(id: u32) -> Param {
    toggle(id, "polarity", "Invert", "Level", false).about(
        "Turns what goes out upside down. Heard only against the same sound from somewhere else, which can come out fuller or thinner for it",
    )
}

/// Which side what goes out leans to: the other is turned down, to nothing
/// at the end.
pub const fn pan(id: u32) -> Param {
    range(id, "pan", "Pan", "Level", (-100.0, 100.0, 0.0), "%")
        .decimals(0)
        .about("Toward the left or the right: the other side is turned down")
}

/// What the left and the right are each times for those two settings.
pub fn sides_out(pan: f32, inverted: bool) -> [f32; 2] {
    let by = (pan / 100.0).clamp(-1.0, 1.0);
    let way = if inverted { -1.0 } else { 1.0 };
    [way * (1.0 - by.max(0.0)), way * (1.0 + by.min(0.0))]
}

pub const fn level_link(id: u32) -> Param {
    toggle(id, "level_link", "Link levels", "Level", true)
        .about("Input and output move as one in the editor: one up, the other down by the same")
}

/// For a plugin that bends the sound (`docs/quality.md`): how many
/// times the sample rate the bend runs at while playing, and what
/// happens when the host renders to a file. `quality` reads the two.
pub const fn oversampling(id: u32) -> Param {
    list(
        id,
        "oversampling",
        "Oversampling",
        "Quality",
        &["Auto", "Off", "2x", "4x", "8x", "16x"],
        0,
    )
    .about("How many times the rate the bend runs at while playing. Auto spends it only where it would be heard")
}

/// Which filters a bend runs between while playing
/// (`kit_dsp::Filters`): those with no turn of phase, where it starts, or
/// the soonest there are, for playing through it. A render has the time
/// and never gets those. How late the plugin is hangs on it, so it is
/// read in `settle` and is a part of `latency_key`.
pub const fn filters(id: u32) -> Param {
    list(
        id,
        FILTERS,
        "Filters",
        "Quality",
        &["In step", "Least delay"],
        0,
    )
    .about("Least delay is for playing through it live: 5 samples late while playing. The very top of what it adds is turned in phase for that. A render never needs it")
}

/// The key of which filters those are.
pub const FILTERS: &str = "filters";

pub const fn render_quality(id: u32) -> Param {
    list(
        id,
        "render",
        "When rendering",
        "Quality",
        &["Best", "As playing", "Off", "2x", "4x", "8x", "16x"],
        0,
    )
    .about("What a render to a file gets. Best is the highest rate and the finest of everything, whatever it costs")
}

/// For a plugin that makes anything cheaper while playing, at a cost
/// to the sound however small: what a render to a file gets. At Best,
/// its default, the full path; at As playing, what is heard. The
/// owner's standing rule (`docs/quality.md`): such a plugin ships this
/// and takes the full path in a render. A plugin that bends the sound
/// has `render_quality`, whose first two choices are these.
pub const fn render_best(id: u32) -> Param {
    list(
        id,
        "render",
        "When rendering",
        "Quality",
        &["Best", "As playing"],
        0,
    )
    .about("What a render to a file gets. Best takes the full path for all this plugin makes cheaper while playing")
}

/// Whether a host's render takes the full path, from `render_best`'s
/// choice (or `render_quality`'s).
pub const fn renders_best(render: usize, rendering: bool) -> bool {
    rendering && render == 0
}

/// For a plugin whose full path is something other than a rate
/// (which `oversampling` already lets a person play at): what is
/// heard while playing. Light is what the plugin makes cheap for
/// playing; As rendered is the full path a render at Best takes,
/// played, however late and however heavy, so that what a render
/// will be can be heard before it is made. Light is where it starts.
pub const fn play_best(id: u32) -> Param {
    list(
        id,
        "played",
        "When playing",
        "Quality",
        &["Light", "As rendered"],
        0,
    )
    .about("What you hear while playing. Light is made cheap for the processor. As rendered is what a render at Best gets, whatever it costs and however late, so it can be heard before it is made")
}

/// Whether the full path is taken: in a render that `renders_best`,
/// and while playing or rendering alike when `play_best` asks for it,
/// so that a render is then what was played.
pub const fn takes_best(render: usize, rendering: bool, played: usize) -> bool {
    played == 1 || renders_best(render, rendering)
}

/// For a plugin that is the last thing before a file, a mastering
/// limiter above all: the word length it dithers to, last of all, or
/// Off (`kit_dsp::Dither`). A plugin with it holds whatever ceiling it
/// has lower by the dither's headroom, so the ceiling holds with the
/// dither in.
pub const fn dither(id: u32) -> Param {
    list(
        id,
        "dither",
        "Dither",
        "Dither",
        &["Off", "24 bits", "22 bits", "20 bits", "18 bits", "16 bits"],
        0,
    )
    .about("Last of all, rounds to the word length of the file being made, with a little hiss so the quietest sound is kept and not cut into steps. Off for a file of 32 bits")
}

/// How `dither`'s hiss is shaped (`kit_dsp::DitherShape`): Flat, Gentle
/// or Strong, Strong by default.
pub const fn dither_shape(id: u32) -> Param {
    list(
        id,
        "dither_shape",
        "Shape",
        "Dither",
        &["Flat", "Gentle", "Strong"],
        2,
    )
    .about("How far the dither's hiss is moved to where the ear hears least, worked out for the session's rate. Flat leaves it even")
}

/// The word length `dither`'s choice stands for, or none for Off.
pub const fn dither_bits(choice: usize) -> Option<u32> {
    match choice {
        0 => None,
        1 => Some(24),
        2 => Some(22),
        3 => Some(20),
        4 => Some(18),
        _ => Some(16),
    }
}

/// The four ways a ceiling is held (`kit_dsp::Held`). Light is a gain
/// that looks ahead. The other three are the least change that holds
/// it, at a tenth, a third and all of its work.
pub const HELD_WAYS: [&str; 4] = ["Light", "Fair", "Fine", "Pristine"];
pub const HELD_LIGHT: usize = 0;
pub const HELD_PRISTINE: usize = 3;

/// Which of `HELD_WAYS` holds the ceiling: what is played, and in a
/// render the file's own where it does not follow.
pub const fn held_way(rendering: bool, playing: usize, follows: bool, file: usize) -> usize {
    if rendering && !follows { file } else { playing }
}

/// For a plugin that holds a ceiling: where it is. The key is the
/// output's, so it is the outer ring of the level knob.
pub const fn ceiling(id: u32) -> Param {
    range(id, "output", "Ceiling", "Ceiling", (-24.0, 0.0, 0.0), "dB")
        .step(0.1)
        .decimals(1)
        .about("Nothing goes past it, between the samples either with true peak on")
}

pub const fn ceiling_ahead(id: u32) -> Param {
    range(id, "ahead", "Ahead", "Ceiling", (0.5, 10.0, 2.0), "ms")
        .skew(2.0)
        .step(0.1)
        .decimals(1)
        .about("How far the ceiling looks ahead. One gain falls over this long before a peak and rises as fast after; of Two, the slow one falls over two thirds of it and the quick one over the last third")
}

pub const fn ceiling_between(id: u32) -> Param {
    toggle(id, "true_peak", "True peak", "Ceiling", true)
        .about("Hold the ceiling between the samples too, as a meter 32 times finer reads them; the top 4% of the band is taken off first")
}

/// For a plugin whose ceiling is held by a gain: a release that follows
/// the sound (`kit_dsp::Release::FOLLOWS`), off as it opens.
pub const fn ceiling_auto(id: u32) -> Param {
    toggle(id, "auto_release", "Auto release", "Ceiling", false)
        .about("Let the gain come back by itself: at once after a lone peak, and slowly where the sound keeps it down")
}

/// The mark a plugin whose broad settings can be learned aims for
/// (`kit::aim`): how far the peaks may stand over the loudest three
/// seconds.
pub const fn learn_aim(id: u32) -> Param {
    range(id, "aim", "Aim", "Learn", (4.0, 14.0, 8.0), "dB")
        .step(0.5)
        .decimals(1)
        .about("What Learn aims for: how far the peaks stand over the loudest three seconds. 12 dB is wide open, 8 even, 5 slammed. With the ceiling at -1 dB, 8 dB is -9 LUFS at the loudest")
}

/// And how far its two sides are held together
/// (`kit_dsp::Ceiling::set_link`), wholly as it opens.
pub const fn ceiling_sides(id: u32) -> Param {
    range(id, "link_sides", "Link sides", "Ceiling", (0.0, 100.0, 100.0), "%")
        .step(1.0)
        .decimals(0)
        .about("How far a peak on one side turns the other down with it. At 100% the picture holds still; at 0% each side is turned down for its own peaks alone, which keeps more level and lets the picture move")
}

/// What a ceiling that is held by a gain is held by: one, or a slow one
/// with a quick one after it (`kit_dsp::Ceiling::set_two`).
pub const CEILING_GAINS: [&str; 2] = ["One", "Two"];

/// Two as it opens: at one loudness it does less to the sound
/// (`docs/limiter.md`, "Two gains").
pub const fn ceiling_gains(id: u32) -> Param {
    list(id, "gains", "Gains", "Ceiling", &CEILING_GAINS, 1)
        .about("What turns the peaks down. One gain does it all, and is as low between two peaks as it was at them when they are close. Two share it: a slow one takes what the bass is over by and what is over all the time, and a quick one only what sticks out of that. Under 1.5 ms of Ahead there is no room for two, and there is one")
}

/// And how far the quick one of two holds the sides together
/// (`kit_dsp::Ceiling::set_strikes`): half, where the picture moves
/// about as little as with one gain and the most of what is to be had
/// is had.
pub const fn ceiling_strikes(id: u32) -> Param {
    range(id, "link_strikes", "Link strikes", "Ceiling", (0.0, 100.0, 50.0), "%")
        .step(1.0)
        .decimals(0)
        .about("With Two gains, how far a strike on one side turns the other down with it, for as long as the strike lasts. Link sides is then how the slow gain holds them")
}

/// The four settings of how a ceiling is held, on a plugin's face and
/// not in its Settings, as the owner chose for a limiter
/// (`docs/limiter.md`, "On the face"): the way while playing, whether a
/// file is made the same way, the file's own way where it is not, and
/// how far a tone is spared past Light.
pub const fn held_playing(id: u32) -> Param {
    list(id, "playing", "Playing", "Ceiling", &HELD_WAYS, HELD_LIGHT)
        .about("How the ceiling is held while playing. Light is a gain that looks ahead, and costs little. Fair, Fine and Pristine hold it by the least change that holds it, at a tenth, a third and all of its work: 35 ms late, and heavier at each step")
}

pub const fn held_follow(id: u32) -> Param {
    toggle(id, "follow", "File as heard", "Ceiling", true)
        .about("On, a file is made as the sound is played, to the last bit. Off, a file is made as Rendering says, whatever is played")
}

pub const fn held_file(id: u32) -> Param {
    list(
        id,
        "file",
        "Rendering",
        "Ceiling",
        &HELD_WAYS,
        HELD_PRISTINE,
    )
    .about("How the ceiling is held in a file, where the file is not made as heard")
}

pub const fn held_tones(id: u32) -> Param {
    range(id, "tones", "Spare tones", "Ceiling", (0.0, 18.0, 18.0), "dB")
        .step(1.0)
        .decimals(0)
        .about("Past Light, how much less of the change is put under a voice or a held note than under noise as loud. At 0 loudness alone says where the change goes")
}

/// For a plugin that rides three bands (`kit_dsp::BandRide`): how far,
/// how much goes round them, and how soon their gains move.
pub const fn ride(id: u32) -> Param {
    range(id, "ride", "Ride", "Ride", (0.0, 100.0, 75.0), "%")
        .step(1.0)
        .decimals(0)
        .about("How far a band over its mark is brought back towards it: at 75%, a band 12 dB over comes out 3 dB over, for the ceiling")
}

pub const fn ride_round(id: u32) -> Param {
    range(id, "round", "Round", "Ride", (0.0, 100.0, 15.0), "%")
        .step(1.0)
        .decimals(0)
        .about("How much of the sound goes round the bands untouched, into the ceiling")
}

pub const fn ride_rise(id: u32) -> Param {
    range(id, "rise", "Rise", "Ride", (0.05, 10.0, 0.3), "ms")
        .skew(3.0)
        .step(0.01)
        .decimals(2)
        .about("How soon a band's gain follows it down")
}

pub const fn ride_fall(id: u32) -> Param {
    range(id, "fall", "Fall", "Ride", (10.0, 1000.0, 120.0), "ms")
        .skew(3.0)
        .step(1.0)
        .decimals(0)
        .about("How soon a band's gain comes back up once it is under its mark")
}

/// How much harder band `band` of the three is pushed into its ride,
/// 0 for the low one.
pub const fn ride_push(id: u32, band: usize) -> Param {
    let (key, title, about) = match band {
        0 => (
            "push_low",
            "Low",
            "How much harder the low band is pushed into its ride: its mark is this far under the ceiling",
        ),
        1 => (
            "push_middle",
            "Middle",
            "How much harder the middle band is pushed into its ride: its mark is this far under the ceiling",
        ),
        _ => (
            "push_top",
            "Top",
            "How much harder the top band is pushed into its ride: its mark is this far under the ceiling",
        ),
    };
    range(id, key, title, "Bands", (-5.0, 10.0, 0.0), "dB")
        .step(0.1)
        .decimals(1)
        .about(about)
}

pub const fn ride_low_to(id: u32) -> Param {
    range(id, "low_to", "Low to", "Bands", (60.0, 1000.0, 250.0), "Hz")
        .skew(3.0)
        .step(1.0)
        .decimals(0)
        .about("Where the low band meets the middle")
}

pub const fn ride_middle_to(id: u32) -> Param {
    range(
        id,
        "middle_to",
        "Middle to",
        "Bands",
        (1000.0, 12_000.0, 3500.0),
        "Hz",
    )
    .skew(3.0)
    .step(1.0)
    .decimals(0)
    .about("Where the middle band meets the top")
}

/// How long band `band` of the three takes beside the other two, over
/// both Rise and Fall: 100% as long as they are set.
pub const fn ride_pace(id: u32, band: usize) -> Param {
    let (key, title, about) = match band {
        0 => (
            "pace_low",
            "Low time",
            "How long the low band's Rise and Fall are beside the two that are set: at 200% twice as long",
        ),
        1 => (
            "pace_middle",
            "Middle time",
            "How long the middle band's Rise and Fall are beside the two that are set: at 200% twice as long",
        ),
        _ => (
            "pace_top",
            "Top time",
            "How long the top band's Rise and Fall are beside the two that are set: at 50% half as long",
        ),
    };
    range(id, key, title, "Bands", (25.0, 400.0, 100.0), "%")
        .skew(2.0)
        .step(1.0)
        .decimals(0)
        .about(about)
}

/// How far the three keep together (`kit_dsp::RideShape::together`).
pub const fn ride_together(id: u32) -> Param {
    range(id, "together", "Together", "Bands", (0.0, 100.0, 0.0), "%")
        .step(1.0)
        .decimals(0)
        .about("How far the bands go down with the one ridden hardest. At 0 each goes by itself; at 100 all go down alike, and no moment changes its tone")
}

pub const fn ride_hold(id: u32) -> Param {
    range(id, "hold", "Hold", "Bands", (0.0, 100.0, 0.0), "%")
        .step(1.0)
        .decimals(0)
        .about("How much of its place in the balance each band is given back. At 0 the band ridden hardest sits lower; at 100 each sits where it came in")
}

/// The rate a bend should run at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rate {
    /// Whatever the sound needs.
    Auto,
    /// This many doublings, 0 for none.
    Fixed(usize),
}

/// What the two quality settings come to at this moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quality {
    pub rate: Rate,
    /// Rendering at Best: the finest of everything else as well.
    pub best: bool,
}

impl Quality {
    /// The whole of it when `on`, which is how `play_best` stood as the
    /// plugin was last started: playing or rendering alike it is then
    /// what a render at Best gets.
    pub const fn as_rendered(self, on: bool) -> Self {
        match on {
            true => quality(0, 0, true),
            false => self,
        }
    }
}

/// Reads `oversampling` and `render_quality`, as choices, for a host
/// that is `rendering` or not.
pub const fn quality(playing: usize, render: usize, rendering: bool) -> Quality {
    let played = match playing {
        0 => Rate::Auto,
        n => Rate::Fixed(n - 1),
    };
    let rate = match (rendering, render) {
        (false, _) | (true, 1) => played,
        (true, 0) => Rate::Fixed(4),
        (true, n) => Rate::Fixed(n - 2),
    };
    Quality {
        rate,
        best: rendering && render == 0,
    }
}

/// The valve's own settings, for any effect that models one: they
/// live in the tube window, and `kit_dsp::Tube` is the valve. Each
/// rests where the valve is a plain curve.
pub const fn tube_stage(id: u32) -> Param {
    list(
        id,
        "tube_stage",
        "Stage",
        "Tube",
        &["Triode", "Strapped", "Pentode"],
        2,
    )
    .about("How the valve is wired: a triode adds even harmonics, a pentode odd, strapped between")
}

pub const fn tube_bias(id: u32) -> Param {
    range(id, "tube_bias", "Bias", "Tube", (-100.0, 100.0, 0.0), "%")
        .decimals(0)
        .about("Where on its curve the valve rests: off centre adds even harmonics")
}

pub const fn tube_grid(id: u32) -> Param {
    share(id, "tube_grid", "Grid", "Tube")
        .about("How suddenly the top half of a wave gives out, as a grid starts to conduct")
}

pub const fn tube_bloom(id: u32) -> Param {
    share(id, "tube_bloom", "Bloom", "Tube")
        .about("How far a loud sound pushes the valve off its rest, and how slowly it comes back")
}

pub const fn tube_feedback(id: u32) -> Param {
    share(id, "tube_feedback", "Feedback", "Tube")
        .about("How much the stage holds itself straight: cleaner, then a harder knee")
}

pub const fn tube_sag(id: u32) -> Param {
    share(id, "tube_sag", "Sag", "Tube")
        .about("How far a held loud sound eases back as the supply droops")
}

pub const fn tube_glow(id: u32) -> Param {
    share(id, "tube_glow", "Glow", "Tube")
        .about("How high the harmonics it adds sit: the sheen of the top end")
}

/// The transformer's own settings, for any effect that models one:
/// they live in the transformer window, and `kit_dsp::Transformer` is
/// the iron. Each rests where the transformer does nothing.
pub const fn iron_drive(id: u32) -> Param {
    share(id, "iron_drive", "Drive", "Transformer").about(
        "How hard the sound is pushed into the core: the lower the note, the sooner it fills",
    )
}

pub const fn iron_size(id: u32) -> Param {
    range(
        id,
        "iron_size",
        "Size",
        "Transformer",
        (20.0, 1000.0, 60.0),
        "Hz",
    )
    .skew(2.5)
    // In whole hertz, so the default a host is told comes back as
    // itself and not a hair under.
    .step(1.0)
    .decimals(0)
    .about("How much iron: the note at which a full level fills the core. Lower is bigger")
}

pub const fn iron_material(id: u32) -> Param {
    share(id, "iron_material", "Iron", "Transformer").about(
        "From nickel, clean until a sudden knee, to steel, which lags and is heard when quiet",
    )
}

pub const fn iron_source(id: u32) -> Param {
    share(id, "iron_source", "Source", "Transformer").about(
        "How much what feeds it resists: more of the core is heard, and less bass until loud",
    )
}

pub const fn iron_grip(id: u32) -> Param {
    share(id, "iron_grip", "Grip", "Transformer")
        .about("A standing current in a gapped core: even harmonics, and some bass given up")
}

pub const fn iron_top(id: u32) -> Param {
    share(id, "iron_top", "Top", "Transformer")
        .about("How far down into hearing the windings' resonance comes")
}

pub const fn iron_ring(id: u32) -> Param {
    range(
        id,
        "iron_ring",
        "Ring",
        "Transformer",
        (0.0, 100.0, 20.0),
        "%",
    )
    .decimals(0)
    .about("How little the load damps that resonance: a smooth roll, or a peak with an edge")
}

/// The coil's own settings, for any effect with a band made by a
/// coil that fills (`kit_dsp::Inductor`, `kit_dsp::Coils`): the
/// transformer's levers, under names of their own. Each rests where
/// the coil is a plain band.
pub const fn coil_drive(id: u32) -> Param {
    share(id, "coil_drive", "Drive", "Coil").about(
        "How hard the sound is pushed into the coil's core: as it fills, the band gives way, moves up and widens",
    )
}

pub const fn coil_size(id: u32) -> Param {
    range(id, "coil_size", "Size", "Coil", (20.0, 1000.0, 100.0), "Hz")
        .skew(3.0)
        .step(1.0)
        .decimals(0)
        .about("The pitch at which a full level fills the coil: a band set under it fills sooner")
}

pub const fn coil_iron(id: u32) -> Param {
    share(id, "coil_iron", "Iron", "Coil").about(
        "What the coil is wound on, from nickel, which holds straight and then gives way at once, to steel, which bends early, gives up its lift sooner and remembers",
    )
}

/// For bands wound on one core (`kit_dsp::Coils`): how much of it
/// they share.
pub const fn coil_share(id: u32) -> Param {
    share(id, "coil_share", "Share", "Coil").about(
        "How much of one core the bands are wound on. At nothing each has a core of its own; at all of it, a loud note in one band moves every other for as long as it sounds",
    )
}

/// For a plugin with several bands of its own (`kit_dsp::Coils`):
/// one band's switch. Off, the band has no part in the sound or in
/// the core, which `Coils::on` sees to. The key and the title are
/// the plugin's, since they name the band.
pub const fn coil_on(
    id: u32,
    key: &'static str,
    title: &'static str,
    group: &'static str,
) -> Param {
    toggle(id, key, title, group, true)
        .short("Band")
        .about("Whether this band is there at all. Off, it has no part in the sound or in the core")
}

/// For a core with a winding a key is sent through
/// (`kit_dsp::Winding`): how hard the key is pushed into it.
pub const fn coil_key(id: u32) -> Param {
    share(id, "coil_key", "Key", "Coil").about(
        "How hard the key is pushed into the core. It is never heard: it only fills the iron, and every band on the core gives way for as long as it sounds",
    )
}

/// A level meter.
pub const fn meter(id: u32, key: &'static str, title: &'static str) -> Param {
    Param {
        id,
        key,
        title,
        short: title,
        group: "",
        part: "",
        about: "",
        kind: Kind::Level,
        default: 0.0,
        floor: "",
        dips: false,
        before: None,
    }
}

/// A name as a number a float holds whole: under 2^53, and never two of
/// one list's the same (a test in the suite holds every plugin to it).
pub fn name_sum(name: &str) -> u64 {
    let sum = name.bytes().fold(0xCBF2_9CE4_8422_2325_u64, |sum, byte| {
        (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    });
    (sum ^ (sum >> 52)) & ((1 << 52) - 1)
}

impl Param {
    pub const fn short(mut self, short: &'static str) -> Self {
        self.short = short;
        self
    }

    /// Which of several alike in its group it belongs to.
    pub const fn part(mut self, part: &'static str) -> Self {
        self.part = part;
        self
    }

    /// Where a host that lists settings in groups has it: its group,
    /// and its part in there after a stroke. Empty for one in neither.
    pub fn path(&self) -> String {
        let named = [self.group, self.part].into_iter();
        let named: Vec<&str> = named.filter(|name| !name.is_empty()).collect();
        named.join("/")
    }

    pub const fn about(mut self, about: &'static str) -> Self {
        self.about = about;
        self
    }

    /// One of the kit's own settings started somewhere else, in the
    /// setting's own terms: a plugin whose whole job is one of them
    /// may not open with it off.
    pub const fn starts_at(mut self, default: f64) -> Self {
        self.default = default;
        self
    }

    /// What a project or a preset saved before there was this setting
    /// has it at, in the setting's own terms: how the plugin was then,
    /// where a new instance starts another way.
    pub const fn before(mut self, was: f64) -> Self {
        self.before = Some(was);
        self
    }

    /// For a range: the name of its lowest value, shown and typed in
    /// place of the number: "Off" for a filter whose lowest corner is
    /// no filter at all.
    pub const fn floor(mut self, name: &'static str) -> Self {
        self.floor = name;
        self
    }

    /// For a range: values land on multiples of `step` above `lo`.
    pub const fn step(mut self, by: f64) -> Self {
        if let Kind::Range {
            lo,
            hi,
            decimals,
            unit,
            skew,
            ..
        } = self.kind
        {
            self.kind = Kind::Range {
                lo,
                hi,
                step: by,
                decimals,
                unit,
                skew,
            };
        }
        self
    }

    pub const fn decimals(mut self, places: usize) -> Self {
        if let Kind::Range {
            lo,
            hi,
            step,
            unit,
            skew,
            ..
        } = self.kind
        {
            self.kind = Kind::Range {
                lo,
                hi,
                step,
                decimals: places,
                unit,
                skew,
            };
        }
        self
    }

    pub const fn skew(mut self, by: f64) -> Self {
        if let Kind::Range {
            lo,
            hi,
            step,
            decimals,
            unit,
            ..
        } = self.kind
        {
            self.kind = Kind::Range {
                lo,
                hi,
                step,
                decimals,
                unit,
                skew: by,
            };
        }
        self
    }

    /// A meter of any fraction rather than a level.
    pub const fn fraction(mut self) -> Self {
        self.kind = Kind::Fraction;
        self
    }

    /// VST3 step count: list length less one, 0 for a continuous value.
    pub fn steps(&self) -> i32 {
        match self.kind {
            Kind::List(names) => names.len() as i32 - 1,
            Kind::Range { lo, hi, step, .. } if step > 0.0 => ((hi - lo) / step).round() as i32,
            Kind::Range { .. } | Kind::Level | Kind::Fraction => 0,
        }
    }

    /// For a level meter that tells a gain, such as what a ceiling
    /// takes off: of several readings between two looks it is the least
    /// that is shown, where any other level shows the loudest. Without
    /// it an editor would be told the moment in which least was taken.
    pub const fn dips(mut self) -> Self {
        self.dips = true;
        self
    }

    /// A reading of a level as it is kept until somebody looks: of
    /// several, the one to show is the largest of these. Never nought,
    /// which is for nothing told.
    pub fn kept(&self, told: f64) -> u64 {
        let bits = told.max(0.0).to_bits() | 1;
        if self.dips { !bits } else { bits }
    }

    /// The reading `kept` made, or `None` where there was none.
    pub fn from_kept(&self, bits: u64) -> Option<f64> {
        (bits != 0).then(|| f64::from_bits(if self.dips { !bits } else { bits }))
    }

    /// Whether this is the plugin's own bypass.
    pub fn is_bypass(&self) -> bool {
        self.key == BYPASS && self.is_list()
    }

    pub fn is_list(&self) -> bool {
        matches!(self.kind, Kind::List(_))
    }

    /// Whether it is a meter of how loud something is.
    pub fn is_level(&self) -> bool {
        matches!(self.kind, Kind::Level)
    }

    pub fn read_only(&self) -> bool {
        matches!(self.kind, Kind::Level | Kind::Fraction)
    }

    pub fn index(&self, norm: f64) -> usize {
        let steps = self.steps().max(1) as f64;
        (norm.clamp(0.0, 1.0) * steps).round() as usize
    }

    /// The value in its own terms: a list's index, a range's number.
    pub fn plain(&self, norm: f64) -> f64 {
        let norm = norm.clamp(0.0, 1.0);

        match self.kind {
            Kind::List(_) => self.index(norm) as f64,
            Kind::Range {
                lo, hi, step, skew, ..
            } => {
                let value = lo + norm.powf(skew) * (hi - lo);
                match step > 0.0 {
                    true => (lo + ((value - lo) / step).round() * step).min(hi),
                    false => value,
                }
            }
            Kind::Level | Kind::Fraction => norm,
        }
    }

    pub fn normalized(&self, plain: f64) -> f64 {
        let norm = match self.kind {
            Kind::List(_) => plain / self.steps().max(1) as f64,
            Kind::Range { lo, hi, skew, .. } => {
                ((plain - lo) / (hi - lo)).clamp(0.0, 1.0).powf(1.0 / skew)
            }
            Kind::Level | Kind::Fraction => plain,
        };
        norm.clamp(0.0, 1.0)
    }

    /// Whether its value in its own terms says more than where it is
    /// from 0 to 1: so for a range, which may be widened, and a list,
    /// which may gain a choice.
    pub fn has_terms(&self) -> bool {
        matches!(self.kind, Kind::List(_) | Kind::Range { .. })
    }

    /// What a list's choices are called, and nothing for a number.
    pub fn choices(&self) -> &'static [&'static str] {
        match self.kind {
            Kind::List(choices) => choices,
            _ => &[],
        }
    }

    /// The sum of the name of the choice at `norm`, for a list.
    pub fn choice_sum(&self, norm: f64) -> Option<u64> {
        let name = self.choices().get(self.index(norm))?;
        Some(name_sum(name))
    }

    /// Where a setting saved at `norm`, which was `plain` in its own
    /// terms and whose choice's name summed to `named`, is now. They
    /// all agree until a release widens the range, bends it or puts a
    /// choice in, and then what it was is what was meant: the choice
    /// of that name, or else the same number. While they agree `norm`
    /// comes back to the bit.
    pub fn meant(&self, norm: f64, plain: Option<f64>, named: Option<u64>) -> f64 {
        if let (Kind::List(choices), Some(named)) = (self.kind, named) {
            if self.choice_sum(norm) == Some(named) {
                return norm;
            }
            let at = choices.iter().position(|name| name_sum(name) == named);
            if let Some(at) = at {
                return self.normalized(at as f64);
            }
        }
        let Some(plain) = plain.filter(|plain| plain.is_finite() && self.has_terms()) else {
            return norm;
        };
        match (self.plain(norm) - plain).abs() <= 1e-9 * plain.abs().max(1.0) {
            true => norm,
            false => self.normalized(plain),
        }
    }

    /// The default as hosts hold it.
    pub fn default_norm(&self) -> f64 {
        self.normalized(self.default)
    }

    /// What it is, as hosts hold it, where what was saved does not say.
    pub fn unsaid_norm(&self) -> f64 {
        self.normalized(self.before.unwrap_or(self.default))
    }

    /// A meter's reading as far as it is told: a level past full scale
    /// by how far, anything else from 0 to 1.
    pub fn told(&self, reading: f64) -> f64 {
        reading.clamp(
            0.0,
            match self.kind {
                Kind::Level => level::MOST_TOLD,
                _ => 1.0,
            },
        )
    }

    pub fn display(&self, norm: f64) -> String {
        match self.kind {
            Kind::List(names) => names[self.index(norm).min(names.len() - 1)].to_string(),
            Kind::Range { lo, .. } if !self.floor.is_empty() && self.plain(norm) <= lo => {
                self.floor.to_string()
            }
            Kind::Range {
                decimals, unit: "", ..
            } => format!("{:.*}", decimals, self.plain(norm)),
            Kind::Range { decimals, unit, .. } => {
                format!("{:.*} {unit}", decimals, self.plain(norm))
            }
            Kind::Level if norm <= 0.0 => "silent".to_string(),
            Kind::Level => format!("{} dB", level::says(norm)),
            Kind::Fraction => format!("{:.0}%", norm.clamp(0.0, 1.0) * 100.0),
        }
    }

    /// The normalized value for text a person typed, or `None`: a
    /// number with its unit or without, `8k`, `0.2 s` for a setting in
    /// milliseconds, a note for one in hertz (`typed`), or a choice by
    /// name. A number out of range is refused, for the host to say so.
    pub fn parse(&self, text: &str) -> Option<f64> {
        let text = text.trim();

        match self.kind {
            Kind::List(names) => names
                .iter()
                .position(|n| n.eq_ignore_ascii_case(text))
                .map(|i| i as f64 / (names.len() - 1).max(1) as f64),
            Kind::Range { .. }
                if !self.floor.is_empty() && text.eq_ignore_ascii_case(self.floor) =>
            {
                Some(0.0)
            }
            Kind::Range { lo, hi, unit, .. } => typed::number(text, unit, (lo, hi))
                .filter(|v| (lo..=hi).contains(v))
                .map(|v| self.normalized(v)),
            Kind::Level | Kind::Fraction => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::MOST_TOLD;

    const CUTOFF: Param = range(
        0,
        "cutoff",
        "Cutoff",
        "Filter",
        (20.0, 20_000.0, 1000.0),
        "Hz",
    )
    .skew(3.0)
    .decimals(0);
    const TIME: Param = range(1, "time", "Time", "Delay", (0.0, 500.0, 120.0), "ms")
        .step(5.0)
        .decimals(0);
    const MIX: Param = range(2, "mix", "Mix", "Out", (0.0, 1.0, 0.5), "");
    const MODE: Param = list(3, "mode", "Mode", "Out", &["Soft", "Hard", "Fold"], 1);
    const BYPASS: Param = toggle(4, "bypass", "Bypass", "Out", false);

    #[test]
    fn a_further_way_to_make_sides_goes_before_the_first_and_a_kept_place_is_none() {
        use kit_dsp::{BY_PITCH, BY_ROOM, BY_TURN, widen_by};
        let further = sides_further(9);
        assert_eq!((further.key, further.default), ("sides_further", 0.0));
        for (k, name) in SIDES_FURTHER.iter().enumerate() {
            let want = match *name {
                "Turn" => BY_TURN,
                "Room" => BY_ROOM,
                _ => BY_PITCH,
            };
            assert_eq!(widen_by(BY_PITCH, k), want, "{name}");
        }
    }

    #[test]
    fn what_goes_out_leans_by_turning_the_other_side_down() {
        for (by, inverted, want) in [
            (0.0, false, [1.0, 1.0]),
            (50.0, false, [0.5, 1.0]),
            (-25.0, false, [1.0, 0.75]),
            (100.0, true, [0.0, -1.0]),
            (0.0, true, [-1.0, -1.0]),
        ] {
            assert_eq!(sides_out(by, inverted), want, "{by} {inverted}");
        }
        assert_eq!(pan(3).default, 0.0);
        assert_eq!(polarity(4).default, 0.0);
    }

    #[test]
    fn the_coils_settings_are_four_and_rest_where_a_coil_is_plain_or_shared() {
        let coil = [coil_drive(0), coil_size(1), coil_iron(2), coil_share(3)];
        let keys: Vec<_> = coil.iter().map(|p| p.key).collect();
        assert_eq!(keys, ["coil_drive", "coil_size", "coil_iron", "coil_share"]);
        // No drive is a plain band, whatever the rest say.
        assert_eq!(coil[0].default, 0.0);
        assert_eq!(coil[1].default, 100.0);
        for p in coil {
            assert_eq!(p.group, "Coil");
            let back = p.plain(p.default_norm());
            assert_eq!(back, p.default, "{} comes back off its default", p.key);
        }
    }

    #[test]
    fn every_shared_setting_comes_back_exactly_at_its_default() {
        // A host holds a setting as a fraction; what it is told the
        // default is must read back as the default itself, or a new
        // instance starts a hair off where it says it is.
        let shared = [
            mix(0),
            level_match(0),
            balance(0),
            listen(0),
            key(0),
            key_of(0),
            key_half(0),
            key_from(0),
            key_to(0),
            key_hear(0),
            oversampling(0),
            render_quality(0),
            render_best(0),
            tube_stage(0),
            tube_bias(0),
            tube_grid(0),
            tube_bloom(0),
            tube_feedback(0),
            tube_sag(0),
            tube_glow(0),
            iron_drive(0),
            iron_size(0),
            iron_material(0),
            iron_source(0),
            iron_grip(0),
            iron_top(0),
            iron_ring(0),
        ];
        for p in shared {
            assert_eq!(p.plain(p.default_norm()), p.default, "{}", p.key);
        }
    }

    // A plugin that makes something cheaper while playing ships this:
    // a render takes the full path at Best, its default, and is what
    // is heard at As playing; playing is never the full path. Its key
    // and its first two choices are the oversampling plugins' own, so
    // the Settings panel shows it with them and a default kept for one
    // reaches the other.
    #[test]
    fn a_render_at_best_takes_the_full_path_and_as_playing_takes_what_is_heard() {
        let render = render_best(7);
        assert_eq!(
            (render.key, render.title, render.group),
            ("render", "When rendering", "Quality")
        );
        assert!(matches!(render.kind, Kind::List(names) if names == ["Best", "As playing"]));
        assert_eq!(render.default, 0.0);
        assert!(
            matches!(render_quality(7).kind, Kind::List(names) if names[..2] == ["Best", "As playing"])
        );
        for (choice, rendering, full) in [
            (0, true, true),
            (1, true, false),
            (0, false, false),
            (1, false, false),
        ] {
            assert_eq!(
                renders_best(choice, rendering),
                full,
                "{choice}, {rendering}"
            );
        }
    }

    #[test]
    fn playing_is_light_until_asked_and_as_rendered_takes_the_full_path_playing_or_rendering() {
        let shown = play_best(9);
        assert_eq!(
            (shown.key, shown.title, shown.group, shown.default),
            ("played", "When playing", "Quality", 0.0)
        );
        let Kind::List(names) = shown.kind else {
            panic!("it is a list")
        };
        assert_eq!(names, ["Light", "As rendered"]);
        // Render at Best (0) or As playing (1); rendering or not;
        // played Light (0) or As rendered (1).
        for (render, rendering, played, best) in [
            (0, false, 0, false),
            (0, true, 0, true),
            (1, true, 0, false),
            (0, false, 1, true),
            (1, false, 1, true),
            (1, true, 1, true),
            (0, true, 1, true),
        ] {
            assert_eq!(
                takes_best(render, rendering, played),
                best,
                "{render} {rendering} {played}"
            );
        }
    }

    // Each row: the choice, what it says, and the word length.
    #[test]
    fn dither_offers_off_and_the_word_lengths_a_master_is_made_at() {
        let shown = dither(9);
        assert_eq!(
            (shown.key, shown.title, shown.default),
            ("dither", "Dither", 0.0)
        );
        let Kind::List(names) = shown.kind else {
            panic!("dither is a list")
        };
        for (choice, said, bits) in [
            (0, "Off", None),
            (1, "24 bits", Some(24)),
            (2, "22 bits", Some(22)),
            (3, "20 bits", Some(20)),
            (4, "18 bits", Some(18)),
            (5, "16 bits", Some(16)),
        ] {
            assert_eq!((names[choice], dither_bits(choice)), (said, bits));
        }
        let shape = dither_shape(10);
        assert_eq!((shape.key, shape.group), ("dither_shape", "Dither"));
        assert!(matches!(shape.kind, Kind::List(names) if names == ["Flat", "Gentle", "Strong"]));
        assert_eq!(shape.default, 2.0);
    }

    // Each row: whether it renders, what is played, whether the file
    // follows, the file's own way, and the way it is held.
    #[test]
    fn a_ceiling_is_held_as_played_but_in_a_file_with_a_way_of_its_own() {
        for (rendering, playing, follows, file, held) in [
            (false, 1, true, 3, 1),
            (false, 1, false, 3, 1),
            (true, 1, true, 3, 1),
            (true, 1, false, 3, 3),
            (true, 3, false, 0, 0),
        ] {
            assert_eq!(held_way(rendering, playing, follows, file), held);
        }
        let start = |p: Param| p.default as usize;
        assert_eq!(start(held_playing(1)), HELD_LIGHT);
        assert_eq!(start(held_file(1)), HELD_PRISTINE);
        assert_eq!(held_follow(1).default, 1.0);
    }

    #[test]
    fn a_setting_of_the_kits_can_start_somewhere_else() {
        let started = dither(1).starts_at(1.0);
        assert_eq!(started.default, 1.0);
        assert_eq!((started.key, started.kind), (dither(1).key, dither(1).kind));
        assert_eq!(started.display(started.default_norm()), "24 bits");
    }

    #[test]
    fn plain_and_normalized_round_trip() {
        let cases = [
            (CUTOFF, 1000.0),
            (CUTOFF, 20.0),
            (CUTOFF, 20_000.0),
            (TIME, 120.0),
            (MIX, 0.25),
            (MODE, 2.0),
            (BYPASS, 1.0),
        ];

        for (p, plain) in cases {
            let back = p.plain(p.normalized(plain));
            assert!(
                (back - plain).abs() < 1e-6,
                "{}: {plain} came back {back}",
                p.key
            );
        }
    }

    #[test]
    fn a_skew_gives_the_low_end_more_travel() {
        assert!(CUTOFF.plain(0.5) < 3000.0, "{}", CUTOFF.plain(0.5));
        assert!((CUTOFF.default_norm() - CUTOFF.normalized(1000.0)).abs() < 1e-12);
    }

    #[test]
    fn steps_are_what_a_host_counts() {
        let cases = [(CUTOFF, 0), (TIME, 100), (MIX, 0), (MODE, 2), (BYPASS, 1)];

        for (p, want) in cases {
            assert_eq!(p.steps(), want, "{}", p.key);
        }
        assert_eq!(TIME.plain(0.123), 60.0, "lands on a step");
    }

    #[test]
    fn shows_and_reads_its_own_text() {
        let cases = [
            (CUTOFF, 1000.0, "1000 Hz"),
            (TIME, 60.0, "60 ms"),
            (MIX, 0.25, "0.25"),
            (MODE, 2.0, "Fold"),
            (BYPASS, 0.0, "Off"),
        ];

        for (p, plain, text) in cases {
            let norm = p.normalized(plain);
            assert_eq!(p.display(norm), text, "{}", p.key);
            let read = p.parse(text).map(|n| p.plain(n));
            assert!(
                read.is_some_and(|v| (v - plain).abs() < 1e-6),
                "{text}: {read:?}"
            );
        }
        assert_eq!(MODE.parse("fold"), Some(1.0), "any case");
        assert_eq!(TIME.parse("900 ms"), None, "out of range");
        assert_eq!(MIX.parse("loud"), None);
    }

    #[test]
    fn what_a_person_types_comes_to_what_the_page_makes_of_it() {
        let table = include_str!("../tests/typed.txt");
        let lines = table.lines().filter(|l| !l.starts_with('#'));
        let mut read = 0;
        for line in lines {
            let mut cells = line.split('|');
            let row = cells.next().unwrap();
            let (text, want) = (cells.next().unwrap(), cells.next().unwrap().trim());
            let mut row = row.split(' ');
            let mut bound = || row.next().unwrap().parse::<f64>().unwrap();
            let (lo, hi) = (bound(), bound());
            let unit: &'static str = row.next().unwrap().to_string().leak();
            let param = range(1, "x", "X", "", (lo, hi, lo), unit);
            let got = param.parse(text).map(|norm| param.plain(norm));
            match want {
                "-" => assert_eq!(got, None, "{line}"),
                want => {
                    let want: f64 = want.parse().unwrap();
                    let near = got.is_some_and(|v| (v - want).abs() < 1e-3);
                    assert!(near, "{line}: {got:?}");
                }
            }
            read += 1;
        }
        assert!(read > 40, "{read} lines");
    }

    #[test]
    fn a_mix_by_band_is_twelve_settings_with_keys_of_their_own() {
        let all: Vec<Param> = std::iter::once(band_count(30))
            .chain((1..=5).map(|n| band_border(30 + n as u32, n)))
            .chain((1..=6).map(|n| band_mix(35 + n as u32, n)))
            .collect();
        assert_eq!(all.len(), BAND_SETTINGS);
        let keys: std::collections::HashSet<&str> = all.iter().map(|p| p.key).collect();
        assert_eq!(keys.len(), BAND_SETTINGS);
        // One band, the plain Mix, until a person asks for more.
        assert_eq!(all[0].plain(all[0].default_norm()), 1.0);
        assert_eq!(all[0].display(1.0), "6");
        // Borders start in order, and a default comes back as itself.
        let starts: Vec<f64> = all[1..6]
            .iter()
            .map(|p| p.plain(p.default_norm()))
            .collect();
        assert_eq!(starts, [120.0, 500.0, 2000.0, 6000.0, 12_000.0]);
        assert_eq!(all[6].display(all[6].default_norm()), "100 %");
    }

    #[test]
    fn how_the_bands_are_told_apart_starts_as_it_always_was() {
        let split = band_split();
        assert_eq!(split.display(split.default_norm()), "Linear phase");
        assert_eq!(split.parse("No latency"), Some(1.0));
    }

    #[test]
    fn a_range_can_name_its_lowest_value() {
        let guard = sides_from(7);
        assert_eq!(guard.display(0.0), "Off");
        assert_eq!(guard.display(guard.normalized(120.0)), "120 Hz");
        assert_eq!(guard.parse("off"), Some(0.0));
        assert_eq!(guard.parse("120 Hz"), Some(guard.normalized(120.0)));
        assert_eq!(guard.default_norm(), 0.0);
        // A range with no name for it shows the number.
        assert_eq!(mix(0).display(0.0), "0 %");
    }

    #[test]
    fn the_guards_corner_is_the_higher_of_the_two_that_say_it() {
        for (from, higher, want) in [
            (0.0, 0.0, 0.0),
            (120.0, 0.0, 120.0),
            (300.0, 2000.0, 2000.0),
            (0.0, 500.0, 500.0),
        ] {
            assert_eq!(sides_corner(from, higher), want);
        }
        let (higher, taken) = (sides_higher(8), sides_taken(9));
        assert_eq!(higher.display(higher.default_norm()), "Off");
        assert_eq!(higher.display(higher.normalized(2000.0)), "2000 Hz");
        assert_eq!(taken.display(taken.default_norm()), "100 %");
    }

    #[test]
    fn meters_are_read_only_and_say_decibels() {
        let level = meter(9, "out", "Output");

        assert!(level.read_only() && !MIX.read_only());
        assert_eq!(level.display(0.0), "silent");
        assert_eq!(level.display(0.5), "-30 dB");
        assert_eq!(level.display(1.0), "0 dB");
        assert_eq!(level.display(1.0 + 3.2 / 60.0), "+3.2 dB");
        assert_eq!(level.fraction().display(0.5), "50%");
        assert_eq!(level.parse("-30 dB"), None);
    }

    #[test]
    fn of_several_readings_a_level_keeps_the_loudest_and_a_gain_the_least() {
        let readings = [0.9, 0.4, 1.1, 0.7];
        let shown = |row: Param| {
            let most = readings.iter().map(|&told| row.kept(told)).max();
            row.from_kept(most.expect("some")).expect("one was told")
        };
        let level = meter(9, "out", "Output");
        assert!((shown(level) - 1.1).abs() < 1e-9);
        assert!((shown(level.dips()) - 0.4).abs() < 1e-9);
        for row in [level, level.dips()] {
            assert_eq!(row.from_kept(0), None, "nothing told is nothing");
            assert!(row.from_kept(row.kept(0.0)).expect("told") < 1e-9);
        }
    }

    #[test]
    fn a_level_is_told_past_full_scale_and_a_share_is_not() {
        let level = meter(9, "out", "Output");
        let cases = [
            (level, 1.2, 1.2),
            (level, 9.0, MOST_TOLD),
            (level, -1.0, 0.0),
        ];

        for (p, reading, want) in cases {
            assert_eq!(p.told(reading), want, "{reading}");
        }
        assert_eq!(level.fraction().told(1.2), 1.0);
        // What a host is given of it is a parameter, from 0 to 1.
        assert_eq!((level.plain(1.2), level.normalized(1.2)), (1.0, 1.0));
    }
}
