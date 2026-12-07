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

**Built:** the reading. `kit_dsp::Transients` says, at every sample
and with no delay, how strongly each of twenty bands of pitch is
striking, and how much of the whole sound is.

**Not built:** the split. Nothing here yet gives a plugin the strikes
and the rest as two sounds. That is the next four steps below, and
until they are done the kit is under every leader that ships a split.

It is not a tool in `scripts/benchmarks.js`'s `TOOLS` yet. It becomes
one when it has settings a plugin takes and a face on the page; the
face is drawn on the design canvas first.

## What the leaders do

| Who | What it does | What it costs |
|---|---|---|
| SPL Transient Designer | One fast and one slow follower on the whole sound; their difference turns a gain. No threshold, so it works at any level | No delay. One band |
| Eventide SplitEQ, Physion | A true split into two sounds that sum to the input. Peaks of the spectrum that hold still from frame to frame are tonal; the rest is transient. Patented | 3,592 samples at 44.1 and 48 kHz, about 75 to 82 ms. Eventide's own guide says it is not for playing through |
| oeksound spiff | Gain worked out in the spectrum, frame by frame, cutting or boosting what is striking | 4,288 to 5,056 samples at 48 kHz in one review's measurement |
| Newfangled Punctuate, Elevate | 26 bands spaced as the ear's are, a shaper on each, with a control for how far the bands move together | Not published |
| iZotope Ozone 12 | A transient and sustain mode in most modules, method not published; in its limiter, strikes are emphasised before limiting and linked across the sides apart from the rest | Not published |
| Tone Projects Uni-L | Reads transients to steer a limiter: a strike can have its own lookahead, or be sent to the clipper. The sound itself is never split | The limiter's own lookahead |

Two things stand out. Nobody publishes a measurement of how well
their split works: every claim found is a maker's or a reviewer's
word. And the two true splits cost 75 ms and more, which rules them
out while playing. Limiters, which cannot wait that long, split only
what steers them.

## What the research offers

- **The difference of two followers**, in decibels and in each band
  of pitch: no delay, and the same answer at any level. This is what
  is built.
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
| 2 | A split by band: each band's strikes are its strength times the band, the rest is the input less those | 1 to 5 ms | Next |
| 3 | The offline reference: the two-resolution soft masks, to measure every quicker split against | A file | |
| 4 | A split by soft masks in the spectrum, short windows high up and longer ones low down | 10 to 25 ms | |
| 5 | Hardening: a mask the two sides share, and vibrato | | |
| 6 | The leaders' own splits measured on the same made sounds, and a listening test | | |

Step 4 is where the kit can stand over the leaders on a number: a
split comparable to theirs at a quarter of the delay. Step 6 is the
only way to know it has.

## How the reading works

**Twenty bands, spaced as the ear's are.** From 40 Hz to 16 kHz, two
of the ear's own bands apart (Glasberg and Moore's scale) and as wide
as they are apart, so neighbours meet half way down. Each is a state
variable filter, which has no ringing before a sound, only after.
Linear phase filters would ring before every strike, and that is the
one error the ear does not forgive.

**Power with no ripple.** A follower on a filter's output has to
smooth away the wave itself before it can see the level, and that
smoothing is delay. The state variable filter gives three outputs a
quarter turn apart, and the band output squared less the low times
the high is a steady tone's power exactly, with no ripple at all. So
nothing has to be smoothed but the sound's own unsteadiness.

**A quick reading and a slow one.** Each band's power is read twice:
quickly, over two of the band's own wobbles (a band of noise wobbles
at the pace of its width, so a narrow low band is read more slowly
than a wide high one), and slowly, eight times as long, following
the quick one. A band is striking when its quick reading stands over
the slow one. The two are compared as a ratio, so the same sound
40 dB down reads the same.

**Each band is held against its neighbours.** The slow reading a
band is compared with is the most of its own and the bands either
side. A note that slides, bends or sweeps from one band into the
next is then the same note going on. Without this a kick's falling
pitch read as new strikes on the way down.

**What cannot be heard beside the rest does not count.** A band
whose power is a millionth of the whole sound's is treated as
silent, however far it stands over itself.

**Both sides as one.** Each band's power is the left's and the
right's together, so a strike on one side reads as it would in the
middle and the reading cannot pull the two sides apart.

**Sensitivity** is how far the quick reading must stand over the
slow one to start counting: 4.9 dB as it comes, from 24 dB at its
dullest to 1 dB at its keenest. As far again and it counts in full.

**Length** is how long a strike's reading takes to fall away once
the sound stops rising: 15 ms at 1 kHz as it comes, longer low down
and shorter high up (46 ms at 40 Hz, 6 ms at 16 kHz), since a kick's
strike lasts longer than a hat's. Tilt sets how much longer.

**What comes out.** For each band, a strength from 0 to 1. For the
whole, `share`, how much of the sound's power is in bands that are
striking, and `most`, the most any band is. No delay is reported
because there is none.

## What it was measured to do

All of this is on sounds made by the tests, each the same every
time. Print it with
`cargo test --release -p kit-dsp what_the_transients_read -- --ignored --nocapture`.
The tests hold it to the plain ones; the rest is here so nobody has
to take the tests' word for the margins.

