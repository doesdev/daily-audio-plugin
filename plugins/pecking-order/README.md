# Pecking Order

An echo that lines your notes up before it answers. It keeps the last
few notes you played as they sounded, measures each one, and plays
them back in order: lowest to highest, dullest to brightest, softest
to loudest or shortest to longest, in the rhythm you played them in
and fanned from left to right. A tune comes back as a climb, a beat as
its kicks, then its snares, then its hats, and a sidechain's hits can
cut up a sound that has no notes of its own.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters).
- `src/phrase.rs`: the sound: hearing where each note starts, keeping
  it, measuring it, and calling the notes back in line.
- `ui/main.js`, `ui/order.js`, `ui/style.css`: the editor, built round
  the phrase as played, the phrase as answered and the threads between.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/scenes.rs`: writes the scenes, with the meters as the
  plugin read them.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
