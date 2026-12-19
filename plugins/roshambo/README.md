# Roshambo

An instrument on which a held chord plays itself, because its notes
play rock, paper, scissors. Each note can be overthrown by the next in
the ring and by no other, so whichever leads is already losing, none
can win, and the lead goes round without a key being struck again. A
harder key holds its turn longer, silence can have turns of its own,
and inside each note its overtones play the same game.

![The editor](docs/images/editor.png)

- `src/game.rs`: the rule: hands in a ring that hold each other down,
  and how long a turn of it lasts.
- `src/voice.rs`: one note, a sum of sines, and how its gains follow
  from how it stands in the ring.
- `src/lib.rs`: the spec, who stands in the ring and in what order,
  and how a turn is brought onto the host's beat.
- `ui/main.js`, `ui/style.css`: the editor: the ring, the point the
  hands pull between them and the path it took, and the same seconds
  laid out a row a note.
- `ui/ring.js`, `ui/test.js`: what the page works out to draw them,
  held to how the sound writes its meters.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from (`examples/scenes.rs` writes
  the scenes).
- `examples/demo.rs`: renders WAV demos to listen to.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.
