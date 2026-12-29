# Writing a plugin on the kit

Start from `npm run new -- NAME "Display Name"` (add `--instrument` for one that is played). Then work in this order; each step has something that fails until it is done.

## 1. The spec

In `src/lib.rs`, `impl Plugin for Mine`:

```rust
const INFO: &'static Info = &Info {
    name: "Tape Bloom",
    role: Role::Effect,       // or Role::Instrument
    audio_in: 2,              // 0 for an instrument
    audio_out: 2,
    midi_in: false,           // true to be played, or to hear a keyboard
    midi_out: false,          // true to send MIDI
    size: (680, 250),         // the editor, in logical pixels
    min_size: (480, 250),
    clap_id: "...",           // made by `npm run new`: never change these
    vst3_processor: [...],
    vst3_controller: [...],
    ..
};

const PARAMS: &'static [Param] = &[
    range(0, "time", "Time", "Delay", (0.0, 500.0, 120.0), "ms")
        .step(5.0)            // lands on multiples of 5
        .decimals(0)          // shown with no decimal places
        .about("How far behind the echo runs"),
    range(1, "cutoff", "Cutoff", "Filter", (20.0, 20_000.0, 1000.0), "Hz")
        .skew(3.0),           // the low end gets more of the travel
    list(2, "mode", "Mode", "Delay", &["Tape", "Clean"], 0),
    toggle(3, "freeze", "Freeze", "Delay", false),
];

const METERS: &'static [Param] = &[
    meter(4, "out", "Output"),             // a level, shown in dB, past 0 too
    meter(5, "depth", "Depth").fraction(), // anything else, 0 to 1
];
```

- The first number is the id a host knows the setting by. Once a version has shipped it is never changed or reused: a new setting takes the next unused id. Order in the list is free.
- The key (`"time"`) is what the editor, the scenes and the docs call it. The title is what a host and the manual call it.
- Define `pub const TIME: usize = 0;` and so on for the indexes: that is how `process` reads them.

## 2. What it promises, failing

`tests/suite.rs` is already there and already holds the plugin to what every plugin is held to (`kit/test/src/checks.rs`):

| Check | What fails it |
|-------|---------------|
| `spec_is_sound` | A reused id or key, a default out of range, text that does not read back |
| `output_is_finite` | NaN, infinity or a peak over 16 times the gain its Input and Output ask for, at any settings, on silence, a voice, noise or an impulse |
| `plays_at_any_rate_a_host_may_ask_for` | Stopping, or any sample not a number, at rates from 1 kHz to 768 kHz and rates with fractions, over the same 8,192 samples at each, at the defaults and with everything up, as clap-validator plays them |
| `settings_at_their_ends_stay_finite` | Any sample not a number with every setting at one end or the other, the ends changed every block, as clap-validator fuzzes them |
| `sounds_at_its_defaults` | Silence out when a voice goes in, or when it is played |
| `is_deterministic` | Two runs of the same input differing: seed anything random |
| `runs_on_a_small_stack` | A plugin too large to make and run on half a megabyte of stack, which a host's thread on Windows may not have to spare: box what is large |
| `lives_on_a_small_stack` | A plugin that takes over 256 KB of its host's stack to be made, opened with what was saved, started, played, reset, saved and let go of, as a CLAP or as a VST3. The host's thread has a megabyte on Windows, and another plugin may be holding this one |
| `block_size_is_not_heard` | A bounce at blocks of 32 differing from one at 1024 |
| `never_allocates` | Any allocation or free in `process` |
| `is_within_budget` | Over 10% of a core on average (15% for Brimful and Kit Limiter, `docs/decisions/0013`), or a block over half its own length, each time it is measured: what is over is measured again, twice at most |
| `loads_in_every_format` | The VST3 or the CLAP describing itself, saving state or sounding unlike the plugin itself |
| `held_from_its_own_file_it_is_what_it_is_run_directly` | The file that ships, opened and held as Kit Chain holds it, as a CLAP and as a VST3, being one sample unlike the plugin run directly, at its defaults or with every setting moved, or opening with other than what it saved |

Write `tests/sound.rs` next: what this plugin does that no other does, as assertions on rendered audio, before the code that makes them pass. `kit_test::signals` has a voice, noise, a sine, an impulse and a played phrase; `Runner::render` runs audio through the plugin.

## 3. The sound

```rust
fn prepare(&mut self, rate: f32, max_block: usize) {
    // Allocate here: delay lines, tables, voices.
}

fn process(&mut self, block: &mut Block) {
    let time = block.value(TIME);        // in its own terms: ms
    let mode = block.choice(MODE);       // a list's index
    let frozen = block.on(FREEZE);
    for ch in 0..block.outputs() {
        let (input, output) = block.io(ch);
        // ...
    }
    for i in 0..block.events.len() {
        let e = block.events[i];         // e.offset, e.data: MIDI in
    }
    block.send(0, [0x90, 60, 100]);      // MIDI out
    block.meter(OUT, level::to_fraction(peak));
}
```

- No allocation, lock or wait in `process`. The check counts.
- Input and output never alias, and a mono input answers for both channels: the kit owns the buffers.
- A setting holds one value a block. Ease anything that scales the signal (`kit_dsp::Smooth`), once a sample, or the block size will be heard and the check will say so.
- `block.transport` is where the host stood at the block's first sample: whether it plays, records and goes round its loop, the tempo, the place in quarter notes and in samples, the time signature, where the bar began and which it is, where the loop starts and ends, the frame rate of a picture and the host's clock. Each is there only if the host says it has it, so a plugin that keeps time has to say what it does without. Only a CLAP is told which bar it is, and only a VST3 the frame rate and the clock: `bars()` and `bar_start()` go by the time signature where the host does not say, which is wrong after a change of it. A plugin with MIDI in is also told the scale the song is in (`block.transport.scale`), where a VST3 host has sent one.
- `latency()` and `tail()` say what `prepare` last set up.
- A block worth reusing (a filter, a pitch shifter, a voice allocator) goes in `kit/dsp` with its own tests, in its own commit, not in the plugin.

### Keeping more than settings

A plugin with something to save that is not a setting, a pattern or an edit or a plan it learned, keeps it as named parts of bytes (`docs/decisions/0012`). They are saved after the settings, in every format alike, and a project is read as far as it reads: a part cut short or spoiled is left out and the rest still loads.

```rust
// Off the audio thread, whenever a project opens or a part is put:
// make what process needs of the parts.
fn build(parts: &Parts) -> Option<Built> {
    let pattern = Pattern::read(parts.get("pattern")?)?;
    Some(Box::new(pattern))
}

fn process(&mut self, block: &mut Block) {
    if block.kept_is_new() { self.step = 0; }
    let pattern = block.kept::<Pattern>();   // to read, never to change
}
```

- The parts live in the instance's `Keep`, on the host's side. A save reads only that and never waits for the audio thread.
- `process` reads what `build` made and cannot change it. The swap is one pointer; nothing is allocated or freed on the audio thread.
- A later release may widen a range, bend it, or put a choice in anywhere in a list: every range and list is saved in its own terms as well as from 0 to 1, a choice by its name, and a project or a preset opens at what it was (`Param::meant`). Only for what was saved since 27 December 2026, and only for what is saved: automation a host has written is from 0 to 1 and goes with the new range, so a range is still widened only for a good reason. A choice may be called something else or be moved, but not both in one release.
- A later release may move what a setting follows. `fn reopened(settings: &mut [f64], parts: &Parts)` is asked for every project saved on the kit, before anything reads it, and may put its settings where this release would have them. Change nothing in a project this release saved.
- A plugin that was something else before it was built on the kit says how to read what it saved then: `fn adopt(bytes) -> Option<Adopted>`, settings by id and parts. The kit asks only when the bytes are not a state of its own.
- A part's name is a short plain word (`a-z`, digits, `-`, `.`).

### A side of its own, off the audio thread

A plugin with more to it than settings, a page and `process`, a session that learns something or a worker that plans from what the audio heard, has a side of its own (`docs/decisions/0014`): made once for an instance, alive whether or not an editor is open, never on the audio thread.

```rust
const BACK: usize = 4096;                  // bytes that may wait

fn side() -> Option<Box<dyn Side>> { Some(Box::new(Mine::default())) }

impl Side for Mine {
    // The page said tellSide({ pattern: [...] }).
    fn hear(&mut self, message: &str, hand: &Hand) {
        hand.keep().put("pattern", message.as_bytes());   // saved, and built for process
        hand.say("{\"ok\":true}");                        // onSide hears it
    }
    // process said block.send_back(bytes).
    fn heard(&mut self, bytes: &[u8], hand: &Hand) {}
    // About thirty times a second.
    fn tick(&mut self, hand: &Hand) {}
    // A project has been opened: the settings and parts are its own.
    fn opened(&mut self, hand: &Hand) {}
    // One is about to be saved: put what is not put yet.
    fn saving(&mut self, hand: &Hand) {}
}
```

