# The limiter

A plan, and how far it has got. Brimful is the limiter it led to, and Kit Limiter, Kit Ceiling and Kit Dither are its parts on their own (25 December 2026): three ridden bands (`kit_dsp::BandRide`), a ceiling held four ways (`kit_dsp::Held`) and dither (`kit_dsp::Dither`).

The owner asked on 7 December 2026 for the kit's next piece to be limiting: true peak limiting, a clipping and saturation stage (ideally by band), multiband working, mid and side, and a transient split, built as the equaliser was but to a higher standard, the standard of the flagships and of the research, by the numbers and by the ear. This is what the leaders do, where the plan aims above them, the stages it is built in, how each is proved, and what is not known.

## Who leads

| Who | What it does |
|---|---|
| FabFilter Pro-L 2 | The default of the field. A fast stage for transients, set by its lookahead, and a slower one for the level, each linked across the sides by its own knob. Up to 32 times oversampling, true peak limiting in two passes, level-matched and difference listening, loudness meters |
| iZotope Ozone 12 | IRC 5 limits in four bands with different timing in each, to pump less. Strikes can be emphasised before limiting, and strikes and the rest are linked across the sides apart |
| DMG Limitless | Up to six linear phase bands, a transient limiter and a dynamics limiter in each, and a solver that looks for the gentlest gain that still holds the peak. One control for how far the bands may go their own way. A clipper before it at 64 times oversampling |
| Newfangled Elevate | 26 bands spaced as the ear's are, each adapting its own timing, and a clipper that works in the spectrum |
| Tone Projects Uni-L | New in 2026. One gain on the whole sound, steered by what three bands read, so the tone cannot shift. Slow limiter, fast limiter and clipper share the work, and a strike can be sent to the clipper |
| Weiss DS1-MK3 | The classic of release: fast after a lone peak, slow following the average, with a hold before it lets go |
| Soundtheory Kraftur | Not a limiter: a clipper and saturator in three bands, and what does most of the levelling on the owner's own masters. Each band is bent on its own so one band's bending does not stir another, by curves that are not memoryless; a soft clip under a ceiling comes last. No delay. Read from its manual and measured on the owner's mix, below |
| TDR Limiter 6 GE | The limiter on the owner's own masters. Modules in any order: a compressor, a high frequency limiter, a clipper, a peak limiter and an output stage. Its peak limiter looks ahead and is a brick wall; in its multiband mode three bands are limited and then balanced across each other so the wall still holds, which its manual says is more than a crossover and three limiters. Read from its manual and measured on the owner's mix, below |

They share two things. Every one splits the work in two, the strikes from the rest, with separate timing and separate linking for each. And every one splits what steers the gain, not the sound: no limiter here cuts the sound into strikes and notes and limits them apart.

## Where the plan aims above them

**A ceiling that holds, and is shown to.** The standard true peak meter (ITU-R BS.1770, four times oversampled) can read as much as 0.47 dB under the real peak for a tone near 20 kHz at 48 kHz. Eight times leaves 0.12 dB, sixteen 0.03, thirty-two 0.007. Two meters that both meet the standard may disagree by 0.6 dB. No independent measurement was found of any leader holding its ceiling; each has its maker's word. The owner's own experience is that nearly every true peak limiter he uses lets through 0.1 to 0.2 dB, and he sets his ceilings low to allow for it. So this limiter's ceiling is proved in the tests against a meter far finer than the standard one, on the sounds built to defeat limiters, and a last clamp that should never act is counted: once is a failure.

**Transients read and split better** (`docs/transients.md`), which is Stage 0 below and the reason it comes first. Every leader steers by where the strikes are. The two products that truly split a sound take 75 ms and more to do it, too long for a limiter, so limiters make do with a reading. A split that reconstructs exactly at a quarter of that delay would be a tier the others are not on.

**Everything measured, and the measurements kept.** Loudness for the same damage, distortion in the bass, what the gain's movement adds round a steady tone, how much of a drum's strike survives: each against the leaders' own numbers, taken here, since they publish none.

## The stages

Each is useful when it lands, and none starts until the one before is proved. A face is drawn on the design canvas before any is built.

**The first real target, 8 December.** The owner's own mix, among his hottest: every buss, the dry mix, and three prints of the master chain, one up to the limiter with nothing levelled ("unlimited"), one with a multiband clipper added, and the finished master. None is kept here. Measured on its loudest minute, the middle of the two sides:

- **The job.** From the unlimited print to the master, peak over mean falls from 14.5 dB to 8.0 at the same loudness (+0.2 dB) and nearly the same balance (each band within 1 dB). One fixed filter accounts for all but 3% of the master's power. Inside any one band peak over mean falls only 1 to 3 dB. That is what this limiter is to match on the same input, and then beat.
- **Where the peaks are.** At the input's 2000 highest samples, 91% of the sample comes from under 200 Hz, 64% of it from 60 to 120 Hz, and 97% from the drums and bass together. The owner's word, that half of mastering a mix like this is the drums and half or more the bass, is what the figures say.
- **What the strikes are worth.** Taken out whole, the kit's strikes lower that input's peak by 1.3 dB. The chain it is to match takes 6.5. Clipping the strikes alone (Stage 2) is not the lever on a mix like this; the low end is, and the stages below are to be read with that in mind.
- **What a key can be.** The drums and the bass run through one group together before the mix, and the group answers to the two summed, so the busses as they leave the drums and the bass do not add up to the mix and cannot be taken from it as they are. They can be found in it. The kit's split now fits each raw bus to the mix, both at once, with no word of which is which (`docs/transients.md`, "A key fitted to the mix"): on this print the drums are found to within 6.8 dB of themselves and the bass to 11.1, which is as well as the truth is known, and on the same busses through a chain of the tests' own, to 14.9 and 15.5. The owner listened: the drums very close, the bass clear, some of the snare's ring and the cymbals left behind. So a key for this limiter is each raw bus, sent to a side input and found.
- **What the found keys are worth to a clipper.** A first look, on the same minute. To bring peak over mean from 14.4 dB to 8.0: the whole mix clipped once; or first only the drums and bass as found, or only their low end, or only the mix's own low end under 250 Hz, clipped at a peak of 0.5 or 0.35 (the mix peaks at 1.82), and then the whole the rest of the way. By the plain count the first step always adds: what is new goes from 24 dB under the sound to 12 to 17 under. By what is carried ("The owner's ear", below), which is what he heard wrong in a plain clip, it helps:

  | The first step | Carried, at 0.5 | at 0.35 |
  |---|---|---|
  | None: the whole mix clipped once | 18.3 dB | |
  | The drums and bass as found | 15.9 | 10.0 |
  | Their low end | 15.9 | 10.2 |
  | The bass as found, its low end | 17.3 | 11.9 |
  | The mix's own low end | 13.8 | 7.5 |
  | For scale, the owner's chain to Kraftur | 5.2 | |

  So the lever is the low end kept to itself, which is what his chain's crossover at 250 Hz does, and on this mix a plain split of the low end does it better than the keys: the keys as found leave a fifth of the mix's highest samples in what is neither (the keys are 80% of the sample there, 88% by the estimate of the truth), and what is neither has peaks of its own, 1.25 where the mix peaks at 1.82.

  Telling the kick from the bass inside that low end, which the keys can and a split by pitch cannot, was tried the plain way and bought nothing: each one's low end clipped alone, then the whole, carries 16.8 and 11.1 dB at the two depths where the mix's low end clipped as one carries 13.8 and 7.5. Two things did help. A higher crossover: under 400 Hz, 13.3 and 6.7; under 150, 15.0 and 11.3. And a bend in place of the clip: the mix's low end through a smooth curve to the same two depths carries 12.6 and 10.3 with 4 dB less that is new than the clip (19.9 and 16.6 dB under the sound against 15.6 and 12.2), and at the gentler depth is the only two-step way here that is under the threshold by the old figure too (2.1 dB under). His chain is a bend, in bands, with a crossover at 250.

**What Kraftur does, as far as it can be read and measured.** It is on the owner's masters ahead of the limiter and does most of the work there, so it is studied as a reference in its own right, and some of what makes it work is meant to end up in this limiter.

From its manual (1.2) and its changelog, in this project's words:

- Three bands, low, mid and high, each bent on its own, because bending the whole at once makes the bass stir everything above it. The bent single band, the bent bands and the dry sound are blended by one three-way control.
- One Drive into the bending; Offset and Knee shape the curve, the first over a broad stretch of it and the second near the top; a Shift for each band moves that band into the bend while holding its loudness.
- The curves drawn are only near what it does: the manual says the bending is not a function without memory. The changelog speaks of its "ODE solver", reworked in 1.0.3 to be rid of spurious low content, so the bend is worked out as a thing that moves in time and not looked up sample by sample.
- It works inside at 392 to 768 kHz and adds no delay. A second edition, Focus, adds 40 to 50 ms to line its output up in phase with the dry sound, for blending in parallel: so the plain one's output is not in phase with what went in.
- Last comes a soft clip under a ceiling, not shaped by Offset or Knee, with a gain before it that acts as a second drive.
- It meters its work as how much peak over mean it took off, and shows each band's peaks as a count by level. The manual notes that the short high peaks ahead of a hit may be the sound's own or the overshoot of its own filters, and can mostly be bent with no harm.

As it is set on the owner's mix: 15% dry, none of the single band, 85% of the three bands; Drive 0.8 dB; Offset 50%, Knee 40%; the low band shifted up 4.1 dB, the mid down 0.5, the high up 2.2; the bands meeting at 250 Hz and 3500 Hz; the last clip on, its ceiling at 0.0 dB and its gain at 0.0. So the low band is the one driven hardest.

Measured on the owner's mix, from the unlimited print to the print with Kraftur added, the loudest minute, the middle of the two sides:

