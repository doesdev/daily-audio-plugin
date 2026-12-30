# Slide Rule

A passive equaliser of the fifties, worked by two slides, with every move made twice: once in the sound's way and once, turned inside out, in the way to ground. Push it until it sounds right: the sums are done.

![The editor](docs/images/editor.png)

The circuit is a real unit's, a bridged T, and is solved whole rather than as a row of filters. Its parts come from a drawing made by hand of one that was being mended, with its coils measured. **Two of its capacitors have no value there** and are worked back from what they answer. **What the coils are wound on is a reading, not a fact:** each has about 186 ohms a henry, which is what fine wire filling a dust ring of eight tenths of an inch comes to.

What would make it truer, in the order it matters:

- One coil's core, looked at, and its harmonics at two levels.
- The two capacitors, read off a unit.
- Any measured curve, to hold the whole of it against.

The files:

- `src/values.rs`: the parts, how the slides wire them, and the three cores.
- `src/lib.rs`: the settings, and the sound through the kit's oversampler. The circuit is `kit_dsp::Circuit` and the metals `kit_dsp::Metal`.
- `ui/main.js`, `ui/style.css`: the editor: the two slides, every curve they can make, and the loops.
- `ui/wires.js`, `ui/test.js`: the circuit's and the cores' sums for the picture, held to the sound's own figures.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is under.
