# What is new about Fall In

## What is new

An instrument whose struck notes tune themselves as they ring. Each key strikes a body whose overtones lie between the harmonics (a bar, a bowl, a drumhead or a stiff wire), and from the strike on every overtone is pulled towards the harmonic of the note nearest it, harder and harder over Settle, by the rule that pulls one clock into step with another (Adler's, the one-sided form of Kuramoto's). An overtone near its harmonic is caught early, one further off later, and one too far off for the pull is never caught at all and goes on beating against it, so a note begins as a clang and falls into a tone one overtone at a time, each audibly sliding and snapping onto its place, and a harder strike holds out longer. The overtones not yet caught stand apart to the left and right and come to the middle as each is caught, so the clang is on the sides and the tone in the middle, and in mono only the tone and its tuning are heard.

What is struck can be a sound of a person's own. Its overtones are found, each with its loudness and how long it rang, and those are what is pulled into tune: a recorded gong comes to order, one overtone at a time.

## Nearest existing things

- **Harmor (Image-Line)**, https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/Harmor.htm. Its Prism "shifts the position of the partials from their original relationship to the fundamental frequency", and its amount is a target of the articulator envelopes, so a sound can be drawn from inharmonic to harmonic over a note. That is a morph: every partial moves together along the one curve, and all arrive at once. In Fall In nothing is drawn by hand: each overtone is caught at a moment of its own set by how far off it began, it beats and slides as it is pulled, and the ones too far off are never caught. The nearest thing found by what it sounds like.
- **Firefly, in ZetaCarinae Modules for VCV Rack**, https://github.com/mhampton/ZetaCarinaeModules. "An oscillator based on the Kuramoto model of phase-coupled oscillator systems": five oscillators at frequencies set by hand, each pulling the others towards its own phase, which brings them to one frequency. The nearest thing found by how it works. Fall In pulls each overtone of one note to a whole multiple of the note (n to 1), not oscillators to one another (1 to 1), and the pull grows from each strike.
- **Kuramoto drone (WRO Media Art Center)**, https://mi.wrocenter.pl/en/kuramoto-drone/. A drone whose "tones instead of particles slowly tune into each other": the oscillators of a chosen set of pitches pull each other's phases. Pitches into each other, not overtones onto a note's harmonics, and a drone, not a struck note.
- **Synchronized Synthesis (Feng Ling, MATLAB)**, https://www.mathworks.com/matlabcentral/fileexchange/92588-synchronized-synthesis. "A music synthesizer enabled by the synchronization of many coupled oscillators". How its oscillators are coupled is not said on the page; nothing there says overtones are pulled onto the harmonics of a note.
- **Coupled oscillator synthesis in research**: Gyuchul Moon, NIME 2024 (https://nime.org/proc/nime2024_60/), David DeFilippo's dissertation (https://escholarship.org/uc/item/6bc2r6n5) and Nolan Lem's (https://purl.stanford.edu/df594cr6184) use coupled oscillators for synthesis, composition and swarms of onsets. None found catches the overtones of a note on its harmonics.
- **Chromaphone 3 (Applied Acoustics Systems)**, https://www.musicradar.com/reviews/aas-chromaphone-3. Struck bars, beams, membranes and plates, modelled, whose overtones stay where the body puts them. Fall In starts from the same bodies and is about where their overtones go.
- **US 11,087,732 B2 (Rossum Electro-Music)**, https://patents.google.com/patent/US11087732. Hard sync of a modulating oscillator to a fundamental and ring modulation, so that the sum and difference tones repeat at the fundamental's period. A reset every period, not a pull that grows, and on one oscillator, not on a body's overtones. Not the technique here.
- **Overtonium**, https://www.synthtopia.com/content/2026/09/26/overtonium-is-a-free-open-source-additive-synthesizer-for-mac-windows-and-linux/. Sines "locked to a harmonic of the played note", with a stretch and a tune control as settings: harmonic from the start, nothing pulled.
- In this line, **Slow Clap** pulls an echo's repeats into step with each other by Kuramoto's rule, in time and not in pitch, and **Well Timed** moves whole notes a few cents so that they beat in time with the song. Fall In is the leftover Slow Clap wrote down: the same rule on the overtones of a struck note.

## Where I looked

- Web searches: "Kuramoto synthesizer plugin partials synchronize"; additive synthesis partials phase locking inharmonic to harmonic coupled oscillators; synth bell partials pulled into tune or locked into harmonic, inharmonic morph envelope; synthesizer mode locking inharmonic partials lock harmonic series as a note decays; VCV Rack Kuramoto module, harmonic ratio coupling; injection locking or Adler synthesizer partials; KVR, inharmonic partials gradually becoming harmonic, inharmonicity envelope; Harmor prism envelope; Feng Ling synchronized synthesis.
- Read: Harmor's manual and its Wikipedia page, the ZetaCarinae Modules README and its forum thread, the Kuramoto drone page, the Synchronized Synthesis page, the NIME 2024 abstract, the DeFilippo and Lem abstracts, Rossum's patent, Pluta's 2024 paper on resynthesis that leaves out the partials that beat (Vibrations in Physical Systems), Overtonium's announcement, and three pages on Chromaphone 3.
- Patents: Google Patents and the USPTO's results for tone synthesis whose partials converge on harmonic frequencies over time, and coupled phase oscillators. Found the old Yamaha and Allen patents on synthesising inharmonic tones and coupled mode filters, which make inharmonic sound and do not pull it.
- Not opened: the SMC 2019 paper the search gave (the site was down), a KVR thread (it would not load), the NIME and DeFilippo papers past their abstracts.

## What would change this

An instrument, plugin or published patch whose overtones are each pulled onto a harmonic of the note by a coupling, so that they are caught one at a time by how far off they are and some never are. A synth whose inharmonicity is simply enveloped down to nothing is near but is not that, since everything arrives together; one with a "lock" or "snap" to harmonics that grows over a note would be. The SMC 2019 paper and the two dissertations past their abstracts are where it could still be.

## Against the best of its kind

`benchmark.json` sets it beside Chromaphone 3 and Harmor. Where it is under:

- **Presets.** Chromaphone 3 has over a thousand and Harmor ships hundreds; Fall In has eleven, one for each thing worth hearing it do.
- **Depth.** Chromaphone has two layers of two coupled resonators, a mallet and noise exciter and effects; Harmor has two parts and a whole additive engine. Fall In has one body a key and the pull, on purpose, and nothing after it.
- **A sound of your own.** Twelve overtones of it are struck, those heard most, and not the hit it began with or its noise. A bell or a gong comes back as itself; a drum loses its slap.
- **The kit's own gaps** (`docs/design.md`): A and B and the undo history are forgotten when the editor closes, and nothing moves a setting for you.

Where it is over: neither leader draws where each overtone is. Fall In's picture is the ladder of a note's harmonics with every overtone's path onto it drawn from the settings by the same rule the sound follows, and each overtone of the last note struck where it is now.
