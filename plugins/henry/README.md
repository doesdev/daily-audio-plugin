# Henry

A wah that nothing sweeps but the note: two peaks an octave apart,
made by coils on one core. A loud note fills the core and both peaks
go up; they come back as it dies. No pedal and no follower.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::Coils`
  through the kit's oversampler.
- `ui/main.js`, `ui/style.css`: the editor: the peaks at rest, now
  and just before, and the core as one bar.
- `ui/henry.js`, `ui/test.js`: what the page works out to draw the
  peaks, held to the sound's own sums.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.

Its editor was agreed on the design canvas before it was built. A
henry is the unit a coil is measured in.
