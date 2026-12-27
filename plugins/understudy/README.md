# Understudy

Understudy plays the hit your part left out: it learns how loud each place in the bar usually is, keeps the last time round as it was played, and where a moment falls well under what is usual there, plays in its place what was there the time before, the snare the drummer skipped or the bass note that did not speak. Everything played as usual passes as it was, and a part that has changed for good is let go.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and the plugin round the sound. What is usual at each place in the bar is the kit's (`kit_dsp::Habit`, `kit::round`).
- `src/take.rs`: the last time round as it was played, kept a sample a place, and the sum the page does too: how much of the stand-in plays.
- `src/side.rs`: the plugin's side off the audio thread, which has the picture for the page.
- `ui/main.js`, `ui/script.js`, `ui/style.css`: the editor, built round the bar as it usually goes, the part this time over it, and where a hit left out was stood in for.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/scenes.rs`: writes the scenes, with the picture as the plugin sent it.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