- `block.send_back` never waits and never allocates. With no room left of `BACK` the message is not sent and is counted (`hand.dropped()`).
- A side's calls come one at a time, and `hear` on the host's own thread: long work goes on a thread of the side's own.
- `opened` and `saving` are called before the host's own load or save returns. What a side makes of its parts for `process` belongs in `opened` and not in `tick`: a host may open a project and render it with no time between. `saving` is on the host's thread and some hosts save at every change, so put only what differs.
- `hand.set(index, norm)` moves a setting as a hand would: the host is told from the next block and can automate and undo it.
- `hand.ask(Ask::Drag(file))` has the editor's window drag a file out into the host, for a page that says its drag has begun with the button still down; `Ask::Show(file)` shows one in its folder and `Ask::Keyboard` gives the host its keys back. `fn answered(&mut self, ask, went, hand)` hears how it went, with words for a person when it did not. Name the file in the side: never take a path from the page.
- `hand.name("note", "A3 +12c")` has the meter with that key say words where it would say its number, until given others or `""`.
- `hand.on_main(|hand| ...)` has something done on the host's own thread, which is where a window or another maker's plugin has to be made and used (`docs/decisions/0020`). `hand.main()` is the same for a thread of the side's own, and `main.fetch(&stop, |hand| ...)` waits there for what it gives; never wait so inside one of the side's own calls. Keep what belongs to that thread in a `kit::Home`, which nobody else can get into.
- `hand.later(frames)` says how late what the side has made is, where that is not a matter of settings. Where that is later than it was, the host is asked to start the plugin again; where it is less late, that waits until the host next does. The plugin is told in `fn later(&mut self, frames: u32)` before it is prepared, and until then stays as late as it was.
- A side that holds more than the settings and the parts say gives `fn copier(&self, hand)`, which makes the copy a trial is run on. Without it the copy is the plugin with no side.
- A side may hold one thing in common with the audio half, for what is too big or too often changed to send, as a recording is. The side gives it in `fn common(&self) -> Option<kit::Common>` (an `Arc` of whatever it is), and the plugin takes it in `fn join(&mut self, common: &kit::Common)` with `common.clone().downcast::<Mine>()`. `join` comes straight after `new`, every time the host makes the plugin again; the side is made once and outlives them. It does not come where a plugin runs with no side beside it, as in the kit's checks, so a plugin must play without it. Whatever `process` does with it, it never waits: an atomic, or a lock it only tries (`try_lock`), going on without what the lock guards in a block that does not get it.

## 4. The editor

Read `docs/design.md` first: it is the bar an editor is held to, the look, and what to avoid. `ui/main.js` composes the page:

```js
import {
  mount, glass, header, stage, readouts, meter, picture, sheet, values,
  value, choice, foot
} from './kit/kit.js'

mount((ui) => [
  glass(
    header(ui, { note: 'Tape echo' }),  // name, undo, redo, A/B, density, theme
    stage(
      readouts(meter(ui.m.input), meter(ui.m.out)),
      picture(ui, (pen) => { /* the picture: see below */ }))),
  sheet(
    values(                             // four across
      value(ui.p.time, { ui }),
      value(ui.p.feedback, { ui }),
      value(ui.p.pan, { ui, bipolar: true })),
    foot(ui, choice(ui.p.mode, { ui }))) // and what the pointer is over
])
```

`ui.p` has a handle for each setting by key, `ui.m` for each meter. Pass `{ ui }` to a control so the foot of the sheet can describe it and the picture can tell when it is held.

