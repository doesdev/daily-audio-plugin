# Kit Ceiling

The kit's ceiling, alone: a level nothing goes past, between the samples either, held by a gain or by the least change that holds it. Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::Held` and nothing of its own.
- `ui/main.js`, `ui/style.css`: the editor: the peaks about the ceiling, on the kit's `limit.js`.
- `tests/sound.rs`: what this plugin itself promises, the first of which is that it is the kit's ceiling to the last bit, each way it is held.
- `examples/demo.rs`: renders WAV demos to listen to; `examples/scenes.rs` writes the scenes.
- `tests/suite.rs`: the checks every plugin is held to.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `NOVELTY.md`: why this one is not new, and says so.
