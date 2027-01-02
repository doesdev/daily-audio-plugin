# Transients

A sound is partly things starting and partly things going on. A drum is nearly all start; an organ note is nearly all going on; most music is both at once. A tool that can tell the two apart can treat them apart: a limiter can let a strike through to its clipper and ride the rest gently, an equaliser can brighten the strikes and leave the notes, a reverb can keep the strikes dry.

The owner asked for this on 7 December 2026, as the piece of the kit that goes in before the limiter (`docs/limiter.md`): every limiter at the top of the field steers by where the transients are, so reading them a little better than the leaders is a lever on everything the limiter does. This is what the leaders ship, what the research offers, what is built so far, what it was measured to do, and where it is under.

## What is built, and what is not

**Built: the reading.** `kit_dsp::Transients` says, at every sample and with no delay, how strongly each of twenty bands of pitch is striking, and how much of the whole sound is.

**Built: the split.** `kit_dsp::TransientSplit` gives the strikes and the rest as two sounds, 1 to 5 ms late, that sum to the sound exactly. Before it splits anything it takes out of the sound what could have been foretold from what the sound was doing: the notes already sounding. That is this project's own step. On the sounds the tests make, and on recorded piano notes, it is why a split 4 ms late does what the best published one does with the whole file in hand, and on some does more. On a dense recording it does nothing, and in a mix that has been pushed it can do harm: "What it does to played sound, and to a pushed mix" below is the plain account.

**Built, for the tests only: the reference.** The best published split, run on the same sounds: the number to beat.

**Built, for the tests only: the measure on played sound.** The drums of a recording and the rest of it, each followed through the split and through the reference, as recorded and pushed into a limiter. No recording is kept here.

**Built: a key.** `TransientSplit::next_keyed` takes a second sound that says where the strikes are, in one of two kinds (`TransientKey`). It is for whoever wants the best there is and has the drums to hand: with them as a key that is within the mix, 11 dB of a hit comes out of the dense recording with none of the rest, where the mix alone gives 3 dB and brings 18. "A key" below.

**Not built:** a foretelling that holds when the mix has been pushed, one that learns a note in less than a fifth of a second, one that keeps up with a note that moves, and a way to tell a new note from a burst of noise. Those are steps 6 to 8 below.

Neither is a tool in `scripts/benchmarks.js`'s `TOOLS` yet. They become one when they have settings a plugin takes and a face on the page; the face is drawn on the design canvas first.

## What the leaders do

| Who | What it does | What it costs |
|---|---|---|
| SPL Transient Designer | One fast and one slow follower on the whole sound; their difference turns a gain. No threshold, so it works at any level | No delay. One band |
| Eventide SplitEQ, Physion | A true split into two sounds that sum to the input. Peaks of the spectrum that hold still from frame to frame are tonal; the rest is transient. Patented | 3,592 samples at 44.1 and 48 kHz, about 75 to 82 ms. Eventide's own guide says it is not for playing through |
| oeksound spiff | Gain worked out in the spectrum, frame by frame, cutting or boosting what is striking | 4,288 to 5,056 samples at 48 kHz in one review's measurement |
| Newfangled Punctuate, Elevate | 26 bands spaced on the mel scale, a shaper on each, with a control for how far the bands move together | Not published |
| iZotope Ozone 12 | A transient and sustain mode in most modules, method not published; in its limiter, strikes are emphasised before limiting and linked across the sides apart from the rest | Not published |
| Tone Projects Uni-L | Reads transients to steer a limiter: a strike can have its own lookahead, or be sent to the clipper. The sound itself is never split | The limiter's own lookahead |

Two things stand out. Nobody publishes a measurement of how well their split works: every claim found is a maker's or a reviewer's word. And the two true splits cost 75 ms and more, which rules them out while playing. Limiters, which cannot wait that long, split only what steers them.

## What the research offers

- **The difference of two followers**, in decibels and in each band of pitch: no delay, and the same answer at any level. This is the reading.
- **Detectors from codecs.** Opus decides in a few milliseconds whether a frame holds a strike, so it can switch to short blocks and keep the strike from smearing backward. Its thresholds are in its source.
- **Median filtering of the spectrum** (Fitzgerald, 2010; Driedger, Müller and Disch, 2014): what lasts along time is a note, what spans pitch at one moment is a strike. Simple, and public.
- **Sines, transients and noise by soft masks at two resolutions** (Fierro and Välimäki, 2023): the best that has been put to a blind test, and the one that gained most on transients. It works on a whole file, with windows of 185 ms and 11 ms, and its authors say it struggles with vibrato.
- **Neural separators** part drums from the rest of a mix, not strikes from notes, leave audible bleed, do not sum back to the input, and are too heavy for the audio thread. Not used.

What the ear forgives sets the budget. A sound hides what comes up to about 20 ms before it, and as little as 1.5 ms before a click; it hides what follows it for 100 to 200 ms. So the error that is heard is a strike's energy arriving early. Errors just after a strike are well covered.

## The plan

One reading and one split, at four costs in delay. In every one the rest is the delayed input less the strikes, so the two sum back to the input exactly, by construction and not by the luck of the windows.

| Step | What | Delay | State |
|---|---|---|---|
| 1 | The reading: each band's strength and the whole's, with the tests and the made sounds that prove it | None | Built |
| 2 | A split by band: each band's strikes are a share of the band, the rest is the input less those | 1 to 5 ms | Built |
| 3 | The offline reference: the two-resolution soft masks, to measure every quicker split against | A file | Built, for the tests |
| 4 | Foretelling: what the sound was already doing is carried on and taken out before the split, so a strike is parted from what is new and not from the whole | None added | Built |
| 5 | The measure on played sound: the drums of a recording and the rest of it followed through the split, as recorded and pushed into a limiter | | Built, for the tests: two recordings, four sets laid together, the owner's finished mix and 23 bands |
| 6 | A foretelling that does not put into the rest what the sound does not hold, and that holds in a pushed mix: what was foretold is fitted to the sound before it is taken off | None added | Next. Both parts are now bounded by the sound around them, so the fault found on a finished mix cannot raise a peak. Three tries at the fit: two not kept, a third (learning how the bed answers a strike) kept on a branch until it holds on a busy mix. Built beside them on 8 December: the foretelling is used only so far as it has been accounting for the sound, nothing is learned from what has only just begun, and a note carried through striking that does not stop fades. That made it safe on 23 bands; it did not make it fit a pushed mix |
| 7 | A foretelling that learns a note in a few hundredths of a second and keeps up with one that moves | None added | Tried outside the kit, not built |
| 8 | Telling a new note from a burst of noise; the leaders' own splits on the same sounds; a listening test | | |
| 9 | Keys fitted to the mix: a bus sent to a side input, found in the mix as it sits there after whatever was done to it | The split's | Built for two keys, measured on the owner's song. A key's lag is found, and made up for where the key is ahead. The kit gives a plugin a second side input. Closed on 8 December as far as the kit goes: what is left is a plugin that takes the keys, tried in a host, and what is listed under "A key fitted to the mix" as not built |

Step 4 was to have been a split by soft masks in the spectrum, 10 to 25 ms late: the published way, made to fit a shorter wait. It was set aside on the owner's word of 7 December, that the aim is to go past what is published and not to fit it into less time. Waiting to see what comes next is the one thing every published split does, and the one thing a limiter cannot afford. Looking back costs nothing. So step 4 looks back.

## How the reading works

