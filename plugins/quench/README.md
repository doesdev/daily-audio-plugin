# Quench

An instrument in which every note is a valve oscillator that can
quench itself. Its grid charges faster than its tank can follow, the
valve is driven past cutoff, the note dies, the charge leaks back and
the note builds again out of the valve's hiss: squegging, played. Each
note is two such oscillators, one a side, whose leaks can be set apart
and whose capacitors can be tied together.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  the sound: the tank, the valve, the grid's capacitor and its leak.
- `ui/main.js`, `ui/style.css`: the editor, built round the loop a
  note runs.
- `ui/foreseen.js`: that loop as the page works it out, and
  `ui/test.js`, which holds it to the sound's own numbers.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to, each a phrase
  held steady and then the same phrase quenching.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
