# What is new about Seating Plan

## What is new

Seating Plan gives every note of a chord a seat of its own across the stereo field, as it plays. It finds the notes in the sound coming in, each with the overtones that belong to it, and puts each one whole at its own place from left to right: the lowest on one side and the highest on the other, or the lowest in the middle and the rest opening out from it. A single note stays in the middle; a chord fans out, and as the harmony changes the notes walk to their new seats over Glide. What is not a note, a hit, a breath or hiss, stays where it was. Everything is put on the sides alone, so in mono the sound is exactly as it came in.

## Nearest existing things

- **Hansen, Hjerrild, Christensen and Kjeldskov, "Parametric Multi-Channel Separation and Re-Panning of Harmonic Sources"** (DAFx 2018, https://dafx.de/paper-archive/details/yDbC516FdITlPyiIuXcdzw): separates a stereo mixture into harmonic sources "based on a harmonic signal model", finds where each already sits by "clustering of narrowband interaural level and time differences", and can move them ("source re-panning (demonstration given)"). The nearest found. It starts from where each source already stands in a stereo mix and is not said to work as the sound plays; Seating Plan seats the notes of one sound, mono or stereo, by their place in the chord, in real time.
- **MeldaProduction MSpectralPan** (https://www.kvraudio.com/product/mspectralpan-by-meldaproduction/details): "lets you apply panorama to each frequency individually": a curve drawn over pitch. A note's overtones lie all over the curve, so a chord is smeared across the field by frequency and not parted by note. Seating Plan moves each note with its overtones as one.
- **Sound Particles Brightness Panner** (found in the search, its page not read) and the frequency panners under Dropped in `ideas/backlog.md`: the same, place by pitch or brightness rather than by note.
- **AudioSourceRE RePAN** (https://www.soundonsound.com/reviews/audiosourcere-repan): splits a stereo mix "on the basis of position within the stereo field" into up to seven bands and lets each be moved. It can only part what is already apart; its reviewer notes it "can't selectively attenuate one centrally panned element". Seating Plan's chord can start in mono.
- **BLEASS Spectral Reverb's Harmony Follow and Zynaptiq Adaptiverb** (https://www.pluginboutique.com/products/17956-BLEASS-Spectral-Reverb, https://www.soundonsound.com/reviews/zynaptiq-adaptiverb): follow the notes of what comes in, to shape a reverb's tail. They hear the harmony and do nothing to where it stands.
- **iFeature Rive** (https://rekkerd.org/ifea-rive-real-time-polyphonic-harmonic-splitter-effect-plugin/): splits a sound in real time into "its odd, even, and inharmonic components": by kind of overtone, not by note, and with no placing in the field. This line's own **Cleave** parts odd from even across the field by one reading of pitch.
- **Midipolyphony** (a MIDI plugin, https://discuss.cakewalk.com/topic/31575-splitting-chord-notes-into-separate-tracks-an-old-vst-makes-it-pretty-easy-works-in-realtime/): "split a chord of unknown number of notes into individual tracks in real time", "the lowest chord note played will end up on channel 1". The same ordering by rank, on MIDI notes that are already apart.
- **Yamaha, US 5,369,224, "Electronic musical instrument producing pitch-dependent stereo sound"** (1994, "Expired - Lifetime", https://patents.google.com/patent/US5369224) and **Kawai, US 5,406,022** (expired, https://patents.google.com/patent/US5406022): an instrument's own notes placed by pitch range, part or order as they are made, from the key played. Nothing in either hears a sound that comes in.
- **Hit'n'Mix RipX** (https://www.pluginboutique.com/products/13040-RipX-DAW-Pro): takes a recording apart into notes to edit, as a program of its own and not as it plays. Whether it places single notes in the field was not confirmed.
- **MeldaProduction's pitch modulators** (Dropped, `ideas/backlog.md`): pan one line by its one pitch. One note at a time, where Seating Plan parts the notes sounding together.

## Where I looked

- The web, by what it does: "plugin pans each note of a chord separately real time polyphonic stereo spread by note harmonics", "stereo widener separates chord notes left right polyphonic pitch detection VST", "spectral panner frequency panner pan by pitch harmonic grouping chord notes", "RipX pan individual notes stereo", "note panner audio plugin chord spread each note".
- Shops and makers: KVR (MSpectralPan, the stereo width listings), Plugin Boutique (RipX, Brightness Panner, Ozone Imager), Sound On Sound's reviews (RePAN, Adaptiverb), the free world (True Panner, Ozone Imager).
- Papers: DAFx on re-panning harmonic sources (2018), cross adaptive spectral panning (Pestana and Reiss, 2014, https://dafx.de/paper-archive/details/__7ufcDEbu6HuwtrrlrArQ, which places whole tracks' bins to keep them from masking each other, and needs the tracks apart), multichannel spatialisation for synthesis.
- Patents, by technique: stereo placing of single notes of a polyphonic signal by their fundamental and harmonics. Two Japanese makers' instrument patents, both expired, came back.
- On the way, a reverb whose tail lets go where it rubs against the new notes was set aside: see Dropped in `ideas/backlog.md`.
- Not read: the full text of the DAFx 2018 paper, so whether its method could run as the sound plays is not known; Brightness Panner's own page, which did not open; RipX's manual.

## What would change this

- A real-time plugin or a paper that seats each note of a chord, overtones and all, by its place among the others. The DAFx 2018 method made to run as it plays would come near; it would still seat by where a source already stood.
- A patent in force on panning the harmonic groups of an audio signal by their fundamental. None was found, and the search was the web's and not a patent office's.

## Against the best of its kind

The kind is a stereo imager: a tool that decides where parts of a sound stand. The leaders are Ozone Imager, the imager most reached for, and MSpectralPan, the deepest panner by pitch (`benchmark.json`).

- **The picture**: exceeds. The field from left to right with each note standing at its seat, its overtones stacked over it as a column of short lines up a scale of pitch, named, and the middle marked; the Spread drawn as how far the seats may go. Ozone Imager shows the field as a vectorscope and MSpectralPan a curve over pitch; neither can show a note, since neither knows one.
- **Precision**: meets: every setting is a kit value.
- **Compare and recover**: meets, with undo, redo and A/B; under where the kit is, as both are forgotten when the editor closes.
- **Explains itself**: meets: every setting has a line in the foot, and the glass says how many notes it hears.
- **Fits the screen**: meets.
- **Character**: meets: the house look.
- **Presets**: under: five, one for each kind of sound it is for.

Also under: it needs a long frame to tell two close notes apart, and is that late and a little more, which the host makes up. As it opens, at 85 ms, a semitone is parted down to about 390 Hz and a tone to 196; Frame, 43 or 170 ms, moves both an octave either way. A note an octave over another shares every overtone with it and sits in its seat; a harmonic two notes share goes with the lower. A note whose overtones are far from whole multiples (a bell, a piano's top) is found by the ones near enough to Fit, and the rest stay in the middle. It hears no onsets of its own, so a note sits down a frame after it is struck.
