# Lodestone

A transformer whose core remembers the last hit. Each hit
magnetises the core the way it swung, and what follows plays through
a core that leans that way, with even harmonics turned over when it
leans the other. The sound that follows wipes the memory as it plays,
the louder the faster, and silence keeps it, so a hard hit colours
the next quiet note even across a rest.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  the sound.
- `ui/main.js`, `ui/core.js`, `ui/style.css`: the editor, built round
  the leaning core and its memory over time.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
