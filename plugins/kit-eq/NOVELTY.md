# What is new about Kit EQ

## What is new

Nothing, and it is not meant to be. Kit EQ is a piece of the kit given away on its own, as Kit Valve, Kit Iron, Kit Sides, Kit Meters and Kit Room are. Every Daily Audio Plugin that shapes tone by bands does it with `kit_dsp::Eq` (`docs/eq.md`); this is that equaliser with nothing before it and nothing after. The owner's decision of 3 December 2026 is that the kit's pieces that make sense alone are always free, and on 4 December the owner asked for an equaliser built to stand beside the best and given away. So the daily run's promise of novelty does not apply here, and this file says so rather than dressing an equaliser up as an invention.

What it does that is worth saying plainly is in `docs/eq.md`, with the figures: curves fitted to keep their analog shape to the top of hearing with no latency, bands that follow the level and stay the band they would be if set there outright, a phase that is an analog equaliser's to the top for 64 samples of latency, linear phase that fits a small buffer, and linear phase for the high bands alone, with the low ones exact and nothing before their notes at 40 ms.

## Nearest existing things

- [FabFilter Pro-Q 4](https://www.fabfilter.com/help/pro-q/using/processingmode): up to 24 bands of bell, notch, shelves, cuts, band pass, tilt, flat tilt and all pass at any slope from 0 to 96 dB an octave and a brick wall on cuts; zero latency, natural phase and linear phase modes, its zero latency mode matching the analog magnitude 'nearly perfect, except for a small deviation above 18 kHz'; dynamic bands and spectral dynamics; mid, side, left and right per band; an analyser with collisions and spectrum grab; auto gain; EQ match.
- [Three-Body Technology Kirchhoff-EQ](https://www.threebodytech.com/en/products/kirchhoffeq): 32 bands of 15 shapes at continuous slopes, a 'robust Nyquist-matched transform' on every shape, 64 bit throughout with a 117 bit option, switchable 2x oversampling, zero latency, analog, mixed and linear phase, dynamic bands with two thresholds and relative detection, and 32 curves of old units as their linear parts.
- [ZL Equalizer 2](https://zl-audio.github.io/plugins/zlequalizer2/manual/): free and open. Up to 24 bands of 11 shapes at 6 to 96 dB an octave, six filter structures including matched and zero phase (with a warning not to automate the matched ones), dynamic bands with a sidechain filter, stereo, left, right, mid and side per band, an analyser, and three kinds of gain compensation.
- [TDR Nova](https://bedroomproducersblog.com/free-vst-plugins/dynamic-eq/): free. Four bands and two cuts, each band dynamic with an external sidechain, a spectrum, and gain compensation.

## Where I looked

The makers' own pages and manuals for FabFilter Pro-Q 4, Three-Body Technology Kirchhoff-EQ and ZL Equalizer 2, and a round-up of free dynamic equalisers for TDR Nova, searched on 4 December 2026 when the kit's equaliser was built. What was found is in `docs/eq.md` and in `kit/benchmarks.json` under `eq`, with each source.

## What would change this

Nothing would make it new. What would change whether it is worth giving away is a person setting it beside ZL Equalizer 2 and TDR Nova, which are free too, and finding it has nothing of its own to say. Nobody has listened to it yet.

## Against the best of its kind

Against Pro-Q 4, Kirchhoff-EQ, ZL Equalizer 2 and TDR Nova, by `docs/design.md`'s seven:

- The picture: the curve over the sound, a dot a band, and a following band drawn where it was set, where it goes and where it is now. A curve for each part bands work on, several bands moved as one, the sound held still, a peak of it grabbed to make a band, the sidechain drawn for a band that goes by it, any other plugin of ours drawn over it with the columns lit where the two are as loud, and a piano along the bottom. Under Pro-Q 4: another track is chosen again each time a project is opened, and the sound is one spectrum for both sides and not one for each part.
- Precision: every number typed, stepped and fine with Shift, and the curve drawn is the curve heard. A cut goes to a wall, a tilt can be a straight line, a bell can be flat on top or narrow with its gain, and a shelf has a width of its own, goes to 96 dB an octave, or is one of an old circuit's, as a bell and a low cut can be. A band that follows the level can turn only the pitches that stand out in it. A slope is any whole number of dB an octave from 1. Under them in that a pitch moves in whole Hz.
- Comparing: undo, redo, A/B, Match, which measures, Auto gain, which is worked out from the bands at once, for music on average or for the sound you have it hear, and Match once, which puts what was measured into Output. Match tone sets bands so that one sound stands as another does, from the sidechain, from what came in or from a file dropped on it, with how many and how much chosen, and the middle and the sides each by itself if you like. A band can be switched off, and listened to alone, before the bands or after, as loud as you like.
- Explaining itself: every setting says what it does at the foot, and the phase pill says what linear phase costs.
- Fitting the screen: scales whole, three densities.
- Character: the house look and the kit's one equaliser. Curves of nine old units, 27 kinds of band between them, where Kirchhoff-EQ has 32. 26 of those are to be had here within 0.7 dB.
- Presets: twenty-four of its own, for the jobs an equaliser is opened for. Fewer than Pro-Q 4 or Kirchhoff-EQ ship, and set by figures and not by ear.

The engine itself, curve by curve and figure by figure, is in `docs/eq.md`: where it is level with them, where it is under, and what is next.
