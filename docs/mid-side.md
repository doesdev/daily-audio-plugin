# The middle and the sides

Several plugins here take a stereo sound apart into its middle and its sides, do something to one that the other steers, and put them back. That is where their character comes from. It is also a technique that punishes carelessness: anything that treats the two halves differently when it was not meant to shows up as sound leaking between left and right. This is what the kit does about it, what a plugin must do, and what is held to by tests. The research behind it was done for the owner on 2026-11-30.

## What goes wrong, in one formula

Say the middle comes through a plugin as `Hm` and the sides as `Hs`. Put back together, a sound that was on the left alone is on the left as `(Hm + Hs) / 2` and has leaked to the right as `(Hm - Hs) / 2`. So the leak is the difference between the two halves over their sum, and nothing else. `kit_dsp::leak_db` works it out:

| The sides against the middle | Leak |
| --- | --- |
| 0.1 dB louder or quieter | -45 dB |
| 1 dB | -25 dB |
| 3 dB | -15 dB |
| 1 degree later | -41 dB |
| 25 degrees | -13 dB |
| 90 degrees | 0 dB: the sound is everywhere |
| one sample late, at 12 kHz | 0 dB |

The level figures are Michael Gerzon's (Studio Sound, July 1986). Two things follow from the algebra that are worth knowing by heart:

- **What is heard in mono is the middle alone.** Left plus right is twice the middle, whatever was done to the sides. A process on the sides is never heard in mono, and what it adds, harmonics and folded tones alike, comes out opposite on the two sides.
- **What is done to the middle is on both sides alike.** Bend the middle and a sound that was on the left alone has harmonics on the right.

## What the kit does

**Halves, and nothing cleverer.** `kit_dsp::encode` is half the sum and half the difference, and `decode` the sum and the difference. A half is exact in a float. Neither half is ever louder than the louder side, and a sound in the middle drives a valve exactly as hard as it would drive one side. Rotating the axes to follow the sound, or taking the centre out by its spectrum, were looked at: each moves the picture or adds delay, and neither is cleaner at rest.

**Only the change meets a filter.** `kit_dsp::Oversampled` works out what a bend adds, its output less its input, at the high rate, brings that back down, and adds it to the sound itself made late by a whole number of samples. So the half that is bent and the half that is not are late by the same count and have the same level to the top of the band, and a bend that does nothing gives back the very samples. Had the bent half gone through the filters whole, their droop near the top would have been a mismatch between the halves: half a dB of it is -30 dB of leak up there.

**A setting arrives.** `kit_dsp::Smooth` eases a gain to where it was put and then is exactly there. Before, a float's last step left a gain put back to one a hair under it for good, which between two halves is a leak of about -100 dB with every setting at rest.

**A filter on one half is matched on the other.** `kit_dsp::SideCut` takes the low end off the sides and gives the middle the same turn of phase with all of its level, so the two differ in level alone. It falls at 12 dB an octave, or at 24 with the middle turned as far again to match. It is for a corner that is set and left. Every plugin with Sides from uses it.

**Hearing and weighing.** `kit_dsp::MidSide` is the one solo and the one balance. The balance only ever turns a half down, so it is a width control and not a level one, and at its middle both gains are exactly one.

## What a plugin must do

1. Take the sound apart and put it back with the kit's `encode` and `decode`, or the same sums written out. No other weights.
2. Run anything that bends through `Oversampled`, and make the other half, and whatever the bent half is mixed with, wait `delay()` samples: a whole number, the same for both.
3. Leave no filter, gain or delay on one half that is not on the other, unless it is the effect itself. Where it is the effect, say so in the plugin's `NOVELTY.md`, with its leak from the table.
4. Scale both halves by the same level matching and the same output. A gain worked out for one half alone changes the width.
5. Mix against the sound made as late as the wet sound, and turned as the wet sound is turned if it is turned at all.

## What the suite holds every plugin to

