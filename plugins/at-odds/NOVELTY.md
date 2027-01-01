# What is new about At Odds

## What is new

At Odds puts the partials of a sound that rub against each other on opposite sides of the field, and leaves those that rub with nothing in the middle. As the sound plays it finds its partials, the single pitches a note is made of, and weighs every pair of them by how roughly the two beat as an ear hears it: two partials a semitone apart at A4 rub their most, a fifth or an octave apart not at all. Each partial that rubs goes out from the middle as far as its roughest pair asks, between From and To, and to the side away from what it rubs with, so a cluster's notes go left, right, left, right, and the beating the two would make in one ear is split between two. What agrees stays where it was: in a chord with one sour note, only that note and the partial it clashes with leave the middle. A partial keeps its side for as long as it is out, and goes out over Rise and comes back over Fall once it rubs with nothing. What is moved is put on the sides alone, so in mono the sound is as it came in, at every setting.

What sends a part of the sound to one side is not its pitch, a curve drawn by hand, its level or its place in a row of bands, but which other part of the same sound it is at odds with.

## Nearest existing things

- **This line's own Elbow Room** (`plugins/elbow-room`): the same ear, reading how rough the whole sound is and widening the whole of it the rougher it is. At Odds moves nothing as a whole: it takes apart the pairs that rub and leaves the rest alone. Elbow Room's notes list "each rubbing pair put apart, one partial to each side" as left for a later run, which this is.
- **This line's own Seating Plan** (`plugins/seating-plan`): a chord's notes found with their overtones, each given a seat across the field by its rank in pitch, built on the same frames. Every note it hears is seated, sweet or sour; here a partial moves only by what it rubs with, and a lone note or a fifth does not move at all.
- **MeldaProduction MSpectralPan** (https://www.meldaproduction.com/MSpectralPan): "lets you apply panorama to each frequency individually", along a curve a person draws, moved by LFOs, sequencers and level followers. It could put two rubbing partials apart if a person drew it so for one chord; nothing in it hears which partials rub, and the curve does not follow the chord.
- **NUGEN Audio Stereoplacer** (https://www.kvraudio.com/product/stereoplacer-by-nugen-audio): bands tuned to pitches a person chooses and moved "around in the stereo sound stage". Set by hand, a band for a pitch.
- **MeldaProduction MStereoSpread** (https://www.musicradar.com/reviews/tech/meldaproduction-mstereospread-572429): bands "spread alternately left and right to create a natural stereo width". Neighbouring bands do land on opposite sides, but by their place in a fixed row, whatever is playing; here the sides are chosen by which partials rub, and what does not rub is not moved.
- **Pestana and Reiss, "A Cross-Adaptive Dynamic Spectral Panning Technique"** (DAFx 2014, https://dafx14.uni-erlangen.de/papers/dafx14_pedro_d._pestana_a_cross_adaptive_dynamic_.pdf): the bins of several tracks sent to "non-colliding locations" so they mask each other less, chosen by magnitude. Between tracks and by loudness; not within one sound, and not by roughness.
- **Mansbridge, Finn and Reiss, automatic multitrack stereo positioning** (AES 133, https://joshreiss.github.io/documents/2012/MansbridgeFinnReiss-AES133-Autonomoussystemformultitrackstereopositioning.pdf): whole tracks panned apart by their spectra. Whole tracks, not a sound's partials.
- **US 5,504,270** (Sethares, dissonance modification, https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5504270): the partials of a sound found and weighed by their dissonance against a reference, and the dissonant ones moved in pitch to tuned ones. The same reading of partials, a different answer to it: that moves a partial's pitch, this moves its place and leaves its pitch alone. Filed in the nineties, long lapsed.
- **US 8,548,180** (a hearing aid, https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8548180): bands of speech "presented to the right and left ears, respectively" so that one does not mask the other. Fixed bands of speech split between ears for clarity; it reads neither partials nor roughness.
- **Listening research on dichotic pairs** (for example a question to the AUDITORY list of August 2026, https://auditory.org/postings/2026/291.html): two close tones, one to each ear, beat far less roughly than both in one; the question asks for data and gives none. It is why this is worth doing, not a product that does it.
- **US 8,269,091**, for which the run of 2026-12-28 dropped an idea: a consonance or dissonance index worked out between a first and a second sound. At Odds reads one sound's partials against each other, and has no sidechain for that reason.

## Where I looked

- The web, by what it does: "plugin pans beating partials to opposite channels to reduce roughness dissonance", "spectral panning partials left right plugin each partial panned individually", "dichotic presentation reduces roughness beating separate ears audio effect", "automatic spectral panning to reduce masking within a single track partials alternate left right widener", "harmonic stereo widener odd harmonics left even harmonics right partial alternating pan plugin", "kvraudio plugin dissonance stereo separates clashing frequencies left right automatically", "roughness-driven stereo panning of partials sinusoidal model binaural separation consonance DAFx".
- Pages read: MSpectralPan's own page and its KVR page, Stereoplacer's KVR page, the MStereoSpread review, Airwindows SweetWide, Pestana and Reiss's paper, US 5,504,270, US 8,548,180 and the AUDITORY posting.
- Patents, by technique: "spatially separating dissonant frequency components left and right channels roughness" and "pan sinusoidal components opposite channels based on beating frequency difference critical band stereo": stereo coders, spatial decoders and headphone enhancers came back, none moving a sound's parts by how they rub.
- This line's own searches for Elbow Room, Rough Patch and Seating Plan (their `NOVELTY.md`), which went through wideners steered by the sound, roughness meters and dissonance effects, and spectral panners.
- Not read: a GitHub repository called bassfrictionplugin, whose page the run's fetch could not open; its name says nothing of panning. Nor iZotope Ozone Imager's page, whose fetch was refused.

## What would change this

- A spectral panner, imager or widener whose pan of each part of a sound is set by that part's roughness or beating against another part of the same sound, in a product, a published patch or a paper.
- bassfrictionplugin turning out to do that.
- A patent in force on panning the components of a signal apart by a computed roughness or dissonance between them.

## Against the best of its kind

The kind is a spectral panner: MSpectralPan and Stereoplacer are the leaders it is set against (`benchmark.json`).

- **The picture**: exceeds. The field from left to right with pitch up the side, each partial where it stands now, as large as it is loud, and each pair that rubs tied by a cord that shakes as fast as the two beat, pulled across the middle as far as they have been put apart. MSpectralPan draws a curve over pitch and classic meters; it cannot show which partials rub, as it does not know.
- **Precision**: meets: every setting is a kit value.
- **Compare and recover**: meets: undo, redo and A/B, saved with the project.
- **Explains itself**: meets: a line in the foot for every setting, and the glass says in words how many pairs rub and how much of the middle went to the sides.
- **Fits the screen**: meets.
- **Character**: meets: the house look.
- **Presets**: under: a handful, where MSpectralPan has an online exchange.

Also under: it is a frame and a sixteenth late (178 ms at the default Frame, 89 at the shorter), so it is not for playing live; a hard start or stop spills over many pitches for a frame and moves a little of itself; under about 150 Hz two partials a semitone apart are closer than the frame can part and are left in the middle; partials over 6 kHz are never moved, as the kit's ear reads nothing there; and a partial's side is kept while it is out, so a chord that changes under a held note does not send it across. And the kit's gaps apply: no modulation.
