# Kit Dither

The kit's dither, alone: the last thing before a file of fewer bits, with its hiss moved to where the ear hears least and drawn against what can be heard. Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::Dither` and nothing of its own, and the count of bits.
- `ui/main.js`, `ui/hiss.js`, `ui/style.css`: the editor, and the hiss by pitch worked out for it.
- `tests/sound.rs`: what this plugin itself promises, the first of which is that it is the kit's dither to the last bit. `ui/test.js` holds what is drawn to the same table.
- `examples/demo.rs`: a quiet mix cut to 16 bits, to turn up and listen to.
- `tests/suite.rs`: the checks every plugin is held to.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `NOVELTY.md`: why this one is not new, and says so.
