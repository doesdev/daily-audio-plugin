//! Kit Room: the kit's reverb, alone. Every plugin of this line that
//! puts a sound in a room does it with `kit_dsp::Reverb`; this is
//! that room with nothing in front of it and nothing after, so it can
//! be had on its own, and free. Its settings are the room's own: how
//! big it is and how far off, how long it rings at each of up to ten
//! pitches, where those stand, how far each reaches and in what shape, how long it
//! waits before it begins, how far its lines wander, how thick it is, how it keeps out
//! of the way of what is played in it, and a freeze. And since a room is judged as much by
//! what is let into it and what is let out, the kit's equaliser
//! stands either side of it: eight bands before the room and eight
//! after, each the whole of `kit_dsp::Eq` but linear phase.

pub mod side;

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{
    Asset, Block, Built, EQ_BAND_SETTINGS, EQ_MOVED_DB, EqSet, Info, Param, Parts, Plugin, Rate,
    Role, Side, eq_moves, joined, list, meter, quality, range, toggle,
};
use kit_dsp::{
    BandMix, Bands, Decay, Delay, ECHOES_LONGEST_S, Eq, EqAutoGain, EqBand, Filters, LOWS_UNDER,
    MakeWay, Match, NEAREST, Point, Reverb, Room, SWELL_SECS, Shape, Smooth, Stands, Style,
    Thicken, Way,
};
use side::Rooms;

// Indexes into PARAMS, for `Block`.
pub const SIZE: usize = 0;
/// The first of the five decay times; the rest follow it in order of
/// pitch: 63 Hz, 250 Hz, 1 kHz, 4 kHz and 16 kHz unless they are moved.
pub const DECAY: usize = 1;
/// How many decay times there are.
pub const TIMES: usize = 5;
pub const WANDER: usize = 6;
pub const FREEZE: usize = 7;
pub const MIX: usize = 8;
pub const OUTPUT: usize = 9;
pub const BYPASS: usize = 10;
pub const MATCH: usize = 11;
pub const BANDS: usize = 12;
// What a render to a file gets: Best, the full path, or As playing.
pub const RENDER: usize = 296;
// When playing: Light, or As rendered, the render's full path played.
pub const PLAYED: usize = 297;
// How long the room waits before it begins, in ms.
pub const PREDELAY: usize = 298;
// How far off the sound is, and how the room keeps out of its way.
pub const DISTANCE: usize = 299;
pub const DUCK: usize = 300;
pub const BACK: usize = 301;
pub const GATE: usize = 302;
/// The first of the five pitches the times stand at, and of how wide
/// each of them reaches.
pub const PITCH: usize = 303;
pub const WIDE: usize = 308;
// What the room is made of, the plan its first reflections come from,
// None or one of `Shape::ALL`, and how loud they are.
pub const STYLE: usize = 313;
pub const SHAPE: usize = 314;
pub const WALLS: usize = 315;
// Which recording's first echoes it begins with, or none.
pub const ECHOES: usize = 316;
// Whether each of the five is in use, and after those the points that
// can be added to them: the four settings of each together.
const USED: usize = 317;
const MORE: usize = USED + TIMES;
// And after all of those, the shape of each.
const STANDS: usize = MORE + 4 * (POINTS - TIMES);
/// The most points the room's decay can have.
pub const POINTS: usize = 10;
/// How wide the room is, how wide its lows are and what those are under.
pub const BREADTH: usize = STANDS + POINTS;
/// Whether two points may stand closer than a third of an octave.
pub const CLOSE: usize = BREADTH + 3;
/// Whether the level is made up for what the bands of each equaliser do, of
/// the one before the room and then of the one after it.
pub const AUTO_GAIN: usize = CLOSE + 1;
/// How thick the room is, how many times the rate its bend runs at while
/// playing, and between which filters.
pub const THICKNESS: usize = AUTO_GAIN + 2;
pub const OVERSAMPLING: usize = THICKNESS + 1;
pub const FILTERS: usize = THICKNESS + 2;
// How long the room takes to come up and hold, in ms.
pub const SWELL: usize = THICKNESS + 3;

