# What is new about Off Script

## What is new

Off Script is an echo that answers only what your part does not usually do. It learns how loud each place in the bar usually is, over the last few times round, and sends to its echo only what goes past that by more than Margin: a fill where there is usually nothing, a hit harder than that beat usually is. The groove as it always goes passes through dry, however loud its accents, so a drum loop or a bass line keeps its own space and only the fill at the end of the phrase, or the note pushed harder than the rest, comes back a dotted eighth later, or a quarter, in time with the song. Fills turns down how much a hit that is not the usual hit at all is echoed, so the echo can be kept for accents alone. The first time round nothing is echoed, since nothing is usual yet, and another track's habit can say what strays.

## Nearest existing things

- **iZotope DDLY Dynamic Delay** (https://www.musictech.net/reviews/izotope-ddly-review/, a review): "sends audio signals above the threshold to one delay and audio below the threshold to another". The nearest in use: the level decides what is echoed. Its threshold is one level for the whole song, so the downbeat that is always loud crosses it every bar; Off Script has no threshold, and each place in the bar is measured against itself, so the always-loud downbeat is never echoed and a softer fill where there is usually nothing is.
- **SaschArt dynamicEcho** (https://www.kvraudio.com/product/dynamicecho-by-saschart/details): "gain reduction analyzed in the compression section drives the behavior of the delay engine", with a threshold and links to Feedback and Wet. Level against a threshold again, with no bar in it.
- **Initial Audio Dynamic Delay** (https://www.kvraudio.com/product/dynamic-delay-by-initial-audio): ducks its echoes while the input is loud, "Once the input audio goes below the threshold the delays can be heard clearly". The level decides how much of the echo is heard, not what is echoed.
- **Audiobrain Lyric Aware Delay** (https://www.kvraudio.com/product/lyric-aware-delay-by-audiobrain): adjusts its delay from envelope followers, transient detection and event density, to keep consonants dry and open phrase ends. It reacts to the sound as it is; its page says nothing of a bar or of what is usual.
- **Adaptive echoes in papers** (Holfelt and others, SMC 2017, https://vbn.aau.dk/ws/files/296100365/SMC17_p328.pdf): an echo for guitar whose vibrato, feedback, filter and mix follow the player's energy, brightness, pitch and rate. Nothing in it knows the place in the bar or learns a pattern.
- **A groove tracker for a drum machine** (https://github.com/BenTsai0212/mpc-iml-toolkit/issues/245): compares bars of kick, snare and hat steps and calls a bar that differs a fill, and "does not change what the band plays yet". It reads MIDI steps and ignores velocity, and processes no sound.
- **This line's own Force of Habit**: the same habit, learned the same way (it is the kit's now). It moves the level of what strays back towards what is usual; Off Script leaves the level alone and sends what strays somewhere else. One evens a part out, the other answers it.
- **Echoes in general** (Soundtoys EchoBoy, https://www.soundtoys.com/product/echoboy/): tempo sync, styles and a rhythm editor of taps; what is echoed is everything that goes in, as with any send.

## Where I looked

- The web, by what it does: "delay plugin echoes only unusual hits fills deviation from groove pattern per beat position", "delay effect triggered by accent threshold only echoes transients above threshold", "Max for Live device detect drum fills echo only fills automatically delay throw", "delay plugin learns groove same position bar previous bars echo differences auto throw", "plugin automatic delay throws detects phrase ends or fills".
- KVR and the makers of dynamic and adaptive delays: DDLY, dynamicEcho, Dynamic Delay, Lyric Aware Delay, EchoBoy. The search that made Force of Habit (its `NOVELTY.md`) went through levellers and compressors by place in the bar and found none that sets a target for each step from what it heard there.
- GitHub: the groove tracker above. Max for Live: delay throw and tap tempo devices, and BeatSeeker, which follows a drummer's tempo.
- Papers: adaptive digital audio effects (Verfaille's A-DAFx, SMC 2017's adaptive echo), and musical expectation (deep generative models of expectation on arXiv, a benchmark of expectation). Expectation is modelled and measured; no effect found is steered by it.
- Patents by technique: an effect's send set by how far a signal departs from a stored pattern of the bar before. What came back was rhythm recognition (US 8,507,781) and effects keyed to an instrument's own settings, none on what is usual at a place in the bar.
- Not read: a second issue on the groove tracker's repository (rate limited), and FabFilter Timeless 3's own page, which the run's machine could not open.

## What would change this

- An echo, or a send, that measures each moment against what the same place in earlier bars usually held, in a product or a patch. The groove tracker comes nearest and stops short of the sound.
- A patent on an effect's amount set by how far a level departs from a learned profile of a musical period. None was found, and the search was the web's and not a patent office's.

## Against the best of its kind

The kind is an echo in time with the song. EchoBoy is the one most reached for, DDLY the nearest in what decides what is echoed (`benchmark.json`).

- **The picture**: exceeds. One time round the part: the level usual at each place, the level this time, what went past it and was sent, and where each echo of it lands and how loud, round the bar. The leaders show taps or a delay line; none shows the bar, or why a moment was echoed.
- **Precision**: meets, with every setting a kit value and Time a note of the song.
- **Compare and recover**: meets, with undo, redo and A/B; under where the kit is, as both are forgotten when the editor closes.
- **Explains itself**: meets: every setting has a line in the foot, and the glass says in words what it has learned and what it is waiting for.
- **Fits the screen**: meets.
- **Character**: meets: the house look.
- **Presets**: under: six, where EchoBoy has thirty styles before its presets.

Also under: it has one echo, with no styles, no rhythm of taps, no tape or analog character, no ping-pong and no modulation, and its time is a note only, with no free time in milliseconds. What it has learned is forgotten when the song is started again, where Force of Habit can keep it. A part that never repeats has no habit, so everything in it is echoed or nothing is.