- **Peak over mean 14.5 dB to 8.0, level +0.2 dB.** The print's highest sample is -1.10 dBFS, with 51,000 samples of the song within 0.05 dB of it, and so is the master's. Kraftur's own ceiling is at 0.0, so that -1.1 is not its doing: either a trim of 1.1 dB follows it, or the limiter's output stage, whose ceiling is -1.1 dB true peak, was still on in that print. Which is not known, and until it is, what is put down to Kraftur here may hold some of the limiter's output stage.
- **It does turn the phase**, by 90 to 130 degrees under 100 Hz and otherwise all the way round the clock, with levels within 1 dB. **The turning is not where the peaks go**: the input with only those turns put on it has the same peak over mean as before (14.6 dB).
- **Most of the work is in the low band.** By its own three bands, peak over mean falls 14.8 dB to 9.5 under 250 Hz, 19.7 to 16.4 between 250 and 3500, and 27.6 to 24.8 above, with the levels of the three within 1 dB of where they were. (An earlier reading here, by bands that were not Kraftur's, said each band gave up little and the last clip did the rest. That was wrong.)
- **No bend without memory accounts for a band.** Fitted band by band it leaves as much unexplained as no bend at all, as the manual says it would.
- **It changes far more than the peaks need.** Plain hard clipping of the same input to the same 8.0 dB touches 1.6% of the samples, costs 0.2 dB of level, and what it adds is 23 dB under the sound. What Kraftur's print holds that one fixed filter on the input does not account for is 15.5 dB under, and more than the plain clip's in every band. So most of what it does to this mix is not taking peaks off.
- **It works on everything, all the time.** Of what plain clipping adds, 81% is in the loudest twentieth of the time, where it is 17 dB under the sound, and 29.5 under elsewhere. What Kraftur's print holds beyond a fixed filter is 15 dB under the sound in the loudest twentieth and 15.4 under everywhere else: only 19% of it is at the loudest moments. That is the broad stretch of the curve the manual's Offset speaks of, and what the owner calls its levelling: a bend that is always working, not a clip that waits for a peak. Whether the ear takes it as fuller or as distorted is not a thing these figures can say.
- **Turning the phase alone does not buy the peaks back.** Fifty-five filters that only turn the phase, one and two turns from 30 to 700 Hz, were tried on the same input: the best took 0.9 dB off its peak over mean on that minute and nothing on two other stretches of the song (+0.0 and +0.1), and the worst added 1.5. Not a lever as a fixed thing.

**The limiter after it, as it is set on the owner's mix.** Only the peak limiter and the output stage are on. Peak limiter: Drive 0.0, Threshold -1.0 dB, Focus +1.2 dB, the older model (Mk I), multiband on, brick wall on, Recovery 1.5 ms, Ahead at its shortest (1x), 30% dry. Output: Drive 0.0, the ceiling by true peak at -1.1 dB. Quality at its highest ("Insane"). From its manual, in this project's words:

- Focus weighs what the limiter answers to: up, the transients of the mids first; down, those of the lows and highs.
- Recovery is not a plain release time and only partly sets how the gain comes back; short is denser and distorts more.
- Ahead is the lookahead, and a trade: short distorts the low registers sooner and sounds more open; long keeps the lows clean and can hurt percussive sounds. The owner has it at its shortest.
- The newer model picks its own release and offers a scale for it.
- The output stage is a protection limiter for the odd overshoot, by sample or by true peak, and its manual warns that leaning on it costs fidelity.
- It can play the difference it makes alone, and match loudness on bypass once its output is padded down.

So on this mix the limiter is asked for very little: a threshold a tenth of a decibel over the ceiling, on a signal already flat at that ceiling. Between the print before it and the master it moves about 2% of the power in every band and leaves peak, level and each band's level where they were, as measured above.

**Kraftur itself, measured**, 31 December 2026: version 1.2.6, in a host of ours, where all before was read off a print.

- **It turns the phase by itself.** A click so quiet that nothing bends comes out level from 60 Hz to 15 kHz within 0.2 dB, with no delay and its phase turned right round and more. Focus is 47 ms late and has it back within 4 degrees. So the turning on the owner's print was Kraftur's.
- **The bend begins low.** A tone at 1 kHz with Offset and Knee at nought has harmonics 70 dB under it at -20 dB and 29 at full scale; with Offset at 50% and Knee at 40, near where the owner has them, 45 and 24. That is the bend that works all the time.
- **What the bands are for.** A loud 60 Hz under a quiet 1.5 kHz, 3 dB of Drive: bent as one, what the bass stirs up round the high tone is 4 dB under it; in three bands, 60.
- **The bend is clean and the clip after it is not.** A tone at 9.1 kHz driven 6 dB: what is no harmonic of it is 56 dB down with the clip off. With it on, 29 dB down under 18 kHz. Kit Limiter's is 92 down and Kit Ceiling's 38, both of them late, where Kraftur is not.
- **It costs** 7 to 10% of a core at 48 kHz; Kit Limiter 5, Brimful 27 at its best.

One made-up mix of ten seconds (drums, bass, chords and a lead, no recording), brought by each to a peak over mean of 8 dB from 16, both sides together, by the measure below. Lower is better in every column:

| | Over the threshold | Time disturbed | New | Carried | How loud the damage is, in thousandths |
|---|---|---|---|---|---|
| Plain hard clip | -5.1 dB | 26% | -25.4 dB | 13.9 dB | 1.6 |
| Kraftur, as it opens | -4.0 | 46% | -23.6 | 13.1 | 2.4 |
| Kraftur, as on the owner's mix | -3.0 | 49% | -20.1 | 9.8 | 2.8 |
| Kit Limiter 0.4.3, as it opens | -6.5 | 18% | -17.4 | 7.4 | 1.6 |
| bx_limiter True Peak, as it opens | -7.6 | 21% | -18.9 | 11.6 | 1.4 |
| Brimful 0.5.4, as it opens | -8.4 | 16% | -16.0 | 5.6 | 0.9 |

Kraftur is meant to be heard and a limiter is not, so this says how clean each is and not which is better on a master. It is one mix that no one played, by our own measure, and nobody listened.

What this means for the plan. Reaching the same peak over mean is not the hard part: a plain clip does it and changes half a percent of the power. Which change can be heard is the whole question, and a count of power cannot answer it. Before Stage 1 is judged against this reference there has to be a measure of how audible a change is, band by band, against what the sound itself masks; the kit has none yet. And the limiter after it, set as the owner sets it, moves the print by about 2% of its power in every band while leaving peak, level and each band's level where they were.

**A measure of what is heard** (`kit_test::heard`), built 8 December because the plan could not go on without one.

Two measures lead. PEAQ (ITU-R BS.1387) is the standard: an ear model whose outputs, the noise to mask ratio among them, are mapped to a grade by a net trained on listening tests; it was made for the small damage codecs do near the threshold, and a 2016 study of clipping found its grades went with listeners'. Rnonlin (Tan, Moore, Zacharov and Mattila, 2004) was made for nonlinear distortion: how well the sounds before and after go together in each of the ear's bands; a later study of loudspeakers found it went poorly with listeners until it was normalised another way. Neither is built here yet. What is built is the plain core both rest on: what is new in each of the ear's bands, each fiftieth of a second, over a threshold made from the sound itself. Level, delay and any fixed tone are taken out first by fitting the best fixed filter, so that only what no filter accounts for is counted. Its numbers are round ones from memory. It orders changes; it does not grade them.

On the owner's mix, the loudest minute, the middle of the two sides, every version brought to the same 8.0 dB of peak over mean from the unlimited print. Each: new over the threshold (dB, nought is at the threshold), the share of the time some band is over it, and the plain count of what is new (dB of the sound):

| | Over the threshold | Time disturbed | New |
|---|---|---|---|
| Plain hard clip | -3.0 dB | 26% | -24.0 dB |
| Soft clip (tanh) | +0.5 dB | 80% | -18.7 dB |
| Three bands at 250 and 3500 Hz, each hard clipped alike, then a last clip | +12.1 dB | 100% | -7.9 dB |
| The owner's chain to Kraftur | +1.2 dB | 89% | -15.7 dB |
| The owner's master | +1.4 dB | 90% | -16.2 dB |

Read plainly: by this measure the plain hard clip is the least heard way to that peak over mean on this mix, and the saturator the owner chose by ear is level with a soft clip. That is either a thing the measure has wrong or a thing worth knowing, and the measure cannot say which. What it counts against Kraftur is change that is there all the time; the owner hears that chain as the better master, and a bend that is always working may be heard as fullness and not as damage. A measure with no ear for that will mark it down. So the next step is not more figures: it is the owner's ear on the same minute, hard clipped and through his chain, at the same loudness and the same peak. The two files are made for him. The naive three bands show the other thing worth knowing: clipping bands apart and summing them puts the peaks back, so most of the clipping is done twice.

**The owner's ear, 8 December, and what the measure had wrong.** He listened to the two files. The plain hard clip is much the harsher, and its distortion carries across bands: the bass pushing distorts the voice, far more than in his chain. So the measure had it the wrong way round, and the three figures above are not to be leaned on to choose between a clip and his chain.

What they miss was looked for in what he said. Forgiving a slow riding of each band's level, as an ear does, changes nothing: his chain's change is still 11 dB more than the clip's. What separates the two is when and where the change comes. In the plain clip what is new above 250 Hz comes when the low end peaks: 26 dB more of the band from 250 Hz to 1 kHz is new in the tenth of the time the low end is loudest than in the rest, 17 dB more from 1 to 4 kHz, 9 dB more above. In his chain: 5, 2 and 1. His chain's change is there all the time, and what is there all the time is not heard as the bass doing something to the voice.

So the measure has a fourth figure, `carried_db`: how much more of the bands that stand by is new when the sound is loud than when it is quiet. The loud times are the tenth of the time with most power and the quiet the half with least; the bands that stand by are the ones that hold least of the sound when it is loud, a fifth of it between them; each counts for as much as it holds when the sound is quiet, since that is what is there to be spoiled, and what is new 30 dB under a band is not counted. A struck low drum clipped with a voice riding on it reads 10 dB; the drum clipped alone and the voice laid back over it, 0.3.

| | Carried |
|---|---|
| Plain hard clip | 18.2 dB |
| Soft clip (tanh) | 10.7 dB |
| Three bands, each hard clipped alike, then a last clip | 2.3 dB |
| The owner's chain to Kraftur | 5.2 dB |
| The owner's master | 5.3 dB |

It puts the two he heard the way he heard them. It is one verdict on one pair, on one song: it is fitted to nothing, and the naive three bands, which nobody has heard, read better than his chain by it and far worse by the count of what is new. Neither figure is enough alone. A limiter here is to be read by both, and by ear.

**The owner's ear on a limiter, 9 December.** With the measure mended, ways to the same 8.0 dB of peak over mean on the same minute were tried, each set beside his chain, and seven files of them made for him at the same loudness: the print with nothing levelled, his chain to Kraftur, a plain hard clip, a plain limiter alone, and three of a shape the figures picked out.

Bends in Kraftur's three bands first, at his settings (his borders, his shifts, 15% dry, a last soft clip): a hard clip, a soft one, curves softer still, and a bend with memory worked out as a diode and a capacitor would. None beat his chain by every figure; the softer the curve, the less was carried and the more was new. Then, in place of a bend, a gain in each band that follows that band's level, rising in a fraction of a millisecond and falling over 120 ms, bringing it three quarters of the way back to a mark, with the shifts setting each band's mark; and in place of the last soft clip, a limiter that looks 3 ms ahead and holds its ceiling by the sample. Each figure as before:

| | Over the threshold | Time disturbed | New | Carried |
|---|---|---|---|---|
| His chain to Kraftur | +1.2 dB | 89% | -15.7 dB | 5.2 dB |
| A plain hard clip | -3.0 | 26% | -24.0 | 18.2 |
| A plain limiter alone, 3 ms ahead | -9.2 | 18% | -19.7 | 11.1 |
| Bands ridden gently (rising in 1 ms), then the limiter | -6.3 | 38% | -16.1 | 4.3 |
| Bands ridden (rising in 0.3 ms), then the limiter | -5.6 | 43% | -15.8 | 3.6 |
| The same with no dry share | -3.5 | 61% | -14.0 | 1.8 |

So riding the bands into a limiter reads better than his chain on every figure, and the harder the bands work the less is carried and the more is new. The figures had his chain and the clip the wrong way round once, so he listened. All three ridden versions sound technically superior to his chain. The gentlest is the nearest to his master's timbre; the other two let more of the top come forward, a shift of timbre but not for the worse, and which is better there is a matter of taste.

The shift is measured. Each band's level against the whole, from the print with nothing levelled: his master has the low band 0.1 dB down, the middle 0.5 up and the top 0.8 up; the gentlest ride 0.3 down, 1.5 and 1.9 up; the hardest 0.6 down, 2.3 and 3.1 up. The low band is driven hardest, so it is ridden down most, and the rest stands up. A slow gain in each band that gives it back its level over three seconds holds the balance to 0.1 dB at every strength, and gives up most of what the riding bought: carried rises to 5.8 to 6.8 dB, the drive to the same peak over mean falls from 3.6 to 5.1 dB to 1.6, and the ceiling does most of the work. So much of what the riding does on this mix is to lean the low end down; a lean is a choice, and how much of it is wanted is the owner's to hear. He chose to keep both: Hold is a setting of the plugin (`RideShape::hold`), from the lean he heard at nought to the balance held at all of it. The kit's bands held all the way on the same minute read -7.9 dB, 27%, -16.5 dB and 5.7 dB carried, where the sketch of them read -8.0, 26%, -16.6 and 5.8.

**What is built from it.** Both halves, in the kit, each with its tests:

- `kit_dsp::BandRide`: the three bands, cut with the gentle shape he heard and with no turn of phase, summing to the sound to the sample, each with its own follower and gain. 20 ms late. 1.1% of a core at 48 kHz.
- `kit_dsp::Ceiling`: the limiter that looks ahead, as below, by the sample or by true peak. 3 ms ahead at 48 kHz it is 3 ms late by the sample and 7.7 ms by true peak. 0.1% of a core by the sample, about 2% by true peak at 48 and 96 kHz.

The two in a row on the same minute, as a plugin would run them, come out within 56 to 67 dB of the sketch he heard, with the same four figures to the tenth. With true peak on: -5.5 dB, 44%, -15.7 dB, 3.6 dB carried, against -5.6, 43%, -15.8 and 3.6 by the sample.

**Stage 0. Transients** (`docs/transients.md`). The reading is built: twenty bands, no delay. Stage 1 needs only that. The split is built too, 1 to 5 ms late and summing exactly, which is what Stage 2's clipping of the strikes alone needs. It takes the notes already sounding out of the sound before it splits, by foretelling them from what they were, and on notes that hold still it now leaves less of them with a strike than the best published split does with the whole file in hand. Where the notes move it is no better than a share of each band.

A limiter is fed mixes that are already loud, flat and crowded, so the split is now measured on recordings, as they are and pushed into a limiter first (`docs/transients.md`, "What it does to played sound, and to a pushed mix"). What that showed bears on every stage below: under a dense bed the split takes 3 dB of a drum hit's first 10 ms, as the published reference does; and in a pushed mix the foretelling brings the bed along with a hit, which is the next thing to mend. Stage 2 is not to lean on the strikes being clean until those figures move. The split also takes a key now: with the drums at the limiter's side input, as a thing that is within the mix, 11 dB of a hit is taken and none of the rest, however dense or pushed. That is for whoever has the drums to hand; the limiter with no key is what most will use, and is what the figures above are.

**Stage 1. Bands ridden into a ceiling.** Reordered by the owner's ear (above): on the mixes this is for, the low end is the lever, so the slow stage that follows the level works band by band from the start, and the fast stage is the ceiling. Both are built in the kit. What is left is the plugin: its face drawn on the design canvas first; then gain reduction over time, by band and of the ceiling, loudness (momentary, short, whole), true peak and loudness range on the page; listening at matched level and to the difference alone; dither. Tests 1 to 5 and 16 to 18 hold the ceiling now; 17 and 18 come with the plugin, Brimful, whose face the owner chose on the design canvas on 9 December (`design/canvas/brimful`). Brimful 0.1.0 has the gain over time by band and of the ceiling, listening at matched level (Match) and to the difference alone (Hear, Taken), and is held to tests 17 and 18 by the kit's suite. Brimful 0.1.3 has the rest, as the owner chose it on the canvas on 9 December: loudness now, over three seconds and integrated, its range and the true peak, in a lane under the ceiling against a target, counted from when play starts; and dither to 24, 22, 20, 18 or 16 bits with a shape worked out for the session's rate (`kit_dsp::Dither`), with the ceiling held lower by the dither's headroom so it holds with the dither in. The owner has used Brimful on a project of his own, in a host, and was very happy with the results. This stage is done. At his word on 10 December, Brimful 0.1.4 opens with nothing pushed and the ceiling at full scale, the loud mix's pushes moved to its first preset, and has the kit's Mix, plain or by band, before the ceiling and the dither.

**What is left to win on the owner's mix, measured 9 December.** With Brimful built, each later stage was tried first on the same minute, the same way: Brimful's chain in the kit, or a sketch of it that reads the same four figures to the tenth, brought to 8.0 dB of peak over mean and scored by `kit_test::heard`. Brimful as it ships reads -5.4 over the threshold, 44% of the time disturbed, -15.7 dB new and 3.5 carried. Every way tried moves along one line: less carried for more of the other three, as riding harder does. Measured by how far off that line each lies:

| Tried | Over | Time | New | Carried | Against the line |
|---|---|---|---|---|---|
| Brimful as it ships | -5.4 | 44% | -15.7 | 3.5 | on it |
| Ride 60% / 90% | -6.8 / -3.9 | 33% / 58% | -16.9 / -14.5 | 5.0 / 2.1 | the line itself |
| Ahead 6 ms / 10 ms | -4.4 / -2.2 | 48% / 70% | -14.8 / -13.7 | 2.0 / 0.9 | a little past it: 6 ms beats Ride 90% on all four |
| The ridden low band bent, tanh to the ceiling / to 0.8 of it | -3.2 / -2.0 | 69% / 80% | -14.8 / -14.3 | 2.6 / 2.2 | behind it: Ahead 6 ms beats both on all four |
| The low band bent above half its knee, to 0.6 | -1.5 | 81% | -14.2 | 3.1 | behind it |
| The whole bent above half its knee, at the ceiling | -2.3 | 58% | -16.8 | 5.4 | behind it on all but new |
| A fourth band under 100 Hz, pushed as the low | -7.9 | 27% | -17.4 | 7.6 | behind it |
| Six bands (60, 120, 250, 1000, 3500 Hz) | -9.4 | 19% | -19.4 | 10.4 | behind it |
| A fourth band in the middle or the top | as Brimful | | | | nothing there is ever over its mark |
| Brimful sketched with its ceiling held by the sample, as the two below are | -5.6 | 43% | -15.8 | 3.6 | on it |
| The ceiling's gain coming back in 2 ms (see the correction below) | -5.7 | 43% | -15.7 | 3.3 | past it |
| The same in 5 ms | -5.3 | 43% | -15.4 | 2.7 | past it |

So on a mix like his, Stage 2 as a bend is not the lever: a bend before the ceiling, on the low band or the whole, does what a longer lookahead does, worse. More bands than three are worse too, and a band in the middle or the top has nothing to do. Stage 3 has little to work on: in his print, under 120 Hz the side is 23 dB under the middle, and at the 2000 highest samples of left or right the side is 5% of the sample. The one thing that moves the line is a release of the ceiling's own ("Release", below). Two settings of it are past the line, the first within a tenth of its own sketch of Brimful on every figure but carried, which is 0.3 dB less. These are small, and whether they are heard is the owner's to say: three files of the minute, as Brimful ships and with the two releases, all at the same peak and loudness, were made for him. The releases were sketched with a ceiling held by the sample; the kit's holds by true peak, which the sketch matches on these figures to two tenths.

**A correction, 10 December.** Those two rows were written up as two speeds, fast after a short dip and slowing to 60 ms once the gain had been held down. They were not. The sketch started its count of time held down afresh whenever the gain caught up with what was wanted, which in music is every few samples, so the slow speed took no part: measured, it was used for none of the samples on which the gain was rising, and the same sketch with both speeds at 2 ms gives the same file. What was measured, and what the owner was sent as "two-speed", is one speed: 2 ms and 5 ms. The figures stand; the name did not.

**The release built, and all of it on other mixes, 10 December.** The release is now in the kit's ceiling (`Ceiling::set_release`), unset in every plugin then: a gain that comes back fast, riding a slow one that sinks only under a stretch that lasts, so one speed and two are the same code. It never stands over the gain without it, so the ceiling holds by true peak as before, and the tests say so. Measured through the kit's own true peak ceiling after Brimful's bands, on the owner's minute at 8.0 dB:

| The kit's ceiling | Over | Time | New | Carried |
|---|---|---|---|---|
| No release (as Brimful ships) | -5.5 | 44% | -15.7 | 3.5 |
| One speed, 5 ms | -5.2 | 44% | -15.4 | 2.6 |
| One speed, 10 ms | -4.4 | 48% | -14.9 | 2.0 |
| 2 ms riding 60 ms, sinking over 60 ms | -5.0 | 45% | -15.4 | 2.6 |
| 5 ms riding 30 ms, sinking over 30 ms | -4.4 | 48% | -15.0 | 1.9 |
| 2 ms riding 60 ms, sinking over 15 ms | -4.0 | 51% | -14.9 | 1.7 |
| 5 ms riding 60 ms, sinking over 30 ms | -3.9 | 52% | -14.8 | 1.6 |

One speed at 10 ms reads as Ahead at 6 ms does, to a tenth, and adds no delay. One speed at 5 ms takes 0.9 dB off what is carried for 0.3 dB more new and no more time disturbed, where riding harder pays 0.9 over and a tenth more of the time for the same. Two speeds lie along the same curve as one, further along it: by these four figures nothing separates them. What two speeds are for, a loud stretch not pumped by its own bass, is not something these figures weigh, so which it is to be is for the ear.

Then everything above was run again on six mixes that are not his: the loudest half minute (less where the piece is shorter) of a rock, a disco, a reggae, a speed metal, a funk jazz and a country mix from MDB Drums, kept privately and never committed. Each was brought 6.5 dB down in peak over mean, which is heavy, and scored against its own line of Ride at 60%, as shipped, and 90%. A seventh, a gospel mix, could not be brought that far by any setting and is left out; on the rock mix Ahead at 6 ms could not be either.

| Tried | Against each mix's own line |
|---|---|
| One speed, 5 ms | past it on five: 0.5 to 2.8 dB less carried than as shipped for 0.4 to 0.6 dB more over, and the time disturbed within 5 points. On the rock mix, 12 seconds and the densest, 0.7 less carried for 1.3 more over, which is no better than its line |
| One speed, 10 ms | past it on the same five; level with Ahead at 6 ms or better on the four where the two came out comparable |
| 5 ms riding 60 ms, sinking over 30 ms | along the same curve as one speed and further; on the two densest mixes it wants 4 to 17 dB more drive for the same peak over mean |
| Ahead 6 ms | past it on three and on it on the country mix; on the two densest it wants 7 dB more drive or cannot get there |
| The ridden low band bent | on it or behind it on all six, never past |
| A fourth band under 100 Hz, and six bands | on it or a little behind on all six: not the loss they are on his minute, and no gain |
| The whole bent at the ceiling | behind it on all but new, on all six |

So what his minute said holds elsewhere, and the release more strongly than on his: a bend before the ceiling and more bands buy nothing, and a short release of the ceiling's own is the one lever found, worth more on five of these mixes than on his. Not done: any of it by ear. These are a measure's figures on seven mixes, and the measure has only been checked against his ears on his minute.

**Stage 2. The clipper.** Before the limiter, so it has less to do: a few decibels off a strike is distortion the strike itself hides, where a limiter would move the gain for milliseconds after. Hard to soft as one shape. Oversampled, with the antiderivative method on top (Parker, Zavalishin and Le Bivic, 2016; Bilbao and others, 2017), which buys at four times the rate what plain oversampling needs far more for. It can be told to clip only what Stage 0 calls a strike. Tests 9 and 10.

**Stage 3. Sides, middle, and the low end.** The links for the fast and the slow stage, detection weighted by middle and side, and the low end held together across the sides below a pitch, using the kit's guard. Tests 13 and 14.

**Stage 4. More of the bands.** Three bands ridden into a last limiter on the whole are built (Stage 1). Left from the first plan: steering by band with one gain on the whole (as Uni-L), which cannot shift the tone; more bands than three; one control for how far the bands may part, and a cap on it. Tests 11 and 12.

**Stage 5. The gentlest gain, and what a codec does.** For rendering: the gain worked out over the whole lookahead as a problem with one best answer (Defraene and others, 2012), so the damage is as little as a model of masking can make it. And a preview of what encoding does to the peak, worked out off the audio thread, since a master at -1 dB true peak can come out of a codec over full scale.

Sketched on 10 December, outside the kit, to see what is there before anything is built. After Brimful's ridden bands, the ceiling held not by a gain but by the least change that holds it: frame by frame of 1024 samples, the output nearest the input with no sample over, each part of the spectrum weighed by one over the frame's own smoothed spectrum, so the change goes where the sound is loud enough to hide it; frames laid together under a window that sums to one, so the whole holds as each frame does. Weighed all alike it is a hard clip. On the owner's minute at 8.0 dB of peak over mean:

| The ceiling | Over | Time | New | Carried |
|---|---|---|---|---|
| The kit's shape, by the sample (the sketch's own Brimful) | -5.6 | 43% | -15.8 | 3.6 |
| A hard clip | -2.3 | 42% | -17.6 | 5.7 |
| The least change, weighed by what hides it, 150 turns a frame | -6.9 | 43% | -14.7 | 3.8 |
| The same, 400 turns | -7.2 | 44% | -13.8 | 3.0 |
| Frames of 512 / 2048 | -6.4 / -6.7 | 44% / 48% | -15.3 / -13.6 | 4.9 / 3.1 |
| The weights held within 25 dB / 60 dB of each other, not 40 | -5.9 / -6.3 | 47% / 35% | -14.5 / -17.0 | 3.1 / 5.7 |

