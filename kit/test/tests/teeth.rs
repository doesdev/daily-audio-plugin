//! The checks must fail a plugin that breaks them, or they are worth
//! nothing: a deliberately bad plugin for each, and a good one that
//! passes them all.

use kit::{Block, Info, Param, Plugin, Role, meter, range};
use kit_test::checks;

#[global_allocator]
static ALLOC: kit_test::Counting = kit_test::Counting;

const fn info(clap_id: &'static str, n: u32) -> Info {
    Info {
        name: "Bad",
        vendor: "kit",
        url: "",
        description: "",
        version: "0.0.0",
        clap_id,
        vst3_processor: [n, 1, 1, 1],
        vst3_controller: [n, 2, 2, 2],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (400, 300),
        min_size: (200, 100),
    }
}

const GAIN: Param = range(0, "gain", "Gain", "", (0.0, 2.0, 1.0), "");

// How each plugin below goes wrong, in its `process`.
#[derive(Clone, Copy, PartialEq)]
enum Fault {
    None,
    Allocates,
    NotANumber,
    HearsTheBlock,
    Random,
    Silent,
    StopsAtLowRates,
    BlowsUpAtHighRates,
}

struct Bad<const F: u8> {
    scratch: Vec<f32>,
    calls: u32,
    rate: f32,
    // A filter's state, for the fault that only goes wrong far up.
    grown: f32,
}

fn fault(f: u8) -> Fault {
    [
        Fault::None,
        Fault::Allocates,
        Fault::NotANumber,
        Fault::HearsTheBlock,
        Fault::Random,
        Fault::Silent,
        Fault::StopsAtLowRates,
        Fault::BlowsUpAtHighRates,
    ][f as usize]
}

impl<const F: u8> Plugin for Bad<F> {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.bad", F as u32 + 100);
    const PARAMS: &'static [Param] = &[GAIN];

    fn new() -> Self {
        Self {
            scratch: Vec::new(),
            calls: 0,
            rate: 48_000.0,
            grown: 1.0,
        }
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.rate = rate;
        // Brimful 0.1.0's fault: a border kept above 1 kHz and under
        // the top of the rate, with no room between the two at a rate
        // of a kilohertz or so.
        if fault(F) == Fault::StopsAtLowRates {
            let _ = 2_000.0f32.clamp(1000.0, 0.45 * rate);
        }
    }

    fn process(&mut self, block: &mut Block) {
        let fault = fault(F);
        self.calls += 1;
        if fault == Fault::Allocates {
            self.scratch = vec![0.0; block.frames()];
        }
        let frames = block.frames();
        let gain = match fault {
            Fault::NotANumber if block.value(0) > 1.9 => f32::NAN,
            Fault::HearsTheBlock => 1.0 / frames as f32,
            Fault::Random => {
                let here = &self.calls as *const u32 as usize;
                1.0 + (here % 97) as f32 * 1e-3 * (std::process::id() % 7) as f32
                    + std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0.0, |d| d.subsec_nanos() as f32 * 1e-12)
            }
            Fault::Silent => 0.0,
            // A sum that only grows far over the usual rates: a few
            // blocks in it is no longer a number.
            Fault::BlowsUpAtHighRates if self.rate > 500_000.0 => {
                self.grown *= 1e12;
                self.grown * self.grown
            }
            _ => block.value(0),
        };
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output
                .iter_mut()
                .zip(input)
                .for_each(|(o, i)| *o = i * gain);
        }
    }
}

type Good = Bad<0>;

#[test]
fn a_sound_plugin_passes_every_check() {
    checks::spec_is_sound::<Good>();
    checks::output_is_finite::<Good>();
    checks::sounds_at_its_defaults::<Good>();
    checks::is_deterministic::<Good>();
    checks::block_size_is_not_heard::<Good>();
    checks::never_allocates::<Good>();
    checks::loads_in_every_format::<Good>();
}

#[test]
fn a_sound_plugin_plays_at_any_rate() {
    checks::plays_at_any_rate_a_host_may_ask_for::<Good>();
}

#[test]
#[should_panic(expected = "min > max")]
fn a_plugin_that_stops_at_a_low_rate_is_caught() {
    checks::plays_at_any_rate_a_host_may_ask_for::<Bad<6>>();
}

#[test]
#[should_panic(expected = "768000 Hz")]
fn a_plugin_that_goes_wrong_far_over_the_usual_rates_is_caught() {
    checks::plays_at_any_rate_a_host_may_ask_for::<Bad<7>>();
}

#[test]
#[should_panic(expected = "allocations or frees")]
fn allocating_in_process_is_caught() {
    checks::never_allocates::<Bad<1>>();
}

#[test]
#[should_panic(expected = "everything up")]
fn a_setting_that_makes_nan_is_caught() {
    checks::output_is_finite::<Bad<2>>();
}

#[test]
#[should_panic(expected = "blocks of 32 and of 1024 differ")]
fn hearing_the_block_size_is_caught() {
    checks::block_size_is_not_heard::<Bad<3>>();
}

#[test]
#[should_panic(expected = "two runs part")]
fn randomness_without_a_seed_is_caught() {
    checks::is_deterministic::<Bad<4>>();
}

#[test]
#[should_panic(expected = "came out at a peak of 0")]
fn a_plugin_that_makes_no_sound_is_caught() {
    checks::sounds_at_its_defaults::<Bad<5>>();
}

// A spec no host could load: an id used twice and a default out of
// range.
struct Muddled;

