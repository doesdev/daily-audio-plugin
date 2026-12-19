# Well Timed

An instrument whose chords beat in time with the song. Two notes that
are nearly in tune swell where their overtones nearly meet, at a pace
that is nobody's. Here each note is moved a few cents as it is played,
so that the beating of every interval comes a whole number of times in
four beats and lands on them: a rhythm made by the tuning and by
nothing else.

![The editor](docs/images/editor.png)

- `src/tuning.rs`: which overtones two keys meet at, how often they
  are to beat there, and where that puts the upper one.
- `src/voice.rs`: one note, a sum of sines on one phase, and how it is
  kept in step with the note it beats against.
- `src/lib.rs`: the spec, who beats against whom, and where the song
  is.
- `ui/main.js`, `ui/style.css`: the editor: four beats of the song and
  the swells of each interval on them.
- `ui/meeting.js`, `ui/test.js`: what the page works out to draw them,
  held to the sound's own numbers.
- `tests/suite.rs`: the checks every plugin is held to.
- `tests/sound.rs`: what this plugin itself promises.
- `docs/manual.md`, `docs/scenes.json`, `docs/images/`: the manual and
  the scenes its pictures are taken from (`examples/scenes.rs` writes
  the scenes).
- `examples/demo.rs`: renders WAV demos to listen to, with a soft tick
  on each beat.
- `NOVELTY.md`: what is new here, what is nearest, and where it is
  under.
