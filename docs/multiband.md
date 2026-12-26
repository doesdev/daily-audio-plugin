# Mix by band

The owner asked on 2026-11-30 for the kit's Mix to open into a sheet where the mix is set for each of some bands the person draws across the spectrum, at the best quality that can be had, and for it to be the ground later tools by band are built on. This is what was found, what was measured, what is built and what is not. The sheet's design was chosen on the canvas on 2026-12-01: a small button beside the Mix label, and a sheet that draws the bands, each as tall as its mix.

**Built**, all of it: the filter (`kit_dsp::Bands`), the settings, the sheet, a latency that follows the bands, and every plugin with a Mix. Not verified in a real host: how each takes being asked to start a plugin again for a new latency (below).

In the editor and the manuals the word is **latency**, which is what an audio engineer calls it.

## What the leaders do

- **Kilohearts Multipass** splits into up to five bands with Linkwitz-Riley filters and gives each band a Mix between the dry band and the processed one.
- **FabFilter Pro-MB** places up to six bands freely and offers three ways of splitting: minimum phase, linear phase, and its own Dynamic Phase, which has no latency and turns the phase only while a band's gain is moving.
- **dime[mb]** splits into two to five bands at 24 dB an octave with a Mix for each, and offers linear phase with the latency told to the host.
- A published review of crossover networks (linked below) settles on Linkwitz-Riley built from all-passes where a cheap minimum-phase split is wanted, and notes that a linear-phase one costs more delay.

The trouble every one of them works round is the same. A split made with ordinary filters does not add back up to the sound that went in: it adds up to that sound with its phase turned. That is harmless until it is mixed with the dry sound, and a Mix does nothing else.

## The idea: only the change meets the filters

A mix is the dry sound plus some of what the plugin changed:

    out = dry + m * (wet - dry)

So for a mix by band the dry sound is never split at all. Only the difference is, and each band of it is weighed:

    out = dry + sum over bands of m[b] * H[b](wet - dry)

This is the rule the oversampler already keeps (`docs/mid-side.md`, "Only the change meets a filter"), and it buys the same things:

- With every band at nought the dry sound comes back sample for sample, whatever the filters are.
- If the bands' filters add up to exactly one, every band at the same mix is exactly the plain Mix. The filters are made to: the top band is one less all the others, by construction.
- Since the weights and the filters are all linear, the whole of it is **one filter** on the difference, `G = sum of m[b] * H[b]`, however many bands there are. The cost does not grow with the number of bands, so the number need not be limited for cost.

## Two ways to run it, measured

Both were tried in a sketch (48 kHz, borders at 120 Hz, 800 Hz and 5 kHz) on 2026-12-01.

**Linear.** Each border is a linear-phase low-pass of one length, windowed to 80 dB, and the bands are their differences. With 20 ms of latency:

| | |
| --- | --- |
| All bands at 37% against a plain 37% mix | the same to 2e-18 |
| Bands at 100, 0, 100, 0% | 1.000, 0.000, 1.000, 0.000 at their middles |
| Most the mix ever exceeds what was set | 0.02% |
| A border at 100 Hz | 1 dB down at 73 Hz, 60 dB down at 158 Hz |
| Narrowest band that reaches its own mix | 100 Hz wide: 98.6%. 170 Hz: all of it |

At 10 ms the same border is 60 dB down only at 216 Hz, and at 40 ms at 129 Hz. The width of a border is the same count of Hz wherever it is put, so it only binds at the bottom of the spectrum.

**With no latency: tried twice, and neither holds.** This corrects the first version of this page, which said one did.

- The same `G` turned into its minimum-phase twin by the cepstrum has the same gain at every frequency and no latency. But a mix is `dry + G(wet - dry)`, which is `(1 - G) dry + G wet`, and with the phase of `G` turned, `1 - G` is no longer small where `G` is one. Built and run, a band at 100% beside one at 0% left the dry sound in at 146% where it should have been gone. The first sketch measured the gain of `G` alone and missed it; the kit's own test, which measures what comes out, caught it.
- A pair of minimum-phase filters, one for the dry sound with gain `1 - m` and one for the wet with gain `m`, has each right on its own and the two out of step with each other. A sound the plugin barely changed came out with a notch at a border: 13 dB deep for 100% beside 0%, and to nothing at all where two bands meet at 50%.
- A chain of shelving filters is exact for gentle steps (100, 50, 100, 100% came out 99.7, 52.5, 99.2, 100) and falls apart for steep ones (100, 0, 100, 0% came out 45, 2, 4, 0).

