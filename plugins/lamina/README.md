# Lamina

A transformer whose iron sings. Iron stretches a little as it is
magnetised, whichever way, and shrinks back as the flux falls away:
magnetostriction, why a mains transformer hums at twice the mains.
Here the music plays it: the bass, once it fills the core, makes the
iron sing at twice its pitch, the stack of plates rings at a pitch of
its own, and loose plates rattle on the hardest swings. A hi-hat as
loud makes nothing.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  the sound.
- `ui/main.js`, `ui/iron.js`, `ui/style.css`: the editor, built round
  the iron's butterfly and its stack of plates.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
