//! Slide Rule: a passive equaliser of the fifties, the first kind to be
//! worked by slides, with its circuit run as it is wired. Two slides, a
//! low one and a high one, each of notches 2 dB apart. Every move it
//! makes is made twice, by a coil in the sound's way and by its answer
//! in the way down to ground, so what drives it hardly feels it; and
//! the coils are wound on a core that drags, fills and lets go as a
//! real metal does.
//!
//! What it is made of and how the slides wire it is `values`. The
//! circuit is run by the kit (`kit_dsp::Circuit`) on one of the kit's
//! three metals, through the kit's oversampler since it bends.

pub mod values;

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, list, meter, quality, range};
use kit_dsp::{Bend, Circuit, Coupling, Delay, Filters, Match, Need, Oversampled, Reach, Smooth};
use values::{CORES, FULL_SCALE_VOLTS, HIGH_HZ, LOW_HZ, Slides};

// Indexes into PARAMS, for `Block`.
pub const GAIN_IN: usize = 0;
pub const LOW: usize = 1;
pub const LOW_AT: usize = 2;
pub const HIGH: usize = 3;
pub const HIGH_AT: usize = 4;
pub const CORE: usize = 5;
pub const MIX: usize = 6;
pub const OUTPUT: usize = 7;
pub const BYPASS: usize = 8;
pub const MATCH: usize = 9;
pub const OVERSAMPLING: usize = 10;
pub const RENDER: usize = 11;
pub const LEVEL_LINK: usize = 12;
pub const FILTERS: usize = 13;
pub const PLAYED: usize = 14;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
/// How full the core of the coil each slide has in use is, and of the
/// second the high one has when it lifts: with one where its metal is
/// as full as it goes.
pub const FULL_LOW: usize = 2;
pub const FULL_HIGH: usize = 3;
pub const FULL_FOOT: usize = 4;

// How fast a moved level is followed, in ms.
const EASE_MS: f32 = 20.0;
// How fast a slide follows its setting, in dB a ms. A straight line, so
// that it gets to the middle, which is where its coil is changed.
const SLIDES: f32 = 0.25;
// How often a moving slide wires the circuit again, in samples.
const WIRES: usize = 2;
// How long the meters of the cores take to fall back, in seconds.
const FALLS: f32 = 0.3;
// From here up it is as the circuit has it to the top of hearing, to a
// fifth of a decibel. Choosing for itself, it is run no slower.
const PLAIN_ENOUGH: f32 = 160_000.0;

// How many times a rate is doubled to get there.
fn doublings(rate: f32) -> usize {
    (0..3)
        .find(|n| rate * (1 << n) as f32 >= PLAIN_ENOUGH)
        .unwrap_or(2)
}

/// One side's sound through the circuit, and what is lost put back.
#[derive(Debug, Clone, Copy)]
pub struct Board {
    circuit: Circuit,
    offset: Coupling,
    up: f64,
    down: f64,
}

impl Board {
    fn new(rate: f32) -> Self {
        let (core, beside) = values::core(0);
        Self {
            circuit: Circuit::new(rate, &values::wiring(&Slides::default(), beside), &core),
            offset: Coupling::new(rate),
            // A source has twice what stands at a line it is matched to.
            up: 2.0 * FULL_SCALE_VOLTS,
            down: 1.0 / (2.0 * FULL_SCALE_VOLTS * values::flat()),
        }
    }

    fn reset(&mut self) {
        self.circuit.reset();
        self.offset.reset();
    }

    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let x = x as f64;
        let y = self.circuit.next(x * self.up) * self.down;
        (y - self.offset.standing(x, y)) as f32
    }

    fn reach(&self) -> Reach {
        self.circuit.reach()
    }
}

impl Bend for Board {
    fn retune(&mut self, rate: f32) {
        self.circuit.retune(rate);
        self.offset.retune(rate);
    }
}

// Where the hands are: the slides, and which core.
type Hands = (Slides, usize);