/// Where the settings of one point are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointAt {
    pub secs: usize,
    pub hz: usize,
    pub wide: usize,
    pub used: usize,
    pub stands: usize,
}

/// Those of place `k`: the five it has always had, and then the rest.
pub const fn point_at(k: usize) -> PointAt {
    if k < TIMES {
        return PointAt {
            secs: DECAY + k,
            hz: PITCH + k,
            wide: WIDE + k,
            used: USED + k,
            stands: STANDS + k,
        };
    }
    let first = MORE + 4 * (k - TIMES);
    PointAt {
        secs: first,
        hz: first + 1,
        wide: first + 2,
        used: first + 3,
        stands: STANDS + k,
    }
}

/// The room's decay as the settings have it. The five keep the order they
/// have, as they always did; with any of them out of use, or another
/// added, those in use go by pitch. None at all is two seconds at every
/// pitch.
fn decay_of(at: impl Fn(usize) -> f32) -> Decay {
    let mut points = [Point::at(0.0, 0.0); POINTS];
    let mut count = 0;
    let mut five = true;
    for k in 0..POINTS {
        let from = point_at(k);
        let used = at(from.used) >= 0.5;
        five &= used == (k < TIMES);
        if !used {
            continue;
        }
        let wide = at(from.wide);
        points[count] = Point {
            hz: at(from.hz),
            secs: at(from.secs),
            wide: if wide > WIDE_AUTO as f32 + 0.01 {
                wide
            } else {
                0.0
            },
            stands: match at(from.stands).round() as usize {
                1 => Stands::Notch,
                2 => Stands::Shelf,
                _ => Stands::Bell,
            },
        };
        count += 1;
    }
    if !five {
        // In place, and two at one pitch stay as they were.
        for k in 1..count {
            for i in (1..=k).rev() {
                if points[i].hz >= points[i - 1].hz {
                    break;
                }
                points.swap(i, i - 1);
            }
        }
    }
    let decay = Decay::of(&points[..count]);
    match at(CLOSE) >= 0.5 {
        true => decay.as_near_as(NEAREST),
        false => decay,
    }
}

// The room as the settings have it.
fn room_of(at: impl Fn(usize) -> f32) -> Room {
    let chosen = |i: usize| at(i).round() as usize;
    Room {
        size: at(SIZE) / 100.0,
        decay: decay_of(&at),
        wander: at(WANDER) / 100.0,
        distance: at(DISTANCE) / 100.0,
        frozen: chosen(FREEZE) == 1,
        style: Style::ALL[chosen(STYLE).min(Style::ALL.len() - 1)],
        shape: match chosen(SHAPE) {
            0 => None,
            n => Shape::ALL.get(n - 1).copied(),
        },
        walls: db_to_gain(at(WALLS)),
        wide: at(BREADTH) / 100.0,
        lows: at(BREADTH + 1) / 100.0,
        lows_under: at(BREADTH + 2),
        // Under nought the thickness is taken out of the room itself, and
        // over it is put into what goes in (`Thicken`).
        sparse: (at(THICKNESS) / -100.0).max(0.0),
        swell: at(SWELL) * 0.001,
    }
}

/// How many bands each equaliser has.
pub const EQ_EACH: usize = 8;
/// The first setting of the equaliser before the room, and of the
/// one after it: each is `EQ_EACH` bands of `EQ_BAND_SETTINGS`.
pub const PRE: usize = OWN.len();
pub const POST: usize = PRE + EQ_EACH * EQ_BAND_SETTINGS;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
pub const TAIL: usize = 2;
/// The first of the meters of how far each band has moved, before
/// the room and after it.
pub const MOVED_BEFORE: usize = 3;
pub const MOVED_AFTER: usize = MOVED_BEFORE + EQ_EACH;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
// The shortest and longest a pitch can ring, in seconds.
const SECONDS: (f64, f64) = (0.1, 30.0);

// What a host lists all of one point's settings under, by the number
// the setting's key ends in.
const fn point_of(key: &str) -> &'static str {
    let last = key.as_bytes()[key.len() - 1];
    POINT_NAMES[(last - b'0' + 9) as usize % POINTS]
}
const POINT_NAMES: [&str; POINTS] = [
    "Bass", "Low mid", "Middle", "High mid", "Top", "Point 6", "Point 7", "Point 8", "Point 9",
    "Point 10",
];

