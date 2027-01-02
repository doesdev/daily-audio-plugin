# The daily run

One run makes one plugin, start to finish, and leaves the repo able to make the next. A run starts with no memory of the last: everything it needs to know is in this repo, and everything the next run needs to know must be written back to it before the run ends.

## The promise, and its limits

Each plugin does something new to the world, not just new to this repo. Nobody can prove that. What a run can do is look hard, write down where it looked and what it found, and say plainly what the nearest existing things are. `NOVELTY.md` is that record. A run that finds its idea already exists drops the idea; it does not reword it until it sounds new.

A run cannot hear. The checks catch a plugin that is broken, slow or silent; they do not catch one that is dull. The demos in each release are how a person finds that out, and the ledger is where they say so.

## 1. Read

- `ideas/ledger.md`: every plugin made and every idea dropped, so nothing is made twice.
- `ideas/backlog.md`: ideas waiting, what the listener reaches for, and notes on what kinds have gone well.
- `ideas/captures/`, if it is there: what was captured of our own plugins at work and is waiting to be looked into (`docs/captures.md`). A finding marked wrong in one that has shipped is a repair, below.
- `docs/kit.md`: how a plugin is written, and what the kit cannot do yet.
- `docs/design.md`: how an editor looks, and what it avoids.

## 2. Repair first

Look at the last check run on main and at yesterday's pull request. The run happens on Linux; the editor only builds on Windows, in CI. So yesterday's Windows result is the first thing today's run learns.

- Main is red: fix that first, in a pull request of its own with the `daily` label and a ledger line. When it is merged and main is green, go on to the day's plugin.
- Yesterday's pull request is red or unmerged: fix it on its branch and see it merged, then go on to the day's plugin.

A repair is not the day. Every run so far that found something to fix has fixed it and shipped a plugin as well, and that is the standing order: the fix goes in first, in its own commit or its own pull request, and the day's plugin follows it. The same holds for anything a run finds wrong on the way, in the kit or in a plugin already shipped: fix it, with a test and a changelog line, and carry on. Only a repair that takes the whole run stands in for the plugin, and then the ledger says so in as many words.

## 3. Choose the idea

Take the first idea in the backlog that still holds up, or think of a better one. A good idea:

- is one idea, said in a sentence, that a musician would want to try;
- leans, where it honestly can, on what the listener reaches for (`ideas/backlog.md`): those levers are how familiar ground gets somewhere new, and instruments are wanted as well as effects;
- fits one screen and about a dozen settings at most;
- can be heard: a demo of it sounds different from a demo without it;
- can be built on the kit as it is, or with one small kit addition.

Then look for it, before writing any code:

- plugin databases and shops (KVR, Plugin Boutique, the big makers' catalogues), by what it does, not what you would call it;
- GitHub and the free plugin world (Airwindows, Surge, Vital, Valhalla and the like);
- papers: DAFx, AES, ICMC, arXiv;
- patents, by technique (Google Patents).

Write `NOVELTY.md` (`npm run new` makes its outline): what is new, the nearest existing things with links and how this differs from each, where you looked, what would change the answer, and how its editor will stand against the best of its kind (`docs/design.md`, "The bar").

What ships names no other product. "What is new" says what the plugin does in its own words, since a release's notes quote it, as they do the README's first paragraph; the products go under "Nearest existing things" and in `benchmark.json`. The manual, the changelog, the editor, the presets and each setting's words name none either. A maker or product named in a register for the first time goes in `OTHERS` in `scripts/names.js`, which is the check.

- It already exists: write it in the backlog under Dropped with the link, and choose again.
- A patent that looks in force seems to cover the technique: do not build it. Write it under Dropped with the patent's number. This is not legal advice and a run is not a lawyer; when unsure, drop it.
- It exists but this takes it somewhere it has not been: say exactly where, in the first section. "X, but with Y" is fine when Y is real.

## 4. Build, in this order

```sh
npm run new -- NAME "Display Name"      # --instrument if it is played
```

1. `NOVELTY.md`.
2. The spec in `src/lib.rs`.
3. `tests/sound.rs`: what it promises, failing.
4. The sound, until `cargo test -p NAME` passes. Whatever of its own a plugin keeps between samples (a filter's memory, a sum that runs on) is kept in an `f64`, and so is anything a quiet sound is added to before a curve: in singles those hiss (`docs/quality.md`, "Doubles"). `DAP_MEASURE=1 cargo test --release -p NAME how_far_under -- --ignored --nocapture` prints how loud the hiss is under a low note. Anything made cheaper to play within the budget (a rate halved, a filter shortened, a reading thinned), at any cost to the sound, ships the kit's When rendering setting (`kit::render_best`) and is whole in a render at Best, with a test that a render takes the full path and playing does not (`docs/quality.md`, "Rendering").
5. The editor: `ui/main.js`, `ui/style.css`, to `docs/design.md`. Start with the picture on the glass: the picture only this plugin has. An editor with no picture, or a stock one, is not finished.
6. `docs/scenes.json`, `npm run shots -- NAME`, and look at every picture. A picture that looks wrong is a bug.
7. `docs/manual.md` and `README.md`.
8. `examples/demo.rs`: the settings that show what is new.
9. `npm run check`.

## What every plugin ships with

A Mix (`kit::mix`) and level matching (`kit::level_match`), wherever they make sense, which for an effect is nearly always. `npm run new` starts a plugin with both. Take one out only for a reason a musician would accept, and write that reason in `benchmark.json` under `tools` in place of `true`: the check asks for one or the other. Write its `CHANGELOG.md`: `npm run new` starts one, and its one entry says what the plugin is in a line. A later change to a plugin bumps its version and adds an entry above, `## VERSION (DATE)`, of what someone using it will notice. A change to the kit adds to today's entry in `kit/CHANGELOG.md`, and each plugin it reaches gets a version and an entry of its own, in that plugin's words. The release's notes quote both.

Say what kind of thing it is with `const CATEGORY` (`docs/kit.md` lists them): it is where a host files the plugin, and the suite fails one that does not say.

Three more belong to what a plugin is made of, and each is the same in every plugin that has it:

- **Mid and side.** A plugin that works on them apart ships `kit::listen` (Both, Mid, Side: `listen(ui.p.listen, { ui })` on the glass, in a `column` over the meters) and `kit::balance`, a value on the sheet, and runs `kit_dsp::MidSide` last, after the match and the trim.
- **A valve.** A plugin that models one runs it through `kit_dsp::Tube` and ships all seven of its settings (`kit::tube_stage` and the rest: `docs/kit.md` lists them). The foot then has the Tube button and its window with no more written. Draw `tubeCurve` where the editor shows the curve.
- **A transformer.** The same with `kit_dsp::Transformer` and its seven (`kit::iron_drive` and the rest).

`docs/tone.md` is why the levers are what they are. A plugin does not add a lever or a character of its own to either window: a better one goes in the kit, with its reason there.

And a **sidechain** wherever what the effect follows could as well be another track (a follower, a detector, anything that leans, ducks or keys): `KEY_IN`, `kit::key` and a test that it pushes when on, is unheard when off, and that nothing pushes when it is on and unrouted. With it always go the kit's four settings for what is followed and `kit_dsp::Follow` (`docs/kit.md`): which part, between which pitches, and Hear. `benchmark.json` answers for it under `tools` as `follow`.

Each rests where it changes nothing. `benchmark.json` answers for all three under `tools` as `mid_side`, `tube` and `transformer`: `true`, or a few words saying the plugin has none. The manual documents every one of their settings.

Matching goes before the output trim, and a test in `tests/sound.rs` shows that with it on, what goes out is as loud as what came in.

## When the kit grows

A standing order from the owner (2026-11-30): whenever the kit gains something a plugin could use, the whole line-up is looked at again in the same piece of work, not only the plugin it was made for. The input and output knob went into Undertow alone at first, and Ironside, which is worked by level just as much, was left without it. That is what this is here to stop.

So a change that adds a tool to the kit also:

1. Adds the tool to `TOOLS` in `scripts/benchmarks.js`. From then the check fails until every plugin's `benchmark.json` says of it, under `tools`, either `true` or why it makes no sense there.
2. Goes through every plugin in `plugins/`, the template included, and answers honestly. "It was not built with it" is not a reason. A reason is one a musician would accept: an instrument has nothing coming in, a plugin that bends nothing has nothing to oversample.
3. Gives the tool to each plugin that should have it, in that same pull request or the next: tests first, a new version, a line in its changelog, its manual and its pictures.

The daily run does the same in step 2, "Repair first": if the kit has a tool some plugin has not answered for, that comes before the day's new plugin.

The line-up as it stands, by `tools` in each `benchmark.json`:

| | Mix | Match | Mid/side | Tube | Transformer | Quality | Levels | Stereo | Bands | EQ | Coil | Render | Dither | Played | Sent | Brought |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Undertow | yes | yes | yes | yes | no | yes | yes | yes | yes | no | no | yes | no | no | yes | no |
| Ironside | yes | yes | yes | no | yes | yes | yes | yes | yes | no | no | yes | no | no | yes | no |
| Cone Rider | yes | yes | yes | no | no | yes | yes | yes | yes | no | no | yes | no | no | yes | no |
| Lodestone | yes | yes | no | no | yes | yes | yes | no | yes | no | no | yes | no | no | yes | no |
| Hand-Me-Down | yes | yes | yes | no | no | no | no | yes | yes | no | no | no | no | no | yes | no |
| Aftersound | no | no | yes | no | no | no | no | yes | no | no | no | no | no | no | no | no |
| Shiver | yes | yes | no | yes | no | yes | yes | no | yes | no | no | yes | no | no | yes | no |
| Grit Iron | yes | yes | no | no | yes | yes | yes | no | yes | no | no | yes | no | no | yes | no |
| Stillroom | yes | yes | no | no | no | no | no | no | yes | yes | no | yes | no | yes | yes | no |
| Stillwide | yes | yes | yes | no | no | no | no | yes | yes | no | no | no | no | no | yes | no |
| Kit Valve | yes | yes | no | yes | no | yes | yes | no | yes | no | no | yes | no | no | no | no |
| Kit Iron | yes | yes | no | no | yes | yes | yes | no | yes | no | no | yes | no | no | no | no |
| Kit Sides | no | no | yes | no | no | no | no | yes | no | no | no | no | no | no | no | no |
| Kit Meters | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no |
| Kit Room | yes | yes | no | no | no | no | no | no | yes | yes | no | yes | no | yes | no | no |
| Kit EQ | no | yes | no | no | no | no | no | no | no | yes | no | yes | no | yes | yes | no |
| Yoke | yes | yes | no | no | no | yes | yes | no | no | no | yes | yes | no | no | no | no |
| Quench | no | no | yes | yes | no | yes | no | yes | no | no | no | yes | no | no | no | no |
| Stillglow | yes | yes | no | yes | no | yes | yes | no | yes | no | no | yes | no | no | yes | no |
| Henry | yes | yes | no | no | no | yes | yes | no | no | no | yes | yes | no | no | no | no |
| Ballast | yes | yes | no | no | no | yes | yes | no | no | no | yes | yes | no | no | yes | no |
| Tickler | yes | yes | no | yes | no | yes | yes | no | no | no | no | yes | no | no | no | no |
| Bifilar | yes | yes | yes | no | no | yes | yes | yes | no | no | yes | yes | no | no | no | no |
| Small Hours | yes | yes | no | no | no | yes | yes | no | no | no | yes | yes | no | no | no | no |
| Second Wind | yes | yes | no | no | no | no | no | no | yes | no | no | yes | no | yes | no | no |
| Hindsight | yes | yes | no | no | no | no | no | no | yes | no | no | yes | no | yes | yes | no |
| Brimful | yes | yes | no | no | no | no | yes | no | yes | no | no | own | yes | own | no | no |
| Lamina | yes | yes | no | no | yes | yes | yes | no | yes | no | no | yes | no | no | yes | no |
| Wound Bells | no | no | no | no | no | yes | no | no | no | no | yes | yes | no | no | no | yes |
| Inrush | no | no | no | no | no | yes | no | no | no | no | no | yes | no | no | no | yes |
| Kindling | no | no | no | yes | no | yes | no | no | no | no | no | yes | no | no | no | no |
| Cleave | yes | yes | yes | yes | yes | yes | yes | yes | yes | no | no | yes | no | no | yes | no |
| Switchgear | yes | yes | no | no | yes | yes | yes | no | yes | no | no | yes | no | no | yes | no |
| Pecking Order | yes | yes | no | no | no | no | no | no | yes | no | no | no | no | no | yes | no |
| Slow Clap | yes | yes | no | no | no | no | no | no | yes | no | no | no | no | no | no | no |
| Roshambo | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no |
| Roundabout | yes | yes | yes | no | no | no | no | yes | yes | no | no | no | no | no | yes | no |
| Well Timed | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no |
| Force of Habit | yes | yes | no | no | no | no | no | no | yes | no | no | no | no | no | yes | no |
| Fall In | no | no | yes | no | no | no | no | yes | no | no | no | no | no | no | no | yes |
| Rounds | yes | yes | no | no | no | no | no | no | yes | no | no | no | no | no | no | no |
| Rough Patch | yes | yes | no | yes | no | yes | yes | no | yes | no | no | yes | no | no | yes | no |
| Seating Plan | yes | yes | yes | no | no | no | no | yes | yes | no | no | no | no | no | no | no |
| Kit Send | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no |
| Kit Introspect | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no |
| Kit Chain | yes | yes | no | no | no | no | yes | no | yes | no | no | no | no | no | yes | no |
| Off Script | yes | yes | no | no | no | no | no | no | yes | no | no | no | no | no | yes | no |
| Kit Limiter | yes | yes | no | no | no | no | yes | no | yes | no | no | yes | no | yes | no | no |
| Kit Ceiling | no | yes | no | no | no | no | yes | no | no | no | no | own | no | own | no | no |
| Kit Dither | no | no | no | no | no | no | no | no | no | no | no | no | yes | no | no | no |
| Drip Feed | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no | yes |
| Sore Spot | yes | yes | no | yes | no | yes | yes | no | no | no | no | yes | no | yes | yes | no |
| Party Line | yes | yes | no | no | yes | yes | yes | no | no | no | yes | yes | no | yes | no | no |
| Slide Rule | yes | yes | no | no | no | yes | yes | no | no | no | no | yes | no | yes | no | no |
| Elbow Room | yes | yes | yes | no | no | no | no | yes | yes | no | no | no | no | no | yes | no |
| At Odds | yes | yes | yes | no | no | no | no | yes | yes | no | no | no | no | no | no | no |
| Of Two Minds | yes | yes | no | no | no | no | no | no | yes | no | no | no | no | no | no | no |
| Template | yes | yes | no | no | no | no | no | no | yes | no | no | no | no | no | no | no |

A plugin that makes something cheaper while playing that is not a rate ships the kit's When playing setting with it, and its manual says how much more the full path costs played and how late it is, measured (`DAP_MEASURE=1 cargo test --release -p NAME what_playing_as -- --ignored --nocapture`).

Every plugin sends its sound to any other that will take it, with nothing written in it (`docs/decisions/0017-sound-sent-from-plugin-to-plugin.md`), so Send has no column. Sent is the other end: a plugin with a sidechain takes what is sent.

Each "no" has its reason in that plugin's `benchmark.json`.

## The kit's pieces, given away

Twelve plugins are not daily plugins and a run does not make more like them unasked: Kit Valve, Kit Iron, Kit Sides, Kit Meters, Kit Room, Kit EQ, Kit Send, Kit Introspect, Kit Chain, Kit Limiter, Kit Ceiling and Kit Dither. Each is one piece of the kit with nothing before it and nothing after (`kit_dsp::Tube`, `kit_dsp::Transformer`, `kit_dsp::MidSide`, `kit_dsp::Loudness`, `kit_dsp::Reverb`, `kit_dsp::Eq`, for Kit Send `kit::send`, for Kit Introspect `kit::look` and `kit-probe`, for Kit Chain `kit-hold`, then `kit_dsp::BandRide`, `kit_dsp::Held` and `kit_dsp::Dither`), and each is free and stays free: the owner's decision of 3 December 2026 is that the kit's pieces that make sense alone always are. They claim nothing new, and their `NOVELTY.md` says so in its first line. Their first test is that they are the kit's piece sample for sample, so a change to the kit's valve is a change to Kit Valve: it gets a version and a changelog line like any plugin the change reaches.

Kit Meters is the fourth: `kit_dsp::Loudness` with a face. A meter worth giving away measures loudness and true peak, which the kit did not, so the loudness meter was built first, in the kit, to BS.1770 and against the EBU's test signals (`docs/kit.md`, "Loudness").

Kit Room is the fifth, asked for by the owner on 4 December 2026: `kit_dsp::Reverb` with its own settings and no more. What a reverb alone lacks beside the free leaders (predelay, early reflections, a filter in and out) goes into the kit's reverb first and reaches Kit Room from there. The predelay came on 26 December 2026; early reflections have not. The filter in and out came as the kit's equaliser (`kit_dsp::Eq`), eight bands before the room and eight after: more than the room alone, and the owner's decision of the same day, since a room is judged by what is let into it and out of it.

Kit EQ is the sixth, asked for by the owner on 4 December 2026: an equaliser built in the kit to stand beside the best (`docs/eq.md`) and given away, its editor agreed on the design canvas first (`design/canvas/eq`).

Kit Send is the seventh, asked for by the owner on 25 December 2026: the sending every plugin has, on its own, for a track with none of the others on it. The track goes through to the bit.

Kit Introspect is the eighth, asked for by the owner on 25 December 2026: what another plugin, or a chain that Kit Send names, does to the sound, read from the music and from tests, and put down as a capture that a run can act on (`docs/captures.md`). The track it is on goes through to the bit.

Kit Chain is the ninth, asked for by the owner on 25 December 2026: several plugins held as one and changed as they play (`docs/decisions/0021`). A plugin a run makes should sit well in it with nothing written for that: the suite holds every one of ours to playing from its own file what it plays when run directly. One that keeps something it does not save loses it when it is moved in a chain.

Kit Limiter, Kit Ceiling and Kit Dither are the tenth to the twelfth, asked for by the owner on 25 December 2026 as extracts from Brimful, and split where its own tabs are: the ridden bands, the ceiling with its four ways of being held, and the dither. In a row, with Kit Limiter's Catch off, they are Brimful, but for the hundredth of a dB or less that Brimful lowers its own ceiling by for its dither. What the four share is the kit's and is written once (`kit_dsp::Held`, `kit_dsp::Wait`, the settings `kit::ride` to `kit::held_tones`, and `kit/ui/limit.js`), so a change to one of these reaches Brimful and the piece alike.

## The benchmark comes first

Before the editor, write `plugins/NAME/benchmark.json` (`docs/benchmarks.md`): the kind of plugin this is, at least two of the best of that kind and what each does, and a verdict and a note on each of the seven points. Look the leaders up; do not describe them from memory. Read the tally `npm run check` prints: if this plugin needs something the kit is under the bar on, close that in the kit first, in its own commit, with its entry in `kit/benchmarks.json` and its tests.

## 5. The rules that keep this honest

- Never weaken a check to pass a plugin. Not a threshold, not an `#[ignore]`, not a deleted assertion. If a check is wrong, that is a kit change with its own reasoning in `docs/decisions/`, in its own pull request, and no plugin ships on it the same day.
- Never meet a check with a part the plugin would not otherwise have. A limiter, a clamp or a gate put in so that a check passes is the check weakened from the other side: the sound is changed for every user to satisfy a test. If the plugin is right and the check is not, that is the case above; say so in the pull request and stop.
- A kit change goes in its own commit with its own tests, and the template must still pass.
- Build with the toolchain CI pins (`RUST` in `.github/workflows/check.yml`), where the machine has it. The check stops on an older one. On a newer one it goes on and leaves the lints and the format to CI ("When the machine's Rust is newer", below).
- Never change an id that has shipped: not a setting's, not a class id, not the CLAP id.
- Never commit a picture you have not looked at.
- Say what was not verified. On Linux that is always the editor in a real WebView2 and both validators.
- No em or en dashes in docs. The check enforces it.

## 6. Hand it over

Branch `daily/YYYY-MM-DD-NAME`. Commit the kit changes first, then the plugin. Add a line to `ideas/ledger.md` and move the idea out of the backlog in the same pull request.

Open a pull request with the `daily` label. Its body says:

- what the plugin does, in two sentences;
- what is new about it, from `NOVELTY.md`, and the nearest thing found;
- the editor's picture;
- what was run and passed, and what could not be run here.

CI then runs the check on Windows. If it passes, CI merges the pull request and releases the plugin. If it fails, the pull request stays open and tomorrow's run starts there.

## Catching up

When days have been missed, each is made up by a run of its own, told in its message which day it is making up. Such a run is a daily run in every respect but its date:

- Its branch is `daily/YYYY-MM-DD-NAME` and its ledger line is dated with the day it makes up, not the day it runs, so the ledger keeps one line a day. Changelogs take the day the work was done.
- One at a time. A catch-up run does not start while a daily pull request is open: two runs choosing from the same backlog at once choose the same idea, and both write the ledger. It waits for the one before to merge, then starts from main as it then stands.
- Oldest day first, and the day's own scheduled run counts as the newest.
- "Repair first" holds as on any day, and so does "When the day does not work out": a missed day that ends in an honest "not today" is made up; it is not tried again.
- No shortcuts for being behind. A catch-up plugin is held to the same search for prior art, the same benchmark and the same check. A day left blank in the ledger is better than a plugin made to fill it.

The ledger is the count of what is owed: a day with no line and no plugin is a day to make up.

## 7. When the day does not work out

A run that cannot get a plugin through the check does not ship one. Push the branch, open the pull request as a draft without the `daily` label, and write the ledger line with what went wrong and what would fix it. A day with an honest "not today" is worth more than a plugin that should not have shipped.

### When only the timing fails

`is_within_budget`, `a_tail_costs_no_more_than_the_sound` and `a_reset_fits_in_a_small_buffer` measure the machine as well as the plugin, and the run's machine is slower than CI's. Off Script was finished on 25 December and sat a day as a draft because of it, with CI green. So when those are all that fails, run each one again alone, with nothing beside it (`cargo test -p NAME is_within_budget`), and then:

- It passes alone: the machine was busy. Go on.
- It fails alone in a plugin this branch changes, or that is built on kit code this branch changes: the failure is real. Make it cheaper, and do not hand it over until it passes.
- It fails alone in a plugin this branch has nothing to do with, and fails the same way on main: it is not the day's. Run every step of the check after `tests` by hand, open the pull request ready and with the `daily` label as on any day, and say in its body which check failed, on which plugin, and by how much. CI runs the same check whole and merges nothing that fails it. Name the plugin in the ledger line; making it cheaper is the next run's first repair.

This is for timing and nothing else. Any other failure is a failure, wherever it is.

### When the machine's Rust is newer

The run's machine gets a newer Rust by itself, and it may not be able to fetch the one CI pins. That holds nothing up. Drip Feed was finished on 26 December and sat as a draft because of it, with CI green. Do not look for a mirror and do not run the steps by hand: `npm run check` goes on by itself, and says at the end if the lints or the format failed under the newer one.

- Put right what is said of the day's own code, in words the older Rust knows too. Never name a lint in an `#[allow]` that the older one may not have: CI fails on the name.
- What is said of code the day did not touch is left alone. Say in the pull request's body which Rust ran and what it objected to, open it ready and with the `daily` label as on any day, and let CI judge.
- Every other step still has to pass.

Then the pin follows, so that this does not become the usual way. When the day's pull request is open, raise `RUST` to exactly what `rustc --version` says here, never past it, in a pull request of its own with the `daily` label: that number, whatever the newer clippy asks for in code we have, and a line in `kit/CHANGELOG.md`. The whole check passes on it here, since the machine and the pin are then the same.

If the same thing in the kit got in the way twice, the next run fixes it first, with tests and in its own commit, and then makes the plugin it was in the way of.

An idea is not put off because the kit lacks a tool it needs. The run builds the tool, in its own commit with its register entry and its tests, looks the line-up over ("When the kit grows"), and then builds the plugin on it. The exception is a tool too large to do well in a day beside a plugin: `docs/kit.md` lists those under what the kit cannot do yet, and they are built in a session with the owner, not by a daily run on its own. An idea that needs one waits for it.
