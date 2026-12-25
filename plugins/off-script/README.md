# Off Script

An echo that answers only what your part does not usually do: it learns how loud each place in the bar usually is and sends to its echo only what goes past that, a fill where there is usually nothing or a hit harder than that beat usually is. The groove as it always goes passes dry, however loud, and what strays comes back a note of the song later.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and the plugin round the sound. What is usual at each place in the bar is the kit's (`kit_dsp::Habit`, `kit::round`).
- `src/echo.rs`: the echo, and the sums the page does too: where an echo lands, how loud each repeat is, and how much of a moment is sent.
- `src/side.rs`: the plugin's side off the audio thread, which has the picture for the page.
- `ui/main.js`, `ui/script.js`, `ui/style.css`: the editor, built round the bar as it usually goes, what strayed from it and where its echoes land.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/scenes.rs`: writes the scenes, with the picture as the plugin sent it.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
