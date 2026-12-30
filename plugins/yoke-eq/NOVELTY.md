# What is new about Yoke

## What is new

The bands of an equaliser sharing one core. In a passive equaliser each band has a coil of its own, and the bands lean on one another through the circuit: linearly, at any level. Here the three bands are wound on the same iron, so the flux one band puts into it fills it for all of them. A loud low note under the low band makes the middle and the top harder to magnetise for as long as it sounds: their pitches move up, they widen, and what passes them is marked by the low note. Share is a lever for exactly that, from a core each to one core between them, which no unit and no plugin found has.

It is a narrow claim. Bands that interact are not new, and coils that saturate are not new; bands that interact because they saturate the same core, by an amount that is set, is what is.

Since 0.8.0 it also shows which notes a band will hold. A narrow coil's band pushed by a note above it jumps onto the note and stays there as the note dies, letting go lower than it caught. The coil did that from the first; what was added is the picture of it, the peak leaning over towards the notes it can hold, and the two levels for any note pointed at. The jump itself is old physics and is not claimed as new.

## Nearest existing things

- [The Infamous Duffer](https://ssj71.github.io/infamousPlugins/plugs.html): a Duffing oscillator driven by the input, a spring that stiffens or softens. It has the same jump in it, whether or not its page says so, as an effect and not as an equaliser's band.
- Ramirez, Tokala, Novak, Ablitzer and Melon, a bistable digital audio effect, DAFx 2020: the sound drives a system with two rests. A near relation of this and a different one: there the two are places, here they are two ways of swinging.
- [Pulsar MP-EQ, formerly Massive](https://www.kvraudio.com/product/mp-eq-by-pulsar-audio): a model of the Manley Massive Passive. Its four bands are in parallel and interact by that, and its coils saturate, with a Drive to push them. Each band has its own coil: one band's level does not move another's pitch.
- [Universal Audio Manley Massive Passive](https://help.uaudio.com/hc/en-us/articles/18739889642388-Manley-Massive-Passive-EQ-Manual): the same unit, with its band interdependencies and its coils' hysteresis modelled. The interdependence is the circuit's.
- [The Massive Passive's own manual](https://auto.manualsonline.com/manuals/mfg/manley_labs/stereo_eq.html?p=12): says a coil's inductance falls with loud lows, which makes its low shelf something between an equaliser and a limiter of bass. That is one coil filling, which Yoke's bands do each alone with Share at nothing; the manual also says the unit avoids magnetic coupling between its coils by where they are placed, which is the very thing Yoke does on purpose.
- [Undertone Audio MPEQ-1](https://www.soundonsound.com/news/undertone-audios-mpeq-1-goes-virtual): a saturation control on every band. Each band's is its own.
- [Analog Obsession INDEQ](https://www.kvraudio.com/forum/viewtopic.php?p=9115419): an equaliser of coils with the non-linear part left out on purpose.
- Moro and McPherson, "Approximating Non-Linear Inductors Using Time-Variant Linear Filters", DAFx-15: one coil whose inductance follows its flux, which is how each of Yoke's is made.

## Where I looked

On 5 December 2026: KVR and the makers' pages for passive and inductor equalisers (Pulsar, Universal Audio, Lindell, Analog Obsession, Undertone Audio, Kiive, a new one called Iron Glass); round-ups of passive equaliser plugins; DAFx for inductor models; and one patent search for equaliser bands coupled through a shared magnetic core, which found graphic equaliser patents about ripple between bands and nothing on a shared core. That is three searches and not a survey: a plugin or a patent could exist that they missed.

## What would change this

A plugin, a unit or a patent in force in which two bands of an equaliser are wound on one core, or are coupled by a modelled mutual inductance that saturates. Then this is "that, with a lever for how much", and the first section should say so.

## Against the best of its kind

Against Pulsar MP-EQ, UA's Massive Passive, MPEQ-1 and Warmy EP1A, by `docs/design.md`'s seven:

- The picture: the bands as set and as the core has them now, and the core as one bar each band fills, which none of them draws. Under Pulsar's in having no analyser, a line that is worked out and not measured, and no handle for a band's width.
- Precision: every number typed, stepped and fine with Shift.
- Comparing: undo, redo, A/B, Match, and a Mix that waits.
- Explaining itself: every setting says what it does at the foot.
- Fitting the screen: scales whole, three densities.
- Character: the house look, and a sound that is no real unit's, where the leaders are loved for sounding like one. Nobody has listened to it.
- Presets: five, and five characters of core in the coil's window. Far fewer than any of the four ship.
