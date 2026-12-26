# Force of Habit

A compressor with no threshold: it learns how loud your part usually is at each place in the bar and holds every moment to its own place. Accents stay accents and ghost notes stay ghosts, and only the hits that stray from the pattern are brought back to it, or, turned the other way, pushed further out. A fill is left alone, and what it has learned can be kept with the project.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and the plugin round the sound.
- What is usual at each place in the bar, and the gain that follows, is the kit's: `kit_dsp::Habit`, with `kit::round` for where in the bar it is.
- `src/side.rs`: the plugin's side off the audio thread: the picture sent to the page, and what is kept with the project.
- `ui/main.js`, `ui/round.js`, `ui/style.css`: the editor, built round the bar as it usually goes and as it went this time.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/scenes.rs`: writes the scenes, with the picture as the plugin sent it.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
