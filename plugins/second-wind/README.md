# Second Wind

A sound's hit, played again each time its own ring has fallen as far
as Depth: a ring that dies fast brings its hit back soon, one that
hangs on brings it back late, and one that does not fall never brings
it back. The pace is the sound's own decay, not a tempo or a clock.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is the kit's transient
  split (`kit_dsp::TransientSplit`), each strike kept, and the ring
  after it followed down.
- `ui/main.js`, `ui/style.css`: the editor: the ring over the last
  four seconds, the line it is falling toward, and the hits heard and
  played again.
- `ui/wind.js`, `ui/test.js`: what the page works out to draw it,
  held to the sound's own rule by the same numbers.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/scenes.rs`: writes `docs/scenes.json` from what the
  plugin's own meters read, playing the demos' sounds.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.
