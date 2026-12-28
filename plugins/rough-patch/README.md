# Rough Patch

A valve that grits up where the notes rub. It hears how rough the sound is, as an ear finds two notes rough: how many of its partials sit close enough to beat fast against each other, and how strongly. The rougher it is, the harder the valve is pushed, from Smooth to Rough, so a cluster or a sour chord bites and a fifth or a lone note stays clean; turned round, the sweet chords bloom instead. Loudness plays no part, and the level the push adds is given back, so a rough chord comes out grittier and not louder. Another track's harmony can do the steering, through the sidechain.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and the sound: the push the reading gives, and the valve.
- The ear (the partials found a frame at a time, and how rough they are together) is the kit's, `kit_dsp::Ear`, which Sore Spot reads by band.
- `src/side.rs`: the partials sent to the page.
- `ui/main.js`, `ui/rub.js`, `ui/style.css`: the editor, built round the partials and the arches over those that rub.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
