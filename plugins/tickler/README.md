# Tickler

A valve tuned to one note that chokes itself and builds again a few
times a second, with the track fed into its tank: the more the track
plays the note, the sooner each pulse comes, and played loud enough
it holds into a steady tone. A superregenerative receiver, tuned to
a note of a mix.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is
  `kit_dsp::ValveLoop` (Quench's oscillator) through the kit's
  oversampler, with the track let into its tank.
- `ui/main.js`, `ui/style.css`: the editor: the track's spectrum with
  the tank's tuning, and the pulses lately beside the track at its
  pitch.
- `ui/tickler.js`, `ui/test.js`: what the page works out to draw it,
  held to the sound's own sums.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.

A tickler is the coil that feeds a regenerative receiver's valve
back into its own tank.
