# Shiver

A valve whose grid is shaken by its own loudspeaker. The sound going
out shakes the fine grid wire inside the valve, which rings at a few
kilohertz and moves the valve's gain as it does: every hit leaves the
notes after it shimmering until the wire rings down, the wire's own
ring is heard as a small bell, and past a point the loop holds the
ring up and the valve howls. Microphony, the fault, played on purpose.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  the sound.
- `ui/main.js`, `ui/grid.js`, `ui/style.css`: the editor, built round
  the grid wire and its ring.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
