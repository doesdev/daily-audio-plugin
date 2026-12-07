# Bifilar

An equaliser with one band on the middle of the sound and one on its
sides, the two coils wound on one core: each half, when it is loud in
its band, moves the other's band up and widens it.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound: two of `kit_dsp::Inductor`,
  each told the other's flux, in the kit's oversampler.
- `ui/main.js`, `ui/style.css`: the editor: the two bands as set and
  as the core has them, and the core as one bar in two parts.
- `ui/bifilar.js`, `ui/test.js`: what the page works out to draw,
  held to the sound's own sums.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.

Its editor was agreed on the design canvas before it was built
(`design/canvas/bifilar`). A bifilar coil is two wires wound together
on one core.
