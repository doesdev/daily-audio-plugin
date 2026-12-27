# Kit Introspect

Shows what any other Daily Audio Plugin, or a whole chain, does to the sound while the music plays, and measures it with tests nobody hears. Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec, and a `process` that passes the sound on to the bit.
- `src/watch.rs`: the side off the audio thread that does all the work: what is looked at, what the page is told and what it asks for.
- `src/ends.rs`, `src/live.rs`: the two ends of what is looked at, lined up, and what the music tells.
- `src/trials.rs`: the tests, on silent copies or out loud. The sounds and their readings are `kit/probe`'s.
- `src/mine.rs`: a sound of the person's own, handed over by the page.
- `src/found.rs`, `src/moves.rs`: what is worth knowing, and what each moved setting did, in words.
- `src/capture.rs`, `src/said.rs`: a capture as files, and everything as JSON.
- `ui/main.js`, `ui/draw.js`, `ui/deep.js`, `ui/read.js`, `ui/style.css`: the editor. `ui/zoom.js` is looking closer, `ui/mine.js` reads a sound file.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises, on instances with a known effect run as a host runs them.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from, which `examples/scenes.rs` makes from real readings.
- `NOVELTY.md`: what is new here and what is not.
