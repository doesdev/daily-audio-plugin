# Brimful

A limiter for a loud mix. Three bands, each ridden towards a mark of its own, into a ceiling that holds by true peak. It shows how far riding the bands moves the balance of the mix, band by band, and **Hold** gives as much of it back as you want. A Mix, plain or by band, sits before the ceiling, which holds whatever the Mix makes. Under it, how loud the master is against a target, and last of all, if asked, dither to the file's word length.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, on `kit_dsp::BandRide`, `kit_dsp::Bands`, `kit_dsp::Held`, `kit_dsp::Loudness` and `kit_dsp::Dither` (`docs/limiter.md` in the repository is how they came to be). Kit Limiter, Kit Ceiling and Kit Dither are three of these on their own.
- `ui/main.js`, `ui/style.css`: the editor, its bands and its ceiling drawn by the kit's `limit.js`.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what Brimful itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos of a made mix to listen to; `examples/scenes.rs` writes the scenes.
- `NOVELTY.md`: what is new about it, and the nearest things found.
