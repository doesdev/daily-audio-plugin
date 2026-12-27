# Inrush

An instrument whose every key switches a transformer on, and what is heard is the iron: the core's hum at the key's pitch, rung through a stack of plates. Switched on at the worst moment, the flux starts a whole swing off centre, so each note begins with a growl an octave under itself, buzzing where the core is full, and settles onto its hum as the flux drifts back; a key remembers how its last note was cut off, so the same key can start with a roar or with hardly any. A sound of your own can be bolted to the cores, and the jump of each as it is switched on strikes it.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound: each key's winding and core, the flux it is switched on at and how it drifts back, the core's stretch, and the stack of plates the cores are bolted to, all through the kit's oversampler.
- `src/own.rs`: a sound brought in: how hard a key strikes it, how long it rings, and how loud it is beside the hum.
- `ui/main.js`, `ui/style.css`: the editor: every note's flux over the last few seconds against the lines where the core is full, and the fullest core as one bar.
- `ui/flux.js`, `ui/test.js`: how the page reads the meters, held to how the sound writes them.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `tests/cost.rs`: what a sound brought in costs to play.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from (`examples/scenes.rs` writes the scenes).
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is under.
