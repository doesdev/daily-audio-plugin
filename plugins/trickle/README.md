# Trickle

A gate cut to the rhythm of a dripping tap, and the sound you play into it is the water: the louder you play, the more water runs, and every drop that falls opens the gate for as long as the drop is big. Played hard, the drops fall evenly and the sound is chopped on the beat; played softly, they fall long, short, short, in pairs and never the same twice, and they keep your song's rate on average whatever the flow. Another track can pour the water instead.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and the sound's frame. The tap is the kit's (`kit_dsp::faucet`), and so is what the sidechain follows (`kit_dsp::Follow`).
- `src/tap.rs`: the level as water, the tap it fills and the gate its drops open, with the sums the page does too.
- `ui/main.js`, `ui/drops.js`, `ui/style.css`: the editor, built round the tap and each drop as it fell over the opening it made.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/scenes.rs`: writes the scenes, with the meters as the plugin read them.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
