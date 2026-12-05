# Yoke

Three bands of an equaliser, each made by a coil, and all three wound
on one core: a loud low note fills it, and the bands above move up
and widen for as long as it sounds.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::Coils`
  through the kit's oversampler.
- `ui/main.js`, `ui/style.css`: the editor: the bands as set and as
  the core has them, and the core as one bar.
- `ui/yoke.js`, `ui/test.js`: what the page works out to draw a
  coil's band, held to the sound's own sums.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.

The crate is `yoke-eq` because a crate named `yoke` is already among
the workspace's dependencies; the plugin is Yoke everywhere a person
sees it.
