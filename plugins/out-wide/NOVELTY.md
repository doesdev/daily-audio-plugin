# What is new about Out Wide

## What is new

Out Wide puts out wide only what your part does not usually do. It learns how loud each place in the bar usually is, over the last few times round, and where a moment goes past that by more than Margin, a fill where there is usually nothing or a hit harder than that beat usually is, it opens that moment out to the Strays width, made from the sound's own middle and put on the sides alone; then it closes back over Close. The groove as it always goes stays as wide as Usual, which is the middle at the default, however loud its accents. So a drum loop keeps its kick and snare in the centre and the fill at the end of the phrase bursts out across the speakers, from one take and with no automation, and in mono the sound is as it came in, at every setting. Another track's habit can say what strays.

What opens the width is not the level against a threshold, not a shape drawn on a grid, and not a transient, but how far a moment goes past what is usual at its own place in the bar.

## Nearest existing things

- **Cableguys WidthShaper 3** (https://www.cableguys.com/widthshaper): width in three bands moved by shapes a person draws, synced to beats and bars, by envelope followers ("Increase the stereo width as volume increases") and by audio triggering that "tightly tracks the rhythm of drums, loops, instruments". The nearest found: width that moves in time with the bar. Its shape is drawn by hand and plays the same every bar, or is started by every hit alike; nothing in it learns what is usual at each place, so it cannot open for a fill and stay shut for the same hit played where it always is.
- **This line's own Off Script** (`plugins/off-script`): the same habit (the kit's), answering what strays with an echo a note later. Out Wide answers it with width, at the moment itself and not after it, which is why it is late by the habit's lookahead and Off Script is not.
- **This line's own Stillwide** (`plugins/stillwide`): the same way of making the sides from the middle (now the kit's, `kit_dsp::Smear`), steered by how still the pitch is. Stillwide opens on held notes; Out Wide on what strays from the groove.
- **Raising Jake Studios SideMinder 2** (https://www.kvraudio.com/product/sideminder-2---dynamic-stereo-width-maximizer-by-raising-jake-studios): a dynamic width maximizer whose detectors "turn down the width when it detects the signal is going into negative correlation". It follows the correlation of the sound now, to keep it safe; no bar, no habit.
- **Das, "An Open Source Stereo Widening Plugin"** (DAFx 2024, https://dafx.de/paper-archive/2024/papers/DAFx24_paper_92.pdf): a widener with a transient detector on "an adaptive threshold" from a running mean of the envelope, used to let hits through dry so they are not smeared. It narrows on every hit; Out Wide widens on the hits that are out of the ordinary and leaves the usual ones alone.
- **Softube Widener** (https://softube.com/user-manuals/widener) and **HoRNet ZeroWidth** (https://www.hornetplugins.com/plugins/hornet-zerowidth/): five algorithms with an Amount and a side Width, and a Widening percentage with a side EQ learned once over a pass. The width is a setting; nothing in either moves it with what the part does.
- **Adaptive digital audio effects** (Verfaille, Zölzer and Arfib, IEEE TASLP 2006): any feature of the sound may steer any setting, width included. Expectation by place in the bar is not among the features it maps.

## Where I looked

- The web, by what it does: "stereo widener plugin widens only transients or accents dynamic width envelope", "plugin stereo width changes on drum fills groove deviation bar position adaptive", "dynamic stereo widener plugin width follows level threshold louder wider".
- Plugin Boutique's and KVR's stereo width categories through those searches: Softube Widener, WidthShaper 3, Dynawide, SideMinder 2, PanShaper 4, StereoSavage 2, STEREOVAULT, XyloWidth, Wide by Kern Audio, Crave Stereo Enhancer, ZeroWidth. Pages read: Softube Widener, WidthShaper 3, SideMinder 2, ZeroWidth and the DAFx 2024 paper.
- Off Script's search (`plugins/off-script/NOVELTY.md`), which went through dynamic and adaptive delays, groove trackers, papers on musical expectation and patents on effects keyed to a learned pattern, and Stillwide's (`plugins/stillwide/NOVELTY.md`), which went through wideners steered by the sound.
- Not read: Dynawide's and Polyverse Wider's own pages, which the run could not open. Not looked at: Google Patents for this exact technique (Off Script's patent search was for an effect's amount set by how far a level departs from a learned profile of the bar, and found none); Max for Live, where a person could patch a groove follower to a width by hand.

## What would change this

- A widener, imager or panner whose width or position is set by how far a moment departs from what earlier bars held at the same place, in a product or a published patch.
- A patent on a spatial effect's amount set by a departure from a learned profile of a musical period.

## Against the best of its kind

The kind is a stereo widener. Softube Widener and WidthShaper 3 are the leaders it is set against (`benchmark.json`), ZeroWidth beside them.

- **The picture**: exceeds. One time round the part seen from above: each moment of the bar standing on the centre line as wide as it was put, the groove a thin line down the middle and what strayed opening out across, over a lane of how loud each place usually is and was this time. Softube Widener shows a goniometer and a correlation meter of the sound now, WidthShaper the shape a person drew; neither shows why a moment is wide.
- **Precision**: meets, with every setting a kit value.
- **Compare and recover**: meets: undo, redo and A/B, saved with the project.
- **Explains itself**: meets: a line in the foot for every setting, and the glass says in words what it has learned.
- **Fits the screen**: meets.
- **Character**: meets: the house look.
- **Presets**: under: six, where WidthShaper ships a library.

Also under: one way of widening, where Softube Widener has five, and no bands of width of its own, where WidthShaper has three (the kit's Mix by band can keep the lows dry, and the kit's guard keeps bass off the sides). It is 32 ms late, as the habit must hear past a moment before it answers for it, so it is not for playing live. What it learns is forgotten when the song starts again, and a part that never repeats has no habit, so either everything strays or nothing does. The first time round nothing opens.
