# Mix by band

The owner asked on 2026-11-30 for the kit's Mix to open into a sheet
where the mix is set for each of some bands the person draws across
the spectrum, at the best quality that can be had, and for it to be
the ground later tools by band are built on. This is what was found,
what was measured, what is built and what is not. The sheet's design
was chosen on the canvas on 2026-12-01: a small button beside the Mix
label, and a sheet that draws the bands, each as tall as its mix.

**Built:** `kit_dsp::Bands`, the filter, with its tests. **Not
built:** the settings, the sheet, and any plugin using it.

## What the leaders do

- **Kilohearts Multipass** splits into up to five bands with
  Linkwitz-Riley filters and gives each band a Mix between the dry
  band and the processed one.
- **FabFilter Pro-MB** places up to six bands freely and offers three
  ways of splitting: minimum phase, linear phase, and its own Dynamic
  Phase, which has no latency and turns the phase only while a band's
  gain is moving.
- **dime[mb]** splits into two to five bands at 24 dB an octave with
  a Mix for each, and offers linear phase with the latency told to
  the host.
- A published review of crossover networks (linked below) settles
  on Linkwitz-Riley built from all-passes where a cheap
  minimum-phase split is wanted, and notes that a linear-phase one
  costs more delay.

The trouble every one of them works round is the same. A split made
with ordinary filters does not add back up to the sound that went in:
it adds up to that sound with its phase turned. That is harmless
until it is mixed with the dry sound, and a Mix does nothing else.

## The idea: only the change meets the filters

A mix is the dry sound plus some of what the plugin changed:

    out = dry + m * (wet - dry)

So for a mix by band the dry sound is never split at all. Only the
difference is, and each band of it is weighed:

    out = dry + sum over bands of m[b] * H[b](wet - dry)

This is the rule the oversampler already keeps (`docs/mid-side.md`,
"Only the change meets a filter"), and it buys the same things:

- With every band at nought the dry sound comes back sample for
  sample, whatever the filters are.
- If the bands' filters add up to exactly one, every band at the same
  mix is exactly the plain Mix. The filters are made to: the top band
  is one less all the others, by construction.
- Since the weights and the filters are all linear, the whole of it
  is **one filter** on the difference, `G = sum of m[b] * H[b]`,
  however many bands there are. The cost does not grow with the
  number of bands, so the number need not be limited for cost.

## Two ways to run it, measured

Both were tried in a sketch (48 kHz, borders at 120 Hz, 800 Hz and
5 kHz) on 2026-12-01.

**Linear.** Each border is a linear-phase low-pass of one length,
windowed to 80 dB, and the bands are their differences. With 20 ms of
latency:

| | |
| --- | --- |
| All bands at 37% against a plain 37% mix | the same to 2e-18 |
| Bands at 100, 0, 100, 0% | 1.000, 0.000, 1.000, 0.000 at their middles |
| Most the mix ever exceeds what was set | 0.02% |
| A border at 100 Hz | 1 dB down at 73 Hz, 60 dB down at 158 Hz |
| Narrowest band that reaches its own mix | 100 Hz wide: 98.6%. 170 Hz: all of it |

At 10 ms the same border is 60 dB down only at 216 Hz, and at 40 ms at
129 Hz. The width of a border is the same count of Hz wherever it is
put, so it only binds at the bottom of the spectrum.

**With no latency: tried twice, and neither holds.** This corrects
the first version of this page, which said one did.

- The same `G` turned into its minimum-phase twin by the cepstrum has
  the same gain at every frequency and no latency. But a mix is
  `dry + G(wet - dry)`, which is `(1 - G) dry + G wet`, and with the
  phase of `G` turned, `1 - G` is no longer small where `G` is one.
  Built and run, a band at 100% beside one at 0% left the dry sound
  in at 146% where it should have been gone. The first sketch
  measured the gain of `G` alone and missed it; the kit's own test,
  which measures what comes out, caught it.
