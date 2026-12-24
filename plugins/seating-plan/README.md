# Seating Plan

Every note of a chord given a seat of its own across the stereo field. Seating Plan finds the notes in the sound as it plays, each with the overtones that belong to it, and puts each one whole at its own place from left to right: lowest to highest, highest to lowest, or the lowest in the middle with the rest opening out either side. A single note stays in the middle, a chord fans out, and when the harmony changes the notes walk to their new seats. In mono it is the sound as it came in.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and what is done with the sound once its notes are seated.
- `src/seats.rs`: the idea itself: the notes, their overtones, and where each sits.
- `ui/main.js`, `ui/plan.js`, `ui/style.css`: the editor, built round the field with each note standing in its seat.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
