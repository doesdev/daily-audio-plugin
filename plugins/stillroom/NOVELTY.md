# What is new about Stillroom

## What is new

A reverb whose decay follows whether the note is standing still. It
listens to the pitch of what is played or sung, and while one note
holds its pitch the room grows longer, from a short Moving decay
toward a long Held one, over the time Settle gives it; the moment the
pitch moves (a run, a new note, a slide) the room shortens again
within Let go. So a held note blooms into a long hall and a fast
passage stays clear in a small one, from one take, without riding a
fader. Steady sets how far a pitch may waver, as vibrato does, and
still count as held, and In rests says what a rest does: keep the
room as it was, count as held, or count as moving. A sidechain can
be the one whose notes are listened to, so a vocal's held notes can
lengthen the room on a pad.

What is followed is not the level (which ducking and gated reverbs
follow) and not the pitch itself (which tunes or filters a tail), but
how still the pitch is, and what it moves is the decay time, not the
tail's level.

## Nearest existing things

- **Zynaptiq Adaptiverb**
  (https://www.soundonsound.com/reviews/zynaptiq-adaptiverb): tracks
  the pitches of the harmonics and resynthesises the tail with
  oscillators, and its Harmonic Contour Filter suppresses tail that
  does not match the input, to keep the tail from clashing at a
  chord change. Its decay is a control and its freeze is a button:
  pitch steers what is in the tail, not how long it lasts.
- **Antares Vocal Reverb**
  (https://www.attackmagazine.com/reviews/gear-software/vocal-reverb-by-antares/):
  a Gate that "cuts off the tail decay when the input signal goes
  quiet", by level, and an Auto-EQ that tracks the singer's pitch to
  thin the tail at the fundamental: tone, not decay.
- **Electro-Harmonix Deep Freeze, Auto mode**
  (https://www.soundonsound.com/reviews/electro-harmonix-pico-deep-freeze):
  freezes when the input level crosses a threshold, and a new note or
  chord makes a new freeze. A level trigger, all or nothing; nothing
  about whether the pitch is held.
- **Old Blood Noise Endeavors Sunlight**
  (https://www.gearnews.com/the-new-old-blood-noise-endeavors-sunlight-dynamic-reverb-is-not-your-regular-reverb/):
  an envelope triggered reverb with a hold, steered by playing
  dynamics.
- **FabFilter Pro-R 2**
  (https://www.fabfilter.com/downloads/pdf/help/ffpror2-manual.pdf)
  and **Eventide DynaVerb**
  (https://cdn.eventideaudio.com/manuals/h90/1.1.4/content/algorithms/reverb.html):
  ducking, an automatic gate and an Omnipressor on the tail, all by
  level. Pro-R 2's decay by pitch is a curve the person draws.
- **Audio Spices Anise Glide Reverb**
  (https://www.kvraudio.com/news/audio-spices-releases-anise-glide-reverb---pitch-gliding-reverb-plugin-vst3-au-and-aax-67717):
  each new note, found by its transient, starts the tail gliding in
  pitch again. The note changes the tail's pitch; its decay is set.
- **The Velvet Cloud** (Muñoz Lázaro, Aalborg 2020,
  https://projekter.aau.dk/projekter/files/402531233/Master_ThesisV2_10_.pdf):
  an infinite sustain started by level at each new onset, and a
  velvet noise reverb beside it.
- **Adaptive digital audio effects** (Verfaille, Zölzer and Arfib,
  2006): the general idea of steering any effect's setting by a
  feature of the sound. It is a frame for building such effects, and
  a reverb's decay steered by how still the pitch is was not found as
  one of its examples (the paper's page refused automated reading;
  this rests on its summary).
- **US 5,444,784** (Pioneer, 1995, expired 2013): an echo whose delay
  time follows the input's level.

## Where I looked

Searches on 3 December 2026: reverb decay that follows pitch
stability, held notes against fast runs; decay controlled by a pitch
tracker or by sustained note detection; Lexicon's Decay Optimization
(its MPX 500 text did not describe it); automatic freeze on a held
note, legato detection, in plugins and pedals (KVR, Eventide, EHX,
OBNE, MXR, TC Electronic); Zynaptiq Adaptiverb; Antares, iZotope
Neoverb and Eventide H90 manuals; DAFx and the adaptive effects
literature; Google Patents for reverberation time varied by detected
pitch or pitch change; GitHub repositories for reverb decay with
pitch, sustained notes and pitch tracking (none relevant).

## What would change this

A reverb, plugin or pedal whose decay time, or a freeze, is driven by
how steady the input's pitch is (not by its level, its onsets alone,
or by the pitch itself). Lexicon's Decay Optimization, if it turned
out to read pitch rather than level, would come closest; a patent on
reverberation time set by pitch stability would mean not building it.

## Against the best of its kind

`benchmark.json` sets Stillroom against FabFilter Pro-R 2 and
ValhallaRoom.

- **Picture**: over. Pro-R 2 draws its decay curve over a spectrum;
  Stillroom draws the note's path over the last four seconds with the
  room's length standing behind it, so a held note is seen to grow
  its room and a run to keep it small.
- **Precision**: meets, from the kit's values; Pro-R 2 types notes
  as well as numbers, which the kit does not.
- **Compare and recover**: meets, with the kit's gap: A, B and undo
  are forgotten when the editor closes.
- **Explains itself**: meets, as ValhallaRoom's strip at the foot.
- **Fits the screen**: meets.
- **Character**: meets, the house look.
- **Presets**: under. A handful of its own against Pro-R 2's library
  in folders by room size.

The kit's own gaps apply too (`docs/design.md`): A, B and the undo
history are forgotten when the editor closes, and nothing is moved
for you (no modulation). The Mix starts at 100%, as a reverb on a
send does, because the suite's band check compares with the Mix at
its default (the ledger has why); on a track, the presets set it.

What is not here that the best have: decay drawn by pitch as a curve
(Stillroom has one Dark setting over the five points), ducking, a
gate, and modes of different character. It has the kit's equaliser
before the room and after it.