What the leaders ship for no latency is Linkwitz-Riley, which keeps every band in step by turning the phase of the dry sound as well. That gives up the one thing this design has that theirs do not: the dry sound untouched. It stays open (below).

## What it costs

`kit_dsp::Bands` with four bands, a left and a right, measured on the build machine on 2026-12-01 (`bands::tests::cost`, the best of three goes, the machine being shared):

| Rate | One band | 5 ms | 20 ms | 40 ms | Working a filter out |
| --- | --- | --- | --- | --- | --- |
| 48 kHz | 0.04% of a core | 0.3% | 0.5% | 0.5% | 0.02 ms a block at most |
| 96 kHz | 0.07% | 0.7% | 1.0% | 1.1% | 0.04 ms |
| 192 kHz | 0.15% | 1.7% | 2.4% | 2.7% | 0.07 ms |

One band is the plain Mix and filters nothing. With bands, the sum over the filter is done in pieces: the first 64 samples of it (128 above 96 kHz) directly, so nothing is added to the latency, and the rest a block at a time by transform. Summed whole it cost 4.6%, 16.6% and 58% at the three rates.

The pieces are of two sizes. The taps from the head to sixteen times its length are summed in pieces as long as the head, the moment each block is full. The taps beyond are summed in pieces eight times as long. Those begin two of their own blocks into the filter, so their sum is not wanted for a whole block after the sound for it is in, and it is done in three parts on three blocks of the small size: no one block pays for a long transform. The dearest 64 frames in a second of sound took 0.03 ms at 48 kHz, 0.04 at 96 and 0.07 at 192, on a machine where a few hundredths of a millisecond is also what being interrupted costs, so those are ceilings.

This is the second go. The first had pieces of one size and cost 0.8, 1.1 and 1.5% at 48 kHz, 1.6, 2.5 and 3.6% at 96 and 4.1, 6.0 and 7.7% at 192. What was found on the way to this one:

- The transforms were most of the cost, not the sums. Each size of piece needs one transform out and one back a block, whatever the filter's length, and that came to as much as a head of 200 taps. So more sizes is not cheaper: pieces four times the size before (three sizes) and sixteen times were both measured against eight (two sizes), and eight won at every rate.
- The sound is real, so its transform is worked as one of half the length. That alone took a third off.
- The transforms are worked in doubles. In singles the sum was the filter to 2e-6 of the difference between wet and dry, 114 dB down; in doubles it is the filter to 7e-9, which is what a sample can hold. Doubles cost about a tenth more than singles here, and the rule is that speed is not bought with quality (`docs/performance.md`).

A new filter is worked out a little each block over about fourteen blocks. Then its sums are made ready beside the old filter's, which takes two blocks of the larger size (21 ms at 48 kHz), and what comes out fades from the old to the new over 20 ms, sample by sample: both filters run through the fade and neither is changed under the sound. A border being dragged is followed ten to twenty times a second.

## Latency that follows the bands

A filter's borders are as sharp as it is long. At 20 ms a border is done within about 43 Hz either side of where it is put, and that width halves each time the length doubles. So the latency is chosen from the bands: the shortest of 5, 10, 20 and 40 ms at which the narrowest band is still at least `2000 / ms` Hz wide, the lowest band counting as twice its border since it reaches as far below nought.

| Narrowest band | Latency |
| --- | --- |
| 400 Hz or wider (lowest border at 200 Hz or above) | 5 ms |
| 200 Hz | 10 ms |
| 100 Hz | 20 ms |
| under 100 Hz | 40 ms |

No band may be narrower than 50 Hz, and no border lower than 25 Hz. One band is no latency at all.

