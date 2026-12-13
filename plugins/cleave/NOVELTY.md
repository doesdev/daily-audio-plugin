# What is new about Cleave

## What is new

Cleave cuts a note in two by its own harmonics and gives each half
the colour that already lives in it. It reads the pitch as the note
plays and lays the sound beside itself made late by half the note's
period: the sum is the even harmonics alone, the difference the odd
ones with the note itself. The even half goes through a valve and
the odd half through a transformer, and the two are put on opposite
sides. A transformer's curve is the same both ways up, so what it
adds to the odd half is odd again; anything a valve does to a sound
that repeats every half period still repeats every half period, so
what it adds to the even half is even again. Each side keeps its own
kind of harmonic however hard it is pushed: one ear hears the note an
octave up and glassy, the other hollow and thick with iron, and in
mono the two add up to the whole note. A sidechain lets another
track's notes do the cutting, so a melody can part a pad.

## Nearest existing things

- **Even-Odd Harmonic Binaural Separation**, a Praat script by Shai
  Cohen (v0.5,
  https://mashav.com/sha/praat/scripts/Even-Odd_Harmonic_Separator.html):
  odd harmonics to the left and even to the right of any recording,
  by notches or by zeroing bins of one spectrum of the whole file,
  around "one global F0": the notch grid "does not follow a changing
  pitch contour". It is the plain split, offline, for one steady
  pitch; each series is peak scaled and "not energy-preserving".
  Cleave follows the note as it plays, is exact in mono, and colours
  each half with a lever that keeps its parity. The plain split is
  this script's; what Cleave adds is the colour on each half and the
  fact that it keeps each side pure.
- **Harmonic Disperser (PseudoStereo3)**, a Nord Modular G2 patch
  (https://electro-music.com/forum/topic-8704.html): by its name it
  splits a synth's own voice by harmonic. Its page redirects to
  electro-music.org and again could not be read from the run's
  machine (the third run to try). On a synth the pitch is the key
  played; Cleave reads it from audio. Whatever it does, no valve or
  core is in a G2.
- **CombOver** (runagate, 2008,
  https://www.kvraudio.com/news/runagate_releases_combover_v0_1_9116):
  five combs tuned by "input audio pitch detection", in one channel.
  A comb tuned by the note, as Cleave's is, but nothing is parted
  across the field and nothing coloured.
- **Lauridsen's pseudo stereo** (complementary combs, the 1950s):
  the fixed form, a comb every so many hertz whatever the note.
  Cleave's two combs are the same pair, tuned to the note so their
  teeth fall on its harmonics.
- **Waves Cobalt Saphira** (https://www.waves.com/plugins/cobalt-saphira):
  odd and even harmonics added at chosen frequencies, "7 modes alter
  the odd/even harmonic balance". It makes harmonics and weighs odd
  against even; it does not part a note's own harmonics, nor put them
  anywhere in the field.
- **Mid and side saturators, and this line's own Undertow and
  Ironside**: a valve or core on one half of the stereo field. The
  halves there are middle and side; here they are the note's even
  and odd harmonics.
- **Octave up by half a period** (a sound plus itself half a period
  late is its even harmonics, an octave up): an old way to make an
  octave above a note. Cleave keeps both halves and puts the octave
  on one side and the rest on the other.

## Where I looked

- The web, by what it does: "odd harmonics left even harmonics
  right", "even and odd harmonics split stereo pitch tracking",
  "half period delay even harmonics octave up stereo", "saturation
  even harmonics one channel odd harmonics other". The Praat script
  turned up on the first of these.
- KVR's forum thread "Even and Odd Harmonics Filter?"
  (https://www.kvraudio.com/forum/viewtopic.php?t=557620): found,
  could not be read from the run's machine.
- Patents by technique: "stereo signal separating odd and even
  harmonics delay half fundamental period left right channels".
  Nothing on point turned up; Lauridsen's and Schroeder's
  decorrelators are the fixed form.
- The backlog's own record of the run of 2026-12-09, which set the
  idea aside with the Nord patch and CombOver as its bar.

## What would change this

- The Nord patch, read, turning out to colour each half or to follow
  audio: then the colour on each half would be all that is new.
- A plugin that splits a note's harmonics by parity across the field
  as it plays. None was found; the Praat script does it offline at
  one pitch.
- A plugin or paper that saturates a note's even and odd harmonics
  apart, each by a curve that keeps its parity.

## Against the best of its kind

The kind is a stereo imager that places a sound's parts across the
field, and its colours are a valve and a core. Ozone Imager is the
best known imager and Cobalt Saphira the best known shaper of odd
and even harmonics (`benchmark.json`).

- **The picture**: exceeds. Two combs tuned to the note as it plays,
  one a side, each with its teeth in the other's gaps, and the note's
  harmonics standing on them as they come out of each side: which
  harmonics went where, live. Imager shows a vectorscope and width by
  frequency; Saphira's page describes no picture of which harmonics
  it makes.
- **Precision**: meets, with every setting a kit value and the one
  knob for the levels.
- **Compare and recover**: meets, with the kit's undo, redo and A/B;
  under where the kit is, as both are forgotten when the editor
  closes.
- **Explains itself**: meets: every setting has a line in the foot.
- **Fits the screen**: meets: the page scales and lays out to the
  window; Imager claims full resizability, so this meets it rather
  than exceeding.
- **Character**: meets: the house look, the combs in ink and purple
  only for what is held.
- **Presets**: meets, with five of its own; Saphira has over fifty
  for buses and instruments, so on count it is under.

Under the bar, plainly: it cuts one note at a time, so a chord is cut
by whichever note the reading finds and its other notes are spread
by the combs; it listens from E2 up, so a bass under E2 is not cut;
a sound with no steady pitch is left in the middle.

## The middle and the sides

Cleave works on the middle and the sides apart (`docs/mid-side.md`):
the cut and both colours are made from the middle, their difference
is put on the sides, and the input's own sides wait as long as the
colours and are not bent. That the two output sides differ is the
effect, so the leak table does not apply to the cut; with Split at
nought the two sides are the same to the sample, and the kit's solo,
balance and guard come last, as every plugin's do.
