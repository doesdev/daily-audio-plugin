# Elbow Room

A widener that gives the notes room where they rub: it hears how rough the harmony is, as an ear finds two close notes rough, and puts the sound wider the rougher it is, so a cluster, a minor second or two voices out of tune with each other open out across the speakers and a fifth, an octave or a lone note stay in the middle. Turned round, the sweet chords bloom wide and the sour ones close in. How loud it is plays no part, and in mono the sound is as it came in.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters), the sound, and the sums the page does too. How rough the sound is is the kit's (`kit_dsp::Ear`, Rough Patch's), and so is how the sides are made from the middle (`kit_dsp::Widen`).
- `src/side.rs`: the plugin's side off the audio thread, which has the partials for the page.
- `ui/main.js`, `ui/room.js`, `ui/style.css`: the editor, built round the stereo field seen from above, each moment as wide as the harmony put it.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
