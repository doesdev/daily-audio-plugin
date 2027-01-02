# What a plugin costs

The rule is the same as for quality: measured, not assumed. This is what was measured, what was done about it, and what comes next.

## How it is measured

Every plugin's suite runs `is_within_budget`: one instance over a sung phrase at 44.1, 48 and 96 kHz, in blocks of 64 and 4096, as a share of real time on one core. To see the numbers:

```sh
cargo test --release -p NAME is_within_budget -- --nocapture
```

The rest of a suite runs beside the timing, and on few processors it is counted in it. Sore Spot at 96 kHz in blocks of 16, in the check's build, costs 5.4% of a core alone and read 8.9% held to four processors with its suite beside it; on CI, in the whole check, 11 to 14%, which failed three pull requests that did not touch it, while alone on three of the same machines (EPYC 9V45 and 9V74, release build) it took 4.2 to 6.1%. What runs beside a timing only ever adds to it, so one that is within is within. One that is over is measured again with every other test of its suite waiting (`kit_test::budget::alone`), which costs the check nothing unless something is over. The limits are what they were. What else the machine is doing is still counted, and so is a second suite, if two are ever run at once.

On the machine the daily run uses (a 2.3 GHz Xeon, two cores), on 28 November 2026:

| Plugin | 48 kHz, 64 | 96 kHz, 4096 |
| --- | --- | --- |
| Undertow | 0.21% | 0.38% |
| Aftersound | 0.12% | 0.21% |
| Hand-Me-Down | 0.13% | 0.22% |
| Ironside | 0.35% | 0.65% |
| Cone Rider (29 November) | 0.36% | 0.72% |
| Lodestone (30 November) | 0.8% | 1.0% |
| Shiver (1 December) | 1.0% | 1.7% |
| Stillwide (4 December) | 0.85% | 0.89% |
| Quench (5 December) | 4.1% | 4.0% |
| Stillglow (6 December) | 1.8% | 3.1% |
| Henry (7 December) | 2.7% | 4.6% |
| Ballast (7 December) | 0.94% | 1.7% |
| Bifilar (7 December) | 1.5% | 1.9% |
| Small Hours (7 December) | 2.0% | 4.1% |
| Tickler (7 December) | 0.70% | 1.4% |
| Second Wind (8 December) | 3.8% | 8.2% |
| Second Wind 0.1.2, at half the rate from 96 kHz (9 December) | 4.4% to 6.0% | 4.4% to 7.6% |
| Hindsight (9 December) | 4.2% | 4.9% |
| Brimful (9 December) | 3.3% to 5.6% | 4.2% to 5.3% |
| Lamina (9 December) | 1.25% | 3.35% |
| Wound Bells (10 December), three notes of the played phrase | 4.2% to 5.4% | 4.3% to 5.1% |
| Inrush (11 December), the suite's phrase | 1.6% to 1.9% | 1.8% |
| Slow Clap (18 December), at its defaults, the suite's phrase | 0.26% | 0.48% |
| Slow Clap, twelve voices and twelve repeats all sounding, blocks of 64 | 0.67% | 1.6% |
| Roshambo (18 December), five low notes held, all the Tone there is, blocks of 64 | 1.6% | 3.2% |
| Roshambo, sixteen of them, all it can sound | 4.4% | 9.2% |
| Roundabout (19 December), at its defaults, on noise, blocks of 64 | 1.1% | 2.5% |
| Well Timed (19 December), five low notes held, at its defaults, blocks of 256 | 1.3% | not measured |
| Well Timed, sixteen of them with the second string up, all it can sound | 4.9% | not measured |
| Force of Habit (20 December), at its defaults, the suite's phrase | 0.22% | 0.36% |
| Rounds (22 December), at its defaults, the suite's phrase | 0.56% | 1.04% |
| Rough Patch (23 December), at its defaults, the suite's phrase | 1.7% | 2.9% |
| Seating Plan (24 December), at its defaults, the suite's phrase | 0.62% | 1.28% |
| Off Script (25 December), at its defaults, the suite's phrase | 0.37% | 0.66% |
| Drip Feed (26 December), one key held at its defaults, blocks of 256 | 0.33% | not measured |
| Drip Feed, sixteen keys dripping thirty-second notes, all it can sound | 4.3% | 8.3% |

Seating Plan's worst block is the one in which a frame's notes are gathered and its bins seated, which is done all at once. On the machine the daily run uses it was 12.5% of a block of 16 at 48 kHz and 32% to 56% at 96 kHz, from one build to the next, where the suite allows half. On 26 December it was given only the bins a note can reach (its notes stop at 10 kHz, a fifth of a frame at 96 kHz), and the kit's transform was sliced finer in long frames. Measured before and after on one Windows machine, in blocks of 16 and the same to the last bit: 11% to 9% at 48 kHz, 26% to 18% at 96 kHz, and 102% to 51% at 192 kHz, where it had been a dropout. It has not been measured again on the daily run's machine.

Roundabout's worst block at 192 kHz, in blocks of 16, is 72% of its length on that same Windows machine, and slicing the transform did not move it: it is its own work on a frame. The suite does not measure 192 kHz. Working on only the bins its parts reach is what to try first.

A core runs four to five hundred of any of the first three, and nearly three hundred of Ironside, which runs its core twice (once heard on the middle, once read by the sides) and works its choke's corner out again every sample. Cone Rider's phrase is mono, so its sides never ride fast enough to need a higher rate there; on a stereo sound with a 50 Hz bass moving the cone, measured the same day at 48 kHz in blocks of 64, it costs 0.47% at its defaults, 1.0% at the most Throw (Auto chooses 4 and 8 times) and 2.9% held at 16 times. Auto leaves a half at the plain rate while it is silent or still, which took the phrase from 0.53% to 0.33% and changes nothing heard. Its delay first lived inside what the oversampler copies, which overflowed the stack of clap-validator's audio thread on Windows; on the heap, with a ring whose length is a power of two, it costs 0.36%. Lodestone was measured on a slower day: beside it, the same run measured Ironside at 0.77% and 1.29%, against 1.72% and 2.18% for Lodestone, so its row is scaled to the table's day by Ironside, and it costs a little over twice what Ironside does. It drives a core on each side from the start, where Ironside's heard core rests undriven at its defaults, and Auto takes each driven core up to the rate its reach needs; its hit detector costs next to nothing beside that. The ceiling in the suite is 10%, so a plugin has room to be fifty times dearer than these, which matters below.

## What was wrong: silence cost more than sound

A sound that dies away never reaches zero. Filters, followers and strings shrink toward it for ever, and below about 1e-38 a float is denormal, which a processor handles many times more slowly. Measured second by second after one note was let go:

| | Playing | Silence after, each second |
| --- | --- | --- |
| Aftersound before | 0.12% | 0.06, 0.47, 1.00, 0.99, 1.00 and on, for good |
| Aftersound now | 0.12% | under the cost of playing |

Eight times the cost of playing, for as long as the instance was left, on every track that had gone quiet. The runner now tells the processor to treat such numbers as zero for the length of each block and puts the thread's own setting back after (`kit::denormal`). Nothing audible changes: they are some 760 dB down.

The suite gained `a_tail_costs_no_more_than_the_sound`, so a plugin cannot ship this again, and a test plugin that turns the flushing off proves the check catches it.

## What was wrong: dropouts at small buffers

Seen in real sessions by the owner, with Hand-Me-Down the worst. The sound itself was never the cost: at a buffer of 16 its middle block takes 0.2% of its own length. Two things round the sound were.

**Meters were told to the host every block.** In VST3 a meter reaches the editor as a parameter change the host queues on the audio thread and carries to another. The kit sent one whenever a meter had moved, which for a level is often and for Hand-Me-Down's two, which follow a note's age and never rest, is every block. At a buffer of 32 that is 1500 blocks a second, so thousands of changes a second through the host from one instance. They are now told thirty times a second at most, counted in samples, whatever the buffer. CLAP was never affected: its meters do not go through the host.

**A reset cleared megabytes on the audio thread.** A host may reset a plugin there, as when the transport starts. Hand-Me-Down cleared its eight seconds of memory each time:

| | Reset | Against one block |
| --- | --- | --- |
| 48 kHz, buffer of 16 | 0.21 ms | 63% |
| 96 kHz, buffer of 32 | 0.62 ms | 186%: a certain dropout |

It now marks its memory as empty without emptying it.

The suite changed to match where the pressure is:

- `is_within_budget` runs at buffers of 16 and 32 as well as 64 and 4096.
- `a_reset_fits_in_a_small_buffer` gives a reset a quarter of the smallest buffer.
- A test holds the host to at most about thirty meter changes a second at buffers of 16, 32, 64 and 1024.

Not yet known: whether these two were all of it. They are what measuring found and they fit what was seen, but nothing has been confirmed in the session where the dropouts were. If they persist, the next things to look at are the editor (a web view drawing sixty times a second beside the audio) and the linking thread.

## What made no difference

Tried on all three plugins, each within the noise of the measurement:

| Build | Undertow | Aftersound | Hand-Me-Down |
| --- | --- | --- | --- |
| As shipped (thin LTO, 4 units) | 0.21% | 0.12% | 0.13% |
| Fat LTO, 1 unit | 0.20% | 0.12% | 0.13% |
| The same, with AVX2 and FMA allowed | 0.21% | 0.12% | 0.17% |

So neither was changed. The reason is the shape of the work, not the compiler: a filter or a valve with memory needs sample n before it can start sample n + 1, and there is nothing for a wider instruction to do side by side. Vectorising code like that is effort for no gain, and at 0.2% there is little left to gain.

