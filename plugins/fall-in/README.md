# Fall In

An instrument whose struck notes tune themselves as they ring. Each key strikes a body whose overtones lie between the harmonics, a bar, a bowl, a drumhead or a stiff wire, and from the strike on each overtone is pulled towards the harmonic of the note nearest it, harder and harder: the near ones are caught first, the far ones later, and one too far off for the pull never lands and goes on beating. A note begins as a clang and falls into a tone, one overtone at a time, the clang on the sides and the tone in the middle. What is struck can be a sound of your own.

![The editor](docs/images/editor.png)

- `src/law.rs`: the bodies, the overtones taken from a sound, and the rule each overtone is pulled by: where it is heard under a pull, and when it is caught.
- `src/voice.rs`: one key, its overtones each two turning phasors, the harmonic and how far behind it the overtone is.
- `src/lib.rs`: the spec, the voices, and the middle and sides.
- `ui/main.js`, `ui/style.css`: the editor: a lane for each overtone, its path onto its harmonic, and where it is now.
- `ui/ladder.js`, `ui/test.js`: what the page works out to draw the paths, held to the sound's own numbers.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `tests/cost.rs`: what a sound brought in costs to play.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from (`examples/scenes.rs` writes the scenes).
- `examples/demo.rs`: renders WAV demos to listen to, most with the same notes first rung with no pull.
- `NOVELTY.md`: what is new here, what is nearest, and where it is under.
