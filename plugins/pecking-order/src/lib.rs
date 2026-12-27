//! Pecking Order: an echo that lines your notes up before it answers.
//! The last few notes played are kept as they sounded; once there are
//! as many as Notes asks for, or none has come for as long as Wait,
//! they are played back in order: lowest to highest, dullest to
//! brightest, softest to loudest or shortest to longest, in the
//! rhythm they were played in. The notes are the sound itself, cut
//! where each began, and nothing is shifted or made.

mod phrase;

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::{BandMix, Bands, Follow, Match, Smooth, TransientShape};
pub use phrase::{
    Asked, BRIGHTNESS, DOWN, EVEN, LENGTH, LOUDNESS, MOST_NOTES, Measure, OWN, PHRASES, PITCH,
    Phrases, TURN, UP, height, lined_up, middle_hz, slots,
};

// Indexes into PARAMS, for `Block`.
pub const ORDER: usize = 0;
pub const DIRECTION: usize = 1;
pub const NOTES: usize = 2;
pub const WAIT: usize = 3;
pub const SENSE: usize = 4;
pub const RHYTHM: usize = 5;
pub const KEEP: usize = 6;
pub const REPEATS: usize = 7;
pub const FIRST: usize = 8;
pub const FALL: usize = 9;
pub const FAN: usize = 10;
pub const OUTPUT: usize = 11;
pub const MIX: usize = 12;
pub const BYPASS: usize = 13;
pub const MATCH: usize = 14;
pub const KEY: usize = 15;
pub const BANDS: usize = 16;
pub const KEY_OF: usize = 28;
pub const KEY_FROM: usize = 29;
pub const KEY_TO: usize = 30;
pub const KEY_HEAR: usize = 31;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const GATHERED: usize = 2;
pub const COUNT: usize = 3;
pub const SOUNDING: usize = 4;
pub const TURNED: usize = 5;
pub const HEIGHTS: usize = 6;
pub const GAPS: usize = HEIGHTS + MOST_NOTES;
pub const LENGTHS: usize = GAPS + MOST_NOTES;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

pub struct PeckingOrder {
    rate: f32,
    phrases: Phrases,
    follow: Follow,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
}

