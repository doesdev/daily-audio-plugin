# Kit Meters

The kit's loudness meter, alone: momentary, short term and integrated loudness in LUFS, the highest of the first two, loudness range, true peak and PLR, to BS.1770 and EBU R 128. The count starts with the song. It changes nothing. Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is the sound that came in, with `kit_dsp::Loudness` listening.
- `ui/main.js`, `ui/style.css`: the editor: the three figures as bars with the target down them, the range, PLR and the true peak.
- `ui/told.js`, `ui/test.js`: what the picture says of its readings, and its tests.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises: that the sound goes out to the bit as it came in, that a tone reads its own level, and that the count starts again when the song does.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: prints what the meter reads for a voice.
- `NOVELTY.md`: why this one is not new, and says so.