## What oversampling costs

Built on 2026-11-28 (`docs/quality.md`). One valve, mono, at 48 kHz, as a share of one core:

| Rate | Filters alone | With the valve |
| --- | --- | --- |
| 1 | 0.01% | 0.20% |
| 2 | 0.11% | 0.45% |
| 4 | 0.25% | 0.92% |
| 8 | 0.49% | 1.85% |
| 16 | 1.00% | 3.72% |

The steeper filters for rendering cost within a tenth of these. The valve is three quarters of the cost at every rate: it is a `tanh` for every sample, and a faster stand-in for `tanh` is a trade of quality for speed that is not made here. Auto is what keeps the cost down: a bass, or anything gently driven, runs at the plain rate.

The filters with the least delay (`docs/quality.md`, "The least delay") cost about a third less than those with no turn of phase. Both timed in the same run on 27 December 2026 on another machine, the filters alone: 0.16% of a core for 0.23% at 2 times, 0.32% for 0.45% at 4, 0.60% for 0.95% at 8 and 1.3% for 1.8% at 16.

Taking the valve's offset off (`docs/tone.md`, "The offset") adds about a sixth to these, measured on 25 December 2026 on another machine, before and after: 0.02% of a core at the plain rate, 0.10% at 4 times, 0.18% at 8 and 0.35% at 16. The same for the other two that have it, on a 55 Hz note with noise in both channels: Ironside from 0.52% to 0.59% as it opens and 3.4% to 4.0% in a render at its best, and Small Hours from 1.0% to 1.2% and 15.5% to 18.2%. Yoke EQ, for its shelves, goes from 1.3% to 1.4% and 20.1% to 21.3%.

Steel costs more at Auto since 26 December 2026, when Auto began to give it the rate it needs (`docs/quality.md`, "Auto"). One channel of a loud made mix at 48 kHz, release build, the old code and the new timed by turns on a machine with other work on it, the best of many runs:

| Bend | Auto before | Auto now | Rates before (1, 2, 4, 8, 16) | Rates now |
| --- | --- | --- | --- | --- |
| A core, nickel, Drive a half | 0.36% | 0.34% | 12, 88, 0, 0, 0% of the time | the same |
| A core, Iron 30%, Drive a half | 0.36% | 0.85% | 12, 88, 0, 0, 0% | 0, 29, 71, 0, 0% |
| A core, steel, Drive a half | 0.35% | 1.27% | 12, 88, 0, 0, 0% | 0, 1, 44, 54, 0% |
| A core, steel, full Drive | 0.54% | 0.93% | 0, 65, 35, 0, 0% | 0, 1, 95, 3, 0% |
| Three coils, Iron 30%, Drive 70% | 0.94% | 2.19% | 47, 53, 0, 0, 0% | 1, 47, 52, 0, 0% |
| Three coils, steel, Drive 70% | 0.98% | 1.08% | 47, 53, 0, 0, 0% | the same |

Working a core's lag between the samples is about 0.12% of that at any rate held up to 4 times, and a tenth of the whole at 16. Nearly every sample takes a short way through it, standing well inside its play or being dragged steadily on; looking ahead on every sample cost five times as much. For the old lag to have folded as little, a steel core would have run at 16 times throughout, 2.9%, and still not have reached the floor.

Two things were measured on the way:

- **A second build for AVX2 was no faster.** The filter sums were laid out eight abreast, compiled once for any x86-64 and once for AVX2, and chosen by asking the processor. A sum of 56 took 8.6 ns the plain way and 9.2 ns the wide way, and the filters as a whole were the same to within the noise. The plain build already does them four at a time, and at these lengths the adding up at the end is what takes the time. The second build was taken out.
- **Doing the sum before the write halved the filters.** Each sum reads eight samples at once, the last of them the one just written, and a processor cannot read across a sample it has not finished writing: it waits. Summing over the sample about to be replaced and putting the difference right afterwards took the filters at 16 times from 1.8% to 1.0%.

## The reverb, and what a room costs

Measured on 3 December 2026, when Stillroom put the kit's room in a plugin for the first time, on the same two-core Xeon:

| | 48 kHz | 96 kHz |
| --- | --- | --- |
| The room as built | 3.8 to 4.5% | 9.7% |
| The room at half the rate above 64 kHz | 4.0 to 4.5% | 4.4% |
| The room with its sixteen lines kept as one | 1.4% | 1.6% |
| The same with nothing wandering | 1.2% | 1.4% |
| With any number of decay points allowed: five | 1.5% | 1.7% |
| Six points | 1.6% | 1.8% |
| Ten points | 2.2% | 2.5% |
| Eight lines and a mix that scatters, five points | 0.9% | 1.1% |
| The same with ten points | 1.35% | 1.5% |
| Begun with a recording's own echoes (27 December, the owner's machine, busy: 0.8 to 0.9% and 1.1 to 1.6% without) | 1.7 to 2.2% | 1.9 to 2.8% |
| Setting ten points | about 0.1 ms, and up to 3 ms with narrow ones among them that cannot be met at first (a little a sample since 27 December, below) | the same |
| Setting it (`Reverb::set`) | 10 to 22 microseconds | the same |
| A reset, as built | | 0.26 to 0.30 ms |
| A reset, marking the lines empty | microseconds | microseconds |

At 96 kHz the room alone took a tenth of a core, the whole of the suite's budget, so above 64 kHz it now runs at half the host's rate between the oversampler's half-band filters (`docs/reverb.md` has what that does and does not change). Of its cost at 48 kHz then, the lines' loss filters (64 second order filters in doubles a sample) are about a third, the wandering lines a fifth, and the diffuser and the loop's own reading and mixing the rest.

That last share was the one to go after. Each of the eighty delay lines (sixteen in each of four diffuser steps, sixteen in the loop) had memory of its own and was read between two samples along a curve whether or not its length was a whole number, which it nearly always is. Kept as one block of memory a step, a sample of each line side by side, and read whole where whole, the same room in a release build went from 4.0% to 1.4% at 48 kHz (best of seven runs of four seconds, taken twice, old and new by turns). No measure of the sound moved, and the wandering lines, read through an allpass now, hold their top better than before (`docs/reverb.md`).

Then the loop itself: sixteen lines through a plain mix became eight through a mix that scatters (one more step of unlike delays and a Hadamard mix inside the loop), with a diffuser of five steps of eight in place of four of sixteen. Half the loss filters, which were the largest share left, and 0.9% where it was 1.5%. It was kept because the measures of evenness came out the same or better (`docs/reverb.md`, "What it is measured by"), not because it was cheaper: a plain loop of eight with no scattering step was cheaper still, 0.8%, and its slowest narrow band stood 4.5 dB out.

The kit's pitch reading (`kit_dsp::Pitch`) costs in proportion to the square of the lowest note it listens for: at 80 Hz one reading took 72 microseconds here, 43% of a buffer of 16 at 96 kHz on its own, and at 100 Hz 35. It falls once every 5 ms, so its share of a core is small (about 1.8%), but it is the slowest single block a plugin that follows pitch has. Stillroom listens from 100 Hz for that, and sets its room half way between two readings, so the two costs never fall in the same small block.

On 18 December 2026 that block stopped a check: on CI's Windows machine Cleave, which listens from E2, spent 52.6% of a buffer of 16 at 96 kHz on the one a reading fell in, over the half it may have. Nothing had changed in Cleave; the runner was slow that hour, and the block had been near the line all along. The reading now sums 32 lags side by side where it did one after another. A sum of floats must be added in its own order, so one lag's could not be hurried, but many lags' can be done in step, each still in its own order, and every reading is the same to the last bit (a test holds it to the plain sums). Here a reading from E2 went from 47 microseconds to 10 and from 70 Hz from 66 to 13, and the slowest block at 96 kHz in blocks of 16 from 37% to 8% for Cleave and from 40% to 10% for Pecking Order. Eight and sixteen lags gained far less: the compiler still did them one at a time.

A recording's echoes cost most in a render that never halves the rate: 3.4 to 3.7% at 96 kHz and about 8% at 192 kHz, where the dearest block of 64 takes about a third of its own length (over half before the two sides were set apart, below). Measured while the machine was busy with other work, all of it came to twice that and the dearest block to more than its length, so played As rendered at 192 kHz with small buffers it is the first thing to look at.

What the mean did not say is what one small block paid. As first built, a song that had just been opened worked the whole of a recording out in its first block: 6.7 ms at 44.1 kHz, eighteen times as long as a block of 16. An echo is not wanted until its time has come, so each part is now worked out a little ahead of that, and what is heard is the same to the sample. With that, the sums of the two sides set half a block apart, and the tone's filter fitted when the recording is read, no block of 16 at 44.1, 48 or 96 kHz takes over half its length, which is what the suite asks of a plugin and does not ask of one with a recording in it. `plugins/kit-room/tests/plays.rs` asks.

The room is no longer the cost to chase: the velvet feedback matrix `docs/reverb.md` names was wanted to halve it, and it is under half already. The pitch reading's worst block is no longer near the line either; spreading one reading's sums over the samples of the 5 ms before it would bring it down again, if a plugin needs a lower note.

Listening for a chord, or for a note struck again (`kit_dsp::StillPitch`), measured on 27 December 2026 in a release build on a current Windows machine with other builds running: from G2, 0.16% of a core for one note at 48 kHz, 0.18% with strikes told and 0.35% for chords; 0.22, 0.23 and 0.42% at 96 kHz, where the worst block of 16 took 14% of its length for chords and 7% for one note. The frames a chord is read in are made of what the pitch reading had already brought down to 24 kHz, so they cost the same at any rate. Print them again with `cargo test --release -p kit-dsp what_listening_costs -- --ignored --nocapture`.