impl Plugin for Muddled {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("muddled", 1);
    const PARAMS: &'static [Param] = &[GAIN, range(0, "tone", "Tone", "", (0.0, 1.0, 5.0), "")];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, _block: &mut Block) {}
}

#[test]
fn a_muddled_spec_is_caught_for_each_thing_wrong() {
    let problems = kit::Spec::of::<Muddled>().problems();
    let wanted = [
        "tone: id 0 is used twice",
        "tone: default 5 is not a value it can hold",
        "CLAP id \"muddled\" is not reverse-domain",
    ];

    for want in wanted {
        assert!(problems.iter().any(|p| p == want), "{want}: {problems:?}");
    }
    assert_eq!(problems.len(), wanted.len(), "{problems:?}");
}

// A plugin that does not say what kind it is, and one that says an
// instrument's kind while being an effect.
struct Unsaid;
struct Miscast;

impl Plugin for Unsaid {
    const INFO: &'static Info = &info("dev.kit.unsaid", 300);
    const PARAMS: &'static [Param] = &[GAIN];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, _block: &mut Block) {}
}

impl Plugin for Miscast {
    const CATEGORY: kit::Category = kit::Category::Synth;
    const INFO: &'static Info = &info("dev.kit.miscast", 301);
    const PARAMS: &'static [Param] = &[GAIN];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, _block: &mut Block) {}
}

#[test]
#[should_panic(expected = "say what kind of plugin this is")]
fn a_plugin_that_does_not_say_its_kind_is_caught() {
    checks::spec_is_sound::<Unsaid>();
}

#[test]
#[should_panic(expected = "Synth is not a kind of Effect")]
fn an_effect_filed_as_an_instrument_is_caught() {
    checks::spec_is_sound::<Miscast>();
}

// A plugin that works harder once the sound has gone than while it
// played, the way a ringing filter left to denormals does. It does
// the extra work itself, since what a denormal costs is the
// processor's business: on some it is eight times, on the machines
// CI runs on next to nothing, and a check must bite on both.
struct Restless<const NOTES: bool> {
    held: f32,
}

impl<const NOTES: bool> Plugin for Restless<NOTES> {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &Info {
        midi_in: NOTES,
        ..info("dev.kit.restless", 302)
    };
    const PARAMS: &'static [Param] = &[GAIN];

    fn new() -> Self {
        Self { held: 0.0 }
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            for (o, i) in output.iter_mut().zip(input) {
                self.held = self.held * 0.97 + *i;
                let turns = if self.held.abs() < 1e-6 { 400 } else { 20 };
                let mut sum = 0.0f32;
                for n in 0..turns {
                    sum += std::hint::black_box(self.held + n as f32).sin();
                }
                *o = self.held + sum * 0.0;
            }
        }
    }
}

#[test]
#[should_panic(expected = "silence after a sound costs")]
fn a_tail_that_costs_more_than_the_sound_is_caught() {
    checks::a_tail_costs_no_more_than_the_sound::<Restless<false>>();
}

#[test]
#[should_panic(expected = "silence after a sound costs")]
fn a_tail_that_costs_more_is_caught_in_an_effect_that_takes_notes_too() {
    checks::a_tail_costs_no_more_than_the_sound::<Restless<true>>();
}

// The other half: that nothing a plugin does in the runner meets a
// denormal at all, which no clock is needed to see.
struct Tiny;

impl Plugin for Tiny {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.tiny", 303);
    const PARAMS: &'static [Param] = &[GAIN];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        // Half the smallest whole float is a denormal, or nothing.
        let half = std::hint::black_box(f32::MIN_POSITIVE) * std::hint::black_box(0.5);
        for ch in 0..block.outputs() {
            let (_, output) = block.io(ch);
            output.fill(if half == 0.0 { 0.0 } else { 1.0 });
        }
    }
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[test]
fn a_plugin_in_the_runner_never_meets_a_denormal() {
    let mut runner = kit::Runner::<Tiny>::new(48_000.0, 64);
    let mut met = 0.0f32;
    runner.run(
        64,
        kit::Transport::default(),
        |_, _, into| into.fill(0.0),
        |_, _, out| met = met.max(out.iter().fold(0.0, |a, b| a.max(*b))),
        |_| {},
    );
    assert_eq!(met, 0.0);
}

// With a Mix, and a path that is not quite the sound even at none of
// it: a thousandth quieter, as a filter left in the way would be.
struct Smeared;

impl Plugin for Smeared {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.smeared", 304);
    const PARAMS: &'static [Param] = &[kit::mix(1)];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            for (o, i) in output.iter_mut().zip(input) {
                *o = i * 0.999;
            }
        }
    }
}

#[test]
#[should_panic(expected = "at no mix the left is off by")]
fn a_path_that_is_not_the_sound_at_no_mix_is_caught() {
    checks::at_no_mix_it_gives_back_what_it_was_given::<Smeared>();
}

// With a Mix and a stage after it that is not the sound's own path: a
// thousandth quieter while its switch is on. It says the switch off
// puts that stage at rest, and with it off the Mix's path is the sound.
struct Capped;

impl Plugin for Capped {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.capped", 320);
    const PARAMS: &'static [Param] = &[kit::mix(1), kit::toggle(2, "cap", "Cap", "Main", true)];
    const PAST_THE_MIX: &'static [(&'static str, f64)] = &[("cap", 0.0)];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        let cap = if block.on(1) { 0.999 } else { 1.0 };
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            for (o, i) in output.iter_mut().zip(input) {
                *o = i * cap;
            }
        }
    }
}