It is the first thing tried that is less over the mask and carries less at once: 1.6 dB less over and 0.6 less carried than its own Brimful for as much of the time, paid for with 2 dB more new sound in all, put where the measure says it is hidden. On three of the other mixes, at 150 turns against the same sketch of Brimful, it is not that clear:

| Mix | Brimful's shape | The least change |
|---|---|---|
| Funk jazz | -6.2, 33%, -16.4, 6.6 | -8.2, 29%, -16.9, 11.2 |
| Disco | -5.4, 55%, -15.8, 6.5 | -6.3, 56%, -15.4, 7.5 |
| Reggae | -2.0, 87%, -12.1, 2.8 | -3.1, 81%, -12.1, 3.2 |

One to two decibels less over on each, and more carried on each, by 0.4 to 4.6 dB. That is along those mixes' own lines more than past them.

Three things stand between this and a build. The weights and the measure are kin: both say a change is hidden under a spectrum like the sound's own, so the measure was always going to like it, and only an ear can say whether it is right to. It holds by the sample: the stereo file made for the owner reads 1.0 dB over full scale between the samples, where the kit's ceiling reads 0.00, and holding the true peak will cost some of what it won. And it is dear: hundreds of transforms a frame, which is a render's work and nothing a host can play. So it is not built. Next is the owner's ear on the one file, and if it is worth having, the same with the peak between the samples held.

## Read at the strike, and what a split is worth

Written 11 December. The four figures above are each one number for a whole minute, and a minute's average is where a thing heard at a drum hit goes to hide. Another project of the owner's, a pitch shifter, went through the same: its long measures were clean while he heard a voice thinned, and the measure that found it read the voice one cycle at a time. So the limiter is now also read one strike at a time.

**The strike figures.** A strike is where 2 ms of the sound before stand 6 dB or more over the 50 ms that ended 5 ms earlier, strikes 100 ms apart at the least; where the drums are to hand alone they are found in the drums. The gain a limiter gave is the level after over the level before in the same window, less the gain it gave the piece as a whole (the middle value over every 10 ms that is not near silence). Of the loudest quarter of the strikes, the middle one, and in brackets the worst tenth:

- **Hit**: that gain over the strike's first 10 ms. 0 is a strike as loud against the piece as it went in; -4 is a strike 4 dB down.
- **Dip**: that gain over the 20 to 120 ms after the strike: how far what follows a strike is held under.
- **Back**: how long after the strike the gain stays more than 1 dB under without a break.
- **Moved**: over the whole piece, how far the gain strays from its own middle value over a second: its movement, whatever the cause.

The sound against itself reads 0 on all four. A ceiling alone on the owner's minute at 8.0 dB of peak over mean, its gain coming back slower and slower, is the check that they move the way pumping does, and it shows the two families pulling apart (two speeds, the last row, sit between, and beat one speed of 10 ms on both the hit and what is carried, which is the first figure to tell two speeds from one):

| The ceiling alone, coming back in | Hit | Dip | Back | Moved | Carried | Over |
|---|---|---|---|---|---|---|
| its lookahead, 3 ms | -2.2 (-3.9) | -0.5 (-1.1) | 20 (57) ms | 0.64 | 11.0 | -9.0 |
| 10 ms | -3.0 (-4.5) | -0.8 (-1.7) | 40 (77) ms | 0.83 | 8.1 | -8.6 |
| 60 ms | -3.5 (-5.4) | -1.4 (-2.6) | 70 (140) ms | 1.22 | 4.3 | -5.4 |
| 200 ms | -3.4 (-5.3) | -1.9 (-2.9) | 100 (211) ms | 1.51 | 1.8 | -3.0 |
| a second | -3.3 (-5.3) | -2.2 (-3.5) | 110 (268) ms | 1.72 | 0.3 | -1.4 |
| 5 ms riding 200 ms, sinking over 30 ms | -2.7 (-4.3) | -1.1 (-1.9) | 20 (141) ms | 0.79 | 7.0 | -7.8 |

Slower is less carried and more held under: the old trade of a limiter, a fast gain that grinds against a slow one that pumps, now with a figure on each side. Carried answers to one verdict of the owner's on one pair ("Carried", above). The strike figures answer to none yet.

**The owner's minute by both**, every way tried, at 8.0 dB:

| | Over | Time | New | Carried | Hit | Dip | Back | Moved |
|---|---|---|---|---|---|---|---|---|
| As Brimful ships | -5.5 | 44% | -15.7 | 3.5 | -3.3 (-5.3) | -1.5 (-3.2) | 40 (215) | 1.39 |
| With a release of 10 ms | -4.4 | 48% | -14.9 | 2.0 | -3.9 (-5.7) | -1.5 (-3.1) | 70 (181) | 1.58 |
| With 5 ms riding 60 ms | -3.9 | 52% | -14.8 | 1.6 | -3.8 (-5.5) | -1.7 (-3.2) | 75 (204) | 1.62 |
| The ceiling by the least change (Stage 5's sketch) | -7.2 | 44% | -13.8 | 3.0 | -3.9 (-5.6) | -1.5 (-3.3) | 40 (258) | 1.50 |
| The ceiling a hard clip | -2.3 | 42% | -17.6 | 5.7 | -2.3 (-4.3) | -1.4 (-3.5) | 50 (190) | 1.18 |
| The whole bent at the ceiling | -2.3 | 58% | -16.8 | 5.4 | -2.5 (-4.7) | -1.4 (-3.5) | 55 (218) | 1.26 |
| The ceiling alone, no ridden bands | -9.0 | 18% | -19.6 | 11.0 | -2.2 (-3.9) | -0.5 (-1.1) | 20 (57) | 0.64 |
| The ceiling alone, 200 ms | -3.0 | 41% | -15.2 | 1.8 | -3.4 (-5.3) | -1.9 (-2.9) | 100 (211) | 1.51 |

What the strike figures add, none of it visible before:

- **The release costs the strike.** What read as past the line on 10 December takes another 0.6 dB off the hit and holds the gain under 30 ms longer. On the disco, funk jazz and speed metal mixes the same: 10 ms takes 0.1 to 1.5 dB more off the hit and 0.1 to 0.8 more off what follows, and Ahead at 6 ms does as much. It buys less carried with punch.
- **The ridden bands are where Brimful's dip is.** As shipped, what follows the hardest strikes is held 3.2 dB under and the gain can stay down 215 ms; the ceiling alone holds 1.1 dB under for 57 ms. The bands' rise and fall are the pump, as a 200 ms release on a bare ceiling is, and what they buy is 7.5 dB less carried.
- **Six bands, marked down on 10 December, are better at the strike** on all three of those mixes: 0.5 to 0.7 dB more of the hit, and on two of them the gain back sooner (35 ms for 70, 30 for 50).
- **Stage 5's sketch keeps no more of the strike** than the release does, where a clip, hard or bent, keeps a decibel more than Brimful and reads worst of all on over the mask.

So there are two sides and the ways tried line up in opposite orders on them. Which side his ear weighs is the next thing to learn, and seven files of the minute at one loudness now span both: as shipped, the three releases, Stage 5's sketch, the ceiling alone, and the whole bent at the ceiling.

**The ladder: what a split is worth.** Borrowed from the same project: before building the hard thing, hand the machine the answer and see what the answer buys. Four mixes were made whose parts are known to the sample: the drums alone from the disco, funk jazz and speed metal recordings of MDB Drums, laid over a string orchestra or a ragtime piano from `librosa/data`, the bed levelled first to 10 dB of peak over mean and the drums 3 dB under it in power. (The drum stems are not in MDB's own mixes sample for sample, so those could not serve.) Each rung takes a part out, clips it 6 dB under its own highest sample or holds it there by a gain of its own, puts it back and runs the kit's ceiling alone, by true peak, every rung driven to the same 6 dB less of peak over mean. Middle of the four mixes, and the span:

| The part taken out | Over, against the ceiling alone | Carried | Hit | Moved |
|---|---|---|---|---|
| The drums themselves, clipped | 1.6 worse (0.6 to 1.9) | 1.2 worse (1.0 to 1.2) | 0.4 dB more kept (0.1 to 1.0) | 0.07 less |
| The drums' own strikes, clipped | 1.1 worse (0.1 to 1.5) | 0.8 worse (0.5 to 1.3) | 0.2 more kept (0.1 to 0.4) | 0.02 less |
| The kit's split of the mix, clipped | 0.3 better (0.0 to 0.6) | 0.4 worse (0.1 to 0.7) | 0.3 more kept (0.0 to 0.5) | 0.07 less |
| The kit's split with the drums as key, clipped | 0.7 worse (0.1 to 1.2) | 1.0 worse (0.8 to 1.2) | 0.6 more kept (0.3 to 0.8) | 0.08 less |
| The drums themselves, held by a gain | 2.0 worse (1.6 to 2.5) | 0.7 better (0.5 to 1.4) | 0.9 lost (1.0 lost to 0.1 kept) | 0.19 more |
| The kit's split of the mix, held by a gain | 0.1 worse (0.0 to 0.2) | 0.2 better (0.0 to 0.3) | none (0.1 lost to 0.2 kept) | 0.01 more |
| No split: Brimful's ridden bands before the ceiling | 0.8 worse (0.6 to 1.0) | 0.7 better (0.4 to 0.7) | 0.7 lost (0.3 to 0.9) | 0.27 more |
| No split: the ceiling with a 10 ms release | 0.8 worse (0.7 to 1.2) | 1.1 better (0.8 to 2.2) | 0.5 lost (0.3 to 0.6) | 0.14 more |

Clipped 9 dB under and not 6, every rung is worse over the mask than at 6, the drums themselves by 3.8 dB against the ceiling alone.

On the owner's minute, where nothing is known, the kit's split clipped 6 or 9 dB before the ceiling moves no figure by more than a tenth, alone or after the ridden bands.

Read plainly: handed the drums themselves, the limiter keeps a few tenths of a decibel more of a strike and its gain moves a little less, and pays for it over the mask and in what is carried. The split the kit already has gets as much of the strike at less cost, and is the only rung that is not worse over the mask. Holding the drums down by a gain of their own is worse every way but carried. So by these measures a cleaner split is not what the limiter is short of, and step 6 of `docs/transients.md` is not on this plan's path; it may still be worth doing for a plugin that hands the strikes to the user.

**Limits.** Four made mixes whose beds are a string orchestra and a piano, not a band, pushed hard. One way of using a split, a clip at the sample rate with no oversampling or a plain gain; a split could feed other things. The strike figures read a gain off levels, so a clip that flattens a strike's top and a gain that turns the strike down read alike in Hit. Stage 5's sketch and the hard clip hold by the sample, the rest by true peak. And nothing here has met an ear: the strike figures have been shown to move as pumping does, not to match what he hears.

## The owner's ear on the seven files, 11 December

He ranked six of the seven; the file as Brimful ships was left out, because the one he had by that name was the 9 December file, which was cut from another stretch of the song (my doing: two files, one name). His order and his words:

1. **Stage 5's sketch.** Transparent and punchy, leaning to the high frequencies, slightly pumpy, the sides narrower than the releases.
2. **Release 5 ms**, tied. High energy, good balance, a push in the mids, more distorted in the low frequencies, rippling through.
2. **Release 10 ms**, tied. Very like it: sides slightly wider, the voice clearer, slightly less punchy. The two trade places with the section.
3. **The whole bent at the ceiling.** Keeps its energy, darker, distorted but "not as much as 3", which is taken to mean the 10 ms file, sides narrower.
4. **5 ms riding 60 ms.** The softened hits take the energy and leave the mix muddled; high mids forward; pumpy; still distorted but perhaps more controlled.
5. **The ceiling alone.** Not usable: the energy sucked out, pumps, distorted.

Each measure against that order:

| | Stage 5 | 5 ms | 10 ms | Bent | 5 then 60 | Alone | Against his order |
|---|---|---|---|---|---|---|---|
| Over | -7.2 | -5.2 | -4.4 | -2.3 | -3.9 | -9.0 | Right for the five that share Brimful's bands but for one swap; calls the unusable one the best |
| Carried | 3.0 | 2.6 | 2.0 | 5.4 | 1.6 | 11.0 | Right that the ceiling alone is the worst and the bend next; calls his last but one the best and his first fourth |
| Hit | -3.9 | not read | -3.9 | -2.5 | -3.8 | -2.2 | Wrong: reads the unusable one punchiest and his punchiest softest |
| Gain moved, 500 Hz to 2 kHz, read each 5 ms | 0.59 | 1.45 | 1.70 | 0.49 | 2.05 | 0.75 | Right that 5 then 60 is the worst of the five and Stage 5 near the least; has nothing to say against the ceiling alone |

The last row is new, read from the stereo files themselves against the stereo minute, band by band. So are two plain ones his words asked for, which the same files answer:

- **Tone.** Every file with Brimful's bands is brighter than what went in, 2 to 3 dB above 2 kHz against the whole, because the bands are pushed unequally; the ceiling alone is within 0.3 dB everywhere. Among them, "darker" for the bend is 2.0 dB above 6 kHz where the rest have 2.4 to 3.0; "high mids forward" for 5 then 60 is the most of any release at 2 to 6 kHz and above; "leaning high" for Stage 5 is the most of all from 500 Hz to 6 kHz. Three of his four tone words are in the figures. Part of what "sucks out the energy" of the ceiling alone may be only that it lacks this lift, which makes that file an unfair rung.
- **Width.** The side against the middle: the bend is 0.3 dB narrower than the releases, as he heard, and the 10 ms release 0.1 wider than the 5 ms, as he heard. Stage 5's sketch reads wider, not narrower, so whatever he heard narrow there is not in the whole-minute ratio; its sides are clipped each alone.

What this settles and what it does not:

- **Over is the best single figure for his ear among chains of one kind**, and useless across kinds. Carried is the reverse: it knows the unusable file and nothing finer. Yesterday's "past the line" for the releases leaned on Carried, and by his ear the release with the least carried is the worst of them.
- **The strike figures as built do not hear what he hears.** Hit reads a level over 10 ms, and a strike can keep its level and lose its edge or the reverse. They are kept as a record, not a guide, until one of them orders these files.
- **How far a band's gain moves, read fast, is the first figure that finds his "softened, pumpy, muddled".** It goes on the scorecard.
- **Stage 5 is worth building.** It is his first by a clear step, and the two things he marks against it have known causes: the pump is the ridden bands before it, and the narrow sides are each side clipped alone.
- **Two speeds with 60 ms behind them is out.** A short single release stays a candidate, untested against Brimful as shipped, which he has not yet heard beside these.
- **The ceiling alone is not a way to make a master of this mix**, which is the old verdict again.

Later the same day he heard Brimful as shipped, cut from the right minute, beside the rest: Stage 5's sketch still first by a margin, and as shipped, 5 ms and 10 ms hard to call, trading places with the section, all three above the others. So a short release is no better than none by his ear, and is not shipped; the setting stays in the kit, unset.

And the sketch came a step nearer a build, on both sides at once. Clipping each frame at four times the rate in its later turns holds the peak between the samples to 0.07 dB over full scale, where the first sketch read 1.0 over, at the same loudness for the same drive to a hundredth of a decibel: holding the true peak costs nothing that shows, and the kit's ceiling after it has 0.07 dB left to do. Weighing the change as middle and side, each against its own spectrum, is the try at what he heard as narrow sides; by the figures it changes little (the side against the middle the same to a hundredth, the gain of the mids moving 0.72 dB where it moved 0.64). Two files, one with each, were made for him beside the first.
## Stage 5, built for renders, 11 December

He heard the two refinements beside the first sketch and ranked them, saying all three trade places and are hard to call: middle and side with the true peak held first, the true peak held alone second, the first sketch third. What sets the first apart in his words is not only that it feels wider but that the sides are clearer and keep their sparkle. Between 11 and 25 seconds, where the drums push and pull, the first sketch was the steadier, and the other two won on holding up in the hottest parts; the gain of the mids moved 0.43 dB there in the first sketch against 0.51 and 0.61 in the two, read each 5 ms, so that figure follows his ear a third time. More steps close that gap in the figures (0.43 again at 400 steps, with the side changed 4.6 dB less still), at four times the work; what was built is what he heard.

So it is in the kit as `LeastChange` and in Brimful 0.1.6 for an export at Best, before the ceiling, which then has a tenth of a decibel to do. The kit's own against the sketch he heard, on the whole minute at the same drive: the same peak over mean to a hundredth of a decibel, the same 0.07 dB between the samples before the ceiling, and the two files 37 dB apart, which is rounding and the part of the spectrum at half the rate, shared out properly in the kit where the sketch doubled it.

Under the bar, and said so in `kit/benchmarks.json`: it cannot play live as built (0.8 of real time on a hot mix), so what is monitored is the gain's ceiling and the export is something better that was not heard until rendered. Next is to see how few steps and how short a frame keep what he heard, which is the road to playing it.

## In his words: the measures rebuilt round the listening, 11 December

His ranking and a look back at how another project of his came to trust its measures said the same five things about these: he judged by section and they read a minute; he used seven words and they had four figures; the files were matched by plain level and not by loudness; nobody knew how repeatable his own calls were; and he had never heard the change itself. The first three are now answered in the kit (`kit_test::words`, run on a recording by `what_is_said_of_a_recording`); the last two are for the next set of files.

**Loudness.** The nine files were matched to a hundredth of a decibel of plain level. By the standard's loudness the eight that share Brimful's bands lie within 0.15 LU of each other, Stage 5's three the loudest by 0.1; the ceiling alone is 0.35 LU quieter than the rest, because it has no lift in the top. So the ranking of the eight stands, and part of "the energy sucked out" of the ninth was level. Files for him are matched by loudness from here on.

**A figure a word**, each tested on a made change that is only that word, and each kept because it orders his files his way:

| His word | The figure | On his files |
|---|---|---|
| Punchy | Edge: of the loudest strikes, how much of the first 3 ms over 2 kHz is kept, against that band between the strikes | Stage 5's three keep it whole (0.0 dB); the gain's ceilings lose 2.4 to 2.7; the bend 1.4; the ceiling alone 3.0 |
| | Rise: how steep the steepest rise is left | First sketch -0.8, true peak held -1.2, middle and side -1.7; the gains -1.9 to -2.1; the bend -2.5; the ceiling alone -2.9 |
| Softened hits | Sag: how far the 50 to 150 ms after a strike are held under | 5 ms then 60 ms is the only one that sags, 0.3 dB |
| Pumpy, muddled, steady | How far a band's gain strays, every 5 ms | 500 Hz to 2 kHz: as shipped 1.2, 5 ms 1.4, 10 ms 1.7, 5 then 60 ms 2.0; Stage 5's three 0.6 to 0.7 |
| The sides clear, sparkle kept | What is new in the sides that no fixed filter accounts for, whole and over 6 kHz | Over 6 kHz: Stage 5's three -27 to -30 dB, the gains -14.5 to -16.7. Whole: middle and side -17.9, true peak held -14.3, first sketch -13.7, which is his order of the three |
| Darker, leaning high, mids pushed | Each of five bands against the whole | As found from the files before |
| Wider, narrower | The side over the middle | As before: it follows him for the bend and the releases and not for Stage 5, where the figure above does |

**By section**, 5 seconds at a time. The mids' gain strays least in the first sketch in every one of the twelve, then with the true peak held, then with middle and side, by 0.05 to 0.2 dB a step: what he heard between 11 and 25 seconds is there all along and is small. The sides are cleaner with middle and side in every section, by 2 to 8 dB, the hot ones among them. The gain's ceilings move the mids most from 25 to 30 and 40 to 45 seconds, which are not the loudest sections but the ones after them.

Two things this corrects. The strike figures of 10 December read a level over 10 ms and had the unusable file the punchiest; Edge and Rise read the shape of the strike and have it the least. And the strikes were being placed some milliseconds into themselves, where they stand highest over what went before; they are now placed at their start.

What it does not do: every figure here was chosen because it agreed with him, on one minute, heard unblinded, which is fitting by hand. None knows what the sound hides. They are under the bar in `kit/benchmarks.json` until they keep their order on a second song and in blind trials.

**Brimful 0.1.6 as it exports against as it plays**, the kit's own code, his minute, matched by loudness (-6.34 LUFS, true peak -0.01 dB both):

| | Played | Exported at Best |
|---|---|---|
| Drive for that loudness | 4.36 dB | 3.50 dB |
| Edge | -2.4 dB | 0.0 dB |
| Rise | -2.1 dB | -1.6 dB |
| Gain strays, 500 Hz to 2 kHz | 1.22 dB | 0.65 dB |
| The same, 2 to 6 kHz and over 6 kHz | 1.25, 1.21 | 0.36, 0.09 |
| New in the sides, whole and over 6 kHz | -15.3, -16.3 dB | -18.2, -30.4 dB |

It gets the same loudness under the same ceiling for 0.9 dB less push. A blind set was made for him from these two: two stretches of 14 seconds, the drums' push and pull and the hottest part, three files of each of which two are the same, to say which is the odd one and which he would keep; and what each changed, on its own, to hear the change itself. That is the first trial of his in which a wrong answer is possible.

**How few steps keep it**, which is the road to playing it. The same 30 seconds at one drive, the steps cut down:

| Steps (of them held between the samples) | Edge | New in the sides over 6 kHz | Rise |
|---|---|---|---|
| 100 (40), as built | -0.1 dB | -32.8 dB | -1.3 dB |
| 50 (20) | -0.2 | -28.5 | -2.4 |
| 30 (12) | -0.3 | -25.4 | -2.6 |
| 20 (8) | -0.5 | -23.2 | -2.3 |
| 12 (5) | -0.9 | -21.1 | -2.3 |
| 4 (2) | -0.9 | -18.8 | -2.3 |
| 1 (1), near a plain clip | -0.8 | -17.6 | -2.3 |
| The gain's ceiling, as played | -2.4 | -16.3 | -2.1 |

There is no cliff to stand at the edge of: each halving costs 2 to 4 dB of what makes the sides clear, and the rise is gone by the first. A twelfth of the steps, which is about what a block played live could pay for, keeps two thirds of the edge and a third of the sides. So a form that plays is possible and would be a lesser thing than the export, with 21 ms more delay while playing; whether that is wanted is the owner's to say.

## Played as rendered, 11 December

The owner, on the export being better than what is played: a way to play at render quality, off by default and at whatever latency it takes, is a must. So Brimful 0.1.7 has When playing, Light or As rendered (`docs/quality.md`, "Playing it"). As rendered plays the least-change ceiling, its work spread over the half frame after each frame, 32 ms later than Light at 48 kHz, and an export is then what was played, to the bit.

It had to be made lighter to be played at all, and the two changes that touch the sound were held to the measures first. One clip between the samples a turn, not two: the master is 62 dB apart from 0.1.6's, every figure of `words` the same to a hundredth but for two that move by 0.02 dB, the same loudness and true peak. The quicker transform is the same to the last bit. What it costs played, and that it is still far outside the budget, is in `docs/performance.md`; that it has not been run on his machine, and may not play at 96 kHz on a slow one, is said in the manual.

## The first blind trial, 12 December

Two stretches of 14 seconds, three files of each of which two were the same, playing against the export of 0.1.6 at one loudness (the stretches themselves within 0.05 LU). He wrote his notes before opening the key.

| Stretch | The odd one | His call | What he heard |
|---|---|---|---|
| The drums' push and pull, 11 to 25 s | Played | Right | The export transparent, gently and well pumping, wide; the played one distorted, its sides too |
| The hottest part, 29 to 43 s | Played | Right | The played one the better: its middle less distorted, the voice above all, and its sides cleaner and wider; the export's bass a little tighter |

Two things about the ear. He found each odd one, and in the first stretch thought he heard small differences between the two files that were the same, which he then settled by turning one over and adding them. So a difference he calls subtle is under what his ear can be asked to hold to, and a null is the way to settle sameness.

And one about the method. In the hottest part every figure but one has it the other way: over the mask the export reads 2.7 dB better in the middle and 6.6 in the sides, with less new in the sides by 1.8 dB and 8.6 over 6 kHz, its strikes' edge whole and its mids' gain moving half as far. The one that sides with him is Carried: 5.9 against 3.7 in the middle, 8.2 against 4.7 in the sides. Carried was made from his first verdict, a hard clip against his own chain, and it called the ceiling alone unusable before he did. In the drums' stretch Carried is against the export by as much (7.3 to 4.1) and he preferred the export all the same.

What that points at, not yet tested: the least change is put where the sound is loudest, on the reckoning that loud hides it. Under a drum that holds. In the hottest part the loudest thing is a voice, and a voice is a few steady tones, which hide far less than noise of the same level does; a model of masking knows that and a smoothed spectrum does not. That was already the gap named for it in `kit/benchmarks.json`. So two things to try on that stretch, by his ear and blind: the change weighed by how like a tone each part of the spectrum is, and less of the load given to it where what is over is over for long, the gain before it taking the rest.

## The second blind trial, 12 December

The hottest stretch again, five files at one loudness (within 0.04 LU on the stretch), two of them the same: played, the export of 0.1.7, the export with a tone credited with hiding 18 dB less than noise, and the export with a gain before it taking all but the last 1 dB over. Milder settings of both ideas had hardly moved Carried, so these were the strong ones.

He found them much harder than the first set: too close to put words to, ranked by going over small pieces again and again. He named the two that were the same, rightly. His order:

1. The tone-aware export (both copies)
2. The export with the load shared
3. The export of 0.1.7
4. Played

Read with care. Both tries came out over the export as it is, and the tone-aware one first, which is the direction the first trial pointed. But played is last here and was first of two in the first trial, on the same stretch from the same two paths: so on this stretch the export against playing is within what his ear can hold from one sitting to the next, and one ranking this close settles nothing by itself.

By the figures on the drums' stretch, where the export had won clearly: the tone-aware export keeps the strikes' edge to a hundredth of a decibel, has 1.8 dB less new in the sides and the mids' gain steadier (0.50 for 0.59), and less carried (6.5 for 7.2 in the middle, 6.7 for 8.2 in the sides), for 0.7 dB more new in the middle. Sharing the load gives up 2.3 dB of the edge there, which is most of what the export was chosen for. So the tone-aware weighing costs nothing found on either stretch and the shared load does. Next is the tone-aware weighing built into the kit and held to a blind pair on both stretches before any plugin takes it. The tone-aware weighing is in the kit (`LeastChange::set_tone`), at nought in every plugin. What is taken for tone: each stretch of a third of an octave each way, by how far its geometric mean lies under its mean, 20 dB under being all tone; that much of 18 dB comes off what the stretch is credited with hiding. The kit's own is 67 dB apart from the file he ranked. A third blind set was made from it: the export as it is against the tone-aware one, on both stretches, two of each three the same. It goes into Brimful if it wins or ties on both.

**The third blind trial, 12 December.** The export as 0.1.7 does it against the tone-aware one from the kit's own code, three files of each stretch, two the same. He named the pair in both, rightly.

| Stretch | His call |
|---|---|
| The drums' push and pull | Prefers the tone-aware export |
| The hottest part | Harder to call; slightly prefers the export as it is |

On the hottest part that is the second trial turned round: there the tone-aware one was first of five, here it is second of two by a little. One each way, both times called close, is a tie within what his ear holds between sittings. On the drums it is a plain preference, on a stretch where the figures expected next to no difference. So the weighing wins one stretch and ties the other across the two trials, and loses the other by a little in this one taken alone. Whether that is enough to turn it on in Brimful is the owner's to say.

## What the blind trials say of each, tallied 28 December

The audit had it that every figure but Carried disagreed with him in the hottest stretch, and that those which did should be dropped. That was the first trial alone. The second had the same two files on the same stretch, played against the export, and he put them the other way round. So the trials are tallied here, each call against what the figures above said of the two files. A call he said was close counts as one all the same, and a figure not written down for a pair is left out.

| Figure | The drums, first trial: the export over played | The hottest, first: played over the export | The hottest, second: the export over played | The drums, third: tone-aware over the export |
|---|---|---|---|---|
| Edge | with him | against | with him | says they are alike |
| Moved | with him | against | with him | with him |
| New in the sides | with him | against | with him | with him |
| The same over 6 kHz | with him | against | with him | not written down |
| Over the mask | with him | against | with him | not written down |
| Carried | against | with him | against | with him |

Each figure but Carried is right more often than wrong, and three of four is what a coin does five times in sixteen. So none has earned its place by this and none has lost it: none is dropped. Carried is right as often as wrong and is not to be steered by alone. What would settle it is more calls, on a second song.

## Held to a leader's measure, 28 December

`heard` had been set beside no measure fitted to listeners. One is free to run: HAAQI (Kates and Arehart, 2016), as its authors' project gives it in pyclarity 0.9.0, for a listener with no loss of hearing. Its nonlinear part leaves level and tone out, as ours does. The files he ranked are not on this machine, so it was run on sounds of our own: six pieces from the line-up's demos and a sum of three of them, 5 seconds of each, with eight kinds of damage (a clip, a soft bend, hiss, hum, coarse steps, pumping, dropouts and noise in the shape of the sound) at five grades each. Then seven other pieces and a sum of three of those with seven kinds, six of them new: a lopsided bend, crossover, a rate held low, hiss that falls with pitch, a limiter, a ring and the clip. 560 in all. How far two measures put them in one order, by rank, where one is wholly:

| | First set | Second set | Within one piece, on average, first and second |
|---|---|---|---|
| The plain count of what is new | 0.53 | 0.25 | 0.61, 0.35 |
| Over the mask, as it was | 0.74 | 0.56 | 0.79, 0.73 |
| How much of the loudness is damage | 0.81 | 0.71 | 0.85, 0.86 |

- **The mask earns its keep.** The plain count does worse on the same sounds.
- **Loudness is a step on**, and is in `heard` now: what is new over what hides it, and the sound itself, each turned into loudness (its power to 0.23, from the books and not from these files) and added over the bands. It was picked from fifteen on the first set, and the second, with nothing changed, says the same.
- **A tone credited with hiding less was no better**, by either of two published sizes of it: 0.68 and 0.70 for 0.74 on the first set, 0.51 for the 18 dB one against 0.56 on the second. It stays out of the measure. That is no word against it in the least change, where he heard it.
- **Carried does not go with it at all** (-0.15).
- **It is weakest where it matters here.** Across pieces, a limiter's work goes with HAAQI's order at only 0.27, the least of any kind, and 0.13 as it was. So it can say which of two settings hurts one piece more, and not which of two pieces is hurt more.

What this is not: HAAQI is one model fitted to people rating music through hearing aids, reads nothing over 12 kHz and is not an ear. The test keeps 48 sounds the kit makes itself with HAAQI's own readings of them written down, and asks for 0.72 over both pieces and 0.77 in each.

## Held to people, 2 January 2027

HAAQI is a model of listeners. ODAQ is listeners: 26 of them, trained, in two laboratories, scoring 240 versions of 30 pieces from 0 to 100, each damaged on purpose in one of six ways a coder does it (Torcoli and others, 2024; https://zenodo.org/records/10405774, the scores CC BY 4.0, the sound each under a free licence of its own). It was downloaded with the owner's word, is used here to measure by, and no sound of it is in this repository.

One of the six ways is a low pass, which is a tone. `heard` leaves tone out on purpose, so those are left out here, and the low-passed anchors of the rest. That leaves 130 versions of 26 pieces. Each measure is scored as the set's authors score them (https://arxiv.org/abs/2504.00742): how far it goes with the mean score within each kind of damage, and the five put together by Fisher's z.

| | All five | Dialogue taken apart | Pre-echo | Hollow bands | Tones swapped for noise | Noise swapped for tones |
|---|---|---|---|---|---|---|
| The plain count of what is new | 0.35 | 0.46 | 0.51 | 0.30 | 0.50 | -0.13 |
| `loudness`, as its log | 0.79 | 0.61 | 0.97 | 0.74 | 0.82 | 0.49 |
| **`panel_db`** | 0.89 | 0.68 | 0.98 | 0.86 | 0.87 | 0.88 |
| Published: noise to mask ratio | 0.89 | 0.90 | 0.93 | 0.83 | 0.79 | 0.94 |
| Published: PEAQ with a better ear | 0.86 | 0.87 | 0.94 | 0.86 | 0.84 | 0.72 |
| Published: PEAQ | 0.85 | 0.71 | 0.90 | 0.80 | 0.76 | 0.95 |
| Published: 2f | 0.84 | 0.64 | 0.95 | 0.94 | 0.69 | 0.73 |
| Published: SMAQ | 0.75 | 0.51 | 0.75 | 0.85 | 0.56 | 0.89 |
| Published: ViSQOL | 0.74 | 0.73 | 0.86 | 0.61 | 0.62 | 0.78 |

- **Within a piece `loudness` already has it.** On all 16 pieces a coder damaged it puts the versions in people's order at 0.9 or better, and so does every figure near it. Dialogue taken apart is harder, 0.3 to 0.7 on most.
- **`panel_db` is the same figure with its numbers fitted.** Shadows steeper (30 dB a band down, 15 up), a margin of 5 dB in place of 10, a floor 20 dB lower, and a loudness that grows more slowly (0.1, and 0.06 for the sound itself). Fitted on half the pieces and tried on the other half it has 0.86 and 0.90, either way round, where `loudness` has 0.80 and 0.89. Then it was fitted on all of them and made round, which cost nothing.
- **So it is level with the best published on that set, and not past it.** The published figures were read off a chart and are against a mean with two more groups of listeners in it, so a hundredth either way says nothing.
- **Across pieces it is as poor as it was**, 0.68 by rank. It says which version of one piece is hurt more.
- **The owner's ranking stands.** Of the four files he ranked that are still to hand it has them in his order on both sides: -20.9, -20.1, -19.1 and -17.7 dB, best to worst. The two ends of his order, made again, were not run.
- `loudness` is left as it was, since every table in this document is in it.

To run it on a list of pairs, `what_people_said_goes_with_what_is_heard` in `kit/test/src/heard.rs` says what the list holds.

## On the face: four depths, 13 December

The owner, on the third trial: the tone-aware weighing is worth having, and how it is offered matters more than whether. It is a notable difference in some material, so it is not to be hidden behind a render setting; and a mastering chain is far more sensitive than a mix effect, so in this one plugin both choices, what is played and what goes in a file, go on the face with their cost named. Four layouts were drawn on the design canvas (`design/canvas/brimful`). He chose the third: two lines of four notches on the Ceiling tab, Playing and Rendering, with a link between them; a new Brimful linked, at Light; the words Light, Fair, Fine and Pristine, and Spare tones for the lever; and three depths of the least change kept, not one.

Built as Brimful 0.1.8:

- **Light** is the gain's ceiling. **Fair**, **Fine** and **Pristine** are `kit_dsp::LeastChange` at twelve, thirty and a hundred turns a frame (`kit_dsp::Depth`), then the ceiling, which has next to nothing left to do and guarantees the hold.
- **Linked**, a file is made exactly as played: the same spread work, the same latency, the same bits, at every depth (tested). **Unlinked**, a file is made at Rendering's depth with no one waiting, half a frame sooner. Choosing a notch on Rendering unlinks.
- When the file will not be what is heard, the Rendering line says so in yellow, and so do the ceiling's words on the picture, which name both depths whatever tab is open. Yellow is news (`docs/design.md`); nothing else on the face is.
- **Spare tones** is `set_tone`, 0 to 18 dB, 18 where it starts: the figure he ranked. It stands under whichever line is past Light, where Ahead stands under a line at Light.
- A project saved by 0.1.7 opens as it was: the two old settings kept their ids, and Best with Light reads as unlinked, Light and Pristine; As rendered reads as Pristine played.
- The cost under each line is measured, as a multiple of Light's on a sound over the ceiling all the time: 2, 4 and 9 times in Brimful (`docs/performance.md`; 3, 5 and 13 until 28 December).

What this gives up, said plainly. A new Brimful's file is Light, where the rule is that a file starts at the fullest path (`docs/quality.md`, "Rendering"): his choice, so that nothing is exported that was not heard, and the benchmark says so. The two settings have left Settings, and with them Keep as default for them. What Fair and Fine keep of the strikes and the sides is `kit_test::words` on his minute, taken before Spare tones was on. When this was built nobody had heard those two; he has since, and approved both (noted 24 December 2026).

## How the ceiling is held

As planned below, and built (`kit_dsp::Ceiling`), with what building it found:

- Near the top of the rate no reading of a length worth having can say what the wave does: noise clipped to its sign was read 0.85 dB short with 128 taps to a point and 0.57 with 256, and a mix hard clipped 24 dB with no oversampling 0.11 and 0.07. So with true peak on, the top is taken off first: everything passes to 92% of the way to the top of the rate and nothing from 96% (20.3 and 21.2 kHz at 44.1 kHz), 100 dB down. At double rates and over, everything to 20 kHz passes and nothing from 24 kHz: nobody hears it, and a sound that narrow is read whole by a filter an eighth as long, which is what keeps the ceiling as cheap at 96 kHz as at 48. What is left is read eight times between each two samples through a filter that passes it whole, with a parabola through the highest three points, and held 0.01 dB under the ceiling for what the reading can still miss. On every sound built to defeat it, at 44.1, 48 and 96 kHz, a meter 32 times finer with no limit on its length reads it 0.008 to 0.013 dB under the ceiling, or further under where most of the sound was above what is taken off.
- The standard meter's short reading puts sound near the top higher than it is: a sweep to the top of the rate read 0.08 dB over a ceiling that the fine meter found held. A ceiling a meter shows passed is passed for whoever reads it, so the ceiling reads the stretch as the standard meter does as well, and holds to the higher of the two. Since 26 December 2026 it reads it by the filter the standard itself prints too, which reads higher still: before that a meter built on the printed numbers read up to 0.27 dB over. On a mix pushed hard into it, holding to that costs less than 0.01 dB of level.
- Step 3, a second pass on what comes out, found nothing to do on any of those sounds: a gain that falls over the whole lookahead moves too slowly to make peaks of its own that the margin does not hold. It is not built. Step 4 does not arise: nothing is worked at a higher rate and brought back down. The last clamp is counted, and has never acted.
- The release is the lookahead: the gain rises as fast as it fell. That is what was heard after the ridden bands, and the bands are the slow stage; a release of its own is for a ceiling used alone ("Release", below).

1. Find the peaks between the samples on an oversampled copy: eight times while playing, sixteen or thirty-two when rendering. For each sample, the gain wanted is the least that any peak it touches needs.
2. Smooth that gain so it can never be over what is wanted (Hämäläinen, 2002): the least over the lookahead, by a queue that costs the same however long the window, then a few running means whose lengths add up to the lookahead. A mean of numbers that are each at or under the mark is at or under it. The attack is as long as the lookahead and overshoots nothing.
3. A gain that moves makes peaks of its own between the samples. So measure what comes out, with the fine meter, inside the lookahead, and correct what is left, a bounded number of times.
4. Coming back down from the higher rate makes peaks too. The ceiling is checked on what leaves, at the rate it leaves at, never on the copy inside.
5. A clamp last of all, and a counter on it. The tests fail if it ever acts.

Middle and side may steer, and may be limited apart in the slow stage, but the ceiling is held on left and right: a middle and a side each under the ceiling can sum to 6 dB over it.

The bands' gains, when there are bands, are the whole's gain raised to one less the separation, times the band's own raised to the separation, with a cap on how far a band may stray.

## Release

What the leaders agree on, and what is built (`Ceiling::set_release`, of which Kit Ceiling offers one speed as a setting since 25 December 2026): two speeds, fast after a lone peak and slow when the reduction is sustained; a hold before letting go; and a pace that follows the sound, quicker when the peaks are far over the average. A release shorter than a few turns of the bass distorts it (one turn of 40 Hz is 25 ms), so the slow stage stays at 50 ms and up when the low end is heavy, until Stage 4 can treat the low band apart. DMG's manual says plainly that there is no theory of release. It is tuned by ear, and that is one of the questions a listening test is for. A release of one speed, 5 to 10 ms, after Brimful's bands, is the one change tried that reads better than the ceiling Brimful ships, on the owner's minute by little and on five of six other mixes by more; two speeds read no better and no worse than one ("What is left to win on the owner's mix", above). The hold before letting go is not built. The pace that follows the sound is, since 27 December 2026:

### A release that follows the sound

`Release::FOLLOWS`, a switch in Kit Ceiling and Kit Limiter called Auto release, off as they open. One gain, whose pace lies anywhere from 3 ms to 200, and is worked out from one share: how much of what the gain takes now it has been taking on the whole over the last 800 ms. A lone peak is nearly all new, so it is let go at 3 ms. A peak on top of a loud stretch is let go at once as far as the stretch, and slowly from there. A bass that takes the gain down twice a turn is soon held between its turns. What is averaged is the gain as it was let go and not as it was wanted, so holding on makes it hold longer. The gain still falls to what the lookahead gives at once and never stands over it, so the ceiling is held by the same construction, with the same delay: every sound the ceiling is tested on, at 44.1, 48 and 96 kHz, reads at or under the mark on the fine meter and on both standard ones, and the last clamp never acts.

A lone peak 6 dB over is within a decibel of home in under 20 ms, a second at 6 dB over takes a quarter to six tenths of one, and a peak 6 dB over such a second is back to it in under 25 ms. A steady 50 Hz bass 3 dB over in Kit Ceiling has what is added to it 45 dB down, where no release leaves 23, 100 ms leaves 42 and 500 ms leaves 54.

It was chosen by the two measures (`kit_test::heard`, `kit_test::words`) out of twelve pairs of times and averages, on two made sounds each driven to one loudness: a mix whose strikes alone go over, and strikes with a held chord that comes and goes under them. In each: how far what is new stands over what hides it, how much is new, what the strikes lost, how far the loud stretches sag, and how much the middle moves, all in dB.

| | Over the mask | New | Edge | Sag | Moves |
|---|---|---|---|---|---|
| Strikes alone, no release | -11.0 | -25.7 | -2.89 | +0.15 | 0.19 |
| 10 ms | -11.2 | -24.9 | -2.92 | +0.19 | 0.28 |
| 60 ms | -10.3 | -22.2 | -3.08 | -0.35 | 0.53 |
| 200 ms | -9.1 | -19.3 | -3.26 | -1.50 | 0.88 |
| Follows | -11.2 | -25.5 | -2.90 | +0.11 | 0.22 |
| With a held chord, no release | -1.8 | -15.7 | -4.17 | -0.20 | 0.98 |
| 10 ms | -2.7 | -15.2 | -4.63 | -0.48 | 1.92 |
| 60 ms | -2.2 | -13.2 | -5.64 | -1.03 | 3.34 |
| 200 ms | -0.8 | -11.5 | -6.28 | -1.33 | 4.16 |
| Follows | -1.9 | -13.6 | -5.40 | -0.43 | 3.01 |

So on strikes it does what no release does, and on a bass nearly what a slow one does, which no one speed does both of. On the dense sound it is better than 60 ms in all but one figure and does not beat 10 ms, which is where a bass is bent. What it is not is heard: nobody has listened to it, and it is a tuned guess until somebody has. It is not in Brimful, whose ceiling comes after the ridden bands: there the owner heard a short release as no better than none ("What is left to win on the owner's mix", above).

### How far the sides may part

`Ceiling::set_link`, Link sides in the same two, wholly together as they open and then the ceiling it was to the bit. Below that each side has its own gain, and the side that wants less taken gives that much of what the other wants, in decibels. Neither is ever given more than it wants, so the ceiling holds on both whatever the amount. On a made mix with a hard strike on the left alone three times a second, driven 6 dB in with no release, the strikes lose 6.9 dB of their edge held together, 5.8 at half and 4.0 each on its own, and the sides stand 7.6 dB apart at the worst instant and 0.2 on the whole: that is the picture moving. At 100% it costs nothing. Under it the second gain costs 0.05 to 0.1% of a core at 48 kHz, where reading for true peaks costs about 2. One amount served every peak until two gains came, below, which have one each.

Not in Brimful until 31 December 2026: past Light its least change is each side's own already, and before its ceiling the bands turn both sides alike, which is what the owner approved.

### Two gains

`Ceiling::set_two`, since 31 December 2026, and what Kit Ceiling, Kit Limiter and Brimful open with at Light. A slow gain first, and then a quick one that is worked out from what the slow one leaves over. The quick one holds the ceiling by the same construction as one gain did, so whatever the slow one does nothing passes; every sound the ceiling is tested on, at 44.1, 48 and 96 kHz, reads at or under the mark on all three meters and the last clamp never acts.

- **The slow one** takes what the bass by itself is over by, and all of what has been over for a tenth of a second. It looks over two thirds of the lookahead and comes back in 10 ms. Until 2 January 2027 it took half of whatever was over ("What the slow gain follows", below).
- **The quick one** takes the rest over the last third, and has no release.
- **Under a bass** the slow one stays where it is from one wave to the next, and comes back in 60 ms. It does so only as what is under 220 Hz goes from 85 to 97% of the sound's power, because holding on costs level on everything else.
- **Each has its own link.** The slow one's is Link sides, all the way as it opens. The quick one's is Link strikes, half way. At its 99th hundredth moment the balance of the sides then moves 0.5 to 0.6 dB on five made pieces brought 7 dB nearer the ceiling, where one gain moves it 0.3, Limiter 6 GE 1.4 to 1.7, bx_limiter True Peak 0.7 and Kraftur 1.4. At nought it moves 0.9, and does a little less to the sound.
- **Ahead is 2 ms,** 1.3 and 0.7. It was first set to 4.5, because an outside measure liked that best, and the owner's song said otherwise ("Held to his own ranking", below). Under 64 samples there is no room for two: the quick one would turn fast enough to reach the top of the band, and the hardest noise passed by up to 0.4 dB. There it is one gain.

It was found on a bench of ways to hold a ceiling, by the sample, chosen on five made pieces and checked on four that were kept back, and its lookahead on the owner's song. What was tried and was worse: a clip before the gain; the low band taken first; one short lookahead alone; a slow gain with a plain half of what is over, which lost badly on a finished master.

**A mistake worth keeping.** Holding the slow gain at its running average for every sound, and not only a bass, scored best of all by HAAQI, twice as well on a finished master. It got there by staying down: it needed up to 31 dB of push for 7 dB of loudness, and on two pieces never reached it. HAAQI does not hear a slow change of level. So a way is now compared only on the pieces where every way reached the loudness, and with the push it needed beside its score.

### Held to his own ranking

The owner, on the first draft of this: run it on his song, since that was where ways that won many measures fell short. It was, on the minute he ranked on 11 December, and it did again. Four of the files he ranked are still to hand. The two ends of his order are not, and were made again: Stage 5's place is taken by Brimful at Pristine, and the ceiling alone is Kit Ceiling with one gain. All at one loudness:

| His order | HAAQI, loss in thousandths | Edge | Mids and the rest moved | Damage, our loudness | Carried |
|---|---|---|---|---|---|
| First: Stage 5 (here Pristine) | 145 | 0.0 | 0.91 | 2.7 | 3.8 |
| Hard to call: Brimful as it shipped | 132 | -2.4 | 1.48 | 5.3 | 1.5 |
| the same: release 5 ms | 124 | -2.6 | 1.64 | 6.5 | 0.6 |
| the same: release 10 ms | 122 | -2.6 | 1.84 | 8.4 | -0.2 |
| Last but one: 5 ms then 60 ms | 122 | -2.7 | 2.06 | 11.3 | -0.9 |
| Last, "not usable": the ceiling alone | 119 | -3.5 | 1.04 | 3.3 | 7.0 |

- **HAAQI has his order backwards,** near enough from end to end. It likes best the file he called unusable, and least the one he put first. So nothing here is chosen by it any more, and a claim that rested on it is gone from the audit. It was read on each side, at five stretches of 5 seconds.
- **Edge has the whole of it.** Moved and our own loudness have the five that share Brimful's bands, and not the ceiling alone, which Carried finds. This is the ranking those figures were picked to agree with, so it is no new proof of them. The bend he put between, whose file is gone, read better by Edge than he had it.
- **It changed the design.** With two gains looking 4.5 ms ahead, as HAAQI would have it, Brimful on his song kept more of the edge (-1.8) but moved more (1.58) and did more damage (6.4) than the one gain it was to replace. Looking 2 ms ahead it is ahead of that one gain by all three.

| Brimful on his song, pushed as his master is | Drive | Edge | Moved | Damage | Carried | New in the sides, over 6 kHz |
|---|---|---|---|---|---|---|
| One gain, 3 ms, as it was | 10.3 dB | -2.4 | 1.50 | 5.8 | 1.4 | -16.1 dB |
| Two gains, 4.5 ms, the first draft | 11.0 | -1.8 | 1.58 | 6.4 | 0.4 | -17.0 |
| Two gains, 3 ms | 10.7 | -1.6 | 1.45 | 5.6 | 0.8 | -18.0 |
| **Two gains, 2 ms, as it opens** | 10.5 | -1.4 | 1.37 | 5.0 | 1.1 | -18.9 |
| Pristine | 9.5 | 0.0 | 0.91 | 2.7 | 3.8 | -30.4 |

The made pieces and the ones kept back say the same of 2 ms against 4.5 and 3. What it costs is Carried on a bare ceiling (7.8 for one gain's 7.0) and a bass at 100 Hz, which is bent 4 dB more than by one gain at 3 ms (32 dB down for 37), where at 40 and 60 Hz it is bent 22 less.

### Beside the others

31 December 2026, in a host of ours, at 48 kHz: Limiter 6 GE as it opens with only its peak limiter and true peak output on, and near how the owner has it; bx_limiter, bx_limiter True Peak (as it opens and in its Classic mode), bx_clipper, and Kraftur near how the owner has it. Each into a -1 dB ceiling.

**What passes the mark.** On tones that peak between their samples, a square wave, noise clipped to its sign, a sweep and a mix driven 18 dB, ours is at the mark or up to 0.01 dB under it on a meter that reads between the samples without limit, and within 0.03 dB on the standard one. Limiter 6 GE passes by 0.2 dB on the mix on the standard meter, and by 0.1 on the noise on the fine one. bx_limiter True Peak passes by 0.1 on the mix and by up to 1.1 on the noise. The other three do not promise a true peak, and pass by 1 to 7.

**What is added to a tone** 6 dB over, in dB of it:

| | 40 Hz | 60 Hz | 1 kHz | 60 Hz with 7 kHz |
|---|---|---|---|---|
| Kit Ceiling, two gains | -41 | -45 | -88 | -23 |
| Kit Ceiling, two gains, Auto release | -41 | -45 | -88 | -37 |
| Kit Limiter, two gains | -40 | -44 | -56 | -23 |
| Kit Ceiling 0.4.5 | -19 | -23 | -87 | -19 |
| Limiter 6 GE | -33 | -43 | -92 | -27 |
| bx_limiter True Peak | -17 | -17 | -120 | -15 |

**At one loudness.** Each is driven until the sound is so many decibels nearer the ceiling than it came, by loudness. On the owner's song that is as near as his ranked files were, 7.3 dB. Edge is how much of the front of the loudest strikes is left, Moved how far the gain of a band strays, Damage how much of the loudness is damage by our own measure, Carried how much more is new in what stands by when the sound is loud. Less is better in all four. Left out is any piece that one of them did not bring there.

| | His song: Edge | Moved | Damage | Carried | Made and kept back, 4 dB: Edge | Damage | Made, 7 dB: Edge | Damage |
|---|---|---|---|---|---|---|---|---|
| Kit Limiter | -1.7 | 0.95 | 3.1 | 6.0 | -1.4 | 0.6 | -3.3 | 4.7 |
| Kit Ceiling | -2.1 | 0.97 | 3.4 | 7.8 | -1.4 | 0.6 | -4.0 | 5.1 |
| Kit Ceiling, as it was | -3.5 | 1.04 | 3.3 | 7.0 | -2.2 | 0.8 | -5.8 | 4.8 |
| Kit Limiter, one gain | -3.2 | 1.30 | 4.2 | 3.8 | -2.4 | 0.9 | -5.1 | 6.2 |
| Kit Ceiling at Pristine | 0.0 | 0.60 | 1.6 | 7.0 | -0.2 | 0.3 | -0.3 | 2.0 |
| Limiter 6 GE, near the owner's | -2.1 | 0.70 | 3.0 | 9.5 | -1.1 | 0.6 | -3.5 | 3.5 |
| Limiter 6 GE, peak limiter as it opens | -1.7 | 0.80 | 4.3 | 8.3 | -0.9 | 0.8 | -2.8 | 4.7 |
| bx_limiter | -2.9 | 0.98 | 4.0 | 9.1 | -1.5 | 0.8 | -4.3 | 4.8 |
| bx_limiter True Peak, Classic | -2.7 | 1.10 | 3.6 | 8.7 | -2.1 | 0.7 | -5.7 | 4.7 |
| bx_limiter True Peak | -2.3 | 0.96 | 3.3 | 10.5 | -1.9 | 0.6 | -5.0 | 4.4 |
| bx_clipper | -1.5 | 0.51 | 3.5 | 17.4 | -0.9 | 0.6 | -3.9 | 3.8 |
| Kraftur, near the owner's | -0.9 | 1.47 | 5.0 | 11.8 | -0.9 | 2.1 | -2.4 | 4.6 |

Read plainly:

- **Pristine is ahead of every limiter here** by Edge and by Damage, at every push and on his song, and it is what he put first by ear.
- **At Light ours is level with Limiter 6 GE near the owner's, not ahead.** On his song Kit Limiter keeps more of the front, disturbs what stands by less and does as much damage; Limiter 6 GE moves the sound less. On made sounds at 7 dB Limiter 6 GE does less damage.
- **Carried is the one that bands change.** With its bands pushed as he had them, Kit Limiter carries 1.1 on his song, where no limiter of the others is under 8.
- **bx_clipper reads well** but for Carried, 17.4, which is the figure made from his word on a plain hard clip: the bass spoils the voice. It holds no true peak.
- **On a sub bass and little else,** 7 dB nearer, two gains need 2 dB more push than one.
- **Kraftur is meant to be heard,** so its figures say how much it does and not how well.

By the numbers of the proofs below: 6 passes. 7 does not as it opens, by 3 to 6 dB, and does with Auto release. 8 passes against Limiter 6 GE (what a kick's ducking adds is 25 to 29 dB down, and theirs 21 to 23) and not for Kit Ceiling against bx_limiter True Peak (27). 10 passes on his song and not on made sounds. 11 passes at Pristine and not at Light.

The song is one mix and the rest made sounds and a lent stretch. The figures agree with one ranking of his. Two gains have been heard by him alone, blind ("The owner hears two gains", below). It costs 0.4% of a core more than one gain: Kit Ceiling 2.4% and Kit Limiter 3.0, at 48 kHz.

### The owner hears two gains

2 January 2027, blind, his song at 96 kHz, two stretches of 14 seconds. Three files of each, two of them the same, at one loudness. He wrote his notes before the key was opened, and found the pairs by ear and then made sure of them by turning one over and adding it.

| | The pair | What he kept, and why |
|---|---|---|
| Brimful, the drums' push and pull | One gain | One gain, and hard to call it better: its bass is stronger and less distorted, its middle has more punch, and it may have less distortion on the voice. Two gains have the more open top |
| Brimful, the hottest part | Two gains | Two gains: stronger bass, and a little less distortion on the voice |
| Kit Limiter and Limiter 6 GE, the drums | Limiter 6 GE | Limiter 6 GE: stronger bass |
| The same two, the hottest part | Kit Limiter | Kit Limiter: stronger bass |

He first wrote the second one's pair down wrongly, and put it right once the key was open: what he had kept was two gains. Heard again elsewhere in the song, with the key open, the two gains are the more open. All four are strong, he says, and hard to tell apart, where earlier sets had clear winners.

- **One stretch each, both times.** Two gains against one, and Kit Limiter against Limiter 6 GE. So neither is ahead by his ear, and what decides it each time is the bass.
- **The bass's level does not say which he kept.** On the drums the two Brimfuls are within 0.1 dB of each other in every band from 20 to 110 Hz, and the one gain he kept bends each band of the bass more. Nor does edge, moved, damage or carried: all four have two gains ahead on both stretches.
- **A fault in the trial.** He kept the file that was there twice all four times, which is luck one time in sixteen. A set has as many of each from now on.

**Front and body.** Each strike of the low end was then looked at in parts, 35 to 160 Hz, against the mix. Two gains leave 0.2 dB more of its front (10 to 40 ms) than one on both stretches, and in the hottest part 0.2 dB less of its body (70 to 200 ms). It is small, and it does not say by itself which he kept. But it says what each has that the other has not, and there is a cause: the slow gain is held where it is while the sound is little else than bass, which is there for a held note, and the ring of a kick is taken for one.

**Both ways, tried.** The slow gain let back in 4 ms and not 10, and a sound taken for a held bass by what it has been over 200 ms and not 50:

| His song, pushed as his master is | Drive | Edge | Moved | Damage | Carried | Front, drums and hottest | Body, drums and hottest |
|---|---|---|---|---|---|---|---|
| One gain, 3 ms | 10.3 dB | -2.4 | 1.50 | 5.8 | 1.4 | -0.18, -0.20 | +0.04, +0.24 |
| Two gains, as they are | 10.5 | -1.4 | 1.37 | 5.0 | 1.1 | 0, 0 | 0, 0 |
| **Two gains, back in 4 ms** | 9.9 | -1.3 | 1.20 | 4.0 | 2.2 | +0.10, +0.02 | +0.07, +0.09 |
| The same, Link sides at nought | 9.7 | -1.3 | 1.09 | 3.4 | 2.8 | +0.14, +0.04 | +0.06, +0.08 |

On eight other pieces it moves less and does less damage than two gains as they are, every one of them, at 4 dB nearer the ceiling and at 7, for as much push or less; the ninth, and one of the eight at 7 dB, cannot be brought that near by any of these. A held 40 or 60 Hz is as clean as it was. What it costs: a held 100 Hz is bent 1 dB more, 60 Hz with 7 kHz stirs up 4 dB more (19 dB under the high tone for 23, which is what one gain had), and Carried is 1.1 dB more on his song. On the voice in the hottest part, while the bass is at its loudest, that comes to at most 0.8 dB more in any band from 300 Hz up, and it is still 1.4 to 3.1 dB cleaner than one gain from 800 Hz up. From 300 to 800 Hz it is the other way: there two gains, as they are or with this, add 3.6 dB more than one gain does, and why is not known. No code is changed: the owner hears it first.

**The bass line, and not the kick.** By the bass he means the line first and the kick only a little: a bass guitar held down hard, pressed and pumping. Front and body above are the kick's. So the line was followed by itself. The song's own bass is to hand on its own; the filter that takes it to where it stands in the mix was found, and then how much of it each file gives back every 2 ms, read over 80, in the gaps between the kicks. Above 300 Hz the rest of the song is 30 dB over it and nothing can be read.

| In the gaps | The drums, 35 to 130 Hz: level, strays, new beside it | The drums, 130 to 300 Hz | The hottest, 35 to 130 Hz | The hottest, 130 to 300 Hz |
|---|---|---|---|---|
| One gain | +0.29, 1.06, -21.7 | +0.38, 1.89, -8.7 | -0.99, 1.32, -20.9 | -0.76, 2.67, -8.5 |
| Two gains, as they are | +0.20, 1.09, -22.4 | +0.39, 1.65, -10.6 | -1.13, 1.34, -21.3 | -0.67, 2.11, -9.7 |
| Two gains, back in 4 ms | +0.29, 1.00, -22.7 | +0.43, 1.52, -10.4 | -1.12, 1.28, -21.5 | -0.71, 2.05, -9.8 |
| Kit Limiter | +1.00, 0.60, -24.4 | +0.85, 0.96, -11.7 | -0.23, 1.23, -22.3 | -0.26, 2.20, -9.8 |
| Limiter 6 GE | +0.84, 0.34, -24.6 | +0.51, 1.03, -11.6 | +0.29, 0.88, -22.4 | -0.18, 2.21, -8.3 |

- **The trial does the line no harm and a little good.** On the drums it gives it the level one gain did, steadier and cleaner than either. In the hottest part its level is as it was, 0.1 dB under one gain's, and it is steadier by a little.
- **Limiter 6 GE holds the line steadiest under 130 Hz,** on both stretches, and in the hottest part 0.5 dB louder than Kit Limiter does. How is under "What the slow gain follows", below.
- **No one figure has all four of his calls.** In the hottest part he kept the cleaner of each two from 130 to 300 Hz. On the drums that is level for one pair and against him for the other. Brimful's differences in level, 0.1 dB, are less than an ear is known to hear.
- **A hold that takes only the plainest bass for one** gives the line 0.05 dB more in the hottest part, and bends a held 100 Hz 9 dB more. Not kept.

**What Limiter 6 GE does with the bass.** He thought he heard it spread the bass to the sides under pressure, or else leave the sides alone, and said it might be neither. It is there, and it is both. From 25 to 70 Hz its sides are 6 dB louder than the mix's own on the drums and 7 in the hottest part, where Kit Limiter's are 2 and 1. About half of what is there is the middle's: its two sides are turned down by different amounts, 0.7 dB apart in the hottest part for our 0.15 to 0.3, and what parts them puts the middle's bass in the sides. The other half is the mix's own, turned up with the push and held down less. Kraftur has it too, 5 dB in the hottest part. It is still 28 dB under the middle, so how much of the size he hears is this is not known. Ours gets there by Link sides: at nought, with the trial above, the sides' bass is 3 to 5 dB over the mix's own.

A second set was made for him from these, each stretch with four files: one gain, two gains as they are, back in 4 ms, and that with Link sides at nought. He found it tough to call, and put them in this order, best first:

| | First | Second | Third | Fourth |
|---|---|---|---|---|
| The drums | Link sides at nought | One gain | Back in 4 ms | Two gains, as they are |
| The hottest part | Back in 4 ms | One gain | Two gains, as they are | Link sides at nought |

The trial came before two gains as they were both times, one gain was second both times, and looser sides were first once and last once. **It was not shipped.** His word on it was that this was settings being tuned and not an engine made better, and that what opens must not be fitted to one stretch of one song. A best value that changes with the music is a thing the engine has to hear for itself.

### What the slow gain follows

2 January 2027. Limiter 6 GE was played with one of its parts off at a time, and the bass line followed in each. It is not its bands, its Focus or its Mode that hold the line steady: with its peak limiter off altogether, and only the last stage left, the line under 130 Hz is steadier still (it strays 0.22 dB on the drums for 0.34, and 0.74 in the hottest part for 0.88). Then the gain itself was read, a quarter of a millisecond at a time:

| On the drums, one loudness | On average down | Over 1 dB down | Each dip, in the middle one | Nine in ten under |
|---|---|---|---|---|
| Limiter 6 GE, last stage alone | 0.11 dB | 4% of the time | 1.3 ms | 3.0 ms |
| Kit Ceiling, two gains as they were | 0.60 | 20% | 3.3 | 10.2 |

It lets go at once. Ours had the slow gain take half of every strike, look for it over 1.3 ms and be 10 ms coming back, and the bass under each strike went down and up with it. But a gain that quick bends whatever is held: a 60 Hz tone 6 dB over comes out of theirs with what is new 15 dB under it, where ours has 45.

So the slow gain now follows what a slow gain is for. What is under 220 Hz is taken by itself, and it takes what that is over by, and what has been over without a break for a tenth of a second. A strike on top is none of its business, and the quick one has all of it. No number in this was chosen by listening to, or measuring, any song: 220 Hz, a tenth of a second and 10 ms are what they were.

| At one loudness | Push | Front | Moved | Damage | Carried |
|---|---|---|---|---|---|
| Nine pieces, 4 dB nearer, before | 7.2 dB | -1.6 | 0.67 | 3.6 | 6.8 |
| now | 6.9 | -1.4 | 0.54 | 3.2 | 8.2 |
| The same, 7 dB nearer, before | 14.0 | -3.3 | 1.58 | 9.1 | 3.6 |
| now | 13.2 | -3.4 | 1.32 | 7.8 | 6.1 |
| His song in Brimful, as his master is pushed, before | 10.5 | -1.4 | 1.37 | 5.0 | 1.1 |
| now | 9.3 | -1.0 | 0.95 | 3.1 | 4.2 |

- **Damage and moved are less on every one of the nine,** at both pushes, and no piece needs more push. A sub bass and little else, 7 dB nearer, needs 7.8 dB where it needed 10.3 and has less than half the damage.
- **The bass line** on the drums strays 0.27 dB in Kit Ceiling where it strayed 0.51, level with Limiter 6 GE's own; in the hottest part 0.99 for 1.03, which is still behind its 0.88.
- **Carried is more, and here it is the quiet that changed.** It sets what is new in the loud moments against what is new in the quiet ones. On his song and six others, in five bands from 300 Hz up, the loud tenth of the moments has within 1.2 dB of what it had, more in some and less in others, and the quiet half has up to 8 dB less.
- **What it costs.** A held bass is bent a little more: 60 Hz 6 dB over has 41 dB under it where it had 45, and 100 Hz 31 for 32. 60 Hz with 7 kHz stirs up 18 dB under the high tone for 23, which is what one gain had. On one made mix the front of a strike is 0.96 dB better than by one gain at one loudness, where it was 1.04. A strike on one side alone, with no bass in it, moves the picture as far as Link strikes lets it and not half as far; on his song the sides part less than they did, all the same.
- **Tried and left:** the slow gain following the bass but remembering everything, which did nearly nothing; and no memory of what is over all the time, which bends a held chord.

Nobody has heard it yet.

### The busses sent to it

Asked for by the owner on 2 January 2027: the sidechains Hindsight takes, the bass and the drums sent from their busses and found in the mix, given to this limiter. Measured first, on the same minute of their song with their own raw busses, at 48 kHz. The two were found by `next_fitted`, and what goes over was taken from one part ahead of Kit Limiter by a quick gain that looks 2 ms ahead, down to so many dB over where the ceiling would be, and the whole then brought to one loudness. The figure is damage as heard (`kit_dsp::heard`, in thousandths; less is better).

| What takes it first | -7 LUFS, 3 dB over | -7, level with it | -5.5 LUFS, 3 dB over | -5.5, 1.5 dB over |
|---|---|---|---|---|
| Nothing: as it opens | 0.57 | 0.57 | 3.08 | 3.08 |
| The drums as found | 0.58 | 1.03 | 3.35 | |
| The bass as found | 0.55 | 0.39 | 2.74 | 2.45 |
| Both as found | 0.56 | 0.61 | 2.89 | |
| The mix's own low end, under 250 Hz | 0.55 | 0.36 | 2.67 | 2.27 |
| Low pushed 2 dB with Hold, nothing sent | | | 2.48 | 2.48 |

So knowing the bass from the kick is worth something against the settings it opens with, and nothing against the low end as a whole, which needs nothing sent: the plain split does better at each depth, and the limiter's own low push does as well. That is what the first look found in December with a clipper, and it holds with this engine. Taking the hits alone is worse: it costs the hits and hardly spares the bass, which goes down by 0.31 dB under a hit where it went down by 0.42. Since the slow gain follows the bass by itself there is little left there to win. No side input was added to Brimful or Kit Limiter. What the busses are good for is what Hindsight does with them after a limiter: giving a bus back what was taken, with a ceiling after it.

One song, two loudnesses, one way of taking it, and no ear. What it did turn up is that a quick gain on the low end alone, ahead of the ceiling, did 26% less damage than the settings it opens with on this song, and it is in no setting yet. It moves the tone by 0.77 dB where the other moves it 0.65. To be tried on the other nine pieces before anything is made of it.

### Learned for a mark

`kit::aim` (`docs/decisions/0031-settings-learned-once.md`). On the ten recordings at the five marks, Brimful came out at the loudness asked for in 48 of 50; the two it stopped short in were a drum kit alone, at Gentle and Even, by 0.8 dB. It took a way other than the settings it opens with in 13, for up to 17% less damage, and never did more damage than those. In 37 it moved Input alone. Between 6 and 25 seconds each, four at once.

The best settings do differ from piece to piece: on a grid of them, 4 dB of low push with Hold beat the settings it opens with on 5 of 8 pieces brought up by 4 dB, and was much worse on one. That is why it is learned for each song and is no default.

## The proofs

Run at 44.1, 48, 88.2, 96 and 192 kHz and at blocks of 1, 17, 64, 512 and 4096 samples and of changing size. Where a line says "the leaders", that is their own plugins measured here on the same sounds, which was done on 31 December 2026 for those that are installed ("Beside the others", below).

| | Test | Passes when |
|---|---|---|
| 1 | The ceiling, true peak. Tones whose samples sit at full scale and whose peaks do not (a quarter of the rate at 45 degrees is 3 dB over, a sixth at 90 is 1.25, an eighth at 67 is 0.69), a signal built to peak 6 dB over its samples, square waves, clipped noise, sweeps near the top, mixes driven 24 dB | Nothing over the ceiling on a meter oversampled 32 times, nor on the standard one |
| 2 | The ceiling, by the sample, true peak off | Nothing over; the last clamp never acts |
| 3 | Under the threshold it does nothing | The difference from the delayed input is 140 dB down or more (120 with linear phase bands) |
| 4 | The delay it reports | Is the delay measured, to the sample, in every mode and after every change of mode |
| 5 | The size of the block | Makes no difference, to 140 dB down |
| 6 | Distortion in the bass: 20 to 100 Hz and 1 kHz, at 3, 6 and 10 dB of reduction | Reported; at 40 Hz and 6 dB, under the best of the leaders |
| 7 | Two tones together (60 Hz with 7 kHz; 19 with 20 kHz) at 6 dB | No worse than the leaders |
| 8 | What a kick's ducking adds within 200 Hz of a steady 1 kHz tone | No more than the leaders |
| 9 | The clipper's aliasing, a sweep 6 dB into it | 100 dB down rendering, 80 playing |
| 10 | What is left of a drum's strike at the same loudness: the first 10 ms against the next 100 | As much as the leaders or more |
| 11 | Loudness reached at the same measured damage | As loud as the best leader or louder |
| 12 | The tone shifting, by third of an octave, at 6 dB | Within 0.5 dB with the bands held together |
| 13 | The picture between the speakers | The balance of the sides moves 0.2 dB or less fully linked |
| 14 | The ceiling with middle and side in use | As 1 and 2, on left and right |
| 15 | After a codec (AAC, Opus, MP3) | Reported, with the ceiling advised |
| 16 | Silence, next to silence, and numbers that are not numbers | No cost over 1.5 times the usual, silence out, nothing spreads |
| 17 | The audio thread | No allocation, lock or wait |
| 18 | Cost | Measured in every mode |

Transients have their own table of proofs in `docs/transients.md`.

## Ceilings to advise

-1 dB true peak for streaming (EBU R128; AES TD1008), and -2 for a master louder than -14 LUFS, which is Spotify's own advice. Neither is a promise about what a codec does: one set of measurements in 2026 found a master near -2 dB true peak coming out of AAC at +2.9. That is why Stage 5 has a preview and no claim.

## What is not taken, and why

- **Scoring several candidate gains against a model of masking and picking the best** is iZotope's (US 9,225,310 B1, filed 2013, so to about November 2033). Stage 5 poses one problem with one best answer, which is a different thing and is published.
- **Hold is taken, and is not ours.** Giving each band of a multiband compressor back its long-term level by a slow gain is Earl Vickers's spectral balance compensation (AES 129th Convention, 2010, paper 8211), patented as US 8,634,578 by STMicroelectronics. The patent's record shows its 12th-year fee unpaid and the patent lapsed from 21 January 2026, and its divisional US 9,673,770 lapsed on 6 June 2025; the divisional between them was abandoned. So it is used here as published, with his name on it. Not a lawyer's opinion.
- **Eventide's and Fraunhofer's ways of splitting**, as `docs/transients.md` says.
- **A neural limiter.** None has been shown to beat a classical one at matched loudness, and none can promise a ceiling.
- **Making a mix louder as the aim.** The listening tests there are found no clear preference for less compression, and found heavy limiting harmful whether loudness was matched or not. The aim is the least that can be heard for each decibel taken off the peak.

Free to use, by their dates: looking ahead (1984), the smoother that cannot overshoot (2002), true peak detection by the standard, the antiderivative method (2016), and two stages as a design. None of this is a lawyer's opinion, and nobody has searched the patents of Waves, TC Electronic, Weiss or Slate.

## Not verified

- The ceiling and the ridden bands in a plugin, in a host, or by ear past the one minute: only the kit's tests and the same minute run through both in a row.
- The ceiling against Pro-L 2, Limitless, Ozone or Uni-L on the same sounds: they are not installed here, and the figures for theirs are their makers' words.
- The ridden bands on any mix but the owner's one. Their speeds, how far, and the shifts that set the marks are his settings and one sketch's.
- The measure of what is heard against any listening, or against PEAQ or Rnonlin on the same sounds. Its spreading, its margin and its floor are from memory. The papers it leans on were read as abstracts.
- What Kraftur does inside. Only its manual, its changelog and one minute of one mix through it at the owner's settings, written down above. Nothing of its method is known or taken; what is measured is what it did to that minute.
- Where the -1.1 dBFS ceiling of the print "with Kraftur added" comes from, as said above.
- The figures on the owner's mix are of the middle of the two sides only. A peak is a matter of each side, and the sides were not measured apart.
- The under-reading figures above are worked out from the standard's own formula, not measured.
- The codec figures are one author's, on FFmpeg's limiter, not on any product.
- Not read at all: Waves L2 and L3, PSP Xenon, Voxengo Elephant, Leapwing LimitOne, sonible smart:limit, bx_limiter True Peak, StandardCLIP, Gold Clip and others. Each is a gap in the register until its manual is read.
- Not read first-hand: Giannoulis, Massberg and Reiss on compressor design, Lemire's sliding minimum, PEAQ and the other measures of damage, polyBLAMP.
- Which measure of damage agrees with trained ears on limiters. Nothing found says. The kit's own listening tests have to.
- Two gains by anybody's ear, and in a host.

## What only listening settles

The shape of the smoothing, how far the fast stage should be linked as it comes, how much the clipper should take before the limiter for each kind of music, how many bands, whether linear phase bands can be heard ringing before drums, and whether sending strikes to the clipper beats giving them their own lookahead. By the usual method (ITU-R BS.1534): trained listeners, every version matched in loudness to a tenth of a unit and in true peak, the leaders in the set, at 3, 6 and 10 dB of reduction.

## Sources

- Tan, Moore, Zacharov and Mattila, "Predicting the Perceived Quality of Nonlinearly Distorted Music and Speech Signals", 2004: https://aes2.org/publications/elibrary-page/?id=13013 (abstract only read)
- ITU-R BS.1387, the PEAQ standard: https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1387-2-202305-I!!MSW-E.docx (contents only read)
- Defraene and others, on clipping and PEAQ against listeners, 2016: https://lirias.kuleuven.be/retrieve/397176 (summary only read)
- Rnonlin on loudspeakers: https://core.ac.uk/download/43257859.pdf (abstract only read)
- Soundtheory Kraftur 1.2 Operation Manual (revision 1.1, 31 July 2025) and the Kraftur changelog to 1.2.6, given by the owner.
- TDR Limiter 6 GE manual, Tokyo Dawn's knowledge base, as printed by the owner: https://docs.tokyodawn.net/limiter-6-ge-manual/ Read by character recognition from the print, so a word here or there may have been misread.
- Both plugins' settings on the owner's mix, from his screenshot.
- FabFilter Pro-L 2 manual: https://www.fabfilter.com/downloads/pdf/help/ffprol2-manual.pdf
- FabFilter on oversampling and true peaks: https://www.fabfilter.com/help/pro-l/using/oversampling
- DMG Limitless manual: https://dmgaudio.com/dl/DMGAudio_Limitless_Manual.pdf
- iZotope, inside Ozone 12: https://www.izotope.com/en/learn/inside-ozone-12
- Newfangled Elevate: https://www.newfangledaudio.com/elevate
- Tone Projects Uni-L manual: https://www.toneprojects.com/download/Tone_Projects_Uni-L_Manual.pdf
- Weiss DS1-MK3: https://weiss.ch/products/pro-audio/ds1-mk3/
- TDR Limiter 6 GE manual: https://docs.tokyodawn.net/limiter-6-ge-manual/
- Hämäläinen, "Smoothing of the Control Signal Without Clipped Output in Digital Peak Limiters", DAFx-02: https://users.aalto.fi/~hamalap5/dafx2002/dafx_hamalainen.pdf
- FabFilter on how far two true peak meters may disagree: https://fabfilter.com/forum/3097/is-pro-l2-truly-true-peak?replies=5
- Nielsen and Lund on levels over full scale, AES 109th: https://service-tcgroup.tcelectronic.com/media/Level_paper_AES109.pdf
- AES TD1008 on loudness for streaming: https://aes.org/wp-content/uploads/2026/10/20210924_TD1008_v3.13.pdf
- True peak after encoding, measured: https://www.lukaswojcik.com/blog/en/music-production/true-peak-after-encoding-aac-mp3-ogg-vorbis-opus-measured/
- Clipper against limiter, measured: https://www.lukaswojcik.com/blog/en/music-production/clipper-vs-limiter-aliasing-true-peak-encoding-measured/
- Parker, Zavalishin and Le Bivic, antiderivative antialiasing, DAFx-16: https://dafx.de/paper-archive/2016/dafxpapers/20-DAFx-16_paper_41-PN.pdf
- Bilbao, Esqueda, Parker and Välimäki, the same at higher orders: https://aaltodoc.aalto.fi/server/api/core/bitstreams/e4bf0f6f-cf73-4311-bd9f-69c0f484064d/content
- Holters on what the method costs in delay and top, DAFx-19: https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2020/10/DAFx2019_paper_4.pdf
- Vickers, "The Non-Flat and Continually Changing Frequency Response of Multiband Compressors", AES 129th Convention, 2010: https://aes2.org/publications/elibrary-page/?id=15633 (abstract only read)
- US 8,634,578 and its legal events (lapsed 21 January 2026): https://patents.google.com/patent/US8634578B2/en; US 9,673,770 (lapsed 6 June 2025): https://patents.google.com/patent/US9673770
- Defraene and others, clipping as a convex problem, 2012: https://ftp.esat.kuleuven.be/pub/stadius/vanwaterschoot/abstracts/11-127.html (the abstract)
- iZotope's patent, US 9,225,310 B1: https://patents.google.com/patent/US9225310B1/en
- Hjortkjaer and Walther-Hansen on preference and compression: https://www.researchgate.net/publication/289961544_Factors_influencing_listener_preference_for_dynamic_range_compression