## The inductor

`kit_dsp::Inductor` is 71 ns a sample: 0.34% of a core at 48 kHz for one band on one channel, with its core and steel's lag worked out twice a sample (58 ns before the lag). Through the oversampler at four times the rate that is about 1.4% a band a channel.

Since 26 December 2026 steel's lag is worked between the samples in a coil too, which costs a coil on steel more at any one rate and lets Auto pick a lower one. Three coils (80 Hz, 700 Hz and 5 kHz, Drive 70%) on one channel of a made mix at 48 kHz, release build, the best of many runs on a machine with other work on it:

| | Before | Now |
| --- | --- | --- |
| Nickel, either mix | 0.77% | the same, to within the noise |
| Iron 30%, a mix with little on top | 0.77%, at 1x | 1.6%, at 1x |
| Iron 30%, with a tone at 5.1 kHz | 5.4%, at 8x | 5.4%, at 4x |
| Steel, a mix with little on top | 0.8%, at 1x | 1.1%, at 1x |
| Steel, with a tone at 5.1 kHz | 1.5%, at 2x | 1.5%, at 1x |

So it is dearer by up to twice where the plain rate did before and still does, and costs the same where it is pushed. A little iron costs more than all of it: its play is small, so the lag is always letting go. Print them again with `cargo test --release -p kit-dsp what_three_coils_cost -- --ignored --nocapture`.

## Three coils at one point

Party Line went past its tenth of a core on CI's slower machines (10.04% at 96 kHz), so it was looked at line by line: a thread that stops the one that plays a few thousand times a second and asks where it is. At 96 kHz in blocks of 64, on a Ryzen AI Max+ 395, the least of three:

| | Was | Now |
|---|---|---|
| As it opens | 4.64% | 3.81% |
| No band turned | 2.07% | 1.60% |
| Through the mic side, 12 dB up | 13.93% | 11.48% |
| 18 dB up, coils at 90% | 19.66% | 16.96% |

What it gives is the same: the sung test signal is out by 147 dB or more under it over its length, and by no sample of more than -113 dB of full scale.

**The coils and the amplifiers are chains of waits, and what costs is how long the chain is.** Fewer divisions, with the same number of them waiting on each other, gave 7%. A series of nine terms in place of an amplifier's three roots gave nothing: each term waits for the last, and nine of those are as long as three roots. Five terms taken in pairs did it. In the coils (`kit_dsp::Arms`) each core's own division now goes on beside the one that finds where the point stands, where it was waited for first.

**The transformer** worked its curve out three times a sample at two places, one of which seldom moves. It is once now, and to the bit what it was.

**A coil on its own (`kit_dsp::Inductor`) was left to the bit as it was.** Summing how full its core is over one division gained nothing that could be measured, and moved Henry: with a note at 110 Hz past about 0.95 of full scale and no oversampling its two coils on one core are chaotic, and a difference of rounding alone puts a peak 3 dB from where it was. Under that the two agree to five places.

Driven hard it is still dear, as it runs at 8 and 16 times the rate for much of it: that is what its corners ask for, and it is not cut.

## The equaliser

`kit_dsp::Eq` costs 0.10% of a core for a bell on both sides at 48 kHz, 0.35% for eight and 0.98% for twenty-four, all in doubles; 0.05% of each is the one section that puts the top right. Making a bell's sections is about 110 ns, so a band set once a block is free; one set anew every sample is 1.09% a band, nearly all of it the making. A band that follows the level is 0.36%, and eight of them 2.8%. In linear phase it is 0.71% at 40 ms and 1.03% at 340 ms whatever the bands, twice that with a band on the middle or sides, and about 3% more while a change is worked out; the slowest 16 samples are within budget to 680 ms at 48 kHz and 340 ms at 96 kHz, now that the long filter's largest pieces are summed a little every block (`docs/eq.md`, "Linear phase"). A band that follows the level in linear phase costs as much again: 1.0% at 85 ms. A band that turns only what stands out is 1.8%, nearly all of it the frames, and twenty-four are 4.7%, the slowest block of 64 within 28% of its time. Making a steep high cut put high takes 6 microseconds, against half of one lower down. Running a whole block through one band before the next was tried and was no quicker, so there is one way in, a sample at a time. `docs/eq.md` has the table.

## The sound round an equaliser

What the picture of an equaliser draws of the sound (`docs/eq.md`, "The sound behind the curve"), measured on 26 December 2026 in a release build on a current Windows machine that was busy with other builds, so these are on the high side. On the audio thread, copying what goes in and comes out into rings: 0.006% of a core for each equaliser at 48 kHz, with nothing allocated and nothing waited on. On the editor's thread, one reading of pitch is 0.19 to 0.25 ms at 48 kHz, 0.33 to 0.37 at 96 and 0.51 to 0.63 at 192; there are two for each picture, before and after, about thirty times a second, so about 1.2% of a core at 48 kHz while an editor is up and none otherwise. The page used to work out a coarser one itself, for the sound after alone, in 0.57 ms. The rings are 256 KB for each equaliser to 48 kHz, 512 at 96 and 1 MB at 192. An equaliser that is the whole plugin and has a sidechain has a third pair for that, half as much again, and one more reading a picture while there is sound on it.

With **Lowest notes** at Fine, measured on 28 December 2026 on the same machine beside other builds, one reading is 0.31 ms at 48 kHz against 0.13 at Quick, 0.51 against 0.21 at 96 and 1.4 against 0.38 at 192, all on the editor's thread. The audio thread does nothing more. Each other plugin drawn beside the sound, four at most, is one more reading, and asks that plugin for the copying Kit Introspect asks of it.

To see it again: `DAP_MEASURE=1 cargo test --release -p kit-webui what_a_reading -- --ignored --nocapture`.

## The full paths, played

Measured on 24 December 2026, when Hindsight, Stillroom, Second Wind, Kit Room and Kit EQ were given the kit's When playing setting: a release build on a current Windows machine, one instance over the sung phrase, the share of one core on average and in brackets the worst block, in blocks of 512. The first figures here from a machine a person plays on.

| | Light, 48 kHz | As rendered, 48 kHz | Light, 96 kHz | As rendered, 96 kHz | Light, 192 kHz | As rendered, 192 kHz |
| --- | --- | --- | --- | --- | --- | --- |
| Hindsight | 2.7% (3%) | the same | 3.2% (4%) | 5.4% (7%) | 9.5% (12%) | 11.1% (21%) |
| Stillroom | 1.4% (2%) | the same | 1.9% (3%) | 2.7% (4%) | 2.9% (4%) | 5.8% (11%) |
| Second Wind | 2.6% (4%) | the same | 2.8% (4%) | 5.2% (8%) | 5.6% (9%) | 10.8% (17%) |
| Kit Room | 1.0% (2%) | the same | 1.4% (2%) | 2.0% (3%) | 2.0% (3%) | 4.8% (9%) |
| Kit EQ, eight bands as filters | 0.4% (1%) | 0.9% (1%) | 0.9% (1%) | the same | 1.4% (2%) | the same |
| Kit EQ, eight bands in linear phase at 85 ms, four following the level | 1.7% (2%) | 4.1% (5%) | 3.8% (5%) | 11.0% (19%) | 8.0% (11%) | 25.8% (48%) |

In blocks of 64 the averages are within half a percent of a core of these but for Hindsight's at 192 kHz, 8.6% at Light and 14.2% As rendered, and the worst block is up to a third of the buffer, with one exception: the last row at 192 kHz, where a block took 107% of the time it had. Everything else plays on this machine with a great deal to spare. How late each is moves by about a millisecond at most: Second Wind and Hindsight are 1 ms sooner at 96 kHz, and Kit EQ as filters is 53 samples later at 44.1 and 48 kHz.

Every plugin that oversamples has the setting too, from 27 December 2026: As rendered is sixteen times the rate and the 130 dB filters, which nothing played had before. Measured that night in a release build on the same machine, one instance over the suite's phrase in blocks of 512. Other builds were running beside some of it, so take a figure as good to about a fifth and a worst block as the most it can have been.