#[test]
fn a_stage_after_the_mix_put_at_rest_as_the_plugin_says_leaves_the_mix_to_be_judged() {
    checks::at_no_mix_it_gives_back_what_it_was_given::<Capped>();
}

// The same, saying a setting it does not have puts the stage at rest.
struct Miscapped;

impl Plugin for Miscapped {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.miscapped", 321);
    const PARAMS: &'static [Param] = &[kit::mix(1)];
    const PAST_THE_MIX: &'static [(&'static str, f64)] = &[("cap", 0.0)];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output.copy_from_slice(input);
        }
    }
}

#[test]
#[should_panic(expected = "which is not a setting")]
fn a_stage_after_the_mix_put_at_rest_by_a_setting_it_does_not_have_is_caught() {
    checks::at_no_mix_it_gives_back_what_it_was_given::<Miscapped>();
}

// Offers the middle alone and gives the whole sound.
struct Leaky;

impl Plugin for Leaky {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.leaky", 305);
    const PARAMS: &'static [Param] = &[kit::listen(1)];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output.copy_from_slice(input);
        }
    }
}

#[test]
#[should_panic(expected = "the middle alone has")]
fn a_solo_that_leaks_the_other_half_is_caught() {
    checks::a_half_heard_alone_is_that_half_alone::<Leaky>();
}

// Says it bends the sides, and lets a little of them into the middle
// on the way: heard in mono, where nothing done to the sides should
// be.
struct Spilled;

impl Plugin for Spilled {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.spilled", 306);
    const PARAMS: &'static [Param] = &[GAIN];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        for i in 0..block.frames() {
            let (left, right) = (block.input(0)[i], block.input(1)[i]);
            let (mid, side) = ((left + right) * 0.5, (left - right) * 0.5);
            let (mid, side) = (mid + side * 0.001, side.tanh());
            let (l, r) = (mid + side, mid - side);
            block.output(0)[i] = l;
            block.output(1)[i] = r;
        }
    }
}

#[test]
#[should_panic(expected = "the middle were not to be touched")]
fn a_bend_of_the_sides_that_reaches_the_middle_is_caught() {
    checks::the_half_not_bent_is_left_as_it_was::<Spilled>(&[], checks::Half::Side);
}

// A bend that is not nought at nought, as a valve off its resting
// point is: with nothing on the sides it puts a steady offset there.
struct Offset;

impl Plugin for Offset {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.offset", 307);
    const PARAMS: &'static [Param] = &[GAIN];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        for i in 0..block.frames() {
            let (left, right) = (block.input(0)[i], block.input(1)[i]);
            let (mid, side) = ((left + right) * 0.5, (left - right) * 0.5);
            let side = (side + 0.2).tanh();
            let (l, r) = (mid + side, mid - side);
            block.output(0)[i] = l;
            block.output(1)[i] = r;
        }
    }
}

#[test]
#[should_panic(expected = "the sides were silent going in")]
fn a_bend_that_fills_a_silent_half_is_caught() {
    checks::nothing_is_put_on_a_half_that_was_silent::<Offset>(&[], checks::Half::Side);
}

// Offers the guard for bass on the sides and does nothing about it.
struct Unguarded;

impl Plugin for Unguarded {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.unguarded", 308);
    const PARAMS: &'static [Param] = &[kit::mix(1), kit::sides_from(2)];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output.copy_from_slice(input);
        }
    }
}

#[test]
#[should_panic(expected = "bass left on the sides")]
fn a_guard_that_guards_nothing_is_caught() {
    checks::the_guard_keeps_the_bass_in_the_middle::<Unguarded>();
}

#[test]
#[should_panic(expected = "not how fast it falls")]
fn a_guard_with_no_choice_of_slope_is_caught() {
    checks::the_guard_falls_as_fast_as_it_says::<Unguarded>();
}

// Has the guard and says it has three slopes: 0 has the first at all, 1
// takes the second from the sides and leaves the middle unturned.
struct Sloped<const F: u8>(kit_dsp::MidSide, kit_dsp::MidSide);

impl<const F: u8> Plugin for Sloped<F> {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.sloped", 342);
    const PARAMS: &'static [Param] = &[kit::mix(1), kit::sides_from(2), kit::sides_slope(3)];

    fn new() -> Self {
        Self(
            kit_dsp::MidSide::new(48_000.0),
            kit_dsp::MidSide::new(48_000.0),
        )
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        (self.0, self.1) = (kit_dsp::MidSide::new(rate), kit_dsp::MidSide::new(rate));
    }

    fn process(&mut self, block: &mut Block) {
        let (hz, steep) = (block.value(1), block.choice(2) > 0);
        self.0.guard(hz, 0);
        self.1.guard(hz, 1);
        for i in 0..block.frames() {
            let (mid, side) = kit_dsp::encode(block.input(0)[i], block.input(1)[i]);
            let gentle = self.0.weigh(mid, side, 0.0, 0);
            let twice = self.1.weigh(mid, side, 0.0, 0);
            let (mid, side) = match (steep, F) {
                (true, 1) => (gentle.0, twice.1),
                _ => gentle,
            };
            (block.output(0)[i], block.output(1)[i]) = kit_dsp::decode(mid, side);
        }
    }
}

#[test]
#[should_panic(expected = "at 24 dB/oct an octave under the guard")]
fn a_steeper_slope_that_is_no_steeper_is_caught() {
    checks::the_guard_falls_as_fast_as_it_says::<Sloped<0>>();
}

