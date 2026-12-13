# Cleave

A note cut in two by its own harmonics. It reads the pitch as the
note plays and lays the sound beside itself half a period late: the
even harmonics go through a valve to one side, sounding an octave up
and glassy, and the odd harmonics with the note itself go through a
transformer to the other, hollow and thick with iron. Each side keeps
only its own kind of harmonic however hard it is pushed, and in mono
the two add up to the note again. A sidechain lets another track's
melody do the cutting.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  the sound.
- `ui/main.js`, `ui/cleave.js`, `ui/style.css`: the editor, built
  round the two combs tuned to the note and the harmonics standing on
  them.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
