# Transients

A sound is partly things starting and partly things going on. A drum
is nearly all start; an organ note is nearly all going on; most music
is both at once. A tool that can tell the two apart can treat them
apart: a limiter can let a strike through to its clipper and ride the
rest gently, an equaliser can brighten the strikes and leave the
notes, a reverb can keep the strikes dry.

The owner asked for this on 7 December 2026, as the piece of the kit
that goes in before the limiter (`docs/limiter.md`): every limiter at
the top of the field steers by where the transients are, so reading
them a little better than the leaders is a lever on everything the
limiter does. This is what the leaders ship, what the research offers,
what is built so far, what it was measured to do, and where it is
under.

## What is built, and what is not

**Built: the reading.** `kit_dsp::Transients` says, at every sample
and with no delay, how strongly each of twenty bands of pitch is
striking, and how much of the whole sound is.

**Built: the split by band.** `kit_dsp::TransientSplit` gives the
strikes and the rest as two sounds, 1 to 5 ms late, that sum to the
sound exactly.

**Built, for the tests only: the reference.** The best published
split, which has the whole sound in hand, run on the same made
sounds: a number to say how far under the best the kit's split is.

**Not built:** a split fine enough to part a strike from a note at
nearly the same pitch, which takes longer to wait and a finer view
of pitch than a few milliseconds allow. That is step 4 below, and
until it is done the kit is under the leaders that ship one.

Neither is a tool in `scripts/benchmarks.js`'s `TOOLS` yet. They
become one when they have settings a plugin takes and a face on the
page; the face is drawn on the design canvas first.

## What the leaders do

| Who | What it does | What it costs |
|---|---|---|
| SPL Transient Designer | One fast and one slow follower on the whole sound; their difference turns a gain. No threshold, so it works at any level | No delay. One band |
| Eventide SplitEQ, Physion | A true split into two sounds that sum to the input. Peaks of the spectrum that hold still from frame to frame are tonal; the rest is transient. Patented | 3,592 samples at 44.1 and 48 kHz, about 75 to 82 ms. Eventide's own guide says it is not for playing through |
| oeksound spiff | Gain worked out in the spectrum, frame by frame, cutting or boosting what is striking | 4,288 to 5,056 samples at 48 kHz in one review's measurement |
| Newfangled Punctuate, Elevate | 26 bands spaced on the mel scale, a shaper on each, with a control for how far the bands move together | Not published |
| iZotope Ozone 12 | A transient and sustain mode in most modules, method not published; in its limiter, strikes are emphasised before limiting and linked across the sides apart from the rest | Not published |
| Tone Projects Uni-L | Reads transients to steer a limiter: a strike can have its own lookahead, or be sent to the clipper. The sound itself is never split | The limiter's own lookahead |

Two things stand out. Nobody publishes a measurement of how well
their split works: every claim found is a maker's or a reviewer's
word. And the two true splits cost 75 ms and more, which rules them
out while playing. Limiters, which cannot wait that long, split only
what steers them.

## What the research offers

- **The difference of two followers**, in decibels and in each band
  of pitch: no delay, and the same answer at any level. This is the
  reading.
- **Detectors from codecs.** Opus decides in a few milliseconds
  whether a frame holds a strike, so it can switch to short blocks
  and keep the strike from smearing backward. Its thresholds are in
  its source.
- **Median filtering of the spectrum** (Fitzgerald, 2010; Driedger,
  Müller and Disch, 2014): what lasts along time is a note, what
  spans pitch at one moment is a strike. Simple, and public.
- **Sines, transients and noise by soft masks at two resolutions**
  (Fierro and Välimäki, 2023): the best that has been put to a blind
  test, and the one that gained most on transients. It works on a
  whole file, with windows of 185 ms and 11 ms, and its authors say
  it struggles with vibrato.
- **Neural separators** part drums from the rest of a mix, not
  strikes from notes, leave audible bleed, do not sum back to the
  input, and are too heavy for the audio thread. Not used.

What the ear forgives sets the budget. A sound hides what comes up
to about 20 ms before it, and as little as 1.5 ms before a click; it
hides what follows it for 100 to 200 ms. So the error that is heard
is a strike's energy arriving early. Errors just after a strike are
well covered.

## The plan

One reading and one split, at four costs in delay. In every one the
rest is the delayed input less the strikes, so the two sum back to
the input exactly, by construction and not by the luck of the
windows.

