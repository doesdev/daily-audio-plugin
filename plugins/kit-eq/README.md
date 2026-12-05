# Kit EQ

The kit's equaliser, alone: the bands every Daily Audio Plugin that
shapes tone is built on, with nothing before them and nothing after.
Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::Eq` and
  nothing of its own but a ceiling on the output.
- `ui/main.js`, `ui/style.css`: the editor, which is the kit's
  `equaliser` and its presets.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises, the first of
  which is that it is the kit's equaliser sample for sample.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: why this one is not new, and says so.
- `benchmark.json`: where it stands against the best equalisers.