// One of the five decay times: seconds to fall 60 dB at a pitch.
const fn decay(
    id: u32,
    key: &'static str,
    name: &'static str,
    seconds: f64,
    about: &'static str,
) -> Param {
    range(id, key, name, "Decay", (SECONDS.0, SECONDS.1, seconds), "s")
        .skew(3.0)
        .step(0.01)
        .decimals(2)
        .about(about)
}

// Where one of the five stands, and how far it reaches.
const fn pitch(id: u32, key: &'static str, name: &'static str, hz: f64) -> Param {
    range(id, key, name, "Decay", (20.0, 20_000.0, hz), "Hz")
        .skew(3.0)
        .step(1.0)
        .decimals(0)
        .part(point_of(key))
        .about("The pitch this time stands at. Two set closer than they may stand are moved apart: a quarter tone, or a third of an octave with Close points off")
}

const fn width(id: u32, key: &'static str, name: &'static str) -> Param {
    range(id, key, name, "Decay", (WIDE_AUTO, 4.0, WIDE_AUTO), "oct")
        .skew(2.0)
        .step(0.05)
        .decimals(2)
        .floor("Auto")
        .part(point_of(key))
        .about("How far this time reaches either way, in octaves. Auto runs straight to the times beside it, or is half an octave for a notch and two for a shelf")
}

const fn used(id: u32, key: &'static str, name: &'static str, on: bool) -> Param {
    toggle(id, key, name, "Decay", on)
        .part(point_of(key))
        .about("Whether this is one of the points the room rings by. Off, its time, pitch and width do nothing")
}

const fn stands(id: u32, key: &'static str, name: &'static str) -> Param {
    list(id, key, name, "Decay", &["Bell", "Notch", "Shelf"], 0)
        .part(point_of(key))
        .about("How this time stands off the line. A bell is rounded, and a notch keeps to its width however deep it goes: one takes a ringing pitch out and leaves the rest. A shelf rings for one time across its width")
}

const ADDED: &str =
    "How long the room rings at the pitch this point was added at: seconds to fall 60 dB there";

// The lowest a width goes, where it is as its neighbours make it.
const WIDE_AUTO: f64 = 0.2;

// The ids are fixed for good. A new setting takes the next id and
// goes wherever it reads best; none is ever reused.
const OWN: [Param; 24] = [
    range(0, "size", "Size", "Room", (25.0, 200.0, 100.0), "%")
        .decimals(0)
        .about("How big the room is: bigger, and its echoes are further apart and slower to gather"),
    decay(1, "decay_63", "Bass time", 2.6, "How long the deep bass rings: seconds to fall 60 dB at the lowest dot").part("Bass"),
    decay(2, "decay_250", "Low mid time", 2.2, "How long the low middle rings: seconds to fall 60 dB at the second dot").part("Low mid"),
    decay(3, "decay_1k", "Middle time", 2.0, "How long the middle rings: seconds to fall 60 dB at the third dot").part("Middle"),
    decay(4, "decay_4k", "High mid time", 1.6, "How long the presence rings: seconds to fall 60 dB at the fourth dot").part("High mid"),
    decay(5, "decay_16k", "Top time", 0.8, "How long the very top rings: seconds to fall 60 dB at the highest dot. Short is a dark room").part("Top"),
    range(6, "wander", "Wander", "Room", (0.0, 100.0, 50.0), "%")
        .decimals(0)
        .about("How far the room's lines drift in length, slowly, which keeps a long tail from ringing at any one pitch"),
    toggle(7, "freeze", "Freeze", "Room", false)
        .about("Holds what is in the room for as long as it is on: nothing dies away and nothing new goes in"),
    kit::mix(8),
    kit::output_level(9),
    // Ids 10 to 12 are the meters'.
    kit::bypass(13),
    kit::level_match(14),
    kit::band_count(15),
    kit::band_border(16, 1),
    kit::band_border(17, 2),
    kit::band_border(18, 3),
    kit::band_border(19, 4),
    kit::band_border(20, 5),
    kit::band_mix(21, 1),
    kit::band_mix(22, 2),
    kit::band_mix(23, 3),
    kit::band_mix(24, 4),
    kit::band_mix(25, 5),
    kit::band_mix(26, 6),
];