#[test]
#[should_panic(expected = "degrees apart")]
fn a_steeper_slope_that_turns_one_half_alone_is_caught() {
    checks::the_guard_falls_as_fast_as_it_says::<Sloped<1>>();
}

#[test]
#[should_panic(expected = "no makeup for what it takes")]
fn a_guard_that_makes_nothing_up_is_caught() {
    checks::the_guard_gives_back_what_it_takes::<Unguarded>();
}

// Says it puts what the guard takes into the middle: 0 does not, 1 puts
// it in as it is, so that a bass on the left comes back twice over, and
// 2 does it right and has no way to hear what is taken.
struct Made<const F: u8>(kit_dsp::MidSide);

impl<const F: u8> Plugin for Made<F> {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.made", 343);
    const PARAMS: &'static [Param] = &[kit::mix(1), kit::sides_from(2), kit::sides_makeup(3)];

    fn new() -> Self {
        Self(kit_dsp::MidSide::new(48_000.0))
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.0 = kit_dsp::MidSide::new(rate);
    }

    fn process(&mut self, block: &mut Block) {
        let made = block.value(2) / 100.0;
        self.0.make_up(if F == 2 { made } else { 0.0 }, false);
        self.0.guard(block.value(1), 0);
        for i in 0..block.frames() {
            let (mid, side) = kit_dsp::encode(block.input(0)[i], block.input(1)[i]);
            let (a, b) = self.0.weigh(mid, side, 0.0, 0);
            let more = if F == 1 { made * (side - b) } else { 0.0 };
            (block.output(0)[i], block.output(1)[i]) = kit_dsp::decode(a + more, b);
        }
    }
}

#[test]
#[should_panic(expected = "a bass on the left is -3")]
fn a_makeup_that_adds_nothing_is_caught() {
    checks::the_guard_gives_back_what_it_takes::<Made<0>>();
}

#[test]
#[should_panic(expected = "a bass on the left is")]
fn a_makeup_that_falls_in_with_the_middle_is_caught() {
    checks::the_guard_gives_back_what_it_takes::<Made<1>>();
}

#[test]
#[should_panic(expected = "what is taken, heard alone")]
fn a_guard_whose_taking_cannot_be_heard_is_caught() {
    checks::the_guard_gives_back_what_it_takes::<Made<2>>();
}

// Has the guard and the two settings that say how much it takes and how
// high it goes: 0 heeds neither, 1 heeds how much by a gain on all of the
// sides, and 2 heeds how much and never goes higher.
struct Shared<const F: u8>(kit_dsp::MidSide);

impl<const F: u8> Plugin for Shared<F> {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.shared", 348);
    const PARAMS: &'static [Param] = &[
        kit::mix(1),
        kit::sides_from(2),
        kit::sides_taken(3),
        kit::sides_higher(4),
    ];

    fn new() -> Self {
        Self(kit_dsp::MidSide::new(48_000.0))
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.0 = kit_dsp::MidSide::new(rate);
    }

    fn process(&mut self, block: &mut Block) {
        let share = block.value(2) / 100.0;
        self.0.take(if F == 2 { share } else { 1.0 });
        self.0.guard(block.value(1), 0);
        for i in 0..block.frames() {
            let (mid, side) = kit_dsp::encode(block.input(0)[i], block.input(1)[i]);
            let (a, b) = self.0.weigh(mid, side, 0.0, 0);
            let b = if F == 1 && share < 1.0 { 0.6 * side } else { b };
            (block.output(0)[i], block.output(1)[i]) = kit_dsp::decode(a, b);
        }
    }
}

#[test]
#[should_panic(expected = "not how much it takes")]
fn a_guard_that_takes_all_or_nothing_is_caught() {
    checks::the_guard_takes_as_much_and_goes_as_high_as_it_is_asked_to::<Unguarded>();
}

#[test]
#[should_panic(expected = "50% taken under 200 Hz: an octave under it the sides are at -14")]
fn a_guard_that_does_not_heed_how_much_is_caught() {
    checks::the_guard_takes_as_much_and_goes_as_high_as_it_is_asked_to::<Shared<0>>();
}

#[test]
#[should_panic(expected = "degrees apart")]
fn a_guard_that_gives_some_back_out_of_step_is_caught() {
    checks::the_guard_takes_as_much_and_goes_as_high_as_it_is_asked_to::<Shared<1>>();
}

#[test]
#[should_panic(expected = "100% taken under 2000 Hz")]
fn a_guard_that_stops_at_300_hz_is_caught() {
    checks::the_guard_takes_as_much_and_goes_as_high_as_it_is_asked_to::<Shared<2>>();
}

#[test]
#[should_panic(expected = "what goes into the guard is not seen")]
fn a_guard_that_cannot_be_looked_into_is_caught() {
    checks::what_the_guard_takes_can_be_seen::<Made<2>>();
}

// Bends the sound and says it has the soonest filters: 0 never takes
// them, 1 takes them and the host never hears of it, 2 has the sound
// itself wait as long as the others would have it, and 3 is right.
struct Sooner<const F: u8> {
    bend: [kit_dsp::Oversampled<Plain>; 2],
    dry: [kit_dsp::Delay; 2],
    soon: bool,
    rendering: bool,
}

#[derive(Clone, Copy)]
struct Plain;

impl kit_dsp::Bend for Plain {
    fn retune(&mut self, _rate: f32) {}
}