- `value` is the house control: the number is the control. `bipolar` is for a setting that rests inside its range.
- `choice` is pills for up to four choices, `menu` for more, `toggle` for Off and On. `control(handle)` picks among them from the spec.
- `meter` is a level: a number over six segments. Over full scale the number says how far over and the bar is full: `ui.m.out.value` stops at 1 for whatever is drawn from it, and `ui.m.out.peak` goes on past it. `fader` is for a level that is ridden; with `{ meter }` its line is that meter.
- `groups(ui, [{ name, handles }])` puts many settings on tabs, each tab a small chart of its values. Where some of a tab's settings come and go, as Kit Room's points do, `uses(handles)` gives those that are in use in the order they are to stand, and `on` is the handles that goes by. `popup(items, [x, y])` is a menu at a point, for a picture whose parts can be right-clicked.
- `linked`, `mirrored`, `opposed` and `span` are for two settings that belong together, laid out with `pairs`. Each end of a `span` is typed over, takes the wheel and the keys, and says to a screen reader which end it is and what it stands at; neither passes the other. `pad(x, y)` moves two with one point. `notice` says on the glass that something is wrong.
- `mount(build, { presets })` gives the plugin its own presets: `[{ name, tags: ['Bass', 'Gentle'], values: { key: value in its own terms } }]`. Give every one a tag or two from what it is for (Bass, Drums, Voice, Mix, Keys, Guitar, Pads, Lead, Rhythm) and how it is (Gentle, Strong, Slow, Quick, Bright, Wide, Clean): the same words in every plugin, as a person learns them once. The line of tags is over the list from seven presets up, or as soon as a person has a tag or a folder of their own. The header then has the preset browser; a person's own are kept by the page.
- `kit::bypass(id)` in `PARAMS` is the plugin's own bypass: the host is told it is the bypass, the runner fades to the sound coming in and back, and the header gets an On button. The plugin writes nothing for it.
- `kit::mix(id)` is the one Mix, and `kit::level_match(id)` with `kit_dsp::Match` holds how loud it goes out to how loud it came in: weigh every sample of each side with `came(ch, x)` and `made(ch, x)`, which is how loud the ear has it, sum each over the two sides, give the sums to `next` a frame at a time, and multiply by what it returns, before the output trim. What `came` gives may wait as a number for as long as the plugin is late. The header shows it beside the bypass. Every plugin ships both, or says in its `benchmark.json` under `tools` why one makes no sense for it (an instrument has nothing coming in to match or to mix with). The template does both: copy how.
- `kit::band_count(id)` and the eleven settings after it (`band_border` 1 to 5, `band_mix` 1 to 6) with `kit_dsp::Bands` are the Mix set by band (`docs/multiband.md`). The plugin keeps a `Bands` in place of easing its Mix: `BandMix::read` in `settle` gives what it starts with and in `latency_key` how late it must be; `prepare` makes `Bands::new(rate, start.latency_ms())` and starts it; `process` calls `tend` once a block and `next(lane, dry, wet)` where it blended, and passes whatever else it has through `wait` so it is as late. Its `latency` adds `bands.delay()`. The page needs nothing: the button and the sheet come with `value(ui.p.mix, { ui })`.
- A plugin's latency may follow its settings, and only this way: `latency_key` says when, `settle` is told the settings before `prepare`, and `process` never changes how late it is. The host is asked to start the plugin again when the key changes and nothing is held (`docs/multiband.md`, "Latency that follows the bands").
- `kit::listen(id)`, `kit::balance(id)`, `kit::sides_from(id)`, `kit::sides_slope(id)` and `kit::sides_makeup(id)` with `kit_dsp::MidSide` are how either half is heard alone, how the two are weighed, and how bass is kept off the sides: once a block call `make_up(amount, block.hearing_guard())` with the makeup from 0 to 2 and then `guard(hz, slope)`, and pass mid and side through `weigh(mid, side, balance, listen)` as the last thing. On the page, `listen(ui.p.listen, { ui })` is the pills with the two lines under them that show how alike the two sides are and which is louder, and the button to the Stereo sheet, and `column(...)` stacks them over the `readouts`. A glass with the pills, the line and the knob of two rings needs a window 536 tall at 820 wide; the scenes check says CROWDED where a plugin has less.
- `kit_dsp::Tube` is the one valve and `kit_dsp::Transformer` the one transformer; `docs/tone.md` says what each lever stands for. Either is run through `kit_dsp::Oversampled`, with the settings `kit::oversampling` and `kit::render_quality` read by `kit::quality`, and with `kit::filters` read in `settle` and `latency_key` and given to `Oversampled::new` as `Filters::of(rendering, soon)`, as `docs/quality.md` sets out and Undertow shows. Such a plugin also takes `kit::input_level` and `kit::level_link` (and `kit::output_level`, unless it shipped an output of its own), applies the two gains itself, and puts `levelled(ui, in, out)` in its glass: the knob of two rings beside its two meters.
- `kit_dsp::Coupling` takes off the offset a bend leaves, given the sound that went in and what came out, and leaves the low notes where they were. The valve has it, and so has a coil's shelf, and any band taken off a second winding (`Inductor`). A plugin with a bend of its own that is not the same either way runs one after it, at the same rate as the bend, and calls `kit_test::checks::the_bend_leaves_no_offset`.
- A plugin that works on the middle and the sides apart follows `docs/mid-side.md`: the kit's `encode` and `decode`, both halves as late as each other, and `SideCut` for any filter on one half. Give the plugin `kit::tube_stage`, `tube_bias`, `tube_grid`, `tube_bloom`, `tube_feedback`, `tube_sag` and `tube_glow` (or `kit::iron_drive`, `iron_size`, `iron_material`, `iron_source`, `iron_grip`, `iron_top` and `iron_ring`), set the shape from them each block, and `foot` adds the button and the window, with its characters; `auto()` keeps those settings off the sheet. A plugin that moves the valve's resting point itself passes that to `Tube::next` as `swing`: the window's Bias adds to it. `tubeCurve` and `ironCurve` in `kit.js` are the same curves as `tube_curve` and `iron_curve`, held together by a test on each side with the same numbers: change one and change the other. `Transformer::opening` reads the core from a second winding: how much a sound wound beside the one that fills it gets through, which is how one sound can close the core on another (Ironside), and `Transformer::next_leaning` leans on it from outside, sample by sample, either way: a magnetisation it holds that the sound did not just put there, which is how one sound's hits can leave a memory the next notes play through (Lodestone). A plugin that has any of the three says so in `benchmark.json`, as with Mix.
- `const CATEGORY: kit::Category` says what kind of thing the plugin is, which is where a host files it: `Distortion`, `Dynamics`, `Eq`, `Filter`, `Delay`, `Reverb`, `Modulation`, `Spatial`, `PitchShift`, `Mastering`, `Restoration`, `Analyzer` or `Tools` for an effect; `Synth`, `Sampler`, `Drum` or `Piano` for an instrument. It becomes the VST3 subcategories Cubase sorts its menus by (`Fx|Distortion`, `Instrument|Synth`) and a CLAP feature. Unsaid, a plugin lands under "Other", so the suite fails one that does not say. Pick by what a person would look under to find it, and `Tools` only when nothing else is true.
- What a person may type for a setting is read in one place on each side: `parseValue` in `kit.js` for the page and `Param::parse` for a host (`kit/core/src/typed.rs`). `kit/core/tests/typed.txt` is a table of what is typed and what it comes to, and the tests of both read it, so a new way of writing a value goes there first. Both read a number with its unit or without, `8k`, `1.5 kHz`, `0.2 s` for a setting in milliseconds, a note with or without cents for one in hertz (`A4`, `Bb3+20`, with A4 at 440), and a percentage where the setting is a share of one or a number of times. The page also reads a multiple or a sum of what is there: `x2`, `2x`, `/2`, `++3`, `--3`, or a number with a sum typed on to it (`6 dB+3`). One sign alone is always the value's own, so `-3` is three under nought and `+3` is three, on every setting and in every host. Out of range, the page stops at the end and a host is told no.
- The wheel is one gesture for as long as it turns: `handle.turn(norm)` in place of `handle.set(norm)`, and half a second's rest, or anything else done, ends it. A handle of a page's own from `ownHandle` has it too.
- Linking is the kit's and needs nothing from a plugin: every setting of every DAP instance can be linked to the same setting, by key, of any others (`kit/core/src/link.rs`). So a key means one thing everywhere: use the kit's shared settings where there is one (`bypass`, `mix`, `output`, `match`, the `tube_` and `iron_` ones), and give a plugin's own setting a key another plugin would only share if it meant the same. Instances find each other over UDP on this machine alone, ports 47310 to 47373, so at most 64 at once. A link is of one of two kinds, chosen in its panel: the plain one, where every end stands at the same value, and one that keeps the distance between its ends, in the setting's own units, or as a ratio for one in hertz. Which kind is a bit of the group's number (`link::keeps_distance`), so a link saved before there were two is of the plain kind still, and a build from before them opens the other kind unlinked. What such a group tells is where it stands, never an end's own value, and each end saves how far off it is: one held up at the end of its range goes back to its distance when there is room. A choice has no distance and is always the same in every end.
- A sidechain: `const KEY_IN: u32 = 2;` on the plugin gives it a second input in both formats, which the host routes another track to. `block.key(ch)` reads it (silence if nothing is routed; `None` if the plugin has none) and `block.keyed_io(ch)` gives it beside the input and output. `kit::key(id)` is the one Sidechain switch, off by default, since a host hands over an unrouted sidechain as silence. In a test, the channels past the plugin's own input are its sidechain. A plugin that needs more than one says how many with `const KEYS: u32 = 2;`: each is `KEY_IN` channels wide, a bus of its own in both formats ("Sidechain", "Sidechain 2"), and the second is read with `block.key_of(1, ch)` or `block.keyed_io_of(1, ch)`. A host that knows of only one gives the first and the rest are silent. Up to four.
- Sending, and taking what is sent: nothing to write. `Spec::of` puts the kit's own settings after the plugin's (ids from `SEND_IDS`, which no plugin may use, keys that start with `send`, `key_sent`, `key_wait` and `key_taken`), the runner sends what the plugin was given and what it made, mixed, and puts what another sent where the host's sidechain would be, so `block.key(ch)` reads either. A sender at another rate or on another clock is read at this one's. A plugin with a sidechain also has `key_wait` (`kit::send::WAIT_KEY`): the runner then holds back what comes in, its notes and its place in the song until what is sent is there, and `Runner::latency` counts it, so `process` never waits and never knows. The same list offers a pulse at the tempo and the notes played to the plugin (`kit::made`), which need nothing from the plugin either: notes reach an effect that never asked for them for that alone. `key_taken` (`kit::send::LEVEL_KEYS`) is how loud each sidechain is taken, and is in what `block.key(ch)` reads. The header has the Send tool, and `follows(ui)` has Sent beside Input and Sidechain. A page that lays out its own sidechain places `senderPick(ui, k, { routed: true })` for its sidechain `k`. A plugin's own `Block` indexes count only its own settings. `Plugin::SENDER` is for one that sends and does nothing else. A preset leaves all of it alone. Why it is as it is: `docs/decisions/0017-sound-sent-from-plugin-to-plugin.md`. A test that opens a plugin by its wrapper sends on a board of its own (`kit::send::alone`) and never on the machine's.
- What a sidechain plugin follows goes through `kit_dsp::Follow`, and no plugin filters it itself. Four settings go with `kit::key`: `kit::key_of` (Stereo, Middle or Sides, for an effect each side of which follows its own) or `kit::key_half` (Middle or Sides, for one that follows a single sound; add `OF_MIDDLE` to its choice), `kit::key_from`, `kit::key_to` and `kit::key_hear`. The kit then lays six bands of its equaliser in front of what is followed, as settings after the plugin's own (`EqSet::Key`), and the plugin lists nothing for them. After those come two kinds more of the kit's own: `key_side`, which has the left or the right alone followed in place of the part, and `key1_wall` to `key6_wall`, which make a band's cut a wall (`docs/eq.md`, "A wall"). They are settings of their own and not choices added to `key_of` or to the slopes, since a list is saved as how far along it is and automated by which it is, so a list that grows changes what songs mean. Once a block, `follow.shape(&block.followed_bands())` and then `follow.set(block.followed_part(part), from, to)`: `followed_part` is what gives one side alone where it is asked for, and what the plugin's own setting says otherwise. Each sample, `follow.next(left, right)` of the pair that is followed, the sidechain's with the switch on and the plugin's own otherwise: `left` and `right` of what comes back are what each side follows, `one` is for an effect that follows one sound, and `raw` goes to `block.follow(i, raw)` for the sheet's picture. With `key_hear` on the plugin puts `left` and `right` out in place of what it made, with no gain of its own on them. One of the bands heard alone from the editor needs nothing more: `followed_bands` carries which it is, `Follow` gives what is followed through a window at its pitch, on the part it works on, and `block.on` says Hear is on for as long. It is never a setting, and never in a render. In the editor it is all one call in the foot, `follows(ui)`: the Sidechain switch with the button for its sheet set inside it. An effect whose own sound is followed by a half its settings already name (Undertow's Steer) passes `{ own: '...' }`, which the sheet says in place of the parts while Input is chosen. The suite's `hearing_what_is_followed_plays_it`, `hearing_one_band_of_what_is_followed_plays_it_alone` and `only_what_it_is_set_to_follow_works_it` hold every plugin with `kit::key` to this, and fail one that has the switch without the rest. `flag(handle, { ui })` is still there for any other switch that belongs among a foot's pills.
- Every setting can learn a MIDI controller from its menu, and what it learned is saved with the project. A switch or a list can go on to its next with each press of a button instead of following it (`PRESSES`). What an instance follows can be what a new one starts with, kept beside the defaults by the settings' keys (`defaults::keep_map`). The plugin writes nothing for it. Every plugin takes MIDI in for this; notes still reach only one with `midi_in`. `docs/decisions/0008-reaching-across-vst3.md` says how it gets there.
- `ui.song` is where the host's song is: `now()` gives `{ playing, recording, looping, tempo, beats, bar, bars, signature }` or null, and `on(fn)` calls at each change. The audio thread notes it only once a page has asked. `clock(ui)` in a header's `extra` shows it; given `{ tempo, follow, own }` it is a product's own clock that may follow the host. `play({ song: ui.song })` is lit while the host plays.
- A header's own pieces say what they are in fewer words where there is little room: `shorter('Whole song', 'Whole')` inside a button, `short` on a `picker`.
- Every button says what it does while help is on. A setting has that from its row; anything else is given it: `starts(name, run, about)`, `about` on a `picker` or an `ownList`, the fourth of an `ownOptions` pill, and `helped(el, title, about)` for a button of a plugin's own. A sentence or two on what happens when it is pressed. No picture is taken of an editor with a button that has none (`UNHELPED`).
- A person's own presets are files, one JSON file each, under `%APPDATA%\VENDOR\NAME\Presets`. They may stand in folders there, one deep. Those starred are named in `Starred.txt` beside them, what one of the plugin's own is tagged with is in `Tags.txt` (one of theirs has its tags in its file), a person's favourites in the plugin's own lists are in `Favourites.txt` beside that folder, and the one a new instance opens with, if one was chosen, in `Opens with.json` beside that folder: a person's own by name, one of the plugin's own with its settings. What was kept as a default for one setting holds over it, a project's own settings over both, and one that carries more than settings cannot be chosen. The plugin writes nothing for that either.
- A plugin whose sound is not in its settings alone (a chain, a pattern) has its presets carry the rest: `const CARRIES: Option<Carries>` on `Plugin` says which of its parts go in one (`takes`, given a part's name and all the parts, so that a plugin that keeps several and plays one sends only that) and what is in them in a few words for the list (`words`). They are read from the plugin's side after `Side::saving`, and given to a side by `Side::given`, which makes them ready and says so to its own page. The page tells the kit how what it carries stands (`ui.presets.carries(() => words)`, and `ui.presets.moved()` when that has changed), and answers the side with `ui.presets.given({ before, after, put })`, which applies it and the settings as one step to undo. Such a preset is loaded by a press and not tried by pointing. What was learned of one song is not to be carried. `docs/decisions/0023-what-a-preset-carries.md` has the reasons, and Kit Chain and Kit Room have it.
- What each song used is kept as its project is saved, every plugin as it stood, and nothing is written in a plugin for it: `kit_webui::songs` has the keeping, the list and the tidying, `song` says which song it is, and `listed` puts copies in the host's own list where a person asks. It is one tree for all of ours, `%APPDATA%\doesdev\Songs\SONG\CHANNEL\PLUGIN.vstpreset`. A host that does not say which song it is has nothing kept, and neither has a test or a validator. What a plugin keeps beyond its settings is in the file, and comes back from the list where the plugin says it should (`CARRIES`, below). A setting's title and its value as shown are what the other plugins read out, so both have to make sense with nothing round them. `docs/decisions/0022-what-each-song-used.md` has the reasons.
- A product whose editor is its own kind of thing brings its own page: its files as `ASSETS` with its own `/index.html`, and `attach()` from `/kit/kit.js` in place of `mount`. `attach` says the page is ready, puts a person's theme and density on the root, and returns `tellSide` and `onSide` for talking with the plugin's side. `attach({ size: [720, 480] })` says what the page was laid out for, and the editor then zooms the whole view to fill the window, pointer and all. It also returns `look`, the theme as a choice (`options()`, `now()`, `pick(name)`, `on(fn)`), for a control of the page's own. `attach({ hear })` is also given what the kit says to its own page. `attach({ pieces: (ui) => ... })` has the kit's tools on it too: once the host has said hello it is given the `ui` a page of the kit's is built from, and places what it wants (`bar(presets(ui), ...tools(ui))` for the head, a `value(ui.p.x, { ui })`, any element), linking `/kit/kit.css` for them. `under` is the page's own head, which the drawer opens beneath, and `home` what menus and panels are laid over, as large as the window (`#app` as it comes). `ui.hint = (title, text) => ...` gives the page's own line the words a foot would say. Such a page links `/kit/fonts.css` and `/kit/look.css` to draw with the kit's type, colours and sizes by name, which a person's theme then sets. `docs/decisions/0016-a-page-a-product-brings.md` has the reasons.
- `mount(auto)` lays out a whole page from the spec alone: a start, never the end. `mount(build, { density: 'regular' })` starts a page with many settings smaller. A page with too much on it for the roomier densities does not offer them: `mount(build, { densities: ['regular', 'dense'] })`, or `['dense']` alone, which takes the switch away. A person's choice for every editor is left as it was, and shown here as near as the plugin goes.
- Anything the page works out for itself that must agree with the sound (a curve drawn from the settings) is held to the plugin by a test on each side with the same numbers: one in `tests/sound.rs`, one in the plugin's own `ui/test.js` (mvt, importing the module that does the working out). The check runs every `ui/test.js` it finds.
- A control the kit does not have is drawn on the design canvas first if it is not there already, then built from the kit's tokens. One a second plugin would want goes in `kit/ui/kit.js`, with a test in `kit/ui/test.js`.

**The picture is the main job.** `picture(ui, draw)` calls `draw(pen)` whenever a setting or a meter moves or a setting is taken hold of. `pen.ctx` is a canvas 2D context, `pen.width` and `pen.height` its size, `pen.ink`, `pen.soft`, `pen.line` and `pen.accent` the glass's colours, and `pen.touched` the key of the setting being dragged now, or null. Draw what only this plugin has, from `ui.p.x.plain` and `ui.m.y.value`, `pen.trail(ui.m.y)` (that meter's last 120 readings, four seconds of them at best and up to six) and `pen.signal`, the sound itself while audio runs: `{ rate, input, output }`, the last thousand samples each way, or null. With the kit's equaliser it has `around` as well, by set (`eq`, `pre` or `post`): `{ before, after }`, the level in dB at 160 steps of pitch from 20 Hz to 20 kHz, with null for nothing. `steady` finds where to start drawing a wave so it stands still, and `spectrum` turns samples into bands in dB. What goes in is dashed, what comes out in `pen.ink`, and in `pen.accent` only the part that `pen.touched` shapes. The template draws one cycle of a wave before and after its shaper, over the level that went out. `picture(ui, draw, { drag: { x, y } })` makes the picture the control: dragging across moves `x` and up moves `y`.