| Step | What | Delay | State |
|---|---|---|---|
| 1 | The reading: each band's strength and the whole's, with the tests and the made sounds that prove it | None | Built |
| 2 | A split by band: each band's strikes are a share of the band, the rest is the input less those | 1 to 5 ms | Built |
| 3 | The offline reference: the two-resolution soft masks, to measure every quicker split against | A file | Built, for the tests |
| 4 | A split by soft masks in the spectrum, short windows high up and longer ones low down | 10 to 25 ms | Next |
| 5 | Hardening: vibrato and fast slides | | |
| 6 | The leaders' own splits measured on the same made sounds, and a listening test | | |

Step 4 is where the kit can stand over the leaders on a number: a
split comparable to theirs at a quarter of the delay. Step 6 is the
only way to know it has.

## How the reading works

**Twenty bands, spaced as the ear's are, but not at the bottom.**
From 40 Hz to 16 kHz, a little under two of the ear's own bands apart
(Glasberg and Moore's scale) and as wide as they are apart, so
neighbours meet half way down. The ear's bands are 30 Hz wide at the
bottom, and a band that narrow takes 15 ms to say anything has
happened in it, too long to wait for a kick. So under 327 Hz the
bands are 114 Hz apart and as wide, as the mel scale's are: a strike
low down is read twice as soon, for telling one bass note from the
next no better.

**Two filters in a row to a band.** Each is a state variable
filter, which has no ringing before a sound, only after. Linear
phase filters would ring before every strike, and that is the one
error the ear does not forgive. One filter alone lets a loud note
far below a band leak into it only 6 dB an octave down; with two it
is 12, and a click over a tone two octaves under it is then read as
the click and not as half the tone.

**Power with no ripple.** A follower on a filter's output has to
smooth away the wave itself before it can see the level, and that
smoothing is delay. The state variable filter gives three outputs a
quarter turn apart, and the band output squared less the low times
the high is a steady tone's power exactly, with no ripple at all. So
nothing has to be smoothed but the sound's own unsteadiness.

**A quick reading and a slow one.** Each band's power is read twice:
quickly, over three of the band's own wobbles (a band of noise
wobbles at the pace of its width, so a narrow low band is read more
slowly than a wide high one: 13 ms at the bottom, 6 ms at 1 kHz,
under half a millisecond at the top), and slowly, eight times as
long, following the quick one. A band is striking when its quick
reading stands over the slow one. The two are compared as a ratio,
so the same sound 40 dB down reads the same.

**What a neighbour has lost is not new.** A note that slides, bends
or sweeps from one band into the next is the same note going on. So
a band is held against what it held a moment ago and what its
neighbours have lost since: the band a note arrives in gains what
the band it left has lost, and nothing strikes. A strike beside a
loud steady note is still a strike, since the note has lost nothing.
(The first version held each band against the most its neighbours
held. That kept sliding notes quiet, and also hid a kick over a
bass note 7 dB under it.)

**What cannot be heard beside the rest does not count.** A band
whose power is a millionth of the whole sound's is treated as
silent, however far it stands over itself.

**Both sides as one.** Each band's power is the left's and the
right's together, so a strike on one side reads as it would in the
middle and the reading cannot pull the two sides apart.

**Sensitivity** is how far the quick reading must stand over the
slow one to start counting: 5.4 dB as it comes, from 24 dB at its
dullest to 1.2 dB at its keenest. As far again and it counts in
full.

**Length** is how long a strike's reading takes to fall away once
the sound stops rising: 15 ms at 1 kHz as it comes, longer low down
and shorter high up (46 ms at 40 Hz, 6 ms at 16 kHz), since a kick's
strike lasts longer than a hat's. Tilt sets how much longer.

**What comes out.** For each band, a strength from 0 to 1. For the
whole, `share`, how much of the sound's power is in bands that are
striking, and `most`, the most any band is. No delay is reported
because there is none.

## How the split works

**Bands made by smoothing.** The sound is smoothed a little, then
that is smoothed more, and so on down nine or ten rungs. The top
band is the sound less its first smoothing; each band under it is
one smoothing less the next; the lowest is the last smoothing. Added
up they are the sound, whatever the smoothings are, so the split
sums exactly without any filter having to be right.

