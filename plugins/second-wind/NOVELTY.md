# What is new about Second Wind

## What is new

An effect that plays a sound's hit again each time the sound's own
ring has fallen a set number of decibels. The sound is split into
what strikes and what rings (`kit_dsp::TransientSplit`, the kit's
split, which no plugin had used). Each strike is kept, and the ring
after it is followed down from the highest it stands. When it has
fallen Depth below that, the kept strike is played again over it,
and the ring is followed down from there for the next. So the time
between repeats is Depth divided by how fast the sound is dying: a
note that dies at 20 dB a second with Depth at 6 dB comes again every
0.3 s, the same note dying at 40 dB a second every 0.15 s, and a note
that does not die never comes again. A drum kit through it gets a
ghost of each drum on that drum's own pace, the kick late and the
snare sooner; a string left to ring is picked again slowly, a damped
one in a quick flurry. Nothing sets the pace but the sound.

Every repeat found elsewhere is set by a clock, a tempo, a time, or
the key being held. Here the repeat is timed by a level the ring
reaches, and nothing found does that.

## Nearest existing things

- **Eventide Physion Mk II**
  (https://www.fullcompass.com/common/files/32104-EventidePhysionUserGuide.pdf):
  the same split into transient and tonal parts, with a Delay and a
  Tap Delay that can repeat the transients. Their timing is a time or
  a tempo; nothing in Physion is set off by the tonal part's level.
  Its envelope-driven effects (the Transient Phaser's Envelope mode,
  the Tonal Tremolo's Envelope Sensitivity) move a phaser or a
  tremolo by the sound's level and repeat nothing.
- **Image-Line Transmitter**
  (https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/Transmitter.htm):
  transient and sustain paths, and a Bounce effect whose echo taps
  speed up or slow down along a Time Curve. The curve is a setting,
  the same for every sound; here each sound's own decay is the curve.
- **Image-Line Transporter**
  (https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/Transporter.htm):
  loops started by detected transients, their lengths set by a least
  length and a ratio, the tempo, a Bouncing Rate or how often
  transients come. Nothing there follows how far a sound has
  decayed.
- **Yamaha (Nippon Gakki), US 4,133,244, "Electronic musical
  instrument with attack repeat effect"** (filed 1976, granted 1979,
  long lapsed;
  https://patentimages.storage.googleapis.com/d7/3f/ca/9a428b479ed4ab/US4133244.pdf):
  an organ that reads its stored attack envelope again from the
  start each time a cycle ends, for as long as the key is held. The
  repeat is clocked and gated by the key, on the organ's own tone
  generators; the envelope's level never starts it, and no sound
  from outside goes in.
- **Rau and Das, "An 'Infinite' Sustain Effect Designed for Live
  Guitar Performance"**, AES 143rd Convention, 2017
  (https://ccrma.stanford.edu/~orchi/Documents/aes-143-infinite.pdf):
  after an onset, waits a fixed time for the note to settle and then
  loops one period of it until the next onset. The note is held up;
  its attack is never played again, and the wait is a count of
  buffers, not a level.
- **Gamechanger Audio Plus**
  (https://www.soundonsound.com/reviews/gamechanger-audio-plus-pedal):
  a sustain pedal that loops a short piece of the last sound while
  it is held down. Started by the foot, and it holds the ring rather
  than striking again.
- **Allen Organ, EP 0 149 896**, dynamic reproduction of transient
  and steady state voices (granted 1990,
  https://data.epo.org/publication-server/rest/v1.2/patents/EP0149896NWB1/document.pdf):
  a stored attack read once, then the steady state recirculated
  while the key is held. The attack is not played again.
- **Mandolin tremolo picking**, and the tremolo plugins that imitate
  a picked repeat (Soundtoys Tremolator and the like on Plugin
  Boutique): a repeat at a rate or a tempo. Second Wind's pace is
  the decay's, and slows as a long ring hangs on.
- **Lodestone** (this repo): a hit leaves a memory the notes after it
  play through. **Hand-Me-Down** (this repo): each note plays an
  earlier note's body. Neither plays a hit again.

## Where I looked

- The web, by what it does: an effect that repeats the attack when
  the sound decays, an auto re-pluck or re-trigger when a note
  fades, a re-trigger when the level falls below a threshold,
  transient stutter and flam plugins, tremolo picking emulation.
- KVR and Plugin Boutique by kind: transient shapers and splitters
  (NLA Transient, Transient by Sleepy-Time, the free shapers on
  Bedroom Producers Blog), tremolos and stutters.
- Eventide's Physion manual in full, Image-Line's Transmitter and
  Transporter manuals, Sound On Sound on the Plus pedal and on the
  Electro-Harmonix Attack Decay.
- Max for Live: the device library and the Cycling '74 forums for a
  level-falling trigger (the "Thresho" device's page would not load
  and was not read).
- Papers: DAFx (onset detection; the 2026 differentiable
  Karplus-Strong paper fits a pluck's decay but plays nothing again),
  AES (the infinite sustain paper), SMC onset papers.
- Patents, by technique: an attack repeat (US 4,133,244), a stored
  attack and steady state (EP 0 149 896), an echo effect circuit for
  an instrument (US 4,194,426, whose scan had no text to read), and
  a search for storing an attack and playing it again when the
  sustain falls below a level, which found nothing that does.

Not covered: hardware pedals beyond those named, and the many small
Max for Live devices that are not described in words.

## What would change this

A plugin, a pedal or a patent that plays a sound's attack (or any
piece of the sound) again when the sound's own level has fallen a
set amount, so the repeat follows the decay. A gate or a sampler set
off by a level falling, rather than rising, with the sound's own hit
as what it plays, would come close enough to drop this.

## Against the best of its kind

Physion, Transmitter and Transporter (`benchmark.json`):

- **The picture**: exceeds. The ring's level as a line over four
  seconds, the hits heard and played again as marks on it, and the
  line the ring is falling toward for the next. None of the three
  shows when anything will come again. It is drawn from meters a
  block at a time.
- **Precision**: meets, the kit's values.
- **Compare and recover**: meets, the kit's undo, redo, A/B and
  Match; forgotten when the editor closes, as everywhere in the kit.
- **Explains itself**: meets, an about for every setting.
- **Fits the screen**: meets.
- **Character**: under. Nobody has listened to it, and on a note the
  split has not heard before the first repeat comes up to a tenth of
  a second later than Depth over the decay, since the split takes the
  first tenth of a second of a new note for the strike and the ring
  is followed from where it stands highest.
- **Presets**: under. Five of its own; Physion ships a library.

Where the kit is under the bar (`docs/design.md`): A and B and undo
are forgotten when the editor closes, and there is no modulation.

Next: a sidechain whose ring times this track's hit (one sound's
decay setting another's pace), and a hit played again that is the
strike of the moment, not the one kept at the start of the ring.