**Twenty bands, spaced as the ear's are, but not at the bottom.** From 40 Hz to 16 kHz, a little under two of the ear's own bands apart (Glasberg and Moore's scale) and as wide as they are apart, so neighbours meet half way down. The ear's bands are 30 Hz wide at the bottom, and a band that narrow takes 15 ms to say anything has happened in it, too long to wait for a kick. So under 327 Hz the bands are 114 Hz apart and as wide, as the mel scale's are: a strike low down is read twice as soon, for telling one bass note from the next no better.

**Two filters in a row to a band.** Each is a state variable filter, which has no ringing before a sound, only after. Linear phase filters would ring before every strike, and that is the one error the ear does not forgive. One filter alone lets a loud note far below a band leak into it only 6 dB an octave down; with two it is 12, and a click over a tone two octaves under it is then read as the click and not as half the tone.

**Power with no ripple.** A follower on a filter's output has to smooth away the wave itself before it can see the level, and that smoothing is delay. The state variable filter gives three outputs a quarter turn apart, and the band output squared less the low times the high is a steady tone's power exactly, with no ripple at all. So nothing has to be smoothed but the sound's own unsteadiness.

**A quick reading and a slow one.** Each band's power is read twice: quickly, over three of the band's own wobbles (a band of noise wobbles at the pace of its width, so a narrow low band is read more slowly than a wide high one: 13 ms at the bottom, 6 ms at 1 kHz, under half a millisecond at the top), and slowly, eight times as long, following the quick one. A band is striking when its quick reading stands over the slow one. The two are compared as a ratio, so the same sound 40 dB down reads the same.

**What a neighbour has lost is not new.** A note that slides, bends or sweeps from one band into the next is the same note going on. So a band is held against what it held a moment ago and what its neighbours have lost since: the band a note arrives in gains what the band it left has lost, and nothing strikes. A strike beside a loud steady note is still a strike, since the note has lost nothing. (The first version held each band against the most its neighbours held. That kept sliding notes quiet, and also hid a kick over a bass note 7 dB under it.) What a neighbour lost does not count if the neighbour was itself striking: a click reaches the high bands first and leaves them first, and the bands under it are not catching a note that slid down to them.

**What cannot be heard beside the rest does not count.** A band whose power is a millionth of the whole sound's is treated as silent, however far it stands over itself.

**Both sides as one.** Each band's power is the left's and the right's together, so a strike on one side reads as it would in the middle and the reading cannot pull the two sides apart.

**Sensitivity** is how far the quick reading must stand over the slow one to start counting: 5.4 dB as it comes, from 24 dB at its dullest to 1.2 dB at its keenest. As far again and it counts in full.

**Length** is how long a strike's reading takes to fall away once the sound stops rising: 15 ms at 1 kHz as it comes, longer low down and shorter high up (46 ms at 40 Hz, 6 ms at 16 kHz), since a kick's strike lasts longer than a hat's. Tilt sets how much longer.

**What comes out.** For each band, a strength from 0 to 1. For the whole, `share`, how much of the sound's power is in bands that are striking, and `most`, the most any band is. No delay is reported because there is none.

## How the foretelling works

**A note carries on.** A note that has been sounding goes on sounding, and what it will be a few hundredths of a second from now can be worked out from what it has been. A strike cannot be: nothing before it says it is coming. So the sound, less what was foretold of it, is the strike and whatever else is new, with the notes that were there taken out, however loud they are and whatever their pitch. A share of a band cannot do that: it takes the note along with the strike, or leaves some of the strike behind with the note. This takes the note out from under the strike, at the same pitch.

**It costs no delay.** A split that waits to see what comes next pays for every millisecond. One that foretells from what has been pays nothing, and may look back as far as it likes. What is foretold for a sample is ready before the sample arrives.

**How.** The sound is cut into frames of 43 ms, half laid over each other, and each frame into bins of pitch 23 Hz apart. A steady note turns each bin it is in by the same angle from frame to frame, so the bin three hops on is the bin now, turned. How each bin turns is learned from the frames gone by, as so much of the frame three hops back and so much of the one before it as would best have foretold them: two, because a bin often holds two notes, or a low note and its own image, turning at different paces. The frames foretold are put back together into sound.

**Noise is not foretold.** Frames three hops apart share no sound, so noise in one goes with nothing in the other, nothing is learned of it and nothing foretold. It stays in what is new, as it should.

**It is trusted only so far as it has been right.** Little is not nothing: the sums always fit a little of noise by chance, and that little, taken off, was 0.6 dB added to the noise. So beside the sums each bin keeps how strong the frames it learned from were, and so how much of them the sums account for. Two unknowns fit two frames of anything, so two over the number of frames the sums are really over is chance, and is taken off first. Where what is left is under half, nothing is foretold in that bin; from four fifths up, all of it. A held note accounts for all but a hundredth and is foretold as before. Noise is now left to within 0.2 dB, and a note that will not hold still is left alone, not foretold a little and wrongly.

**Nothing is learned from what has only just begun.** A frame far louder than the frames it would be foretold from is something starting: there was nothing to foretell it from, and whatever fits it is chance. Such a frame once taught the sums a fit of exactly one frame, and for a tenth of a second the foretelling made 4.5 dB more of a noise that had just begun, and 5.7 dB more of a note. A frame is now learned from only so far as there was something to foretell it from. Nothing is made of either any more (0.3 dB and 0.0), and the note is foretold from 0.19 s in, as it was.

**A strike is not learned from.** While a band is striking, its bins are not learned from, and the frame is taken to be what was foretold for it and not what it was. So a note under a strike is carried through the strike from what it was before, and the strike does not teach the foretelling anything.

**But not for ever.** Carried through striking that does not stop, a note is foretold from its own foretelling and nothing else. On one of 23 bands, pushed 12 dB into a limiter, where something is striking nearly all the time, that ran away: the strikes held 22.6 dB more of everything but the drums than there was of it. So a band that has struck in more than four frames in a row, a twelfth of a second and longer than a strike lasts, has what is carried halved each frame after. The same band now has 24.9 dB less of the rest in its strikes than there is of it.

**Three hops ahead, not two.** Two would foretell less far and so better, but the work for a frame would then all fall on one sample. Three leaves a hop to do it in, and it is dealt out evenly over the hop's samples.

**It is an old idea.** That a steady sound is one that can be foretold and a transient one that cannot is in Daudet's review of 2005; foretelling each bin from the frames before it is how onsets have been found since 2004; taking out what a delayed copy of a sound foretells is the adaptive line enhancer of 1975. Putting them together this way, ahead of a split by band, with the frames made ready before their time, was not found published in one search for it. That is not a claim that nobody has done it.

## How the split works

**Two readings.** One of the sound itself, which says whether anything is striking and how surely. One of what is new, the sound less what was foretold, which says where the strike is and how much of each band it is. What is new is not trusted to say that something is striking: what is left of a note that is still being learned wobbles, and a wobble is not a strike. But while the sound itself is striking, what is new sees the strike in bands where the sound shows only the note it fell on.

**Bands made by smoothing.** What is new is smoothed a little, then that is smoothed more, and so on down nine or ten rungs. The top band is the sound less its first smoothing; each band under it is one smoothing less the next; the lowest is the last smoothing. Added up they are what went in, whatever the smoothings are.

**Smoothing by running means.** Each rung is two running means of what the rung above let through. A running mean has no ringing at all, before or after: a click comes out as one smooth bump. A few in a row are near enough a Gaussian, which of all smoothings spreads a sound least in time for how sharply it parts pitch. That is why a few milliseconds reach as low as they do: within 5 ms the lowest crossover is at 211 Hz, where a steep linear phase filter no longer than that takes some 650 Hz to get from passing to stopping. What it gives up is steepness: each band is two octaves wide at its skirts. With the notes taken out first, that matters far less than it did.

**How much of a band is the strike.** The reading of what is new keeps what each band held as its strike began, and the strike's share of the band is how far the band's power now stands over that: all of it over silence, two thirds when the strike has twice the power of something already there. A hit that dies away takes its share down with it. One that does not is let go when its reading's length runs out.

**And each band is looked at as it waits.** A reading has to take in a few of a band's wobbles before it can say how much of the band is new, and a hit is loudest before it has. But a crossover high up is done with the sound some milliseconds before the lowest one is, and what it let through waits for that one. So the split's own bands are watched there, a millisecond at a time, and the share is open in full when the hit leaves. A band's share is how sure the reading is that anything is striking (half sure is enough), times how much of the band stands over twice what it held. Whichever of the two ways sees more of a strike in a band is believed. This second way cannot tell a strike from a wobble and does not try: without the reading's word it put pink noise in the strikes at 18 to 21 dB under itself, and with it under 40, which is where the reading alone has it. It is for a sound with no key. A key's strikes are its own.

**The rest is the sound less the strikes.** The strikes are made from what is new. The rest is the sound itself, as late, less the strikes. So the two sum to the sound exactly, whatever was foretold and however well.

**A strike follows its note.** A kick's pitch falls through the bands as it rings. A band the note slides into from a striking neighbour is part of the same strike.

**Bands open early.** The reading takes a moment to notice a strike, the longer the lower the band, and each band's own smoothing has spread the strike a little ahead of itself. So each band is open in full before the reading says so, by as long as the reading is late, as far as the split's own wait allows, and opens gradually before that. What is let through early is only what was new in a band about to strike. The shares are smoothed at a steady cost: the most of the last few, then the mean of that.

**Both sides alike.** One share for each band, applied to left and right, and one foretelling learned from both, so each part keeps the sound where it was between the sides.

**The wait.** `TransientSplit::new(rate, within_ms)` fits as many rungs as the wait allows: 7 bands in 0.8 ms, 8 in 1.4 ms and 10 in 4.2 ms at 48 kHz, and about the same at other rates.

## What the reading was measured to do

All of this is on sounds made by the tests, each the same every time. Print it with `cargo test --release -p kit-dsp what_the_transients_read -- --ignored --nocapture`. The tests hold it to the plain ones; the rest is here so nobody has to take the tests' word for the margins.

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

A hit of noise over steady noise at the same pitch, forty tries each, by how far the hit stands over the bed. The hits begin at once, which flatters the timing; how many are found is the fairer number.

| Over the bed | Found, of 40, from 80 Hz to 10 kHz | Late at the middle |
|---|---|---|
| 6 dB | 19 to 25 | 1.0 to 1.4 ms |
| 10 dB | 40 | 0.5 ms |
| 15 dB | 40 | 0.2 to 0.3 ms |
| 25 dB | 40 | 0.1 ms |

Kicks, snares and hats dropped at 475 known places on a chord and hiss, over two minutes, counted as found within 25 ms:

| The hits | Found | Claimed | Score (F) |
|---|---|---|---|
| All at full level | 475 | 475 | 1.000 |
| Each as much as 20 dB down | 309 | 309 | 0.788 |
| Each as much as 30 dB down | 206 | 206 | 0.605 |

The best plain detector that Böck and others measured working as the sound arrives scored 0.803, on recordings of real music. The score here is on made sounds and is not the same test: the made sounds are easier, and say so. What the table does show is that it claims nothing that is not there, and that what it misses is quiet hits near the level of the hiss they sit in.

**What `most` does not say.** A note that fades in over a tenth of a second in a band that was empty reads as a strike in that band, in full, 12 ms in: against nothing, anything is a rise. It is a strike of almost no power, and `share` and the split say so (below). `most` alone does not, and nothing should steer by it alone.

How quick the quick reading is, and the least rise that counts, were tried several ways against noise. Over two wobbles and 4.9 dB it found 39 of 40 hits that stand 6 dB over their bed, and 4 to 8 false strikes a minute in noise. Over three wobbles and 5.4 dB it finds 19 to 25 and none false in two minutes of each noise. That is where it is set; keener is one turn of Sensitivity away.

## What the split was measured to do, beside the reference

Print it with `cargo test --release -p kit-dsp what_the_split_does -- --ignored --nocapture`, and the reference's with `what_the_reference_does`. `FORETELL=0` before the first prints it without the foretelling.

Each figure follows one thing of a mixture through a split exactly: the shares the split worked out for the mixture are applied to that thing alone. "Left" is how much of a hit is not in the strikes, and "come with it" how much of what was under it is, both as power in decibels against the thing itself. The kit's split is within 5 ms at 48 kHz, 4.2 ms late, at a length of 15 ms unless it says otherwise.

The reference is `kit/dsp/src/transient_reference.rs`: Fierro and Välimäki's split into sines, transients and noise, in the tests only. Hann windows of 8192 and then 512 samples (171 and 11 ms at 48 kHz), a hop of an eighth, medians over 200 ms and 500 Hz, and the soft bounds of their paper. It has the whole sound and looks nearly 200 ms ahead. It is written from the paper and from the numbers the authors give for their own program; it has not been checked against their code. Its tests hold it to what the paper says of it.

| What every split here must do | The kit's split |
|---|---|
| The two parts against the sound, at four rates | The same to 140 dB under full |
| The delay it reports | The delay measured, to the sample |
| A steady tone, vibrato, tremolo, a sweep | All in the rest: the strikes are silent |
| The same sound 40 dB down | Each part the same within 0.1 dB |
| A sound twice as loud on the left | Each part twice as loud on the left, to a millionth |

| A strike over something: left, and come with it | Without foretelling | The kit's split, 4.2 ms late | The reference, a whole file |
|---|---|---|---|
| A burst at 6 kHz on a 440 Hz tone | -22, -24 dB | -31, -104 dB | -45, -82 dB |
| A burst at 1.5 kHz on the same | -16, -16 dB | -36, -103 dB | -38, -59 dB |
| One sample at full on the same | -14, -26 dB | -74, -103 dB | -34, -73 dB |
| A hat 25 dB under a bass note, its first 5 ms | -15.5, -81 dB | -20, -102 dB | -49, -125 dB |
| A kick over a bass note in its own band, 30 ms | -5.5, -7 dB | -25.5, -68 dB | -2.5, -32 dB |
| Hits on a chord: the chord come with them | -22 dB | -42 dB | -32.5 dB |
| The same: left of a kick's, a snare's, a hat's first 10 ms | -11, -8.5, -7 dB | -54, -13.5, -7.5 dB | -18, -29, -40 dB |
| The same, at a length of 60 ms | -11, -11, -23 dB | -57, -23, -29.5 dB | |
| From 20 to 2 ms ahead of a strike, against the part's most | -34 to -46.5 dB | -69 to -116 dB | -45 to -64 dB |

What the notes under a strike are decides what the foretelling is worth. A burst at 6 kHz and one at 300 Hz, over seven beds: left, and bed come with it.

| The bed | Without foretelling | With |
|---|---|---|
| A steady tone at 440 Hz | -21, -24 and -6, -10 dB | -27, -93 and -24, -91 dB |
| A note dying away | -24, -20 and -23, -2 dB | -27, -88 and -24, -87 dB |
| A chord of twelve notes | -16, -22 and -11, -4.5 dB | -26, -47 and -23.5, -30 dB |
| The tone with tremolo, 6 Hz, 6 dB | -21.5, -24 and -8, -9 dB | -24, -31 and -20, -12.5 dB |
| The tone with vibrato, 6 Hz, half a semitone | -21, -24 and -6, -10 dB | -22.5, -28.5 and -9, -13 dB |
| A tone gliding an octave a second | -23, -27 and -7, -11 dB | -24, -29.5 and -14, -11 dB |
| Steady noise, twelve stretches of it | -7, -13 and -18, -9 dB | -6, -14 and -17, -9 dB |

Steady, dying and many: the notes are taken out, 25 to 85 dB. Moving in loudness or pitch: a few decibels at most, since a note is foretold 64 ms on and by then it is not where it was said to be. Noise: nothing, and half a decibel the worse for having tried.

By how long a strike is taken to last, which is Length:

| | 15 ms | 30 ms | 60 ms |
|---|---|---|---|
| A kick alone: how much of its power is in the strikes | 72% | 85% | 95% |
| A hat under a bass note: left of its first 5 ms | -20 dB | -31 dB | -36 dB |
| The hat's whole 30 ms: left | -6 dB | -11 dB | -19 dB |
| Hits on a chord: the chord come with them | -42 dB | -40 dB | -31 dB |
| The same: how true the rest is to the chord (-1 dB before) | 6 dB | 11 dB | 17 dB |
| The same: how true the strikes are to the hits (1 dB before) | 7 dB | 12 dB | 18 dB |

The reference scores 5 and 6 dB on the last two rows, since it leaves a kick's body with the notes.

A note fading in at 1 kHz over one at 220 Hz, by how long it takes: how much of the note's power goes to the strikes.

| | Over 3 ms | 30 ms | 100 ms | 300 ms |
|---|---|---|---|---|
| The kit's split | -15 dB | -16 dB | -22 dB | -36 dB |
| The reference | -28 dB | -70 dB | -92 dB | -121 dB |

Four things in it.

**On notes that hold still, the kit's split now leaves less of them with a strike than the reference does** in five of the six rows that say, by 10 to 44 dB, at 4 ms where the reference has the whole file. (The sixth is the bass under a hat: 102 dB down here, 125 there.) A click of one sample is taken 40 dB more wholly. A kick is parted from a bass note in its own band, which no share of a band can do and the reference does not try.

**The reference still takes a hat or a short burst more wholly**: 45 dB of a 6 kHz burst to the kit's 31, 49 of a hat's start to 20. Part of that is Length, which shuts a band 7 ms after a hat starts because that is how long a note's start is taken to last up there, and the split cannot yet tell the one from the other.

**The two mean different things by a strike.** To the reference a kick's body is a sine, which it is: it takes a ninth of a kick, and leaves the body with the notes. The kit's split takes the body as long as the strike is said to last. Likewise the start of every new note: the kit's split gives the strikes a note's first few milliseconds, a thirtieth of its power; the reference gives them almost none. Neither is wrong. Which a limiter wants is for the limiter's own tests and a listener (`docs/limiter.md`, Stage 2).

**Ahead of a strike the kit's split is cleaner.** The reference's short window spreads a strike 5 ms either side of itself.

## What it does to played sound, and to a pushed mix

Everything above is on sounds the tests make. This is on two recordings, with the drums and everything else as separate sounds, so each can be followed through the split exactly as on the made sounds. Neither recording is kept here; "Sources" says where they are from and the tests say how to run them (`PLAYED=/dir cargo test --release -p kit-dsp to_played_sound -- --ignored --nocapture`).

A mix that reaches a limiter has often been pushed already: loud, flat, its hits no longer standing clear of what is under them. So each recording is measured as it is and again turned up 6, 12 and 18 dB into a limiter that gives way at once and lets go over 50 ms. A limiter is one gain on the whole mix, so the drums by that gain are still the drums' share of it, and can still be followed. Clipping cannot be shared out that way and is not measured.

Each cell: of the drums, what is left in the rest; of the rest, what comes with the strikes. Both in dB, over a hit's first 10 ms, for the middle hit of them all, Length at 15 ms, the split 4.2 ms late. Lower is better in both.

**Six seconds of a rock band: bass, guitars with drive, a voice.**

| The mix | Peak over mean | Kit | Kit, no foretelling | Reference, transients | Reference, with its noise |
|---|---|---|---|---|---|
| As recorded | 23 dB | -3.3, -18.3 | -3.1, -19.9 | -3.0, -21.6 | -15.1, -5.3 |
| Pushed 6 dB | 10.6 dB | -3.3, -19.1 | -3.0, -20.8 | -2.6, -23.5 | -15.2, -6.4 |
| Pushed 12 dB | 8.4 dB | -3.1, -21.9 | -2.8, -22.9 | -2.1, -26.1 | -14.5, -6.1 |
| Pushed 18 dB | 7.9 dB | -2.6, -23.3 | -2.6, -23.7 | -1.9, -27.4 | -14.2, -5.8 |

**Recorded piano notes, singly and as a chord, under the same drums.**

| The mix | Peak over mean | Kit | Kit, no foretelling | Reference, transients | Reference, with its noise |
|---|---|---|---|---|---|
| As recorded | 19.9 dB | -15.0, -25.5 | -3.9, -21.3 | -14.3, -23.8 | -16.2, -14.5 |
| Pushed 6 dB | 11.4 dB | -13.5, -24.2 | -4.0, -20.9 | -14.3, -22.5 | -16.3, -13.6 |
| Pushed 12 dB | 9.1 dB | -10.2, -16.0 | -4.2, -23.5 | -11.5, -19.6 | -17.1, -11.1 |
| Pushed 18 dB | 7.9 dB | -7.8, -19.5 | -3.7, -24.1 | -9.4, -19.5 | -17.0, -9.5 |

What this says, plainly.

**Under a clean bed that holds, the foretelling is worth 11 dB on a recording too.** Under the piano the middle hit is taken to 15 dB where it was taken to 4, with less of the piano coming along, and that is level with the reference's transients, 4 ms late against a whole file. The made sounds said 70 dB; a recorded note is foretold to about 20, by a copy of the kit's foretelling run outside it.

**Under a dense bed it is worth nothing.** On the rock recording the kit with foretelling, the kit without, and the reference's transients all take 3 dB of a hit's first 10 ms and bring 18 to 22 dB of the rest. Band by band, none of the three takes more than a decibel or so of the drums under 2 kHz, summed over the hits, where the rest is as loud as the drums; over 2 kHz they take 6 to 11. The reference with its noise added takes 15 dB and brings half the band with it. All of them sit on one line: take more, bring more.

**That is not a fault a better foretelling mends.** How far those stems can be foretold at all was tried outside the kit, with far more than the kit spends: a sum of the last 256 samples, fitted to the 85 ms before, tried on the next 5 ms of each stem alone. The middle try left 2.6 dB of the bass unforetold, 3.3 of the guitars, 5.5 of the voice, 1.5 of the three together. A driven guitar is not a sound whose next 5 ms follows from its last 85.

**Pushed, the foretelling gives back what it won, and then harms.** A limiter ahead of the split pulls the whole mix down at each hit. What was foretold is the bed at the level it had before the hit; the bed that arrives is quieter; the difference is a copy of the bed, upside down, in what is new, and it goes to the strikes. Under the piano at 12 dB of push, 16 dB of the bed comes with a hit where 23.5 does with no foretelling at all. Step 6.

**The made sounds say the same, and a test now holds it.** The chord under a run of hits, pushed the same way (`hits_on_a_chord_pushed_into_a_limiter_still_come_apart_from_it`): every hit is still struck at; 22, 19 and 20 dB of the chord is kept out of the strikes at 6, 12 and 18 dB of push, where 42 is in a mix left alone; of a hit's first 5 ms no more than 18, 10.5 and 8 dB is left. With no foretelling the chord is kept out by 28 to 35 dB and the hits are hardly taken (5, 1.6 and 1.2 dB). So in a pushed mix the foretelling still finds the hits and now pays for them in bed. The test holds today's figures so they get no worse; step 6 is to raise them.

**The reading itself holds.** It strikes at 12 of the 14 hits on the rock recording and 11 of 13 on the piano, at every push. It also starts a strike 37 to 47 times a second away from any of those hits in the rock recording, and 11 to 15 under the piano. Some of those are hats and ghost notes the measure does not count as hits, and some are the bed's own notes starting; how many are neither is not known.

Step 6, fitting what was foretold to the level of what arrives, was tried twice in the kit on 8 December and neither try is kept.

- **By how the two go together over the last millisecond**, as one gain. A strike goes with the bed by chance over so short a time, and the gain swings with it: with nothing pushed at all, the bass under a kick came with it to 3 dB where it comes to 50, and the chord under a burst to 8 where it comes to 24.
- **By the band where the sound stands lowest over what was foretold**, since a strike only ever adds to a band. That one does no harm to speak of, and little good: in the piano recording pushed 12 dB, 4 dB less of the bed comes and 1.6 dB less of the hit is taken; left alone, 1.5 dB less of the hit is taken; on the made chord pushed, 5 dB less of the chord comes. It costs a third reading, 0.7% of a core. A wash, so it is out.

What neither can do is know the bed's new level in the first millisecond of a hit that fills every band. Looking at the split's own 4 ms of lateness before deciding was thought of next and set aside without being built: 4 ms is a third of one turn of an 80 Hz note, and says nothing of whether the note went on.

A third try, the same night, half worked and is kept on a branch (`answer`), not in the kit.

- **Learning how the bed answers a strike.** A mix that pulls its bass down at each kick does so every time. So for each 2 ms after a strike begins, over an eighth of a second, the least each band has stood over what was foretold for it is kept across the strikes gone by (it falls at once and climbs slowly, since a strike in a band only adds to it), each band read as late as its own reading is, and the lowest band's answer is how much of what was foretold is taken. Doing the same by how the two waveforms go together failed first: a kick and a bass note go together by chance, alike at every hit, and the chance does not even out.
- **On made sounds it works.** A bass with overtones, pulled down 12 dB at every kick and let back over 80 ms: with nothing learned more of the bass came with the kicks than there was bass (+1.4 dB), and after nine hits it came at -12.7. The chord under hits in a mix pushed 12 dB: 19 dB kept out before, 23 after. Every test on sounds that were not pushed passed unchanged.
- **On recordings it is mixed.** Piano under drums, pushed 12 and 18 dB: 3.2 and 2.5 dB less of the piano comes with a hit; pushed 6 dB, 2.4 dB more. The combo pushed 12 dB: 1.7 dB less. Organ and the rock band: no change.
- **On a busy finished mix it is wrong.** On the owner's mix as it is, 1.9 dB more of the rest goes to the strikes over the whole minute (-12.2 for -14.1), and pushed further it runs away. The reading starts 51 strikes a second there, so the eighth of a second after a strike is all of the time, and a least taken over that many rough readings sits well under the truth.
- **It costs a third reading**, 0.7% of a core, and does its learning in one lump at the end of each stretch, which shows in the slowest 16 samples (14% to 28% of their time for 11% to 13%).

What it would take to bring it in: learning and answering only at strikes that are strong and stand apart, a strike's kind told from another's, the lump of learning dealt out, and the runaway on a pushed busy mix understood. The made bass that ducks at every kick is the case to hold it to.

Three other things were tried outside the kit on the same recordings and are not built.

- **A finer share.** Bins 94 and 187 Hz wide in place of ten bands, the bed in each taken as the middle of its last 150 ms, looking back only. It lands on the same line as the kit's bands and the reference: at the same 3 dB taken it brings the same 20.
- **The turn carried on.** Each bin of a 10 ms frame goes on, sample by sample, at the pace and the change of pace it has been turning at, on what the slow foretelling leaves. On made sounds it takes vibrato from 2 dB foretold to 32, tremolo from 8 to 20, a glide from 2 to 28, and a recorded piano note a quarter second old is foretold to 21 dB where the slow foretelling alone has reached 8. On the rock stems it adds 3 dB on the voice and nothing else. By a rough count, not a measurement, it would about double the split's cost. Step 7, when a recording says it is worth it.
- **Foretelling each stem alone**, as above.

## The recordings

Asked by the owner on 7 December: open recordings to test on. What was found, and what may be used for what.

| Recordings | What they are | Licence | Used here |
|---|---|---|---|
| `librosa/data` on GitHub, five of its files | A string orchestra, a jazz combo, an organ, a solo trumpet, and a snare drum hit faster and faster | CC BY 4.0 and public domain, each file's own | Yes: `scripts/played-sounds.js` makes four sets of them, a bed and the snare |
| StemGMD | Ten drum kits, every drum alone, 1224 hours, made from played MIDI | CC BY 4.0 | Not yet: it is on Zenodo, which the machine the daily run happens on cannot reach |
| MDB Drums | 23 real bands, about a minute each, with the drums alone and the full mix | CC BY-NC-SA 4.0 | Yes, for private testing, on the owner's word of 8 December. Nothing of it is in the repository or in anything released: figures only |
| MUSDB18, MoisesDB | Hundreds of songs in stems | Education and research only; non-commercial | No, but for the one MUSDB18 sample above, used before this was looked into. The owner's call whether to go on quoting it |
| Open Multitrack Testbed | Multitracks, each under a Creative Commons licence of its own | Mixed | Not looked through: it is not on a host the daily run can reach |

So what is open and to hand is real beds and a real drum, laid together by the script, not a band recorded together. What is missing is exactly what a limiter is fed: a dense, finished, loud mix with its drums apart, under a licence that lets anyone use it. MDB Drums is the nearest to that and is non-commercial: it is measured on below, and not kept.

To make the sets:

```sh
git clone --depth 1 https://github.com/librosa/data /somewhere/librosa-data
node scripts/played-sounds.js --from /somewhere/librosa-data --to /somewhere/sets
PLAYED=/somewhere/sets/strings cargo test --release -p kit-dsp \
  to_played_sound -- --ignored --nocapture
```

The four sets, the same cells as above (of the drum left, of the bed come; a hit's first 10 ms, the middle hit), and how many of the hits the reading struck at with no key:

| The set | Struck at | No key | Hint | Within |
|---|---|---|---|---|
| Strings, as recorded | 43 of 51 | -5.5, -8.9 | -10.9, -5.2 | all, none |
| Strings, pushed 12 dB | 41 of 51 | -3.2, -14.8 | -8.9, -7.5 | all, none |
| Combo, as recorded | 27 of 51 | -10.8, -14.9 | -13.0, -12.9 | all, none |
| Combo, pushed 12 dB | 27 of 51 | -8.0, -16.6 | -11.4, -14.0 | all, none |
| Organ, as recorded | 38 of 51 | -6.7, -10.8 | -9.9, -7.2 | all, none |
| Organ, pushed 12 dB | 37 of 51 | -3.2, -17.2 | -7.2, -8.9 | all, none |
| Trumpet, as recorded | 3 of 13 | -11.7, -2.0 | -25.3, -0.4 | all, none |
| Trumpet, pushed 12 dB | 2 of 13 | -6.6, -1.1 | -22.7, 0.0 | all, none |

They say what the first two recordings said, and three things more.

- **Under strings the split with no key is poor**: 5.5 dB of a hit taken and only 9 dB of the bed kept out. Bowed strings move and hiss; little of them is foretold.
- **The reading misses hits**: half of them under the combo, whose own piano and vibraphone strike too, and 10 of 13 under the trumpet. Why under the trumpet is not known.
- **The trumpet's figures for what comes are of little worth**: the hits fall between its phrases, where there is almost no bed to come.

## Twenty-three bands

MDB Drums is 23 excerpts from MedleyDB, each a real band recorded together, from jazz to speed metal. For each, the stem that goes with its drums-alone track is the drums, and the other stems summed are the rest; the first 32 s of each, one channel, at 48 kHz. The hits are found in the drums by the tests' own finder, not taken from the set's annotations. To run it on a folder of such sets:

```sh
PLAYED_SETS=/dir cargo test --release -p kit-dsp \
  to_many_recordings -- --ignored --nocapture
```

With no key, the split 5 ms late, every setting as a plugin gets it. Each band as recorded and then pushed 12 dB into a limiter. In dB: of every hit's first 10 ms together, how much of the drums is left in the rest and how much of the rest comes with them; and of the whole 32 s, how much of the rest is in the strikes. Lower is better in all three. The last column is what was left and came before each band was looked at as it waits (2 January 2027).

| The band | Struck at | Every hit: left, come | The whole: come | Pushed: struck at | Every hit: left, come | The whole: come | As it was: left, come |
|---|---|---|---|---|---|---|---|
| 80sRock | 92% | -4.3, -11.5 | -17.6 | 87% | -2.0, -14.4 | -23.9 | -2.8, -14.0 |
| Beatles | 87% | -3.1, -12.4 | -20.3 | 84% | -1.7, -15.5 | -24.2 | -2.0, -14.7 |
| BebopJazz | 89% | -4.5, -9.8 | -14.5 | 89% | -4.2, -10.2 | -15.4 | -3.2, -10.9 |
| Britpop | 76% | -1.7, -13.0 | -20.2 | 78% | -1.4, -15.5 | -23.9 | -0.7, -16.0 |
| CoolJazz | 74% | -2.4, -8.7 | -12.9 | 80% | -2.4, -9.1 | -16.1 | -2.1, -9.2 |
| Country1 | 77% | -4.9, -10.2 | -14.9 | 83% | -4.2, -12.3 | -19.3 | -3.6, -11.5 |
| Disco | 84% | -9.5, -5.8 | -11.0 | 81% | -5.5, -8.5 | -14.0 | -7.2, -6.8 |
| FreeJazz | 77% | -1.5, -12.8 | -16.0 | 85% | -1.2, -15.5 | -19.2 | -1.3, -13.7 |
| FunkJazz | 81% | -5.3, -5.0 | -12.1 | 80% | -5.3, -4.9 | -13.0 | -3.7, -5.6 |
| FusionJazz | 85% | -4.3, -6.3 | -13.2 | 84% | -3.7, -7.1 | -15.6 | -3.4, -7.1 |
| Gospel | 63% | -3.3, -11.1 | -16.3 | 64% | -1.9, -12.8 | -16.8 | -2.1, -12.8 |
| Grunge | 93% | -6.9, -8.5 | -16.6 | 96% | -2.9, -13.2 | -21.5 | -4.3, -11.5 |
| Hendrix | 88% | -2.2, -13.5 | -18.1 | 94% | -1.6, -15.5 | -22.1 | -1.1, -16.3 |
| LatinJazz | 86% | -3.8, -8.9 | -14.4 | 86% | -3.8, -8.9 | -14.5 | -3.0, -9.5 |
| ModalJazz | 79% | -3.3, -9.6 | -15.9 | 78% | -3.1, -9.5 | -16.1 | -2.5, -10.9 |
| Punk | 75% | -1.0, -14.0 | -22.0 | 57% | -0.4, -18.3 | -25.0 | -0.6, -16.7 |
| Reggae | 63% | -6.5, -7.9 | -12.5 | 61% | -4.2, -9.0 | -14.0 | -5.3, -9.0 |
| Rock | 75% | -3.4, -12.1 | -17.8 | 71% | -2.4, -14.4 | -21.1 | -1.4, -17.4 |
| Rockabilly | 71% | -5.8, -9.8 | -15.7 | 76% | -3.6, -12.9 | -19.5 | -4.0, -11.9 |
| Shadows | 86% | -10.9, -5.5 | -14.6 | 86% | -3.9, -7.8 | -20.0 | -8.8, -6.1 |
| SpeedMetal | 76% | -2.6, -12.4 | -18.4 | 80% | -1.7, -15.1 | -21.8 | -1.8, -15.6 |
| SwingJazz | 69% | -3.2, -4.6 | -11.5 | 68% | -3.1, -5.2 | -12.2 | -2.3, -5.2 |
| Zeppelin | 93% | -6.0, -10.9 | -18.0 | 93% | -3.5, -16.0 | -22.6 | -4.1, -13.9 |
| **The middle** | 79% | -3.8, -9.8 | -15.9 | 81% | -3.1, -12.8 | -19.3 | -2.8, -11.5 |

Read down the third column: with no key, on a real band, **the split takes 1.0 to 10.9 dB of a hit's first 10 ms**, and 3.8 dB in the middle case; pushed, 0.4 to 5.5 dB. It took 0.6 to 8.8 and 2.8 before, and every one of the 23 gives up more of its hits than it did. On made sounds it takes 25 to 74 dB. A real band is dense, its drums are not the loudest thing in most bands most of the time, and a share of a band can only take as much of it as the hit is.

**It is not for nothing, and it is not the same as turning Sensitivity up.** As it opens, a decibel more of the hit comes with 1.7 dB more of the rest beside it. So the two are set side by side where they take as much of the hit, and where they bring as much of the rest:

| The middle of 23 | Every hit: left, come | The whole: come | Pushed: left, come | The whole: come | Of steady noise, white and pink, in the strikes |
|---|---|---|---|---|---|
| As it was, as it opened | -2.8, -11.5 | -16.5 | -2.1, -14.3 | -20.4 | -43, -45 |
| As it is, Sensitivity 0.45 | -3.1, -11.4 | -18.1 | -2.3, -14.2 | -22.2 | -58, -58 |
| As it was, Sensitivity 0.6 | -4.2, -8.8 | -12.1 | -3.2, -11.0 | -15.4 | -26, -23 |
| **As it is, as it opens** | -3.8, -9.8 | -15.9 | -3.1, -12.8 | -19.3 | under -40 |
| As it is, Sensitivity 0.55 | -4.2, -8.9 | -13.7 | -3.5, -11.6 | -16.9 | not taken |

A little less sensitive than it opens, it has more of the hits than it had with no more of the rest beside them, and less of the rest over the whole. Sensitivity was left where it is, since a strike is what it is asked for.

**What it could take, were every hit known.** The same, with the drums themselves given as a hint: the key says when a hit lands and how much of each band it is, and the bands are the same bands.

| The middle of 23 | Every hit: left, come | The whole: come | Pushed: left, come | The whole: come |
|---|---|---|---|---|
| No key, no foretelling | -2.0, -13.3 | -17.4 | -1.3, -17.1 | -24.1 |
| No key, as it was | -2.8, -11.5 | -16.5 | -2.0, -14.4 | -21.7 |
| The drums as a hint | -5.2, -10.3 | -16.2 | -4.4, -12.1 | -18.9 |
| No key, waiting 1 ms | -1.8, -13.4 | -16.1 | -1.0, -16.8 | -23.0 |
| The drums as a hint, 1 ms | -2.5, -12.5 | -15.1 | -2.0, -15.2 | -19.7 |
| No key, waiting 20 ms | -3.6, -10.7 | -16.2 | -2.5, -13.8 | -20.8 |
| The drums as a hint, 20 ms | -7.3, -9.4 | -15.9 | -5.9, -10.9 | -18.2 |

What that said, before each band was looked at as it waits (the lines with no key are of then):

- **Knowing the drums is worth 2.4 dB of the hit**: 5.2 dB of it taken against 2.8, for 1.2 dB more of the rest beside it and no more over the whole. That is the case for a key, on 23 bands and not two recordings.
- **Waiting longer helps a key and hardly helps without one.** From 1 to 20 ms a hint goes from 2.5 dB to 7.3; no key from 1.8 to 3.6. Past 20 ms the bands are as narrow as they get and nothing moves. So what holds the split back with no key is not how narrow its bands are. It is not knowing how much of each band is the hit.
- **It is not knowing when, either.** Given the drums only to say when a hit lands, with the shares still by what is new, 3.2 dB is taken: 0.4 more than with no key at all, though the reading strikes at only 79% of the hits counted.
- **More than half of a hit's first 10 ms is under 211 Hz**, in the split's lowest band: 48%, 59% and 74% of the drums' power on three of four bands looked at band by band, 23% on the fourth, a disco band. On two of the three the share given there was 0.10 and 0.06 where the drums were 0.59 and 0.56 of the band. In 10 ms a 60 Hz band cannot be seen to rise, and much of what the drums hold there is the last kick still ringing, which is not new. No share by what is new will take it.
- **The foretelling is a small thing on a real band.** It takes 0.8 dB more of the hits and brings 1.8 dB more of the rest with them, 0.9 dB more over the whole; pushed, 0.7 dB more, 2.7 and 2.4. Under a recorded piano it is still worth 11 dB. Shadows is the one band of the 23 it changes much as recorded: 10.9 dB of the middle hit taken against 5.1.
- **Sensitivity moves along the same line, not off it.** At 0.8, 6.3 dB of the hits and 6.4 dB of the rest with them, and the rest only 8.1 dB down over the whole; at 0.2, nothing.

**What the bands themselves could take.** The drums as a hint were taken for the most that could be had through these bands, and they are not. Given each band's share exactly, from the drums and the rest apart, the same kind of bands at the same wait take 11.5 dB of a hit's first 10 ms with the rest 10 dB down. So the bands are not what is in the way, and nor is the wait, much. A small learned judge was then given only what can be known in time, and tried on bands it had not learned from: at 4.2 ms it has 1 to 1.5 dB more of the hits than the split had for the same of the rest, and waiting 20 or 75 ms is worth half a decibel more. It was a yardstick. What it learned came from recordings that may not be used for anything sold or given away, and none of it is here. The rule that is here was found by looking for the plainest one that got near it, and has two numbers, both round: half sure, and twice what was held.

**Tried on the 23 and not kept.**

- Remembering what each drum's last hits were, by band, and giving the next one as much. It moves along the same line as Sensitivity does.
- The split's own bands believed without the reading. 1.7 dB more of the hits than it had, and pink noise leaks: nearly all the gain is kicks in the lowest band, which wobbles by itself as far as they rise. A steadier idea of what that band held keeps the noise out and the kicks with it.
- A threshold of each band's own on top of the reading's word. It changes nothing worth a number.

- A stricter gate on the foretelling, and a looser one. Each gives back in hits what it saves in what comes with them, or the other way: -2.4, -12.0 and -3.1, -11.2 against -2.8, -11.5.
- Common onset: once anything strikes, every band gives what has risen in it since, whether or not it rose enough to strike by itself. 1.0 dB more of the hits, 2.8 dB more of the rest with them and 2.4 dB more over the whole. That is what a higher Sensitivity buys, at the same price, and it left the lowest band where it was.

## On a finished mix, and a fault it found

The owner's own mix (`docs/limiter.md`, "The first real target"), the print a limiter would be handed, its loudest minute. The drums and bass in it are the tap of the two together, fitted to the print by one fixed filter; the rest is what is left. No audio is kept.

- **The reading strikes at 120 of the 144 hits**, and starts 51 strikes a second elsewhere.
- **The split takes little, because there is little to take.** The strikes are 14.5 dB under the input's power, and taking them out whole lowers its peak by 1.3 dB. The peaks of a mix like this are kick and bass under 200 Hz, which are not strikes as the split means them.
- **A tap used as a key within the sound does nothing** unless it is fitted first: its strikes are as far from the drums in the print as they are like them.
- **A fault it found, since bounded.** With Length at 60 ms the rest peaked 6.7 dB over the sound it was split from (2.1 dB under with no foretelling). A bass note that stops or is pulled down as a hit lands is foretold to go on; what is new then holds the note upside down, the strikes take it, and the rest, which is the sound less the strikes, got the note back where the sound no longer had it. On the same minute the strikes stood 2.5 of full scale over the sound around them and the rest 2.7.

  Now neither part can. Each side's rest is kept within the highest the sound itself reaches within the split's lateness either side of the sample, and within that much of the sound, which holds the strikes to the same; the two still sum to the sound exactly (`neither_part_is_ever_over_the_sound_around_it`, on made notes that stop, drop or turn over as a hit lands). On that minute both parts now stand 0.000 over. Where the foretelling is right the bound hardly acts: on the made chord and hits it takes 0.03% off the strikes' power, on the owner's mix at 15 ms 2%.

  What it does not do: make the foretelling right. Under the bound the rest can still hold some of a note the sound has let go, as loud as the sound around it and no louder. That is step 6 still. A key within the sound is not bounded: its strikes are its own.

## A key

Asked by the owner on 7 December: whether a side input could condition the detection, as a hint, for those after the most that can be had. It can, and one kind of key does far more than hint.

`TransientSplit::next_keyed(left, right, key)` takes a second sound alongside the first. The kit already gives a plugin a side input in both formats (`docs/kit.md`, `KEY_IN`), one of them; a plugin that is given several sums them into one key before the split.

- **`TransientKey::Within`: the key is in the sound**, sample for sample, as a drum bus is in a mix it was summed into with nothing after. The key's own strikes are the strikes, and the rest is the sound less those. Nothing else in the sound can come with them, whatever it is and however loud, because nothing else is ever looked at.
- **`TransientKey::Hint`: the key only says when and where.** The split strikes when the key does and not otherwise. How much each band gives is what is new in it, as with no key, or what the key's strike would be of the band were it in the sound, whichever is more. Nothing of the key itself reaches either part.

The same two recordings, the drums themselves as the key, the same cells as above (of the drums left, of the rest come; a hit's first 10 ms, the middle hit):

| | No key | Hint | Within |
|---|---|---|---|
| Rock band, as recorded | -3.3, -18.3 | -6.1, -12.4 | -30.4, none |
| Rock band, pushed 12 dB | -3.1, -21.9 | -4.9, -12.7 | -27.6, none |
| Rock band, pushed 18 dB | -2.6, -23.3 | -4.4, -13.5 | -27.0, none |
| Piano, as recorded | -15.0, -25.5 | -15.1, -23.0 | -30.4, none |
| Piano, pushed 12 dB | -10.2, -16.0 | -10.3, -16.4 | -27.0, none |
| Piano, pushed 18 dB | -7.8, -19.5 | -8.5, -18.6 | -26.1, none |

**A key within the sound leaves the line everything else sits on.** Under the dense recording it takes 30 dB of a hit where the mix alone gives 3, and brings nothing where the mix brings 18 dB of the rest. Pushing costs it 3 dB, as long as the key is pushed with the mix. It took 11 dB until 8 December, when each band's share was what stood over the key's own bed there; now, as with a fitted key, every band of the key is the strike while the key strikes anywhere ("A key fitted to the mix"), and what is left of a hit is its edge, before the bands have opened. Under the four sets laid together, where the key is one snare, all of it is taken ("all" in that table: 160 dB or more).

**A hint is modest.** Under the dense recording it takes 3 dB more and brings 6 dB more: further along the same line, not off it, because a share of a band cannot part two things that fill the band together, whoever points at it. Where it earns its place is away from the hits: with the piano, over the whole recording, 23.6 dB of the bed is kept out of the strikes where 12.5 is with no key, because nothing strikes unless the key does.

Where it is under, plainly:

- **`Within` trusts the key entirely.** A key that is not in the sound as given, because something after the tap changed its level or its tone (a bus compressor, an equaliser, the limiter that pushed the mix), leaves the difference in the rest, upside down. That is what `next_fitted` is for: "A key fitted to the mix", below.
- **A hint is no cleaner than the bands are narrow.**
- **Going between kinds of key, or to none, jumps.** The bands are fed something else. `reset` first.
- **With a key the split costs one more reading**, about 150 ns a sample by the reading's own cost; not measured in place. Without one it costs what it did, to within what this machine can tell.
- **No plugin takes a key yet**, and none has a face for one.

## A key fitted to the mix

Said by the owner on 7 and 8 December: by the time a mix reaches a limiter its drums and bass have been changed, often not linearly, and the drums and the bass are most of what a master's level is spent on. So a key has to be found in the mix as it sits there, not as it left its bus.

`TransientSplit::next_fitted(left, right, keys)` takes up to two keys (`TRANSIENT_KEYS`) that are in the sound but changed on the way. `fitted(key)` gives each key as it was found to sit in the sound, the whole of it; the strikes are each key's own strikes, as they sit. The same delay as the split with no key, and no foretelling: it is not needed. `fitted_strikes(key)` is one key's strikes alone, for a plugin that does something to one key's hits and not the other's, and `squeeze()` is the one quick gain every fitted key carries (below, "The voice in the bass"): how much louder or quieter the keys sit over the last few milliseconds than they have over most of a second, which is what squeezed the mix as far as the keys show it. On a bass note under a chord, pulled 6 dB down for a tenth of a second, it reads 4.8 dB of the 6: where something else is in the note's band it is held toward one, most of all as the note's wave crosses nothing. That one gain is the loudest key's, though: while a kick sounds it is the kick's. `squeeze_of(key)` is a gain for each key by itself, the two fitted at once over 20 ms so that a kick and the bass note under it are told apart, and it is applied to nothing: it is for a plugin that asks what squeezed one key ("Where it is under", below, on why that has to be a key that holds).

**How.** What happens to a bus on its way into a mix is, over a second or so, very nearly a filter: so much louder or softer at each pitch, and turned so far. An echo canceller finds a room the same way: whatever of the sound goes with the key, moment for moment, is the key, and whatever does not is everything else, however loud. Here it is found in the split's own bands, as a few taps of the key's band half a turn of the band's top apart (two in most bands, four and eight in the lowest, where a kick and a bass note share a band), by least squares over the last 0.7 s. Every key is fitted at once, since a kick and the bass note under it start together and each would otherwise be taken for some of the other.

**Three things keep it honest.**

- The taps are not used until the sums they come from are over more addings than there are taps, and wholly from four times as many: as many taps fit as many samples of anything.
- The taps in use were worked out before the sample they are used on. So how the fitted key goes with the sound now is news, and each band's fitted key is scaled by it: used whole where it goes with the sound wholly, and not at all where it goes with nothing. A key that is not in the sound is fitted to 20 dB under the sound or less, and what of it reaches the strikes is 30 dB under.
- A fit is a filter, found over most of a second; what squeezes a mix moves in milliseconds and moves everything it squeezes together. So one more gain, for all the keys as one, over the last 3 ms, held toward one by how much else is in the sound. It is summed band by band, each band's keys with that band's sound and no other's, and a band counts for as much as the keys have lately been of it, twice over. "The voice in the bass", below, is why.

**Measured on the owner's song.** The loudest minute of Colors and Light, the middle of the two sides at 48 kHz, the raw drum and bass busses as the keys, twice over:

- **The print**: the limiter's input as the owner printed it ("Unlimited"). What the drums and the bass are in it is not known exactly. It was worked out from the renders of each bus through the group, the pre-master and the print, and is off by about 6 dB of the drums and 12 dB of the bass: no figure against it can be trusted past that.
- **A chain of our own**: the same raw busses, drums and bass squeezed together 4 to 1 (5.8 dB in the middle, 12 at most), the lows lifted, everything squeezed again 2 to 1 and then bent where it peaks (8 dB at most). Every step is a gain that moves or a filter, so what each bus is in the mix is known exactly. In it the bass is 1.6 dB under the mix, the drums 5.3 and everything else 11.4, and the peak is 8.8 dB over the mean: a mix led by its low end, as the song is.

Each key as fitted, against what it is in the mix, in dB of that (lower is better); and what is left of the mix once both fitted keys are taken out, in dB of the mix, beside how much of the mix is neither drums nor bass.

| | Drums: whole | a hit's first 10 ms | its first 50 | Bass: whole | The mix less both | Neither is |
|---|---|---|---|---|---|---|
| The print, drum key alone | -6.0 | -9.2 | -6.4 | | | |
| The print, both keys | -6.8 | -9.4 | -7.5 | -11.1 | -6.5 | -8.2 |
| Our chain, drum key alone | -9.7 | -9.2 | -9.1 | | | |
| Our chain, both keys | -14.9 | -11.8 | -13.4 | -15.5 | -10.7 | -11.4 |

- **The keys are found.** Where the truth is known, the drums as fitted are within 14.9 dB of the drums in the mix and the bass within 15.5, through two compressors and a bend. On the print the figures stop at how well the truth is known; the one that needs no truth says the same: taking both fitted keys out leaves 6.5 dB under the mix, where everything that is neither is 8.2 under.
- **The bass key is worth 5 dB of the drums**, where that can be measured: 9.7 to 14.9. It is not there for its own strikes. It is there so the kick is not taken for the bass.
- **The quick gain is worth 4 dB** on our chain (10.6 to 14.9 of the drums, 11.3 to 15.5 of the bass) and 0.6 dB of the mix on the print.
- **And the strikes are the key's own.** While a key strikes anywhere, every band of it is the strike: a kick's thump starts with its click, and in the key itself there is nothing else for a band to hold. Of a hit's first 10 ms, the strikes against the drums as they sit in the mix (the middle hit, and every hit together):

  | | No key | Hint | Fitted, both keys |
  |---|---|---|---|
  | The print | -1.8, -2.5 | -2.4, -3.1 | -8.9, -8.3 |
  | Our chain | -2.2, -2.3 | -3.5, -3.0 | -11.9, -8.8 |

  And nothing else in the mix comes with them: they are made of the key and of nothing else, so whatever is wrong in them is in those figures. The first way tried, each band's share being what stands over the key's own bed there, as `Within` does it, gave 4.4 dB on both: the low bands of a kick cannot be seen to rise in 10 ms even with nothing under them, and the drums of the print split alone give no more than 5.0. The same thing tried on a mix with no key ("Twenty-three bands", common onset) brought the rest along. In a key there is no rest.

**Heard by the owner, 8 December.** The print, the drums and the bass as found in it, and what is left, 28 s of each. The drums: generally very close. The bass: sufficient, with some of the voice in it. What is left: acceptable, with what remains of the two mostly in the sides.

**The voice in the bass.** It was the quick gain. Worked out from the whole sound at once, over 3 ms, it saw a bass note in one band go with a voice in another, a little, by chance, wobbled with the voice and put the voice on the bass. How far the bass as found goes with the raw vocal bus, from nothing to one, by band, against how far the raw bass bus does:

| | 250 to 500 Hz | 500 to 1000 | 1000 to 2000 | 2000 to 4000 |
|---|---|---|---|---|
| The raw bass bus | 0.001 | 0.001 | 0.001 | 0.001 |
| The bass as found, as first built | 0.165 | 0.265 | 0.272 | 0.213 |
| With no quick gain at all | 0.001 | 0.001 | 0.001 | 0.001 |
| The quick gain band by band | 0.012 | 0.002 | 0.001 | 0.001 |

Summed band by band the gain cannot see one band go with another, and it lost nothing by it: on our chain the drums are found to 14.9 dB where they were found to 14.5, and the bass to 15.5 from 15.1. On a made bass note under bursts as loud as it, what is in the bass as found that is not the note went from 23 dB under the bursts to
33. Two other things were tried and not kept: the gain worked out from the bands above 700 Hz only, which kept the voice out and gave back 3 of the gain's 4 dB; and not believing a key where it is far quieter than the sound, which changed nothing, the taps not being where the voice came in.

**Between the sides.** With both keys as found taken out of the print, 6.5 dB under its middle is left, and 0.4 dB under its side: next to none of the side goes. But the side of this print is not drums and bass left behind. It is not in any bus:

- The vocal bus has no side at all, and the print's side is 4 to 9 dB over the pre-master's own side, band by band.
- No fixed filter of the pre-master's own side and middle, of any length from 11 to 680 ms, accounts for more than 3 dB of the print's side; the same filter accounts for 15 dB of its middle. Nor does a gain that moves, over 2 to 500 ms; nor each side of the pre-master under a moving gain of its own.

So what the master chain does between the pre-master and the print makes most of the side anew, and what was heard left in the sides is that. A key cannot be found in what it was never in. The middle and the side fitted apart, each with taps of its own, is not built: on this print it would find nothing more, and its worth on a chain that only tones or squeezes the side is not measured. The measure is kept (`PLAYED_SIDES=/dir cargo test --release -p kit-dsp between_the_sides -- --ignored --nocapture`).

**Named, or found.** Asked by the owner on 8 December: should a person say which side input is the drums and which the bass, or should the plugin work it out. Nothing here is told. Each key is found where it is, whatever it is, and its own reading says when it strikes: a bass that only holds notes gives no strikes and still keeps the kick from being taken for it, and a bass that is plucked hard gives strikes of its own. A name would add nothing the fit uses, and would be wrong for the 808 that is both. If a name is ever wanted it is for the face (what to call the two meters) and for what is done with each part afterwards, which is a plugin's business and not the fit's.

Where it is under, plainly:

- **A key that arrives behind the sound is said to be late and not made up for.** Hosts do not all line a side input up with the main one, and the taps reach a sample in the top band: three samples out, the made hits are taken to 2 dB where in time they are taken to 11. So each key's lag is looked for, a hundredth of a second either way: the key and the sound, each sharpened to its edges, laid over each other at every lag, a few lags a sample. It is found to the sample (made hits 10 dB under noise, 400 samples ahead to 300 behind, and turned over), after a second to warm and half a second of saying the same thing. A key ahead of the sound is kept back by as much and its hits are taken as if it were in time. A key behind it cannot be without making the sound wait, which is a plugin's to decide: `key_lag` says how far. A key that only holds notes says the same thing at every turn of itself and is not believed, which costs nothing: where it lives the taps reach 16 ms. On the owner's song both lags are nothing.
- **What is squeezed within a hit by something with no attack** (a limiter, a clipper) is followed 3 ms behind.
- **One quick gain for all keys** fits busses squeezed together. A drum bus and a bass bus each with a compressor of its own are not that.
- **No host has been tried with two side inputs.** The kit gives a plugin as many as it asks for (`Plugin::KEYS`, `docs/kit.md`), each a bus of its own in both formats, and the kit's own test hosts feed each and see it arrive. Cubase is said to take several; that it takes these is not known until a plugin with two is loaded in it.
- **It costs 4.2% to 4.4% of a core with two keys**, 880 to 920 ns a sample once settled, against 2.5% with none: two readings and six sets of bands. The sound's own reading is not taken with fitted keys, since the keys' readings are what say where the strikes are: that was a seventh of the cost. A plugin that wants a key found and not its strikes turns them off (`strikes_of`), and that key's reading and openings are not kept: Hindsight, with both off, costs 4.2% of a core from a cold start, the lags still being looked for. The lags are taken four abreast and the six ladders run abreast, each to the same last bit as alone.
- **A key that only strikes cannot say what is taken off its strikes.** Its fit was found on its hits, pulled down as they were, so against that fit they read as not pulled down at all. What squeezes a mix shows in a key that holds, which was fitted between the hits and dips under them: `squeeze_of` is each key's own quick gain, and on made sounds a held note reads 5.0 dB of the 6 dB it is pulled down under another key's hits. It is worked out over 20 ms, so it is that far behind; Hindsight makes everything wait as long. With no key that holds, what a chain takes off the hits is not known.
- **One song.** The owner's, one minute of it, and nothing else with raw busses to hand. MDB Drums has the drums as they sit and not as they left.
- **A key's strike takes the whole key for as long as it strikes**, the last hit's ring and the room with it, fitted or given as within the sound. How long that is, is Length.
- **Above 2 kHz about a tenth of the drums' power is not found.** Band by band the drums as found are off by 7 dB of themselves under 2 kHz and 9 above it on the print, and by 16 dB under 250 Hz and 10 to 11 above on our chain, where it is known exactly: a bend at the mix's low peaks moves the cymbals with it, faster than a gain over 3 ms follows. The owner hears it as snare ring and cymbals in what is left. It is not chased further for now, on his word of 8 December that the end is a split and a limiter and not the sources themselves: a strike is found in its first 10 ms, where this matters least.
- **One person has listened, twice, to one song**: the owner, on 8 December. After the mend the bass was clear of the voice. Nobody has compared any of it with anything.

## Can the sources be told apart crudely

Also asked on 7 December. Three ways were looked at; none is built.

- **By where a thing sits between the two sides.** Drums are mostly in the middle and a bed is often wider, and the split uses none of that: it takes one share for both sides. On the rock recording the drums are 99.6% in the middle and the rest 91%: 9% of the bed is at the sides, 20% of it between 2 and 8 kHz. Striking in the middle only would keep that much more of the bed out, under 1 dB here. It costs almost nothing and is worth more the wider the mix; one narrow recording does not say how much.
- **By what a drum sounded like the last time it was hit.** Drums repeat and beds do not repeat the same way. A picture of each drum's first tens of milliseconds, learned as the song goes, would say how much of a band a hit should be even where the bed hides it. It is the one idea here that could leave the line with no key. Not tried. The published kin are drum splits by learned spectral pictures; none has been read first-hand.
- **By a small learned model.** As far as is known here, and not checked, it is what parts drums from a mix in the products that truly do. It needs recordings to learn from that may be used for it, and a model small enough to run in a limiter's own delay. Neither is to hand.

## Where it is under

- **A note foretold to go on, that did not, can still be in the rest**, though no longer over the sound around it: the parts are bounded, the foretelling is not mended.
- **On a real band, with no key, the split takes little of a hit.** 3.8 dB of every hit's first 10 ms in the middle of 23 bands, from 1.0 to 10.9 ("Twenty-three bands"), where its bands would let 11.5 through were each share known exactly. What is missing is how much of each band is the hit, most of all under 211 Hz. Remembering the drum's last hits does not supply it.
- **In a pushed mix the foretelling brings the bed with a hit.** 2.4 to 2.7 dB more of it than no foretelling in the middle of 23 bands pushed 12 dB, and up to 7.5 dB on one recording at 12 to 18 dB. It is trusted only where it has been right, which made it safe and took off about a decibel; it is still not fitted in level to what arrives. Step 6.
- **A new note is not foretold for a fifth of a second.** A chord that starts with a hit, as chords do, is no better parted from it than before. Nothing wrong is made of it in that time any more. Step 7.
- **Notes that move are not foretold.** Vibrato, tremolo and glides are taken out by a few decibels where a steady note is taken out by 70. Step 7.
- **A new note and a burst of noise are shut out alike.** Length ends a strike, and has to be short enough to let a new note go. A hat's tail goes with it. Step 8.
- **The reading is busy on a dense mix**: 37 to 47 strikes a second begun away from the hits counted, on the one such recording.
- **A faint strike in a busy band is missed about half the time.** One 6 dB over steady noise at its own pitch is found 19 to 25 times in 40, and one 10 dB over every time.
- **Fast sweeps read as strikes.** Above 5 octaves a second a sweeping tone begins to, in full by 20.
- **`most` is full for a faint swell**, as said above.
- **`share` is small for a short click on a loud note** (0.14 to 0.17), because a click has little power even when it sets the peak. Whether a limiter steers better by power or by peak is settled when the limiter takes it (`docs/limiter.md`, Stage 1), not guessed here.
- **It costs 2.6% to 3.5% of a core,** about a tenth more than before each band was looked at as it waits.
- **The reading misses hits under some beds**: half the snare hits under a jazz combo, 10 of 13 under a solo trumpet.
- **The 23 bands are half a minute each, in one channel**, their hits found by the tests' own finder and not the set's annotations, and pushed by a plain limiter of the tests' own. The hint is the kit's own, and less than the bands allow. The other sets are two short recordings, four beds with one snare laid over them, and one finished mix of the owner's.
- **None of the leaders has been measured on any of it.** The reference is a paper's method, written here from the paper. Step 8.
- **Nobody has listened to either part.** Every figure here is a sum. Whether the strikes sound like strikes is not known, nor what the foretelling's mistakes sound like.

## What it costs

As a plugin would have them, on a chord with a burst of noise five times a second, both sides, at 48 kHz (`cargo test --release -p kit-dsp --test transient_cost -- --ignored --nocapture`): the reading 151 ns a sample, 0.73% of a core; the split, with both its readings and the foretelling in it, 600 to 650 ns, 2.9% to 3.1%, and its slowest 16 samples 11% to 13% of their time (`docs/performance.md`). The reading is built twice, once for any processor and once for one that does four doubles at a time (AVX2), chosen once as it is made; a test holds the two to the same numbers to the last bit. With the foretelling judged before it is used, on 8 December, the split was 527 to 665 ns on the same machine, 2.5% to 3.2%: no more than the machine's own spread from run to run.

## What is not taken, and why

- **Eventide's way** (US 10,430,154 B2, to about September 2037): sorting the spectrum's peaks by how still they hold from frame to frame, and the two-dictionary alternative its patent names.
- **The structure tensor** (Fraunhofer, US 10,770,051), which handles vibrato best in the one blind test. The research suggested it as an option for the offline reference; it is patented, so it is not one.
- **Linear phase band filters in the reading**, which ring before a strike. The split's bands are linear phase and do not ring: a running mean cannot.
- **Neural separators** in the sound's path.

The foretelling is nearest in idea to Eventide's, whose patent calls the tonal part of a sound what is stable and predictable. What the patent claims is a way of finding it: picking the peaks of each frame's spectrum, checking each for coherent phase, matching peaks from frame to frame along tracks, and calling a peak tonal past a threshold of stability. None of that is here. There are no peaks, no tracks and no threshold: every bin is foretold by a sum learned by least squares, and what was foretold is subtracted from the sound. That foretelling as such is older than the patent is in the sources below. This is a reading of a patent by someone who is not a lawyer.

Free to use, by their dates and their publication: the difference of two followers, median filtering (2010), the two-stage split (2014), the soft masks (2017 to 2023), the codecs' detectors, and bands made as differences of smoothings, which is as old as image processing. None of this is a lawyer's opinion.

## Not verified

- No SPL patent could be found; one was said to exist in 2005.
- spiff's latency and cost are one reviewer's measurement.
- Punctuate's and Ozone's delays are not published.
- Many products were not read at all: Sonnox Envolution, Native Instruments Transient Master, Waves Trans-X and Smack Attack, Boz Transgressor, Kilohearts, Zynaptiq, Soundtheory, sonible, Melda, Voxengo, Flux, elysia, Cableguys and others.
- That nobody has published the foretelling as it is done here. One search found the idea and not the arrangement.
- Of the papers, these were not read first-hand: Bello and others' 2005 tutorial, Dixon 2006, Ono 2008, Verma and Levine, Daudet and Torrésani, Fastl and Zwicker directly.
- Every threshold in the tests is this project's own, drawn from what the ear masks. None is an industry's.
- The figures on played sound are from two short recordings, and the three things tried outside the kit were tried in a script that is not kept here: their figures are a first look, not a measurement anyone can run again from this repository.
- The 23 bands were cut and laid together by a script that is not kept here, since the set may not be passed on: anyone with the set can make them again from what "Twenty-three bands" says, and not otherwise. The first two things tried on them and not kept were tried in the kit's own code and taken out again. The exact shares, the learned judge and the remembered hits were worked out in scripts that are not kept here.
- What the drums and bass of the owner's song are in the print the limiter is fed is an estimate, off by about 6 dB of the drums. The chain of our own is exact and is not the owner's chain. The two scripts that made the sets are not kept here, nor is any sound of the song.
- The hits in a recording are found by a simple rule (5 ms of the drums 9 dB over the 20 ms before): it finds kicks and snares and misses most hats.

## Sources

- The open recordings: https://github.com/librosa/data, each file with its own licence and credit beside it. Used: Brahms, Hungarian Dance no. 5, US Army Strings (public domain); Kevin MacLeod, "Vibe Ace" (CC BY 4.0); Adam Drese, "Jesu geh voran" (CC BY 4.0); Mihai Sorohan, "solo trumpet 06" (CC BY 4.0); Brian McFee, an accelerating snare from a sample by sakebeats (CC BY 4.0). None is kept in this repository.
- StemGMD: https://zenodo.org/records/7860223
- MDB Drums: https://github.com/CarlSouthall/MDBDrums
- The rock recording: six seconds of The Easton Ellises, "Falcon 69", with its drums, bass, other and voice as separate sounds, as shipped inside the `stempeg` Python package (a MUSDB18 sample, coded as AAC). The piano notes: the test sounds shipped inside the `simpleaudio` Python package. Both were used on the machine that ran the tests and neither is in this repository.

- Fierro and Välimäki, "Enhanced Fuzzy Decomposition of Sound Into Sines, Transients, and Noise", JAES 71(7/8), 2023: https://arxiv.org/html/2210.14041v2
- Eventide's patent, US 10,430,154 B2: https://patents.google.com/patent/US10430154B2/en
- Eventide SplitEQ 2 user guide: https://downloads.eventideaudio.com/manuals/plug-ins/SplitEQ+2+User+Guide.pdf
- Eventide on structural effects: https://www.eventideaudio.com/blog/an-introduction-to-structural-effects/
- oeksound spiff manual: https://oeksound.com/manuals/spiff/
- spiff measured in review: https://gearspace.com/board/reviews/1378684-oeksound-spiff.html
- Newfangled Punctuate: https://www.eventideaudio.com/plug-ins/punctuate/
- Tone Projects Uni-L manual: https://www.toneprojects.com/download/Tone_Projects_Uni-L_Manual.pdf
- iZotope on limiters and transient emphasis: https://izotope.com/community/blog/an-introduction-to-limiters-and-how-to-use-them
- SPL Transient Designer, reviewed: https://www.soundonsound.com/reviews/spl-transient-designer
- SPL Transient Designer manual: https://spl.audio/wp-content/uploads/transient_designer_2_9946_manual.pdf
- Böck, Krebs and Schedl, online onset detection compared, ISMIR 2012: https://www.cp.jku.at/research/papers/Boeck_etal_ISMIR_2012.pdf
- Böck and Widmer, SuperFlux, DAFx-13: https://www.dafx.de/paper-archive/2013/papers/09.dafx2013_submission_12.pdf
- Röbel, transient detection by a peak's centre of gravity: http://articles.ircam.fr/textes/Roebel03a/index.pdf
- Fitzgerald, median filtering, DAFx-10: https://arrow.tudublin.ie/cgi/viewcontent.cgi?article=1078&context=argcon
- Driedger, Müller and Disch's split, as taught: https://www.audiolabs-erlangen.de/resources/MIR/FMP/C8/C8S1_HRPS.html
- Fraunhofer's patent, US 10,770,051: https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10770051
- Opus's transient detector, in its source: https://github.com/cisco/opus/blob/master/celt/celt_encoder.c
- HS-TasNet, a neural separator at 23 ms: https://arxiv.org/abs/2402.17701
- Moore on masking in time: https://www.math.ucdavis.edu/~saito/data/auditory/moore_psychoacoustics.pdf
- Fenton and Lee, a model of punch, JAES 67(6), 2019: https://www.researchgate.net/publication/333687748_A_Perceptual_Model_of_Punch_Based_on_Weighted_Transient_Loudness
- The drum sets and their licences: https://www.idmt.fraunhofer.de/en/publications/datasets/drums.html
- Daudet, "A review on techniques for the extraction of transients in musical signals", CMMR 2005, on transients as what cannot be foretold: https://www.institut-langevin.espci.fr/IMG/pdf/Daudet_CMMR05.pdf
- Not read again for this, and cited from memory: Widrow and others, "Adaptive noise cancelling: principles and applications", Proc. IEEE, 1975 (the adaptive line enhancer); Bello, Duxbury, Davies and Sandler, "On the use of phase and energy for musical onset detection in the complex domain", IEEE Signal Processing Letters, 2004.
