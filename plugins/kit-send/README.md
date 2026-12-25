# Kit Send

Sends the track it is on to any other Daily Audio Plugin, to be listened to as that plugin's sidechain, with nothing routed in the host. Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec, and a `process` that passes the sound on. The sending is the kit's (`kit/core/src/send.rs`), and every plugin has it.
- `ui/main.js`, `ui/flow.js`, `ui/style.css`: the editor: the track by pitch, what of it is sent, and who takes it.
- `src/chain.rs`, `ui/chain.js`, `ui/steps.js`: what comes after it on the track, as a person says it, for Kit Introspect to read.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises, the first of which is that the track goes on to the bit.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: there is nothing of its own to hear, and it says so.
- `NOVELTY.md`: why this one is not new, and says so.
