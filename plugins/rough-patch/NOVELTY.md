# What is new about Rough Patch

## What is new

Rough Patch is a valve that grits up where the notes rub. As the sound plays it hears how rough it is, in the way an ear finds two notes rough: how many of its partials sit close enough to each other to beat fast, and how strongly, the measure Plomp and Levelt found and Sethares wrote down. It pushes the valve harder the rougher the sound, from Smooth to Rough. A cluster, a minor second, a sour chord or two voices a little out with each other drive it hard; a fifth, an octave or a lone pure note leave it clean, and when the harmony resolves the grit goes with it. Turned the other way round it blooms on the sweet chords and keeps the rough ones clean. How loud the sound is plays no part in the reading, and the level the push adds is taken off again after the valve, so a rough chord comes out grittier and not louder. The roughness can be read from another track, so a pad's harmony can decide how hard a guitar is driven.

## Nearest existing things

- **William A. Sethares, US 5,504,270, "Method and apparatus for dissonance modification of audio signals"** (filed 1994, granted 1996, expired, https://patents.google.com/patent/US5504270): finds an input's partials, works out their dissonance from a pure tone dissonance curve (citing Plomp and Levelt, 1965), and moves the partials so the output is less dissonant, or more. The nearest found that measures the roughness of what comes in and acts on it. What it acts on is the partials' pitch; nothing in it drives a nonlinearity, and it is lapsed in any case. Rough Patch leaves every pitch where it is and lets the roughness set how hard a valve is driven.
- **Hoffman and Cook, "Real-time dissonancizers: two dissonance-augmenting audio effects"** (DAFx 2008, https://dafx.de/paper-archive/details/qNVoBYc3QODfZfL--MXyKw): two effects that make a sound rougher, by splitting each sinusoid into two at the roughest spacing or by deepening its beating, controlled by hand ("can be continuously controlled (e.g. in a performance context)"). They make roughness; they do not read it to steer anything.
- **Jeremy Hyrkas, "Algorithms for roughness control using frequency shifting and attenuation of partials in audio"** (CMMR 2023, https://zenodo.org/records/10113480): roughness as a setting, reached by moving or quietening partials within a critical band. Again the roughness is the target, not the steer.
- **Adaptive effects**: Verfaille and Depalle (DAFx 2004, https://dafx.de/paper-archive/2004/P_296.PDF), Holfelt and others (SMC 2017, https://vbn.aau.dk/ws/files/296100365/SMC17_p328.pdf, whose echo has a fixed tube saturation and maps energy, centroid, pitch and tone rate to other controls), Stabile's Adapt host (UCSB 2010, https://mat.ucsb.edu/Masters/Matt_Stabile_Masters_Thesis.pdf, which names harmonicity and says its use is rare) and Reiss and Brandtsegg's survey of cross adaptive effects (Frontiers 2018, https://www.frontiersin.org/articles/10.3389/fdigh.2018.00017). The general idea, a feature of the sound steering an effect, is theirs. None of them reads roughness or dissonance, and none sets a saturation by a feature of the harmony.
- **Modality Machine** (a student project at Aalborg, 2026, https://projekter.aau.dk/projekter/files/835817003/SMC10_AdaptiveModulation.pdf): a chorus and tremolo whose width follows how complex the chord is (spectral flatness, band density, pitch class spread), not how rough. It names distortion amount as another thing its detector could drive, and does not build it. The nearest in spirit, and the reason this does not claim to be the first to think of steering an effect by the harmony: it claims the roughness, read as the ear hears it, driving a valve, which nothing found builds.
- **harmonic-tension-vst3** (https://github.com/alesop95/harmonic-tension-vst3): a plugin that reads harmonic tension from MIDI notes (Chew's Spiral Array) and sends it to stage lighting. Tension in the music theorist's sense, from notes, and not to the sound.
- **MeldaProduction MPolySaturator** (https://www.kvraudio.com/product/mpolysaturator-by-meldaproduction/details): saturates "every single frequency in your signal" apart, so a chord keeps clear of intermodulation. It sees the spectrum and does not judge the harmony; its drive is set by hand or by a modulator following level.
- **Roughness meters** (Essentia's Dissonance, https://essentia.upf.edu/reference/std_Dissonance.html, and the Pure Data dissonance toolbox, https://www.uni-weimar.de/kunst-und-gestaltung/wiki/images/Dissonance_Model_Toolbox_in_Pure_Data.pdf): the measure as a reading for analysis. Nothing is driven by it.
- **Level driven saturation**: FabFilter Saturn 2's envelope followers and every saturator that answers to how hard it is hit (`benchmark.json`). Their steer is loudness; here loudness is divided out of the reading.
- **This line's own Stillglow** pushes its valve by how still the pitch is, and **Stillroom** sets a room by the same. Both hear one note's pitch; neither hears two notes against each other.

## Where I looked

- The web, by what it does: "distortion plugin driven by dissonance roughness of chord saturation follows consonance", "plugin effect reacts to harmonic tension dissonance detector chord tension modulates effect", "roughness sidechain modulation source plugin psychoacoustic dissonance modulator VST", "saturation plugin dissonance amount automatic chord-aware distortion".
- Shops and makers: KVR (MPolySaturator, MSaturatorMB, Saturation Knob, Harmonics, the saturation listings), Plugin Boutique, Saturn 2's and Decapitator's own pages.
- GitHub and the free world: "real-time roughness Sethares dissonance audio effect modulate saturation", harmonic-tension-vst3, Pure Data's roughness objects.
- Papers: DAFx, CMMR, SMC and the adaptive effects literature (Verfaille, Arfib, Zölzer, Depalle; Holfelt; Stabile; Reiss and Brandtsegg), papers on roughness and consonance (Plomp and Levelt by way of Sethares; register and sharpness; Helmholtz's dissonance of chords on arXiv).
- Patents, by technique: an audio effect whose parameter is set by the sensory dissonance computed from the input. US 5,504,270 came back, and EP 1128360, a title that was not opened.
- Not read: Verfaille, Zölzer and Arfib's A-DAFx paper of 2006 (its archive refused the run's fetch), whose list of features may hold roughness; the second halves of the Stabile thesis and of the Frontiers survey, read by summary only; EP 1128360.

## What would change this

- The 2006 A-DAFx paper, or anything else, mapping a measured roughness or dissonance to a distortion's drive. That is the one part claimed.
- A saturator with a "harmonic", "consonance" or "chord aware" drive that turns out to read roughness.
- A patent in force on an effect's nonlinearity set by the computed dissonance of its input. None was found, and the search was the web's and not a patent office's.

## Against the best of its kind

The kind is valve saturation, a stage driven and coloured. The leaders are Decapitator, the saturator most reached for, and Saturn 2, the deepest (`benchmark.json`).

- **The picture**: exceeds. The partials of what is sounding along a line of pitch, and an arch over each pair that rubs, as tall as the pair is rough, so a sour interval is seen as a cluster of tall arches and a fifth as a few low ones; beside them the reading on its scale, with From and To where the push starts and ends. Decapitator has a needle for the drive going in and Saturn bands over a spectrum; neither shows the harmony, nor why the drive moves.
- **Precision**: meets: every setting is a kit value, and the one knob for the two levels.
- **Compare and recover**: meets, with undo, redo and A/B; under where the kit is, as both are forgotten when the editor closes.
- **Explains itself**: meets: every setting has a line in the foot, and the glass says in words how rough the sound is and how hard that pushes.
- **Fits the screen**: meets.
- **Character**: meets: the house look.
- **Presets**: under: five, where Saturn ships a library.

Also under: the reading needs a frame of about a sixth of a second to tell close partials apart, so the plugin is that much late, half a frame, which the host makes up; below about 150 Hz two notes a semitone apart are closer than the frame can part and read smoother than they sound. It hears roughness only, the ear's and not the theorist's: a dominant seventh played with pure tones is smoother to it than the same chord on a bright organ, and it knows nothing of keys or of where a chord is going. And the kit's gaps apply: no modulation.
