# Reverberation

Why `kit_dsp::Reverb` is built the way it is, what it is measured by,
and where it is under the best. Read 3 December 2026; the papers and
pages are listed at the end.

## What the best is

Two kinds of leader, and they are good at different things.

The published research (Aalto, Erlangen, CCRMA) has turned the
feedback delay network from a craft into something that can be
measured: how fast a room turns from echoes into a smooth wash, how
closely its decay time can be set at each pitch, and how to keep any
one pitch from ringing on. A decay time 5% off is about what an ear
can tell, and that is the figure the accurate designs aim under.

The products people pay for (FabFilter Pro-R 2, the Valhalla line,
Relab, LiquidSonics) add what makes a reverb usable in a mix: decay
time drawn as a curve over pitch, an equaliser after the room, a
sense of distance, ducking under the dry sound, a gate, freeze, and
styles that are deliberately not clean (a plate, an old digital box).

## How ours is built

Sixteen channels wide, in two parts.

**A diffuser with no feedback.** Four steps; in each, every channel
is delayed by a different amount, the channels are shuffled with
some turned over, and a Hadamard mix spreads each echo over all
sixteen. One echo in is 65,536 out. The older way, a row of allpass
filters, builds density by feedback and rings like metal when it is
turned up; this has no feedback to ring.