const EQ_SETTINGS: usize = EQ_EACH * EQ_BAND_SETTINGS;
// The equaliser before the room has ids from 100 and the one after
// from 300, twenty a band.
// And last, what a render gets, what playing gets and the predelay, each
// after every setting that shipped before it, so none of theirs moves.
static ALL: [Param; 24 + 2 * EQ_SETTINGS + 66] = joined(
    joined::<24, { 2 * EQ_SETTINGS }, { 24 + 2 * EQ_SETTINGS }>(
        OWN,
        joined::<EQ_SETTINGS, EQ_SETTINGS, { 2 * EQ_SETTINGS }>(
            kit::eq_bands(EqSet::Before, 100),
            kit::eq_bands(EqSet::After, 300),
        ),
    ),
    [
        kit::render_best(27),
        kit::play_best(28),
        range(29, "predelay", "Predelay", "Room", (0.0, 250.0, 0.0), "ms")
            .skew(2.0)
            .step(1.0)
            .decimals(0)
            .about("How long after the sound the room begins: a gap that keeps a voice or a hit clear of its own room"),
        range(30, "distance", "Distance", "Room", (0.0, 100.0, 100.0), "%")
            .decimals(0)
            .about("How far off the sound is. Near, its first echoes are clear and the room after them low; at 100% there is the room alone"),
        range(31, "duck", "Duck", "Dynamics", (0.0, 24.0, 0.0), "dB")
            .step(0.5)
            .decimals(1)
            .about("How far the room is turned down while the sound is there, so a voice stands clear and the room comes up in the gaps. A quiet take is ducked as a loud one is"),
        range(32, "duck_back", "Back in", "Dynamics", (20.0, 2000.0, 250.0), "ms")
            .skew(3.0)
            .step(5.0)
            .decimals(0)
            .about("How long a ducked room takes to come back up"),
        range(33, "gate", "Gate", "Dynamics", (0.0, 2000.0, 0.0), "ms")
            .skew(2.0)
            .step(5.0)
            .decimals(0)
            .floor("Off")
            .about("How long after the sound the room is shut, however long it would ring: short, and a drum is in a big room that stops dead"),
        pitch(34, "hz_1", "Bass pitch", 63.0).short("Bass"),
        pitch(35, "hz_2", "Low mid pitch", 250.0).short("Low mid"),
        pitch(36, "hz_3", "Middle pitch", 1000.0).short("Middle"),
        pitch(37, "hz_4", "High mid pitch", 4000.0).short("High mid"),
        pitch(38, "hz_5", "Top pitch", 16_000.0).short("Top"),
        width(39, "wide_1", "Bass width"),
        width(40, "wide_2", "Low mid width"),
        width(41, "wide_3", "Middle width"),
        width(42, "wide_4", "High mid width"),
        width(43, "wide_5", "Top width"),
        list(44, "style", "Style", "Room", &["Clean", "Plate", "Seventies", "Eighties"], 0)
            .about("What it is made of. Plate is a sheet of steel, dense at once. Seventies is an early digital box, dark and grainy. Eighties is a later one, clear, with its first echoes apart. Each rings for the times you set"),
        list(45, "shape", "Shape", "Place", &["None", "Box", "Long", "Fan", "Round", "Passage"], 0)
            .about("The plan of the room its first reflections come from: how soon each wall answers, and from which side. None has no walls"),
        range(46, "walls", "Walls", "Place", (-24.0, 12.0, 0.0), "dB")
            .step(0.5)
            .decimals(1)
            .about("How loud those first reflections are, or a recorded room's own first echoes. At 0 dB they are as loud against the sound as they would be there"),
        list(47, "echoes", "Recorded echoes", "Place", &["Off", "1", "2", "3", "4"], 0)
            .about("Begins the room with a recorded one's own first echoes, of the last four that were matched, and has our room follow them in its tone. A Shape other than None has its walls instead"),
        used(48, "on_1", "Bass point", true),
        used(49, "on_2", "Low mid point", true),
        used(50, "on_3", "Middle point", true),
        used(51, "on_4", "High mid point", true),
        used(52, "on_5", "Top point", true),
        decay(53, "decay_6", "Time 6", 2.39, ADDED).part("Point 6"),
        pitch(54, "hz_6", "Pitch 6", 125.0),
        width(55, "wide_6", "Width 6"),
        used(56, "on_6", "Point 6", false),
        decay(57, "decay_7", "Time 7", 2.1, ADDED).part("Point 7"),
        pitch(58, "hz_7", "Pitch 7", 500.0),
        width(59, "wide_7", "Width 7"),
        used(60, "on_7", "Point 7", false),
        decay(61, "decay_8", "Time 8", 1.78, ADDED).part("Point 8"),
        pitch(62, "hz_8", "Pitch 8", 2000.0),
        width(63, "wide_8", "Width 8"),
        used(64, "on_8", "Point 8", false),
        decay(65, "decay_9", "Time 9", 1.07, ADDED).part("Point 9"),
        pitch(66, "hz_9", "Pitch 9", 8000.0),
        width(67, "wide_9", "Width 9"),
        used(68, "on_9", "Point 9", false),
        decay(69, "decay_10", "Time 10", 2.6, ADDED).part("Point 10"),
        pitch(70, "hz_10", "Pitch 10", 32.0),
        width(71, "wide_10", "Width 10"),
        used(72, "on_10", "Point 10", false),
        stands(73, "stands_1", "Bass shape"),
        stands(74, "stands_2", "Low mid shape"),
        stands(75, "stands_3", "Middle shape"),
        stands(76, "stands_4", "High mid shape"),
        stands(77, "stands_5", "Top shape"),
        stands(78, "stands_6", "Shape 6"),
        stands(79, "stands_7", "Shape 7"),
        stands(80, "stands_8", "Shape 8"),
        stands(81, "stands_9", "Shape 9"),
        stands(82, "stands_10", "Shape 10"),
        range(83, "breadth", "Stereo width", "Sides", (0.0, 100.0, 100.0), "%")
            .decimals(0)
            .short("Width")
            .about("How unlike the room is on its two sides. At 0% it is all in the middle, and as loud as it was. A recorded room's own first echoes stay as wide as they were"),
        range(84, "breadth_lows", "Lows width", "Sides", (0.0, 100.0, 100.0), "%")
            .decimals(0)
            .short("Lows")
            .about("How much of that width there is in the lows. At 0% they are in the middle, so the bass of the room stays put while the rest of it is wide"),
        range(85, "breadth_under", "Lows under", "Sides", (LOWS_UNDER.0 as f64, LOWS_UNDER.1 as f64, 300.0), "Hz")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("The pitch those lows are under. It is half way from the one width to the other there"),
        // Every room before it kept them a third of an octave apart.
        toggle(86, "close", "Close points", "Decay", true)
            .before(0.0)
            .about("Lets two points stand as close as a quarter tone. Off, they keep a third of an octave between them, as in a song made before there was this"),
        kit::auto_gain_of(EqSet::Before, 87),
        kit::auto_gain_of(EqSet::After, 88),
        range(89, "thickness", "Thickness", "Room", (-100.0, 100.0, 0.0), "%")
            .decimals(0)
            .about("Up, the room is fuller: quiet ends feed it more, and what goes in is bent a little. Down, it is airier: fewer echoes, heard apart at first"),
        kit::oversampling(90),
        kit::filters(91),
        range(92, "swell", "Swell", "Dynamics", (0.0, 1000.0 * SWELL_SECS as f64, 0.0), "ms")
            .skew(2.0)
            .step(1.0)
            .decimals(0)
            .about("How long the room takes to come up and hold before it dies away. With a short decay it is a room that stays and then stops"),
    ],
);