pub struct SlideRule {
    rate: f32,
    rendering: bool,
    // As those settings stood when the plugin was last started: whether
    // the filters for playing are the soonest there are, and whether
    // what a render at Best gets is what is played.
    soon: bool,
    played: bool,
    // Boxed: a host makes plugins on a small stack.
    boards: [Box<Oversampled<Board>>; 2],
    needs: [Need; 2],
    // The sound as it came, waiting as long as the oversampler is late.
    waiting: [Delay; 2],
    matcher: Match,
    // The levels move in decibels, so that one turned up as far as the
    // other is turned down leaves the sound as loud all the way.
    gain_in: Smooth,
    mix: Smooth,
    output: Smooth,
    // Nothing has been played yet, so there is nothing to ease from.
    fresh: bool,
    // None until they have been told.
    hands: Option<Hands>,
    until: usize,
    // The meters that fall back.
    held: [f32; 3],
}

// `from` moved toward `to` by at most `most`, by way of the middle where
// what is there has to change first.
fn slid(from: f64, to: f64, most: f64, change: bool) -> f64 {
    let to = if change { 0.0 } else { to };
    from + (to - from).clamp(-most, most)
}

// The hands moved on by some samples, `most` dB either way. A coil or a
// core is changed with its slide in the middle, where it carries
// nothing and nothing is heard of it.
fn moved((now, core): Hands, (want, wants): Hands, most: f64) -> Hands {
    let recore = core != wants;
    let still = now.low == 0.0 && now.high == 0.0;
    // A cut has no pitch to change.
    let low_changes = now.low > 0.0 && now.low_at != want.low_at;
    let high_changes = now.high > 0.0 && now.high_at != want.high_at;
    (
        Slides {
            low: slid(now.low, want.low, most, recore && !still || low_changes),
            low_at: if low_changes { now.low_at } else { want.low_at },
            high: slid(now.high, want.high, most, recore && !still || high_changes),
            high_at: if high_changes {
                now.high_at
            } else {
                want.high_at
            },
        },
        if still { wants } else { core },
    )
}

impl SlideRule {
    // Moves the hands on by `samples` toward `want`, and wires both
    // sides if anything moved.
    fn slide(&mut self, want: Hands, samples: usize) {
        let now = match self.hands {
            None => want,
            Some(now) if now == want => return,
            Some(now) => moved(
                now,
                want,
                (SLIDES * 1000.0 * samples as f32 / self.rate) as f64,
            ),
        };
        self.hands = Some(now);
        let (core, beside) = values::core(now.1);
        let wiring = values::wiring(&now.0, beside);
        for board in &mut self.boards {
            board.each(|b| {
                b.circuit.wind(&core);
                b.circuit.wire(&wiring);
            });
        }
    }
}

