# Quality: oversampling, rendering, and defaults

Asked for by the owner on 2026-11-28 and built the same day. This is what there is, why it is the way it is, and where it is under.

## What was asked for

1. **Oversampling that looks after itself**: not seen by the person using the plugin, and spent only where it makes the sound better.
2. **Oversampling by hand**, set apart for playing and for rendering.
3. **Quality at any cost when rendering**, as an option.
4. **Any of these choices kept as the default**: for every instance of that plugin in the session, for that plugin from now on, and the same again for every DAP plugin.

The owner's two decisions: playing starts at Auto, and rendering starts at Best.

## Why oversample at all

A valve or a transformer bends the sound. Bending makes harmonics, and those above half the sample rate fold back down as tones that were never played. Running the bend at several times the rate, between two steep filters, puts the fold out of hearing. The cost is processor time and a little delay.

## What a person sees

Four settings, in Settings, under the plugin's own tab, of any plugin that bends the sound, under a line that says they are that plugin's own and saved with the project:

- **Oversampling**, while playing: Auto, Off, 2x, 4x, 8x, 16x.
- **Filters**, while playing: In step, or Least delay for playing it live (`kit::filters`; "The least delay" below).
- **When playing**: Light, which goes by the two above, or As rendered, which plays what a render at Best gets ("Playing it" below).
- **When rendering**, to a file: Best, As playing, Off, 2x to 16x.
- **Keep as default**: For this plugin, or For every DAP plugin. Pressing one does two things at once. Every instance open now that it reaches is set to match, and every instance made from now on starts there. A project saved before keeps what it was saved with.

## How it works

### The oversampler (`kit_dsp::Oversampled`)

