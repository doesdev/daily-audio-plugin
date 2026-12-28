# Sore Spot

A valve on each of three bands, each pushed by how roughly the notes rub inside its own band. It hears the sound's partials and how close each pair lies, as an ear finds two close notes rough, and counts each pair in the band where the rub is: a bass a whole tone off its root grits up the low band alone, a sour pair of voices drives only the middle, and a lone high line over them stays clean. How loud a band is plays no part, so a quiet clash under a loud clean part is still driven, and the level each push adds is given back, so a band that rubs comes out grittier and not louder. Turned round, each band blooms where its notes agree. Another track's harmony can do the hearing, through the sidechain.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and the sound: the split, each band's push and its valves. The ear that reads each band is the kit's (`kit_dsp::Ear`).
- `src/side.rs`: the partials sent to the page.
- `ui/main.js`, `ui/spot.js`, `ui/style.css`: the editor, built round the bands, the partials in them and the bows over those that rub.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