impl Plugin for PeckingOrder {
    const CATEGORY: kit::Category = kit::Category::Delay;
    const INFO: &'static Info = &Info {
        name: "Pecking Order",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "An echo that plays your last few notes back in order, lowest to highest",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.pecking-order",
        vst3_processor: [0xADE0_D199, 0xA205_FB14, 0xE1BC_CFD7, 0x5177_586F],
        vst3_controller: [0xD601_0BF4, 0x5A71_20A5, 0x2FA7_83E0, 0xBBB1_2463],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 640),
        min_size: (615, 480),
    };

    // The ids are fixed for good once shipped.
    const PARAMS: &'static [Param] = &[
        list(0, "order", "Order by", "Order", &["Pitch", "Bright", "Loud", "Length"], PITCH)
            .about("What the notes are lined up by: how high, how bright, how loud or how long each one is"),
        list(1, "direction", "Direction", "Order", &["Up", "Down", "Turn"], UP)
            .about("Up starts with the lowest, dullest, softest or shortest; Turn goes up and down in turn"),
        range(2, "notes", "Notes", "Order", (2.0, 8.0, 4.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many notes make a phrase: the answer starts as the next note does"),
        range(3, "wait", "Wait", "Order", (200.0, 4000.0, 1200.0), "ms")
            .step(10.0)
            .decimals(0)
            .about("With no new note for this long, the phrase is answered with the notes there are"),
        range(4, "sense", "Sensitivity", "Order", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How small a hit counts as the start of a note"),
        list(5, "rhythm", "Rhythm", "Answer", &["Played", "Even", "Own"], PHRASES)
            .about("On the beats as you played them, evenly, or each note for as long as it sounded"),
        range(6, "keep", "Keep", "Answer", (5.0, 100.0, 100.0), "%")
            .decimals(0)
            .about("How much of its place each note fills before it is cut: low is clipped and dry"),
        range(7, "repeats", "Repeats", "Answer", (1.0, 4.0, 1.0), "")
            .step(1.0)
            .decimals(0)
            .about("How many times the phrase is answered"),
        range(8, "first", "First", "Answer", (-36.0, 6.0, -3.0), "dB")
            .decimals(1)
            .about("How loud the first answer is, against the notes as they were played"),
        range(9, "fall", "Fall", "Answer", (-24.0, 0.0, -4.0), "dB")
            .decimals(1)
            .about("How much quieter each answer is than the one before it"),
        range(10, "fan", "Fan", "Answer", (-100.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("Spreads the line, lowest on the left to highest on the right; under 0, the other way"),
        range(11, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        kit::mix(12),
        kit::bypass(13),
        kit::level_match(14),
        kit::key(15),
        kit::band_count(16),
        kit::band_border(17, 1),
        kit::band_border(18, 2),
        kit::band_border(19, 3),
        kit::band_border(20, 4),
        kit::band_border(21, 5),
        kit::band_mix(22, 1),
        kit::band_mix(23, 2),
        kit::band_mix(24, 3),
        kit::band_mix(25, 4),
        kit::band_mix(26, 5),
        kit::band_mix(27, 6),
        kit::key_of(28),
        kit::key_from(29),
        kit::key_to(30),
        kit::key_hear(31),
        // Ids 40 to 77 are the meters'.
    ];

    // A sidechain: another track's hits can be what cuts the notes.
    const KEY_IN: u32 = 2;
    // The phrase last answered, for the picture: how high each note
    // stands by what they are ordered by, and each one's place and
    // length as shares of the phrase, in the order they were played.
    const METERS: &'static [Param] = &[
        meter(40, "input", "In"),
        meter(41, "level", "Out"),
        meter(42, "gathered", "Gathered").fraction(),
        meter(43, "count", "Count").fraction(),
        meter(44, "sounding", "Sounding").fraction(),
        meter(45, "turned", "Turned").fraction(),
        meter(50, "h1", "Height 1").fraction(),
        meter(51, "h2", "Height 2").fraction(),
        meter(52, "h3", "Height 3").fraction(),
        meter(53, "h4", "Height 4").fraction(),
        meter(54, "h5", "Height 5").fraction(),
        meter(55, "h6", "Height 6").fraction(),
        meter(56, "h7", "Height 7").fraction(),
        meter(57, "h8", "Height 8").fraction(),
        meter(60, "g1", "Gap 1").fraction(),
        meter(61, "g2", "Gap 2").fraction(),
        meter(62, "g3", "Gap 3").fraction(),
        meter(63, "g4", "Gap 4").fraction(),
        meter(64, "g5", "Gap 5").fraction(),
        meter(65, "g6", "Gap 6").fraction(),
        meter(66, "g7", "Gap 7").fraction(),
        meter(67, "g8", "Gap 8").fraction(),
        meter(70, "l1", "Length 1").fraction(),
        meter(71, "l2", "Length 2").fraction(),
        meter(72, "l3", "Length 3").fraction(),
        meter(73, "l4", "Length 4").fraction(),
        meter(74, "l5", "Length 5").fraction(),
        meter(75, "l6", "Length 6").fraction(),
        meter(76, "l7", "Length 7").fraction(),
        meter(77, "l8", "Length 8").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/order.js",
            "text/javascript",
            include_str!("../ui/order.js"),
        ),
    ];

    fn new() -> Self {
        // A rate so low that nothing to speak of is kept until the
        // host says what its rate is.
        let rate = 1_000.0;
        Self {
            rate,
            phrases: Phrases::new(rate),
            follow: Follow::new(rate),
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
        }
    }

    fn settle(&mut self, settings: &[f64]) {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        BandMix::read(at, MIX, BANDS).latency_ms()
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        self.phrases = Phrases::new(rate);
        self.follow = Follow::new(rate);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(1.0, EASE_MS, rate);
    }

    // Only a Mix by band is late: an answer looks only back.
    fn latency(&self) -> u32 {
        self.bands.delay() as u32
    }

    // The longest wait, and four answers of the longest phrase.
    fn tail(&self) -> u32 {
        ((4.0 + 4.0 * phrase::LONGEST_S) * self.rate as f64) as u32
    }

    fn reset(&mut self) {
        self.phrases.reset();
        self.follow.reset();
        self.bands.reset();
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let hearing = block.on(KEY_HEAR);
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        self.phrases.listen(&TransientShape {
            sensitivity: block.value(SENSE) / 100.0,
            ..TransientShape::default()
        });
        let asked = Asked {
            order: block.choice(ORDER),
            direction: block.choice(DIRECTION),
            notes: block.value(NOTES).round() as usize,
            wait_ms: block.value(WAIT),
            rhythm: block.choice(RHYTHM),
            keep: block.value(KEEP) / 100.0,
            repeats: block.value(REPEATS).round() as usize,
            first_db: block.value(FIRST),
            fall_db: block.value(FALL),
            fan: block.value(FAN) / 100.0,
            // A slide from note to note is heard in the sound itself;
            // with the sidechain on only its hits cut.
            steps: !keyed,
        };
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let ins = [sample(block, 0, i), sample(block, 1, i)];
            let followed = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, followed.raw);
            let answer = self
                .phrases
                .next(ins, [followed.left, followed.right], &asked);
            let output = self.output.next(output);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate() {
                let dry = ins[ch];
                *out = self.bands.next(ch, dry, dry + answer[ch]);
                came += self.matcher.came(ch, dry);
                made += self.matcher.made(ch, *out);
            }
            // What it is matched to waits as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let gain = self.matcher.next(came, made, matching) * output;
            for (ch, out) in outs.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = match hearing {
                    true => [followed.left, followed.right][ch],
                    false => out * gain,
                };
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        self.tell(block, &asked);
    }
}

impl PeckingOrder {
    // What the picture is drawn from.
    fn tell(&self, block: &mut Block, asked: &Asked) {
        let of = |n: usize| n as f64 / MOST_NOTES as f64;
        let shown = self.phrases.shown();
        block.meter(GATHERED, of(self.phrases.gathered()));
        block.meter(COUNT, of(shown.count));
        block.meter(
            SOUNDING,
            shown
                .sounding
                .map_or(0.0, |k| (k + 1) as f64 / (MOST_NOTES + 1) as f64),
        );
        block.meter(TURNED, if shown.turned { 1.0 } else { 0.0 });
        let whole = shown.gaps().iter().sum::<f64>().max(1.0);
        for k in 0..MOST_NOTES {
            let (high, gap, long) = match k < shown.count {
                true => {
                    let note = &shown.notes[k];
                    (
                        height(note, asked.order, self.rate),
                        note.gap / whole,
                        note.long / whole,
                    )
                }
                false => (0.0, 0.0, 0.0),
            };
            block.meter(HEIGHTS + k, high);
            block.meter(GAPS + k, gap);
            block.meter(LENGTHS + k, long.min(1.0));
        }
    }
}

// Sample `i` of sidechain channel `ch`: silence if nothing is routed.
#[inline]
fn key_sample(block: &Block, ch: usize, i: usize) -> f32 {
    block
        .key(ch)
        .map_or(0.0, |buf| buf.get(i).copied().unwrap_or(0.0))
}

// Sample `i` of input `ch`; a mono input answers for both sides.
#[inline]
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(PeckingOrder);
kit_clap::export!(PeckingOrder);