impl<const F: u8> Plugin for Sooner<F> {
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &info("dev.kit.sooner", 344);
    const PARAMS: &'static [Param] = &[kit::mix(1), kit::oversampling(2), kit::filters(3)];

    fn new() -> Self {
        Self {
            bend: [kit_dsp::Oversampled::new(48_000.0, false, Plain); 2],
            dry: std::array::from_fn(|_| kit_dsp::Delay::new(80)),
            soon: false,
            rendering: false,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn latency(&self) -> u32 {
        self.bend[0].delay() as u32
    }

    fn settle(&mut self, settings: &[f64]) {
        self.soon = settings[2] > 0.5 && F > 0;
    }

    fn latency_key(settings: &[f64]) -> u32 {
        (settings[2] > 0.5 && F != 1) as u32
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let filters = kit_dsp::Filters::of(self.rendering, self.soon);
        self.bend = [kit_dsp::Oversampled::new(rate, filters, Plain); 2];
    }

    fn process(&mut self, block: &mut Block) {
        let mix = block.value(0) / 100.0;
        let late = if F == 2 { 39 } else { self.bend[0].delay() };
        for i in 0..block.frames() {
            for ch in 0..2 {
                let x = block.input(ch)[i];
                let bent = self.bend[ch].next(x, 0.0, 1, |_, x, _| x.tanh());
                self.dry[ch].write(x);
                let dry = self.dry[ch].read(late as f32 + 1.0);
                block.output(ch)[i] = dry + (bent - dry) * mix;
            }
        }
    }
}

#[test]
fn a_plugin_that_can_be_sooner_passes() {
    checks::the_least_delay_is_told_and_the_sound_stays_in_line::<Sooner<3>>();
}

#[test]
#[should_panic(expected = "with the least delay it is 39 samples late")]
fn a_least_delay_that_is_no_less_is_caught() {
    checks::the_least_delay_is_told_and_the_sound_stays_in_line::<Sooner<0>>();
}

#[test]
#[should_panic(expected = "the host never hears of it")]
fn a_least_delay_the_host_never_hears_of_is_caught() {
    checks::the_least_delay_is_told_and_the_sound_stays_in_line::<Sooner<1>>();
}

#[test]
#[should_panic(expected = "not as late as it says")]
fn a_least_delay_the_dry_sound_does_not_keep_to_is_caught() {
    checks::the_least_delay_is_told_and_the_sound_stays_in_line::<Sooner<2>>();
}

// Offers a Mix by band and has only the plain Mix: half as loud wet,
// whatever the bands say.
struct Unbanded;

impl Plugin for Unbanded {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.unbanded", 309);
    const PARAMS: &'static [Param] = &[
        kit::mix(1),
        kit::band_count(2),
        kit::band_border(3, 1),
        kit::band_border(4, 2),
        kit::band_border(5, 3),
        kit::band_border(6, 4),
        kit::band_border(7, 5),
        kit::band_mix(8, 1),
        kit::band_mix(9, 2),
        kit::band_mix(10, 3),
        kit::band_mix(11, 4),
        kit::band_mix(12, 5),
        kit::band_mix(13, 6),
    ];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        let mix = block.value(0) / 100.0;
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output
                .iter_mut()
                .zip(input)
                .for_each(|(o, i)| *o = i + (i * 0.5 - i) * mix);
        }
    }
}

#[test]
#[should_panic(expected = "it says it needs no latency")]
fn bands_with_no_latency_told_are_caught() {
    checks::with_every_band_at_nought_it_gives_back_what_it_was_given::<Unbanded>();
}

#[test]
#[should_panic(expected = "a band at nought")]
fn a_band_that_does_not_have_its_own_mix_is_caught() {
    checks::each_band_has_the_mix_it_was_given::<Unbanded>();
}

// Has its Mix by band, and is as late for it however its bands are to be told
// apart.
struct Lagging(kit_dsp::Bands, kit_dsp::BandMix);

impl Plugin for Lagging {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.lagging", 331);
    const PARAMS: &'static [Param] = Unbanded::PARAMS;

    fn new() -> Self {
        let plain = kit_dsp::BandMix::plain(1.0);
        Self(kit_dsp::Bands::new(48_000.0, 0), plain)
    }

    fn settle(&mut self, settings: &[f64]) {
        self.1 = kit::mix_by_band::<Self>(settings);
        self.1.at_once = false;
    }

    fn latency_key(settings: &[f64]) -> u32 {
        kit::mix_by_band::<Self>(settings).latency_ms()
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.0 = kit_dsp::Bands::new(rate, self.1.latency_ms());
        self.0.start(self.1);
    }

    fn latency(&self) -> u32 {
        self.0.delay() as u32
    }

    fn process(&mut self, block: &mut Block) {
        for i in 0..block.frames() {
            for ch in 0..2 {
                let x = block.input(ch)[i];
                block.output(ch)[i] = self.0.next(ch, x, x * 0.5);
            }
        }
    }
}

#[test]
#[should_panic(expected = "asked for bands with no latency")]
fn bands_that_are_late_when_asked_not_to_be_are_caught() {
    checks::with_every_band_at_nought_it_gives_back_what_it_was_given::<Lagging>();
}

#[test]
fn a_mix_by_band_told_apart_either_way_passes() {
    checks::every_band_alike_is_the_plain_mix::<Lagging>();
    checks::each_band_has_the_mix_it_was_given::<Lagging>();
}

