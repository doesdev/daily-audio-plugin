# What is new about Roshambo

## What is new

An instrument on which a held chord plays itself, because its notes
play rock, paper, scissors. Each note held can be overthrown by one
other and by no other: the next in the ring. So whichever is loudest
is already losing to the one after it, none can win, and the chord
goes round by itself, one note giving way to another without any key
being struck again. No sequence and no slow oscillator says whose
turn it is. It comes out of how the notes hold each other down, which
is the rule of cyclic competition from the study of populations (May
and Leonard, 1975), and it can be leant on: a key struck harder holds
its turn longer and comes to it sooner, a note added has to take its
place in the ring, and one struck so softly that it cannot overthrow
the note before it stops the game there. Silence can play too, as one
to four hands that win their turns as a note does and sound as rests.
Inside each note its overtones play the same game in three hands, so
one key held alone turns over as well. With a tempo, each turn is
hurried or held back so that it falls on the beat.

## Nearest existing things

- **Autocatalysis** by Chiral Audio
  (https://www.kvraudio.com/product/autocatalysis-by-chiral-audio): an
  effect, "a resonant filterbank governed by population dynamics",
  with "the same parameters that appear in the Lotka-Volterra and
  autocatalytic-reaction equations". Past zero on Compete "the
  resonators start taking energy from each other" and "dominant
  frequencies suppress weaker ones"; it says its bands can "oscillate
  around equilibrium". The nearest thing found, and the reason this
  is not the effect it was first going to be (three bands of a track
  that beat each other in a ring). Its competition is between the
  resonators of a bank over a sound coming in, and its end is that
  the strong win. Here the competition is between the notes a person
  holds, it goes one way round so that nobody can win, and the turn
  passing is the whole of it.
- **Interactive sound synthesis by the Lotka-Volterra population
  model** (Federico Fontana;
  https://www.academia.edu/16863316/Interactive_sound_synthesis_by_the_Lotka_Volterra_population_model):
  "The number of preys and predators across time can be turned into a
  pair of audible signals". The populations are the waveform itself,
  two of them, as an external for Pure Data. No chord, and none of
  its notes hold others down.
- **Akihiko Matsumoto's Lotka-Volterra** for Max for Live
  (https://akihikomatsumoto.sellfy.store/p/ableton-lotka-volterra/):
  a distortion in which "frequencies interact like organisms in an
  ecosystem". An effect on a sound coming in; its page does not say
  how.
- **Quorum** by Zeptosecond DSP
  (https://github.com/zeptosecond-dsp/Quorum) and **CA Additive**
  (https://patchstorage.com/ca-additive/): additive synthesizers whose
  partials are switched by an elementary cellular automaton
  ("cellular automata decide which harmonics sound"). A grid of
  switches run by a clock over one note's partials, not levels that
  push each other down, and not between notes.
- **Filterscape** (Eldridge and Dorin, EvoMusArt 2009;
  https://users.monash.edu/%7Ealand/PAPERS/evoMusArt2009FilterScape.pdf):
  a population of agents that carry energy about a spectrum of noise.
  No keys and no sound coming in.
- **Arpeggiators, and chord arpeggios made by amplitude** (for example
  US 4,158,978, "chord pyramid", 1979): a clock picks the note. Here
  there is no clock unless a tempo is asked for, and then it only
  leans on the turns.
- **A slow oscillator a voice, each at its own phase**: the swelling
  chord many synthesizers can be patched to give. The nearest in
  sound when every key is struck alike. The difference is everything
  that is not alike: how hard a key was struck, a key added or let
  go, all change whose turn it is and for how long.
- **This line's Slow Clap** (`plugins/slow-clap`) and **Kindling**
  (`plugins/kindling`): echoes that pull each other into step, and
  keys that share one supply. In neither does one note take another's
  place.

## Where I looked

- The web, by what it does: "rock paper scissors audio effect plugin
  multiband bands compete cyclic dominance", "synthesizer held chord
  notes compete for loudness inhibit each other", "per-voice LFO phase
  offset chord notes swell one after another", "voices interact listen
  to each other", "chord rock paper scissors synth nontransitive".
- By the mathematics: "May-Leonard", "winnerless competition",
  "heteroclinic cycle" with sound synthesis, music generation and
  GitHub; "Lotka-Volterra" and "predator-prey" with plugin, VCV Rack,
  Max for Live, arpeggiator and additive synthesizer.
- Papers: DAFx and SMC by the same words (Fontana, Filterscape, and an
  adaptive effects paper, SMC 2017, which has none of this).
- Patents, by technique: "frequency bands cyclic competition lateral
  inhibition" (cochlear implants and speech) and "held chord notes
  amplitude of each note cyclically varied" (arpeggio circuits of the
  1970s and 1980s, lapsed).

Not read: Degazio's "Musical Behaviours" in eContact! 18.2 (it moved,
and the new address could not be fetched), which is about composing
with such systems and is the first place to look; US 8,412,343 (a scan
with no text; lateral suppression between a hearing aid's channels, by
its title) and US 4,534,257, whose page could not be fetched; and
arXiv 1907.12812. The videos and pictures on the pages above were not
watched.

## What would change this

An instrument, module or patch in which the notes of a held chord hold
each other down so that the lead passes round. A modular patch of
three voltage controlled amplifiers that duck each other in a ring
would be a relation of it, and somebody may have made one. Degazio's
article and the neural network modules are where to look.

## Against the best of its kind

The best found of its kind, polyphonic synthesizers whose held notes
move by themselves by some system's own motion, are Newfangled Audio's
Generate and Dillon Bastan's Entanglement (`benchmark.json` has the
detail).

- **Picture**: ahead of both. The hands stand round a ring in the order
  they beat each other and a point is pulled between them by how loud
  each is, leaving its path behind it: an orbit that can be seen to
  cut corners when the turns overlap and to rest in them when they do
  not. Generate animates its pendulum, folder and gate; Entanglement
  shows its wave function. Neither shows one note against another.
- **Precision, compare, explains, fits**: the kit's, as in every
  plugin here. Its A and B and undo are forgotten when the editor
  closes (`docs/design.md`, "Where the kit is still under the bar").
- **Character**: under. One additive voice, with no filter, envelope,
  modulation or effects of the ordinary kind.
- **Presets**: under. A handful, where Generate has over a thousand.
- Notes arrive from the host; pitch bend does not, nor do controllers
  into a VST3 (`docs/kit.md`).
