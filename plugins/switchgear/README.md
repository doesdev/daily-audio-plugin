# Switchgear

Every hit of the track's own switches a transformer core on: each
strike is weighed against how loud the sound is as it lands, leans
the core by its strength, and relaxes away over the Settle you set.
Hits that come before the last has relaxed stack, so a fill leans the
core further than one hit, and while the core leans, the sound going
through it is bent round the lean: even harmonics, and some of the
bass given up, swelling after each hit and settling away. With the
sidechain on, another track's hits lean this core.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  the sound.
- `ui/main.js`, `ui/core.js`, `ui/style.css`: the editor, built round
  the picture of the core's lean over time.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.