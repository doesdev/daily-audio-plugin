# A sound brought into an instrument

A spike, 27 December 2026. Nothing here ships, and `npm run check` does not build it.

**Asked:** our instruments mostly do one thing each. Could a sound a person brings in widen what one can be, with Drip Feed as the case tried?

**Found:** yes, and cheaply. Bringing in a sound moves Drip Feed's tone further than its settings do, about as far as changing to another of our instruments, and the drips still fall when they always did.

## What was tried

The faucet decides when a drop falls and how big it is. That is the plugin's own code here, untouched. What a drop is heard as was one sine, struck once: a resonator of one mode with an impulse put in. Either half can come from a sound.

| Way | What a drop is | Verdict |
| --- | --- | --- |
| **Rung** | The sound's own modes (pitch, level and ring of each), struck once, with the sound's hit in place of the splash | Take it. Still plainly a drip, always on the key |
| **Slices** | A piece of the sound at the key's pitch, further into it the bigger the drop | Take it. The furthest from today, and Unrest now also chooses which pieces are heard |
| **Struck** | A piece of the sound striking the modes | Leave it. The bubble has one mode, so whatever strikes it, a sine comes out |
| The sound's level driving the flow | Its rhythm and not its tone | Not tried |
| Convolving or vocoding afterwards | An effect after the instrument | Not tried |

## What was measured

How far apart two tones are is the difference between their spectra in 32 bands, down to 40 dB under the loudest. The keys and the settings are the same throughout. It says how different two sounds are, not whether either is good.

| | Apart on average |
| --- | --- |
| Drip Feed's eight presets | 3.9 dB |
| Our nine instruments, as they open | 9.6 dB |
| Drip Feed, 64 settings at random | 11.5 dB |
| **Drip Feed, nine sounds rung, settings not touched** | **11.5 dB** |
| **Drip Feed, nine sounds in slices, settings not touched** | **14.7 dB** |
| Drip Feed, 64 settings at random, each with a sound | 13.9 dB |
| Its bubble struck by each of the nine | 5.8 dB |

- **It is the same instrument.** With no sound in it, it is the plugin as it ships to 80 dB under (`tests/same.rs`, with Rise and Splash at nought). With any sound, every drop falls on the same sample and is the same size.
- **Rung keeps something of the sound, not all of it.** Five of the nine are nearer to their own sound on the same keys than to any other. The other four are nearer to a different one: the snare to the snare by mouth, but the sung note to the ding.
- **Slices need a sound with a note in it.** A snare in slices has no pitch, so the keys only change its speed. Rung, it has one, though a loose one.
- **Eight to twelve modes are enough** for most: within 3.5 dB of all of them at 8 and within 2.2 at 12.
- **Cost.** At the very worst (16 keys, 64 drops ringing at once) the plugin takes 3.4% of a core and 12 modes take 6.8%, against a budget of 10%. Timings moved by half again between runs, with other work on the machine. The voice here is not tuned for speed.
- **Finding the modes** takes from 25 ms to 2 s, once, off the audio thread.

## Fall In, as a second case

Its own voice was given the pitches of a sound's modes for its body. That was **no** wider than its four bodies: 9.4 dB apart against 10.9. It took only the pitches; the levels still came from Bright and the rings from Decay. A body has to bring all three. That is a change to the voice and was not tried. It has been since, in Fall In 0.5.0: with all three, the six sounds that come with it are 15.8 dB apart where the four bodies are 11.1, measured the same way at Pull 0 (15.5 and 10.7 at the default).

## Where it would go in the rest

Only Drip Feed and Fall In were tried. The others are from reading their code.

| Instrument | What a sound could be | Fit |
| --- | --- | --- |
| Drip Feed | What a drop rings as, or plays | Tried: good |
| Fall In | The body, with levels and rings, pulled into tune as it rings | Good: a recorded bell or drum that tunes itself |
| Well Timed, Roshambo | How loud each harmonic is, in place of Tone's slope | Good, and next to free. The harmonics stay where they are, which both depend on |
| Aftersound | The hammer: the sound put into the strings in place of its one-cycle blow | Likely good. A string has many modes, so what strikes it is heard, as it was not in a bubble |
| Wound Bells | The body, but only three modes to a key | Fair. Its coils are too dear for more. Built since with one coil a key and the rest riding on it, which is neither (`docs/performance.md`) |
| Inrush | The ring of its plates | Fair. Built since, but not so: rung by the hum the sounds were 1 to 3 dB apart, since a hum rings only what it stands on. The jump of a core switched on strikes the sound instead (`docs/performance.md`) |
| Quench, Kindling | What the oscillator builds out of, in place of hiss | Poor for tone: a tuned tank has one mode, like the bubble |

## What it would take

The kit has most of it: parts kept with a project (`Keep`), what `process` reads built off the audio thread (`Plugin::build`), parts carried in a preset (`CARRIES`), and a page that sends a file's bytes to its side (Kit Send's pictures).

What is missing, and would be the kit's so that every instrument has it alike:

1. **Taking a sound in**: a file dropped on the editor or chosen, read by the page, trimmed. Whether a drop from Explorer or a host reaches our page in WebView2 has not been checked.
2. **Finding its body**: `src/cast.rs`, cleaned up. It finds a glass's six modes to a third of a hertz. It explains only about half of a sung note or a kick by mouth, since a voice wanders and a kick falls in pitch.
3. **Keeping it**: a second and a half at 48 kHz and 16 bits is 144 kB in each project and preset. The modes and the hit alone are about 10 kB, but slices need the sound.
4. **Sounds of our own to open with**, so that it is not empty until a person finds one. These need to be ours or free to give away.

By the repo's own rule, once the kit has it every plugin takes it or says why not, and it needs its entry in `kit/benchmarks.json`.

## Who else does it

From a quick search and not from trying them. Kaivo plays grains of a sample into modelled strings and chimes, for samples of up to eight seconds. Innexus takes files dropped on it and up to 96 partials, with a modal or waveguide resonator. Materia turns a sample into up to 96 partials that can be edited. In all three the sample is the start of the sound. None was found whose own rhythm or behaviour plays it, which is what ours would be, but the search was not a thorough one.

- https://musicradar.com/reviews/tech/madrona-labs-kaivo-603635
- https://rolandzwaga.github.io/krate-audio/innexus/manual.html
- https://synthanatomy.com/2026/10/audiothing-materia-resynthesizes-any-sample-into-an-additive-synth-patch.html

## Not verified

- **Nobody has listened to any of it.** `target/listen.html` is for that.
- Moving a setting while it plays, other rates than 48 kHz, and loudness between sounds: rung, they run from 1.4 dB under the plugin to 2.3 over, and slices from 1.6 to 7.8 under.
- Anything in a real host or a real editor.

## Running it

```sh
cd spikes/seed
cargo test --release       # what must hold
sh run.sh                  # every figure but the cost, and the sounds
target/release/cost        # the cost, with nothing beside it
node listen.js             # target/listen.html, to hear them
```

Four of the sounds are made by the code. The other five are recordings on the owner's machine (`DATA`), some of which may not be passed on, so neither they nor what was made of them is in the repo. Without them the first four still run, and the figures differ.
