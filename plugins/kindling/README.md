# Kindling

An instrument whose every key switches on the heater of its own
valve, and whose notes are what the valve does as it warms and
cools. A cold key answers with the ping of its tank, then its note
builds out of the valve's hiss, thin and flattened while the cathode
is starved and round once it is warm; let go, it lasts as long as the
heat, thinning to a buzz. Each key keeps its own heat, so a key played
again soon speaks at once, and every heater hangs on one supply, so a
chord sags it and warms slower than a single note.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound: each key's heat, its
  cathode's emission, the valve oscillator it starves
  (`kit_dsp::ValveLoop`) and the supply the heaters share, all
  through the kit's oversampler.
- `ui/main.js`, `ui/style.css`: the editor: every key's heat over the
  last few seconds against the line its heater brings it to and the
  line its valve holds a note up over.
- `ui/heat.js`, `ui/test.js`: how the page reads the meters, held to
  how the sound writes them.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from (`examples/scenes.rs` writes
  the scenes).
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.
