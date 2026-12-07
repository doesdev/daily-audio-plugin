# Ballast

Three bands of an equaliser on one coil's core, and a key that fills
it: for as long as the key sounds, every band that is on moves up
and widens, and comes back when it stops. The key is never heard.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::Coils`
  with the key through `kit_dsp::Winding`, in the kit's oversampler.
- `ui/main.js`, `ui/style.css`: the editor: the bands as set and as
  the core has them, the key lately, and the core as one bar.
- `ui/ballast.js`, `ui/test.js`: what the page works out to draw,
  held to the sound's own sums.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.

Its editor was agreed on the design canvas before it was built
(`design/canvas/ballast`). A ballast is a coil put in a circuit to
hold it steady.