- A pair of minimum-phase filters, one for the dry sound with gain
  `1 - m` and one for the wet with gain `m`, has each right on its
  own and the two out of step with each other. A sound the plugin
  barely changed came out with a notch at a border: 13 dB deep for
  100% beside 0%, and to nothing at all where two bands meet at
  50%.
- A chain of shelving filters is exact for gentle steps (100, 50,
  100, 100% came out 99.7, 52.5, 99.2, 100) and falls apart for
  steep ones (100, 0, 100, 0% came out 45, 2, 4, 0).

What the leaders ship for no latency is Linkwitz-Riley, which keeps
every band in step by turning the phase of the dry sound as well.
That gives up the one thing this design has that theirs do not: the
dry sound untouched. It stays open (below).

## What it costs

`kit_dsp::Bands` as built, a left and a right, measured on the build
machine on 2026-12-01 (`bands::tests::cost`):

| Rate | One band | Four bands | Working a filter out |
| --- | --- | --- | --- |
| 48 kHz | 0.1% of a core | 4.6% | 0.2 ms |
| 96 kHz | 0.3% | 16.6% | 0.4 ms |
| 192 kHz | 0.5% | 58% | 0.5 ms |

One band is the plain mix and filters nothing. With bands it is one
sum over 20 ms of sound for every sample, which at 48 kHz is fair and
above that is not: twice the rate is four times the work. Before it
goes into a plugin the sum is to be done in pieces by transform (a
short head summed directly so nothing is added to the lateness, the
long tail by FFT), which is the known way to make this cost a few
tenths of a percent at any rate. The filter and its tests do not
change for that.

## What is proposed

1. `kit_dsp::Bands` (built): borders and a mix for each band in, one
   filter out, run on the difference. It allocates when it is made
   and never after; a change of border or mix is crossed to over 43
   ms, one change at a time.
2. `kit::mix_bands`: the settings. A count of bands, a border between
   each pair and a mix for each, all automatable, with ids fixed for
   good. **Up to six bands** is proposed, for the sheet's sake and not
   for the sound's. **No band narrower than 100 Hz**, which is where
   it stops reaching its own mix, and no border under 40 Hz.
3. No turn of phase. Late only while there is more than one band,
   by as much as the bands drawn need; the lateness is told to the
   host and everything else is made to wait as long.
4. The suite holds any plugin with it to three things: all bands at
   nought is the dry sound to 120 dB, all bands alike is the plain
   Mix to 100 dB, and a band heard alone holds what was set at its
   middle.
5. The guard for bass on the sides gets its render with no turn of
   phase from the same linear-phase low-pass, which is why that item
   of `docs/mid-side.md` waits for this.
6. The standing order applies: `bands` joins `TOOLS`, and every
   plugin with a Mix takes it or says why not.

## Decided by the owner, 2026-12-01

- **The lateness is paid only while Mix is set by band.** One band
  is the plain Mix, as it is today, with none. Nothing changes for
  anyone who does not use it.
- **No way with no latency.** The sheet says plainly that a mix by
  band costs lateness; a person who wants none stays with the plain
  Mix. Phase is not traded away for it.
- **The lateness follows the bands, if it can.** Wide bands high up
  need a short filter and narrow ones low down a long one, so the
  lateness is to be worked out from the bands the person has drawn,
  shown in the sheet in milliseconds, and said in the hint line when
  a move changes it. If that cannot be done well, 20 ms always.
- **Six bands at most.**

## Still to settle, in the build

- How the lateness steps. A host takes a change of lateness with a
  short gap, so it should move in a few steps (5, 10, 20, 40 ms is
  the sketch) and only when a border is let go, not while it is
  dragged: while held, the picture shows the border as wide as the
  present filter makes it.
- Where in the sheet the figure sits: on the canvas.

## Sources

- Kilohearts, Multipass manual: https://kilohearts.com/docs/multipass
- FabFilter, Pro-MB help, Processing mode:
  https://www.fabfilter.com/help/pro-mb/using/processingmode
- dime[mb]: https://www.pluginboutique.com/products/16943-dime-mb-
- Crossover networks, a review:
  https://iris.univpm.it/bitstream/11566/322173/3/Crossover_networks_a_review.pdf
