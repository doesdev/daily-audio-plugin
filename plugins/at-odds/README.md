# At Odds

The partials of a sound that rub against each other put on opposite sides of the stereo field. At Odds finds the single pitches a sound is made of as it plays, weighs every pair of them by how roughly the two beat as an ear hears it, and takes each partial that rubs out from the middle on the side away from what it rubs with, so a cluster's notes go left, right, left, right and the beating is split between two ears. A lone note, a fifth or an octave stays where it was, and in mono it is the sound as it came in.

![The editor](docs/images/heard.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and what is done with the sound once its partials are placed.
- `src/odds.rs`: the idea itself: the partials, how each pair rubs, and which side each goes to.
- `ui/main.js`, `ui/odds.js`, `ui/style.css`: the editor, built round the field with each pair that rubs tied by a cord that shakes as the two beat.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
