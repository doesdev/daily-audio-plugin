# What is new about Lodestone

## What is new

Lodestone is a transformer whose core remembers the last hit. Each
hit of the sound (a leap well over its own recent level) magnetises
the core the way the hit's flux swung, and as hard as the hit drove
it. What follows plays through a core that leans that way, so it
comes out with even harmonics, and with them turned over when the
core leans the other way. The sound that follows wipes the memory
as it plays, the louder the faster, the way a fading tone takes the
magnetism out of a tape head. Silence keeps it. So a hard hit
colours the next quiet note even after a gap, a soft hit leaves the
core as it was, and a soft hit the other way takes some of the
memory back. A lodestone is a stone magnetised by a lightning strike
that keeps it: that is the picture.

Three things make it more than saturation that follows a level:

- **It is written by the hit, not by the level.** A loud held note
  leaves nothing; a short hit at the same level leaves a mark.
- **It has a sign, and the sign is the hit's own.** A drum pushed
  one way and a drum pulled the other leave opposite memories, and
  the even harmonics they leave are opposite in phase. Nothing in
  the settings says which; the sound does.
- **It is erased by what follows, not by a timer.** A note that
  rings on wipes it; a hit followed by silence keeps it for as long
  as Hold says, so the memory carries across a rest to whatever
  plays next. A harder hit writes over it; a softer one the same way
  leaves it alone; a softer one the other way pulls it back by as
  much as it is softer, which is how a magnet's memory works (a
  smaller swing never rewrites a bigger one).

With the sidechain on, another track's hits write the memory and
this track's own sound wipes it: the kick magnetises the bass.

The listener's levers it is built on: transient and sustain (the hit
writes, the body reads and erases) and transformer saturation (the
memory is in iron, and heard through the kit's transformer with all
seven of its settings).

## Nearest existing things

- **MousePlugins Hysteresis Shaper.** A saturator whose "output
  depends on the current input and on where the magnetisation state
  was a moment ago", with a Memory control ("how much influence the
  previous state has") and a Bias that "shifts the DC offset for
  asymmetric harmonic character". The nearest found. Its memory is
  of the moment just gone, and its offset is a setting. Its page
  does not say how long the state lasts, what clears it, or whether
  it survives silence. Lodestone's memory is written only by hits,
  takes its sign from each hit, is wiped by what follows, and is
  held through silence for as long as Hold says.
  https://mouseplugins.com/en/products/hysteresisshaper
- **Jiles-Atherton hysteresis in software**: Chowdhury's hysteresis
  for ChowTape, and Holters and Zölzer (DAFx-16). A full hysteresis
  loop does leave a remanence where the field returns to nought, and
  a sound that stops at a peak would leave the next sound starting
  from it. But there the memory is a side effect of the loop, small,
  and made by every swing, not by hits; a decaying tone degausses it
  in any case, and nothing in either holds it across silence or
  keys it from another track. Lodestone makes that memory the
  effect, writes it from hits alone and decides how long it lasts.
  https://ccrma.stanford.edu/~jatin/ComplexNonlinearities/Hysteresis.html
  https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2017/10/Holters_jamodel_DAFx16.pdf
- **Stillwell Audio Remanence.** A tape machine, head to playback,
  named after the same physics. Its page describes formulas, speed,
  a bias trim and hiss; nothing about a hit leaving a lasting mark.
  https://www.kvraudio.com/product/remanence-by-stillwell-audio
- **Transient-split saturation** (Audio Assault TransFreak and the
  like, already under Dropped in the backlog). The hit and the body
  are saturated differently, at the same time. In Lodestone the hit
  is not what is coloured: it is what decides how the body after it
  is coloured.
- **Modulated saturation** (FabFilter Saturn 2's envelope follower,
  which "will follow the loudness or transients of the audio signal
  it triggers on", and can move "almost any parameter"). A follower
  could move an asymmetry setting by how loud the sound is. It has
  no sign taken from the sound, rises and falls with the level
  rather than being written once and wiped by what follows, and
  forgets through silence. https://www.fabfilter.com/help/saturn/using/modulation
- **Undertow** (this repo, 2026-11-25): the middle's bass moves the
  sides' valve bias sample by sample. Lodestone's lean is not a
  signal riding the bias: it is a memory, set at a hit and then
  held.

## Where I looked

- The web, on 2026-11-30: transformer saturation with remanence,
  hysteresis or memory; a transient setting a saturation bias that
  decays through the sustain; degaussing and demagnetising effects;
  plugins named Remanence; Airwindows saturators that remember a
  peak or hold a DC bias.
- KVR and the makers' own pages, through those searches: Stillwell
  Remanence, MousePlugins Hysteresis Shaper, Kazrog True Iron (whose
  guide says nothing of hysteresis, remanence or memory), FabFilter
  Saturn 2, Harrison's tape saturator, Goodhertz VCME, Magneta.
- Papers: DAFx, through searches on hysteresis and remanence in
  audio. Chowdhury's hysteresis pages and the Holters and Zölzer
  paper (above), and other hysteresis models found with them, all
  of one signal through its own loop.
- Patents, by technique: a distortion's bias or offset set by a
  detected transient and decaying with the signal. What came up was
  transient detection for loudspeaker protection and frequency
  distortion compensation, none near. This is not legal advice.
- GitHub: the Flux-Audio hysteresis plugin and ChowTape, through the
  same searches. Neither keys its memory from hits.

## What would change this

- A saturator, tape or transformer emulation that stores a signed
  offset when a transient is detected and lets the following signal
  erase it, or holds it across silence. Hysteresis Shaper's manual,
  if it says its state does this, would be the one to check first.
- A modular patch shipped as a preset (Bitwig's or Melda's
  modulators) that samples the sign of a transient into an
  asymmetry and decays it by the signal's level. Possible to build
  in such tools; none was found built.

## Against the best of its kind

Its kind is the transformer and character saturator. The leaders
are Kazrog True Iron and FabFilter Saturn 2; `benchmark.json` has
each of the seven points. Where it is under:

- **The picture** is its own (the memory over the last four
  seconds, and the core's curve leaning by it), but it shows no
  spectrum of what is added, which Saturn 2 shows.
- **Characters**: six transformer voicings in True Iron against the
  kit's five transformer characters, none set against the hardware
  by ear.
- The kit's gaps: A/B and undo are forgotten when the editor closes,
  and nothing can be modulated, which Saturn 2 does broadly.
- Not verified here: the editor in a real WebView2, pluginval and
  clap-validator. They run on Windows in CI.
