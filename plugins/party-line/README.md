# Party Line

The input module of a large console of about 1970: a gain stage with a pad and a mic transformer, then three bands, each one coil and four capacitors, that all meet at one point. On such a line everyone hears everyone.

![The editor](docs/images/editor.png)

**Held.** It is built and checked, and it does not ship until the unit it is modelled on has been measured: `release = false` in `Cargo.toml` keeps it from a release. Every number it stands on is in one table, `src/values.rs`, with where each came from: read off a part, taken from the drawing, told, worked back, or guessed. None is measured yet. When the readings are in, they go in that table, and in `ui/strip.js` beside it (a test holds the two together), and the word beside each becomes Measured.

What the readings decide, in the order it matters:

- How the gain pots are wired and what they are. It sets how broad a band is when it is turned only a little: at 6 dB the middle band could be anything from one octave wide to two and a fifth.
- Each coil's inductance and its resistance. The inductances here are worked back from the pitches, and the resistances are taken as nothing.
- How loud the coils begin to fill, what the transformer does, and where the amplifiers run out. All of these are guesses.
- Which pitches it is to offer: those the parts come to, as now, or the ones lettered on the panel, which are not quite the same.

The files:

- `src/values.rs`: the numbers, and where each is from.
- `src/strip.rs`: the way through, once: transformer, amplifier, bands, amplifier. The bands are `kit_dsp::Arms`.
- `src/lib.rs`: the settings, and the sound through the kit's oversampler.
- `ui/main.js`, `ui/style.css`: the editor: what the bands come to over the module on one wire.
- `ui/strip.js`, `ui/test.js`: the circuit's sums for the picture, held to the sound's own figures.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is under.