- `at_no_mix_it_gives_back_what_it_was_given`: with Mix at nought and its own levels at nought, what comes out is what went in, as late as the plugin says, on both sides, to 120 dB. A path a sample out, a filter left on a half, or a dry sound not made to wait fails it. A plugin with a stage of its own after the Mix, a limiter's ceiling, names in `Plugin::PAST_THE_MIX` the settings that put that stage at rest, and the check is made with them so; the plugin's own tests then say what the stage does at no mix (Brimful's do).
- `a_half_heard_alone_is_that_half_alone`: the middle alone is the same on both sides and the sides alone opposite, to 100 dB.
- `block_size_is_not_heard`, which was already there.

Each has a plugin in `kit/test/tests/teeth.rs` built to fail it.

## Where the line-up stands

| | What it does to a half | Is that the effect? |
| --- | --- | --- |
| Undertow | Bends one half through a valve the other half's bass moves | Yes |
| Ironside | A low corner on the sides that the middle's bass moves, fast; and, with its transformer window driven, the middle through a core of its own | Yes. The corner is a filter on one half, unmatched, on purpose: matching it would turn the middle's phase at the bass's own rate, which is heard in mono. With the window at rest the middle is untouched |
| Cone Rider | A delay on the sides that the middle's bass moves | Yes |
| Hand-Me-Down | Nothing apart: both halves are cut and joined alike | |
| Aftersound | An instrument: it makes its two halves | |
| Lodestone | Nothing apart: left and right alike, each its own core and its own memory | |
| Quench | An instrument: it makes its two halves, each note an oscillator a side, alike until Spread sets their leaks apart | Yes. With Spread and Tie at nought the two sides are the same note, held by a test |
| Stillwide | Adds to the sides the middle made apart from itself (smeared, parted by pitch, one echo, a quarter turn behind, or the first echoes of a small room), as much as how still the note's pitch is says; the middle is left as it came, but by the quarter turn, which turns the phase of both halves alike and leaves every pitch as loud | Yes. Nothing is filtered or delayed on either half alone: a new sound is put on one. Its test that the middle is left as it was holds to 100 dB. Out Wide and Elbow Room do the same |
| Cleave | Cuts the middle into its even and odd harmonics (the middle and itself half a period late), bends each through a colour of its own and puts their difference on the sides; the input's own sides wait as long and are not bent | Yes. The difference between the halves is the effect: with Split at nought the two sides are the same to the sample, and with the colours at rest what is heard in mono is the note as it came, to 40 dB, both held by tests |
| Roundabout | Puts on the sides each part of the middle's own spectrum, turned up and down by where that part is in its beat; the middle is left as it came, only later, unless Swell is moved | Yes. The sides are made from the middle in linear phase and are as late as it is, so a part on one side is there by level and not by delay. That the middle is left alone is held by a test to 100 dB |

All five effects pass both checks.

## Where what is added lands

Two more checks, which a plugin calls with the settings that drive it hardest and the half it bends (`kit_test::checks`):

- `the_half_not_bent_is_left_as_it_was`: the other half comes out the very sound that went in, to 100 dB. For a plugin that bends the sides this is the proof that nothing it does is heard in mono.
- `nothing_is_put_on_a_half_that_was_silent`: with nothing on the half it bends, it puts nothing there: no hum from the bass that steers it and no steady offset from a valve off its rest.

What a valve leaves standing on a half that has a sound on it is taken off by the valve itself, in a way that leaves the low notes of that half where they were, so the two halves still agree in the bass (`docs/tone.md`, "The offset").

Undertow passes both leaning either way, and Ironside (with its window at rest) and Cone Rider pass both for the sides. Measured on 2026-12-01; nothing had to be mended.

## Seeing it, and keeping bass in the middle

Every plugin with the listen pills has, under them, a line that shows how alike the left and the right are, from minus one to one, and a button that opens the Stereo sheet: left against right as a picture, the peaks of the middle and the sides, and Mono, which is the pills' Mid by another name, since the middle alone is exactly what one speaker plays.

The number is measured in the plugin, from every sample that goes out, over the last third of a second unless Settings says further or nearer (`Scope::compare` and `look_back`; as it comes, the same sum and the same window as `kit_dsp::Correlation`), and sent to the page with the sound. So it is a measurement and can be quoted as one. It is only measured while an editor is open. A page sent no number, as by a host of an older build, works one out from the last 43 ms it was sent, which is a guide for the eye and no more. A plugin that needs to act on the number uses `Correlation` itself.

The picture remembers a second of sound. What is playing now is drawn as it always was, and what came before it is a haze behind, fainter the older it is and gone after a second, so a sound that swings wide for a moment is seen to have. The second is counted in sound and not by the clock: the host says how many samples have gone by with each lot it sends, the page keeps only the ones that are new, and a host that stops sending leaves the picture as it stood. Round all of it is a faint line that never draws in while the sheet is open: the furthest the sound has reached each way, as it was drawn at the time, with nothing it did outside it (`furthest`, `roundOf`).

As it sits, the sheet is that picture and its figures. Given the whole window, by the button beside Done, it has room for more (`stereo-wide` and `stereo-fan` in the gallery):

- **Dots or Fan**, two pills under the picture. Dots is every sample a dot: the shape of the sound. Fan is how far the sound reaches in each of sixty-one directions, a ray for each, with the furthest each reached in the second gone fainter behind it (`fanOf`). It is read at a glance and it loses the shape, which is why it is the second and not the first. The choice is kept while the editor is open.
- **Alike, the last ten seconds**: the number drawn against time, newest at the right, and filled in red wherever it was under nought. The number on the glass only says where it is; a moment out of phase that has passed is still here to be seen. It is gathered whether the sheet is open or not (`alikeTrace`). Beside it is **Leans** over the same ten seconds, the left over the middle and the right under it, 12 dB to each edge.
- **On the sides, by pitch**: from 20 Hz to 20 kHz, how much of the sound at each pitch is on the sides, nothing at the bottom and all of it at the top. A sound in the middle is nought, one side alone is a half. Where the plugin has **Sides from**, its corner is a line on this strip, and pressing or dragging anywhere along it puts the guard there: bass on the sides is seen where it is and the guard is put under it. The figure beside it is the same setting, for the keyboard. While the guard is at work, how much was on the sides before it is dashed over what is left, so between the two lines is what it takes: `MidSide::watch` keeps both halves as they go in, weighed as what goes out is (`kit_dsp::Tap`, `Block::guarded`), and the suite holds every plugin with the guard to it (`what_the_guard_takes_can_be_seen`). Under the strip, in five bands with a line at each border, are the two numbers of the glass for that band alone: how alike the sides are, red under nought, and which is the louder and by how many dB. So a low end that is out of phase under a top that is not, or a cymbal that pulls the whole mix to one side, is seen where it is. Under each pair, fainter, is the furthest that band went over ten seconds of sound: the least alike it was, and the most either side was the louder by (`furthestBands`).

The pitches are worked out off the audio thread (`kit_webui::spread`), some ten times a second, from the last third of a second the scope keeps of what went out (`kit::LONG`, 16,384 samples), in forty-eight steps of a fifth of an octave. A third of a second is what tells 40 Hz from 50; at 192 kHz the same samples are 85 ms and the lowest steps share what they are given. The five bands are the same span in equal parts, with borders near 80, 320, 1,260 and 5,020 Hz until they are moved, worked out from the same two transforms (`Spread::bands`), so they cost next to nothing more. They are not narrower because how alike two sounds are cannot be told from one line of a transform: any one line is alike or is not. The borders are dragged, or moved by the arrow keys, no nearer each other than an octave, which is what the numbers need to fit; a double click puts all four back. Where they are is how the sound is looked at and no setting of it, so it is kept on the machine for every editor and told to the plugin's side (`Scope::part`).

**Sides from** (`kit::sides_from`) is the guard for bass on the sides, and `MidSide::weigh` does it with `SideCut`, last of all, before the balance and the solo. Off, the very samples pass, so the null at no mix holds. On, the middle is turned in phase with the sides, so the null at no mix does not hold and is not claimed: the suite checks instead that the bass has left the sides and that the middle and the top are as loud as they went in (`the_guard_keeps_the_bass_in_the_middle`).

**Sides slope** (`kit::sides_slope`), beside it, is a second slope of 24 dB an octave and a third of 48. The sides go through second order stages, two or four, in place of two first order ones, a Linkwitz-Riley of the fourth order or the eighth, and the middle through the all-passes whose turn is what those add up to: at the corner half a turn or a whole one where the gentle slope's is a quarter. So the halves are as alike as before, to under half a degree at any pitch, and differ in level alone. An octave under the corner the sides are 24.6 dB down and 48.2 where they were 14, two under it 48 and 96 where they were 24.6, and an octave over it they have lost 0.5 dB and nothing to speak of where they had lost 1.9. It starts at the gentle slope, which is what every song made before it has. Changed while it plays, both slopes run until the new one has heard enough to be right and then one is faded to the other in 20 ms; at any other time only one is worked out. The suite holds every plugin with the guard to all three (`the_guard_falls_as_fast_as_it_says`).

**Sides makeup** (`kit::sides_makeup`) is how much of what the guard takes goes into the middle, from none, where it starts, to twice (`MidSide::make_up`). Put in as it is it would be wrong three ways: a bass on the left would come back twice over, one on the right would be taken from the middle, and how much of a wide one came back would be chance. A gain on the middle's own bass, which is what a makeup usually is, has to follow the sound and has nothing to turn up where the bass is opposite on the two sides, which is where it is missed most. So what is taken goes in a quarter of a turn from what is there, by a pair of all-passes whose turns stay that far apart, within 1.4 degrees from an eighth of the corner to one and a half times it. Then the two add as powers do whichever way round they were, with no gain that follows anything: at 100% a bass on the left, on the right, leaning, or opposite is as strong over both speakers as it was, within a quarter of a dB of what the slopes themselves allow. What they allow is a dip round the corner, where what is under it and what is over it add up to one but their powers do not: 1.2 dB for a bass on one side and 3 dB for one that is opposite, at the corner itself, and about half a dB or less an octave under it at the two steeper slopes. A bass that is as wide as it can be, the sides a quarter turn from the middle already, is as strong only on the average. The price is a turn of phase in the low end, the middle and the sides alike, on top of the guard's own; so with some of it set a render at its best is without the guard's turn and not without this one. At none of it neither is there, and the samples are the very ones the guard gives. It costs about a tenth of a percent of a core at 48 kHz on top of the guard's own twentieth to eighth, and nothing where it is not used. The suite holds every plugin with the guard to it (`the_guard_gives_back_what_it_takes`).

The headphones beside those play only what the guard takes, on the sides it was taken from, whichever half was being listened to. It is asked for as a band heard alone is (`Scope::hear`, `Block::hearing_guard`): never a setting, not in a render, and gone with the sheet.

**Sides taken** (`kit::sides_taken`) is how much of the bass on the sides the guard takes, from all of it, where it starts and what every song from before it has, to none (`MidSide::take`). Part of it turns the sides down under the corner and leaves them there: at half of it they are 6 dB down in the end, 4.4 an octave under the corner at the gentle slope. What is given back is given back after the middle and the sides have both been turned, so the two are in step at every amount, to under half a degree, where giving back what came in would not be. What the makeup puts in the middle is worked out for what is gone as power and not as level (the square root of one less the square of what is left), so a bass made up in full is as strong at any amount, and the headphones play only what is gone. At all of it the samples are the ones the guard gave before there was an amount.

**Sides from, higher** (`kit::sides_higher`) is where the corner is when that is over 300 Hz, up to 20 kHz. It is a setting of its own because a range is kept in a song, and automated, as how far along it is: a longer **Sides from** would have moved every corner there is. The guard sits at the higher of the two (`kit::sides_corner`), and the page shows them as one number and one line on the strip (`cornerMoves`): up to 300 Hz by the first alone, over it by both, so going from one to the other is no jump. In a host's list of settings they are two. The suite holds every plugin with the guard to both (`the_guard_takes_as_much_and_goes_as_high_as_it_is_asked_to`).

The slopes are a list of three for good. A list is kept as how far along it is too, so a fourth would move what the third means.

### Beside the one that is here

Brainworx bx_digital V3's Mono Maker was measured on 1 January 2027 at 48 kHz, its corner at 120 Hz, one side alone played into it. The sides are 3.0 dB down at the corner, 12.3 an octave under it and 24.1 two under, so it is close to our gentle slope (6 at the corner, 14 and 24.6). What differs is the turn: it filters the sides and leaves the middle alone, so the sides stand 93 degrees from the middle at the corner, 45 an octave over it, 21 two over and 10 three over. A sound on the left alone, an octave over the corner and out of the guard's way, is then no longer on the left alone: 45 degrees leaves about 7.7 dB between the two speakers. Ours stands under half a degree apart at every pitch. It lifts the middle by about half a dB under the corner whatever the bass does, and its corner goes from 20 Hz to 22 kHz.

## The guard in a render at its best

Playing, the guard gives the middle the sides' turn of phase so the two stay in step. That turn is all it costs, and a render at its best (`docs/quality.md`) does not pay it: there the guard is a filter with no turn of phase at all (`MidSide::straighten`). The sides lose exactly what the guard takes from them when playing, at either slope, the same gain at every frequency, and the middle is not touched: it waits, and that is all.

It costs latency, 5 to 40 ms by how low the corner is and how steep the slope, which the plugin tells the host for the render. So it is decided when the render starts, from the settings as they stand: a guard that is on then is straight for the whole render, and follows its corner if that is moved. A guard that is off when the render starts and automated on part way through is done the playing way, since by then the host has been told a latency. Five plugins have it: Undertow, Ironside, Cone Rider, Cleave and Bifilar. The suite holds them to it (`rendering_at_its_best_the_guard_turns_no_phase`). 40 ms is not quite long enough for the steeper slopes at the lowest corners: the second at 20 Hz leaves 5 dB more on the sides at 10 Hz than playing does, and the third, which is longer in time, leaves them 27 dB down an octave under a corner of 30 Hz where playing they are 48 down. From 40 Hz up it is within 5 dB of that, and by 60 within about one.

## What is not done yet

- Clipped samples marked in the picture, and a third way to draw it (`kit/benchmarks.json`, `stereo-meter`, which says where this is under the leaders).
- A guard with no turn of phase while it plays, at the price of latency: it has that only in a render at its best, and in the five plugins that have such a render. Tone Projects Basslane Pro has it as a choice. Kit EQ cuts the sides alone in linear phase as it plays, at any slope.
- A guard that gives back only the bass that would cancel in mono, as it comes, which Basslane Pro has. Ours puts back what it takes whichever way it stood.