// Offers a render at its best and a guard for bass on the sides, and
// rendering turns the middle's phase all the same: says it is later,
// and is, but the middle goes through a one-pole all-pass.
struct Turned {
    kept: [f32; 2],
    late: [[f32; 2]; 8],
    at: usize,
}

impl Plugin for Turned {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.turned", 310);
    const PARAMS: &'static [Param] = &[
        kit::mix(1),
        kit::sides_from(2),
        kit::oversampling(3),
        kit::render_quality(4),
    ];

    fn new() -> Self {
        Self {
            kept: [0.0; 2],
            late: [[0.0; 2]; 8],
            at: 0,
        }
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn settle(&mut self, settings: &[f64]) {
        self.at = if settings[1] > 0.0 { 1 } else { 0 };
    }

    fn latency(&self) -> u32 {
        if self.at > 0 { 8 } else { 0 }
    }

    fn process(&mut self, block: &mut Block) {
        let guarded = block.value(1) > 0.0;
        for i in 0..block.frames() {
            let (l, r) = (block.input(0)[i], block.input(1)[i]);
            let (mid, side) = ((l + r) * 0.5, (l - r) * 0.5);
            let (mid, side) = match guarded {
                false => (mid, side),
                true => {
                    // An all-pass on the middle, a cut on the sides.
                    let turned = -0.5 * mid + self.kept[0] + 0.5 * self.kept[1];
                    (self.kept[0], self.kept[1]) = (mid, turned);
                    let slot = self.at % 8;
                    let was = std::mem::replace(&mut self.late[slot], [turned, side * 0.5]);
                    self.at = slot + 1 + 8;
                    (was[0], was[1])
                }
            };
            block.output(0)[i] = mid + side;
            block.output(1)[i] = mid - side;
        }
    }
}

#[test]
#[should_panic(expected = "the middle is turned")]
fn a_render_at_its_best_that_turns_the_middle_is_caught() {
    checks::rendering_at_its_best_the_guard_turns_no_phase::<Turned>();
}

// Plays at full level where a render at Best is a quarter down, with
// the kit's When playing to hear that before it is made. `F` 0 does as
// it should; 1 has the setting and plays light all the same; 2 says
// nothing to the host when it is moved.
struct Played<const F: u8> {
    rendering: bool,
    render: usize,
    played: usize,
    gain: f32,
}

impl<const F: u8> Plugin for Played<F> {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.played", 320 + F as u32);
    const PARAMS: &'static [Param] = &[kit::render_best(1), kit::play_best(2)];

    fn new() -> Self {
        Self {
            rendering: false,
            render: 0,
            played: 0,
            gain: 1.0,
        }
    }

    fn settle(&mut self, settings: &[f64]) {
        [self.render, self.played] = [settings[0], settings[1]].map(|v| v.round() as usize);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        match F {
            2 => 0,
            _ => settings[1].round() as u32,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {
        let full = match F {
            1 => kit::renders_best(self.render, self.rendering),
            _ => kit::takes_best(self.render, self.rendering, self.played),
        };
        self.gain = if full { 0.75 } else { 1.0 };
    }

    fn process(&mut self, block: &mut Block) {
        let gain = self.gain;
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output
                .iter_mut()
                .zip(input)
                .for_each(|(o, i)| *o = i * gain);
        }
    }
}

#[test]
fn a_render_that_can_be_played_first_passes() {
    checks::played_as_rendered_is_what_a_render_gets::<Played<0>>();
}

#[test]
#[should_panic(expected = "is not what a render at Best gets")]
fn when_playing_that_plays_light_all_the_same_is_caught() {
    checks::played_as_rendered_is_what_a_render_gets::<Played<1>>();
}

#[test]
#[should_panic(expected = "no way to play what a render at Best gets")]
fn oversampling_that_cannot_be_played_as_it_renders_is_caught() {
    checks::played_as_rendered_is_what_a_render_gets::<Sooner<3>>();
}

#[test]
#[should_panic(expected = "not asked to start it again")]
fn when_playing_that_the_host_never_hears_of_is_caught() {
    checks::played_as_rendered_is_what_a_render_gets::<Played<2>>();
}

// A sidechain with the kit's settings for it. `F` 1 follows what they
// say through `kit_dsp::Follow`, as every plugin should; 0 has the
// settings and follows the whole sidechain whatever they are set to; 2
// follows all but the bands the kit puts in front; 3 has the bands and
// leaves out the left and the right alone.
struct Keyed<const F: u8> {
    follow: kit_dsp::Follow,
}

impl<const F: u8> Plugin for Keyed<F> {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.keyed", 310 + F as u32);
    const PARAMS: &'static [Param] = &[
        kit::key(1),
        kit::key_of(2),
        kit::key_from(3),
        kit::key_to(4),
        kit::key_hear(5),
    ];
    const KEY_IN: u32 = 2;

    fn new() -> Self {
        Self {
            follow: kit_dsp::Follow::new(48_000.0),
        }
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.follow = kit_dsp::Follow::new(rate);
    }