A host is told one figure for a plugin's latency and lines every other track up by it, so the plugin cannot simply become later while it runs. What happens instead (`Plugin::latency_key`, `Plugin::settle`):

1. The plugin says which settings its latency follows. While it runs it stays exactly as late as it last told the host, whatever the settings do: with a longer latency wanted and not yet had, the borders are as wide as the present filter makes them, and with bands wanted and no latency at all yet, the bands are heard as their mean.
2. When the settings ask for another latency and nobody has hold of a control in the editor, the host is asked, once, to start the plugin again: `restartComponent(kLatencyChanged)` in VST3, `request_restart` in CLAP. Mid-drag it is not asked, so a drag is not cut into; it is asked when the border is let go.
3. The host stops the plugin, asks how late it is and starts it again. The plugin is prepared afresh for its settings on the way. There is a short gap in the sound, which is the host's.

Both formats are tested with a host of the kit's own that does what the formats' documents say a host does. **What Cubase, Live, Reaper and the rest each do when asked has not been seen here.** A host that ignores the plea leaves the plugin as late as it was, which is safe and means the bands are not heard as drawn until the plugin is next started.

## The sheet

Chosen on the canvas, 2026-12-01. A small round button beside the word Mix opens it. The spectrum from 20 Hz to 20 kHz is one band to begin with; a double click cuts a band in two there, up to six; a band is dragged up and down for its mix and a border left and right; a double click on a border takes it away; One band puts the plain Mix back. The line across is the mix as the filter makes it. Beside the name it says the latency, and for a few seconds after a move changes it, why. While Mix is by band the number on the main sheet is replaced by the bands. Every part of it works from the keyboard. The headphones in a band have it heard alone: a click stays, a hold lasts as long as it is held, and it ends with the sheet. That is done by the runner (`kit_dsp::Alone`) to what goes out, last of all, with edges that fall 24 dB an octave and add no latency, so no plugin does anything for it and what is sent to others or drawn stays whole. It is asked for as a band of the equaliser is (`Scope::hear`): no setting, and never in a render.

## What holds a plugin to it

The suite, for any plugin with `kit::band_count`:

- every band at nought gives back the sound that came in to 120 dB, as late as the bands need and no later;
- every band alike is the plain Mix to 100 dB;
- a band at nought is left as it came, and a band at the whole of its mix is all effect, each to 1%;
- nothing is allocated while the bands are moved.

What the bands add to the latency is worked out by the suite from the settings, against the same settings with one band, so a plugin whose latency follows other settings too (Brimful's follows how far its ceiling looks ahead) is held to it as well; its `latency_key` must differ between the two. A stage after the Mix is put at rest as the plugin says (`Plugin::PAST_THE_MIX`).

## Decided by the owner, 2026-12-01

- The latency is paid only while Mix is set by band.
- No way with no latency: the sheet says plainly that a mix by band adds latency, and a person who wants none keeps to one band.
- The latency follows the bands, in steps, changing when a border is let go, and is shown in the sheet beside the name.
- Six bands at most.

## What else runs on it

`Bands::shaped` is the same engine with a filter of the caller's own: any long filter with no turn of phase, summed in pieces. The guard for bass on the sides uses it in a render at its best (`docs/mid-side.md`).

## Not done

- A transform quicker than the kit's own plain one. It is what the cost now is, and one written for the processor it runs on would be perhaps twice as quick. Not begun: 2.7% of a core at 192 kHz for the longest filter is not where a mix is short of anything.
- The pictures of plugins that draw their Mix (Ironside, Hand-Me-Down) have room for one number, and by band draw the bands' mean (`mixOf`), not each band.

## Sources

- Kilohearts, Multipass manual: https://kilohearts.com/docs/multipass
- FabFilter, Pro-MB help, Processing mode: https://www.fabfilter.com/help/pro-mb/using/processingmode
- dime[mb]: https://www.pluginboutique.com/products/16943-dime-mb-
- Crossover networks, a review: https://iris.univpm.it/bitstream/11566/322173/3/Crossover_networks_a_review.pdf
