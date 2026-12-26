# Kit Limiter

The kit's three ridden bands, alone: a mix brought up a band at a time, with how far that moves its balance shown and given back, and a plain ceiling to catch what is left. Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::BandRide` into `kit_dsp::Ceiling` and nothing of its own.
- `ui/main.js`, `ui/style.css`: the editor: the three bands, on the kit's `limit.js`.
- `tests/sound.rs`: what this plugin itself promises, the first of which is that it is the kit's bands and the kit's ceiling in a row to the last bit.
- `examples/demo.rs`: renders WAV demos to listen to; `examples/scenes.rs` writes the scenes.
- `tests/suite.rs`: the checks every plugin is held to.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `NOVELTY.md`: why this one is not new, and says so.
