# Stillroom

A reverb whose room grows while the note holds still. It listens to
the pitch of what is played or sung: while one note holds, the room
grows from a short Moving decay toward a long Held one, and the
moment the pitch moves it shortens again. A held note blooms into a
hall and a run stays clear in a small room, from one take.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  the sound.
- `ui/main.js`, `ui/still.js`, `ui/style.css`: the editor, built round
  the note's path with the room it was given standing behind it.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