- Rates of 2, 4, 8 and 16, each doubling one half-band filter. Every other tap of a half-band is nought, so a doubling costs one sum on the way up and one on the way down.
- Three sets of filters. When playing, they hold what they stop 80 dB down and the sound is 39 samples late. When rendering they hold it 130 dB down and it is 65 samples late. The third is for playing with the least delay, 5 samples, and has a section of its own. An instrument's sound begins between the filters and only goes down through them, so it is later by about half as much, 20 samples, 33 or 3, and that is what it tells its host (`Oversampled::delay_of_made`).
- **The delay is the same whole number of samples at every rate**, Off included. A plugin tells its host that number once for playing and once for rendering, and moving between rates never moves the sound in time. Everything the bend is mixed with waits as long.
- **Changing rate is not heard.** The new rate runs beside the old until its filters are full, then the two are crossed over 32 samples. At every rate the bend stands at the same moment of the sound, and once the new rate's way up is full the bend itself is handed over there, at the edge of a step. So a core that sums the sound up is neither given a stretch of it twice nor made to miss one, which it would carry for most of a second. The kit's tests change every rate for every other under a transformer, coils, a valve and a ringing tank.
- A second signal that steers the bend (Undertow's bias) is carried up to the high rate and held back to meet the sound there.

### The least delay (`kit_dsp::Filters::Soon`)

A filter with no turn of phase is late by half its length, and there is no way round that. One with the least delay there is turns the phase of what goes through it, most toward the top. The leaders offer a choice of the two, and with theirs the whole of the bent sound goes through the filter: mixed with a dry sound that has not, half and half, a turn of 60 degrees at 15 kHz is 1.2 dB gone and half a turn at 20 kHz is a hole, with nothing bent at all. The other way out is to send the dry sound through the same filters, and then nothing that goes through the plugin is left alone.

Here neither is needed. Only what the bend adds goes through the filters, and the sound goes round them and waits a whole number of samples, whichever set it is. So a bend that does nothing still gives back the very samples, at every rate, the dry side of a Mix lines up to the sample with the sound inside the wet, and what is turned is only what was added. Each doubling is two chains of all-passes a sample apart, the elliptic half-band, five links for the first and two or three for each after, 80 dB down as the others for playing are. They are late by parts of a sample, and a link before them and one after make that up to a whole one, so that the delay is one number, 5, at every rate and at any sample rate, and a change of rate is handed over at the same moment of the sound as with the others.

How far round what is added comes, at 48 kHz, against the sound:

| | 1 kHz | 2 kHz | 5 kHz | 8 kHz | 10 kHz | 12 kHz | 15 kHz | 20 kHz |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2x | 0 | 0.1 | 1.6 | 7 | 15 | 27 | 59 | 186 |
| 4x | 0 | 0 | 0.8 | 4 | 10 | 20 | 48 | 170 |
| 8x | 0 | 0.1 | 1.7 | 8 | 16 | 29 | 64 | 203 |
| 16x | 0 | 0.1 | 2.3 | 10 | 20 | 35 | 75 | 222 |

It is at its own level to 20 kHz at every rate. What that comes to in the sound: a full tone driven half as far again over a `tanh`, mixed half and half, is within a hundredth of a dB of what the other filters give to 5 kHz, a tenth or so at 10 kHz, about 1 dB off at 15 and 2.8 at 20. At Off nothing is turned at all. What folds is held as far down as with the others for playing, and it costs less than they do: about a third less (`docs/performance.md`).

It is a setting and not the way it always is because it does change the top. It starts at In step, which is what every song made before it has. A render has the time, so it never uses these. Chosen while it plays, the host is asked to start the plugin again, as for anything that moves its delay. The suite holds every plugin that oversamples to all of that (`the_least_delay_is_told_and_the_sound_stays_in_line`).

### Auto (`kit_dsp::Need`)

A curve as smooth as a valve's makes harmonics that fall away by a steady ratio from each to the next, and the ratio depends on how far up the curve the sound reaches: gently driven each is a small part of the last, driven hard they barely fall. The first harmonic that can fold into hearing is the one that reaches past the running rate less 20 kHz. So from two things the plugin already knows, how far up the curve the sound reaches and how fast the sound going in moves, the lowest rate that keeps what folds 100 dB down can be worked out, sixteen samples at a time. That floor is `kit_dsp::FLOOR`.

- A bass driven hard runs at the plain rate: its harmonics run out long before they reach the fold. So does anything barely driven.
- A bright sound driven hard goes to 8 or 16.
- A rate is taken up at once and let go a step at a time, a quarter of a second after it stops being needed.
- A triode has a corner where it cuts off, and a sound that reaches near it is given the most there is.
- Steel is not a smooth curve either, and says so (`Reach`). Each time the flux turns, its lag stands still, and when it lets go it is off at full speed at once: a jump in the sound, which holds every pitch and never runs out as a smooth curve's harmonics do. Its size does not depend on how hard the core is driven, so a steel core with no Drive has it too.

**What steel folds.** Measured on 26 December 2026 with tones whose harmonics fold to places between harmonics, so that what folds is told apart from what is only a little different from rate to rate. A 1,500 Hz tone at 3 dB under full through a steel core, Size 60 Hz and Drive a half, in dB:

| | 1x | 2x | 4x | 8x | 16x |
| --- | --- | --- | --- | --- | --- |
| Folded, with the lag worked at the samples | -44 | -59 | -72 | -84 | -95 |
| Folded, with it worked between them | -56 | -86 | -108 | -128 | -146 |
| Folded, nickel | -156 | -156 | -156 | -156 | -156 |

So it was folding and not a difference of steps, and Auto chose 1x. A rate alone could not have mended it: 16 times did not reach the floor. The lag is now worked between the samples (`kit/dsp/src/lag.rs`): where the flux turned and where the lag let go are found on a curve through its samples, and the corner is rounded off over two samples either side. That needs the next two samples, which are guessed at from how the flux has been going. A guess that does not come true leaves a small bump, and is counted as if it folded. At 16 times a steel core sounds as it did: on a loud mix what changed is 108 dB under full scale or more on the whole and 79 at its worst instant. Nickel is the same to the bit, and so is every rate it is given.

**How the rate is chosen for it.** The core counts the jumps it has lately made and how large, and what they fold at each rate follows from that: about 30 dB less for the first doubling and 20 or more for each after. Over 320 cores set at random the rate chosen was mostly the lowest that would do; five were left out of that, which had not settled enough to be measured.

**A coil on steel** has the same lag, but there it goes into the current, and the current is the sound: where the lag lets go the sound turns a corner and does not jump. Since later on 26 December 2026 it is worked between the samples too, by the same code. A coil's lag is fed back round the band, so what is found between the samples is held to a fifth of a step from what the samples alone say: without that a wrong guess on a wild sound rang up without end. A bell of 15 dB, Q 3, on steel with the coil's Size at 100 Hz, in dB:

| | 1x | 2x | 4x | 8x | 16x | Auto |
| --- | --- | --- | --- | --- | --- | --- |
| Band at 1 kHz, Drive 30%, a tone at 1,025 Hz, before | -68 | -76 | -93 | -103 | -116 | 8x |
| now | -83 | -106 | -126 | -140 | -141 | 2x |
| Band at 5 kHz, full Drive, a tone at 5,025 Hz, before | -47 | -59 | -69 | -82 | -100 | 16x |
| now | -51 | -83 | -99 | -116 | -135 | 8x |
| Band at 8 kHz, full Drive, a tone at 6,025 Hz, before | -48 | -59 | -71 | -81 | -91 | 16x |
| now | -41 | -72 | -90 | -112 | -130 | 8x |

Auto counts a corner rounded off that way for the little it folds, so it asks for half or a quarter of the rate it did. Over 533 coils set at random (bells and shelves, any size, Drive and Iron) the rate chosen was the lowest that would do in 468, higher in 60 and lower in 5, and where it was too low the loudest fold was 82 dB down. At 16 times a coil on steel sounds as it did: what changed is 121 dB under full scale or more on a made mix. On nickel nothing is changed.

What is left between 4 times and 16 on a mix through steel (57 dB down at its worst instant, where the old Auto was 30) is level and timing at the very top and not folding: with the hiss made of harmonics, so that a fold can be told, what folds is at the floor.

What it costs is in `docs/performance.md`.

### Rendering

A host says when it is rendering to a file: VST3 in its process setup, CLAP through its render extension. The kit reads both and tells the plugin (`Plugin::rendering`) before it asks how late the plugin is, so the lateness told is the lateness for rendering.

At **Best** a render gets 16 times the rate, the steeper filters, and the finest of whatever else a plugin solves by steps: a valve's feedback is found in 8 turns of Newton's method, not 3.

What is made cheaper for playing is whole in a render. The owner's standing rule, from 9 December 2026: a plugin that makes anything cheaper while playing, at any cost to the sound however small, ships a **When rendering** setting that starts at Best, and in a render at Best takes the full path. The kit's is `kit::render_best`: Best or As playing, with the same key as the oversampling plugins' own (`render_quality`, whose first two choices are these), so it shows in Settings beside theirs and a default kept for one reaches the other. `kit::renders_best(choice, rendering)` says which path to take. Every plugin says in its `benchmark.json` (`tools.render`) that it has it, or that it makes nothing cheaper; the check fails otherwise.

So far: a room runs at the host's own rate however high (`Reverb::whole`; Kit Room, Stillroom), Hindsight and Second Wind find what they find at the full rate and not at half of it, Brimful's ceiling held by true peak keeps the design of the plain rates (`Ceiling::finest`), and before that ceiling Brimful holds what is over by the least change that holds it (`kit_dsp::LeastChange`), which is far heavier than its playing.

### Playing it

A render that is better than what was played is a render nobody has heard until it is made. So a plugin with a fuller path in a render ships the kit's When playing setting as well (`kit::play_best`, Light or As rendered, Light where it starts, beside When rendering in Settings), and takes the full path whenever `kit::takes_best` says: in a render at Best, and playing or rendering alike at As rendered, so that a render is then what was played. As rendered may be as late and as heavy as it must; the manual says how late and how heavy, measured. Brimful had it first and has since taken both settings to its face, as four depths for Playing and for Rendering with a link between them: the owner judged that what a mastering limiter plays and what it puts in a file is too much of the sound to sit in Settings (`docs/limiter.md`, "On the face"). That is Brimful's own and not the kit's way: a plugin whose full path is a small matter keeps the two settings in Settings. Every plugin that oversamples has it since 27 December 2026. Oversampling plays at any rate a render takes, and until then that was held to be enough, but at 16 times it still played by the filters for playing (80 dB down, 39 samples) and the shorter solve of a valve, and a render at Best has the steeper ones (130 dB, 65 samples) and the whole solve. At As rendered it is the render's own, whatever Oversampling and Filters say, and the page says so on their rows; `Quality::as_rendered` is all a plugin needs for it, with `Filters::of`. Hindsight, Stillroom, Second Wind, Kit Room and Kit EQ have it that way since 24 December 2026, Kit EQ in its phase panel too, where its When rendering is. Measured, their full paths turned out light enough to play anywhere (`docs/performance.md`, "The full paths, played"). The suite holds every plugin with it to what it says: at As rendered it plays what a render at Best gets to the last bit, a render is then what was played, and the host is asked to start it again when it is moved. Playing keeps its boundaries, and As playing renders what is heard.

A plugin with the guard for bass on the sides also does that with no turn of phase in a render at Best, where playing it turns the middle to match the sides (`docs/mid-side.md`). It adds latency to the render, told to the host.

### Defaults (`kit::defaults`, and linking's `take`)

Two small files beside the presets, one for the plugin and one for every DAP plugin: a setting's key and its value on each line. A new instance reads them when it is made, the plugin's own after the one for all. Saying a default for all takes that setting out of every plugin's own file, so the last thing said is what holds. Instances open now are told over the same loopback channel linking uses.

### Everywhere (`kit::everywhere`)

A default is where an instance starts, and setting one moves the instances there are. A person may instead give a standing word over them all, in Settings: **when rendering, everywhere, Best**, or **while playing, everywhere, Lightest** (no oversampling, and Light where a plugin has When playing), or **delay, everywhere, Least delay** (the soonest filters, and Light where a plugin has When playing, for playing a part live through a finished project). It is put over an instance's own choices only where the sound reads them (`Shared::sounding`), so the host, the page, presets and projects go on having the instance's own, and have it again the moment the word is taken back. The row of a setting it is over says so.

- Lightest never touches a render: one at As playing gets what was chosen for playing.
- Lightest is the least work and Least delay is the least delay: a plugin that oversamples is as late at Off as at any rate, so the two are given apart, and both may hold. Least delay asks the host to start each plugin again, as choosing it in one does, and never touches a render.
- It speaks for the kit's own settings of quality. The four depths Brimful, Kit Limiter and Kit Ceiling have on their faces are left alone, since there the choice is one of sound.
- It is kept as a file that is there or is not beside the defaults, read when an instance is made, and told to those open now as a default is.
- A test run's instances speak only to their own process (`link::magic`), so that no test can move a plugin open in someone's song.

## Doubles

A float is a single or a double: seven digits or sixteen. A host gives a plugin singles and takes singles back, and a single holds a sound to 150 dB under itself, which is finer than any converter. So singles are enough for a sound passing through. They stop being enough in two places, and both were found by measuring, on 2026-12-01, when "rendering in doubles throughout" came up from the list of what was not done.

**Where a memory is large beside the steps it is made of.** A filter with a low corner at a high rate adds a ten-thousandth of the sound to what it holds each sample. A transformer adds the sound up into flux and takes each sample's bend from the last to turn it back: a 30 Hz note is a flux thousands of times the size of one sample's step. The rounding of the large number comes out as hiss under the small one.

**Where a quiet sound is added to something large.** A triode's curve begins by adding the sound to one, and every valve reads its curve the sound's distance from where it rests. A sound 66 dB down loses eleven of its bits to the one it is added to.

What was measured, and what was done:

| Block | In singles | Now |
| --- | --- | --- |
| `Transformer`, a 30 Hz note, at 192 kHz | hiss 83 dB under the note | 130 dB under, in doubles |
| the same at 768 kHz, where a render at Best runs it | 71 dB under | 151 dB under |
| Lodestone at its defaults, rendered at Best at 192 kHz | 74 dB under | 125 dB under |
| `Svf`, a 100 Hz corner at 192 kHz | 111 dB under the sound | 147 dB under or better, in doubles |
| `Tube`, a triode, a note 66 dB down | hiss 90 dB under the note, 155 dB under full level whatever the note | 150 dB under the note or better at every level, the curve read in doubles |
| Ironside's choke, a 30 Hz corner at 768 kHz | 117 dB under | 149 dB under, in doubles |
| `Bands`, the sum against the filter | 114 dB under | 164 dB under, its transforms in doubles (`docs/multiband.md`) |
| `SideCut`, the guard for bass on the sides | | in doubles since it was written |
| the oversampler's filters, each sum | 144 dB under | left in singles |
| mid and side apart and together again | 140 dB under | left in singles |

So the rule is not "doubles when rendering" but: **whatever is kept between samples and whatever a quiet sound is added to is in doubles, always, playing or rendering.** One number worked in doubles costs what it costs in singles: the valve, the core and the filter cost the same after as before to the second figure (`docs/performance.md`). What is summed many at once, eight abreast, stays in singles where it was measured to be fine, since there doubles would halve what is done at a time.

The hiss is measured by one tool: a 30 Hz note at a high rate, and whatever a gentle curve adds to it, is smooth, so each sample is the mean of its two neighbours to 150 dB. What is left after taking each from that mean is rounding (`kit_dsp::hiss` in the kit's tests, `kit_test::checks::hiss_under_a_low_note` for a whole plugin, printed by `DAP_MEASURE=1 cargo test --release -p NAME how_far_under -- --ignored --nocapture`). It reads high with nothing wrong for an effect that adds a bright sound of its own, as Shiver's ringing wire does, so it is a measure and not a check on every plugin. Rounding that is as slow as the sound it is under does not show this way, and for the filter and the choke the measure is the same sums done with nothing rounded.

Not done, and why:

- **What a plugin changes is worked in singles, even for a host in doubles.** See "A host in doubles" below: what the plugin leaves alone comes back to the bit, and what it changes is as fine as a single. Working that part in doubles too means every plugin's `process` and every kit block written for both, and the oversampler's sums done four abreast and not eight. Nothing measured asks for it.
- **A plugin's own memory is not held to this by the suite.** The kit's blocks are, each by its own test. A plugin that writes a filter of its own is trusted to keep it in a double, and `docs/daily-run.md` says so.

### Aftersound's strings

Reckoned at 117 dB under their own ring before they were measured. Measured, by striking a string and striking it a third as hard and taking three of the one from the other, they were 129 to 135 dB under: on the line, and better than reckoned. They are in doubles now, with the filter that takes out what stands still, and by the same measure read in doubles they are off by less than 250 dB, which is to say not at all. It costs what it did: 0.14% of a core.

### A host in doubles

A host that works in doubles (Cubase since 9.5, among others) asks a plugin whether it takes them, and one that says no is handed singles: the host rounds its sound to a single on the way in, even for a plugin that is switched off. The kit now says yes, in VST3 (`kSample64`) and in CLAP (every port takes 64 bits), and does this with them (`Runner::run_fine`):

- The plugin is run as ever, in singles, on the sound rounded to a single.
- What it did to the sound, what it gave less what it was given as late as it is late, is added to the sound in doubles.

So whatever a plugin leaves alone comes back **to the bit**: bypassed, or with its Mix at nought, or the half of the sound it does not touch at a moment it is not touching it. A plugin in a chain that is doing nothing no longer costs the chain its last bits. And whatever it changes is as fine as it is in singles, off by no more than a single rounds, because the change is all that passed through a single. Tests hold both, in the runner and through each format as a host would ask.

It is not a path in doubles from end to end, and the register says so (`doubles`, under).

## Where it is under

- **The least delay is 5 samples and not none**, Off included, since the delay is the same at every rate and Auto may choose any. And the highest rate is 16 times, where two leaders go to 32.
- **A sudden brightening is caught a moment late.** Auto takes up a rate at once, but the new rate's filters take about two milliseconds to fill and cross in, and until then the old rate is heard. A render at Best is not affected. Next: look ahead by that much.
- **The top of the band at 44.1 kHz.** The filters leave everything up to 0.417 of the sample rate alone: 20 kHz at 48 kHz, 18.4 kHz at 44.1 kHz. Above that what the bend adds starts to fall, and what folds lands there too, out of hearing. The sound itself no longer meets the filters at all: only what the bend adds does (`docs/mid-side.md`), so its own level holds to the top.
- **A hard grid, lifted and driven at the very top of the band** still leaves 80 dB down at 16 times, not 100: the curve has a join in it there that no rate here cures.
- **A rate picked from the settings alone does not know of steel.** Wound Bells picks its rate so, and takes its coils for smooth ones. It was to be told they are steel, and measured first: over 2,000 hard notes at random settings, what folds at the rate it picks was up to 93 dB down where the lag was the cause, and with the lag worked between the samples it is 100 or better everywhere the lag is the cause. A struck coil on steel loses its swing to the lag within a few turns and is then inside its play, where it makes no corner. So nothing is asked for that would not be heard, and its rate and cost are what they were.
- **A render at Best is not sample for sample what was heard.** It is the same sound with less folded into it, and the editor's row says "Best". As playing is there for whoever wants the two alike.
- **Only Undertow uses it so far**: it is the one plugin with a valve. The transformer can be run through it and has a test, and no plugin has one yet.
- A host re-reads the lateness when it starts a render: Cubase 16 does, seen on 29 December 2026 in what it asked of seven plugins (39 samples playing, 65 rendering, asked again each time it goes from one to the other). No other host has been looked at.