`picture(ui, draw, { live: true, seconds: 4 })` is drawn every frame, for what moves whether or not anything is said. Its pen also has `now` (the clock, in seconds) and `heard(meter)` (that meter's readings over those seconds as `{ at, value }`), and `sweep(readings, { now, head, speed, y })` turns them into lines that run left at a steady speed with the newest at `head`.

`ui/style.css` comes after the kit's and may set its tokens (`kit/ui/look.css`) or anything else. Every file the page needs is listed in `ASSETS` in `src/lib.rs`; the screenshots are taken from the page as the binary serves it, so a file left out shows up as a broken scene.

A page must fill a window of any shape: the kit scales it and then lays it out as wide and as tall as the window is. Build a picture to draw at whatever size its canvas is given, not at the design's.

## 5. Scenes, pictures and the manual

`docs/scenes.json` lists the states of the editor worth showing:

```json
[
  { "name": "editor", "values": { "out": 0.7 } },
  { "name": "light", "theme": "light", "values": { "out": 0.7 } },
  { "name": "frozen", "values": { "freeze": "On", "time": 400 },
    "crop": { "sel": ".kit-group", "text": "Delay" } }
]
```

Values are by key, in the setting's own terms (a number, a choice's name, a meter's fraction). A scene is shot in the dark theme unless it says `"theme": "light"`; show the editor in both. `steps` can click, slide, press and hold, hover and type before the shot (`scripts/shots.js` lists them). `npm run shots -- NAME` writes `docs/images/NAME.png` for each.

`docs/manual.md` is the manual. `npm run docs -- NAME` fails unless it names every setting in bold by its title, shows every picture, and has no picture without a scene.

## 6. The demos

`examples/demo.rs` renders a few WAVs worth hearing, dry then through the plugin. It runs as `cargo run -p NAME --example NAME-demo`: each plugin's Cargo.toml names its examples after the plugin, because cargo puts every package's examples in one folder and two called `demo` would overwrite each other. `npm run new` does the naming. They ship in the release zip. Nobody has listened to a plugin the daily run made until a person plays these, so pick the settings that show what is new about it.

## More than one plugin in a library

`kit_vst3::export!(Voice, Line);` and `kit_clap::export!(Voice, Line);` ship several plugins in one file: an instrument and an effect built on one engine, say. Each is a `Plugin` of its own with its own ids. In a VST3, plugins that give the same `vst3_controller` share one controller class, as a library written by hand may have done before it was built on the kit; they must then have the same settings and meters, and `kit_vst3::testing::classes_of` refuses a list that does not. Each still runs the suite alone.

## What the kit does not do yet

- Sample-accurate automation: a setting takes one value a block.
- Program changes into a VST3. Notes, pressure on one of them and how fast each is let go arrive as events, and controllers, a channel's pressure and pitch bend with their channel and at their sample, as they always have in CLAP: VST3 hands them over as changes to hidden parameters that stand in for them, 130 for each channel, which a plugin that takes MIDI in now has (`kit/vst3/src/controller.rs`).
- What `kit/benchmarks.json` marks `under`: the check prints the list.
- The parts of the design canvas that need a live signal or notes from the page: `docs/design.md` lists them.
- A/B and undo are kept while the instance lives, and saved with the project: up to 30,000 characters of steps for each of A and B, the newest kept, each setting by its id. A preset the host saves has neither, and neither has what is kept of what a song used. What a page keeps beside the settings is kept and saved with them if it gives `session.also` a `key` and is plain data, so it should be small.
- More than the one sidechain bus, mono-only or surround layouts.
- macOS and Linux editors. The audio side builds and is tested on Linux; the editor is Windows only. The owner's order, 9 December 2026, after the plugins were first shown in public (GroupDIY, where formats were the first thing asked): CLAP, which has shipped from the start, is now said on every release page. macOS waits until someone offers to pay for Apple's Developer Program, which notarizing needs, and to test on a Mac. Then VST3 and CLAP first (the editor through `wry`'s WebKit view, the builds for both kinds of Mac), and an Audio Unit of the kit's own, as its VST3 and CLAP are, for Logic. AAX after that, on Windows first: it needs Avid's approval and PACE's signing on an iLok, a thin layer in C++ over Avid's SDK, which stays out of this repository, and Pro Tools gives a plugin one mono key, so the plugins that take a stereo key would hear it summed.

Each is a kit change with its own tests when a plugin first needs it.

### Following pitch

`kit_dsp::Pitch::new(rate, lowest_hz, highest_hz)` and then `pitch.next(x)` each sample give the latest reading, `PitchRead { hz, sure }`, or `None` while there is no note. It is plain YIN on the sound brought down to about 24 kHz, read about every 5 ms, and it is a base on purpose: steady and honest, with no settings. `late()` is how much of a note must have sounded before it is read, two of the longest period, so ask for no lower a lowest note than the plugin needs.

`Pitch::new(..).soon()` is a second reading for a plugin that is played through. It looks at three stretches of the sound and not one, so with a lowest note of 70 Hz it has a note over 280 Hz in about 10 ms and one over 140 in about 17, where the plain one takes 29 for any (`late_at(hz)` says it for a note). It weighs every period the sound might have against the last readings, which carries it through breath nearly as loud as the voice, where the plain one loses the note; and it reads a string whose octave is the louder as the note it is. It costs 0.6% of a core against 0.2%. A plugin that shipped with the plain one keeps it: what it reads differs, so the sound of songs already made would.

What it leaves out is left for the plugin that needs it: finding hits, holding a note through a crack in the voice, and turning readings into notes in a scale. Wispidi, the line's voice to MIDI plugin, has each of these worked out and measured. Its code is closed and none of it goes in the kit; once the plugins live in their own private repo, a daily run may draw on it there for a plugin that calls for one of them.

### How still the pitch is

`kit_dsp::Stillness::new(rate)`, `set(settle_ms, let_go_ms, steady_cents, rests)` once a block, and `next(reading)` each sample with the latest of `Pitch` give how still the pitch is, from 0 (it has just moved) to 1 (one note has held for Settle). Vibrato and a slow drift inside Steady count as held; a new note falls toward 0 over Let go, with no step. In rests is `REST_KEEP`, `REST_HELD` or `REST_MOVING`. A plugin that has it gives its settings the keys `settle`, `let_go`, `steady` and `rests`, so two linked plugins mean the same by them. It hears pitch alone.

A plugin does not put the two together itself: `kit_dsp::StillPitch::new(rate, lowest_hz, highest_hz)` has both, with a note struck again on its pitch and a chord. Once a block, `set` as above and `listen(block.choice(HEARS), block.choice(STRUCK))` for the kit's two settings, `kit::hears` and `kit::struck`, which change nothing where they rest; each sample, `next(sound)` gives the stillness, and `pitch()` the note for a picture. Its place in the editor is `...stands(ui)` in the foot: the pills of In rests, and one that says what is listened for and opens both choices.

### Moving pitch

`kit_dsp::Shift::new(rate, lowest_hz, highest_hz)` and then `shift.next(x, ratio)` each sample: the sound `late()` samples on, its pitch `ratio` times what it was, from an octave down (0.5) to an octave up (2). It follows the note itself, so it is for one voice or instrument at a time, and with no note, or a ratio of one, it is the sound again. Tell the host `late()` and hold back whatever it is mixed with by as much. `next_with(x, ratio, throat)` moves the throat as well, by a ratio of its own from 0.5 to 2: more is smaller and brighter, less is larger and darker, and the note is where `ratio` puts it. `Shift::new(..).soon()` is for playing through: 11 ms late with a lowest note of 70 Hz and 5 with one of 165, where the plain one is 29 and 12. `heard()` is the note it hears, to choose the ratio by. Which note to pull to and how fast are the plugin's, and Wispidi is where those are worked out (see "Following pitch").

### Reverberation

`kit_dsp::Reverb::new(rate)` (or `Reverb::whole(rate)` for a render, which never halves the rate), `reverb.set(&Room { size, decay, wander, frozen })` as often as once a block, and `reverb.next(left, right)` each sample, which gives the room alone: the plugin mixes it with the sound. `reverb.set_predelay(ms)` holds the room back by 0 to `kit_dsp::PREDELAY_MS` (250), to the nearest sample at the host's rate; it costs nothing to move, so call it once a block, and it fades to where it is sent with no click and no bend of pitch. A plugin that has it adds it to the tail it tells the host. `decay` is seconds to fall 60 dB by pitch, a `Decay`. Five times with `.into()` are the times at `DECAY_AT` (63, 250, 1,000, 4,000 and 16,000 Hz), which is all most rooms want. `Decay::at(&[(hz, secs), ..])` draws it at one to ten points of the plugin's own, anywhere from 20 Hz up and half an octave or more apart, and `Decay::of(&[Point { hz, secs, wide }])` gives a point a width of its own in octaves, for a narrow dip or a broad one. Every point is met within a fiftieth; a point more than five costs about a tenth of a percent of a core each (ten: 1.35% against 0.9%), and setting ten takes about 0.1 ms against 0.02, so a plugin that moves ten every few milliseconds should count that. `wide`, `lows` and `lows_under` are how wide the room is, how much of that its lows have and the pitch those are under: `lows: 0.0` puts the bass of the room in the middle, as loud, and leaves the rest as wide as it was. A change of size glides. Setting it costs 10 to 22 microseconds, so a plugin may move the decay with another sound every few milliseconds; set it only when it has moved, on a count of samples and not of blocks. Above 64 kHz the room runs at half the host's rate inside (`docs/reverb.md`), and a reset only marks it empty, so it fits a small buffer. `docs/reverb.md` says why it is built as it is, what it is measured by and where it is under the best.

`kit_dsp::likeness([&left, &right], rate, points)` is a room set from a recorded one: given an impulse response (44.1 to 192 kHz, thirty seconds of it at most, the same side twice for one that has one), it gives a `Likeness`, whose `room` goes to `reverb.set` and `predelay_ms` to `set_predelay`, with `rung`, how long each pitch of the recording rang, `loud`, how loud each is in the two, and `late_ms`, how much later than it ours begins. `echoed` is the same begun with the recording's own first echoes: `echoes` is a `FirstEchoes`, up to a fifth of a second of it, and `room` is what to give `reverb.set` with it, with no predelay. Have the side keep `echoes.bytes()` as a part of the project, read it back in `Plugin::build` with `FirstEchoes::read`, make the reverb with `Reverb::new(rate).with_echoes()`, and call `reverb.set_echoes(Some(&echoes))` once a block (it costs a comparison when they are the same; `None` for none). They take the place of `Room.shape`, `Room.walls` is how loud they are, and the tail has `ECHOES_LONGEST_S` more to it. `Err(Unlike::NotARoom)` is a sweep, music or hiss. It allocates and takes two to four seconds: call `likeness_while` on a thread of the side's own, with a flag that the side's `Drop` clears before it joins the thread. `docs/reverb.md` has how it is done, and `plugins/kit-room/src/side.rs` is it in use.

**A sound file, on the page.** `import { readSound, packed, soundField, takesSounds } from './kit/sound-file.js'`. `takesSounds(words, take)` gives `take` a sound let go of anywhere on the editor, with `words` over it while one is held there, and leaves any other file to the kit; `soundField(take)` is `{ el, open }`, the dialog to choose one by. `await readSound(file, seconds)` is `{ name, channels }` at 48 kHz, its first `seconds` from where it starts, whatever kind of file it is, or throws why not in words a person can read. `packed(channels)` is it as 16 bits a sample in base64 for `tellSide`, and `kit_probe::pictures::unpacked` its bytes again. To make up a difference in tone, `heardAt(rows)` in `tone.js` makes levels at a few pitches into something `toneTarget` takes. A page never knows where a file is. `tellFile(file)`, from `kit.js`, has the window tell the plugin's side (`Side::came`) where one is that a person let go of or picked, and `onGiven(fn)` hears each file that side has the page read (`Ask::Give`), as `{ name, blob }`; `soundOf` does both for an instrument.

### Loudness

`kit_dsp::Loudness::new(rate)`, then `next(left, right)` a sample. `momentary()`, `short_term()` and `integrated()` are in LUFS (`kit_dsp::SILENT` for nothing), `range()` in loudness units and `true_peak()` in dB against full scale. `highest_momentary()` and `highest_short_term()` are the most those two have been, over a whole window and looked for every hundredth of a second, and `plr()` is how far the true peak stands over the integrated loudness. `reset()` starts all of them again. It is BS.1770 with both gates, EBU Tech 3342's range, and a true peak found by filling the wave in four to one, and its tests are the EBU's own signals. It listens and changes nothing, so a plugin that meters with it adds no latency.

`spread()` is how often each loudness was heard, a count for each loudness unit from -70 up, and `tenths()` how many whole tenths of a second there have been, which is when any of it changes. `kit_dsp::Course` keeps how a song's loudness went in at most 512 stretches however long the song is: `hear(short_term, momentary)` once a tenth, and `all()` is each stretch's lowest and highest short term and its loudest moment. Kit Meters hands both to its side and its page, and is what to copy. `Loudness::surround(rate)` is the same meter for five channels, fed with `next_of([left, right, centre, left_behind, right_behind])`; the one for the deepest bass is left out, as the standard has it.

### Equalising

`kit_dsp::Eq::new(rate)`, then `set(index, &EqBand { .. })` for any of up to 24 bands (`MOST_EQ_BANDS`) and `next(left, right)` a sample. A band has a shape (`EqShape`: bell, low and high shelf, low and high cut, notch, band pass, tilt, all pass), a pitch, a gain, a Q, a slope in dB an octave and a place (`EqPlace`: both sides, left, right, middle or sides). `set` can be called every sample or once a block: a move is eased, and a band asked for what it already is costs nothing. `settle()` ends every move at once, for before the sound starts. `response(hz, part)` is the curve, in dB and radians, and is the sound to a hundredth of a dB; `eq_band_db` is one band's. A bell, a shelf or a tilt with `dynamic: Some(EqDynamic { .. })` follows the level where it listens (threshold, range, reach, attack, release, below, relative, keyed, listen); `next_keyed` takes the key and `moved_db(index)` is how far a band's gain has moved, for a meter. It adds no latency. `Eq::linear(rate, ms)` is the same equaliser in linear phase, `latency()` samples late: set and run the same way, with bands on any mixture of parts at the one latency. `Eq::linear_dynamic(rate, ms, slots)` adds a long filter for each of `slots` bands that follow the level, which are then linear too and can hear the sound ahead (`EqDynamic::ahead_ms`). The curves are fitted to keep their analog shape to the top of hearing, and `docs/eq.md` has how near, why, what it costs and where it is under the best.

A plugin takes it in three places. In `PARAMS`, the bands' settings: A plugin with a coil's settings (`kit::coil_drive` and the rest) has the coil's window on its foot with nothing more to do. To have the window draw the plugin's own band, the page sets `ui.coilBand` to a function giving `{ shape, hz, gain, q }` (the shapes are `COIL_BELL`, `COIL_LOW_SHELF` and `COIL_HIGH_SHELF`), and a meter with the key `core`, 0 to 1, is how full the window draws the core. `coilBandDb` and `coilHardAt` are the page's sums for such a band, for a plugin's own picture.

`kit::eq_bands::<N>(EqSet::Main, first_id)` is seventeen settings for each of `N / 17` bands, each band keeping twenty ids, and `kit::joined` puts a plugin's own list and that one together; `kit::eq_moves` is a meter a band of how far it has moved, and `kit::eq_phase`, `eq_length`, `eq_ahead` and `eq_render` are the settings of linear phase, for a plugin that offers it, with `kit::eq_linears` a switch a band for whether it is linear as it follows the level. `kit::eq_mores::<N>(set, first_id)` is three more for each band, whether a cut is a wall, whether a tilt is a straight line and how wide a shelf's bend is, for `EqBand::with(wall, straight, shelf_q)` after `read`; they go after everything that has shipped. `kit::eq_stands::<N>(set, first_id)` is a switch for each band for whether it turns only what stands out in it, for `EqDynamic::stands`; a plugin with it keeps a `kit_dsp::EqStands` while any band asks for one, runs it after `Eq`, adds its `latency()` to its own, and gives a `latency_key` that differs as the first band asks and the last stops. `kit::auto_gain(id)` is a switch for a gain worked out from the bands: `kit_dsp::EqMakeUp` takes each band with `set` as `Eq` does and `db()` is what to turn the sound by, before `Match` measures it. In `process`, once a block, `eq.set(n, &EqBand::read(at, first + n * EQ_BAND_SETTINGS, ahead_ms))` for each band: a band that has not moved costs a comparison. On the page, `equaliser(ui, { set })` gives back its parts: `picture` for the glass, `row`, `values` and `foot` for the sheet, `phase`, the pill for `header`'s `extra`, and `gain`, the switch for that gain with how much it is, where the plugin has it. With `EqSet::Main` its glass also has **Match tone**, which makes one sound stand as another does by placing bands (`docs/eq.md`, "One sound's tone made like another's"); a plugin writes nothing for it, and with `opts.key` the sidechain is one of the sounds it can hear. A plugin with two (`EqSet::Before` and `After`, keys `pre` and `post`) calls `eitherSide(ui, { around: 'the room', own })` instead, which builds both, the row on the glass they open from and the button that puts one away, and hides the page's `own` parts while one is open. The picture draws the sound coming out of an equaliser and a dash where each pitch stood going in. With `EqSet::Main` there is nothing to write for it: that is what comes into the plugin and what goes out. A plugin with two calls `block.around(EqSet::Before, i, before, after)` and the same for `EqSet::After` at each sample, with what goes into that equaliser and what comes out of it, left and right; it is a copy and no more, and the suite fails a plugin that has the two and does not (`what_goes_either_side_of_an_equaliser_is_what_it_does`).

### Where the transients are, and the two parts

`kit_dsp::Transients::new(rate)` reads, with `next(left, right)` at every sample and with no delay, how strongly the sound is striking: `share` is how much of its power is in bands that are, `most` is the most any band is, and `band(i)` is each of `TRANSIENT_BANDS` bands' own strength, centred on `centre(i)` hertz. `set(&TransientShape)` takes a sensitivity, how long a strike is taken to last at 1 kHz, and how much longer than that low down. It reads both sides as one, the same at any level and rate, and calls nothing a strike that is only a note going on, bending or wobbling.

`kit_dsp::TransientSplit::new(rate, within_ms)` gives the sound in two parts: `next(left, right)` returns `TransientParts { strikes, rest }`, both `latency()` samples late (no more than `within_ms`), which sum to the sound exactly. A plugin tells the host the latency and delays whatever it mixes the parts with as long. It takes the same `TransientShape`; `bands()` and `gain(i)` are what share of each band went to the strikes, for a picture; `reading()` is the reading it steers by, which is ahead of the parts by the latency. Neither part ever stands over the highest the sound itself reaches within the split's lateness either side, whatever was foretold. `next_keyed` takes a `TransientKey` as well: a sound from the plugin's side input that says where the strikes are, either as a hint or as a thing that is within the sound and whose own strikes are to be taken out (`docs/transients.md`, "A key"). Before it splits, it takes out of the sound the notes that were already sounding, by foretelling them from what they were, so a strike is parted from what is new and not from the whole; that costs no delay, and brings the split to 3% of a core.

`docs/transients.md` has what both were measured to do, where they are under the best and what comes next, and `docs/limiter.md` is what they are for. `next_fitted` takes up to two keys that are in the sound but changed on the way into it, a bus sent to a side input of a plugin on the master, and finds each as it sits there: `fitted(key)` is the key as found, `fitted_strikes(key)` its hits alone, `squeeze()` the one quick gain both carry, `squeeze_of(key)` each key's own, and `key_lag(key)` how far ahead of the sound the key arrives (Hindsight is the first plugin on these). A key whose strikes nothing uses has them turned off with `strikes_of(key, false)`, which saves a third of what it costs. The split with two keys is 4% of a core at 48 kHz and costs by the sample, so from 96 kHz up Hindsight works at half the rate (whole at 88.2 kHz, where the round trip is 0.74 dB down at 20 kHz): `kit_dsp::Halved` brings one sound down (`down`, two samples in and one out) or back up (`up`), `delay()` samples late for the round trip, and the sound itself waits beside it and never goes through it. Second Wind is the first plugin on the split (its strikes kept and played again as the ring falls); it takes the sensitivity as a setting of its own and leaves the length and tilt at the kit's.

### Working in the spectrum

`kit_dsp::Frames::new(Frames::size_for(rate, ms))` and then `next(first, second, |spectra| ..)` a sample take two sounds apart and put them back together, `delay()` samples late: a frame and a sixteenth. The function is called once a frame, every `step()` samples, with the two spectra to change where they stand: bin `k` is at `k * rate / size()` Hz. The two share one transform, so an effect steered by a second sound has it nearly free, and one with no second sound gives nought. Left alone, both come back as they were. Measure in it and change in the same call, so the change lies over exactly what was measured. Keep a gain smooth from bin to bin: one that jumps smears in time. Roundabout is the first plugin on it (43 ms frames).

One length of frame has to choose between two bass notes and a hi-hat. `kit_dsp::TwoLengths::new(rate, (long_ms, short_ms), border)` runs both, the long ones under `border` Hz and the short ones over it, and its `next` hands your function a `Length` with each spectrum: a bin is at `k * rate / size` Hz of that length's own size (`frames(length).size()`). Near the border both hold some of a tone, so work out what you do from the pitch and do the same in both, and there is no seam. It is as late as the long frames and 5 to 40 ms more for the filter that parts them, by how low the border is, and costs about three times what one length does.

### A sound brought in

`kit-sound` gives an instrument a sound of a person's own. The plugin says four things: `const CARRIES: Option<Carries> = Some(kit_sound::CARRIES)`, `fn side()` gives `Box::new(kit_sound::Sounds::new())`, `fn build(parts)` gives `Some(Box::new(Sound::kept(parts).map(Mine::of)))`, and `process` reads `block.kept::<Option<Mine>>()`. With no sound it is the instrument it was, to the sample, and its suite says so.

A `Sound` is its name, its samples in one channel at 48 kHz (a second and a half at most, at a peak of one) and its `Body`: `modes`, each a `ratio` over the body's own note, a `gain` and a `ring` over the body's, with `root_hz`, `ring_s`, whether it was `pitched`, and the `hit` that is left with the modes out. The modes together are as loud, over their ring, as one of a gain of one, so a body stands in for a sine at the same level. `kit_dsp::Ringing` plays them: `tune` with each one's pitch, level and seconds, `turn(1.0, rate)`, `strike`, and `ring` a sample; `turn` again bends them all, and `settle` lets go of what has rung down. `sound.at(place, step)` reads it at any place and speed, from a copy at half the rate or lower where it is read faster than it was made, so a high key folds nothing back. All of it is worked out once, off the audio thread, and kept beside the samples: a project opens at once and sounds as it did, whatever a later release makes of the same file.

On the page, `import { soundOf, soundPick } from './kit/sound.js'`. `const sound = soundOf(ui, { takes: () => [[ui.p.way, 1]] })`, once, before the page is laid out: files let go of anywhere on the editor go to it from then on, and `takes` gives the settings to move with one that is brought in, so that it is heard. `soundPick(ui, sound)` in the foot is the button and its drawer. Where the sound stands in for one of a list, `...soundOr(ui, sound, ui.p.body, ui.p.own)` puts the list and the switch in the foot as one choice, and `isStruck(sound, ui.p.own)` says which is played. `sound.card()` is what is known of it, for the picture (`modes` as `[ratio, gain, ring]`, `root`, `ring`, `shape`, `name`), or null, and `sound.on(fn)` is told when it changes. The file it was cut from is held by the side, up to a minute of it, while the instance is there: `sound.file()` is its `seconds` and `shape` with `from` and `long` of the part that is played, or null once it is gone, and `sound.part({ from, long })` plays another part. `sound.look({ from, long }, fn)` gives how a part of it goes, drawn closer; `sound.among()` is where it is among the sounds in its folder (`{ at, many, last, next }`, or null), and `sound.step(1)` or `step(-1)` plays the one beside it. The drawer draws it to drag along with nothing asked of the plugin, and `takes` is not asked again for a part. The file is read by `sound-file.js`, as in any page that takes one, so a preset's file or a theme's let go of on the same editor is still what it was. A preset of the plugin's own that has a sound names one of the kit's: `{ name, values, holds: 'Glass', brings: 'glass' }`; the six are in `kit_sound::STARTERS`. Why it is as it is: `docs/decisions/0027-a-sound-brought-in.md`.

### Every instance

Nothing is written in a plugin for this. Every instance answers another that shows it (`crate::others` in `kit/core/src/others.rs`): its rows once, where each setting stands when that changes, its meters some twenty times a second and how loud it is at each pitch, going in and coming out, some ten (`crate::glance`), all off the audio thread and only while it is asked, which is said again every second. A row draws that as a small picture, with the curve of the kit's equaliser over it in a plugin that has one. The four settings a row shows are the first four numbers of the plugin's own, so put what matters most first in the spec: a preset's bars are drawn from the same four.

### Being looked at, and looking

Every plugin can be looked at by another (`kit::look`, `docs/decisions/0018`), with nothing written: what comes in beside what goes out, its settings and each move of one, what it costs, its saved state, and a trial of a sound on a copy of it that nobody hears. The suite's `looked_at_it_is_what_it_was` holds it to sounding the same meanwhile. The one looking is a plugin with a side: `hand.others().here()` says who is open and `hand.others().have_look(uid)` gives a `Look` at one. It keeps the look alive with `go_on()`, at least once in four seconds.

`kit-probe` is what is made of it: `against` reads gain, phase and what was added from whatever is playing; `sweep`, `tones` and `levels` make test sounds and read what came back; `late` finds how late a sound is; `chain` and `pictures` are what a person says a chain is. None of it is for the audio thread. Kit Introspect is both of these with a face, and what it writes down is in `docs/captures.md`.

### Holding another plugin

`kit-hold` runs plugins that are installed on the machine, ours and other makers', as a host does, CLAPs (`docs/decisions/0019`) and VST3s (`docs/decisions/0024`) alike. It is what Kit Chain stands on (`docs/decisions/0021`). `kit_hold::installed(&kit_hold::folders())` lists what there is by the names of the files and opens none of it. One that is there as both is there twice, each with its `format`. `Library::open(file)` opens one, or says why not in words a page can show, and `library.make(id)` gives a `Held`, which is the same thing whichever format it is behind.

A `Held` belongs to the thread that made it: `settings`, `value`, `words` and `read` in the plugin's own words, `save` and `open`, `latency`, `tail`, `rendering`, `on_track`, and `tend`, which has to be called now and then and says what the plugin has asked for. `held.start(rate, block)` gives a `Runs` for the audio thread: fill `input` and `key`, move settings with `set`, and `block` plays. What `set` is given is what the format plays, which `held.to_play(id, value)` turns a value in the setting's own units into, off the audio thread; `held.from_play` turns back what the plugin says it moved. `notes` is what it played of its own in the last block, for one whose `gives_notes` says it does. Nothing is allocated on this side. Let the `Runs` go, off the audio thread, to stop it.

In a test, `library.alone()` first: a plugin that is loaded has a kit of its own, and would otherwise be heard by whatever is open in a host.

### The partials of a frame

`kit_dsp::find_partials(sizes, peaks, into, hz, &PartialShape { .. })` takes the amplitudes of a frame's bins, `hz` apart, and puts the loudest partials in `into`, loudest first, as a pitch and an amplitude, and says how many. A partial is a peak whose top is found from the parabola through its three bins in dB; the shape says how far under the loudest and how quiet a peak may be and still count, the highest pitch looked for, and how close and how much louder a neighbour must be for a peak to be its window's skirt. `peaks` is room to work in, made with half the bins' capacity in `prepare`, so nothing is allocated. Rough Patch reads roughness from what it finds, and Seating Plan tells a chord's notes apart by it.

### What is usual at each place in the bar

`kit::round::Clock` says where a block stands in a round (`round_beats` of a choice: a quarter, a half, a bar, two or four bars) from the host's transport, with a beat of its own (`OWN_TEMPO`) where the host gives no place, and nothing while the song is stopped. `kit_dsp::Habit::next(level, at, beats, ticks, &Asked { .. })` is given the loudest of each tick of about a millisecond, in dB, and where the moment `AHEAD` ticks back stands, and gives the gain Asked would have for that moment: how far it is outside everything usual within Slack of its place, a hit where none usually starts given only `new_hits` of it, and none at all for a place not heard yet. With `tame` at one, `lift` at nought and `new_hits` at one, the gain turned round is how far over its habit the moment is. A stray is learned from only when it comes twice the same way, and `write` and `read` keep what was learned at half a decibel a cell. `hits()` is each hit there usually is, where in the round it lands and how early or late it came the last time, in ticks. The sound it is given is `AHEAD` ticks ahead of the moment it answers for, so a plugin either waits that long (Force of Habit) or answers later anyway (Off Script, whose echo is never sooner).

### A ceiling, and bands ridden into it

`kit_dsp::Ceiling::new(rate, look_ms, true_peak)` (or `Ceiling::finest` for a render, with the plain rates' design at any rate) holds a ceiling (`set_ceiling`, a gain: 1 is full scale) that nothing passes: `next(left, right)` gives both sides back `delay()` samples late, the one gain on both, falling over the whole lookahead before a peak and rising as fast after it. By the sample, nothing over and the very samples back when nothing needs it; by true peak, nothing over on a meter far finer than the standard one nor on the standard one itself, with what lies above 92% of the way to the top of the rate (above 22 kHz at double rates and over) taken off first and the ceiling held 0.01 dB under what was set (`CEILING_MARGIN_DB`). `gain()` is the gain on what last came out and `clamped()` counts what a last clamp caught, which is nought or a fault. The delay is fixed when it is made: a plugin tells its host and makes what it mixes with wait as long.

`set_release(Some(Release { fast_ms, slow_ms, after_ms }))` gives the gain a release of its own, where without one it comes back as fast as it fell. There are two gains: a slow one that sinks towards what is wanted over `after_ms` and comes back over `slow_ms`, and the one used, which falls at once and comes back over `fast_ms` as far as the slow one stands. A strike hardly moves the slow gain and is let go at once; a loud stretch takes it down and is let go slowly. The same `fast_ms` and `slow_ms` is one speed. The gain with a release is at or under the gain without at every sample, so the ceiling holds the same, by the sample and by true peak, and the delay does not change. Kit Ceiling offers one speed as a setting, off until it is asked for; no tuned pair of times is chosen yet (`docs/limiter.md`, "Release"). Set it only when it moves, since the slow gain then starts again from where the gain is.

`LeastChange::new(rate, between)` goes before a `Ceiling` in a render, and holds what is over by the least change that holds it: not a gain, which turns everything down for the sake of the highest sample, but the output nearest the input with nothing over, a frame of 21 ms at a time, the change weighed by one over how much of the sound is at each part of the spectrum, as middle and side. What rides on a drum is not turned down with it. With `between` it holds each frame at four times the rate as well, which leaves a tenth of a decibel for the ceiling after it, and the ceiling is what guarantees the hold. It is a frame late (`delay()`), and it is a render's work: a frame is solved all at once in some hundreds of transforms, on the sample that completes it, so a plugin makes one only where `kit::renders_best` says so (`docs/limiter.md`, "Stage 5"). `LeastChange::spread` is the same for playing: each frame's work a few transforms a sample over the half frame that follows, half a frame later, the sound the same to the last bit. A plugin makes that one where `kit::play_best` is at As rendered (`docs/quality.md`, "Playing it"). `set_tone(kit_dsp::TONE)` tells it that a tone hides less than noise as loud, by 18 dB where a stretch of the spectrum is nothing but tone, so that less of the change goes under a voice; it starts at nought, which is by loudness alone, and no plugin sets it yet. `set_depth(kit_dsp::Depth)` is how much of its work a frame is given: `Pristine`, where it starts, is all hundred turns; `Fine` is thirty and `Fair` twelve, for about a third and a sixth of the cost, and each stops shorter of the nearest thing and nearer a plain clip. All three hold the ceiling the same and are as late as each other, so a depth can be changed while it plays and is taken at the next frame.

`kit_dsp::BandRide::new(rate, &RideShape)` cuts the sound into three bands at `borders` (250 Hz and 3.5 kHz by default, Kraftur's; the second no lower than 1 kHz) that sum to it to the sample, and rides each down towards its mark (`marks`) by `how_far` of the way, following its level in `attack_ms` and `release_ms`; `dry` of the sound goes round. `paces` is how many times as long each band takes over both, and `together` how far of the way in dB each goes to the one furthest down: 0 is each by itself (settings: `kit::ride_pace(id, band)` and `kit::ride_together(id)`). Both sides take each band's one gain. `next(left, right)` is 20 ms late (`delay()`); `gain(band)` is each band's gain for a picture; `set` takes a new shape, and a moved border is worked out a part at a time and crossed to over the next blocks while `tend()` is called once a block, so that no block pays for the whole of it. `hold` gives each band back its place in the balance over `HOLD_S` seconds; `lean(band)` is where it sits against the whole against where it came in, in dB; `band_peaks()` each band's highest coming in and going on since last asked, and `bands()` each band as it went on, to be heard alone. The two in a row, bands then ceiling, are the shape the owner heard (`docs/limiter.md`, "The owner's ear on a limiter").

`kit_dsp::Held::new(rate, look_ms, true_peak, depth, waited)` is a ceiling as a plugin offers it, held one of the four ways of `kit::HELD_WAYS`: at Light a `Ceiling`, past it a `LeastChange` at one of its depths into one. `Depth::of_way(way)` turns a choice into the depth, or none for Light. Going to or from Light is a new `Held` and a new latency; `set_depth` moves between the other three as it plays. The settings are `kit::ceiling`, `kit::ceiling_ahead`, `kit::ceiling_between`, `kit::held_playing`, `kit::held_follow`, `kit::held_file` and `kit::held_tones`, and `kit::held_way(rendering, playing, follows, file)` says which way holds it now. A file that follows is made with `waited` as playing is, so it is what was played to the last bit. The settings of the bands are `kit::ride`, `ride_round`, `ride_rise`, `ride_fall`, `ride_push(id, band)`, `ride_low_to`, `ride_middle_to` and `ride_hold`. `kit_dsp::Wait::new(late)` holds a sound back by that many samples, for whatever is mixed or compared with one that is late.

On the page `import { limitPicture, heldWays, rideLane, levelLane, takenHang } from './kit/limit.js'`. `limitPicture(ui, draw, { label, drag, taken })` is `picture` with what a limiter's wants: its length is chosen on it (4, 10 or 30 seconds, or all there has been, kept for every editor), it is gone closer to with the wheel while it is pointed at, it keeps the most that was taken, and it is read at a moment by pointing or with the arrow keys. `taken` is `(at) => dB`, what was taken in one reading, from `at(ui.m.x)`. Its pen also has `past(meter)`, that meter over the length chosen in `pen.columns` columns, each the highest in it (`{ least: true }` for a gain, and a function of `at` in place of the meter for what is worked out from more than one: over all there has been that is read at the moment in each column where most was taken), and `mostAt(x, y, words)`, which puts the most that was taken in a lane's line of words and gives back its room. A lane given a `name` can be read; for one of your own, `laneRead(pen, name, box, count, says)`. Call `footWords` last: it is where a moment is said. A meter that tells a gain is `kit::meter(..).dips()`, or the most it took between two looks is lost. `heldWays(ui, costs)` gives the two lines of four notches and the link between them, for a sheet; `costs` is what each way past Light costs that plugin to play, as so many times Light, measured. `rideLane(ui, pen, band, box, playing)` draws a band of `BandRide`, from meters named `low_in`, `low_out`, `lean_low` and so on (`kit::level::lean_told`). `levelLane(pen, box, { came, went, mark })` draws any level about a mark, and `takenHang(pen, box, taken, { held })` what was taken, hanging from a line, with a thin line at the most. Which levels are drawn in the lanes is a person's choice in Settings (`pen.shown`), and `levelLane` and `footWords` see to it. Brimful, Kit Limiter and Kit Ceiling are made of these.

Every plugin keeps what its meters were for the last two minutes while no editor is open (`kit::past`), a slot thirty times a second of sound, and a page is told it when it opens: `ui.past`, `ui.trail` and `ui.readings` begin with that in them, and a plugin does nothing for it. A render is not kept.

### Dither

For a plugin that ends a chain, a limiter above all: `kit::dither(id)` (Off, or 24, 22, 20, 18 or 16 bits; `kit::dither_bits(choice)` turns its choice into a word length) and `kit::dither_shape(id)` (Flat, Gentle or Strong, Strong by default; `DitherShape::from_choice`). `kit_dsp::Dither::new(rate)` works the shapes out for the rate, then `set(bits, shape)` and `next(left, right)` a sample, last of all, after any gain or match. Each output lands on the word length with triangular noise of a step either way; shaped, each rounding's error is fed back through a filter of twelve taps made from the threshold of hearing at that rate. `headroom()` is how far an output can land from its input, full scale being one: a plugin with a ceiling sets it that much lower while dither is on, and the ceiling still holds with the dither in. It adds nothing to silence, from the start and after 64 exact noughts on both sides, and `reset()` starts the noise where it began, so a render made twice is the same to the bit. No latency.

### A coil

`kit_dsp::Inductor` is one band made by a coil and a capacitor whose core fills (`docs/tone.md`), and `kit_dsp::Coils` winds several on one core. `set(&CoilBand { .. }, &CoilShape { .. })` and `next(x)` a sample; `next_beside(x, beside)` with the `felt()` of other coils on the same core fills it from beside. A band can be as narrow as `MOST_Q`, 4,000: an equaliser's bands stop at 10, and a coil struck and left to ring as an instrument's are needs the rest to ring for seconds at a few kilohertz. `next_among(x, around)` fills the core around a coil by how much other coils have lately swung, eased, on the scale of `felt`: it moves the band up as their flux would and leans it neither way. Struck coils left to ring on one core take each other this way, since filled by each other's swing as it happens one pumps another as a swing pumped at twice its pitch grows. `coil_push(coil, hz)` is how hard a band at `hz` is pushed: a flux of one there stands where the core starts to give way, which is what an oversampling rate is chosen by before the sound comes. A bell rung with nothing through it gives its lift times the current in the coil, so what it adds over its lift is the current itself (Wound Bells).

### The store

What plugins keep in common on a machine, between projects and between each other (`docs/decisions/0010`). Not built into a plugin: `kit-store` is a library of its own, `dap_store`, and a plugin loads it through `kit-store-client`, so that a process holds one copy of its engine however many plugins are open.

```rust
use kit_store_client::Client;

// Where the setup keeps it. A plugin copied in by hand has none.
let Ok(store) = Client::installed() else { return };
store.put("song", "key", b"A minor", "wispidi")?;
let key = store.get("song", "key")?;          // Option<Vec<u8>>
store.put_all("presets/brimful", &[("Loud", a), ("Soft", b)], "brimful")?;
let names = store.keys("presets/brimful")?;   // in order
let seen = store.changed()?;                  // moves when another writes
```

A value is bytes under a scope and a key. A scope says whose it is and what kind; several values put together are all kept or none are. `changed()` is cheap enough to ask every tick of an editor, and moves only when some other opener has written.

The rules that come with it:

- Never from `process`. Every call may wait on the disk or on another opener.
- A plugin must work with no store: `Client::installed()` fails on a machine where the setup has not put the library, and that is an ordinary day, not an error to show.
- Nothing goes in that cannot be made again from a person's own files or by looking again, until the store has earned more.
- A project's own state does not go in it.

The store is parked, and since `docs/decisions/0015` no release carries its library: `Client::installed()` fails on every machine until that changes. What a person chose for every editor is in a plain file instead (`kit_webui::choices`). A setup that is given the library puts it in place with the first plugin it installs and keeps it in step after (`docs/setup.md`): `home_in` gives the folder for a machine's own application data, and the setup is held to the same one. A test that needs the library as a plugin finds it asks `kit_store_client::testing::library()`, which has cargo build it once.

The store is parked, by the owner's word on 19 December 2026, until something needs it badly enough to say what it should be: what is here stays and nothing more is built on it for now.

Its first client is small on purpose (`docs/decisions/0011`): what a person chose for every editor. The theme, the density and the settings beside them are kept in the store's `editor` scope, each under its own name, so they hold in every host and an editor already open follows one changed beside it. A plugin does nothing to have this: the kit's page says `{ type: 'choice', key, value }` as each is chosen, `kit_webui::choices` keeps it on a thread of the editor's own, and the page is told `{ type: 'choices', values }` when it opens and when another editor changes one. A new choice for every editor goes in `CHOSEN` in `kit/ui/kit.js` with the values it may take.

## Too large for a daily run

These are built in a session with the owner, not by a daily run on its own (`docs/daily-run.md`, "When the day does not work out"). An idea that needs one waits for it.

- Reverberation, past the base the kit now has (`kit_dsp::Reverb`, above).
- Following pitch, past the base the kit now has (`kit_dsp::Pitch`, above).
- Moving pitch, past the base the kit now has (`kit_dsp::Shift`, above).
- Limiting, and the splitting of a sound into what strikes and what sustains that it is built on (`docs/limiter.md`, `docs/transients.md`): the reading and the split, the ceiling and the ridden bands above are the first steps.