| | Light, 48 kHz | As rendered, 48 kHz | Light, 96 kHz | As rendered, 96 kHz | Light, 192 kHz | As rendered, 192 kHz |
| --- | --- | --- | --- | --- | --- | --- |
| Ballast | 1.1% (2%) | 12.4% (14%) | 2.4% (3%) | 28.5% (32%) | 6.5% (8%) | 74.8% (127%) |
| Bifilar | 1.8% (3%) | 18.9% (26%) | 3.2% (6%) | 38.6% (56%) | 5.7% (6%) | 78.8% (156%) |
| Cleave | 1.5% (2%) | 11.6% (18%) | 2.8% (4%) | 22.7% (30%) | 5.1% (7%) | 45.5% (92%) |
| Cone Rider | 0.4% (0%) | 5.8% (6%) | 0.8% (1%) | 10.7% (12%) | 2.5% (3%) | 22.2% (24%) |
| Grit Iron | 1.0% (1%) | 9.8% (10%) | 1.2% (2%) | 19.3% (20%) | 3.9% (4%) | 38.5% (39%) |
| Henry | 2.9% (5%) | 19.4% (20%) | 5.2% (12%) | 39.2% (40%) | 10.1% (22%) | 79.3% (83%) |
| Inrush | 1.7% (2%) | 6.0% (8%) | 1.2% (2%) | 10.0% (16%) | 1.0% (2%) | 24.8% (32%) |
| Ironside | 0.7% (1%) | 6.0% (6%) | 1.4% (1%) | 9.4% (12%) | 2.7% (3%) | 22.5% (24%) |
| Kindling | 1.3% (2%) | 15.9% (24%) | 2.4% (4%) | 31.2% (48%) | 4.8% (8%) | 64.2% (100%) |
| Kit Iron | 1.9% (3%) | 10.4% (12%) | 1.9% (4%) | 20.1% (23%) | 3.5% (7%) | 39.3% (48%) |
| Kit Valve | 1.2% (3%) | 9.8% (13%) | 3.2% (7%) | 25.2% (27%) | 6.5% (15%) | 52.5% (54%) |
| Lamina | 1.1% (1%) | 13.3% (14%) | 2.3% (2%) | 26.9% (27%) | 4.2% (4%) | 52.2% (55%) |
| Lodestone | 1.2% (2%) | 12.3% (13%) | 1.8% (2%) | 25.1% (26%) | 4.1% (5%) | 47.3% (52%) |
| Quench | 1.7% (5%) | 19.5% (33%) | 4.3% (12%) | 31.6% (68%) | 6.9% (19%) | 63.9% (162%) |
| Rough Patch | 1.6% (4%) | 8.7% (10%) | 1.8% (4%) | 18.2% (21%) | 4.2% (9%) | 36.7% (41%) |
| Shiver | 1.6% (2%) | 10.9% (12%) | 2.5% (3%) | 23.2% (25%) | 3.8% (5%) | 41.3% (50%) |
| Small Hours | 3.1% (5%) | 30.3% (31%) | 6.1% (10%) | 60.0% (63%) | 10.6% (19%) | 122.3% (130%) |
| Stillglow | 0.9% (1%) | 9.7% (10%) | 2.7% (4%) | 14.7% (19%) | 5.1% (8%) | 36.7% (39%) |
| Switchgear | 1.3% (2%) | 13.4% (14%) | 3.5% (5%) | 24.7% (28%) | 7.0% (11%) | 51.6% (56%) |
| Tickler | 0.9% (1%) | 11.2% (11%) | 1.8% (2%) | 22.0% (22%) | 3.6% (4%) | 43.2% (48%) |
| Undertow | 0.7% (1%) | 4.8% (5%) | 0.7% (1%) | 9.4% (10%) | 2.2% (3%) | 17.4% (20%) |
| Yoke EQ | 3.2% (3%) | 38.7% (42%) | 6.4% (7%) | 81.1% (89%) | 9.7% (13%) | 155.7% (161%) |
| Wound Bells | 4.9% (7%) | 38.5% (57%) | 4.5% (7%) | 75.1% (109%) | 7.9% (13%) | 107.0% (186%) |

All of them play as rendered at 48 kHz, for 5% to 39% of a core. At 96 kHz Wound Bells is over the time it has in its worst blocks and Yoke EQ is close to it. At 192 kHz Small Hours, Wound Bells and Yoke EQ need more than a core, and Ballast, Bifilar and Quench can miss a block (Kindling is at the edge). That is what the setting is for: a listen before a render, and Light to play by. Each is 26 samples later than Light.

To see a plugin's own: `DAP_MEASURE=1 cargo test --release -p NAME what_playing_as -- --ignored --nocapture`. Kit EQ starts with no bands, so its figures are from its own test, `what_eight`.

## Where vectors will pay, and what comes next

Vector instructions do many of the same thing at once. Two kinds of work in an audio plugin have that shape, and the kit has neither yet:

1. **Oversampling filters.** Built, and measured above: the plain build's four at a time is all these short sums can use.
2. **Voices.** An instrument's notes are the same sum done once a note. Aftersound's strings could run four or eight notes abreast.

How it will be written, following the survey the owner pointed to (Shnatsel, "The state of SIMD in Rust in 2025"):

- Stable Rust will not vectorise a float sum by itself, since doing so changes the order of the additions. So the sums are written as eight running totals side by side, which it will.
- One build must run on every machine. Each hot routine is compiled twice, for the baseline and for AVX2 with FMA, and the faster is chosen once at start by asking the processor. No dependency is needed for that; a portable SIMD crate with dispatch built in (`pulp`, `fearless_simd`) is the step after, if hand-laid lanes prove too clumsy.
- Each such routine has a test that both versions give the same numbers, and a measurement beside it here.

What is not on the list: faster approximations of `tanh` and the like. They are where most plugins buy speed, and they are a trade of quality for it, which is not wanted here.

## The valve with everything at its most

Measured on 28 December 2026 in a release build, after a chain with Kit Valve set so was reported as heavy: Input at +24 dB, two valves strapped, and Bias, Grid, Bloom, Feedback, Sag and Glow at 100%. One stereo instance over three seconds of a glide from 20 Hz to 20 kHz, in blocks of 512, twice or more each way with other work on the machine, as a share of one core:

| | Playing, 48 kHz | Rendering, 48 kHz | Playing, 96 kHz | Rendering, 96 kHz |
| --- | --- | --- | --- | --- |
| Before | 30 to 33% | 67 to 68% | 54 to 66% | 135% |
| After | 21 to 23% | 20 to 24% | 40 to 46% | 42 to 48% |

With bias and grid full the curve has a corner in it, and Auto goes to sixteen times the rate for nearly any sound: 1.5 MHz in a song at 96 kHz. On top of that, feedback looked for its answer three times a sample while playing and eight in a render, two readings of the curve each time. The slope now comes from the reading already made, and it stops once a turn moves the answer by less than a thousand millionth. The sound is the same to 142 dB down while playing and 300 in a render. With Feedback at nought, where the valve opens, none of this runs and the cost is what it was. What is left is the sixteen times. Holding it to eight in a song already at 96 kHz would halve it, and would change the sound a little, so it is not done.

## Quench, two valves a note

Quench, measured on 5 December, is the dearest instrument so far, and every bit of it is the oscillators: each note runs two loops of a tank and a valve, and each loop is oversampled whole, since the valve is inside the loop and cannot be run at one rate and heard at another. Three notes held at 48 kHz in blocks of 64 cost 1.5% of a core with Oversampling Off, 3.3% at Auto (which takes most of them to twice the rate, as their reach asks), 4.2% at 2x and 7.7% at 4x. Its suite's phrase comes to 4.1% at 48 kHz, worst block 11% of its length. All eight notes at once at Auto would be about 9%, under the ceiling but not by much. Nothing was taken off the sound for it. What would pay, untried: running the two sides of a note abreast in one lane, as is said above of Aftersound's strings, and leaving a quenched oscillator at the plain rate while it sits at the hiss.

## Wound Bells, three coils a note

Wound Bells, measured on 10 December, is now the dearest instrument for what it holds: each ringing note is up to three of the kit's coils, 71 ns a sample each, and the whole bank runs through one oversampler. The suite's three notes of a bar cost 4.2% to 5.4% at 48 kHz in blocks of 64, at twice the rate, and 4.3% to 5.1% at 96 kHz in blocks of 4096, at the plain rate; all eight notes would be about two and a half times that. Three things were done, none heard: Auto picks its rate from the settings alone, as the hardest note on any key of a piano would want it, where reading the sound picked twice the rate at 96 kHz too (10.9% there, over the ceiling); two exponentials a sample went into the coil's retune; and an upper partial that has rung down 115 dB under a full strike is let go while playing (a render at Best keeps every one). What would pay, untried: running the coils of eight notes abreast in vectors, since each does the same sums.

Measured again on 27 December, all eight notes of a bar ringing cost 18.9% of a core at 48 kHz and 19.1% at 96 kHz, on the owner's Windows machine in blocks of 64: over the ceiling, and more than the two and a half times foretold above. The suite's three notes are what the budget is held to.

A sound brought in (0.5.0) could have been three coils like a body, and that was measured first: its six sounds were then 5.4 dB apart in tone on average where the four bodies are 5.2, which is no wider, and every coil more is 71 ns. So a sound has one coil, the key's, which fills the core, and up to 24 other overtones ride on it: each too quiet and too high to fill the core itself, which leaves a plain ring turned by one complex multiply and bent, three thousand times a second, to where the core has the coil. Eight notes of a sound with all 24 cost 4.7% at 48 kHz and 9.2% at 96 kHz, where the eight coils alone (Plain) are 3.8% and 7.6%, and the six sounds are 15.0 dB apart. A voice is also no longer tuned again in a block in which nothing it is tuned by has moved. With no sound in, the demos are the same to the bit.

## Inrush, a winding a note

Inrush, measured on 11 December, works out for each sounding note a flux, the kit's nickel curve once and a sine turned by a multiply, at four times the rate (Auto, from the settings, as the hardest start on C8 would want it), and one stack of plates for all of them, in two to four steps a sample for the loose plate's strike. The suite's phrase costs 1.6% to 1.9% of a core at 44.1 and 48 kHz and 1.8% at 96 kHz; held notes at 48 kHz in blocks of 64 cost 1.5% for one, 2.4% for three and 5.4% for all eight (5.1% at 96 kHz). Two things were done before it was measured, neither heard: the curve is worked out once a sample, where the stretch and the current drawn each worked it out again, and the sine of the phase is turned rather than called. The first build counted the loose plate's ring of contact, some fourteen times Stack, as what Auto had to keep from folding, which asked for sixteen times the rate and 11% of a core, over the budget; the strikes are a buzz far under the hum and are left out of the choice.

