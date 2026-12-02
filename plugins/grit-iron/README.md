# Grit Iron

A transformer whose core crackles. The walls between the core's
magnetic domains stick on flaws in the iron and break free in small
avalanches as the flux moves, each a click: Barkhausen noise, turned
up. The clicks follow the core's flux, so the bass makes them, inside
each swing of it once the flux has come back past Pinning, and a
hi-hat as loud hardly does.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  the sound.
- `ui/main.js`, `ui/loop.js`, `ui/style.css`: the editor, built round
  the core's loop walked as a staircase.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