impl Plugin for SlideRule {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Eq;
    const INFO: &'static Info = &Info {
        name: "Slide Rule",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Two slides, five coils, and a core that drags",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.slide-rule",
        vst3_processor: [0x6CB3_DD29, 0x2CA0_6A82, 0xAAEF_54B8, 0x0BA5_49C5],
        vst3_controller: [0xC626_7774, 0x3510_B32B, 0x7F00_F076, 0x9093_0082],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (860, 700),
        min_size: (645, 525),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        kit::input_level(0)
            .about("How hard the coils are worked. At 0 dB full scale is a loud line, 24 dB over 0.775 volts"),
        range(1, "low", "Low", "Low", (-16.0, 12.0, 0.0), "dB")
            .step(0.1)
            .decimals(1)
            .about("The low slide. Its notches are 2 dB apart, and it stops between them too"),
        list(2, "low_at", "Low pitch", "Low", &LOW_HZ, 0)
            .short("Pitch")
            .about("Where the low slide lifts. A cut has one shape, and does not hear this"),
        range(3, "high", "High", "High", (-16.0, 12.0, 0.0), "dB")
            .step(0.1)
            .decimals(1)
            .about("The high slide: a peak where it lifts, and a slope down from the middle where it cuts"),
        list(4, "high_at", "High pitch", "High", &HIGH_HZ, 2)
            .short("Pitch")
            .about("Where the high slide lifts. A cut has one shape, and does not hear this"),
        list(5, "wound", "Core", "Coils", &CORES, 0)
            .about("What the coils are wound on. Dust fills late and slowly, nickel is clean and then full, steel drags at any level"),
        kit::mix(6),
        kit::output_level(7),
        // Ids 8 to 12 are the meters'.
        kit::bypass(13),
        kit::level_match(14),
        kit::oversampling(15),
        kit::render_quality(16),
        kit::level_link(17),
        kit::filters(18),
        kit::play_best(19),
    ];

    const METERS: &'static [Param] = &[
        meter(8, "level", "Out"),
        meter(9, "input", "In"),
        meter(10, "full_low", "Low coil").fraction(),
        meter(11, "full_high", "High coil").fraction(),
        meter(12, "full_foot", "High coil to ground").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/wires.js",
            "text/javascript",
            include_str!("../ui/wires.js"),
        ),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            rendering: false,
            soon: false,
            played: false,
            boards: std::array::from_fn(|_| {
                Box::new(Oversampled::new(rate, false, Board::new(rate)))
            }),
            needs: [Need::new(rate); 2],
            waiting: std::array::from_fn(|_| Delay::new(1)),
            matcher: Match::new(rate),
            gain_in: Smooth::new(0.0, EASE_MS, rate),
            mix: Smooth::new(1.0, EASE_MS, rate),
            output: Smooth::new(0.0, EASE_MS, rate),
            fresh: true,
            hands: None,
            until: 0,
            held: [0.0; 3],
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
        self.boards[0].delay() as u32
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        self.boards = std::array::from_fn(|_| {
            Box::new(Oversampled::new(
                rate,
                Filters::of(self.rendering || self.played, self.soon),
                Board::new(rate),
            ))
        });
        self.needs = [Need::new(rate); 2];
        let late = self.boards[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.matcher = Match::new(rate);
        for eased in [&mut self.gain_in, &mut self.mix, &mut self.output] {
            *eased = Smooth::new(0.0, EASE_MS, rate);
        }
        self.fresh = true;
        (self.hands, self.until) = (None, 0);
        self.held = [0.0; 3];
    }

    fn reset(&mut self) {
        self.needs.iter_mut().for_each(Need::reset);
        self.boards.iter_mut().for_each(|b| b.reset(Board::reset));
        self.waiting.iter_mut().for_each(Delay::reset);
        self.held = [0.0; 3];
    }

    fn process(&mut self, block: &mut Block) {
        let gain_in = block.value(GAIN_IN);
        let mix = block.value(MIX) / 100.0;
        let output = block.value(OUTPUT);
        if std::mem::take(&mut self.fresh) {
            self.gain_in.snap(gain_in);
            self.mix.snap(mix);
            self.output.snap(output);
        }
        let matching = block.choice(MATCH) == 1;
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played);
        let want = (
            Slides {
                low: block.value(LOW) as f64,
                low_at: block.choice(LOW_AT),
                high: block.value(HIGH) as f64,
                high_at: block.choice(HIGH_AT),
            },
            block.choice(CORE),
        );
        let least = doublings(self.rate);
        let late = self.boards[0].delay();

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut most = [0.0f32; 3];
        let sides = block.outputs().min(2);
        for i in 0..block.frames() {
            if self.until == 0 || self.hands.is_none() {
                self.slide(want, WIRES);
                self.until = WIRES;
            }
            self.until -= 1;
            let gain_in = db_to_gain(self.gain_in.next(gain_in));
            let output = db_to_gain(self.output.next(output));
            let mix = self.mix.next(mix);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate().take(sides) {
                let x = block.input(ch).get(i).copied().unwrap_or(0.0);
                let board = &mut self.boards[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => self.needs[ch].next(x, board.inner().reach()).max(least),
                };
                let bent = board.next(x * gain_in, 0.0, rate, |b, x, _| b.next(x));
                let circuit = &board.inner().circuit;
                let full = |at: usize| circuit.full(at).abs() as f32;
                let reads = [
                    full(values::LOW_LIFT).max(full(values::LOW_DROP)),
                    full(values::HIGH_TOP).max(full(values::HIGH_DROP)),
                    full(values::HIGH_FOOT),
                ];
                for (most, now) in most.iter_mut().zip(reads) {
                    *most = most.max(now);
                }
                // What it is mixed with is the sound pushed in as hard,
                // and waits as long as this is late.
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late as f32 + 1.0);
                *out = dry * gain_in + (bent - dry * gain_in) * mix;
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
            block.meter(FULL_LOW + n, held.min(1.0) as f64);
        }
    }
}

kit_vst3::export!(SlideRule);
kit_clap::export!(SlideRule);
