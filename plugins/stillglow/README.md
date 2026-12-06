# Stillglow

A valve that blooms while the note holds still. It listens to the
pitch of what is played or sung: while one note holds, the valve is
pushed from Moving toward Held and leans off the middle of its curve,
so the held note turns over from odd harmonics to the even bloom of a
valve run lopsided, and the moment the pitch moves it goes back. The
push is given back after the valve, so a held note grows richer, not
louder: runs stay clear and long notes glow, from one take.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  the sound.
- `ui/main.js`, `ui/glow.js`, `ui/style.css`: the editor, built round
  the ladder of harmonics the valve gives a note, at Moving, at Held
  and now.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
