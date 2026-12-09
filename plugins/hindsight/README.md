# Hindsight

On the master, after whatever squeezes the mix, with buses sent to
its two side inputs as they left their channels. It finds each bus in
the finished mix as it sits there, so it has both ends of the chain:
the bus as it was sent and the bus as it was found. It shows what the
chain did to each, moment by moment, and gives some of it back.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound: the kit's split with fitted
  keys (`kit_dsp::TransientSplit::next_fitted`), what the chain takes
  read from each bus's own quick gain, and Back, Edge, Level and Hear.
  From 96 kHz up it works at half the rate (`kit_dsp::Halved`); at
  88.2 kHz, whole.
- `ui/main.js`, `ui/style.css`: the editor: a lane for each bus, as
  sent and as it goes out, over the last four seconds.
- `ui/seen.js`, `ui/test.js`: what the page works out from the
  meters, held to the sound by the same numbers.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/scenes.rs`: writes `docs/scenes.json` from what the
  plugin's own meters read, playing the demos' sounds.
- `examples/sounds/`: the made mix and buses both play.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.
