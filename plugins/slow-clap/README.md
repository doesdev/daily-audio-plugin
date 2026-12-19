# Slow Clap

An echo that falls into step with itself. Every sound is answered by a
crowd of echoes that start scattered across the beat, each at a pace a
little its own. Like an audience, each hears the others and moves
towards them from one repeat to the next, so a loose clatter closes up
into one beat, or into two, three or four camps spaced round it. Pull
them the other way and one clean echo comes undone into a cloud.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters).
- `src/crowd.rs`: the rule: when each voice claps.
- `src/echo.rs`: the sound: what came in, read again at every clap.
- `ui/main.js`, `ui/crowd.js`, `ui/style.css`: the editor, built round
  the voices' threads drawing together.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