A sound brought in (0.5.0) was to be the ring of its plates, and that was measured first, with the plates at a fixed pitch and tuned to each key. Rung by the hum, the kit's six sounds came out 1 to 3 dB apart in tone on average, since a hum rings only the overtone it stands on: a plain tone at the key, whatever was bolted there. Struck by the jump of the core as its key is switched on they are 11.4 apart as it opens, and 14.2 with the plates tight, where Inrush's own six presets are 7.9. So it is struck, and the hum does not drive it. Eight held keys with all 24 overtones each cost 5.8% of a core at 48 kHz and 6.0% at 96 kHz, in blocks of 64 on the owner's Windows machine, where the same keys with none cost 4.1% and 4.5%. With no sound in, the demos are the same to the bit.

## The transient reading and split, and the first routine built twice

`kit_dsp::Transients` (`docs/transients.md`) is eighty filters and twenty pairs of readings a sample, on both sides at once, and costs 104 ns a sample at 48 kHz in steady noise and 126 ns with a hit every fifth of a second: 0.50% and 0.61% of a core (150 ns, 0.73%, on a chord with a burst five times a second). With one filter a band, as it first was, it began at 176 ns and came to 80. What brought it down, none of it at the sound's cost:

- **Rows.** What each band holds was first kept band by band. Kept as one row a quantity, the same sums run several bands abreast.
- **Sums in fours.** What is added across the bands (the whole's power, the striking power) was one running total, which a processor must do in order. Four running totals, added at the end, are four sums at once, in an order that is written down and so the same on every machine. The logarithm is taken only for a band that is striking, and most samples none is; nor is any of the work on a strike's share done then.
- **Built twice.** This is the first routine in the kit compiled both for any processor and for one that does four doubles at once (AVX2), as "Where vectors will pay" above said it would be done: the processor is asked once, when the reading is made, and a test holds the two builds to the same numbers to the last bit. Nothing is fused or reordered, which is why they are. Without AVX2 it is 182 ns, 0.87%.

It is the one `unsafe` block in `kit_dsp`: the call into the second build, which is sound because the processor was asked first.

The second filter in each band cost about 40 ns and bought steeper sides; it was kept for what it did to the split (`docs/transients.md`, "Two filters in a row").

`kit_dsp::TransientSplit` was 215 to 303 ns a sample as a split by band alone, 1.0% to 1.5% of a core. One thing was found and put right on the way: wrapping a queue round by dividing cost more than the whole of the rest, 520 ns where it was then 273.

With the foretelling (`docs/transients.md`, "How the foretelling works") it is 600 ns within 1 ms and 650 within 5 ms on a chord with a burst of noise five times a second: 2.9% to 3.1% of a core, measured as a plugin would have it (`cargo test --release -p kit-dsp --test transient_cost -- --ignored --nocapture`). Of that the reading of the sound is 150 ns. The rest was not measured apart: by what the split cost before, the second reading, of what is new, is about as much again, the bands 150, and the foretelling some 200: two transforms of 2048 a side every 1024 samples and a small sum for each of 1025 bins.

Looking at each of its bands as it waits (2 January 2027) adds about a tenth with no key: 547 ns within 5 ms, 2.6% of a core at 48 kHz, on a faster machine than the lines above. Timed beside what it was by `what_the_split_costs`, steady noise went from 544 ns to 616 and a hit every 190 ms from 616 to 680. Part of it is paid for: a band that has been shut for longer than its opening remembers is passed by, which gave back 5%. Fitted keys do not use it and cost what they did.

All of a frame's work once fell on the sample that completed the frame, and the slowest 16 samples took 150% of their time: a dropout at a small buffer. It is now dealt out evenly over the hop that follows, in the same steps as the kit's linear phase work (`Fft::part`), at the price of foretelling one hop further ahead, and the slowest 16 samples take 11% to 13%.

What is left: the two readings could share their first filters' work where what is new is the sound itself, which is most of the time; the filters are in doubles, as `docs/quality.md` asks of every filter; the bands' running means are one chain a side and could run the two sides abreast. None tried.

## A room whose times are moved as it plays

The budget check never moves a setting. Kit Room's own test of ten decay points did (27 December 2026), and at 96 kHz in blocks of 16 a block in which one of ten was moved, two of them narrow, took 3.2 ms, 19 times as long as it lasts; one of five took the whole of it. A room was worked out in one go: up to six tries at each of eight lines, and with narrow points in up to five ways. It is now worked out a piece at a time as the room plays, a try every so many samples, and what it comes to is the same to the bit, over 3,000 rooms drawn by chance. Timed as the check times, in the check's build, on the owner's machine:

| A time moved in every block of 16 at 96 kHz | Before, worst block | After |
| --- | --- | --- |
| Five points | 102% | 13% |
| Ten, two of them narrow | 1,946% | 23% |

What it costs is that a moved time is there a little later: 2 to 10 ms with five points, 9 to 18 with ten, and up to 35 with ten of which half are narrow, over two hundred rooms of each drawn by chance. One moved all the while goes from each room it is worked out for to the latest asked. Before anything has been heard, after a reset, and in a plugin that sets its room as it is prepared, it is there from the first sample. Kit Room does that last, which took its first block from 45% to about 20%.

On CI's machine that was still over the budget's mean: 11.0% of a core with one of ten points moved in every block of 16 at 96 kHz, three times over. Two things brought it down, neither changing a bit of the sound (3,000 rooms compared, and each has its own test). A try works out what does not go by the pitch once and not at every pitch, and takes its filters side by side. And **a setting is worked out in its own terms only when it has moved** (`Runner`), where every one a plugin asks for took a power in every block: that is every plugin's gain, most at the smallest blocks and with the most settings. On the owner's machine, before and after within a minute of each other, 96 kHz in blocks of 16: ten points at rest 4.9% to 3.9%, one of them moving 7.0% to 5.6%.

And over again on 1 January 2027, by a hair: 10.07% and 10.33% in blocks of 16 at 96 kHz, on a machine where the same code had passed four hours before. Parts were left out one at a time, each way taken in turn block by block within one run, since two runs a minute apart differed by up to twice. The diffuser was the most of it, then the equalisers with no band on, the setting of them every block, and the lines' losses. Four things were done, none changing a bit of the sound (28 renders compared with the code before, most with settings moved by chance):

- The lines of a bank lie each in one run of memory. Side by side, each of over fifty reads a sample fetched anew every other sample.
- The eight lines' losses are taken side by side, two at once.
- An equaliser with no band on passes its eight by in one step.
- Kit Room makes its bands again only when a setting of theirs has moved.

On the owner's machine with another check running, the fastest of nine passes of each block, 96 kHz: one of ten points moving in blocks of 16, 7.0 to 7.4% before and 6.3 to 6.6% after; at rest in blocks of 64, 4.6 to 4.8% and 4.0%. Tried and not kept: the mix that spreads eight channels written four at once, which was no quicker.

And once more that evening: 10.03% at best of three, on the same test. Clocks round each part of a moved block said where it went. Three things were done, none changing a bit of the sound (3,000 rooms drawn by chance, each moved while it rang, compared with the code before):

- The kit looked at every setting by itself in every block to see whether it had moved, and Kit Room has hundreds. They are looked at sixteen at a time, and the bands' settings with them (`Block::moved`).
- What a line is to lose at each pitch was worked out twice in every try, and is the same for all of a line's tries. It is worked out once.
- The lines' losses are built twice, as the ridden bands are, for a processor that takes four doubles at once.

On the owner's machine, turn about: one of ten points moving in blocks of 16 at 96 kHz, 6.6 to 6.9% before and 6.2 to 6.3% after. Tried and not kept, since none was worth a fiftieth of it: the sums of a try built for four at once, its logarithms taken side by side, and its additions in four runs.

## The ceiling and the ridden bands

Brimful (9 December 2026) is the kit's ceiling (`kit_dsp::Ceiling`) after its three ridden bands (`kit_dsp::BandRide`). Its first check failed the budget at 96 kHz, 10% to 11% of a core in the check's own build. What took it to 4% to 8% there, each kept to the same sound by the kit's tests:

- The bands' two filters are worked out once and folded: a filter that is the same forwards and back costs half its taps. The second, whose border is never under 1 kHz, is a quarter the length of the first (5 ms against 20), with a plain delay to bring it level.
- The ceiling's own filters are folded the same way, and its eight readings between samples are taken in pairs that share their taps.
- Over 64 kHz the true peak reading takes off what lies above 22 kHz, not 92% of the way to the top, so its filter is as short in time as at 48 kHz, and reads with 16 taps a point where it reads with 128 at the plain rates: there is nothing between the samples up there that fewer taps miss.
- The waits are plain rings that are read where they are written, not a delay line that works out its place by remainder each sample.

In the release build, timed three times the same afternoon on a machine that was busy: 3.3% to 5.6% at 48 kHz in blocks of 64, and 4.2% to 5.3% at 96 kHz in blocks of 4,096. Timed alone at 48 kHz the bands are about 1.1% and the ceiling with true peak about 2%; with true peak off the ceiling is next to nothing. Reading by the standard's printed filter as well (26 December 2026) cost nothing that can be told from the noise, 1.67% before and 1.69% after: each short reading and the one with its taps backwards are now one pair of sums.

The budget check never moves a setting, and moving one is where the bands were dear. A border moved while playing had its new filter worked out in one block, an inverse transform of 8,192 points at 96 kHz, and again in every block while the last move was still being crossed to. Timed as the check times, each block the middle of five runs, in the check's build, with the low border moved every 400 blocks of 16 at 96 kHz: the block of the move took 118% of its length, a dropout. The filter is now worked out a part a block, the same to the bit (`kit_dsp::BandRide`), and the worst block with the same moves takes 31%, against 17% with nothing moved.

Its parts on their own (25 December 2026), release build, the owner's Windows machine, as a share of one core, mean and worst block. Kit Ceiling on a sound that is over the ceiling all the time, which is the most it can cost, in blocks of 512:

| | 48 kHz | 96 kHz |
|---|---|---|
| Light | 1.9%, 2% | 1.8%, 2% |
| Fair | 7.6%, 10% | 17%, 26% |
| Fine | 17%, 21% | 32%, 43% |
| Pristine | 52%, 63% | 98%, 125% |

Those are from before the late turns were kept in the spectrum ("The least change in the spectrum", below), which has what they cost now. Kit Limiter on a made mix 9 dB over: 0.9% with Catch off, 1.0% by the samples and 2.6% by true peak at 48 kHz, and 2.0%, 2.1% and 3.5% at 96. Each is a single run of `what_each_way_costs_to_play` and `what_each_catch_costs_to_play`, best of the passes the budget takes. Kit Dither was held to the suite's budget and not timed apart.

## An ear that only listens

Sore Spot's worst block at 96 kHz in blocks of 16 read 47 to 110% of its length on Windows, over the half it is allowed about every other time it was measured, against a mean of 8%. It was not what it reads: finding the partials and adding up how they rub is about 10 of the block's 167 microseconds. It was the last window of the way back to sound, which the ear throws away: 128 kB written that the cache had let go of since the frame before. The first window came next, for the same reason.

`Frames::listening` leaves out the way home and cuts each piece finer where the sound was halved in rate on its way there. The spectra are the same to the bit on the same samples, and the worst block reads 32 to 38% over five runs. The mean did not move by more than one run differs from the next: a valve a band a side is nearly all of it.

## Sending

What it costs a plugin to send its sound to another (`docs/decisions/0017-sound-sent-from-plugin-to-plugin.md`), timed on Kit Send, which does nothing else: the best of seven passes over twenty seconds at 48 kHz, release build, on the owner's Windows machine, 25 December 2026, as a share of one core.

| | blocks of 64 | blocks of 512 |
| --- | --- | --- |
| Off | 0.04% | 0.03% |
| Sending, one band | 0.07% | 0.06% |
| Three bands, 10 ms | 0.35% | 0.33% |
| Three bands with a narrow one low down | 0.49% | 0.49% |

So one that is off costs next to nothing, and it is the bands that cost, as they do in any plugin's Mix. Taking was not timed apart.

## Being looked at

What it costs a plugin that another may look at it (`docs/decisions/0018-looking-at-a-plugin-from-another.md`), timed on one that only copies its sound: the best of fifteen passes over twenty seconds at 48 kHz, release build, on the owner's Windows machine, 25 December 2026, as a share of one core.

| | blocks of 64 | blocks of 512 |
| --- | --- | --- |
| With no way to be looked at | 0.032% | 0.030% |
| Able to be, and nobody looking | 0.042% | 0.038% |
| Looked at | 0.041% | 0.037% |

So it is about a hundredth of a percent for every instance, all the time, and what being looked at adds to that is too little to time this way. A test on a copy is work of its own, on a thread of its own, and is not in these figures; nor is Kit Introspect itself.

## Writing down what the host asks

Every instance keeps the first calls its host makes and the latest (`docs/decisions/0029-what-a-host-asks-of-a-plugin.md`), all the time. Ten million of them one after another, release build, on the owner's Windows machine, 28 December 2026: 32 nanoseconds for a block of sound that goes on from the last, and 56 for any other call. In blocks of 64 at 48 kHz that is 0.002% of a core, and it does not grow with what the plugin does. It is 40 KB an instance.

## A chain of plugins

What Kit Chain costs beside the plugins in it (`docs/decisions/0021-changing-a-chain-as-it-plays.md`), timed with steps that do next to nothing, each from a file of its own: the best of nine passes over ten seconds at 48 kHz in blocks of 128, release build, on the owner's Windows machine, 25 December 2026, as a share of one core. Matching each step or not, and having the editor's picture drawn or not, made no difference that could be told from the noise.

| | |
| --- | --- |
| Nothing in it | 0.15% |
| One step | 0.30% |
| Four | 0.74% |
| Twelve | 1.97% |
| Parted by pitch in two, both lanes empty | 0.41% |
| Parted into the middle and the sides | 0.17% |
| Parted into hits and the rest | 2.33% |

So a step is about 0.15% whatever is in it, and all but a little of that is the plugin's own runner, which it pays on a track too. A step that is moved runs twice for about four seconds, and what would be missed runs the whole chain through a few seconds of sound once for each step and twice more, on a thread of its own.

Kit Chain holds up to 64 from 27 December 2026. That day the same machine had other programs building, and there was no quiet hour to time it in: twelve steps read 6.2%, where the table has 1.97%, 24 read 13.0% and 64 read 46.7%. So 64 are about seven and a half times twelve, for a little over five times as many, and by the table's measure about 15% of a core with nothing worth hearing in any of them. A step holds what lately went by it, which is about 1.3 MB at 48 kHz and 4.3 MB at 192 kHz. Laying out 64 plugins of ours took the host's own thread 0.6 s, a hundredth of a second each. What it would take to play lanes on several cores, and why they are not, is in `docs/decisions/0025-one-core-for-a-chain.md`.

## Open

- Hindsight on the budget's line on CI's Windows machine (10 December 2026): three pull requests that did not touch it failed on its budget at 44.1 kHz, one block size of the four reading 10.05% to 11.5% of a core while the others read 6% to 7.5%. Timing noise on a plugin too near the line, so the plugin was made lighter and no check was touched. Counted under callgrind over the check's own pass (the sung sound on every input, from a cold start, in the check's build), a sample cost 16,330 instructions at 44.1 kHz and now costs 13,090; 17,920 and 14,250 at 48 kHz; 10,620 and 8,770 at 96 kHz, where it works at half the rate. A fifth less, and on the daily machine 3.75% of a core became 3.1%. All of it is in the fit of keys to a mix (`kit_dsp` `transient_fit`), and all of it gives the same sound to the last bit, each change held to the code as first written by a test: a band's taps read from one ring holding every key's two sides at each place; the sums added a row at a time, both sides in one visit; what is due counted, where it was divided for at every sample; and a lag's look searching for the runner-up only when the strongest lag stands out. Tried and not kept: reading each lag as it is added to, which cost more than the look it saved. What is left is spread evenly: ten bands' fits (29%), the six ladders (12%), the two lags (12%, and an eighth of that once four seconds have gone by, which the check never reaches), the sums a band keeps for the squeeze, and Hindsight's own. If CI's noise reaches past this, the next lever is not free: the lag finder's first four seconds at full pace, which is how soon a key that arrives early is found.
- Kit Limiter on the same machine (27 December 2026): 6.0 to 7.8% of a core at every rate and block but three measured one after the other, which read 10.2 to 11.7%, and the ones either side of them did not. Something else had the machine for two seconds, and it cost a check of forty minutes. What is over is now measured again after all the rest, twice at most, against the same ceilings, and is over only if it is every time: another program can only add to what is measured.
- Closed 9 December 2026: the loudness meter (`kit_dsp::Loudness`) read its true peak through a ring of the last twelve samples, with a remainder for every tap. It now keeps each sample twice, twelve apart, so the last twelve are always side by side: 198 ns a sample at 44.1 kHz in a release build on the daily machine, now 56, and the same reading to the bit (a test reads it both ways). And its integrated figure and range, each a walk over 751 bins (the range with a power for each), were worked out whenever asked: a plugin that sends them every block paid that 6,000 times a second at 96 kHz in 16-sample blocks. They change only when a 100 ms step ends, so they are worked out then and kept, again the same to the bit (a test reads them both ways at every 97th sample). Found when Brimful took the meter on its output and ran 10% to 13% of a core at 96 kHz in 16-sample blocks against 6.6% in long ones.
- Brimful 0.1.3, with its loudness reading and 16-bit Strong dither on: 15,617 instructions a sample at 48 kHz in 512-sample blocks under callgrind, from 14,594 before them (7.0% more; 5.0% with dither off), and 15,984 from 14,903 in 16-sample blocks (7.3%): about 0.4% of a core. Its timings in the budget check on the daily machine ran from 5% to 11% of a core across runs of the same build, the noise noted above, so the count is the figure to trust here.
- A render to a file is not held to the budget, and gets what playing makes cheaper at high rates whole, at the owner's word on 9 December 2026: the rooms (Kit Room, Stillroom) run at the host's own rate, Hindsight and Second Wind find what they find at the full rate, and Brimful's ceiling keeps the design of the plain rates (`docs/quality.md`, Rendering). Playing keeps every boundary below.
- Brimful 0.1.6 (11 December 2026) holds what is over the ceiling in a render at Best by the least change that holds it (`kit_dsp::LeastChange`): a frame solved all at once, in a hundred steps of two transforms each and forty more of eight, every half frame that has anything near the ceiling. Measured, optimised build, one core of the daily machine: the owner's loudest minute at 48 kHz, over the ceiling throughout, through the ridden bands and this, in 50 seconds, so about 0.8 of real time at its worst; a frame with nothing within 3 dB of the ceiling costs a copy. It is never run while playing, so the budget below does not see it.
- Brimful 0.1.8 (13 December 2026) plays it at three depths (`kit_dsp::Depth`): Pristine, all hundred turns of a frame; Fine, thirty; Fair, twelve. Measured, optimised build, one core of the daily machine, a sound over the ceiling all the time, which is the most it can cost, as a share of one core, mean and worst block in blocks of 512: at 48 kHz Light 5% and 5%, Fair 13% and 14%, Fine 23% and 27%, Pristine 64% and 75%; at 44.1 kHz 5%, 12%, 22% and 59%; at 96 kHz 6% and 7%, 31% and 37%, 58% and 68%, 162% and 204%. In blocks of 16 the worst block is about twice the mean at every depth past Light. So against Light a depth costs about 3, 5 and 13 times, which is what the face says; nothing is assumed of a faster machine. What each depth keeps was measured on the owner's minute at one loudness before Spare tones was on, not since: a gain loses 2.4 dB of the strikes' edge and leaves the sides' new sparkle at -16 dB; Fair 0.9 dB and -21 dB; Fine 0.3 dB and -25 dB; Pristine 0.1 dB and -33 dB (`kit_test::words`). The owner has since heard Fair and Fine and approved both (`docs/limiter.md`, "On the face").
- **The least change in the spectrum** (28 December 2026). A late turn went from the frame to its spectrum and back for its slope, then there again to be clipped at four times the rate, where the transforms are four times as long, and back. All it needs the sound itself for is the clip. The rest is sums, which come to the same in the spectrum, so the forty late turns now stay there. And a frame's spectrum at four times the rate is empty but for the frame's own part, so the clip is four transforms of the frame's own length, each of the spectrum turned by a quarter of a sample more than the last, there and back. The answer is the old one to within 1e-12 (`the_late_turns_kept_in_the_spectrum_come_to_what_they_do_out_of_it`, with the old way kept in the test). A quarter off was hoped for and about a third came off. The weighing of a frame, which with Spare tones up takes a logarithm and a power for each part of the spectrum, was done on one sample and is now done in pieces, which is what the small buffers needed. Optimised build, one core of the owner's Windows machine, a sound over the ceiling all the time, both ways measured within the hour, mean and worst block:

  | | | Before | After |
  |---|---|---|---|
  | Brimful, 48 kHz, blocks of 512 | Fair | 8%, 9% | 6%, 7% |
  | | Fine | 14%, 16% | 10%, 11% |
  | | Pristine | 39%, 46% | 26%, 29% |
  | Brimful, 48 kHz, blocks of 16 | Fair | 8%, 28% | 6%, 12% |
  | | Fine | 14%, 29% | 10%, 16% |
  | | Pristine | 40%, 66% | 26%, 34% |
  | Brimful, 96 kHz, blocks of 512 | Fair | 16%, 19% | 13%, 14% |
  | | Fine | 30%, 38% | 22%, 25% |
  | | Pristine | 87%, 111% | 59%, 68% |
  | Brimful, 96 kHz, blocks of 16 | Fair | 17%, 112% | 13%, 31% |
  | | Fine | 31%, 131% | 23%, 43% |
  | | Pristine | 86%, 132% | 59%, 85% |
  | Kit Ceiling, 48 kHz, blocks of 512 | Fair | 7.3%, 8% | 5.2%, 6% |
  | | Fine | 14.0%, 16% | 9.2%, 10% |
  | | Pristine | 36.7%, 43% | 25.0%, 28% |
  | Kit Ceiling, 96 kHz, blocks of 512 | Fair | 14.9%, 18% | 11.1%, 12% |
  | | Fine | 29.4%, 34% | 20.6%, 23% |
  | | Pristine | 87.7%, 104% | 58.8%, 69% |

  So at 96 kHz every depth now fits in its time on this machine, where in blocks of 16 none of the three did. Light is 2.8% in Brimful and 1.8% in Kit Ceiling at 48 kHz, so past it each costs about 2, 4 and 9 times Light in Brimful, whose bands are paid for at every depth, and 3, 5 and 14 in Kit Ceiling, which is what their faces say. Not measured again on the daily machine, which is slower: by the same share off, Pristine would still be about all of one of its cores at 96 kHz.
