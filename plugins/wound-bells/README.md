# Wound Bells

An instrument of struck coils with every key wound on one core: a
note struck hard rings sharp and settles onto its pitch as it dies,
and a loud note pulls every other note still ringing up with it, then
lets them back down together.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound: each key's partials are the
  kit's coils (`kit_dsp::Inductor`), struck by a mallet each makes
  itself and filling one core for each other, all through the kit's
  oversampler.
- `ui/main.js`, `ui/style.css`: the editor: every ringing note as a
  line at how far it stands off its key, and the core as one bar.
- `ui/wound.js`, `ui/test.js`: how the page reads the meters, held to
  how the sound writes them.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.
