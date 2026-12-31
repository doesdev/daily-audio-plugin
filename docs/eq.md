# The equaliser

`kit_dsp::Eq` is the kit's equaliser: up to twenty-four bands, each a bell, a low or high shelf, a low or high cut, a notch, a band pass, a tilt or an all pass, on both sides of the sound or on the left, the right, the middle or the sides alone. This is why it is built as it is, what it was measured to do, and where it is under the best.

The owner asked for it on 4 December 2026: the kit used filters everywhere and had no equaliser, and what goes before and after the kit's reverb wants one. The research that set its scope compared FabFilter Pro-Q 4, Kirchhoff-EQ, ZL Equalizer 2, TDR Nova and a dozen more, and the papers they are built on.

## What is in it now, and what is not

This is the sound: the bands, their fitting, their easing, and the curve. Its face is `equaliser(ui)` in the page, and Kit EQ, Kit Room and Stillroom use it; what the picture shows of the sound is below ("The sound behind the curve"). The owner's order of 4 December is to drive the kit's equaliser through its stages before any plugin takes it: first the top put right (done, below), then bands that follow the sound's level (done, below), then linear phase (done, below). After those come the editor's sheet for it (drawn on the design canvas first), the cuts and the full equaliser before and after the room in Kit Room, and Kit EQ, the equaliser alone and free.

It becomes a tool in `scripts/benchmarks.js`'s `TOOLS` when it has settings a plugin can take and a sheet on the page; then the whole line-up is looked at again, as `docs/daily-run.md` says.

## Curves that keep their shape

A filter is usually made by the bilinear transform, which folds the whole of pitch, up to no limit, into what a sample rate can hold. The fold is gentle low down and severe near half the rate. A bell at 10 kHz at 44.1 kHz comes out narrower than asked on its upper side and as much as 3.8 dB off the curve an analog circuit would give (12 dB up, Q 1); a high shelf falls short; a high cut falls too fast. Every serious equaliser now fixes this, and says so.

Here each section is fitted to the analog curve, after Martin Vicanek ("Matched Second Order Digital Filters", 2016, and "Matched Two-Pole Digital Shelving Filters"). The poles go where the analog circuit's ringing would put them once sampled. The numerator is then solved, in closed form, so that the curve is right at chosen points: for a bell, at the bottom, at its peak, and level at its peak; for a cut, at the bottom or the top and at its corner; for a shelf, at the bottom, the top and two pitches between. First order sections (6 dB an octave) have pole and zero both solved, to be right at the bottom, the corner and the top.

A cut is made as the lift of the same size turned over, so a cut undoes a lift exactly: 9 dB up and 9 dB down at the same place is nothing, to a ten thousandth of a dB.

Under 0.003 radians a sample (23 Hz at 48 kHz, 92 Hz at 192 kHz) the usual way is already exact to the sixth place and the fitted way is taking small differences of large numbers, so the lowest sections are made the usual way.

### Putting the top right

A fitted section is right at the bottom, at its own pitch and nearly everywhere, and a little out toward half the rate: no second order section can follow an analog curve all the way there, and the best any one can do on the widest, tallest bell is about 0.3 dB. The first version of this stopped there, 1.2 dB out at worst.

