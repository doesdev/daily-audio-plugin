# The equaliser

`kit_dsp::Eq` is the kit's equaliser: up to twenty-four bands, each
a bell, a low or high shelf, a low or high cut, a notch, a band pass,
a tilt or an all pass, on both sides of the sound or on the left,
the right, the middle or the sides alone. This is why it is built as
it is, what it was measured to do, and where it is under the best.

The owner asked for it on 4 December 2026: the kit used filters
everywhere and had no equaliser, and what goes before and after the
kit's reverb wants one. The research that set its scope compared
FabFilter Pro-Q 4, Kirchhoff-EQ, ZL Equalizer 2, TDR Nova and a
dozen more, and the papers they are built on.

## What is in it now, and what is not

This first piece is the sound: the bands, their fitting, their
easing, and the curve. It has no face yet and no plugin uses it.
Next, in order: the editor's sheet for it (drawn on the design
canvas first), the cuts and the full equaliser before and after the
room in Kit Room, bands that follow the sound's level (dynamic
bands), linear phase, and then Kit EQ, the equaliser alone and free.
Kit EQ waits for dynamic bands because the free leaders (TDR Nova,
ZL Equalizer 2) have them.

It becomes a tool in `scripts/benchmarks.js`'s `TOOLS` when it has
settings a plugin can take and a sheet on the page; then the whole
line-up is looked at again, as `docs/daily-run.md` says.

## Curves that keep their shape

A filter is usually made by the bilinear transform, which folds the
whole of pitch, up to no limit, into what a sample rate can hold.
The fold is gentle low down and severe near half the rate. A bell
at 10 kHz at 44.1 kHz comes out narrower than asked on its upper
side and as much as 3.8 dB off the curve an analog circuit would
give (12 dB up, Q 1); a high shelf falls short; a high cut falls
too fast. Every serious equaliser now fixes this, and says so.

Here each section is fitted to the analog curve, after Martin
Vicanek ("Matched Second Order Digital Filters", 2016, and "Matched
Two-Pole Digital Shelving Filters"). The poles go where the analog
circuit's ringing would put them once sampled. The numerator is
then solved, in closed form, so that the curve is right at chosen
points: for a bell, at the bottom, at its peak, and level at its
peak; for a cut, at the bottom or the top and at its corner; for a
shelf, at the bottom, the top and two pitches between. First order
sections (6 dB an octave) have pole and zero both solved, to be
right at the bottom, the corner and the top.

A cut is made as the lift of the same size turned over, so a cut
undoes a lift exactly: 9 dB up and 9 dB down at the same place is
nothing, to a ten thousandth of a dB.

Under 0.003 radians a sample (23 Hz at 48 kHz, 92 Hz at 192 kHz)
the usual way is already exact to the sixth place and the fitted
way is taking small differences of large numbers, so the lowest
sections are made the usual way.

### How near

The furthest a band strays from its analog self, in dB, at any
pitch up to 20 kHz where the analog curve is above 40 dB down. Each
figure is the worst over 18 dB of gain either way, widths from
Q 0.3 to 10, and every slope, by where the band is put.

At 44.1 kHz:

| | to 1 kHz | to 5 kHz | to 10 kHz | to 16 kHz |
|---|---|---|---|---|
| Bell | 0.30 | 1.19 | 1.19 | 1.05 |
| Shelf, 12 dB | 0.00 | 0.04 | 0.27 | 0.50 |
| Shelf and tilt, 6 dB | 0.04 | 0.37 | 0.52 | 1.04 |
| High cut | 0.97 | 1.88 | 3.51 | 5.74 |
| Low cut | 0.01 | 0.15 | 0.68 | 2.51 |
| Band pass | 1.45 | 1.45 | 1.44 | 1.25 |
| Notch | 0.05 | 0.99 | 2.84 | 5.90 |

At 96 kHz no shape strays more than 0.51 dB (the high cut) and a
bell no more than 0.04; at 192 kHz a bell is exact to the second
place.

What the worst figures are, so they are not read as more or less
than they are:

- The bell's 1.19 dB is the widest, tallest bell there is (Q 0.3,
  18 dB) put between 3 and 7 kHz, and the error is at 20 kHz, where
  its skirt is still several dB up. A bell of 6 dB at Q 1.4 or
  narrower is within 0.1 dB to 5 kHz and 0.35 to 10 kHz. One second
  order section cannot do better than about 0.3 dB on the worst
  bell whatever is done to it; the published fit used here gets
  0.8 to 1.2.
- The high cut's and the band pass's are far down their slopes,
  between 20 and 40 dB under, where a fitted section falls a little
  differently from an analog one. The steepest cuts add eight such
  sections up. Near the corner they are right.
- The notch's are wide notches (Q 0.3) near the top.

FabFilter says its zero latency mode is "nearly perfect, except for
a small deviation above 18 kHz" for a 15 kHz bell; neither it nor
Kirchhoff-EQ publishes a figure. On the bells people use this is in
that class. On the worst ones it is not, and what would close it is
written under "Where it is under".

## A band can be moved every sample