**Smoothing by running means.** Each rung is two running means of
what the rung above let through. A running mean has no ringing at
all, before or after: a click comes out as one smooth bump. A few in
a row are near enough a Gaussian, which of all smoothings spreads a
sound least in time for how sharply it parts pitch. That is why a
few milliseconds reach as low as they do: within 5 ms the lowest
crossover is at 211 Hz, where a steep linear phase filter no longer
than that takes some 650 Hz to get from passing to stopping. What it
gives up is steepness: each band is two octaves wide at its skirts.

**How much of a band is the strike.** Not all of it, unless the
band was empty before. The reading keeps what each band held as its
strike began, and the strike's share of the band is how far the
band's power now stands over that: all of it over silence, two
thirds when the strike has twice the power of a note already there.
A hit that dies away takes its share down with it. One that does
not, a new note, is let go when its reading's length runs out.

**A strike follows its note.** A kick's pitch falls through the
bands as it rings. A band the note slides into from a striking
neighbour is part of the same strike.

**Bands open a little early.** The reading takes a moment to notice
a strike, and each band's own smoothing has spread the strike a
little ahead of itself. So each band is open in full before the
reading says so, by a millisecond or by one turn of the highest
pitch in the band where that is longer, and opens gradually before
that. Only what was already in a band about to strike is let through
early. The shares are smoothed at a steady cost: the most of the
last few, then the mean of that.

**Both sides alike.** One share for each band, applied to left and
right, so each part keeps the sound where it was between the sides.

**The wait.** `TransientSplit::new(rate, within_ms)` fits as many
rungs as the wait allows: 7 bands in 0.8 ms, 8 in 1.4 ms and 10 in
4.2 ms at 48 kHz, and about the same at other rates.

## What the reading was measured to do

All of this is on sounds made by the tests, each the same every
time. Print it with
`cargo test --release -p kit-dsp what_the_transients_read -- --ignored --nocapture`.
The tests hold it to the plain ones; the rest is here so nobody has
to take the tests' word for the margins.

| What | Read |
|---|---|
| A steady tone, 50 Hz to 10 kHz, at 0, -20 and -40 dB | Nothing, exactly |
| A click on a steady tone | Found 0.02 ms after it starts |
| The same sound 40 dB down | The same, to a hundredth |
| A tone swept upward at up to 2 octaves a second | Nothing |
| The same at 5, 8, 12 and 20 octaves a second | 0.02, 0.30, 0.55, 0.89 |
| Vibrato six times a second, up to four semitones either way | Nothing |
| Tremolo of 6 or 12 dB, at 3, 6 and 12 times a second | Nothing |
| Tremolo of 20 dB at 3 times a second | 0.26 |
| Two minutes each of white and of pink noise | No strike found; 0.005% and 0.024% of its power read as striking |
| A hat 25 dB under a bass note | Full in its own bands, nothing in the bass's, under a tenth of the whole |
| A burst at 44.1, 48, 96 and 192 kHz | Found within 1 ms at each |

A hit of noise over steady noise at the same pitch, forty tries
each, by how far the hit stands over the bed. The hits begin at
once, which flatters the timing; how many are found is the fairer
number.

| Over the bed | Found, of 40, from 80 Hz to 10 kHz | Late at the middle |
|---|---|---|
| 6 dB | 19 to 25 | 1.0 to 1.4 ms |
| 10 dB | 40 | 0.5 ms |
| 15 dB | 40 | 0.2 to 0.3 ms |
| 25 dB | 40 | 0.1 ms |

Kicks, snares and hats dropped at 475 known places on a chord and
hiss, over two minutes, counted as found within 25 ms:

| The hits | Found | Claimed | Score (F) |
|---|---|---|---|
| All at full level | 475 | 475 | 1.000 |
| Each as much as 20 dB down | 309 | 309 | 0.788 |
| Each as much as 30 dB down | 206 | 206 | 0.605 |

The best plain detector that Böck and others measured working as
the sound arrives scored 0.803, on recordings of real music. The
score here is on made sounds and is not the same test: the made
sounds are easier, and say so. What the table does show is that it
claims nothing that is not there, and that what it misses is quiet
hits near the level of the hiss they sit in.

**What `most` does not say.** A note that fades in over a tenth of
a second in a band that was empty reads as a strike in that band,
in full, 12 ms in: against nothing, anything is a rise. It is a
strike of almost no power, and `share` and the split say so (below).
`most` alone does not, and nothing should steer by it alone.