- Brimful 0.1.7 (11 December 2026) can play it: When playing at As rendered, off until asked for. Three things brought the cost down first. The clip between the samples is made once a turn and not twice, which leaves the ceiling after it 0.27 dB to take where it had 0.07 and the two masters 62 dB apart; every transform takes its passes two at a time, the same sums in the same order and so the same to the last bit, a quarter quicker; and for playing the work of a frame is spread over the half frame after it, a turn or a clip at a time, so the heaviest sample carries 12 transforms and not a thousand. The owner's minute now renders in 33 seconds where it took 50. Played, on a sound over the ceiling all the time, which is the most it can cost, in the build the tests use: 48 to 56% of a core at 44.1 kHz, 57 to 62% at 48 kHz and 142 to 161% at 96 kHz, the worst block about twice the mean at blocks of 16 and
  64. The daily machine is one 2.1 GHz server core. This is outside the budget below by a long way, knowingly: the budget is for what a plugin costs as it starts, and this is a setting a person turns on to listen. At 96 kHz it does not play on this machine. Not measured: a current desktop core. The late turns have been kept in the spectrum since 28 December, which is the next thing here.
- Closed 9 December 2026, for Second Wind: from 96 kHz up it finds, keeps and plays the strikes at half the rate, between `kit_dsp::Halved`'s filters, and Tone and the sound itself stay at the session's rate. In the check's build, three runs on the daily machine: 4.3% to 4.6% at 96 kHz when the machine was quiet, up to 7.6% when it was not, from about 8%. Before it was done, the split whole and at half the rate were scored at 96 and 192 kHz on a kick on a bass note, a hat on a bass note, a burst in a chord and a click on a tone, by how much of the hit stayed in the rest and how far the strikes were from the hit, both under 20 kHz: the same to half a decibel, and at 96 kHz a little better at half the rate in three of the four. Not at 88.2 kHz, where the round trip through the filters is 0.74 dB down at 20 kHz and 0.04 dB at 19 kHz; at 96 kHz it is flat within 0.003 dB to 20 kHz. Hindsight, which has halved from 64 kHz up since it shipped, had that 0.74 dB at 20 kHz at 88.2 kHz in what it adds back. Brought to the owner, who chose the full rate for a mastering plugin: Hindsight 0.1.1 works whole at 88.2 kHz. Measured on a bus that is the whole mix turned 12 dB down, with tones from 16 to 20 kHz in it: halved at 88.2 kHz, 19.5 kHz came out 0.6 dB and 20 kHz 1.9 dB too loud, with 22 and 12 dB beside them; whole, all within 0.01 dB, with 64 dB or more. Halved at 96 kHz, all within 0.02 dB, with 40 to 44 dB beside them, where whole it is 60 to 69. Counted in instructions over the same two seconds in the check's build, whole at 88.2 kHz is 1.90 times the work of 48 kHz, as whole at 96 kHz would be (1.92), and halved at 96 kHz 1.18: the split's frames double from 69 kHz up, so 88.2 costs what 96 does. From Hindsight's 6% to 7% at 48 kHz on CI that is 11% to 13% at 88.2 kHz, over the 10% the suite holds at the rates it times, of which 88.2 kHz is not one.
- Second Wind (8 December 2026) is the first plugin on the transient split, and the dearest plugin yet at 96 kHz: 7.9% to 8.2% of a core there and 3.8% to 4.3% at 48 kHz, against the suite's ceiling of 10%. Nearly all of it is the split: timed alone the same day it was 3.6% at 48 kHz and 8.5% at 96 kHz on a tone with a hit every fifth of a second, and everything Second Wind adds about 0.1%. The split runs at the host's rate however high, where the room runs at half above 64 kHz (`docs/reverb.md`); doing the same for the split, or the shared first filters named above, is what would give a plugin on it room at 96 kHz. A kit change, in its own pull request.
- Hindsight (9 December 2026) is the first plugin on the split with two keys fitted to a mix, which costs by the sample. Its first full check failed the budget: in the check's own build (`profile.dev`, optimised with debug assertions) it was 7% to 10% of a core from a cold start, where the release build had said 6%, and nothing in it was one hot spot. Counted by instructions, a cold start was twice a settled one, the lag finder working at full pace for its first four seconds. What took it to 4% to 6% in the check's build, each by its own test: the lags taken four abreast and the six ladders (the mix's two sides and each key's) run abreast, both to the same last bit as before; the sound's own reading not taken with fitted keys, which nothing steered by; and a key's strikes turned off when nothing uses them (`strikes_of`), which Hindsight does unless Edge is up. In the release build, from a cold start with both buses playing: 4.2% at 48 kHz, 4.8% with Edge on one bus and 5.7% on both. Over 64 kHz it brings what it reads down to half the rate and what it makes back up (`kit_dsp::Halved`): 4.9% to 6.1% at 96 kHz, where it would have cost twice the 48 kHz figure. The mix itself waits whole and never goes through those filters.