const LEVELS: [Param; 3] = [
    meter(10, "level", "Out"),
    meter(11, "input", "In"),
    meter(12, "tail", "Tail"),
];
const MOVES: [Param; 2 * EQ_EACH] = joined(
    eq_moves::<EQ_EACH>(EqSet::Before, 500),
    eq_moves::<EQ_EACH>(EqSet::After, 520),
);
static METERS: [Param; 3 + 2 * EQ_EACH] = joined(LEVELS, MOVES);

// The bands of the equaliser whose settings start at `first`, each in
// its own terms as `at` gives them.
fn bands(at: impl Fn(usize) -> f32, first: usize) -> [EqBand; EQ_EACH] {
    std::array::from_fn(|n| EqBand::read(&at, first + n * EQ_BAND_SETTINGS, 0.0))
}

pub struct KitRoom {
    rate: f32,
    // Whether the host is rendering to a file: the room then runs at
    // the host's own rate, which playing halves over 64 kHz.
    rendering: bool,
    // The When rendering setting as it was when the plugin was last
    // started: Best takes the full path in a render.
    render: usize,
    // When playing, as it stood then: As rendered takes it there too.
    played: usize,
    reverb: Reverb,
    // What is let into it is made thicker first. That is late, always by
    // as much, and the sound itself waits for it.
    thick: Thicken,
    waiting: [Delay; 2],
    thickness: f32,
    // Whether its filters for playing are the soonest there are, as that
    // setting stood when the plugin was last started.
    soon: bool,
    // What turns the room down under the sound, and shuts it after.
    way: MakeWay,
    // What is let into the room and what is let out of it.
    before: Eq,
    after: Eq,
    // The bands as they stood when the plugin was last started, so
    // that they are there from the first sample and not eased to.
    start: [[EqBand; EQ_EACH]; 2],
    // The settings of both as they were last read, each as the host holds
    // it: bands are made out of them again only when one has moved.
    banded: [[f64; EQ_SETTINGS]; 2],
    // The level made up for what each one's bands do, and whether each was
    // when the plugin was last started.
    made_up: [EqAutoGain; 2],
    makes_up: [bool; 2],
    // What the room was last set to: it is set again only when a
    // setting has moved.
    set: Option<Room>,
    // And what it is as the plugin starts, so that working it out is no
    // part of the first block.
    began: Option<Room>,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
    // The longest the room rings as it was last settled, and the
    // predelay before it, for the host.
    tail_secs: f32,
    tail: f32,
}

