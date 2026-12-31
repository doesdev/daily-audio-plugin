# What is new about Elbow Room

## What is new

Elbow Room gives the notes room where they rub. As the sound plays it hears how rough the harmony is, as an ear finds two notes rough: how many of its partials lie close enough to beat fast against each other, and how strongly. The rougher it is, the wider the sound is put, from Smooth to Rough: a cluster, a minor second, a sour chord or two voices a little out with each other open out across the speakers, and a fifth, an octave or a lone note stay in the middle; when the harmony resolves, the sound comes back in over Fall. Turned the other way round, the sweet chords bloom wide and the sour ones close in. How loud the sound is plays no part in the reading. The width is made from the sound's own middle and put on the sides alone, so in mono it is the sound as it came in, at every setting. The roughness can be read from another track, so a pad's harmony can decide how wide a guitar stands.

What opens the width is not the level, not a shape drawn on the bar, not a hit and not the correlation of the two sides, but how roughly the notes rub.

## Nearest existing things

- **This line's own Rough Patch** (`plugins/rough-patch`): the same reading (the kit's `Ear`), pushing a valve. Elbow Room bends nothing; it moves where the sound stands. Its notes list "a width that opens on a sour chord" as left for a later run, which this is.
- **Modality Machine** (a student project at Aalborg, https://projekter.aau.dk/projekter/files/835817003/SMC10_AdaptiveModulation.pdf), as Rough Patch's search described it: a chorus and tremolo whose width follows how complex the chord is (spectral flatness, band density, pitch class spread), not how rough. Its paper could not be opened today, so whether its "width" is a stereo spread or the depth of the modulation was not settled. It is the reason this does not claim to be the first to steer a modulation effect by the harmony; it claims the roughness, read as the ear hears it, setting how wide a sound stands, made on the sides alone.
- **Cableguys WidthShaper 3** (https://www.cableguys.com/widthshaper): width in three bands moved by drawn shapes, envelope followers ("Increase the stereo width as volume increases") and audio triggers. The steer is a shape, the level or a hit; nothing in it hears the harmony.
- **Raising Jake Studios SideMinder 2** (https://www.kvraudio.com/product/sideminder-2---dynamic-stereo-width-maximizer-by-raising-jake-studios): width turned down as the sides go out of phase. It follows the correlation, to keep the sound safe.
- **Softube Widener** (https://www.softube.com/us/plug-ins/widener) and **Polyverse Wider** (https://polyversemusic.com/products/wider/): five algorithms with a Size, and one width control with a low cut, mono compatible. The width is a setting; nothing moves it with the sound.
- **Airwindows SweetWide** (https://www.airwindows.com/sweetwide/): a widener whose Soar sets how it reacts to subtle sounds, by level; not by harmony, its name notwithstanding.
- **Conchordal** (arXiv 2603.25637, https://arxiv.org/pdf/2603.25637): a generative instrument whose agents live on a consonance landscape of roughness and harmonicity; an "azimuth" is chosen on it by local search, never defined. It makes notes on a landscape; it does not place a track's sound by how rough it is.
- **MeldaProduction's modulators** (https://www.meldaproduction.com/about/technology/modulators): any parameter, a width among them, can follow the level, an envelope, a random sequence or the detected pitch. None of the modes reads roughness, dissonance or consonance.
- **US 8,311,821** (https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8311821): classifies sound by the modulation of its features, and names envelope modulation of 20 to 150 Hz as roughness, "musical dissonance", to tell rough sounds from smooth. It classifies; it steers no effect.
- **US 8,269,091**, for which the run of 2026-12-28 dropped an idea: a consonance or dissonance index worked out between a first and a second sound. Elbow Room reads one sound's roughness against itself, its own or the sidechain's, never one against the other.
- **Adaptive effects** (Verfaille, Zölzer and Arfib, and the survey Rough Patch read): any feature may steer any setting, width included. None of those found reads roughness.

## Where I looked

- The web, by what it does: "stereo width plugin driven by dissonance roughness of the harmony", "widener plugin modulated by harmonic tension chord consonance", "dissonance envelope follower modulation source plugin spectral roughness modulate parameter", "MeldaProduction modulator follower mode dissonance roughness harmonicity tonality".
- Pages read: Softube Widener, Polyverse Wider, Airwindows SweetWide, Xynth Rezonator (a resonator whose stereo width is a fixed effect on the wet), Conchordal, MeldaProduction's modulators page, US 8,311,821.
- Rough Patch's search (`plugins/rough-patch/NOVELTY.md`), which went through roughness meters, dissonance effects (Sethares' patent, Hoffman and Cook, Hyrkas) and the adaptive effects literature, and Out Wide's and Stillwide's (`plugins/out-wide/NOVELTY.md`, `plugins/stillwide/NOVELTY.md`), which went through wideners steered by the sound.
- Patents, by technique: "spatialization stereo width controlled by dissonance measure audio signal" on the patent office's search; parametric stereo coders and stereo enhancers came back, none steered by the harmony.
- Not read: the Modality Machine paper (the run's fetch was refused), MacCallum and Einbond's "Real-Time Analysis of Sensory Dissonance" (its site refused), and the DAFx 2024 widener paper, which Out Wide read and which narrows on hits.

## What would change this

- Modality Machine's "width" being a stereo spread steered by the chord, read in a way near enough to roughness. Then this is that, with the ear's reading and the sides made from the middle, and says so.
- A widener, imager or auto panner whose width or place is set by a measured roughness, dissonance or consonance of what comes in, in a product or a published patch.
- A patent in force on a spatial effect's amount set by the computed dissonance of its input.

## Against the best of its kind

The kind is a stereo widener. Softube Widener and Polyverse Wider are the leaders it is set against (`benchmark.json`), WidthShaper beside them.

- **The picture**: exceeds. The field seen from above over the last seconds, the middle across it, the sound as wide as it was put at each moment; at its head the partials sounding now, each at its pitch and as far out as the sound stands, with each pair that rubs joined; and under it the reading on its scale with From and To, so why the sound opened is seen beside where it went. Softube Widener shows a goniometer and a correlation meter; Wider a single knob; neither shows the harmony nor why the width moves.
- **Precision**: meets: every setting is a kit value.
- **Compare and recover**: meets, with undo, redo and A/B, saved with the project.
- **Explains itself**: meets: a line in the foot for every setting, and the glass says in words how rough the sound is and how wide that puts it.
- **Fits the screen**: meets.
- **Character**: meets: the house look.
- **Presets**: under: a handful, where WidthShaper ships a library.

Also under: the reading needs a frame of about a sixth of a second to tell close partials apart, so the plugin is half a frame late, which the host makes up, and it is not for playing live; below about 150 Hz a semitone is closer than the frame can part and reads smoother than it sounds. It hears roughness only, the ear's and not the theorist's: it knows nothing of keys or of where a chord is going, and a bright sound reads rougher than a dull one playing the same notes. One way of making the sides at a time (the kit's three), and no bands of width of its own (the kit's Mix by band can keep the lows narrow, and the kit's guard keeps bass off the sides). And the kit's gaps apply: no modulation.