- The suite's budget check plays every plugin with its settings still, and the reset check times a reset; nothing times a setting moved while playing, which is where Brimful's bands were found to drop a block (above), and by hand. A check that moves each setting and times the block it lands in, held to the same worst block, is next, in its own pull request: other plugins may be found by it.
- These numbers are from one Linux machine but for those under "The full paths, played", which are from a Windows one. Nothing has been timed in a host, and a host's own cost for each parameter change is not something a test here can see.
- Oversampling's own open ends are in `docs/quality.md`.
- Seen once, on 5 December 2026, in CI: Stillroom's `is_within_budget` failed on a commit that had not touched it. One block of 16 samples at 96 kHz took 57% of its length on the runner where the mean was 6.6%; the next run passed. The owner's word is to leave the check as it is and look again if it happens a second time. If it does: say so here with the date and the figures, rerun, and bring it to the owner. A check is not weakened to get past it.
- Seen a second time, on 9 December 2026, on the Linux machine the daily run uses, in the full check for Brimful: Second Wind's `is_within_budget` failed on a commit that had not touched it (the kit's changes that day were to the ceiling and the ridden bands, which it does not use). In blocks of 16 at 96 kHz its mean was 10.5%, the worst block 23.5%; timed alone twice straight after, the mean was 8.3% and 8.4%, the worst block 26%. Nothing else was running beside the check. Second Wind has the least room of any plugin at 96 kHz (above), so its noise reaches the line first. The check was run again as it stands and brought to the owner; the cure named above, the split at half the rate over 64 kHz, is a kit change of its own.
- Seen a third time, later on 9 December 2026, on the Linux machine the daily run uses, in three full checks for Lamina, which touches no other plugin and nothing in the kit: `is_within_budget` failed for Brimful (48 kHz in blocks of 32, a mean of 10.3% to 10.6%), then with every crate run (`--no-fail-fast`) for Brimful, Hindsight (96 kHz in blocks of 64, 10.2%) and Second Wind (96 kHz in blocks of 32, 11.7%). Each failed again run alone in the check's build with nothing else running (load under 1.2): Brimful's own figures that time ran from 5.8% to 12.3% between rows of the same check, the worst block at 96 kHz in blocks of 16 44%. Earlier the same day, Hindsight alone in the release build passed at 5.6%. So the three dearest plugins now sit on the line on this machine, and its noise decides the day. Lamina was handed over as a draft for it, as the daily run's rule asks; the check was not weakened. Brought to the owner: the three made cheaper (the split at half the rate over 64 kHz, above, would reach two of them), or a decision on how the budget is measured on a shared machine.
- Seen on 9 December 2026, on the Linux machine the daily run uses, in the full checks for Brimful: Hindsight's `a_reset_fits_in_a_small_buffer` failed twice, at 104 and 124 microseconds against 85, on commits that had not touched it. Timed alone it failed in five of eight runs on this branch and three of six on main as it stood, at 90 to 118 microseconds, nothing else running; it passed earlier the same day and in CI. This is not the machine alone: under a profiler the kit's split is nine tenths of the reset, and two thirds of that is its ongoing reading (`transient_ongoing.rs`) filling about 400 kilobytes of rows with naught at 96 kHz, where the check's own rule is that what must be cleared is marked as empty, not emptied. Repaired the same day, at the owner's word: the ongoing reading now marks what comes out as not yet made, and empties the rows its frames read over the hop after a reset, a little a sample, before anything reads them; it carries on to the bit as one made new. Hindsight's reset, timed alone as the check times it, three runs: 36, 40 and 44 microseconds, from 90 to 124. What is left is the split's other rows and the fitted keys' rings, which are emptied at once and could be marked the same way if it is ever near the line again. In that repair's own full check Hindsight's `is_within_budget` failed once, 10.3% at 96 kHz in blocks of 32. Timed four times more with the reading as it was on main and as repaired, in turns: both read 5.4% to 11%, main's highest 10.4%, with no difference between them past the spread. Hindsight is near the line at 96 kHz on this machine, as Second Wind is, and the check was run again. Run again, every test passed but three timings: Brimful's budget at 15% (it has no split, and passed alone straight after), Quench's tail and Second Wind's budget. Second Wind failed alone as well; timed three times each way in turns, at 96 kHz in blocks of 4,096 it read 7.6% to 8.4% repaired and 8.1% to 8.3% as on main, and in blocks of 16 and 32 both went over 10% in some rounds. The cure named above for Second Wind, its split at half the rate over 64 kHz, would take both off the line; it is brought to the owner.
- Seen on 9 December 2026 on CI's Windows machine, on two pull requests that touched no plugin: Hindsight's budget at 44.1 kHz, the first rate timed, read 10.1% to 10.5% in blocks of 64 and 4,096, where 48 kHz read 6% to 7% in the same runs and 44.1 kHz in blocks of 16, timed first of all, 6%. What ran beside those first seconds was the check added the day before that plays every plugin at every rate a host may ask for: a quarter of a second at each, 3 to 6 seconds of work, most of it at 384 and 768 kHz. It now plays the same 8,192 samples at each rate, under a second. The budget's lock keeps only the allocation counts from running beside a pass, not the other checks that play; holding it for all of them was tried, and on the daily machine timings read no better for it, so it was left. If a timing is seen high again at the first rate only, that is the next thing to look at.
- Seen on 25 December 2026, on the owner's Windows machine: Kindling's `a_tail_costs_no_more_than_the_sound` failed in about one run in six, on main as well. An instrument was timed with no note played, so "the sound" was what it costs idle (0.06% of a core, where Kindling played is 0.97%), and its tail of 0.15% to 0.23% sat on the floor of the limit. Changed the same day, at the owner's word: an instrument is timed as it is played, and its tail may cost no more than that, nor more than six times what it costs idle. The second is there because eight times the tail, which is what denormals cost, would hide under the notes of Quench and Fall In. On all eight instruments eight times the tail is still over the limit. Kindling's suite then passed twelve runs of twelve.
- Seen on 27 December 2026 in CI: Kit Chain's `a_tail_costs_no_more_than_the_sound` failed at 0.22% of a core against 0.20%. An instrument was told by its taking notes, and Kit Chain, an effect, takes them since it can hold instruments: its limit had gone from three times the sound to one times. Alone on the owner's machine its tail reads 0.11% and the sound 0.12%, and with its suite beside it up to 0.19%. Changed the same day, at the owner's word: an instrument is what has no sound coming in. The nine instruments and every other effect are held as they were, Kit Chain as it was before it took notes, and an effect that takes notes and works harder in the silence is still caught (`kit/test/tests/teeth.rs`).
- Seen on 29 December 2026 in CI, twice in a row on a slow machine. Kit Chain's `no_note_is_left_hanging...` ran out of its 20 seconds, which was a wait by the clock for something that goes by the song: it is 60 now, and it says how far it got. Then Kit Room's ten shelves with one moving, the dearest a room can be, read 10.1 to 10.2% of a core at 96 kHz in blocks of 16, against 10%, each time it was measured. The same rows on the owner's machine read 6.5% there and 3.1 to 6.5% in all, and CI's were 1.5 to 1.7 times that in every row, so it was the whole machine and not one thing in the room. The change it was run for takes nothing more to play. The limit is left as it is. If it is seen again on a day when the machine is not slow, that room is what to make cheaper: it has the least to spare.
- Seen later the same day in CI, on a change to the kit's runner: Henry's `is_within_budget` read 10.5% to 10.8% of a core in one row, 96 kHz in blocks of 16, against 10%, each of the three times it was measured. As the runner is under every plugin it was measured on the owner's machine with the change and without, three times each in turn: 4.74% and 4.74%, and none of the four rows looked at further apart than 0.05. CI's rows were 1.4 to 2.3 times that and out of order, blocks of 16 at 96 kHz dearer than blocks of 32 by half where here they are level. So it was the machine, and the limit is left as it is.
- Seen a third time that day in CI, on a change to the page alone: Yoke EQ's `is_within_budget` at 96 kHz read 10.1% to 10.9% of a core in all four blocks, against 10%, and those of 16 and 32 each of the three times they were measured. Partway through the third time the blocks of 64 and 4,096 fell from 10.1% and 10.5% to 7.5%, with nothing between but time. On the owner's machine the four rows read 5.5% to 5.9%, three times over, with the page's tests running beside them. So it was the machine, and the limit is left as it is. That is three plugins in a day, always first at 96 kHz in blocks of 16: if it goes on, the check wants a way to tell a slow machine from a dear plugin.
- Seen again on 30 December 2026 in CI, twice running, on a change that touched nothing Yoke EQ uses: 10.8% of a core at 96 kHz in blocks of 16, and then 12.0%, 11.6% and 11.4% in blocks of 16, 32 and 64. On the owner's machine it read 5.7%, 5.6% and 5.4% with that change and without. The machine was slow, and the plugin had been on the line on such days twice in two days, so it was made cheaper. A fifth of its time went on what the oversampler is told every sample to choose a rate by: twelve lengths worked by the system's library, which only matter one sample in sixteen, when the rate is thought about. What is told is kept squared now and added, and the roots are taken when they are wanted: the same rates, and the same sound to the last bit. The coils themselves are one long sum, each step waiting on the last, so its divisions are what it takes: there were eight each of the two times round a sample on steel and there are three, and how full the core is is worked in doubles throughout. That moves the sound by 135 to 158 dB under itself, for the finer. Yoke EQ at 96 kHz now reads 3.7%, 3.5% and 3.4% there, a third less. In blocks of 16 at 96 kHz, before and after: Small Hours 5.4% and 3.9%, Henry 4.8% and 3.3%, Ballast 3.1% and 2.4%, Bifilar 2.3% and 2.0%, Wound Bells 3.5% and 3.2%. Those with a transformer and no coil cost what they did.
- Seen on 7 December 2026, on the Linux machine the daily run uses, with other builds running beside it: Aftersound's `a_reset_fits_in_a_small_buffer` took 112 microseconds where a buffer of 16 lasts 333 at the rate it is held to. It passed when run again. A reset timed while the machine is busy is not a measure of the reset.
- Seen on 19 and 20 December 2026: Brimful's `is_within_budget` failed on four full checks on the Linux machine for changes that did not touch it (means of 10.0% to 11.8% in single rows, where it sits at 6% to 8%), and once in CI on Windows (44.1 kHz in blocks of 64, 11.45%, the other eleven rows 6.3% to 7.9%). The owner's word was to raise Brimful's limit: its suite now holds it to 15% on average, and to the same half a block for the slowest (`docs/decisions/0013`). No other plugin's limit moved.
