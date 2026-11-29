# Cone Rider

The sides of a stereo sound ride a loudspeaker cone that the middle's
bass moves. As the cone comes out and goes back, what rides it comes
from a little nearer and then a little further away, so the wide part
of the sound bends in pitch in time with every swing of the bass. A
low note moves the cone far more than a high one, its suspension stops
it at the end of its travel, and the middle, and any mono sound, pass
untouched.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  the sound.
- `ui/main.js`, `ui/cone.js`, `ui/style.css`: the editor, built round
  the cone and how far each note moves it.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
