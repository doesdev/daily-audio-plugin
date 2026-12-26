# Kit Sides

The kit's middle and sides, alone: hear either half, weigh one against the other, keep the bass off the sides. The last step of every Daily Audio Plugin that works on the two apart, with nothing in front of it. Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::MidSide` and nothing of its own.
- `ui/main.js`, `ui/style.css`: the editor: a bar for each half, soft as it came in and solid as it goes out, over four seconds of both.
- `ui/halves.js`, `ui/test.js`: what the picture says of each half, and its tests.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: why this one is not new, and says so.