    fn process(&mut self, block: &mut Block) {
        if F == 1 || F == 3 {
            self.follow.shape(&block.followed_bands());
        }
        match F {
            1 => self.follow.set(
                block.followed_part(block.choice(1)),
                block.value(2),
                block.value(3),
            ),
            2 | 3 => self
                .follow
                .set(block.choice(1), block.value(2), block.value(3)),
            _ => self
                .follow
                .set(kit_dsp::OF_STEREO, kit_dsp::FOLLOW_FROM, kit_dsp::FOLLOW_TO),
        }
        let (keyed, hearing) = (block.on(0), block.on(4));
        for i in 0..block.frames() {
            let key = |ch: usize| block.key(ch).map_or(0.0, |buf| buf[i]);
            let ins = [block.input(0)[i], block.input(1)[i]];
            let heard = match keyed {
                true => self.follow.next(key(0), key(1)),
                false => self.follow.next(ins[0], ins[1]),
            };
            // What is followed turns the sound down, each side its own.
            let outs = match hearing {
                true => [heard.left, heard.right],
                false => [
                    ins[0] * (1.0 - heard.left.abs().min(1.0)),
                    ins[1] * (1.0 - heard.right.abs().min(1.0)),
                ],
            };
            block.output(0)[i] = outs[0];
            block.output(1)[i] = outs[1];
        }
    }
}

#[test]
fn a_sidechain_that_follows_what_it_is_set_to_passes() {
    checks::hearing_what_is_followed_plays_it::<Keyed<1>>();
    checks::hearing_one_band_of_what_is_followed_plays_it_alone::<Keyed<1>>();
    checks::only_what_it_is_set_to_follow_works_it::<Keyed<1>>();
}

#[test]
#[should_panic(expected = "still moves it by")]
fn a_sidechain_whose_edges_do_nothing_is_caught() {
    checks::only_what_it_is_set_to_follow_works_it::<Keyed<0>>();
}

#[test]
#[should_panic(expected = "off what is followed")]
fn hearing_something_other_than_what_is_followed_is_caught() {
    checks::hearing_what_is_followed_plays_it::<Keyed<0>>();
}

#[test]
#[should_panic(expected = "Left: what is played is")]
fn a_sidechain_that_leaves_out_one_side_alone_is_caught() {
    checks::hearing_what_is_followed_plays_it::<Keyed<3>>();
}

#[test]
#[should_panic(expected = "following the left, a sidechain all on the other side")]
fn a_sidechain_worked_by_the_side_not_followed_is_caught() {
    checks::only_what_it_is_set_to_follow_works_it::<Keyed<3>>();
}

#[test]
#[should_panic(expected = "off what is followed")]
fn a_sidechain_that_leaves_out_its_bands_is_caught() {
    checks::hearing_what_is_followed_plays_it::<Keyed<2>>();
}

#[test]
#[should_panic(expected = "a band at 1 kHz heard alone")]
fn a_sidechain_whose_bands_cannot_be_heard_alone_is_caught() {
    checks::hearing_one_band_of_what_is_followed_plays_it_alone::<Keyed<2>>();
}

// A sidechain with a switch of its own and none of the kit's settings
// for what it follows.
struct Unfiltered;

impl Plugin for Unfiltered {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.unfiltered", 313);
    const PARAMS: &'static [Param] = &[kit::key(1)];
    const KEY_IN: u32 = 2;

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output.copy_from_slice(input);
        }
    }
}

#[test]
#[should_panic(expected = "takes the kit's settings for it")]
fn a_sidechain_without_the_kits_settings_for_it_is_caught() {
    checks::only_what_it_is_set_to_follow_works_it::<Unfiltered>();
}

// With the kit's Input and Output, and nothing else: what goes out is
// what came in at the gain the two ask for, or, gone wrong, forty
// times that. Both at +24 dB is 48 dB by right, which is the sound
// 250 times over and no fault.
struct Levelled<const OVER: bool>;

impl<const OVER: bool> Plugin for Levelled<OVER> {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.levelled", 300 + OVER as u32);
    const PARAMS: &'static [Param] = &[kit::input_level(0), kit::output_level(1)];
    const METERS: &'static [Param] = &[meter(2, "level", "Out")];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        let asked = kit::level::db_to_gain(block.value(0) + block.value(1));
        let gain = asked * if OVER { 40.0 } else { 1.0 };
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output
                .iter_mut()
                .zip(input)
                .for_each(|(o, i)| *o = i * gain);
            loudest = loudest.max(kit::level::peak(output));
        }
        block.meter(0, kit::level::to_fraction(loudest));
    }
}

#[test]
fn a_picture_of_a_sound_over_full_scale_says_how_far_over_as_the_editor_does() {
    // Full scale, turned up by nothing, by 6 dB and down by 6.
    for (output, said) in [(0.0, "\"0\""), (6.0, "\"+6.0\""), (-6.0, "\"-6\"")] {
        let told =
            kit_test::scenes::tells::<Levelled<false>>(48_000.0, &[1.0; 48_000], &[(1, output)]);
        assert!(
            told.ends_with(&format!("[{said}]}}]")),
            "{output} dB: {told}"
        );
    }
}

#[test]
fn as_loud_as_its_levels_ask_is_loud_by_right() {
    checks::output_is_finite::<Levelled<false>>();
}

#[test]
#[should_panic(expected = "over the 16 its levels allow")]
fn louder_than_its_levels_ask_is_caught() {
    checks::output_is_finite::<Levelled<true>>();
}

// A plugin that does nothing but its two levels, `LATE` samples late:
// eased by the kit, or gone wrong in one of the ways there are.
#[derive(Clone, Copy, PartialEq)]
enum Eased {
    Together,
    // Each in gain, from nought dB: what every plugin once did.
    InGain,
    // In decibels, and the output's told where it is before the sound
    // has come through.
    TooSoon,
}

const LATE: usize = 480;

