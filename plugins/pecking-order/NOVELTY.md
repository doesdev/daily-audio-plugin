# What is new about Pecking Order

## What is new

Pecking Order is an echo that lines your notes up before it answers.
It hears where each note starts, keeps the last few as they sounded,
and measures each one: how high it is, how bright, how loud or how
long. When the phrase has as many notes as you asked for, or you stop
playing, the same notes come back in order, lowest to highest, in the
rhythm you played them in and fanned from left to right. A tune comes
back as a climb, a beat as its kicks, then its snares, then its hats.
Nobody sets the order and nothing is left to chance: the order is
what the notes are. Every note is the sound itself, not shifted in
pitch, not stretched and not made by anything. A sidechain's hits can
do the cutting, so a pad with no notes in it is cut by a beat and its
pieces come back from the dullest to the brightest.

## Nearest existing things

- **J74 SliceShuffler**, a Max for Live device
  (https://www.kvraudio.com/product/j74-sliceshuffler-by-j74): "works
  by buffering incoming audio, allowing free slice re-sequencing",
  in up to 32 steps of the tempo. Live audio cut up and put in
  another order, as here; the order is the user's steps or
  probability, and the cuts are the grid's, not the notes'.
- **Slice Delay** (Hayes, Max for Live,
  https://hayesmusic.gumroad.com/l/rhqtz): divides audio into slices
  "played back in a randomized sequence". Only its short description
  could be read. The order is chance.
- **Audio Damage Replicant 3**
  (https://www.audiodamage.com/products/ad056-replicant-3): a trigger
  sequencer that captures a slice of what comes in and repeats it,
  forward or backward, its choices by probability. "The same drum
  loop never plays the same way twice." Pecking Order answers the
  same phrase the same way every time.
- **rt-slicer** (https://github.com/audiodestrukt/rt-slicer): slices
  live audio at its transients into sixteen slots, played by MIDI
  notes. It cuts as this does; a person plays the order.
- **US 6,121,532**, Kay (priority 1998; by its age lapsed, though its
  status was not on the page read): generates repeats of notes from a
  series of them, and lists sorting "the initial note series by pitch
  or velocity" among what can be done to the series, which may also
  name places in memory holding audio. The nearest thing found to the
  idea itself, in MIDI: an arpeggiator's sort, as any arpeggiator set
  to Up has. Pecking Order has no note list to sort. It finds the
  notes in a sound, measures them, and plays back the sound.
- **EarthQuaker Devices Arpanoid**
  (https://www.earthquakerdevices.com/arpanoid): "takes whatever you
  play and transforms it into an adjustable ascending or descending
  scale", by shifting the pitch of one note along a set scale. The
  scale there is made; here it is the notes that were played.
- **Corpus synthesis with live recording** (CataRT; MACataRT,
  https://arxiv.org/pdf/2502.00023): captured sound cut into pieces,
  each measured, and chosen by matching a target's measures, live. It
  measures as this does and then picks the nearest to a target; it
  does not line a phrase up and answer with all of it once.
- **Melody Sorted**, Disquiet Junto project 0693
  (https://disquiet.com/2025/04/10/disquiet-junto-project-0693-melody-sorted/):
  musicians asked to sort a known tune's notes by name and by length
  on paper and record the result. The idea as an exercise done by
  hand from a score, and good evidence that it is worth hearing.
- **US 7,592,533**, Lee (shown as lapsed for its fee): an audio loop
  that starts and ends on notes found in the sound. The cutting, with
  one loop repeated as it was.
- **This line's own Hand-Me-Down and Second Wind**: notes cut from
  the sound and played again later. Neither changes their order.

## Where I looked

- The web, by what it does: "sorts recorded notes by pitch and plays
  them back low to high echo delay", "buffer slices sorted by pitch or
  loudness", "audio arpeggiator replays your last played notes",
  "echoes back phrase rearranged notes ascending", "onset detection
  slice delay reorders notes", "sorting algorithm audio effect".
- KVR, Pluginboutique, Max for Live devices and the makers of slicing
  and glitch effects (Replicant 3, Sinevibes Fraction, Looperator,
  Parrot).
- GitHub: audio slicers, and what sorts samples. SampleSorter "sorts
  audio samples by harmonic content" in a library of files; its
  repository could not be opened from the run's machine.
- Papers: concatenative and corpus synthesis (CataRT, MACataRT, The
  Concatenator). Einbond's papers on live corpora (2009 to 2016) and
  one from Huddersfield refused the run's machine and were not read.
- Patents by technique: "detected notes reorder segments by pitch
  playback", real-time beat modification (US 6,307,141, lapsed: a
  person jumps between beats of a file).
- Not read: sjf_mincer, a Max device that turned up for sorted
  grains and whose page redirected somewhere that could not be opened.

## What would change this

- sjf_mincer, or a live corpus patch in one of the papers not read,
  turning out to play what it has just heard in order of pitch. A
  patch that did would hold most of this idea.
- Any delay, looper or slicer that orders what it caught by a measure
  of it. None was found.

## Against the best of its kind

The kind is an effect that cuts what comes in and gives the pieces
back rearranged. Replicant 3 and Looperator are the best known, and
Fraction the plainest to read (`benchmark.json`).

- **The picture**: exceeds. The phrase as it was played over the same
  notes as they come back, and a thread from each to its place, with
  each note's pitch or level by name. Replicant and Fraction draw the
  audio with the slices marked on it; neither shows what went where.
- **Precision**: meets, with every setting a kit value.
- **Compare and recover**: meets, with undo, redo and A/B; under where
  the kit is, as both are forgotten when the editor closes.
- **Explains itself**: meets: every setting has a line in the foot,
  and the glass says the order in words.
- **Fits the screen**: meets: Replicant 3 is resizable too.
- **Character**: meets: the house look, and a picture nobody else's
  would be mistaken for.
- **Presets**: under, plainly: six, where Looperator has over 300 and
  Replicant 57.

Also under: it does one thing to a note, which is move it. The
leaders repeat, reverse, crush and filter each slice. And it keeps no
tempo: its time is the phrase's own, so a phrase played unevenly is
answered unevenly unless Rhythm is at Even.