The five numbers a fitted section is usually written as cannot be
moved while sound goes through: the filter they make clicks, and
can blow up. Here every fitted section is turned into the state
variable filter the kit already has (`Svf`, the trapezoidal form
after Zavalishin and Simper), which has been shown to stay a filter
however it is moved (Wishnick, "Time-Varying Filters for Musical
Applications", 2014). Any pair of poles inside the circle is some
speed and damping of that filter, and its three outputs span every
numerator, so nothing is lost in the turning. That turning is the
kit's own sum, not a published one, and the tests under are what
hold it up.

A move is eased: each number of each section goes through two
smoothers of 3 ms, one after the other, so a move starts gently and
ends gently and is nearly all there in 20 ms. Asked for something
new on the way, it simply follows.

A filter that rings, swept a long way at once, carries its ringing
with it and is heard as a chirp, and one kind of filter has no half
way to another. So a band thrown more than an octave in one go, or
changed in kind, slope or side, is eased out to nothing where it
stands and eased in where it is going, about 35 ms each. A band
dragged or automated moves a little at a time and glides. A section
that comes in while sound is going starts as if that sound had
always been there, or it would ring at its own pitch as it came in.

What was measured:

- Four bands, every setting of each thrown somewhere else every
  50 ms under a 60 Hz note: what reaches the top of the spectrum is
  about 60 dB under full scale, and is the note itself changing level by
  tens of dB in milliseconds. With nothing eased the same throws
  put the top at full scale.
- A bell of Q 20 swept from 20 Hz to 20 kHz and back twenty times a
  second, set anew every sample, with its gain swinging 24 dB
  either way: bounded, at 44.1 and 96 kHz.
- Every corner of every setting at rates from 1 kHz to 768 kHz is a
  filter.

## Doubles

Everything a band keeps and every number it is made of is a double.
A 20 Hz bell, 12 dB up at Q 4, at 192 kHz, is where filters kept in
single numbers go wrong: the part of the numbers that says "20 Hz"
is a millionth of the whole. Three tones through that bell come out
within 140 dB of what the curve says they should, which is under
anything a sample going out can hold. Kirchhoff-EQ offers 117 bit
numbers on top of this; nothing measured here suggests they would
be heard.

## The curve drawn is the sound

`Eq::response(hz, part)` is what the equaliser does at a pitch to
the left, the right, the middle or the sides, in dB and in radians,
worked out from the very sections that run. Tones through seven
bands of every kind come out as loud as it says to a hundredth of a
dB. `eq_band_db` is one band's own curve.

## What it costs

On the daily run's machine, at 48 kHz, both sides:

| | of a core |
|---|---|
| One bell | 0.04% |
| Eight bells | 0.26% |
| Twenty-four bells | 0.80% |
| Two 24 dB cuts, two shelves, two bells | 0.23% |
| One bell set anew every sample | 0.80% |

Making a bell's sections takes about 110 ns, and a 96 dB cut's
about 400 ns, so a band set once a block costs nothing that can be
seen. A band set every sample costs twenty times a band at rest,
nearly all of it the making; a plugin that wants that for many
bands should ease its own settings and set less often.

## Where it is under

Against FabFilter Pro-Q 4 and Kirchhoff-EQ, plainly:

- **Accuracy at the top at 44.1 and 48 kHz**: the table above. What
  closes it is fitting poles and zeros together (a second order
  section can reach about 0.3 dB on the worst bell and 0.02 on a
  shelf), or running the bands at twice the rate, where everything
  is within 0.5 dB and bells within 0.04. Kirchhoff-EQ offers the
  second as a switch.
- **Phase**: only the phase a filter has anyway. No linear phase,
  and none that matches an analog equaliser's phase (Pro-Q's
  Natural Phase, Kirchhoff's Analog).
- **Dynamic bands**, and Pro-Q 4's bands that work on single
  pitches inside a band: none yet.
- **Slopes**: cuts in steps of 6 dB an octave to 96; shelves at 6
  or 12, with no width of their own. The leaders have any slope,
  to a brick wall, on every shape.
- **Shapes**: no level tilt across the whole spectrum, no flat
  topped bell, no bell whose width follows its gain, no models of
  old equalisers.
- **Bands**: 24, as Pro-Q; Kirchhoff-EQ has 32.
- **No analyser, no gain matching, no matching to another sound**:
  those come with its face.
- **Stereo only**: no surround.

## The inductor

The owner raised an equaliser built on an inductor that can be
leaned on as the kit's transformer can. It is not in this: the
leaders keep their clean equaliser free of anything that bends
(Kirchhoff-EQ's models of old units are, in its own words, their
linear parts only), and a band that bends cannot promise that the
curve drawn is the sound. It is a good piece for the kit on its
own and for daily plugins: a resonant band whose inductance follows
the transformer's core as the current through it rises (Moro and
McPherson, "Approximating Non-Linear Inductors Using Time-Variant
Linear Filters", 2015), so that pushed hard at the bottom it shifts
up, widens and adds harmonics. What that would not give is the way
the bands of a passive equaliser lean on one another, which is the
circuit and not the inductor, and needs the whole circuit modelled.
It is written down here to be built next to the transformer, not
inside the equaliser.

## Sources

- Martin Vicanek, "Matched Second Order Digital Filters", 2016:
  https://vicanek.de/articles/BiquadFits.pdf
- Martin Vicanek, "Matched Two-Pole Digital Shelving Filters":
  https://vicanek.de/articles/2poleShelvingFits.pdf
- Aaron Wishnick, "Time-Varying Filters for Musical Applications",
  DAFx-14.
- Andrew Simper, "Solving the Continuous SVF Equations Using
  Trapezoidal Integration and Equivalent Currents", 2013.
- FabFilter Pro-Q 4, processing modes:
  https://www.fabfilter.com/help/pro-q/using/processingmode
- Three-Body Technology Kirchhoff-EQ:
  https://www.threebodytech.com/en/products/kirchhoffeq
- ZL Equalizer 2 manual:
  https://zl-audio.github.io/plugins/zlequalizer2/manual/
