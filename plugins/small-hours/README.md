# Small Hours

A loudness contour that steps back by itself: a lift of the bass and
of the top, made by coils on one core, each taken off a second
winding. The louder the sound, the fuller the core and the less of
each lift there is. Nothing measures the level.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::Coils`
  with both bands tapped, in the kit's oversampler.
- `ui/main.js`, `ui/style.css`: the editor: the contour as set, as
  the core has it now, the least it can be, and the core as a bar.
- `ui/hours.js`, `ui/test.js`: what the page works out to draw, held
  to the sound's own sums.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.

Its editor was agreed on the design canvas before it was built
(`design/canvas/small-hours`).
