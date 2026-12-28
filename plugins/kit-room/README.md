# Kit Room

The kit's reverb, alone: the room every Daily Audio Plugin that puts a sound in a room is built on, with the kit's equaliser before it and after it. Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec and the sound, which is `kit_dsp::Reverb` between two of `kit_dsp::Eq`, and nothing of its own.
- `ui/main.js`, `ui/style.css`: the editor: how long each pitch rings, as a line with up to ten dots to drag, add and take away, the gap before the room begins, the room from above with its walls and the sound to drag, and the two equalisers, each opened in the room's place.
- `src/side.rs`, `ui/capture.js`: a recorded room let go of on it: listened to off the audio thread by `kit_dsp::likeness`, and what that says made into settings, with its first echoes kept in the project for the room to begin with.
- `ui/room.js`, `ui/test.js`: where the picture puts things, and the page's tests.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises, the first of which is that it is the kit's reverb sample for sample.
- `tests/capture.rs`: what the side says of a recording, what a song and a preset keep of one, and a song saved before times were to a hundredth.
- `tests/plays.rs`: that a recording's echoes are played within the limits the suite sets.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: why this one is not new, and says so.
