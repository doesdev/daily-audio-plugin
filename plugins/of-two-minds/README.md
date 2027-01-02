# Of Two Minds

An echo with two crowds of repeats, one on the left and one on the right, that can come to opposite minds about the same beat. Each voice answers your sound once a beat and moves towards the others, pulled hard by its own crowd and faintly by the other, hearing them all a little late: so one side can close into a single clean repeat while the other stays out of step, swelling towards agreeing and falling apart, with nothing to tell the two sides apart but where they began.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and the sound: each voice a tap of the kit's echo.
- `src/minds.rs`: the rule: where in the beat each voice claps, a step a beat.
- `ui/main.js`, `ui/minds.js`, `ui/style.css`: the editor, built round a dial for each crowd and where they are going.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the plugin's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