**A loop that loses nothing but what it is told to.** Sixteen delay
lines of unlike lengths, fed back through a Householder mix. All of
the decay is in one filter on each line, and its loss in decibels is
in proportion to that line's length, so every line dies away at the
same rate (Jot's rule). That is what lets the time be set in seconds.

**Decay by pitch, at five points that can be moved.** 63, 250,
1,000, 4,000 and 16,000 Hz, two octaves apart, unless a plugin puts
them elsewhere (`Room::at`), with a smooth line through the five.
Each is kept an octave or more over the one before, from 20 Hz to
what the rate can carry; asked for closer, or out of order, they are
moved apart. Each line's filter is a gain, a shelf at each end and a
bell at each of the two between. A shelf's corner is halfway to the
next pitch in, and a bell is as wide as half the way between its
neighbours, so the filters follow the pitches wherever they are put.
The five gains are found by trying: each try
measures what every filter really gives at every one of the five
pitches and solves again, since a filter reaches into its neighbours
and, once its gain is large, not in proportion.

**Lines that wander.** Four of the sixteen change length slowly, each
at its own pace, by well under a millisecond. Dattorro did this to
stop a tail ringing, and the mix carries the wander to every line.
A wandering line is read between two samples through an allpass,
which delays by a part of a sample and loses nothing at any pitch.
Until 3 December it was read along a curve drawn through the
samples, which dulls the top a little every time round: a frozen
room that wandered lost 3.8 dB in a minute, and a long tail fell
faster at the top than was asked. Now it loses under half a dB.

**The sixteen lines are kept as one.** A sample of each side by
side, so a write is sixteen neighbours in memory and not sixteen
places, and a line whose length is a whole number of samples and is
not moving, which is twelve of the loop's sixteen and all of the
diffuser's unless the size is gliding, is read without working out
where between two samples it is. That, and a wander that swings on
two arcs in place of a sine worked out four times a sample, took the
room from 4.0% of a core to 1.4% (`docs/performance.md`), with every
measure below as it was.

**Freeze.** The loop's filters are stepped round and nothing is let
in.

## What it is measured by

In `kit/dsp/src/reverb.rs`, each a test:

| Measure | What is held |
|---|---|
| Each line's loss at the five pitches | The time asked, within a fiftieth, at 44.1 to 192 kHz |
| The time between two of the five | Between their two times, give or take a tenth: no bump or dip of the filters' own |
| The lines against each other between the five | Within a twentieth for a hall, a twelfth for rooms with very unlike times |
| Decay time of what comes out (Schroeder's way) | Within a twentieth when one time is asked for every pitch |
| Echo density (Abel and Huang) | Over 0.7, which is heard as smooth, from a tenth of a second on at an ordinary size |
| Colour late against colour early, by third of an octave | No band more than 3 dB from the rest |
| The two sides | Alike by less than 0.1, and within a dB of each other |
| Frozen | Within 0.2 dB after half a minute, a loud sound put in meanwhile; with the lines wandering their furthest, within half a dB after a minute |
| The five pitches moved (five placings, an octave to more than three apart) | The time asked at each, within a fiftieth, and between two of them between their two times give or take a twentieth |
| Pitches asked for too close, out of order or not numbers | Moved an octave apart, in order, inside 20 Hz and what the rate carries; the room rings and dies |
| A change of size | A glide with no click |
| At 88.2, 96 and 192 kHz | The time asked at each pitch within a twentieth, the level of the plain rate within a dB, under a millisecond and a half later, nothing left over 34 kHz |
| A reset | Under 40 microseconds, and a click after it rings as in a new room |
| A room that cannot be met (the top in a twentieth of a second beside a minute, the largest size) | Every line's loss a number, and the room never grows |

It costs about 1.4% of one core at 48 kHz on the daily run's machine
(4% until the lines were kept as one),
and a change of its settings 10 to 22 microseconds, so a plugin may
move the decay every few milliseconds.

**Above 64 kHz it runs at half the host's rate** (a quarter above
128 kHz), between two of the oversampler's half-band filters, the
same ones `docs/quality.md` describes. Run at the host's own 96 kHz
the room's work was twice what it is at 48, about a tenth of a core,
which is the whole of a plugin's budget; and nothing a room adds
over 24 kHz is heard. Its pass band ends at 0.417 of the room's own
rate, 20 kHz at 96 kHz and 18.4 kHz at 88.2, with 80 dB under from
the far side of the half. The filters make the room start up to a
millisecond and a half later, which is heard as a touch more
pre-delay. Found when Stillroom, the first plugin on the room, went
over the budget at 96 kHz.

**A reset marks the lines empty and does not clear them.** A host may
reset a plugin on the audio thread, and clearing a large room's
memory took a third of a millisecond at 96 kHz, longer than a buffer
of 16 lasts (`docs/performance.md`, "dropouts at small buffers").
Each line counts what has been written since, and anything older
reads as nought.

## Where it is under

- **Decay by pitch is five points.** Pro-R 2 draws it with six
  bands that can be put anywhere, each with its own width, and the
  accurate designs use a graphic equaliser of ten, an octave apart,
  on each line. Ours can be put anywhere an octave or more apart,
  but there are five, and their widths follow from where they are.
- **A fall much shorter than the room is long cannot be met.** A
  large room's lines are a third of a second long. Asked to fall in
  a third of a second at the top beside two seconds lower down, a
  line would have to lose 60 dB in one pass at one pitch and little
  at the next, which second order filters cannot do. The nearest
  try is kept, and it is not near. Until 3 December the nearest try
  could be not a number at all, or could lose nothing between the
  five pitches and grow; now a try that is not a number is never
  kept, and a line whose filters could add up to a gain is turned
  down until they cannot (a shelf or a bell never gives more than
  the larger of its own gain and nothing). A plugin should make the
  room smaller as the times get shorter.
- **Density comes from the diffuser alone.** A velvet or scattering
  feedback matrix gives the same density with half the lines. Ours
  spends sixteen, though at 1.4% of a core the work is no longer the
  reason to change.
- **The wander does not even out the fall, by the one measure
  tried.** A flat four second room rung and split into sixty narrow
  bands: the bands' fall over the same stretch differed by 0.6 to
  0.7 dB (one standard deviation) with the lines still, and by 0.8
  to 1.0 dB with them wandering. So a slowly turning mix, which is
  more of the same medicine, is not built on the strength of a
  number. What wandering does to a tail is a thing for an ear, and
  no ear has been asked.
- **Nothing is tuned by ear or by training.** The lengths are
  scattered by rule. The research now trains small networks to be
  colourless; ours is checked for colour, not optimised for it.
- **No early reflections of a shaped room,** no distance, no plate
  or vintage style, no ducking or gate. Those are a plugin's to add,
  and several are what a plugin's own twist would be.
- **Not heard by a person yet.** Every figure above is a measure.
  The demos are there to be listened to.

## What is next, in order

1. A person listens to it: `cargo run -p kit-test --example
   kit-demo -- OUT_DIR` renders hits and a sung phrase in four rooms.
   Whether the wander wants a slowly turning mix beside it is asked
   of that ear, not of a number (see "Where it is under").
2. More decay bands than five, each with a width of its own, so a
   plugin can draw the decay as Pro-R 2 does.
3. A velvet or scattering feedback matrix, for the same density from
   fewer lines. A diffuser half as wide was tried and left out: it
   saved a seventh and a large room was no longer smooth by a fifth
   of a second.

Done since this list was first written: the cost, by keeping the
lines as one (4.0% to 1.4%, more than the half the velvet matrix was
wanted for), and decay bands that can be moved.

## Read for this

- Geraint Luff, "Let's Write A Reverb", Signalsmith Audio, 2021:
  <https://signalsmith-audio.co.uk/writing/2021/lets-write-a-reverb>
- Schlecht and Habets, "Scattering in Feedback Delay Networks":
  <https://arxiv.org/pdf/1912.08888>
- Schlecht and Habets, "Accurate Reverberation Time Control in
  Feedback Delay Networks", DAFx 2017:
  <https://dafx.de/paper-archive/details/u4PbCcuhw94HZf0EWOML-g>
- Prawda, Schlecht and Välimäki, "Improved Reverberation Time
  Control for Feedback Delay Networks", DAFx 2019:
  <https://dafx.de/paper-archive/details/JbPmKKJc3yrN_fd36-MBoQ>
- Välimäki, Prawda and Schlecht, "Two-Stage Attenuation Filter for
  Artificial Reverberation", 2024:
  <https://cris.fau.de/publications/320208579>
- Dal Santo, Prawda, Schlecht and Välimäki, "Optimizing tiny
  colorless feedback delay networks", 2025:
  <https://arxiv.org/abs/2402.11216v4>
- Fagerström, Alary, Schlecht and Välimäki, "Velvet-Noise Feedback
  Delay Network", DAFx 2020:
  <https://acris.aalto.fi/ws/portalfiles/portal/52251303/DAFx2020_paper_23.pdf>
- Abel and Huang, "A Simple, Robust Measure of Reverberation Echo
  Density", AES 2006: <https://aes.org/publications/elibrary-page/?id=13819>
- Sean Costello, "Reverbs: Diffusion, allpass delays, and metallic
  artifacts", Valhalla DSP, 2011:
  <https://valhalladsp.com/2011/01/21/reverbs-diffusion-allpass-delays-and-metallic-artifacts/>
- Valley Audio, Plateau, on Dattorro's 1997 plate and why its lines
  are modulated: <https://valleyaudio.github.io/rack/plateau>
- FabFilter Pro-R 2 help:
  <https://www.fabfilter.com/help/pro-r/intro/fabfilterpror>
