# Rounds

An echo that rings the changes on what you play, as a tower of bells does. Its loop is a row of four to eight places in time with the song, and every time the sound goes round the places swap in neighbouring pairs by the next change of Plain hunt or Plain bob. So each repeat is the one before it rung one change further, nothing moves more than a place at a time, and after a whole course the phrase comes back round to the order it was played in. Freeze stops anything new going in and rings what is there for ever.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters).
- `src/ring.rs`: the methods: which places swap at each change.
- `src/echo.rs`: the sound: the loop, read a row ago from where each place's sound was.
- `ui/main.js`, `ui/ring.js`, `ui/style.css`: the editor, built round the course drawn on its side.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own rows, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