impl Plugin for KitRoom {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Reverb;
    const INFO: &'static Info = &Info {
        name: "Kit Room",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The kit's reverb, alone",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-room",
        vst3_processor: [0x6FC5_0705, 0x4D65_F1F2, 0x71F6_E7E9, 0xACEA_B1EC],
        vst3_controller: [0x5360_B19B, 0x4FD5_2525, 0xE963_733F, 0xEE2F_9920],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (860, 672),
        min_size: (645, 504),
    };

    // Its own settings, then the equaliser before the room and the
    // one after it.
    const PARAMS: &'static [Param] = &ALL;

    const METERS: &'static [Param] = &METERS;

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/room.js", "text/javascript", include_str!("../ui/room.js")),
        (
            "/capture.js",
            "text/javascript",
            include_str!("../ui/capture.js"),
        ),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            rendering: false,
            render: 0,
            played: 0,
            reverb: Reverb::new(rate),
            thick: Thicken::new(rate, false),
            waiting: std::array::from_fn(|_| Delay::new(1)),
            thickness: 0.0,
            soon: false,
            way: MakeWay::new(rate),
            before: Eq::new(rate),
            after: Eq::new(rate),
            start: [[EqBand::default(); EQ_EACH]; 2],
            banded: [[f64::NAN; EQ_SETTINGS]; 2],
            made_up: std::array::from_fn(|_| EqAutoGain::new(rate)),
            makes_up: [false; 2],
            set: None,
            began: None,
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            tail_secs: 2.6,
            tail: 0.0,
        }
    }

    const CARRIES: Option<kit::Carries> = Some(side::CARRIES);

    // Always something, or the last recording would be played on after
    // it was taken away.
    fn build(parts: &Parts) -> Option<Built> {
        Some(Box::new(Rooms::read(parts)))
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::<side::Listener>::default())
    }

    fn reopened(settings: &mut [f64], parts: &Parts) {
        side::reopened(settings, parts);
    }

    fn latency(&self) -> u32 {
        (self.thick.delay() + self.bands.delay()) as u32
    }

    // Long enough for the longest-ringing pitch to fall 60 dB, after
    // the predelay.
    fn tail(&self) -> u32 {
        (self.tail_secs * self.rate) as u32
    }

    // What thickens the room is late, and the Mix by band is by what its
    // bands need, both as
    // they stood when the plugin was last started.
    fn settle(&mut self, settings: &[f64]) {
        self.render = Self::PARAMS[RENDER].plain(settings[RENDER]).round() as usize;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]).round() as usize;
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
        let echoes = match at(ECHOES) >= 0.5 {
            true => ECHOES_LONGEST_S,
            false => 0.0,
        };
        let room = room_of(at);
        let longest = room
            .decay
            .points()
            .iter()
            .map(|p| p.secs)
            .fold(0.0, f32::max);
        self.tail_secs = longest + echoes + room.swell + at(PREDELAY) * 0.001;
        self.began = Some(room);
        self.thickness = at(THICKNESS) / 100.0;
        self.soon = at(FILTERS) > 0.5;
        self.start = [PRE, POST].map(|first| bands(at, first));
        self.makes_up = [0, 1].map(|k| at(AUTO_GAIN + k) > 0.5);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        let played = Self::PARAMS[PLAYED].plain(settings[PLAYED]).round() as u32;
        let soon = (at(FILTERS) > 0.5) as u32;
        BandMix::read(at, MIX, BANDS).latency_ms() * 4 + 2 * played + soon
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        let best = kit::takes_best(self.render, self.rendering, self.played);
        self.thick = Thicken::new(rate, Filters::of(best, self.soon));
        self.thick.start(self.thickness);
        self.waiting = std::array::from_fn(|_| Delay::new(self.thick.delay() + 1));
        self.reverb = match best {
            true => Reverb::whole(rate),
            false => Reverb::new(rate),
        }
        .with_echoes()
        .with_swell();
        self.way = MakeWay::new(rate);
        self.before = Eq::new(rate);
        self.after = Eq::new(rate);
        self.banded = [[f64::NAN; EQ_SETTINGS]; 2];
        for (eq, start) in [&mut self.before, &mut self.after]
            .into_iter()
            .zip(&self.start)
        {
            for (n, band) in start.iter().enumerate() {
                eq.set(n, band);
            }
            eq.settle();
        }
        for (k, start) in self.start.iter().enumerate() {
            let mut gain = EqAutoGain::new(rate);
            for (n, band) in start.iter().enumerate() {
                gain.set(n, band);
            }
            gain.turn(self.makes_up[k]);
            gain.settle();
            self.made_up[k] = gain;
        }
        self.set = self.began;
        if let Some(room) = &self.set {
            self.reverb.set(room);
            self.reverb.reset();
        }
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.tail = 0.0;
    }

    fn reset(&mut self) {
        self.reverb.reset();
        self.thick.reset();
        self.waiting.iter_mut().for_each(Delay::reset);
        self.way.reset();
        self.before.reset();
        self.after.reset();
        self.bands.reset();
        self.tail = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        // The room is set once a block, and only when a setting has
        // moved.
        let room = room_of(|i| block.value(i));
        let echoes = match room.shape {
            Some(_) => None,
            None => block
                .kept::<Rooms>()
                .and_then(|rooms| rooms.of(block.choice(ECHOES))),
        };
        self.reverb.set_echoes(echoes);
        if self.set != Some(room) {
            self.reverb.set(&room);
            self.set = Some(room);
        }
        // Apart from the room, since moving it works out no filters.
        self.reverb.set_predelay(block.value(PREDELAY));
        self.thick.set(block.value(THICKNESS) / 100.0);
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played == 1);
        let rate = match quality.rate {
            Rate::Fixed(log2) => Some(log2),
            Rate::Auto => None,
        };
        let late = self.thick.delay() as f32 + 1.0;
        self.way.set(Way {
            duck_db: block.value(DUCK),
            back_ms: block.value(BACK),
            // A frozen room is held for as long as it is frozen.
            gate_ms: if block.on(FREEZE) {
                0.0
            } else {
                block.value(GATE)
            },
        });

        // The equalisers are set once a block too, where any setting of
        // theirs has moved.
        let sets = [
            (EqSet::Before, &mut self.before, PRE),
            (EqSet::After, &mut self.after, POST),
        ];
        for (k, (set, eq, first)) in sets.into_iter().enumerate() {
            let mut moved = false;
            for (i, was) in self.banded[k].iter_mut().enumerate() {
                let is = block.norm(first + i);
                moved |= is != *was;
                *was = is;
            }
            if moved {
                for (n, band) in bands(|i| block.value(i), first).iter().enumerate() {
                    eq.set(n, band);
                    self.made_up[k].set(n, band);
                }
            }
            // A band heard by itself is heard as it is.
            let on = block.on(AUTO_GAIN + k) && block.hearing(set).is_none();
            self.made_up[k].turn(on);
        }
        // One band alone, while the editor asks for it: of what goes
        // into the room, or of what comes out of it.
        let change = block.hearing_change();
        self.before.hear_how(block.hearing(EqSet::Before), change);
        self.after.hear_how(block.hearing(EqSet::After), change);

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut rings = 0.0f32;
        for i in 0..block.frames() {
            let at = |ch: usize| block.input(ch).get(i).copied().unwrap_or(0.0);
            let ins = [at(0), at(1)];
            // Only what goes into the room is equalised before it,
            // and only what comes out of it after: the sound itself,
            // in the Mix, is as it came.
            let sent = self.before.next(ins[0], ins[1]);
            let up = self.made_up[0].gain();
            let sent = (sent.0 * up, sent.1 * up);
            let thick = self.thick.next(sent.0, sent.1, rate);
            let rung = self.reverb.next(thick.0, thick.1);
            // The sound itself waits as long as that is late.
            let dry = [0, 1].map(|ch| {
                self.waiting[ch].write(ins[ch]);
                self.waiting[ch].read(late)
            });
            // It is turned before what is let out of it, so a band
            // after the room that follows the level hears it turned.
            let gain = self.way.next(dry[0], dry[1]);
            let rung = (rung.0 * gain, rung.1 * gain);
            let (left, right) = self.after.next(rung.0, rung.1);
            let up = self.made_up[1].gain();
            let (left, right) = (left * up, right * up);
            // For the picture behind each one's curve.
            block.around(EqSet::Before, i, (ins[0], ins[1]), sent);
            block.around(EqSet::After, i, rung, (left, right));
            rings = rings.max(left.abs()).max(right.abs());
            let wet = [left, right];
            let mut outs = [0.0f32; 2];
            let (mut came, mut made) = (0.0, 0.0);
            for ch in 0..2 {
                // The Mix, plain or by band: by band it is late by
                // what the bands need.
                outs[ch] = self.bands.next(ch, dry[ch], wet[ch]);
                came += self.matcher.came(ch, dry[ch]);
                made += self.matcher.made(ch, outs[ch]);
            }
            // Matched to what came in before the output trim, which
            // is the person's own on top. What it is matched to waits
            // as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let gain = self.output.next(output) * self.matcher.next(came, made, matching);
            for (ch, out) in outs.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = out * gain;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        // The room alone, before the Mix: what is ringing in it.
        block.meter(TAIL, to_fraction(rings));
        for (set, eq) in [(EqSet::Before, &self.before), (EqSet::After, &self.after)] {
            if let Some(n) = block.levelled(set) {
                block.heard_level(eq.heard_db(n));
            }
        }
        for (eq, first) in [(&self.before, MOVED_BEFORE), (&self.after, MOVED_AFTER)] {
            for n in 0..EQ_EACH {
                let moved = eq.moved_db(n) / (2.0 * EQ_MOVED_DB);
                block.meter(first + n, 0.5 + moved as f64);
            }
        }
    }
}

kit_vst3::export!(KitRoom);
kit_clap::export!(KitRoom);
