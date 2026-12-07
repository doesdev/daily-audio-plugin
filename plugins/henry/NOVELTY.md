# What is new about Henry

## What is new

A wah with nothing to sweep it. Every wah found is a narrow peak
moved by something beside the sound: a foot, an oscillator, or a
follower that measures how loud the note is and moves the peak by
that. Henry has none of them. Its two peaks, an octave apart, are
made by coils on one core, and the note going through them fills the
core: the inductance falls, and both peaks go up together, further
the louder the note, and come back as it dies. There is no attack and
no release to set because nothing is following: the iron is.

It is a narrow claim. A coil whose pitch moves with its flux is in a
paper (below), and every real wah's coil does it a little. Making
that the whole of the sweep, with no follower at all, is what was
not found.

It can only go up, as the iron does. On nickel, where it starts, a
peak never leans down. On steel it leans down a little before it
goes up, which is the kit's steel and is in `docs/tone.md`.

## Nearest existing things

- [HoRNet WahWah](https://www.hornetplugins.com/plugins/hornet-wahwah/):
  a modelled pedal circuit whose peak a pedal moves, with a follower
  added, its attack and release set apart. The follower is the thing
  Henry leaves out.
- [Kuassa Efektor WF3607](https://www.pluginboutique.com/products/4177):
  three wahs and three envelope filters. The same two ways of moving
  a peak.
- [MultitrackStudio Auto Wah](https://multitrackstudio.com/autowah.php):
  a resonant low-pass whose pitch goes up with level, by Sensitivity,
  Attack and Release. Up with level is what Henry does; here it is a
  follower that does it.
- [Dystopian Waves Wah Pedal](https://www.kvraudio.com/product/wah-pedal-by-dystopian-waves):
  ten kinds of wah with a width to set, moved by hand or by
  modulation.
- Moro and McPherson, "Approximating Non-Linear Inductors Using
  Time-Variant Linear Filters",
  [DAFx-15](https://dafx.de/paper-archive/details/SGj2HLfMOvHlajZxdjVo8w):
  says in as many words that a filter with a saturating coil has its
  pitch moved by the core's flux. That is the mechanism, and the
  kit's coil is made the way the paper says. The paper models a
  circuit truly; it does not make an effect of the movement.
- Yoke, in this repo: three bands on one core, set as an equaliser.
  Henry is the same coils set to be played.

## Where I looked

On 7 December 2026: KVR and the makers' pages for wah and envelope
filter plugins (HoRNet, Kuassa, Dystopian Waves, a new JSFX one, the
round-ups of the best wah plugins and envelope filter pedals of the
year); DAFx for coils that saturate; and one patent search for a
wah or filter whose pitch follows the signal through a saturable
coil with no detector, which found power filters and radio tuners
and nothing for sound. Four searches, not a survey: a plugin, a
pedal or a patent could exist that they missed.

## What would change this

A plugin or a pedal sold as a wah or an envelope filter whose sweep
is the saturation of its own coil, with no follower. A pedal maker's
note that a certain coil "opens up when you dig in" would be the
same idea found in the wild, and then this is that, made the whole
of the effect.

## Against the best of its kind

Against HoRNet WahWah, Kuassa's WF3607 and the Dystopian Waves
pedal, by `docs/design.md`'s seven:

- The picture: the peaks where they rest, where they are now, where
  they have just been, how far each can go and the core as a bar.
  None of the three draws its peak moving at all. Under the bar in
  that the line is worked out from how full the core is, not
  measured, and that the width has no handle on the picture.
- Precision: every number typed, stepped and fine with Shift; the
  picture drags across for where the peaks rest and up for how tall.
- Comparing: undo, redo, A/B, Match, and a Mix that waits.
- Explaining itself: every setting says what it does at the foot,
  and the picture says in words how full the core is and where the
  peaks are.
- Fitting the screen: scales whole, three densities.
- Character: the house look, and a sound that is no pedal's. A wah
  is loved for sounding like one somebody played, and for being
  played by a foot. This has no pedal, no way to hold the peak
  where a foot would, and it cannot sweep down. Nobody has listened
  to it.
- Presets: five, and five characters of core in the coil's window.
  Under: the Dystopian Waves pedal alone has ten kinds of wah.

## Where it is under, in short

- Nobody has heard it. Whether a core filling inside each turn of
  the wave sounds like a wah or like a peak with fuzz on it is not
  known.
- The movement is as fast as the wave itself, so a low note moves
  the peaks at its own pitch. There is nothing to slow it.
- Size starts at the top of its range, so that lever only makes the
  sweep less.
- The picture is worked out, not measured.