| What | Read |
|---|---|
| A steady tone, 50 Hz to 10 kHz, at 0, -20 and -40 dB | Nothing, exactly |
| A click on a steady tone | Found 0.02 to 0.10 ms after it starts |
| The same sound 40 dB down | The same, to a hundredth |
| A tone swept upward at up to 20 octaves a second | Nothing |
| The same at 40 octaves a second | 0.26 |
| Vibrato six times a second, up to four semitones either way | Nothing |
| Tremolo of 6 or 12 dB, at 3, 6 and 12 times a second | Nothing |
| Tremolo of 20 dB | 0.05 at most |
| Two minutes each of white and of pink noise | No strike found; 0.02% and 0.03% of its power read as striking |
| A hat 25 dB under a bass note | Full in its own bands, nothing in the bass's, under a tenth of the whole |
| A burst at 44.1, 48, 96 and 192 kHz | Found within 1 ms at each |

A new note coming in at 1 kHz over one at 220 Hz, by how long it
takes to arrive:

| Arrives over | Most it reads | Reads over a half after |
|---|---|---|
| 1 ms | 1.00 | 0.9 ms |
| 3 ms | 1.00 | 2.0 ms |
| 10 ms | 1.00 | 4.8 ms |
| 20 ms | 1.00 | 7.9 ms |
| 50 ms | 0.81 | 15.9 ms |
| 100 ms | 0.43 | never |

So a note that takes a twentieth of a second to arrive is still a
strike, and one that takes a tenth is not. That line is where the
ear's own is, near enough.

A hit of noise over steady noise at the same pitch, forty tries
each, by how far the hit stands over the bed. The hits begin at
once, which flatters the timing; how many are found is the fairer
number.

| Over the bed | Found, of 40, from 80 Hz to 10 kHz | Late at the middle |
|---|---|---|
| 6 dB | 9 to 21 | 0.7 to 1.6 ms |
| 10 dB | 38 to 40 | 0.4 to 0.5 ms |
| 15 dB | 40 | 0.1 to 0.2 ms |
| 25 dB | 40 | 0.1 ms or less |

Kicks, snares and hats dropped at 475 known places on a chord and
hiss, over two minutes, counted as found within 25 ms:

| The hits | Found | Claimed | Score (F) |
|---|---|---|---|
| All at full level | 475 | 479 | 0.996 |
| Each as much as 20 dB down | 241 | 241 | 0.673 |
| Each as much as 30 dB down | 157 | 157 | 0.497 |

The best plain detector that Böck and others measured working as
the sound arrives scored 0.803, on recordings of real music. The
0.996 here is on made sounds and is not the same test: the made
sounds are easier, and say so. What the table does show is that it
claims almost nothing that is not there (four in two minutes, each
a second reading of a kick some 50 ms on, as its pitch falls), and
that what it misses is quiet hits near the level of the hiss they
sit in.

How quick the quick reading is was tried three ways. Over three
wobbles it found 221 of the quieter hits and no false strike in
noise; over two, 241 and still none; over one and a half, 261, with
a false strike in white noise every two minutes and 38 false claims
on the chord. Two is where it is set.

## Where it is under

- **There is no split.** The leaders that matter most here, Eventide
  and iZotope, give two sounds. This gives a reading. Steps 2 to 4.
- **A faint strike in a busy band is missed.** One 6 dB over steady
  noise at its own pitch is found less than half the time, and one
  10 dB over is found. A reading with no delay cannot do much better
  without calling noise a strike; the splits that wait can.
- **`share` is small for a short click on a loud note** (0.10 to
  0.18 for the click above), because a click has little power even
  when it sets the peak. Whether a limiter steers better by power or
  by peak is settled when the limiter takes it (`docs/limiter.md`,
  Stage 1), not guessed here.
- **A strike next to a loud steady note, within two of the ear's
  bands, has to stand over the note** and not just over what was in
  its own band. That is the price of not calling a sliding note a
  strike. The ear masks much the same.
- **None of the leaders has been measured on these sounds**, so "a
  little better than the competitors" is not yet a claim. Step 6.
- **Nobody has listened to anything steered by it.**
- **Real recordings were not used.** The sets the papers use (IDMT,
  ENST, MUSDB18) are licensed for research only, so the tests make
  their own sounds. A score on real drums would mean more.

## What it costs

80 to 88 ns a sample on both sides at 48 kHz: 0.38% of a core in
steady noise and 0.42% with a hit every fifth of a second
(`docs/performance.md`). It is the first piece of the kit built
twice, once for any processor and once for one that does four
doubles at a time (AVX2), chosen once as it is made. The second
build does the same sums in the same order, and a test holds the two
to the same numbers to the last bit. On a processor without it the
cost is 0.56%.

## What is not taken, and why

- **Eventide's way** (US 10,430,154 B2, to about September 2037):
  sorting the spectrum's peaks by how still they hold from frame to
  frame, and the two-dictionary alternative its patent names.
- **The structure tensor** (Fraunhofer, US 10,770,051), which handles
  vibrato best in the one blind test. The research suggested it as
  an option for the offline reference; it is patented, so it is not
  one. Vibrato is handled as SuperFlux does, by taking the most
  across neighbouring pitches, which is what holding each band
  against its neighbours already is.
- **Linear phase band filters**, which ring before a strike.
- **Neural separators** in the sound's path.

Free to use, by their dates and their publication: the difference
of two followers, median filtering (2010), the two-stage split
(2014), the soft masks (2017 to 2023), and the codecs' detectors.
None of this is a lawyer's opinion.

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
