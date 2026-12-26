# Drip Feed

An instrument whose every key is a dripping tap. Each key held runs the dripping faucet as physicists model it, a hanging drop on a spring that water runs into, and each drop that falls sounds the key as a bubble's ping. With plenty of water the drops fall evenly; with less, the water left swinging at the tap decides when the next drop goes, and they fall long, short, short, then never alike, then in fives, then as a dotted note and the short one after it, all on one setting, Unrest, and always at the song's Rate on average.

![The editor](docs/images/editor.png)

- `src/faucet.rs`: the faucet, its table of where each Unrest settles and how long a drop takes there on average.
- `src/lib.rs`: the spec, the taps a key each, and the drops as they ring.
- `ui/main.js`, `ui/style.css`: the editor: the faucet's whole tree by Unrest, the drop at the tap, and the drops laid on the Rate.
- `ui/faucet.js`, `ui/test.js`: the same faucet for the picture, held to the sound's own numbers.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to, most with the same keys first dripping evenly.
- `NOVELTY.md`: what is new here, what is nearest, and where it is under.
