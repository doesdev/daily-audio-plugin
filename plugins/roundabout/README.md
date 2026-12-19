# Roundabout

The beating between notes, turned into movement. Two notes a little
apart swell and fade together; Roundabout cuts the sound into up to
twenty-four parts and sends each across from side to side once for
every beat of its own, so a detuned pad or a twelve-string chord goes
round by itself, slowly in the bass and quickly up high. A note with
no beat stays in the middle, and in mono it is the sound as it came
in.

![The editor](docs/images/editor.png)

- `NOVELTY.md`: what is new about it, and what was found looking for
  it elsewhere.
- `benchmark.json`: how it stands against the best of its kind.
- `src/lib.rs`: the spec (who it is, its settings and its meters) and
  what is done with the sound once it has been turned.
- `src/ring.rs`: the idea itself: the parts, their beats, and where
  each stands.
- `ui/main.js`, `ui/ring.js`, `ui/style.css`: the editor, built round
  a ring for each part of the sound.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `ui/test.js`: the page's own sums, held to the sound's.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from.
- `examples/demo.rs`: renders WAV demos to listen to.
- `examples/spec.rs`: the spec as JSON, for the docs tools.
