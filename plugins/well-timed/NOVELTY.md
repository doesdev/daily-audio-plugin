# What is new about Well Timed

## What is new

An instrument whose chords beat in time with the song. Two notes that
are nearly in tune swell and sink where their overtones nearly meet;
it is what a piano tuner counts, and in any chord on any keyboard it
goes at a pace that belongs to nobody. Here each note of the chord is
moved by a few cents, the moment it is played, so that the beating of
every interval comes a whole number of times in four beats of the
host's tempo, and each is kept in step so that its swells land on the
beat. The rhythm is made by the tuning and by nothing else: no
tremolo, no gate and no slow oscillator. A note that would have to
move further than you allow beats half as often instead, and at its
gentlest each interval takes the note value nearest to what it was
doing already, so that a chord becomes a small polyrhythm and is
hardly moved at all. The two sides can be set to swell in turn, and a
second string on each key makes one note alone beat in time as well.

## Nearest existing things

- **Beating set to the tempo by hand.** A thread on the BeepStreet
  forum asks "Is it possible to make the pulsing from detuned
  oscillators follow a tempo?"
  (https://forum.beepstreet.com/discussion/3026/force-beating-oscillators-to-a-tempo,
  2024) and is answered with the sum (2 Hz is 120 BPM) and a patch
  that moves a second oscillator's pitch by the tempo; nobody names a
  product that does it. A track on SoundCloud is called "Tempo Synced
  Beating" (https://soundcloud.com/kalleaho/tempo-synced-beating). So
  two oscillators of one note beating in time is known, and that is
  what Second string does here. What was not found is the notes of a
  chord doing it with each other, at the overtones where they meet.
- **A constant beat** (Apple, US 7,176,374 B2, from an application of
  2003; https://patents.google.com/patent/US7176374): two oscillators
  kept the same number of hertz apart all over the keyboard. One note,
  no tempo, and past its term in 2025 by Google's reckoning. Scripts
  for samplers do the same, such as Soniccouture's Brainwave Detune
  (https://www.soniccouture.com/en/p31-scriptorium/the-script-list/).
- **Pivotuner** by Dmitri Volkov
  (https://www.kvraudio.com/product/pivotuner-by-dmitri-volkov): tunes
  the notes of a chord to each other as they are played, the nearest
  thing found to how this moves them. Its aim is the opposite: pure
  intervals, which do not beat.
- **Delta-rational chords** (Xenharmonic Wiki,
  https://en.xen.wiki/w/Delta-rational_chord): chords whose
  differences in hertz stand in whole numbers, so that their beating
  is "synchronized" with itself. The nearest in theory. It is a way to
  choose chords, with no tempo in it and no tool named that plays one
  to a song.
- **Neural beats added to a recording in time with it** (Universal,
  US 12,217,730 B2, in force;
  https://patents.google.com/patent/US12217730B2/en): its independent
  claims are for receiving an audio file, finding its dominant pitch
  classes and adding a tone that beats to it. Nothing here receives or
  analyses a recording, or adds anything to one.
- **This line's Roundabout** (`plugins/roundabout`) reads the beating
  there already is and moves the sound by it, and left this idea
  behind it.

## Where I looked

- The web, by what it does: "tempo-synced detune beating unison voices
  beat rate locked to host BPM", "tuning chord so beating between
  intervals synchronized to tempo", "plugin retunes notes so acoustic
  beats match song tempo", "oscillator frequencies quantized to
  multiples of tempo", "beating detuned oscillators synced to tempo
  bass", "generative drone synth polyrhythm from beating partials".
- By feature, in synthesizers, Max for Live, Reaktor, VCV Rack and
  Kontakt: "beat sync detune", "tempo synced beating". Bitwig's Grid
  has a detune in hertz and none in note values; Harmor's unison has
  none that its manual says.
- Tuning: delta-rational and equal beating chords, Hermode tuning,
  Pivotuner, Entonal Studio, Scala.
- Papers: DAFx, ICMC and arXiv by "beating rates", "partials of chord"
  and "rhythm".
- Patents, by technique: "beat frequency between chord notes
  synchronized with tempo", "constant beat".

Not read: the SoundCloud track's description and a KVR thread on
harmonic beating, neither of which could be fetched; a thread on
detuning at ModWiggler; the second half of the Harmor manual; and the
older of the two constant beat patents (US 6,974,902), by its title
the parent of the one that was read.

## What would change this

An instrument, a MIDI retuner or a sampler's script that takes a tempo
and moves the notes of a chord so that they beat in it. Whoever wrote
"Tempo Synced Beating" may have made the tool as well as the track. A
composer's patch is likely to exist somewhere; the music of drones and
of just intonation is where to look.

## Against the best of its kind

The best found of its kind, tools that retune what is held, are
Pivotuner and Entonal Studio, with Harmor beside them as an additive
synthesizer (`benchmark.json` has the detail).

- **Picture**: ahead. The swells of every interval over four beats of
  the song, with what equal temperament would have done behind them.
- **Precision, compare, explains, fits**: the kit's, as in every
  plugin here. Its A and B and undo are forgotten when the editor
  closes (`docs/design.md`, "Where the kit is still under the bar").
- **Character**: under. One additive voice, with no filter,
  modulation or effects. It does not retune another instrument, as
  both retuners do.
- **Presets**: under. A handful.
- A host's time signature does not reach a plugin on the kit, so the
  count is in four beats and not in bars.
- Notes arrive from the host; pitch bend does not, nor do controllers
  into a VST3 (`docs/kit.md`).