How quick the quick reading is, and the least rise that counts,
were tried several ways against noise. Over two wobbles and 4.9 dB it
found 39 of 40 hits that stand 6 dB over their bed, and 4 to 8 false
strikes a minute in noise. Over three wobbles and 5.4 dB it finds 19
to 25 and none false in two minutes of each noise. That is where it
is set; keener is one turn of Sensitivity away.

## What the split was measured to do

Print it with
`cargo test --release -p kit-dsp what_the_split_does -- --ignored --nocapture`.
Each figure follows one thing of a mixture through the split
exactly: the shares the split worked out for the mixture are applied
to that thing alone. "Left" is how much of a hit is not in the
strikes, and "come with it" how much of what was under it is, both
as power in decibels against the thing itself. Within 5 ms at
48 kHz, 4.2 ms late.

| What | Measured |
|---|---|
| The two parts against the sound, at four rates | The same to 140 dB under full |
| The delay it reports | The delay measured, to the sample |
| A steady tone, vibrato, tremolo, a sweep | All in the rest: the strikes are silent |
| The same sound 40 dB down | Each part the same within 0.1 dB |
| A sound twice as loud on the left | Each part twice as loud on the left, to a millionth |
| What the strikes hold from 20 to 2 ms before a strike | 50 to 67 dB under their most |

| A strike over something | Left of the strike | Come with it |
|---|---|---|
| A burst at 6 kHz on a 440 Hz tone, 5 ms either side | -21 dB | -25 dB of the tone |
| A burst at 1.5 kHz on the same | -15 dB | -17 dB |
| One sample at full on the same | -13.5 dB | -26 dB |
| A hat 25 dB under a bass note, its first 5 ms | -16 dB | -81 dB of the bass |
| A kick over a bass note in its own band, its first 30 ms | -5.5 dB | -7 dB of the bass |

The last row is this split's limit said plainly. A kick and a bass
note in one band cannot be told apart by a share of the band: much
of the bass goes with the kick while it lasts, and some of the start
of the kick's body stays behind, because nothing can say in 4 ms
that a 50 Hz sound has begun. Step 4 is for that.

By how long a strike is taken to last, which is Length:

| | 15 ms | 30 ms | 60 ms |
|---|---|---|---|
| A kick alone: how much of its power is in the strikes | 72% | 85% | 95% |
| A hat's whole 30 ms: left in the rest | -5 dB | -9.5 dB | -14 dB |
| Hits on a chord: the chord in the strikes | -22 dB | -20.5 dB | -19 dB |
| The same: left of a kick's, a snare's, a hat's first 10 ms | -11, -8, -7 dB | -11, -10, -17 dB | -11, -11, -23 dB |
| The same: how true the rest is to the chord (-1 dB before) | 5 dB | 8.5 dB | 11 dB |
| The same: how true the strikes are to the hits (1 dB before) | 6 dB | 9.5 dB | 12 dB |

A note fading in at 1 kHz over one at 220 Hz, by how long it takes:
how much of the note's power goes to the strikes.

| Over 3 ms | 10 ms | 30 ms | 100 ms | 300 ms |
|---|---|---|---|---|
| -16 dB | -16 dB | -17 dB | -23 dB | -38 dB |

So a note with a sharp start gives the strikes its first few
milliseconds, a fortieth of its power, and a slow swell next to
nothing.

## The reference, and how far under it the split is

`kit/dsp/src/transient_reference.rs` is Fierro and Välimäki's split
into sines, transients and noise, in the tests only: Hann windows of
8192 and then 512 samples (171 and 11 ms at 48 kHz), a hop of an
eighth, medians over 200 ms and 500 Hz, and the soft bounds of their
paper. It has the whole sound and looks nearly 200 ms ahead. It is written
from the paper and from the numbers the authors give for their own
program; it has not been checked against their code. Its tests hold
it to what the paper says of it: the parts sum to the sound, a
steady tone is sines, a click is a transient, steady noise is mostly
noise. Print the table with
`cargo test --release -p kit-dsp what_the_reference_does -- --ignored --nocapture`.

The same sounds, measured the same way, its transients against the
kit's strikes:

| | The kit's split, 4.2 ms late | The reference, a whole file |
|---|---|---|
| A burst at 6 kHz on a 440 Hz tone: left, and tone come with it | -21, -25 dB | -45, -82 dB |
| A burst at 1.5 kHz on the same | -15, -17 dB | -38, -59 dB |
| One sample at full on the same | -13.5, -26 dB | -34, -73 dB |
| A hat 25 dB under a bass note, its first 5 ms: left, and bass come with it | -16, -81 dB | -49, -125 dB |
| The hat's whole 30 ms: left | -5 dB (-14 at a length of 60 ms) | -41 dB |
| Hits on a chord: the chord come with them | -22 dB | -32.5 dB |
| The same: left of a kick's, a snare's, a hat's first 10 ms | -11, -8, -7 dB | -18, -29, -40 dB |
| A note swelling in over 3, 30 and 100 ms: how much is taken | -16, -17, -23 dB | -28, -70, -92 dB |
| A kick alone: how much of its power is taken | 72% | 11% |
| A kick over a bass note: kick left, and bass come with it | -5.5, -7 dB | -2.5, -32 dB |
| From 20 to 2 ms ahead of a strike, against the part's most | -50 to -67 dB | -45 to -64 dB |
| Vibrato | Nothing | Nothing |

Three things in it.

**The reference parts a strike from a tone 20 to 30 dB more
cleanly** and more, and leaves the tone behind 40 to 60 dB better. That is
what waiting and a fine view of pitch buy, and it is the gap step 4
is for. A split at 10 to 25 ms will not close all of it: the
reference's long window alone is 171 ms.

**The two mean different things by a strike.** To the reference a
kick's body is a sine, which it is: it takes a ninth of a kick, and
leaves the body with the notes. The kit's split takes the body as
long as the strike is said to last. Neither is wrong. Which a
limiter wants, the body clipped with the click or ridden with the
bass, is for the limiter's own tests and a listener
(`docs/limiter.md`, Stage 2).

**Ahead of a strike the kit's split is as clean or cleaner.** The
reference's short window spreads a strike 5 ms either side of
itself. The kit's bands are spread less, and open no sooner than
they have to.

## Where it is under

- **The split is coarse.** Bands two octaves wide at the skirts, and
  one share a band: 20 to 30 dB under the reference at parting a
  strike from a tone. The leaders that split a sound part a strike
  from a note at the same pitch; this cannot. Step 4.
- **Low strikes are found late.** A tenth of the power of a kick's
  first 5 ms stays in the rest, where a fiftieth of a hat's does,
  and the reading of a kick's low end comes several milliseconds
  after its click.
- **A faint strike in a busy band is missed about half the time.**
  One 6 dB over steady noise at its own pitch is found 19 to 25
  times in 40, and one 10 dB over every time.
- **Fast sweeps read as strikes.** Above 5 octaves a second a
  sweeping tone begins to, in full by 20. The first version read
  nothing to 20, at the price of the kick over the bass.
- **`most` is full for a faint swell**, as said above.
- **`share` is small for a short click on a loud note** (0.14 to
  0.17), because a click has little power even when it sets the
  peak. Whether a limiter steers better by power or by peak is
  settled when the limiter takes it (`docs/limiter.md`, Stage 1),
  not guessed here.
- **None of the leaders has been measured on these sounds**, so "a
  little better than the competitors" is not yet a claim. Step 6.
- **Nobody has listened to either part.** Every figure here is a
  sum. Whether the strikes sound like strikes is not known.
- **Real recordings were not used.** The sets the papers use (IDMT,
  ENST, MUSDB18) are licensed for research only, so the tests make
  their own sounds. A score on real drums would mean more.

## What it costs

The reading: 104 ns a sample on both sides at 48 kHz in steady
noise and 126 ns with a hit every fifth of a second, 0.50% and 0.61%
of a core (`docs/performance.md`). The split, which has the reading
in it: 215 to 303 ns, 1.0% to 1.5%, the more for a longer wait, and
its slowest 16 samples take 6% to 9% of their time. The reading is
built twice, once for any processor and once for one that does four
doubles at a time (AVX2), chosen once as it is made; the second
build does the same sums in the same order, and a test holds the two
to the same numbers to the last bit. Without it the reading is
0.87%.

## What is not taken, and why

- **Eventide's way** (US 10,430,154 B2, to about September 2037):
  sorting the spectrum's peaks by how still they hold from frame to
  frame, and the two-dictionary alternative its patent names.