struct Pair<const F: u8> {
    levels: kit_dsp::LevelPair,
    apart: [kit_dsp::Smooth; 2],
    waiting: [kit_dsp::Delay; 2],
}

fn eased(f: u8) -> Eased {
    [Eased::Together, Eased::InGain, Eased::TooSoon][f as usize]
}

impl<const F: u8> Plugin for Pair<F> {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.pair", 310 + F as u32);
    const PARAMS: &'static [Param] = &[kit::input_level(0), kit::output_level(1)];
    const METERS: &'static [Param] = &[];

    fn new() -> Self {
        Self {
            levels: kit_dsp::LevelPair::new(20.0, 48_000.0, 0),
            apart: [kit_dsp::Smooth::new(1.0, 20.0, 48_000.0); 2],
            waiting: std::array::from_fn(|_| kit_dsp::Delay::new(LATE + 1)),
        }
    }

    fn latency(&self) -> u32 {
        LATE as u32
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let late = match eased(F) {
            Eased::TooSoon => 0,
            _ => LATE,
        };
        self.levels = kit_dsp::LevelPair::new(20.0, rate, late);
    }

    fn process(&mut self, block: &mut Block) {
        let (input, output) = (block.value(0), block.value(1));
        for i in 0..block.frames() {
            let (gain_in, out) = match eased(F) {
                Eased::InGain => (
                    self.apart[0].next(kit::level::db_to_gain(input)),
                    self.apart[1].next(kit::level::db_to_gain(output)),
                ),
                _ => self.levels.next(input, output),
            };
            for (ch, waiting) in self.waiting.iter_mut().enumerate() {
                waiting.write(block.input(ch)[i] * gain_in);
                block.output(ch)[i] = waiting.read(LATE as f32 + 1.0) * out;
            }
        }
    }
}

#[test]
fn levels_eased_together_pass() {
    assert_eq!(checks::swells::<Pair<0>>().len(), 8);
    checks::turning_one_level_up_and_the_other_down_never_swells::<Pair<0>>();
}

#[test]
#[should_panic(expected = "input up, -50 dB, opened: 9.3 dB too loud")]
fn levels_eased_apart_are_caught() {
    checks::turning_one_level_up_and_the_other_down_never_swells::<Pair<1>>();
}

#[test]
#[should_panic(expected = "output up, -50 dB, turned")]
fn an_output_that_moves_before_its_sound_has_come_is_caught() {
    checks::turning_one_level_up_and_the_other_down_never_swells::<Pair<2>>();
}

// The gain a plugin's settings may ask for is the kit's Input and
// Output and nothing else: a setting of the plugin's own that makes
// the sound twenty times over is still caught.
struct Shout;

impl Plugin for Shout {
    const CATEGORY: kit::Category = kit::Category::Tools;
    const INFO: &'static Info = &info("dev.kit.shout", 302);
    const PARAMS: &'static [Param] = &[range(0, "more", "More", "", (0.0, 40.0, 1.0), "")];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        let gain = block.value(0);
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output
                .iter_mut()
                .zip(input)
                .for_each(|(o, i)| *o = i * gain);
        }
    }
}

#[test]
#[should_panic(expected = "everything up")]
fn a_setting_of_its_own_that_shouts_is_still_caught() {
    checks::output_is_finite::<Shout>();
}

// An equaliser before what a plugin does, of one band, whose picture
// is told what goes round it: rightly, not at all, or with what comes
// out as what went in.
struct Beside<const F: u8>(kit_dsp::Eq);

const TOLD: u8 = 0;
const UNTOLD: u8 = 1;
const TOLD_WRONG: u8 = 2;

impl<const F: u8> Plugin for Beside<F> {
    const CATEGORY: kit::Category = kit::Category::Eq;
    const INFO: &'static Info = &info("dev.kit.beside", 310 + F as u32);
    const PARAMS: &'static [Param] =
        &kit::eq_bands::<{ kit::EQ_BAND_SETTINGS }>(kit::EqSet::Before, 0);

    fn new() -> Self {
        Self(kit_dsp::Eq::new(48_000.0))
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.0 = kit_dsp::Eq::new(rate);
    }

    fn process(&mut self, block: &mut Block) {
        self.0
            .set(0, &kit_dsp::EqBand::read(|i| block.value(i), 0, 0.0));
        for i in 0..block.frames() {
            let before = (block.input(0)[i], block.input(1)[i]);
            let after = self.0.next(before.0, before.1);
            match F {
                TOLD => block.around(kit::EqSet::Before, i, before, after),
                TOLD_WRONG => block.around(kit::EqSet::Before, i, after, after),
                _ => {}
            }
            block.output(0)[i] = after.0;
            block.output(1)[i] = after.1;
        }
    }
}

#[test]
fn an_equaliser_whose_picture_is_told_what_goes_round_it_passes() {
    checks::what_goes_either_side_of_an_equaliser_is_what_it_does::<Beside<TOLD>>();
}

#[test]
#[should_panic(expected = "nothing was said to go into it")]
fn an_equaliser_whose_picture_is_told_nothing_is_caught() {
    checks::what_goes_either_side_of_an_equaliser_is_what_it_does::<Beside<UNTOLD>>();
}

#[test]
#[should_panic(expected = "louder coming out, not 9")]
fn an_equaliser_whose_picture_is_told_the_wrong_sound_is_caught() {
    checks::what_goes_either_side_of_an_equaliser_is_what_it_does::<Beside<TOLD_WRONG>>();
}
