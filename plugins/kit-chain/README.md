# Kit Chain

Several plugins as one: put them in any order, part the sound between them, and change it all while the music plays, with the whole chain drawn as one picture. Free, and it stays free.

![The editor](docs/images/editor.png)

- `src/lib.rs`: the spec, and what goes round the whole chain: its levels, Mix and Match.
- `src/layout.rs`: a chain as a person lays it out, and as a project keeps it.
- `src/plan.rs`, `src/parts.rs`, `src/stage.rs`: the half that plays: who plays when, the ways the sound is parted, and every road made as late as the longest.
- `src/worn.rs`, `src/player.rs`, `src/outs.rs`: what is put round each plugin (its Mix, matching and trim), the plugin itself, and its outputs brought together.
- `src/turns.rs`, `src/crew.rs`: how one arrangement becomes another while it plays, and who is held.
- `src/copies.rs`, `src/missed.rs`: a second chain that nobody hears, for Kit Introspect to test and to find what would be missed.
- `src/side.rs`, `src/river.rs`, `src/windows.rs`, `src/tripwire.rs`: what a project and the page can do, what the picture is drawn from, the held plugins' own editors, and what is remembered of one that brought a host down.
- `ui/`: the editor. `main.js` the page, `chain.js` a chain and what can be done to it, `river.js` the picture, `panels.js` what opens beside it.
- `tests/`: `suite.rs` is what every plugin is held to; the others are what this one promises, on a plugin in a file of its own (`examples/held-step.rs`).
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from, which `examples/scenes.rs` makes by playing a band through real plugins of ours. Those of an instrument with several outputs, and of notes going between plugins, are made from them: none of ours has several outputs, so what each lane has there is a part of what Wound Bells played.
- `examples/demo.rs`: a voice through three chains, to listen to.
- `NOVELTY.md`: what is new here and what is not.

Holding a plugin is the kit's (`kit/hold`, `docs/decisions/0019`). How the chain changes as it plays is `docs/decisions/0021`.
