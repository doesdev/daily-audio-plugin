# Out Wide

A widener that opens only for what your part does not usually do: it learns how loud each place in the bar usually is, and where a moment goes past that, a fill where there is usually nothing or a hit harder than that beat usually is, it opens that moment out across the speakers and closes back. The groove as it always goes stays in the middle, and in mono the sound is as it came in.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters), the sound, and the sums the page does too. What is usual at each place in the bar is the kit's (`kit_dsp::Habit`, `kit::round`), and so is how the sides are made from the middle (`kit_dsp::Widen`).
- `src/side.rs`: the plugin's side off the audio thread, which has the picture for the page.
- `ui/main.js`, `ui/wide.js`, `ui/style.css`: the editor, built round the bar seen from above, each moment as wide as it was put.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/scenes.rs`: writes the scenes, with the picture as the plugin sent it.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
