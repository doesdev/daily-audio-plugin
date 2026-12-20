# What is new about Force of Habit

## What is new

Force of Habit is a compressor with no threshold. It learns how loud your part usually is at each place in the bar, over the last few times round, and then measures every moment against its own place and nothing else. A hit that is louder than that beat usually is comes back to its usual level, one that is softer is lifted to it, and one that is as it always is passes untouched, however loud it is. So the accents and the ghost notes of a groove keep the distances the player gave them, and only what strays from the pattern is moved. Turned the other way it pushes what is out of the ordinary further out. A hit where there usually is none, a fill, is told apart from a hit that is too loud and is left alone unless you ask. What it has learned can be kept, and is then saved with the project.

## Nearest existing things

- **Sound Radix Drum Leveler** (https://assets.soundradix.com/downloads/Drum%20Leveler%201.1.2%20User%20Manual.pdf): finds each beat and "applies gain to each beat individually to achieve set target level", with two thresholds so that ghost notes and full hits can be told apart, up, down or turned round. The nearest in use. Its target is one level set by hand, the same for every beat of the bar; an accent and the beat after it are drawn to the same line, or one of them is left out. Tempo and bar are not in its manual. Force of Habit has no target to set: each place in the bar is its own.
- **Sonnox Oxford Drum Gate 2** (https://producelikeapro.com/blog/the-drum-plugin-14000-engineers-voted-1-just-got-dangerous/amp/, a review): its leveller "separates loud hits from soft hits using a Split threshold, then moves each group towards Loud and Soft targets". Two lines where Drum Leveler has one, both set by hand.
- **FabFilter Pro-C 3** (https://www.fabfilter.com/downloads/pdf/help/ffproc3-manual.pdf): can have its compression triggered by "a generated pulse, synched to host tempo", and an Auto Threshold that makes the threshold "work input level-independent". It knows the tempo and it knows the level, and does not put the two together: the pulse is the same each beat and nothing is remembered.
- **23DSP PumpComp** (https://23dsp.gumroad.com/l/pumpcomp): a compressor with "tempo-synchronized Attack and Release parameters". The times are in notes; the threshold is a threshold.
- **REPET** (Rafii and Pardo, https://users.cs.northwestern.edu/~zra446/repet.html): finds a mixture's repeating period, makes a model of what repeats and masks the spectrum to part the repeating background from the varying foreground. The nearest idea found: the same comparison of now with one period ago. It takes sounds apart and does not ride a level; nothing in it holds a hit to the loudness its place usually has.
- **Groove templates** (Ableton Live, https://www.ableton.com/en/live-manual/12/using-grooves/): "The timing and volume information from any audio or MIDI clip can be extracted to create a new groove", which then moves the velocity of notes. A pattern of levels by place in the bar, taken from one clip and put on MIDI notes. Here the pattern is the part's own average, learned as it plays, and what is moved is the sound.
- **This line's own Stillroom, Stillwide and Stillglow** are worked by what the sound has been doing, over a fraction of a second. None knows the bar.

## Where I looked

- The web, by what it does: "compressor that learns the groove and compares each hit to the same position in previous bars", "compressor each step own threshold level memory", "tempo-synced compressor pattern adaptive threshold per step", "remembers previous bar loudness and reacts to what is different", "same position in the bar", "learns average envelope of loop and corrects deviations".
- KVR and the makers of drum levellers and compressors: Drum Leveler, Oxford Drum Gate 2, Pro-C 3, PumpComp; a comparison of drum levellers (https://www.pro-tools-expert.com/production-expert-1/2020/5/7/drum-levellers-vs-compressors-how-are-they-different), which names the first two.
- GitHub: "previous bar envelope memory compressor", "compressor learns loop". Max for Live: gain riders and Regroove (Koil), which makes MIDI patterns.
- Papers: DAFx and AES on metrical position and dynamic range, periodic and iterative gain control, REPET.
- Patents by technique: dynamic range compression with a stored envelope of the bar before; repetitive patterns compared with the previous measure. What came back was loudness by kind of programme, by device and by learned profiles of content, none by place in a musical bar.
- Not read: a KVR thread on Drum Leveler that would not open; MeldaProduction's MDrumLeveler, named in a review of Drum Leveler as its one alternative, whose own page was not found in the search.

## What would change this

- MDrumLeveler, or any leveller, turning out to set a target for each step of a bar from what it has heard there.
- A patent on gain set by how far a level departs from a learned profile of a musical period. None was found, and the search was the web's and not a patent office's.

## Against the best of its kind

The kind is a compressor or leveller for rhythmic parts. Drum Leveler is the one made for the job, Drum Gate 2 the newest, Pro-C 3 the general compressor held highest (`benchmark.json`).

- **The picture**: exceeds. The bar itself, with how loud each place in it usually is, how loud it was this time, and what was done about the difference. The leaders scroll the sound past a line; none shows a bar.
- **Precision**: meets, with every setting a kit value.
- **Compare and recover**: meets, with undo, redo and A/B; under where the kit is, as both are forgotten when the editor closes.
- **Explains itself**: meets: every setting has a line in the foot, and the glass says in words what it has learned and what it is waiting for.
- **Fits the screen**: meets.
- **Character**: meets: the house look.
- **Presets**: under, plainly: six, where Pro-C 3's collection is called extensive.

Also under: it rides a level and has no styles, no knee and no choice of detector as Pro-C 3 has; it does not tell one drum from another as Drum Gate 2 does, so a kick and a hat on one beat are one level (the Sidechain sheet can narrow what it listens to); and it needs a part that comes round. On one that never repeats there is no habit to keep to.
