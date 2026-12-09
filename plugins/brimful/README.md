# Brimful

A limiter for a loud mix. Three bands, cut where Kraftur cuts them on
the owner's masters, each ridden towards a mark of its own, into a
ceiling that holds by true peak. It shows how far riding the bands
moves the balance of the mix, band by band, and **Hold** gives as much
of it back as you want.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, on `kit_dsp::BandRide` and
  `kit_dsp::Ceiling` (`docs/limiter.md` in the repository is how they
  came to be).
- `ui/main.js`, `ui/style.css`: the editor.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what Brimful itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos of a made mix to listen to;
  `examples/scenes.rs` writes the scenes.
- `NOVELTY.md`: what is new about it, and the nearest things found.
