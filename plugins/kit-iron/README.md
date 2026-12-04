# Kit Iron

The kit's transformer, alone: the transformer every Daily Audio
Plugin with one in it is built on, with nothing before it and nothing
after. Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::Transformer`
  through `kit_dsp::Oversampled` and nothing of its own.
- `ui/main.js`, `ui/style.css`: the editor: the core's curve with
  the sound on it.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises, the first of
  which is that it is the kit's transformer sample for sample.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: why this one is not new, and says so.