- **The structure tensor** (Fraunhofer, US 10,770,051), which handles
  vibrato best in the one blind test. The research suggested it as
  an option for the offline reference; it is patented, so it is not
  one.
- **Linear phase band filters in the reading**, which ring before a
  strike. The split's bands are linear phase and do not ring: a
  running mean cannot.
- **Neural separators** in the sound's path.

Free to use, by their dates and their publication: the difference
of two followers, median filtering (2010), the two-stage split
(2014), the soft masks (2017 to 2023), the codecs' detectors, and
bands made as differences of smoothings, which is as old as image
processing. None of this is a lawyer's opinion.

## Not verified

- No SPL patent could be found; one was said to exist in 2005.
- spiff's latency and cost are one reviewer's measurement.
- Punctuate's and Ozone's delays are not published.
- Many products were not read at all: Sonnox Envolution, Native
  Instruments Transient Master, Waves Trans-X and Smack Attack, Boz
  Transgressor, Kilohearts, Zynaptiq, Soundtheory, sonible, Melda,
  Voxengo, Flux, elysia, Cableguys and others.
- Of the papers, these were not read first-hand: Bello and others'
  2005 tutorial, Dixon 2006, Ono 2008, Verma and Levine, Daudet and
  Torrésani, Fastl and Zwicker directly.
- Every threshold in the tests is this project's own, drawn from
  what the ear masks. None is an industry's.

## Sources

- Fierro and Välimäki, "Enhanced Fuzzy Decomposition of Sound Into
  Sines, Transients, and Noise", JAES 71(7/8), 2023:
  https://arxiv.org/html/2210.14041v2
- Eventide's patent, US 10,430,154 B2:
  https://patents.google.com/patent/US10430154B2/en
- Eventide SplitEQ 2 user guide:
  https://downloads.eventideaudio.com/manuals/plug-ins/SplitEQ+2+User+Guide.pdf
- Eventide on structural effects:
  https://www.eventideaudio.com/blog/an-introduction-to-structural-effects/
- oeksound spiff manual: https://oeksound.com/manuals/spiff/
- spiff measured in review:
  https://gearspace.com/board/reviews/1378684-oeksound-spiff.html
- Newfangled Punctuate: https://www.eventideaudio.com/plug-ins/punctuate/
- Tone Projects Uni-L manual:
  https://www.toneprojects.com/download/Tone_Projects_Uni-L_Manual.pdf
- iZotope on limiters and transient emphasis:
  https://izotope.com/community/blog/an-introduction-to-limiters-and-how-to-use-them
- SPL Transient Designer, reviewed:
  https://www.soundonsound.com/reviews/spl-transient-designer
- SPL Transient Designer manual:
  https://spl.audio/wp-content/uploads/transient_designer_2_9946_manual.pdf
- Böck, Krebs and Schedl, online onset detection compared, ISMIR 2012:
  https://www.cp.jku.at/research/papers/Boeck_etal_ISMIR_2012.pdf
- Böck and Widmer, SuperFlux, DAFx-13:
  https://www.dafx.de/paper-archive/2013/papers/09.dafx2013_submission_12.pdf
- Röbel, transient detection by a peak's centre of gravity:
  http://articles.ircam.fr/textes/Roebel03a/index.pdf
- Fitzgerald, median filtering, DAFx-10:
  https://arrow.tudublin.ie/cgi/viewcontent.cgi?article=1078&context=argcon
- Driedger, Müller and Disch's split, as taught:
  https://www.audiolabs-erlangen.de/resources/MIR/FMP/C8/C8S1_HRPS.html
- Fraunhofer's patent, US 10,770,051:
  https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10770051
- Opus's transient detector, in its source:
  https://github.com/cisco/opus/blob/master/celt/celt_encoder.c
- HS-TasNet, a neural separator at 23 ms: https://arxiv.org/abs/2402.17701
- Moore on masking in time:
  https://www.math.ucdavis.edu/~saito/data/auditory/moore_psychoacoustics.pdf
- Fenton and Lee, a model of punch, JAES 67(6), 2019:
  https://www.researchgate.net/publication/333687748_A_Perceptual_Model_of_Punch_Based_on_Weighted_Transient_Loudness
- The drum sets and their licences:
  https://www.idmt.fraunhofer.de/en/publications/datasets/drums.html