What a band is out by is smooth, and much the same shape for every band: a lean at the very top. So what all the bands on one part of the sound are out by together is put right by one more second order section after them. It is found by least squares at twelve pitches up to 20 kHz, level at the bottom, done a few times over with each pass weighing by the last (Sanathanan and Koerner's way), with a small pull toward doing nothing that is made stronger only if the lightest gives no usable section. It costs one section however many bands there are, is eased like any band, and is worked out again at most every 64 samples while bands are moving.

Two fits were changed so that what is left is that one smooth lean and nothing else. A bell above 350 Hz is fitted at the bottom, at its peak and an octave under its peak, where Vicanek's is fitted at its peak alone and leaves a bell near the top out on its lower side too. A high cut section is fitted at the bottom, at its corner and half as high again, on its slope, and a 6 dB low cut to how it rises from the bottom and at its corner.

A high cut put high has a section more of its own. Its sharpest sections ring at the corner, and near half the rate their fits are out there in a way that is nothing like a lean: at 96 dB an octave and 14 kHz, 1.45 dB in the first 20 dB of the cut. So what all its sections together are out by round the corner is fitted, by the same least squares, with one more section, which is kept only if it brings the cut nearer at twice as many pitches as it was fitted at. That is 0.34 dB at 14 kHz, and half a dB at worst from 8 to 18 kHz. Making such a cut takes 6 microseconds where a cut lower down takes half of one.

A low cut put high was out in the same way, most where it rings: one of 12 dB an octave at 18 kHz with a Q of 2 was 1.4 dB from its analog self, and with a Q of 0.5 a whole dB. So a low cut above about 1.4 kHz has its pairs fitted at three pitches instead of two, for none of them, the first or all, by which leaves it nearest where it can still be heard. Both of those are now about 0.1. Making one takes 3 microseconds where it took a fifth of one, and running it costs what it did.

Putting the top right for the whole equaliser at once, with one section, is the kit's own way; nothing published was found that does it.

### How near

The furthest a band strays from its analog self, in dB, at any pitch up to 20 kHz where the analog curve is above 40 dB down. Each figure is the worst over 18 dB of gain either way, widths from Q 0.3 to 10, and every slope, by where the band is put.

At 44.1 kHz:

| | to 1 kHz | to 5 kHz | to 10 kHz | to 16 kHz |
|---|---|---|---|---|
| Bell | 0.02 | 0.05 | 0.06 | 0.24 |
| Shelf, 12 dB | 0.00 | 0.02 | 0.13 | 0.24 |
| Shelf and tilt, 6 dB | 0.02 | 0.09 | 0.27 | 0.36 |
| High cut | 0.74 | 1.29 | 1.99 | 0.84 |
| Low cut | 0.00 | 0.01 | 0.05 | 0.29 |
| Band pass | 1.15 | 1.42 | 0.62 | 0.97 |
| Notch | 0.00 | 0.03 | 0.25 | 0.95 |

Before the top was put right the same table read 1.19 for a bell, 0.50 for a shelf, 5.74 for a high cut, 2.51 for a low cut and 5.90 for a notch.

At 48 kHz a bell is within 0.10 dB wherever it is put. At 96 kHz a bell is within 0.01, and nothing strays more than 0.35 (the high cut); at 192 kHz everything is within 0.09.

Eight bells, shelves and tilts thrown anywhere at 44.1 kHz, forty times over, are together within 0.10 dB of their analog selves added up, at every pitch to 20 kHz.

### What twice the rate would buy

Measured on 5 December, for a render setting that was asked about. It has been built since: Kit EQ runs its bands so in a render. The same table with the bands run at 88.2 kHz, which is a 44.1 kHz session at twice its rate:

| | to 1 kHz | to 5 kHz | to 10 kHz | to 16 kHz |
|---|---|---|---|---|
| Bell | 0.00 | 0.02 | 0.02 | 0.02 |
| Shelf, 12 dB | 0.00 | 0.00 | 0.02 | 0.06 |
| Shelf and tilt, 6 dB | 0.01 | 0.02 | 0.08 | 0.18 |
| High cut | 0.41 | 0.31 | 0.13 | 0.06 |
| Low cut | 0.00 | 0.00 | 0.00 | 0.03 |
| Band pass | 0.37 | 0.08 | 0.04 | 0.04 |
| Notch | 0.00 | 0.01 | 0.01 | 0.08 |

So the bands themselves would be three to ten times nearer.

What it takes to get there was measured on 7 December, with the bands at twice the rate inside the kit's `Twice` (`cargo run --release -p kit-dsp --example eq_twice`). An earlier note here said an equaliser would lose its top through the oversampler's filters. That was wrong: only what the bands change goes through the filters, and the sound itself goes round them, late and whole. So what is lost above the filters' edge is the bands' doing, not the sound.

How far from the true curve a band near the top is, in dB, as it is and at twice the rate with a render's filter, in a 44.1 kHz session:

| | 10 kHz | 16 kHz | 18 kHz | 19 kHz | 20 kHz |
|---|---|---|---|---|---|
| High shelf, +6 at 8 kHz, as it is | 0.02 | 0.01 | 0.01 | 0.00 | 0.01 |
| at twice | 0.00 | 0.00 | 0.00 | 0.00 | 0.10 |
| Bell, +6 at 15 kHz, as it is | 0.06 | 0.05 | 0.02 | 0.00 | 0.06 |
| at twice | 0.00 | 0.00 | 0.00 | 0.00 | 0.05 |
| Bell, -9 at 18 kHz, as it is | 0.12 | 0.10 | 0.13 | 0.02 | 0.15 |
| at twice | 0.00 | 0.01 | 0.00 | 0.00 | 0.13 |
| High cut at 12 kHz, as it is | 0.07 | 0.06 | 0.09 | 0.04 | 0.11 |
| at twice | 0.00 | 0.00 | 0.00 | 0.00 | 0.03 |

At twice the rate the curve is the true one to 19 kHz, and at 20 kHz it is out by up to 0.13 dB, where the filter ends. In a 48 kHz session it is the true one all the way to 20 kHz, within 0.01 dB. It is late by 53 samples, 1.2 ms, which a host is told. And it costs, both sides, 0.35% of a core for one band where it was 0.08%, and 0.9% for eight where it was 0.34%: most of it the way up and back, which is paid once however many bands there are.

Kit EQ does this in a render set to Best, with the phase as filters, at 44.1 and 48 kHz: there the cost does not matter. In linear phase the curve is already as drawn to the top, and at 88.2 kHz and over it is near enough as it is. A band that listens to the sidechain hears each sample of it twice, which is not the sidechain taken to twice the rate; its level is read the same.

What the figures left over a quarter of a dB are:

- The high cut's and the band pass's are far down their slopes. A cut of 96 dB an octave falls 1 dB in a hundredth of an octave, so a curve a hair to one side reads as dB. Counted only where the analog cut is above 20 dB down, a high cut put anywhere from 8 to 18 kHz is within 0.20 dB at 24 dB an octave, 0.28 at 48 and 0.50 at 96; a band pass within 0.10 to 10 kHz.
- The notch's is a wide notch (Q 0.3) put above 10 kHz.

**And its phase.** The curve is fitted by its level alone, so how far each pitch is turned is only near what an analog equaliser would do. Over bells from Q 0.4 to 4 and 12 dB shelves, 12 dB either way and put anywhere from 300 Hz to 16 kHz, the most any strays is 16 degrees up to 10 kHz and 38 up to 20 kHz at 44.1 kHz, both for a shelf 12 dB down at 16 kHz: about 5 microseconds. A bell 6 dB up at 5 kHz is 3 degrees out at 10 kHz. At twice the rate it is 6 and 14, which is what a render at Best runs the bands at, by the bands alone and not measured through the way up and back.

A steep cut strays much further. It is many sections in a row, each a little out: 96 dB an octave put at 14 kHz is over two whole turns out by the time it is 40 dB down, at 44.1 kHz. That is what the next section is for.

**With an analog one's phase.** `Eq::analog(rate)` runs the same bands and puts right all that they are still out by, in level and in turn, with one filter of 129 taps after them. It is 64 samples late (`EQ_ANALOG_WAIT`), 1.5 ms at 44.1 kHz. What the bands are out by is smooth from one pitch to the next, which is why so short a filter holds it; the taps are least squares over the pitches up to 20 kHz, and past those it is let be anything, since at half the rate no filter can turn a pitch part of the way round.

- One shape at a time, bells, shelves, tilts, band passes, all passes and cuts to 96 dB an octave, put from 200 Hz to 17 kHz and heard every 500 Hz to 20 kHz where they are less than 30 dB down: within 1.7 degrees and 0.19 dB at 44.1, 48 and 96 kHz. The worst is a 96 dB an octave cut in its own fall.
- Eight bells, shelves and tilts thrown anywhere, forty times: within 0.02 degrees and 0.003 dB of their analog selves together, on both sides or on the middle and the sides.
- With bands on the left or right and on the middle or sides at once, they are put right as if those on a side came first. Where both are near the top and that is not how they stand, it is out: 0.1 degrees half the time, 2.2 in nine of ten, 9.7 and a decibel at worst.
- Further down than 40 dB what is out is let go, and by 80 it is left alone: following a cut to where nobody hears it bends what they do.
- A wall stays as it is made. Of the rest a wide notch near the top is furthest off: one of Q 0.7 at 18 kHz is 5 degrees and half a dB out beside it at 44.1 kHz.
- A band that follows the level is put right for where it was set. As it moves it is the filter it always was.
- While a band is moved the bands go first and the filter catches up in five to twenty ms. Four bands thrown anywhere every 50 ms leave the top no louder than as filters.
- It costs 0.27% of a core at 48 kHz and 0.7% at 96 while nothing moves, and with all 24 bands moved every block of 64 the longest takes 10% of its time at 48 kHz and 20% at 96, where the bands alone take 5 and 10.

A render at Best is then what was heard: there is nothing for twice the rate to put right but a band that has moved.

FabFilter says its zero latency mode is "nearly perfect, except for a small deviation above 18 kHz" for a 15 kHz bell; neither it nor Kirchhoff-EQ publishes a figure. A 15 kHz bell here, 12 dB up at Q 1, is within a tenth of a dB all the way to 20 kHz at 44.1 kHz, with no latency and while it can be moved every sample; ZL Equalizer 2's matched structures come with a warning not to automate them. So on bells, shelves and the low cut this is at least level with what the leaders say of themselves, and it is the only one of them that says how near in numbers.

## A band can be moved every sample

The five numbers a fitted section is usually written as cannot be moved while sound goes through: the filter they make clicks, and can blow up. Here every fitted section is turned into the state variable filter the kit already has (`Svf`, the trapezoidal form after Zavalishin and Simper), which has been shown to stay a filter however it is moved (Wishnick, "Time-Varying Filters for Musical Applications", 2014). Any pair of poles inside the circle is some speed and damping of that filter, and its three outputs span every numerator, so nothing is lost in the turning. That turning is the kit's own sum, not a published one, and the tests under are what hold it up.

A move is eased: each number of each section goes through two smoothers of 3 ms, one after the other, so a move starts gently and ends gently and is nearly all there in 20 ms. Asked for something new on the way, it simply follows.

A filter that rings, swept a long way at once, carries its ringing with it and is heard as a chirp, and one kind of filter has no half way to another. So a band thrown more than an octave in one go, or changed in kind, slope or side, is eased out to nothing where it stands and eased in where it is going, about 35 ms each. A band dragged or automated moves a little at a time and glides. A section that comes in while sound is going starts as if that sound had always been there, or it would ring at its own pitch as it came in.

What was measured:

- Four bands, every setting of each thrown somewhere else every 50 ms under a 60 Hz note: what reaches the top of the spectrum is about 60 dB under full scale, and is the note itself changing level by tens of dB in milliseconds. With nothing eased the same throws put the top at full scale.
- A bell of Q 20 swept from 20 Hz to 20 kHz and back twenty times a second, set anew every sample, with its gain swinging 24 dB either way: bounded, at 44.1 and 96 kHz.
- Every corner of every setting at rates from 1 kHz to 768 kHz is a filter.

## A wall

A cut can be a wall (`kit_dsp::EQ_WALL`; the Wall setting of `EqSet::Key` in front of what an effect follows, and of `kit::eq_mores` in the sound itself). It is an elliptic filter of the twelfth order: six sections, where the cut of 96 dB an octave has eight. What it keeps is flat to a hundredth of a dB as far as its corner, where it is 3 dB down as every other cut is, and 2.6 semitones past that it is 96 dB down and stays there. That is about 440 dB an octave.

| A note this far past the corner | 96 dB an octave | A wall |
| --- | --- | --- |
| Three semitones | 24 dB down | over 90 dB down |

What it costs is ringing at the corner, where a steep cut always has it. A note that starts at once comes up to half its power this long after it would have:

| Low cut at | Note over it | 96 dB an octave | A wall |
| --- | --- | --- | --- |
| 60 Hz | 1 semitone | 31 ms | 57 ms |
| 60 Hz | 4 semitones | 16 ms | 15 ms |
| 60 Hz | an octave | 2.9 ms | 1.0 ms |
| 120 Hz | 1 semitone | 16 ms | 28 ms |
| 120 Hz | 4 semitones | 8.2 ms | 7.6 ms |
| 1 kHz | 1 semitone | 1.9 ms | 3.4 ms |

So from four semitones in it is no later than the steepest slope, and it is later only for a note all but on the corner: put the corner a few semitones clear of what is to be followed. One of the sixteenth order was tried, 96 dB down in under a semitone. It rings for 200 turns of the corner in place of 57, which at 60 Hz is three seconds, so it is not offered.

It costs less than the 96 dB cut does, having two sections fewer: 38 to 53 ns a frame in front of what is followed at 48 kHz against 51 to 67, on the machine this was written on.

In the sound itself that ringing can be heard, on a drum most of all, so the foot of the page says how long it is while a wall is chosen: 60 dB down 57 turns of the corner after the sound has stopped, 57 ms at 1 kHz and 0.9 s at 60 Hz.

In linear phase it rings before the sound as well as after, and it is only as steep as the filter is long enough to be. A low cut at 48 kHz, by how far down it is three semitones past its corner:

| Length | 60 Hz | 125 Hz | 250 Hz | 500 Hz | 1 kHz |
|---|---|---|---|---|---|
| 20 ms | 9 dB | 17 dB | 27 dB | 62 dB | 85 dB |
| 40 ms | 16 dB | 27 dB | 62 dB | 85 dB | 99 dB |
| 85 ms | 30 dB | 66 dB | 85 dB | 99 dB | 97 dB |
| 170 ms | 62 dB | 85 dB | 99 dB | 97 dB | 97 dB |
| 340 ms | 89 dB | 99 dB | 97 dB | 97 dB | 97 dB |

A cut too low for its length also takes from what it should leave: at 20 ms one at 60 Hz has 3.6 dB off two semitones over its corner. The test asks for 80 dB from the pitch where each length has room for it.

## A bell that narrows with its gain

On many a console a bell is broad for a small move and sharp for a large one, so the same knob shapes a tone and takes out a ring. `EqBand::narrowing` is that for a band, off to begin with: its Q is what it is set to times the fourth root of (g squared + 2.4) over 38.4, where g is its gain in dB, up or down. That is as set at 6 dB, half of it by nought, 0.74 of it at 3, 1.40 times it at 12 and 2.20 at 30, with no corner as the gain goes through nought. One that follows the level goes by the end it goes furthest to, and is as wide as that all the way there: it does not narrow as it moves. A cut still undoes the lift, since only the size of the gain counts.

It is worked out before the band is made into a filter, so it costs nothing and every other thing about a bell is as it was, a flat top included. The number a person sets stays the number they set, and how narrow it has come to be is beside it. Pro-Q 4 has [one for each bell](https://www.fabfilter.com/help/pro-q/using/bandcontrols) too, and gives no figures; it also adds a little gain when a bell is very narrow, which ours does not.

## A slope between the sixes

A slope is any whole number of dB an octave from 6 to 96: a cut's, a shelf's, a tilt's, and from 12 to 48 a flat bell's. A Butterworth cut's power is one over one and pitch to twice its order, and only the filters it is made of ask for that order to be a whole number. At 27 dB an octave the order is four and a half, and the curve is that same formula at four and a half: 27 dB an octave in the end, 3 dB down at its corner, and flat before it.

What makes it is as many pairs of poles as there are twos in the order, to the nearest, each where a pair of that order would be. What is left over is half a pair at the most and is at no one pitch: it is spread thinly over all of them past the corner. How much of it lies under each pitch has a closed form (`kit/dsp/src/eq/between.rs`), so it is made as a ladder of up to nine small steps, a pole and a zero each, every one worth what is spread between two pitches and put where that has its middle. A cut's steps go 80 dB down, past which it falls by the nearest slope there is without them. A shelf is two such cuts a little apart, so its ladder is short. The sixes themselves are made as they always were, and are as cheap.

Measured from 10 Hz to 20 kHz where the analog curve is less than 20 dB down, over eleven slopes from 7 to 95, cuts with a Q of 0.5, 0.71 and 2, and gains of 12 either way, by where the band is put. In dB, at 44.1 kHz:

| | to 1 kHz | to 5 kHz | to 12 kHz | to 18 kHz |
|---|---|---|---|---|
| Low cut | 0.13 | 0.12 | 0.36 | 0.78 |
| High cut | 0.14 | 0.23 | 0.32 | 0.33 |
| Shelf and tilt | 0.06 | 0.11 | 0.18 | 0.17 |
| Bell with a flat top | 0.02 | 0.02 | 0.15 | 0.29 |

At 96 kHz nothing is over 0.20. The 0.78 is a low cut of 79 dB an octave at 18 kHz with a Q of 0.5. The tenth or so low down is the steps themselves; twice as many would halve it.

A band between costs its steps as well: at 48 kHz a low cut of 9 or 27 dB an octave takes 0.12% of a core where 12 takes 0.05 and 24 takes 0.06, and a high cut of 91 takes 0.36 where 96 takes 0.23. A slope that is changed is eased out and in as any change of slope is, so one dragged is a run of short crossings and not a glide.

The setting is a list of 91, 6 to 96. A host keeps a list as how far along it is, and each of the sixteen there were is exactly as far along the longer one, so a song, a preset and automation made before are where they were.

**Under 6.** A cut, a shelf or a tilt can be 1 to 5 dB an octave (`EqBand::gentle`): the same formula at an order under one. There is no pair of poles then, and no end: at 1 dB an octave a cut is still turning ten octaves from its pitch. So its nine steps go evenly over what is heard and 2.6 e-folds past either end of it, from 1.5 Hz to 270 kHz, and all of it is put level with the formula over 20 Hz to 20 kHz. It is within 0.15 dB of it there at every rate, wherever it is put to 18 kHz, and is 3 dB down at its pitch as every cut is. It has no corner, so nothing rings.

It is a setting of its own beside the slope's (`kit::eq_gentles`), how much gentler than 6, because five more at the foot of the slope's list would have moved every song's automation of it. The page has one number for the two, which goes by sixes to 6 and by ones under it.

**Coming in.** Until 30 December 2026 a band that was switched on or had its slope changed had each of its filters eased in from nothing by itself. For a bell that is one filter and is right. A cut between two sixes has some that lift a long way at the bottom and one that cuts it, and on the way in the lift was there before the cut: one of 7 dB an octave switched on at 20 Hz let a note at 60 Hz through eighteen times too loud for some milliseconds, and the sixes from 60 up to twice. Now the filters are as they will be from the first sample and the band is eased in and out as a whole, which for one filter is the same thing to the last bit. The most that a tone swells by is 1.3 times, over every shape and slope (tested).

## A bell with a flat top

A bell turns one pitch by all of its gain and its neighbours by less. A flat one (`EqBand::flat`, `kit_dsp::EQ_FLAT`) turns a stretch by the same. With v as Q times the pitch less one over the pitch, a bell's power is v squared and its gain over v squared and one over its gain; a flat one has v to the fourth, or as far as the sixteenth, in both places. So it is all of its gain in the middle and half of it, in dB, at the same two pitches as the bell, whatever its slope: Q means what it did, and steeper only makes the top flatter and the sides sharper. A steep bell in Pro-Q is the same kind of thing. The band's own slope is how steep, 12 to 48 dB an octave, a section for each six.

Its roots are a Butterworth filter's, each of which is two in pitch, one either side. Each section has its poles where the analog ones ring and its top fitted at the bottom and at two more pitches. High up a few pairs of pitches are tried and the nearest round the ring is kept, among them one that is always a filter. Measured over widths from 0.1 to 12 and slopes of 12, 18 and 48, up to 20 kHz: at a gain of 12, 0.04 dB from the analog one where it is put up to 1 kHz at 44.1 kHz, 0.13 up to 5, 0.24 up to 12 and 0.41 at 18; at 48 kHz 0.25 at the most and at 96 kHz 0.02. At a gain of 30 it is up to 1.1 dB out at 44.1 kHz and 1.6 at 48, both at 18 kHz. A cut is exactly what undoes the lift. Working one out anew costs what a shelf with a width of its own does, 23 microseconds at the most here.

## A notch and a band pass with steep sides

A notch takes one pitch away and a band pass keeps one, and the sides of either are 6 dB an octave far off: each is one filter. With steep sides (`EqBand::flat_at`, the same setting as a flat bell's) they are 12 to 48, one of the sixes. In the measure above, a notch's power is v to twice the order over one and that, and a band pass's one over the same: so each is 3 dB down at the same two pitches whatever its slope, and between those a band pass is flatter and a notch gone for longer. A section for each six, tuned either side of the pitch as a flat bell's are; every section of a notch has its zero at the notch's own pitch, so it is still nothing at all there.

It is a setting of its own because a notch in a project saved before may say any slope and has always been the one.

## A steep shelf

A shelf or a tilt goes to 96 dB an octave (`EqBand::steep`, `kit_dsp::EQ_STEEP`), here by sixes and in the next section by any. It is half its gain, in dB, at its pitch whatever its slope, as the shelves of 6 and 12 are, and level sooner either side the steeper it is: at 48 all of a gain of 6 is there two thirds of an octave past its pitch, to a hundredth of a dB. As a power it is a Butterworth filter's, which comes to so many 12 dB an octave shelves at one pitch, each with an even share of the gain and a bend as wide as one pair of that filter's poles, and one of 6 more where the number of sixes is odd. So each is the shelf with a width of its own, below, held nearer since what each is out by adds up, and the sharpest fitted round its bend as well. What is left at the top is put right as every band's is, but only where that is nearer: what a steep one put high is out by can be a ripple, which a section made to follow a few pitches of it makes worse.

Measured from 10 Hz to 20 kHz over shelves both ways and tilts, up and down, at slopes of 18, 24, 30, 48 and 96: at a gain of 12, 0.01 dB from the analog one where it is put up to 1 kHz, 0.04 up to 5, 0.11 up to 12 and 0.21 at 18, at 44.1 and 48 kHz, and 0.09 at 96. At a gain of 30 it is up to 0.41 dB out. A cut is exactly what undoes the lift. Working one out anew costs 7 microseconds at 24 dB an octave and 24 at 96, and 24 bands of 48 dB an octave run in 2.4% of a core at 48 kHz.

Before there were steeper ones a shelf whose slope said 24 was one of 12, and a project may have been saved so. So whether shelves are as steep as they say is a setting of its own (`kit::eq_steep`), one for the whole equaliser, off until a slope past 12 is chosen for a shelf on the page. That switches it on, and sets any other shelf that was held to the 12 it was, in the same step, so only the one chosen moves. One still held says so at the foot.

## A straight tilt, and a shelf's own width

A tilt was a shelf and its cut turned about one pitch: level a few octaves either side of it. A straight one (`kit_dsp::EQ_STRAIGHT`) is a line, a fifth of its gain for every octave, over the whole range of hearing. No filter has such a slope, so it is twelve first order steps in a row, two to a section, evenly spread by pitch from 4 Hz to 60 kHz, each a pole and a zero as far apart as the line is steep, and the whole put at its level at the tilt's own pitch. It is level under 10 Hz. Measured from 20 Hz to 20 kHz at every rate from 44.1 kHz, it is within 0.04 dB of the line at a gain of 3, 0.12 at 10 and 0.37 at 30.

A 12 dB an octave shelf has one more number, how narrow its bend is (`EQ_SHAPED`, 0.2 to 2). At 0.71 it is the shelf it always was, to the last bit. Lower it slides, higher it steps, with a dip before it and a rise after. It is fitted to its analog curve at sixteen pitches, starting from the usual shelf and pulled no further from it than it takes to come within a twentieth of a dB. Over every width and 18 dB either way, one put anywhere to 1 kHz is within 0.07 dB of analog to 20 kHz at 44.1 kHz, one at 5 kHz within 0.32 and one anywhere to 16 kHz within 0.36; at 96 kHz the worst is 0.17.

Each is a setting of its own beside the band's others (`kit::eq_mores`, `EqBand::with`), and not a new choice in the list of shapes or slopes: a host keeps a list as how far along it is, and a choice more would move every one that was saved.

## Old units' curves

A low or a high shelf can be one of an old circuit's: a passive equaliser of 1951 and after, which has bells as well, a tone control in an amplifier's feedback, a mixing console's of about 1970, which has a bell as well, a later console's, whose bell and shelves come in two kinds by a switch, the first of those tone controls as Baxandall published it in 1952, a mastering equaliser's whose top shelf only lifts, the first parametric's of about 1972, or a whole console channel's of the same year, which has a cut at each end as well. It is the linear half of each, as Kirchhoff-EQ's thirty-two are in its own words, and bends nothing. The kit has its valve and its cores for that.

What sets such a shelf apart is what moves as its gain does. Worked through from the parts, every single knob of the first two circuits is a shelf of 6 dB an octave, exactly, and exactly the one the kit had: what differs is where it turns, which goes by its gain. So the curve is one a person could always have made with a clean shelf, by moving its pitch each time its gain moved. What no single band could make is a passive equaliser with its lift and its cut turned up at once, and the console's low shelf.

**Passive.** A dial's pitch is where most of the gain is there already, and a little gain reaches further than a lot. A low lift of 6 dB is at half of that 7.6 times above its dial, and one of 16 at 2.6 times. The real one's capacitors go up as its dial goes down, so one constant for the lift and one for the cut do for every pitch, and here the pitch is any. Its circuit is 10k before, 1k across, and a cut of up to 100k; the capacitors are the mean of what fits a unit's own curves as measured at 30, 60 and 100 Hz. **Width** over 0.71 on a low shelf that lifts turns that unit's cut up as well, by its square and in step with the gain: the bottom still comes up and there is a dip past it, 6 dB deep at the most for a gain of 12. The real one has no high shelf that lifts, only a cut; here it is that cut the other way up. It has no more than about 18 dB to give, and past that what is before it is made larger so that the shelf goes on to 30.

**Passive, a bell.** Two units made these, and a studio had them one over the other: the shelves' own unit has a high boost, a coil and a capacitor in a row with a Bandwidth knob between them, and its fellow for the middle has two lifts and a dip. Each is a plain bell, exactly, whose width is what the knobs make it (`kit/dsp/src/eq/coils.rs`). A lift is a knob of 10k with the coil hung from its slider. In the middle of its turn the whole knob is in the coil's way, and at either end little of it is, so a lift is **narrow at a little, broad about half way and narrow again all the way up**: at 5 kHz and a Width of 1, 1.7 at 1 dB, 0.84 at 10 and 1 at the most it has. A dip has no such knob: it is broad from the start and closes in past 6 dB. **Width** is how narrow the bell is with the knob all the way round, which is what the unit's Bandwidth knob sets, and the pitch is any.

Where the numbers are from. The circuit is off published drawings of both units (Gyraf Audio's, traced from the units and not the maker's). The high boost is held against a unit as measured, fourteen curves over seven places at both ends of its Bandwidth knob: within 0.59 dB at the furthest, and the wire of its coil, the reach of the knob and how much each place's coil holds are fitted to those fourteen together. **No measured unit was found for the middle one.** Its drawing gives the parts, and the wire of its coils is set so that each knob gives the 10 dB its panel says. A lift under 1 kHz is the middle unit's, one from 3 kHz the high boost, and between them it goes over from one to the other by pitch. The middle unit's own second lift, 1.5 to 5 kHz, is not told apart from the high boost there. The most the parts give is about 18 dB, and past that what is before them is made larger, as for the shelf.

**Feedback.** The other way about: where the shelf leaves the sound alone stays within an octave however far it is turned, and more gain is found further out. For the low one that is 2√G / (1 + G) times its pitch, whatever its parts; the high one has the low one's resistors beside it. The analysis we worked from gives no values, so those are ours: a 100k knob with 58k beside it. Half or twice that moves the high shelf by a quarter of a dB at the most at a gain of 6, and up to 0.9 at 12. No unit's measured curves have been held against this one.

**Console.** A Neve 1073's three bands, each an amplifier with a knob bridging what goes in and what comes out, and the high pass before them.

- **The bell** is a coil and a capacitor from the knob's slider. It is a plain bell, exactly, and its width is what the knob makes it: the knob is in the coil's way, and so is what the amplifier has beside it, in step with the gain. At 4.8 kHz it is 3.0 octaves wide at half its gain for 3 dB and 1.8 for 18, up or down alike. As a Q it hardly moves under 6 dB and is 1.8 times as narrow at 18, where **Narrows with gain** goes on widening to nothing. How wide it starts goes by the switch, since each place has another coil and capacitor: a Q of 0.26 at 360 Hz to 3.2 kHz, 0.4 at 4.8 and 0.57 at 7.2, and evenly between those here, where the pitch is any.
- **The low shelf** has the switch's capacitor either side of the knob, and one more between them that goes to the slider. It swells before it turns, up to 3 dB over its gain at the 35 Hz place cut all the way and 2 lifted, and dips 0.4 to 1.4 dB past it. It is of the fourth order, because the high shelf's knob is on the same amplifier, has no switch to take it out, and is what brings the low one back to nothing: with that left out it was 12 dB wrong at 400 Hz. So the high one is in it, in the middle. The switch's capacitors do not go up as its pitch goes down (200 nF at 35 Hz, 100, 47, and 15 at 220), so its shape is another at each place. Here it is evenly between them, and past them the shape at the end, moved. **It lifts less than it cuts**: its amplifier loses 8.4% of what each end of the knob sends, so a knob all the way up is 15 dB and all the way down 18, where the parts by themselves say 19 for both. A cut is so not quite the lift turned over, by up to 1.8 dB on the way. That one number is fitted to a unit as measured and is not off a drawing.
- **The high shelf** has one place, 12 kHz, and here any. It is half its gain at 4.2 kHz turned all the way up and at 2.0 turned a little, and dips before it rises, 0.4 dB for a gain of 3 and 1.8 for 22. The low one is switched out in it, and it wants none of what the amplifier loses, going by the same unit. That leaves one resistor and capacitor behind, which would make it two filters: it is held to one, within 0.05 dB.

- **The low cut** is the desk's high pass: a coil between two capacitors, with resistors before and after, 18 dB an octave. Its switch has another coil and capacitors at each place (50, 80, 160 and 300 Hz), so how much it rises past its corner is each place's own: none at 80, a third of a dB at 300. Here it is evenly between them, and past them the shape at the end, moved. It says the pitch the desk's switch does, which is not where it is 3 dB down: that is at 37, 61, 130 and 262 Hz. It has no slope, ring or gain to set. The capacitors and coils are as drawn. What feeds it (1.44k, where the drawing has 1.2k), what it feeds (4.62k for 5.1k) and the coil's wire (270 ohms for each root of a henry) are fitted to a unit as measured, three numbers for all four places.

- **The two shelves lean on each other**, since what each sends is added in one amplifier and not gone through in turn. The largest part of it is the switch: with the low shelf in and not turned at all, a high one that lifts is up to 2 dB further up round 1 kHz than with it out, and one that cuts as much further down. With the low one turned all the way that is less, half a dB at 60 Hz and up to 1.5 at 220, and under 200 Hz it is a third of a dB or less the other way. Here the first console low shelf and the first console high shelf that are on, on one part of the sound, are on one desk (`eq_lean`). What they come to together is exact, at the desk's pitches and with each one's half of the circuit moved with its pitch at any other. The low band carries it, so a low one with a gain of 0 is not nothing while there is a high one, which is so on the desk, and the high one is one filter still and follows the level. It leans by where it was set and not by where it has moved to.

Gain is what each has at its far end, so the low one's swell is over what it says. The parts give 19 dB for the bell, 15 up and 18 down for the low shelf, and 22 for the high, and past that what is in the way is made smaller, or the amplifier given more, so that each goes on to 30.

Where the parts are from: the values were read off the maker's board drawings (BA205 and BA211) by the author of an open model of the unit, who lists them, says which are estimates, and measured no unit. We took the values and none of the code, which has no licence, and have not seen the drawings. The estimates are the coils' own wire and the inductance of the larger one's taps, worked from the pitches they are for. Half as much wire again is a width 5% another at the most. Our own working comes to that author's three figures for a knob all the way up within 0.1 dB. That is two readings of one list. What was measured is next.

**Against one as measured.** A review of the maker's own later one of these (Sound On Sound, on the 1073N) prints an audio analyser's chart of it with every band all the way up and down and each place of its high pass. Read off that chart, to about a tenth of a dB, less what the whole path does with nothing turned, and each knob taken to go as far as that unit's does:

| | furthest out |
|---|---|
| Low shelf, up, 35 to 220 Hz | 0.47 dB |
| Low shelf, down | 0.47 dB |
| High shelf, up and down | 0.18 dB |
| Bell, six places | 0.54 dB, at 1.6 kHz |
| Low cut, to 29 dB down | 0.32 dB |

Before the amplifier's loss was put in, the low shelf's lifts were up to 1.4 dB out. The bells are put where that unit's tops are, 3 to 6% from what its switch says at three places. Any one place of the low cut worked out from the other three is within half a dB. Another maker's unit of the same drawing (a BAE 1073MPF, swept by Production Expert), whose cut is steeper and rises more, comes out within 0.4 dB with the same coil, wire and load, and only what feeds it another. That is one hardware unit for the shelves and bells and two for the cut, none of them of the time, and their pictures: nobody here has had one on a bench. A test holds each figure.

**A later console, switched one way or the other: Steady and Broad.** Solid State Logic's bells and shelves of the 1980s and after, which its makers and its users call E and G: bells whose width stays what it was at every gain, and ones that are broad until they are turned a long way, alike all the way round. No drawing of the circuit was found, so **this one is worked back from the maker's own chart** of the two (the X-Rack Stereo EQ's manual, where it is drawn as lines and reads to a hundredth of a dB). It is one gain knob from what goes in to what comes out, whose slider goes through the band's filter and back to the amplifier the two meet at. With nothing on the slider but the filter, how wide the bell is at its top and at its bottom adds up to the same at every gain, which is Broad. With the slider loaded, by about a twelfth of the knob, the bell keeps its width, which is Steady. That one load is all there is between them.

| Off the chart | furthest out |
|---|---|
| Ten bells, 6 to 21 dB up and down, one width and one pitch for all | 0.36 dB |
| High shelf all the way up and down, both kinds, at the lower place | 0.16 dB |
| The same at the higher place | 0.51 dB |

- **Its bells** have a Width, which is their filter's own: how narrow the bell is all the way round. At a Q of 2.55 a Steady one is 1.3 octaves wide at half its gain for 3 dB and 1.6 for 12, and a Broad one 3.0 and 2.6. All the way round, at 21 dB, they are one bell.
- **Its shelves** are 6 dB an octave, and Steady's only turn. Broad's go through a second filter of the first order a good way under, so they dip before they rise: 0.2 dB for a gain of 3, 0.7 for 9 and 1.8 for 20.
- **What the chart does not show, and is taken as read here:** a shelf at less than all of its gain, where the knob is taken to be loaded for both kinds; the low shelf, which is the high one mirrored; and that the pitch is where a Steady shelf is 3 dB short of all it does, turned all the way. Its low cut is left out, for want of a figure. A knob gives 21 dB in a bell and 20 in a shelf, and past that its filter gives more.

**The first tone control: Sliding.** The article Baxandall published his in, in Wireless World of October 1952, gives every part of it and a chart of it as he measured it, each curve marked with how far its knob was from the middle. **Feedback** is what later ones came down to, one capacitor to a knob. His has two at the bass knob and a middle to the treble one that is earthed, and does two things nothing else here does.

- **The bass crosses over.** Turned part of the way it lifts the bottom and takes a little off past it, 0.9 dB at a gain of 13, and turned all the way it only lifts. He says of it that it "may seem surprising at first, but it is quite genuine". A low shelf's pitch is where it is at half its gain turned all the way, 112 Hz with his parts.
- **The treble slides.** What it lifts has no level to come to in the range he drew. Turned down it is not less of the same lift but the same lift further up, out of hearing in the end. So a high shelf's gain is what it does at its pitch, and it goes on from there: 6 dB at 8 kHz is about 10 at 16. His parts make that pitch 15.3 kHz, as far as he drew it, and that is where it is most itself. Set low it does a great deal over its pitch, since even a little turn of his knob has 14 dB to give far enough up: 3 dB at 2 kHz is 11 at 15. The curve says so.
- **How near.** The whole of his circuit with an amplifier that has gain to spare, solved node by node, is within 1.2 dB of his chart at sixty places and 0.45 rms, with nothing fitted. The chart is a scan of a hand's drawing, his parts were within 5%, and he had a valve and a capacitor or two more in the way, whose own fall at the bottom is in it. Our law is within 0.001 dB of the circuit for the bass and 0.12 for the treble, where the bass half still has a hand in the lowest of it. What comes before it is taken to be the 10k he gives as the most.

**One that only lifts: Lifting.** The Maag EQ4's Air Band is a high shelf that can be turned up and not down, at one of six places to 40 kHz, and Sound On Sound's review of a module of it (October 2016) has an analyser's charts of that shelf at all six places, all the way up and at 4 on its dial, of its five other bands both ways, and of one bell at ten places of its knob. Read off those at every place at once:

- **The shelf** is 6 dB an octave, by a turn that stays where it is while the gain grows: what it adds comes through one capacitor and meets the sound in an amplifier. So more of it reaches further down, as with a passive equaliser's low lift, and it is never steep. The turn is at 0.765 of what the switch says at the first four places, all four within 2 in a hundred, and the last two are 9 and 13 in a hundred higher, which is a switch's parts and not the curve: here every pitch has the first four's. All twelve curves are within 0.16 dB of the law with each place's own turn (two channels' worth of lines read off a picture, so about what can be read), and within 0.25 with ours.
- **A cut** it has not. It has another high shelf that goes both ways, and that one's cut is the same shelf the other way up with its turn at what its dial says, so a cut here is that, within 0.1 dB of the chart. The Curve could have refused to cut; a shelf that goes dead under nought is worse to use than one that says what it is.
- **Its bells** have one filter, a Q of 0.49, whichever way the knob goes and however far, so they are three octaves wide lifting and narrower cutting: within 0.2 dB of the chart at the four gains tested. There is no width to set. It says 160 Hz and is at 154.
- **Left out:** the whole unit gets louder as any knob goes up, by 4 dB at the most, and a little quieter for a cut. That is level and no curve, and Auto gain and Match are what level is for. So is its fall at both ends of hearing and its ripple of 0.2 dB.

**The first parametric: Opened.** The equaliser the word was made for: Massenburg's paper of 1972 on it, and the technical manual of the console module that came of it (ITI's MEP-130, 1976), which has the drawing, the parts list and the maker's own chart of its shelves. The Sontec units came after it by the same hands.

- **How a band works.** Two resistors and two capacitors make a notch, an amplifier turns it inside out into a peak of 55 to 58 dB, and how much of that goes round again is the Shape knob. Gain is outside all of it, so a bell has one width at any gain, up or down, which was the point of it. Here Width is that filter's Q.
- **How it is a shelf.** It has no filter for one. With Shape all the way round a switch puts 220k in a row with one of the two resistors, or takes the other one's knob out, and that opens the bell out on one side: under 5 Hz for the low band and over 36 kHz for the high one. What is left where it can be heard is a shelf of 6 dB an octave whose turn does not move with its gain.
- **How near.** The circuit solved node by node is within 0.17 dB of the maker's chart, at both ends of the low band's dial and the top of the high one's, with four numbers found from it: how much goes round again, how much is added, and the two capacitors that the parts list says are chosen as each unit is tested. A check that was not fitted: those parts put the ends of the two dials at 14.4 to 917 Hz and 394 to 26,600, and the drawing says 15 to 800 and 420 to 25,600. Our law is within 0.01 dB of the circuit.
- **Two things in the drawing are taken the other way round.** The capacitors and the switches it gives the low and high bands only work, and only agree with its chart, if the two bands' labels are changed over. As printed the low band would want a capacitor of 100 microfarads and its switch would make the bell narrower.
- **Left out:** what a band leaves at its flat end, 0.9 dB with 12 dB of shelf, which is level.
- **The chart is a scan** and most of its lines are gone: 21 points of three curves are what it is held to. One more of the low band's, at 1560 Hz, is 0.5 dB off and was taken for a blot, and the high band's other curve has two points left, which are at neither end of its dial and say nothing.

The two are one idea met twice: over nought, Lifting's high shelf is Opened's with its dial a little further up. What each has that the other has not is the bell, the low shelf and what a cut does.

**A whole console channel: Channel.** The Neve 1081 of 1972, from its maker's technical manual: the circuit of the whole module, its amplifiers and its followers, each of its switches, and a typed parts list that agrees with the drawings. No chart comes into it. A maker's chart is a smooth line through what the drawing says, so here the drawing solved is the evidence, and there is no measured unit to set it beside.

- **Its shelves** are an amplifier with a knob between what goes in and what comes out, as the older console's high one is, for both ends here. So both dip a little on their way up, 0.5 dB for 6 of lift and 0.85 for 12, and a high one has nearly all of its gain at its Frequency and reaches well under it.
- **Its switch from shelf to peak** adds one capacitor: between the two ends of the knob for the treble, and in a row with its slider for the bass. The shelf comes back down past its top, slowly and by 6 dB an octave, as a broad hump that is steeper on the side it rises from than a bell of the same width. Nothing else here draws that: the nearest of ours is 1.1 to 1.5 dB off. The shelf's Width is how much of that capacitor there is, by its square, from none at 0.71 to all of it at 2; between is ours, and the unit has only the two ends.
- **The handbook and the drawing do not agree about cuts.** It says the peak is for lifts alone. The circuit has it alike both ways, and so has this.
- **Its bells** are a coil and a capacitor on the knob's slider, so each is broader turned part of the way and narrowest all the way round. The switch for how wide they are is a resistor in a row with the coil, and that is in the way of the gain too: the broad one can lift 11.7 dB and the narrow one 18. Width here is that resistor, through both of its places (0.46 and 0.79) and what is between. Past what the broad one can lift, less of it is in the way and the bell narrows. Set narrower than the switch goes, it is another coil. The twenty places of the two bands' switches hold their coils at 7.1 to 12.9 thousand ohms, and one mean of those stands for all.
- **Its cuts** are a pair of poles and one more, 18 dB an octave, with resistors of their own at each place of each switch. The low one is a clean 18 dB cut with a Q of 0.6 set a tenth lower, within 0.04 dB; the high one lifts 0.06 dB before it falls and is up to 0.44 dB from any clean cut of ours. Between two places every part is evenly between theirs, and past the last it is as the last.
- **How near.** The boards solved node by node are within 0.001 dB of its shelves and peaks at all ten places and seven turns of the knob, and 0.004 of its bells at both places. The high cut is within 0.004. The low one is within 0.1 until it is 3 dB down and 0.35 at 23 dB down: the capacitors between its amplifiers do a little of their own at 1 to 4 Hz, which is no part of a cut and is left out.
- **Which drawing.** The handbook has the presence bands' resistors for a later special order as well, with more lift. These are the standard ones.
- **Left out:** what its transformers and its amplifiers add when driven, and that all its bands share a sound: each is a band by itself here.

**A stepped mastering equaliser needs no curve of its own.** The Dangerous BAX's manual has an analyser's chart of its shelves all the way up and down at every place of both switches, and of its high cut at each. Sixteen each way, every one is a clean shelf of 6 dB an octave within 0.15 dB, and the cut a clean one of 12 dB at a Q of 0.7, within 0.1 dB at the places tested. What it says on its panel for the highs is where they have half of their gain, as here, and for the lows about half that pitch. So the clean band is that unit, its steps are numbers here that can be typed, and there is a preset with its two shelves.

How near, in three steps. The laws are held against the whole of each circuit solved node by node, by a test that shares no line with them: within 0.01 dB for the passive one, 0.03 for the tone control, 0.001 for the later console, 0.001 and 0.12 for the first tone control's bass and treble, 0.01 for the first parametric, 0.004 for the channel but for its low cut (above), and for the console 0.001 for the low shelf and 0.002 for the two together, 0.02 for the bell, 0.05 for the high shelf and 0.001 for the low cut. The passive one is held against the unit as measured, at three pitches of its dial, lifts and cuts: within 0.8 dB, and 0.3 as a rule. And the filter is held against the law, 10 Hz to 20 kHz, gains to 30 dB either way. In dB:

| | to 5 kHz | to 12 kHz | to 18 kHz |
|---|---|---|---|
| Set at 1 kHz or under, 44.1 kHz | 0.14 | 0.22 | 0.20 |
| Set over it, 44.1 kHz | 0.37 | 0.33 | 0.19 |
| Set at 1 kHz or under, 96 kHz | 0.04 | 0.04 | 0.05 |
| Set over it, 96 kHz | 0.26 | 0.35 | 0.23 |

Those are the passive one's, Feedback's and the console's. The later console's are within 0.24 dB of their law set at 1 kHz or under and 0.4 over it, at 44.1, 48 and 96 kHz to 18 kHz. The first tone control's are within 0.45 for a gain to 20 dB, 0.21 to 12 of them set low, and 0.83 past 15 kHz for one of 30, since its treble has no top to be fitted to; at 96 kHz 0.3. The one that only lifts and the first parametric are within 0.2 dB of theirs set at 1 kHz or under and 0.45 over it, for gains to 30, at 44.1, 48 and 96 kHz to 18 kHz. The channel's are within 0.16 dB set at 300 Hz or under and 0.6 over it, the furthest being a whole treble peak at 12 kHz, half way up its side, at 44.1 kHz; at 96 it is 0.04, for gains to 20.

The console's low cut is within 0.041 dB of its law over its first 30 dB, at 44.1, 48 and 96 kHz, put anywhere to 16 kHz, and 0.006 under 1 kHz. The low shelf that leans on a high one is within 0.2 dB of the law at 44.1 kHz and 0.04 at 96 at the desk's own pitches, and 1.2 and 0.3 anywhere from 10 Hz to 21 kHz with 30 dB of each.

Each is one section but the console's low shelf, which is two, or four where it leans, its low cut, which is two, and the channel's peaks and cuts, which are two. So each but that follows the level as a clean band does, along the circuit's own law, and all have an analog equaliser's phase where that is asked for. One with both knobs up takes 4 to 7 microseconds to work out, the console's shelves up to 10, the channel's peaks 15 and a low one that leans under 30, where a clean one takes a fifth of one, when it is set and not as it plays.

What is left out, and why. **A bell of the feedback kind**: worked through, it is an ordinary bell at another width, and no unit or drawing was found that says how that width moves. The passive kind was left out here too until 31 December 2026, for the same reason, and that was wrong: each of its bells is an ordinary one, but how the width moves with the gain is what the unit is. **Two passive bands leaning on each other**, as in one box: they are two bands here that do not. **What a console's coils and transformers do when driven**, which Yoke EQ's are for. And nobody has set any of it beside a real one but by the published measurements of each: Feedback alone is held to its circuit and no unit. **The later unit of the first parametric's makers**, whose shelves are bands of their own: its drawing is on a forum behind a login and no chart of one was found, so what is known of it here is what two makers' models do (below).

## Bands that follow the level

A bell, a shelf or a tilt can be dynamic (`EqBand::dynamic`, an `EqDynamic`): its gain moves away from where it was set as the sound gets loud where the band is listening, and comes back.

- **Threshold** is the level where it starts to move, in dB against full scale, a steady tone reading its peak. **Range** is how far the gain moves at most and which way: down turns the band down as the sound gets louder, up turns it up. **Reach** is how many dB past the threshold the level is when all of the range has been moved, and the gain is eased into and out of that stretch, so there is no corner at either end. There is no ratio to work out: the three numbers are what happens.
- **The level it hears** is a mark on the threshold's line, in the threshold's own terms (`Eq::heard_db`): against the whole sound for a relative band, the key's for a keyed one, and the loudest pitch in it for one that goes by what stands out. A band whose threshold is put half its reach under the mark moves by half its range, within 0.3 dB (tested, as filters and in linear phase). The audio thread says it once a block, for one band, only while an editor shows that band's level.
- **Against the whole sound** is against what goes in, before any band has moved it, in linear phase as with filters. Until 28 December 2026 linear phase measured what came out, so a band that turned the sound down heard the whole fall and turned it down further.
- **Finding a threshold** is a press of the button beside its name. For six seconds of sound the page keeps what the band hears, the loudest in each thirtieth of a second, and leaves silence out. Then Threshold goes a reach under the loudest twentieth of it, so that moves the band all of its range, but never under the middle one, so the usual level does not move it at all (`eqFound`). For a band that moves **under** it is the quietest twentieth, the other way about. Range and Reach are left as they are, and it is one step to undo. The rule is ours: no leader says what theirs is.
- **A threshold that goes on finding itself** (`EqDynamic::finds`, kept in `finds.rs`) is the same rule kept up. The loudest in each thirtieth of a second is counted by the dB, and what was counted is forgotten to a third every 5 seconds of sound, so the loudest twentieth is noticed within a quarter of a second or so when a sound gets louder and let go of in about 15 when it gets quieter. Silence counts for nothing and leaves it where it was. It moves nothing until it has heard half a second, and then glides, over 0.3 s. A take turned down 24 dB is turned as much as it was (tested, as filters, in linear phase and for a band that goes by what stands out), where a fixed threshold stops doing anything. A sound that never changes is at its threshold and is let be. What it does depends so on what came before: a render from the middle of a song starts knowing nothing, and is as it was played after some seconds. FabFilter's and ZL's both go on following, and neither says how fast. They have not been set side by side with ours. All 24 bands finding theirs take 0.1 points more of a core at 48 kHz and 0.3 at 96, where the bands themselves take 6.7 and 13.4 (`what_finding_a_threshold_costs`). Kit EQ has it; Kit Room and Stillroom have the plain bands, with none of what Kit EQ adds to them.
- **Attack** and **release** are how fast it moves away and comes back, in ms.
- **Below** turns it round: the gain moves as the level falls under the threshold. That is bringing up what is quiet, or closing down what has died away.
- **Relative** takes the level against the whole sound's (over 50 ms), so 0 dB is a band as loud as everything together. The band then does the same to a loud take and a quiet one, and to the chorus and the verse, which a fixed threshold never does.
- **Keyed** listens to a second sound given to `next_keyed`: the kick ducking the bass's bottom, and nothing else of it.
- **Elsewhere, and on another part** (`EqBand::ears`, by `kit::eq_ears`): with `listen_hz` a band of any shape listens round that pitch, `listen_q` is how narrowly, and `listen_place` is the part of the sound or of the key, whichever part the band works on. A tone at the pitch reads its own level at any width, to 0.3 dB, and how wide the band itself is changes nothing of what it hears. The same in linear phase.
- **How much of the whole sound** a relative band goes by is `share`: what is taken off its level is that much of the whole sound's, in dB. A take 20 dB down is heard as 20 dB down at nought, 10 at a half and none at all of it, within 0.1 dB.
- **What it goes by can be heard** (`Eq::hear_ear`): the sound or the key as it came in, through one filter as wide as what the band listens through, on the part it listens to. The page asks for it while its **Hears** view is open.
- It listens to its own part of the spectrum: a bell round its pitch, as wide as itself, through two filters in a row so that a loud sound far from the band is 12 dB an octave down and not 6; a low shelf to what is under its pitch and a high shelf to what is over. **Listen** points it at another pitch instead.

A dynamic band is not made anew every sample, which costs half a percent of a core a band, and it is not the cheap form either (the sound plus some of a band pass of it), whose curve is a different shape from the band that was set and lopsided between lift and cut. It is made at seventeen gains across its range, with the same fitting as any band, and run as whichever two it is between, mixed. Held anywhere in its range it is within 0.06 dB of the same band set to that gain outright, at every pitch, and nearer for a narrower range. So what is drawn at the gain it has moved to (`Eq::moved_db` says how far) is what is heard, and it adds no latency.

That is so of every slope, a flat top, a straight tilt and a console's low shelf too, which are several filters in a row: each of them has its own seventeen and all are moved as one. For that a band is made of as many filters wherever it stands as it needs at the furthest gain it goes to, where one that stands still between two sixes has a rung less the smaller its gain. They are as near as the rest, 0.06 dB, and 0.12 at the most for a slope between two sixes or a straight tilt that goes 30 dB. At the top of hearing they are within the same 0.15 dB of the analog curve of the gain moved to (0.17 for a straight tilt), and in linear phase as near as any that moves, but for a straight tilt: 0.06 dB at a range of 12 and 0.64 at 24.

Making one at all seventeen takes up to half a millisecond, which is most of a block of 64, and every band may be changed in the same one. So such a band is made a step at a time, every 16 samples at 48 kHz and in turn with any others that wait, and goes on as it was until it is done: 6 ms for one, a seventh of a second for twenty-four at once. Its threshold and its times are heard at once, and a render begins with all of it made. Running, one of 96 dB an octave takes a quarter of a percent of a core more than a bell.

How sudden what it hears is can count as well (`EqDynamic::sudden`). What goes on is kept as a second level, taken in over 150 ms and forgotten over 60, and what is less than four times that, 6 dB, has begun nothing: what is left of the level over it is what the band goes by, down to 40 dB under. In between the two are mixed in dB. The two times and the four were chosen of seven sets tried on a held note and on noise, with hits twice and eight times a second over each: taken in and forgotten as fast as each other, and held against half as much, noise in a band an octave and a half wide went over it as often as not. As they are, a band asked to move 9 dB does so on every hit at 60, 800 and 8000 Hz and not half a dB for the note or the noise between them. A hit counts for about 20 ms, and 40 at 60 Hz. Eight a second still count at 800 Hz, 3 dB less than they are, and at 60 Hz they run into one another and do not.

**Its gain stands still on a note.** A wave squared swings twice a cycle, so a gain that goes by it swings too, and that is heard as harmonics of the note: until 31 December 2026 a 40 Hz note held 6 dB down had them 53 dB under it. Two things put an end to it, and neither makes the sound any later.

- **The level is not the square.** What a band listens through is a filter with three outputs, low, band and high, and for a steady tone each is the one before it turned a quarter and made larger by its pitch. So the middle one squared, less the product of the other two, is the tone's power at every sample, whatever its pitch. A shelf listens to an end of that row, so it has a pole more, under or over everything it hears, to give it a neighbour. The whole sound's level, for a relative band, is read the same way. Of two notes far apart it can be under nothing for a moment, as with rumble under hearing and a note over it, so once smoothed it is kept within four times of the plain square, smoothed the same.
- **Its coming back waits.** Two notes beat, and their level does go up and down. So the gain comes back from the most it has moved in the last while, four tenths of the release and 40 ms at the most, and is quicker over the rest, so the release takes as long as it says. A beat slower than that is followed, as it should be: 1000 and 1010 Hz together are a sound that swells ten times a second.

A note, or a chord whose notes are 25 Hz apart or more, held 6 dB down with an attack of 10 ms and a release of 100 has nothing added to it that can be told from the rounding of what comes out, 137 dB under it and less (tested, as filters and in linear phase, bells, shelves and tilts, and against the whole sound). On noise, on drums and on the two together with notes, at the same threshold, a band turns on average within 0.6 dB of what it did.

What was measured: a tone 20 dB under the threshold is left alone, one half way up the reach is turned down half the range and one well over all of it, each within 0.3 dB. A bell at 3 kHz is not moved by a tone at 100 Hz 3 dB under full scale. The gain is 63% of the way in the attack time and back in the release time, each within a half and twice, from 2 ms to 800. A relative band moves the same, within 0.2 dB, for a take turned down 30 dB. A band working 12 dB with a 1 ms attack on a 100 Hz note that swells four times a second leaves the top of the spectrum 88 dB down.

**Both ways at once.** To hold what is loud and lift what is quiet at one pitch takes two bands on it: one that moves over its threshold and one that moves under, by the other sign. At the threshold neither has begun, and past it only one has, so it is one band that goes both ways: over -30 by -6 dB and under it by 4, a tone at -6 dB comes out 6 dB down, one at -30 as it was and one at -54 4 dB up, as filters and in linear phase, each within 0.15 dB. The page has a press for it, a plus beside **Moves when**, which puts the second band there with everything the first has but its gain, and from then on it is one band there (`eqPaired`): one dot, one place in the list, and its pitch, width, shape, part and power are both's. **Moves when** is then which way's numbers are shown, and the cross in the plus's place takes that way away. Any two bands that are alike but for how they follow, one over and one under, and not both with a gain, are shown so, wherever they came from, a project saved before this too. A host still lists two bands, so one whose pitch is automated wants both automated. It is a band of 24 and not a second threshold in each: two dozen settings fewer in a host's list for each number it would have had, and each side has an attack, a release and a reach of its own. Kirchhoff-EQ has both in one band, and says such a band runs as a filter whatever its phase is set to.

**It is right at the top wherever it has moved to.** What the bands are out by near half the rate is put right by a section after them (above), which is worked out for a band as it is set. A band moved from there is out by more: up to 1.25 dB at 20 kHz, for a bell at 14 kHz moved 14 dB, at 44.1 kHz. So each has a section of its own as well, made at four gains along its range for what it is further out by there, and run between them as the band is. Then the worst is 0.09 dB over bells at 6 to 14 kHz and a high shelf, as filters and with an analog one's phase (tested). They are made one at a time, each 64 samples, so a band dragged about costs no more in any one block.

**It can hear a hit before it is heard.** A band that hears the sound as it plays it begins to turn as a hit begins, so with an attack of 2 ms the first 2 ms are let by. `Eq::hearing_ahead(samples)` plays the sound that much later and has a second set of the same bands listen to it as it comes in, whose gains the ones that are heard take. Each band hears what those before it have made of the sound, as it always did, so it turns by the same amount to the last bit, only sooner (tested, over hits, a held note, a key and a steep shelf). Two milliseconds into a hit such a band has turned down more than 10.5 of its 12 dB, where one that hears nothing ahead is not at 7. It is 5, 10 or 20 ms late for it, which is all it is late by with an analog one's phase too, and only while a band follows the level. It costs about a third more: 0.91% of a core against 0.67 for eight bands with one following, and 2.06 against 1.58 with four. In linear phase the sound is late already, so a band that is a filter after it hears ahead and nothing is any later: the bands done in linear phase are run as filters in front of its ears, and it turns within 1.2 dB of what it would have at the start of a hit, and nearer after.

One dynamic bell costs 0.36% of a core at 48 kHz, against 0.10% for one that stays put: the listening, a logarithm a sample, and the mixing.

## Linear phase

`Eq::linear(rate, ms)` is the equaliser with every pitch equally late: `ms` thousandths of a second, which `latency()` gives in samples for the host. Nothing is smeared in time, a little of every sound arrives before it, and it is not better than the ordinary way, only different: for mastering, and for anything laid in parallel with itself.

The bands are not run as filters there. What they come to at every pitch is worked out as a level, from their analog curves, and turned into one long filter that is the same forwards and backwards, which the kit's long-filter engine (`Bands`, the one the Mix by band uses) sums in pieces. Three things come of that.

**The curve is the analog one.** Nothing is squeezed toward the top and there is nothing to put right. At 44.1 kHz, five bands put up to 16 kHz are within 0.001 dB of their analog selves at every pitch from 150 Hz to 20 kHz with 85 ms, and tones come out as loud as `response` says to a hundredth of a dB.

**Bands on every part share one latency.** What any bands do to a left and a right is, at each pitch, four numbers: how much of the left comes out on the left, of the right on the left, of the left on the right and of the right on the right. Each band changes those four in its turn, whichever part it is on, so four long filters hold all the bands there are in any mixture. The usual way is a pass for left and right and another for middle and sides, and FabFilter's manual says that using both doubles the latency. Here it does not. Most of the time the two sides are alike and nothing crosses, so the four are kept as what both sides have of themselves, what each has of the other, and what the right has over the left of each: then one long filter runs for both sides, a second only while a band is on the middle or sides, and the last two only while one is on the left or right alone.

**A change never steps.** Working the filters out takes far longer than a sample has, so it is done a little a sample: the levels a few pitches at a time, the transform a few steps at a time, then the engine is handed the filter and crosses to it over 20 ms. The sound follows a change by 40 to 200 ms more than its latency, by length.

A filter that is the same both ways cannot tell pitches apart that are closer than it is long, so the length is a choice between latency and how low a narrow band is right. A bell 12 dB up at Q 4, by how far it strays from analog at its worst pitch, in dB:

| Length | 60 Hz | 125 Hz | 250 Hz | 500 Hz | 1 kHz |
|---|---|---|---|---|---|
| 20 ms | 8.9 | 5.3 | 2.8 | 1.2 | 0.41 |
| 40 ms | 4.3 | 2.8 | 1.2 | 0.41 | 0.11 |
| 85 ms | 2.6 | 1.1 | 0.37 | 0.10 | 0.03 |
| 170 ms | 1.2 | 0.37 | 0.10 | 0.03 | 0.01 |
| 340 ms | 0.39 | 0.10 | 0.03 | 0.01 | 0.00 |
| 680 ms | 0.11 | 0.03 | 0.01 | 0.00 | 0.00 |
| 1.5 s | 0.02 | 0.01 | 0.00 | 0.00 | 0.00 |

Put at 30 Hz that bell is within 0.39 dB at 680 ms and 0.09 at 1.5 s, and at 20 Hz within 0.76 and 0.20. Pro-Q 4's lengths run from 70 ms to 1.5 s at 44.1 kHz. The longest here is a setting of its own (`kit::eq_longest`), since the list of the others had shipped and where each stands along it is what a project has saved; on the page the six are one row.

**Longer in a file.** 1.5 s is right for the lowest bands and too late to work with. So a render at Best can be longer than what is played (`kit::eq_render_length`), never shorter. How much that is worth is a matter of the lowest band. A low cut at 46 Hz, 48 dB an octave with a Q of 2, held to the same cut as a filter down to 24 dB under:

| Late | Worst error | At 40 Hz, where it should be -6.4 dB |
|---|---|---|
| 40 ms | 17.3 dB | -0.8 |
| 85 ms | 6.9 | -2.5 |
| 170 ms | 2.0 | -4.5 |
| 340 ms | 0.55 | -5.9 |
| 680 ms | 0.16 | -6.3 |
| 1.5 s | 0.03 | -6.4 |
| Mixed, at 40 ms | 0.11 | -6.4 |

A short length lets more through under a steep cut and rounds off its ring, so the same settings are heavier in the bass at 85 ms than at 1.5 s. The file then differs from what was mixed by, by that much and no more, which is why it is asked for and not done unasked. Playing As rendered plays it.

It rests on the host asking how late the plugin is when a render starts. Cubase 16 does, seen with plugins 39 samples late playing and 65 rendering (`docs/quality.md`). The built VST3, told by a host of ours that it renders, says 72,000 samples and is that late to the sample. An export from Cubase with this in it has not been tried yet.

A band that only turns phase has no level to give, and runs as a filter after the long ones.

**Only some of the bands need be linear.** What linear phase does wrong is worst low down: a filter the same forwards and backwards starts before its sound, by as long as it rings, and a low band rings for long. What it does right matters most high up. So `Eq::mixed(rate, ms, from_hz, slots)` has only the bands from a pitch up linear. One an octave under it or more turns each pitch as far round as the circuit it is drawn from (the same sums as the analog phase above), and one between has some of its circuit's turn, eased over the octave. It is by band and not by pitch, so a band is one thing or the other to its ends. A straight tilt is at no one pitch and stays linear.

The long filter is then not the same both ways, and need not be as long both ways. It goes as far before its middle as it is late, and 340 ms after it at the least, whatever the length; and since what turns time dies away by itself, its end is only faded and not weighed down from the middle on. A low band is then right however little late it all is. The bell of the table above, with everything from 1 kHz up linear:

| Length | 30 Hz | 60 Hz | 125 Hz | 250 Hz | 500 Hz | 1 kHz |
|---|---|---|---|---|---|---|
| 40 ms | 0.36 | 0.02 | 0.00 | 0.00 | 0.00 | 0.06 |
| 85 ms | 0.36 | 0.02 | 0.00 | 0.00 | 0.00 | 0.01 |

**It can be shorter than 40 ms,** since what is still linear is high, and what a high band needs is short: 1, 2, 5, 10 and 20 ms, by a setting of its own (`kit::eq_mixed_length`), which is only for a mixed phase. Halve the length and double the pitch and a band there is as right. The most a bell of 12 dB put at the pitch itself is out by, in dB, at 48 kHz, for a Q of 1 and of 4:

| Linear from | 1 ms | 2 ms | 5 ms | 10 ms | 20 ms | 40 ms |
|---|---|---|---|---|---|---|
| 250 Hz | | 3.66, 3.46 | 1.31, 2.84 | 0.60, 2.09 | 0.21, 1.25 | 0.06, 0.58 |
| 500 Hz | | 1.88, 3.03 | 0.60, 2.09 | 0.21, 1.25 | 0.06, 0.58 | 0.02, 0.20 |
| 1 kHz | | 0.80, 2.34 | 0.21, 1.25 | 0.06, 0.58 | 0.02, 0.20 | 0.00, 0.06 |
| 2 kHz | | 0.30, 1.52 | 0.06, 0.58 | 0.02, 0.20 | 0.00, 0.06 | 0.00, 0.01 |
| 4 kHz | 0.30, 1.52 | 0.09, 0.77 | | | | |
| 8 kHz | 0.09, 0.77 | 0.02, 0.29 | | | | |

A blank was not measured.

So at 60 Hz it is nearer at 40 ms than all in linear phase is at 680, and nothing of a cut at 60 Hz is heard before its sound: 90 dB under a click and less, where in linear phase at 85 ms it is within 60 (both tested). The turn is as the circuit's to a thousandth of a radian. Bands on every part share the one latency still.

Past 20 kHz the turning is let go of by half the rate, since one broken off there would ring at it. A band that follows the level has a long filter only from the pitch up, since what it adds as it moves is added in linear phase; under it, it is a filter after the rest, which is what turns time. It costs a quarter of a percent of a core more at the short lengths at 48 kHz, for the longer tail (0.84% at 85 ms with eight bands, where linear is 0.61), and as much at the long ones. While a change is worked out it is no dearer, but takes longer to be heard, about 0.4 of a second with eight bands.

**Bands that follow the level can be linear too.** Such a band's level moves, so it cannot be part of the one long filter. But what it adds as it moves can be: everything with the band at the end of its range, less everything with it as set, is one more long filter, and the sound through that, turned up and down as the band's gain moves, is the band moving, in linear phase and no later than the rest. `Eq::linear_dynamic(rate, ms, slots)` keeps `slots` such filters, and with each a second (below). A band on both sides can have one if no band is on a part alone (what it adds is then one filter for both sides), and a band on the middle or the sides if none is on the left or right alone; the lowest bands get them and the rest run as filters after, as do all of them with no slots.

A band can be told it may not have one (`EqDynamic::linear`), and then runs as a filter and leaves the long filter for a band that may: Kit EQ gives each band that switch, makes long filters for as many as are switched on, and at a render set to Best makes them for every band that follows the level. A render has the time, and it is no later. It is not quite what was heard: a band run as a filter turns phase and a linear one does not.

Since the sound is late already, such a band can hear it early: **ahead** (`EqDynamic::ahead_ms`) is how far, up to the latency. A band told to hear 20 ms ahead with a 5 ms attack has turned down 10 of its 12 dB as a tone's first sample comes out, where one hearing nothing ahead has not begun. That costs no latency that was not there.

One filter turned up and down is not exactly the band made at each gain: it is right at the band's own pitch and at both ends of its range, and a little out on its sides between. So each has two: what it adds at the end of its range, and at 0.45 of the way there. How much of each is a curve through nothing and those two, along the square root of the band's gain. A bell or a shelf comes to exactly that root where it has half its gain in dB, and to its square at its own pitch, so both places are met however far it has moved, and so are the two gains the filters were made at. A tilt's two ends are that root and one over it, which the same curve over the root meets. The most either strays from the band set outright at the gain it has moved to, in dB, at 48 kHz and 85 ms:

| Range | One filter | Two |
|---|---|---|
| 6 dB | 0.14 | 0.01 |
| 12 dB | 0.59 | 0.04 |
| 24 dB | 2.4 | 0.26 |

Bells, shelves and tilts are alike in it. Until 30 December 2026 a tilt with one filter was 0.37 dB out for a range of 6, by a rule that fitted the others. Two bands moving at once where they overlap are out by a little more, since each is worked out as if the other stood still.

The two are fed the same sound, so the second keeps none of it and turns none of it into pitches: it goes by the first's (`Bands::shaped_beside`, `next_beside`), and is to the bit what it would be alone. Measured over 8 bands, both sides, at 85 ms, as a share of a core:

| Four following the level | One filter | Two, each alone | Two, sharing |
|---|---|---|---|
| 48 kHz | 3.7% | 6.3% | 5.4% |
| 96 kHz | 11% | 21% | 16% |

None following is 0.6% at 48 kHz, and one 1.3, 1.9 and 1.7%. For a day playing had one filter and a render two. Half as much again for a tenth of the error, with the slowest moment still within the ceiling below, was worth having while it plays, so every such band has both and the way with one is gone.

Each long filter does its long sums when its own blocks are full, and they were all full at one moment: with four bands and two filters each at 96 kHz the slowest 16 samples took 88% of their own time, and 163% at 340 ms. Each now starts a different way into its blocks (`Bands::stagger`), by steps of the golden ratio, and one that starts later keeps its distance from the rest. The sum is the same tap for tap and the mean cost as near the same as can be measured. The slowest 16 samples, best of seven passes, four bands:

| | One filter, before | after | Two, before | after |
|---|---|---|---|---|
| 48 kHz, 85 ms | 17% | 7% | 29% | 10% |
| 48 kHz, 680 ms | 25% | 13% | 82% | 19% |
| 96 kHz, 85 ms | 42% | 19% | 88% | 34% |
| 96 kHz, 340 ms | 51% | 27% | 163% | 39% |

Sharing the transform leaves these within a few hundredths of what they were: the sums on the one sample are the weighing and the way back, which each still does.

So both fit the kit's ceiling of a half up to 96 kHz. At 192 kHz four such bands are 40% of a core and a block of 64 can take longer than it lasts: a band there is better left to run as a filter while playing, which is what one not set linear does.

What it costs at 48 kHz with bands on both sides: 0.71% of a core at 40 ms, 0.75% at 85, 1.07% at 170, 1.12% at 340 and 1.29% at 680, however many bands; about twice that while a band is on the middle or sides, or on the left or right alone, and three times with both. While a change is being worked out it is about 3% more.

It fits the smallest buffers. The slowest 16 samples take 8% of their own time at 40 ms, 12% at 170 ms, 14% at 340 ms and 19% at 680 ms at 48 kHz (a few more with a change being worked out), and at 96 kHz 22% at 40 ms and 36% at 340 ms, against the kit's ceiling of a half. Before the long-filter engine's largest pieces were summed a little every block (below) those were 33% at 170 ms at 48 kHz and 78% and over from 85 ms at 96 kHz.

Longer than that, one thing was left on a single sample: when a large block filled, both halves of it were set down for the transform and the later half moved up, tens of thousands of numbers at once. A long filter now keeps three such blocks and fills them in turn, so nothing is moved, and the setting down is one more part of the sum that is done a little every block. Measured again on 30 December 2026, eight bells, every block's best of six passes and the slowest of those, so that what is counted is ours and not the machine's:

| Slowest 16 samples | Standing still | While a band is moved | Four bands that follow, linear |
|---|---|---|---|
| 48 kHz, 680 ms | 9% | 16% | 20% |
| 48 kHz, 1.5 s | 9 to 15% | 24% | 51% |
| 96 kHz, 680 ms | 31% | 47% | over the whole of it |
| 96 kHz, 1.5 s | 38% | 59% | not measured, and over too |

So 1.5 s is well within the ceiling at 48 kHz, and at 96 kHz while nothing is moved. At 96 kHz with bands that follow the level linear, 340 ms is as long as the smallest buffers bear (48%), and longer wants a larger one. The mean at 1.5 s is 1.2% of a core at 48 kHz and 2.6% at 96.

The long-filter engine sums a filter in pieces of several sizes, and did each large piece's sum in three goes: its transform, the weighing, and the way home. A transform of a 4096 sample piece in one go is a tenth of a millisecond, most of a small buffer. Pieces over 1024 are now summed a few thousand steps every 64 samples, by a transform that can be stopped and picked up anywhere and is the same transform to the last bit; each of the two signals does its share at its own moment in a block, away from where the small pieces do theirs; and a new filter is handed over and cut up a part at a time as well. No latency the Mix by band offers has a piece so large, so nothing that shipped is summed any differently.

## Switching a band off, and listening to one

A band has two things beside being there or not. Bypassed, it keeps its place and every number and is out of the sound: to the filters it is a band that is off, eased out and back like any other change, and on the page it is a ring where its dot was. It is a setting, the band's seventeenth, so a host can automate it and a project keeps it.

Listening to a band alone is not a setting, on purpose. The editor asks for it (`Scope::hear`), a plugin reads it each block (`Block::hearing`) and hands it to `Eq::hear`. Nothing saved, no preset and no undo holds it; it stops three seconds after the editor last said it, so an editor shut while listening leaves nothing behind; and a render to a file never has it.

What is heard was the owner's choice on 5 December: the sound after every band has changed it, through a window at the band's pitch and as wide as the band (a Q from 0.4 to 12), so what the other bands do round there is heard with it. Since 31 December the same can be heard before any band has changed it (`Eq::hear_in`), as Pro-Q 4 has it: for a cut that is what it takes away, and what is left to be heard after a deep one is next to nothing. The input is as late as the bands are, so going from one to the other makes no step. A shelf or a cut is heard on the side of its pitch it works on; a band on the left, the right, the middle or the sides plays that part alone. A band that is bypassed can still be listened to, which is how a place for it is found.

The other thing to hear is only what a band adds or takes away (`Eq::hear_how`). Filters in a row can be taken in any order, so at the band listened to the sound gives way to what the band did to it, and every band after works on that: the whole sound less the sound without the band, at the cost of nothing. Two things follow. A band after it that follows the level hears that and not the whole sound, so it moves differently while this lasts. And in linear phase the bands that stay as set are one long filter with no band apart, so there it is the sound round the band that is heard.

A narrow window on a quiet pitch is quiet, so the editor can ask for up to 24 dB more or less with it (`Scope::hear`, `kit::hears_db`). The runner turns it, last of all, in every plugin that has a band to listen to; it is eased, held at full scale, and never in a render.

## Doubles

Everything a band keeps and every number it is made of is a double. A 20 Hz bell, 12 dB up at Q 4, at 192 kHz, is where filters kept in single numbers go wrong: the part of the numbers that says "20 Hz" is a millionth of the whole. Three tones through that bell come out within 140 dB of what the curve says they should, which is under anything a sample going out can hold. Kirchhoff-EQ offers 117 bit numbers on top of this; nothing measured here suggests they would be heard.

## The curve drawn is the sound

`Eq::response(hz, part)` is what the equaliser does at a pitch to the left, the right, the middle or the sides, in dB and in radians, worked out from the very sections that run. Tones through seven bands of every kind come out as loud as it says to a hundredth of a dB. `eq_band_db` is one band's own curve.

## The sound behind the curve

The picture draws the sound coming out of the equaliser as dim columns, and across each a dash where it stood going in. Over a column the bands took from, the dash stands clear with a paler column up to it; in one they added to, it is under the top. The dash can be put away in Settings, under Look, for every editor on the machine: it is a way of looking and not a setting, so no project or preset holds it.

**What "before" is.** It is what goes into that equaliser and not what goes into the plugin, wherever the two differ. A plugin with one equaliser and nothing else (`EqSet::Main`, Kit EQ) has nothing to write: before is what came in, held back by the plugin's own delay so that the two are the same moment, and after is what goes out, so Output, Match and Balance are in the difference too. A plugin with two, either side of what it does, says what goes in and comes out of each with `Block::around(set, i, before, after)`, and the suite fails one that does not. Until 26 December both of those pictures drew the whole plugin's output.

**How the sound is read.** Each pitch is read from as long a stretch as it needs: 341 ms from 200 Hz down, 171 round 400, 85 round 800 and 43 from 1.6 kHz up (at 48 kHz, and near it at any rate), with one length giving way to the next in between, so there is no step. The picture before had one stretch of 21 ms for everything, whose steps are 47 Hz apart: every note under 100 Hz was one lump. Now 40 and 50 Hz are two notes with a dip of 8 dB or more between them, a steady tone at any pitch reads its own level to within half a dB, and the top moves as quickly as it needs to. Each longer stretch is the same sound at half the rate, so all four are short transforms. Left and right are read together as power: a sound on one side alone reads 3 dB less than on both, and one that is only between the sides, which the old picture could not see at all, is seen.

**Finer, for a longer wait.** Under Look, **Lowest notes** at Fine adds two longer stretches, 0.7 s from 100 Hz down and 1.4 s from 50 Hz down, so 30 and 35 Hz are two notes, as are 40 and 45. The rings on the audio thread are as long as they were: the editor's side keeps the last of each sound itself (`lasting.rs`), taking only what is new each time. Nothing above about 200 Hz changes.

**As two parts.** Under Look, **Parts of the sound** draws what comes out as two: the middle as columns and the sides as a dashed line, or the left and the right the same way (`Pitches::pair`). Each part reads its own level, so a tone on both sides alike is all in the middle, and one on the left alone is 6 dB down in each. The dash across each column is then how loud that pitch of the first part came in, so what the equaliser did to the middle, or to the left, is seen as it is for the whole. The second part is drawn as it comes out only. Another track beside it and the sidechain a chosen band listens to are told as two with it: the first part of each is its line, as ever, and the second is dots along the same pitches. Of several other tracks only the first part is drawn. Where another track clashes is then of the first part of each, middle against middle or left against left, so a wide pad over a voice in the middle lights nothing it does not share. The audio thread does nothing more for any of it; the editor's side reads two sounds more for each that is drawn.

**Other plugins' sounds.** **Another track** lists our other plugins that are open and draws the chosen one's as a line, or up to four of them, each its own kind of line and named in the picture's corner. Each is read from the memory Kit Introspect reads (`beside.rs`), with nothing routed. A column is lit where one of them and ours are within 9 dB of each other and neither is more than 36 dB under its own loudest. That is a rule of levels and not a model of masking. All are read at their latest, so they are not lined up to the sample. Who was chosen is kept in the project (`kit/core/src/beside.rs`), each by the number an instance is given as it is first looked at, which its own project keeps, with its name, track and plugin beside it. Those choose between two with one number, as a copied track makes, and find one that was saved before it had said its number, if only one goes by all three. Nobody else is taken for it, nor one for two of them: the page says whose it waits for. A preset has none of it, and loading one leaves it as it is. Choosing it is not told to the host as a change, so a host may close a project without asking to save it.

**What it costs.** `docs/performance.md` ("The sound round an equaliser") has the figures. The audio thread only copies samples; the reading is done on the editor's own thread, about thirty times a second, only while an editor is up, and only for the one of two equalisers that is open.

**What is still under.** The longest stretch is a third of a second, or 1.4 s at Fine, so a bass note takes about that long to stand at its full height. What goes in is one spectrum for both sides, and only what comes out can be told as two.

## A curve drawn by hand

**Draw** on the page takes one stroke across the picture and places the bands that come to it (`drawnBands` in `kit/ui/tone.js`). It is Match tone's own search for the nearest few bands, with what a stroke needs that a record's tone does not:

- **How loud counts.** Nothing drawn away from the line is nothing asked, so 0 dB is a level to be at. Matching a tone takes the level out first.
- **An end off the bottom is a cut.** Where a stroke ends 15 dB down or more it is a low or a high cut: its pitch is where the stroke goes through 3 dB down, and its slope is worked back from there to 12 down, to the nearest six. From 6 to 48 dB an octave a stroke along a real cut gives that very slope back, and at 96 one or two steps from it.
- **What was not drawn stays.** Beyond an end that is not a cut the curve is asked to go on as it was left, at a quarter of the weight.
- **What is there already counts.** The new bands are for the difference between what was drawn and what the bands on both sides do as they are set.
- **A hand is not steady.** The stroke is evened over an eighth of an octave, and a band that brings the whole less than 0.2 dB nearer is not made. A curve of one to three bands drawn a third of a dB out all along comes back within a dB everywhere, with one band more at most.

It is one stroke and no more, always for both sides, and never a notch, a band pass or a band that follows the level.

## One sound's tone made like another's

**Match tone** on the page (`kit/ui/tone.js`) places ordinary bands so that one sound stands as another does. It is worked out on the page, as nothing in it is heard until the bands are placed: the sound code is asked for nothing it did not have, but for a ring of the sidechain (`Scope::key`), read into pitches exactly as what goes in and comes out are.

**Hearing.** What to sound like comes from the sidechain, from what comes into this equaliser, or from a file. The sidechain is heard at the same time as the sound itself, so both have the same stretch of the song. What comes in is heard first, for a reference played through the track, and kept on the machine, so it can be matched in another place later. A file dropped on the window is read by the page itself, from its first sample to its last, at 48 kHz: `pitchReader` in `tone.js` is `kit-webui`'s `Pitches` over again, since a hiss reads lower the longer the stretch it is read from and the two could not be set beside each other otherwise. Both are held to one set of figures (`kit/webui/tests/levels.txt`). Each is averaged by power over all that was heard, silence left out. What is compared is that average evened out over about half an octave, which is its tone and not which notes were played.

**What is asked for.** The difference between the two, less its own mean over the pitches that count, so how loud either is asks for nothing. The bands are free to come out louder or quieter than that as a whole too, since a band spent on putting every pitch up alike is a band wasted, and the dotted line is drawn at the level they do. A pitch counts only where both have something there: from 60 dB under a sound's loudest pitch it counts less and from 80 not at all, with 3 dB an octave allowed for the fall every sound has toward the top. The two ends of hearing count for less and less, under 40 Hz and over 14 kHz, down to nothing: a record's rumble is no part of its tone. So a reference with no bass asks for no cut without end, and hiss is not turned up to be cymbals. No more than 18 dB is asked for at any pitch.

**The bands.** One is added at a time, a bell or a shelf, where it takes most of what is left, and after each all of them are moved together to come nearer (Levenberg and Marquardt's least squares on pitch, gain and width). It stops at the number chosen, or sooner where one more brings the whole less than 0.05 dB nearer. A band's gain has a small price, so two do not pull against each other to save a hundredth.

**How near.** Over twenty made-up differences, each two to six random bells and shelves of up to 8 dB, six bands are 0.07 dB out on average (root mean square over the pitches, against what is asked) and 0.12 at worst, and three are 0.11. A fit takes about 12 ms and at worst 29 on the machine this was written on, on the page's thread, at most two and a half times a second while it hears. The page says how far out the bands it offers are.

**The middle and the sides, or the left and the right.** With **Mid and side** chosen, the tone of what the two sides share and the tone of what differs between them are matched each by itself, with bands on the one and on the other. **Left and right** does it for those. While the sheet is open the plugin says how loud all four are in every way of the sound (`Scope::match_halves`), beside the whole, and a file is read five times, so all are always heard and which can be chosen after: a minute of sound is read in 0.9 s for three and half as long again for five, where the whole alone is 0.3. The bands are one lot shared out (`toneBandsOf`): the next goes to whichever half it brings nearest, a dB on the sides counting for as much less as they are quieter than the middle, so sides hardly there have none. Over twenty made-up pairs of differences, two to six bands in each and the sides at 0.4 of the middle, six bands leave the middle 0.07 dB out and the sides 0.20, and twelve 0.07 and 0.13, in 13 to 15 ms.

How loud each half is on the whole is taken out of it as for one sound, so by itself this matches the tone of the sides and not how wide the sound is, nor which way it leans. **Width**, beside it, or **Lean** for the left and the right, matches that as well (`toneApart`): how much louder the one half has to be against the other is what was taken out of each, less what the bands put in by coming out louder or quieter themselves, and placing them sets **Balance** or **Pan** by as much from where it was, as one step to undo with the bands. Both only turn one half down, so the whole is quieter for it. It is at most 18 dB, by the whole per cent of the two settings, and one number for every pitch: a width that is another in the lows than in the highs is the bands' to match, as it is their tone.

**What it is not.** It matches how loud each pitch is on average and not how that moves.

## Bands that turn only what stands out

A band that follows the level goes by all it hears and moves as one: a note that rings takes everything round it down with it. With `EqDynamic::stands` it goes by each pitch in it by itself. `kit_dsp::EqStands` does it, after `Eq`, which plays such a band only as it is set.

It works in frames of two lengths at once (`TwoLengths`): 85 ms under 1 kHz, where notes stand close, and 21 over it, where things are quick. In each, a pitch is turned as far as two things say together: how far its level is past the threshold, over the band's reach, and how far it stands out from the half octave either side of it, from nothing at 10 dB to all of it at 16. What is round it is a mean of levels and not of powers, so two notes a third apart at 200 Hz do not hide one another. The gain at each pitch is the band's own curve at the end of its range, so a bell still turns its middle most, and each pitch comes and goes at the band's attack and release, a frame at a time: nothing is quicker than the 21 ms a quarter of a long frame is, or the 5 of a short.

Measured at 48 kHz with a band asked for 12 dB: a steady note comes down 11.99 at 300 Hz, 1 kHz and 3 kHz, one that slides an octave a second 11.8, one that wobbles half a semitone either way 12.0, and each of two notes side by side 11.5 at least. Loud white noise 40 dB over the threshold, with nothing standing out of it, is a tenth of a dB down and otherwise as it was to 20 dB; the same band going by its level as a whole takes that noise down with the note. It is 4,592 samples late, 96 ms, and 104 at 44.1 and 88.2 kHz, on top of what linear phase takes, and only while a band is set so. One such band costs 1.8% of a core and twenty-four 4.7%, and the slowest block of 64 takes 8% of its time with one and 28% with all of them.

**How finely.** No one length suits everything: longer frames tell nearer notes apart, and take longer to hear one begin. `EqStands::at` takes an `EqResolution`, half as long, as above, or twice. For a note 12 dB down with another 20 dB under it that is not to be turned, how near that one may stand and be left (within 1.5 dB), and what is taken of a note that lasts 20 ms and one of 100:

| | late at 48 kHz | near 220 Hz | near 440 Hz | near 1,760 Hz | 20 ms at 220 Hz | 100 ms at 220 Hz | 20 ms at 110 Hz |
|---|---|---|---|---|---|---|---|
| Quick | 50 ms | 6.75 semitones | 3.5 | 3.5 | 10.0 dB | 11.5 dB | 8.8 dB |
| Even | 96 ms | 3.5 | 2.0 | 2.0 | 7.4 | 11.0 | 5.8 |
| Fine | 186 ms | 2.0 | 1.25 | 1.25 | 4.5 | 10.4 | 0.0 |

All three cost the same over time, 1.4% of a core for one band at 48 kHz and 3.0 for twenty-four, 2.9 to 3.1 and 5.3 to 5.6 at 96. What differs is the longest block of 64, since a longer frame is more work at once: with four bands 5, 5 and 7% of its time at 48 kHz and 10, 14 and 20 at 96. All twenty-four, each with a spread, take 11, 11 and 21% at 48 kHz and 21, 36 and 53 at 96, and 64 where they go by the sidechain. Fine there took 103 until 30 December 2026, when what each band does to a frame was made to go along whole slices, four pitches at a time where the machine can: the sound is the same to the last bit. Sharing a frame out over the blocks after it would have cost latency. It is one choice for the whole plugin, since every such band works in the same frames, and it is made again when it changes, as linear phase is for its length. The border between the two lengths stays at 1 kHz.

**How much goes with it.** `EqDynamic::spread` is how far either side of what stands out the band turns too, in octaves, 0 to 2: half as deep that far off, a quarter twice as far, down from the peak itself, and where two reach one pitch the deeper of them. It is found in one pass up the pitches and one down. A band wide enough to be about 12 dB down all over, with a note that stands out and quieter ones beside it that do not: with a spread of half an octave they come down 5.8 dB at half an octave, 2.7 at one and 0.5 at two, at 200 Hz and at 3 kHz alike; with an octave 8.2, 5.4 and 1.8. At nought it is what it was before there was a spread, to the bit. One band costs no more with it and twenty-four 6.3% of a core for 4.1.

**By the key.** Such a band can go by what stands out in the plugin's sidechain (`next_keyed`, `EqDynamic::keyed`): the key is taken apart in frames that end where the sound's do and are of the same moment, and the sound is turned at the pitches it holds. Noise in the sound under a chord of 300, 900 and 3,000 Hz in the key goes down 10.8, 12.0 and 11.0 dB at those, of a range of 12, and by less than 0.3 between them; with silence in the key by nothing. A sound given as its own key is turned as it is without one, within 0.03 dB. In Kit EQ, whose other bands may be late, the key waits with them: a note half a second long turns the sound at the same moment as filters and in linear phase, less than 1 dB apart as it comes and goes, where without the wait it was 9. It costs 0.3% of a core at 48 kHz while a band asks for it and next to nothing while none does. It is a setting of its own and not the band's **Key**: a band could be saved with both on when only one of them was heeded.

**A threshold that leans.** `EqDynamic::lean` lowers the threshold by 3 dB for every octave over the band's own pitch and raises it by as much under it, since most music falls about so and one threshold for all of it is met by the bottom long before the top. Three notes as loud as each other at 500 Hz, 2 and 8 kHz, in a band on the middle one with a reach of 24 dB, ask for a half of its range each; leaning, for a quarter, a half and three quarters (each within 0.4 dB of that). The mark of how loud it hears and the threshold found for it are in the same terms. It is off to begin with, where Pro-Q 4 begins with it on: a band saved before there was one sounds as it did.

It hears the band's own sound and not a key, and what is loud and not what is quiet. What it changes cannot be heard alone, only the sound round it. A hit low down that is loud enough to stand out is turned over the whole of its frame, so some of the turn comes before it.

## A gain worked out from the bands

Match holds the level out to the level in by measuring both, so it is right for the sound that is playing, late by as long as it listens, and moves with the song. **Auto gain** (`kit::auto_gain`, `kit_dsp::EqMakeUp`) is the other way: how much louder a set of bands makes a sound that is as loud at each pitch as music is on average, worked out from their curves, and taken back at once. It is one number that changes only when a band does.

**Match once** is between the two. `Match::powers` is the mean square of what came in and of what would go out before Output, both as the ear weighs them, and a plugin that hands it to `Block::matched` has it told to its page thirty times a second. The page keeps the last ten seconds, begins again when anything but a level moves, and a press puts the difference into Output and lets Match go. The two are summed as power over all of that time, so the loud of a passage counts for most, as it does to the ear. Match's own gain is no part of it. Kit EQ is the only plugin that hands it over so far: the button is one line in a plugin that has Match and Output, and the others are to be looked at for it.

That average sound is as much in each third of an octave up to 100 Hz and 1.5 dB an octave less from there, weighed as loudness is measured (ITU-R BS.1770), in thirty thirds from 25 Hz to 20 kHz. Four fifths of its power is taken to be in what its two sides share, so a band on the sides counts for less than one on the middle. A band that follows the level counts as it is set and not as it has moved, since turning that back up would undo it. It is off while one band is listened to alone, and is never more than 30 dB either way. An equaliser before or after what a plugin does has one of its own (`kit::auto_gain_of`, `kit_dsp::EqAutoGain`), on what goes in or what comes out and never on the sound itself. It goes by the average alone: By this sound would need what goes into each of the two heard apart.

Noise of just that make-up, through a wide and a narrow lift, a wide cut, shelves up and down, a low cut and a tilt, comes back to within 0.13 LU of where it was, from as much as 4.8 away. A sound unlike it is out by as much as it is unlike it: pink noise, with less at the bottom and more at the top, is held to within 0.2 LU for the wide lift, turned down 2.5 too far for a low shelf of 9 dB at 150 Hz, and left 2.9 too loud by a high shelf of 9 at 3 kHz. Match can be on with it, and then has only what is left to do.

**By this sound** has it go by one sound. Two numbers an octave are enough, from the one round 31 Hz to the one round 16 kHz: how much more there is of it than of that average, and how much of its power is in the middle. They are settings (`kit::auto_gain_heard`), so they are the song's, and `EqMakeUp::goes_by` takes them; the average is all of them where they start. The page gathers them (`eqHeardOf`): while there is sound the plugin's side adds up all the power in each third of an octave of the last third of a second, six times a second (`kit_webui::thirds`), which is not what the picture has, since that is how loud the loudest thing at a pitch is. What it was before a press is what was heard over the last half minute, summed as power.

How near, against what each of eleven bands does to how loud each of fourteen sounds is (twelve busses and mixes of one song, another song, and pink noise; 20 s of each, as BS.1770 has it, gated), root mean square: for a band on both sides 1.80 LU out by the average and 0.21 by the sound, on the middle 1.85 and 0.20, on the sides 0.67 and 0.07. At worst 4.8 and 1.0. With all thirty thirds it would be 0.1, for three times the settings.

**Beside Kirchhoff-EQ's Auto Gain** (1.7.4), which is a guess from the curve as well: both with the same sixteen bands set, their gains read from how loud each is with it on, against those same fourteen sounds. On whole mixes ours is nearer, 1.13 LU out against 1.50 for the master, 0.86 against 1.13 for the other song and 1.38 against 1.58 for pink noise. On parts of a mix neither is: a bass by itself is 3.9 and 3.8 out, voices 1.6 and 1.5. Theirs turns less for a shelf at the bottom and more for a cut. Those are both guesses at a sound neither has heard; told the sound, ours is within a few tenths of a dB on all of them. Pro-Q 4 and ZL Equalizer 2 are not here to be run.

## What it costs

On the daily run's machine, at 48 kHz, both sides:

| | of a core |
|---|---|
| One bell | 0.10% |
| Eight bells | 0.35% |
| Twenty-four bells | 0.98% |
| Two 24 dB cuts, two shelves, two bells | 0.31% |
| One bell set anew every sample | 1.09% |

About 0.05% of that is there whenever any band is on: the section that puts the top right, and looking at whether it is wanted.

Making a bell's sections takes about 110 ns, and a 96 dB cut's about 400 ns, so a band set once a block costs nothing that can be seen. A band set every sample costs twenty times a band at rest, nearly all of it the making; a plugin that wants that for many bands should ease its own settings and set less often.

## Measured beside Kirchhoff-EQ

On 31 December 2026 the two were run in one host of ours (`kit_hold`, no sound device), Kirchhoff-EQ 1.7.4 and Kit EQ 0.21.0, with the same sounds and the same numbers set. Both mean the same by a width: at 192 kHz each is within 0.02 dB of the same law for a bell. TDR Nova GE was put beside it the same day (below). Pro-Q 4 and ZL Equalizer 2 were not on the machine: nothing here is of them. Nobody listened.

**How near analog, at 44.1 kHz, to 20 kHz.** Each held to its own analog curve, wherever that is less than 20 dB down. The worst of each kind, in dB. Kirchhoff-EQ opens with no delay and its twice the rate off.

| Put at | Ours, no delay | Theirs, no delay | Theirs, twice the rate, 49 samples late | Ours, analog phase, 64 late | Theirs, analog phase, 63 late |
|---|---|---|---|---|---|
| Bells to 10 kHz | 0.06 | 0.68 | 0.39 | 0.00 | 0.03 |
| Bells at 12 to 16 kHz | 0.11 | 0.76 | 0.36 | 0.00 | 0.06 |
| Bells at 18 kHz | 0.32 | 0.85 | 0.20 | 0.00 | 0.09 |
| Shelves of 12 dB an octave | 0.13 | 0.47 | 0.17 | 0.01 | 0.02 |
| High cuts at 4 to 16 kHz | 0.28 | 2.85 | 0.26 | 0.02 | 2.85 |

A notch of theirs at 12 kHz is still 3 dB down at 21 kHz, where its analog one stops at 19.4; ours stops at 19.5. In analog phase their bells are within 0.4 degrees of the law and ours within 0.05, which is a draw for anybody listening, and both leave a shelf right. Their cuts and notches are as they were without it: a 24 dB high cut at 12 kHz is up to 168 degrees from its own analog self, and ours 0.1.

**While it moves.** A bell of 18 dB swept from 300 Hz to 3 kHz and back over a tone leaves -149 dB over 5 kHz here and -101 there; thrown anywhere every 50 ms, -118 and -101; its gain flipped every 50 ms, -110 and -96. All of it is under hearing.

**A band that follows the level**, a bell at 10 kHz held half way to its range at 48 kHz: out by 0.36 dB at most here and 1.11 there in 0.21.0, and 0.04 here since. What following adds to a low tone held half way down went both ways in 0.21.0: at 40 and 60 Hz -53 and -56 dB here, -44 and -51 there, and from 120 Hz up -63 to -74 here and under -100 there. Finding out how is what the way it is done now came of (above, "Its gain stands still on a note"), and it no longer goes both ways: the table is under Nova GE's, below.

**Linear phase**, the worst error of a bell of 12 dB at 60 Hz and Q 4:

| Late, ms | 40 | 85 | 170 | 340 | 680 |
|---|---|---|---|---|---|
| Ours | 4.2 | 2.6 | 1.1 | 0.4 | 0.11 |
| Theirs | 5.7 | 4.0 | 2.1 | 0.8 | 0.26 |

Ours goes on to 1.5 s and theirs does not. Theirs costs less than half: 0.4 to 1.1% of a core for 1.5 to 2.3.

**Mixed phase is nearer in ours at a like length.** Its changeover can be set, which this page said was not known, and the higher it is the sooner the sound comes: from 31 samples to 1,023, 0.6 to 21 ms at 48 kHz. Ours was 40 ms at the least and is now 1, 2, 5, 10 or 20 ms as well, from pitches up to 8 kHz. A bell of 12 dB at a Q of 4 at each pitch, the most it is out by in dB at 48 kHz, and in brackets where the band is not yet linear, or half way to it:

| | Late, samples | 1 kHz | 2 kHz | 4 kHz | 8 kHz |
|---|---|---|---|---|---|
| Theirs | 31 | (0.00) | (0.01) | (0.01) | (0.03) |
| Ours from 4 kHz | 48 | (0.00) | (0.00) | 1.52 | 0.77 |
| Theirs | 63 | (0.00) | (0.01) | (0.01) | (1.38) |
| Ours from 2 kHz | 96 | (0.00) | 1.52 | 0.77 | 0.29 |
| Theirs | 127 | (0.00) | (0.01) | (1.12) | 0.80 |
| Ours from 1 kHz | 240 | 1.25 | 0.58 | 0.20 | 0.06 |
| Theirs | 255 | (0.00) | (1.12) | 0.80 | 0.25 |
| Ours from 500 Hz | 480 | 0.58 | 0.20 | 0.06 | 0.01 |
| Theirs | 511 | (1.11) | 0.80 | 0.25 | 0.06 |

So for as much delay ours is linear an octave or two further down, and three to four times nearer where both are linear. Theirs can be 31 samples late where ours is 48 at the least, and is then linear nowhere under 8 kHz.

**What it costs**, with no editor up, at 48 kHz in blocks of 512: one, eight and twenty-four bells are 0.40, 0.56 and 0.90% of a core here and 0.22, 0.30 and 0.50 there. In blocks of 64: 0.82, 0.95, 1.31 and 0.74, 0.79, 1.04.

### And beside TDR Nova GE

Version 2.2.3, the same day and host. It has four bands, a cut at either end and one gain for the whole sound, each of which can follow the level, and no linear phase, so there is less to hold it to. Each is held to its own curve at 192 kHz, for the two may not mean the same by a width. The worst, in dB, at 44.1 kHz, to 18 kHz and 20 dB down:

| | Ours, no delay | Theirs, as it opens, 210 samples late | Theirs, Eco, 187 late |
|---|---|---|---|
| Bells to 10 kHz | 0.03 | 0.02 | 0.38 |
| Bells at 12 to 16 kHz | 0.10 | 0.03 | 0.65 |
| High shelves | 0.12 | 0.02 | 0.44 |
| High cuts, 24 dB an octave | 0.13 | 0.08 | 0.80 |

So theirs is nearer, and is never less than 187 samples late, 4 ms, where ours is there at once; ours is as near as theirs with an analog phase, 64 late.

**Bands that follow the level.** A tone held 6 dB down with an attack of 10 ms and a release of 100 has harmonics, in dB, at:

| | 40 Hz | 60 | 80 | 120 | 200 | 400 |
|---|---|---|---|---|---|---|
| Ours, 0.21.0 | -53 | -56 | -59 | -63 | -68 | -74 |
| Ours, 0.23.0 | -162 | -162 | -164 | -161 | -158 | -154 |
| Nova GE | -38 | -43 | -47 | -53 | -59 | -67 |
| Kirchhoff-EQ | -44 | -51 | -60 | -102 | -131 | -154 |

Its attack and release are not said to mean what ours do, and at 200 and 400 Hz it was 7 to 8 dB down and not 6. The shape of a bell at 10 kHz while it is moved is within 0.04 dB of a bell in each (0.22 here in 0.21.0), and theirs is 211 samples late.

More than one note at once, all that comes out that is not the notes, with the band at the first number and the lowest of them 6 dB down:

| | 60 with 90 Hz | 100 with 100, 125, 150 | 400 with 400, 600 | 400 with 400, 50 | 1000 with 1000, 1010 |
|---|---|---|---|---|---|
| Ours, 0.23.0 | -146 | -146 | -147 | -148 | -25 |
| Kirchhoff-EQ | -42 | -40 | -131 | -56 | -23 |
| Nova GE | -37 | -33 | -56 | -75 | -21 |

The last is a sound that swells ten times a second, and a band with these times ought to follow it.

Four bells cost 0.5% of a core here and 0.9 there in blocks of 512, and 0.9 and 1.0 in blocks of 64. Four that follow the level cost 1.7 here, 1.8 in Kirchhoff-EQ and 5.4 in Nova GE in blocks of 512, and 2.1, 2.6 and 5.5 in blocks of 64.

### Other makers' models of the same old units

Each allowed its best gain, and its best pitch where it has a dial and not a switch. **Ours has the advantage of the ground**: these are the published points its curves were checked against, of one unit each, and another maker may have modelled another unit. A model far from them is not thereby wrong.

- **The console of about 1970.** Mean of the worst error over sixteen curves: ours 0.29 dB, Lindell 80 Channel 0.56, Kirchhoff-EQ's 2.7 (its gain stops at 18 dB). That a model made by others from the same kind of module comes within a dB of the same chart nearly everywhere is the best word there is that the chart is typical.
- **The passive one.** Mean of the worst over nine: ours 0.31, Kirchhoff-EQ's 0.94. Lindell PEX-500 is 3.9 off, most of it in where its dials stand and how far its high cut goes, so it is likely of another unit.
- **The passive ones' bells.** As a share of how narrow each is turned all the way, ours at 5 kHz are 1.74, 1.08, 0.86 and 0.84 for 1, 3, 6 and 10 dB of lift, and Kirchhoff-EQ's 1.85, 1.11, 0.87 and 0.84. At 500 Hz ours are 2.82, 1.44 and 1.06 for 1, 3 and 6, and its 3.74, 1.56 and 1.09; for a cut of 1, 3 and 6 dB ours are 0.64, 0.60 and 0.74, and its 0.78, 0.64 and 0.75. So two makers working apart have the same thing happen, and differ most at a decibel, where a bell's width is heard least. Lindell PEX-500's bell keeps one width at every gain, which the circuit does not.
- **The later console's assumed parts hold.** Its chart shows no shelf at a part turn and no low one, so both were assumed. bx_console SSL 9000 J, of a console of the same family, has the two kinds by a switch as ours does. In one its shelves dip before they turn at every gain from 4 to 16 dB, high and low alike (by 0.5 to 1.9 dB for the high one, 0.2 to 1.0 for the low; ours, at the pitch that fits all four best, 0.3 to 1.2 and 0.2 to 1.2), and in the other neither does. Ours is within 1.5 dB of it throughout, and it is another console.
- **The first parametric's successor, and two makers who do not agree.** Both name the Sontec MEP-250 or its kind. AMEK EQ 250's shelves do what the older unit's circuit says one should: 6 dB an octave, a turn that stays within a tenth from 1 dB of lift to 12 (1730 to 1890 Hz for the high one), and a flat end that comes up with the gain, by 2.7 to 3.8 dB with 12, where the older unit's own chart has 0.9. Kirchhoff-EQ's, which its manual calls very different from common ones, are not shelves: each is a bell nearly five octaves wide centred on its dial, one filter within 0.05 dB for its high one and 0.7 for its low one, and set to 200 Hz with 10 dB it is back down to 2 dB at 20 Hz. A clean bell with its Width at 0.2 is that. Nothing was found that says which of the two the unit is nearer, and ours is of the one before it, whose maker's drawing and chart there are.
- **The one that only lifts.** Kirchhoff-EQ takes out the level that rises with it, as ours does, but not as a curve over nought: with 4 dB at 10 kHz it is under nought everywhere, by 2 dB at 20 kHz. Maag EQ4's own plugin is the unit's shelf with its level left in: all the way up its five places are 5.6 dB up at the bottom and 20.7 at the top, a rise of 15 where the unit as measured has 12.8.
- **All 32 of Kirchhoff-EQ's, by what draws them here.** Each was measured at every gain to 15 dB and one curve, pitch and width of ours was held to all of them, which is harder than fitting each. 26 are within 0.7 dB at the furthest, most within 0.3. Its six cuts named for two consoles and a valve unit are clean cuts of 12 dB an octave, within 0.03. The six that are further off: a British high pass (1.7 dB, steeper than 12 dB an octave and less than 18), that desk's high shelf (1.1), one console's low middle bell (0.85), a tone control's two shelves (1.4 and 2.6, whose loss with the knobs in the middle is left in the curve), and a valve unit's high boost, whose gain does not follow its number. Which circuits the first two are of was not found.
- **The stepped mastering one is a clean band there too.** Every place of both shelves of the Dangerous BAX EQ plugin is a clean shelf of 6 dB an octave within 0.15 dB.

What is not measured: how near two notes either tells apart when it turns only what stands out, since Kirchhoff-EQ has nothing of the kind.

## Where it is under

Against FabFilter Pro-Q 4 and Kirchhoff-EQ, plainly:

- **The steepest cut at the very top**: a 96 dB an octave high cut is within half a dB in its first 20 dB put up to 18 kHz at 44.1 kHz, and a dB put at 19.5 kHz. Everything else is no longer under on this count.
- **Phase**: linear phase goes to 1.5 s, as Pro-Q 4's does, and fits the smallest buffers there at 48 kHz; at 96 kHz not while a band is moved at 1.5 s, nor past 340 ms with several bands following the level in it. Bands that follow the level are linear in it only with long filters of their own and only where the parts allow, and a quarter of a dB out on their sides at a range of 24 (0.04 at 12). One way of running has an analog equaliser's phase (above), as Pro-Q's Natural Phase and Kirchhoff's Analog do, and neither says how near theirs is; ours is not for a wall, nor for a band as it moves. Kirchhoff-EQ has one mixed between that and linear too, from a pitch that can be set as ours can, and for as much delay ours is linear further down and nearer (measured, above).
- **Dynamic bands**: one that turns what stands out goes by itself where it is and nowhere else, and how long a level is averaged for before it counts cannot be chosen, as it can in ZL Equalizer 2. How soft the threshold is was listed here as well until 31 December 2026, and was never missing: the knee in that maker's manual is the span of level the gain moves over, which is what Reach is, measured from where it begins and not from its middle. Bands hear ahead by 5, 10 or 20 ms and nothing between. One threshold a band, moving either over it or under it: a band that does both is two of the 24, shown and moved as one, where Kirchhoff-EQ has both in one. Bands that turn only what stands out are late by 50 ms at the least and 96 as they come. How wide what they turn is, Pro-Q 4's [density](https://www.fabfilter.com/help/pro-q/using/spectral-dynamics), is our spread. Both have a choice of three resolutions: at 44.1 kHz ours are 54, 104 and 202 ms late and Pro-Q 4's [70, 116 and 209](https://www.fabfilter.com/help/pro-q/using/processingmode), which take linear phase in where ours adds to it. Which tells nearer notes apart has not been measured side by side.
- **Slopes**: any whole number of dB an octave from 1 to 96 for cuts, which then have a wall, and for shelves and tilts, of which the one of 12 has a width of its own; 12 to 48 for a bell with a flat top and for the sides of a notch and a band pass, counted on each side. Kirchhoff-EQ says 12 to 96 for the same, counting both sides together: measured, its band pass of 96 falls by 48 dB an octave and its 12 by 6, so the steepest is as steep as ours. Pro-Q 4's has not been measured. Every one of them with a gain follows the level. Pro-Q 4's go to nothing at all, which is no band. A slope being dragged is a run of short crossings, not a glide. A band between two sixes takes about twice what one of them does.
- **Shapes**: nine old units' curves, 27 kinds of band between them (nine high shelves, eight low ones, seven bells, two low cuts and a high one), where Kirchhoff-EQ has 32. Six of its are nothing of ours within 0.7 dB (above): a British high pass and high shelf, a console's low middle bell, a tone control's two and a valve unit's high boost.
- **Bands**: 24, as Pro-Q; Kirchhoff-EQ has 32.
- **Stereo only**: no surround.

### What meeting them takes

Set down on 30 December 2026, so that the verdict is not moved to fit the work. `kit/benchmarks.json` says `under` until someone who works on Pro-Q 4 or Kirchhoff-EQ every day could sit down at ours and not go without anything they reach for. A threshold that goes on following the sound, one band that goes both ways, linear phase as long as Pro-Q 4's and several other tracks on the picture were on this list with what is left, and were done the same day. **More old units** was the last of it: thirty-two is a count, and what is wanted is one of each kind a person asks for by name: a passive one, a console with bells that keep their width and one whose bells do not, a stepped mastering one, and a tone control. All five were there by the end of the same day, each held to figures published of a unit (above), and the verdict is `meets`.

Not asked for, and said in its gap all the same: surround, more than 24 bands, how far down a cut's slope is right, and tenths of a dB past 18 kHz. `exceeds` may have no gap, so those would have to go first. That was for the equaliser as a whole. Held by itself, the part that is old units' curves was `under` until a console channel with a cut at each end was in, and is `meets` since: of its one leader's 32, 26 are to be had here within 0.7 dB.

### The parts, each by itself

On 31 December 2026 the one entry for all of it became nineteen, a part for each thing a person sets out to do, with its leaders looked up again that day at their makers' own pages. As a whole it was `meets`; in parts, three are past their leaders and sixteen meet them. What is missing in each is its gap in `kit/benchmarks.json`, and the last column is what would be done first about it.

| Part | What a person does | Verdict | Next |
| --- | --- | --- | --- |
| `eq-set-a-band` | Putting a band on an equaliser's picture and setting it there | meets | The picture closer in at a pitch, then to 30 kHz |
| `eq-several-bands` | Working on several bands at once, and taking bands from one place to another | meets | Several listened to at once, then a run of them chosen in one press |
| `eq-scale-all` | Turning all that an equaliser does up or down, at once | exceeds |  |
| `eq-by-note` | Putting a band on a note | exceeds |  |
| `eq-draw-a-curve` | Drawing the curve wanted by hand and having the bands made for it | meets | The bands offered shown as the stroke goes, then the two side by side with one set of curves, which needs Pro-Q 4 here |
| `eq-shapes` | The shapes a band can have, and how steep each can be | meets | A cut that does a part of itself, which the handle for all of them could then turn too; then a bell with a sharp top |
| `eq-true-to-analog` | A band that is the curve drawn, up to the top of hearing, with no delay and as it is moved | meets | Pro-Q 4 run beside it, which needs it installed; then a cut that is right further down its slope |
| `eq-phase` | Choosing what an equaliser does to the timing of the sound, and what that costs in delay | meets | The cost of linear phase brought to Kirchhoff-EQ's, which would also let 1.5 s be moved at 96 kHz |
| `eq-old-units` | An old unit's curves, by the unit | meets | A tone control with its loss left in, then more units with a published drawing |
| `eq-follows-level` | A band whose gain moves with how loud the sound is | meets | How long a level is averaged for, then what a band is held against at a pitch of its own, then one band both ways that takes one place |
| `eq-stands-out` | Turning only what stands out within a band | meets | A threshold that goes by how far a pitch stands out and not how loud it is |
| `eq-see-the-sound` | Seeing the sound behind the curve, going in and coming out | meets | What comes in shown alone, then the picture closer in at a pitch |
| `eq-take-a-peak` | Finding what sticks out of the sound and putting a band on it | meets | Pro-Q 4 run beside it on the same sounds, for what each finds and how wide it makes it, which needs it installed; then a pitch by every ring where there is room |
| `eq-beside-another` | Seeing where another track is in the way of this one | meets | What each pitch loses to the other by a published model of partial loudness, in the place of 9 dB |
| `eq-match-tone` | Making one sound stand as another does | meets | Sounds kept by name, a curve for a balanced sound, and a stretch of pitches to match |
| `eq-listen` | Hearing a band alone, to find where it should be | meets | What a band changes in linear phase, from a second long filter without it while it is listened to |
| `eq-auto-gain` | Taking back what the bands add, so a curve is not liked for being louder | exceeds |  |
| `eq-parts-of-the-sound` | Equalising one side, the middle or the sides by itself | meets | A band placed anywhere between left and right, or between middle and sides |
| `eq-either-side` | An equaliser before and after what another effect does | meets | The curve of either drawn behind the plugin's own picture, then what in the room hides the sound found and offered as bands |

Looking them up again found what the one entry had not said: the piano's keys were only to look at, a peak was looked for in one held moment, a band could be heard only after every band and only as loud as it was, and what Match measured could not be kept. Those four were put right the same day, and Freeze gathers since. Still so: a band cannot stand anywhere between left and right, and gains dragged together are not scaled against each other. It also took a claim away: ZL Equalizer 2's gain scale goes under nothing as ours does, by its published source, so that is not past anybody.

## The inductor

The owner raised an equaliser built on an inductor that can be leaned on as the kit's transformer can. It is not in this: the leaders keep their clean equaliser free of anything that bends (Kirchhoff-EQ's models of old units are, in its own words, their linear parts only), and a band that bends cannot promise that the curve drawn is the sound. It is a good piece for the kit on its own and for daily plugins: a resonant band whose inductance falls as the flux in its core rises (Moro and McPherson, "Approximating Non-Linear Inductors Using Time-Variant Linear Filters", 2015), so that pushed hard at the bottom it shifts up, widens and adds harmonics. What that would not give is the way the bands of a passive equaliser lean on one another, which is the circuit and not the inductor, and needs the whole circuit modelled. It is built next to the transformer, not inside the equaliser: `kit_dsp::Inductor`, with the transformer's levers (`docs/tone.md`, "Inductor").

## Sources

- Alberto Barrera Herrero, "Pultec EQP-1A Modeling with Wave Digital Filters", master's thesis, Universitat Pompeu Fabra, 2023, with the circuit, its parts and a unit's measured curves (CC BY 4.0): https://zenodo.org/records/8382764
- Barrera, Lizarraga-Seijas and Font, "Modeling the Pultec EQP-1A with Wave Digital Filters", Sound and Music Computing Conference 2024: https://smcnetwork.org/smc2024/papers/SMC2024_paper_id132.pdf
- Drawings of both passive units, traced from them: https://gyraf.dk/gy_pd/pultec/pultec.htm
- An analysis of the feedback tone control: https://www.guitarscience.net/tsc/circuit_analysis/baxandall_2.pdf
- An analysis of a console's shelves, without its values: https://www.guitarscience.net/tsc/circuit_analysis/nevehilo.pdf
- A review with an analyser's chart of a console module's bands and high pass, all the way up and down: https://www.soundonsound.com/reviews/neve-1073n
- Another maker's, its high pass swept: https://www.production-expert.com/production-expert-1/2019/3/21/measuring-the-high-pass-filter-on-a-1073-using-fuzzmeasure-see-the-sound-of-your-hardware
- A later console's equaliser, with its maker's chart of both kinds of bell and shelf: https://www.fullcompass.com/common/files/14133-Manual.pdf
- P. J. Baxandall, "Negative-Feedback Tone Control", Wireless World, October 1952, with its parts and its measured curves: https://effectrode.com/wp-content/uploads/2018/09/negative_feedback_tone_baxandall.pdf
- A review with an analyser's charts of an equaliser whose top shelf only lifts: https://www.soundonsound.com/reviews/maag-audio-eq4m
- George Massenburg, "Parametric Equalization", 42nd Convention of the Audio Engineering Society, 1972: https://massenburg.com/wp-content/uploads/2019/03/ParaEQ.pdf
- The technical manual of the ITI MEP-130, with its drawing, parts list and shelving chart: https://static1.squarespace.com/static/6573cd2b4faa7426c5aef03d/t/658242f2fa6e1c1ca01b5244/1703035641062/ITI-MEP-130-Parametric-Equalizer-Channel-Module-Technical-Manual.pdf
- The history of that module: https://matlefflerschulman.com/mastering-articles/the-history-of-my-iti-audio-mep-130-parametric-mastering-eq-modules
- The technical manual of the Neve 1081, with the drawings of the module, its amplifiers and its switches, and its parts list: https://archive.org/details/neve_Neve_1081_manual
- A stepped mastering equaliser's manual, with an analyser's charts: https://images.equipboard.com/uploads/item/manual/4738/dangerous-music-bax-eq-manual.pdf
- Kirchhoff-EQ's manual, on its curves of old units: https://files.plugin-alliance.com/products/tbt_kirchhoff-eq/tbt_kirchhoff-eq_manual.pdf
- Martin Vicanek, "Matched Second Order Digital Filters", 2016: https://vicanek.de/articles/BiquadFits.pdf
- Martin Vicanek, "Matched Two-Pole Digital Shelving Filters": https://vicanek.de/articles/2poleShelvingFits.pdf
- Aaron Wishnick, "Time-Varying Filters for Musical Applications", DAFx-14.
- Andrew Simper, "Solving the Continuous SVF Equations Using Trapezoidal Integration and Equivalent Currents", 2013.
- FabFilter Pro-Q 4, processing modes: https://www.fabfilter.com/help/pro-q/using/processingmode
- Three-Body Technology Kirchhoff-EQ: https://www.threebodytech.com/en/products/kirchhoffeq
- ZL Equalizer 2 manual: https://zl-audio.github.io/plugins/zlequalizer2/manual/
