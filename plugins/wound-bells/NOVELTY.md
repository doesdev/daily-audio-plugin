# What is new about Wound Bells

## What is new

Wound Bells is an instrument whose every key is a struck coil and capacitor, and all its keys are wound on one core. A coil's core fills as it rings, and a fuller core makes every coil on it ring higher. So a note struck hard starts sharp and settles onto its pitch as it dies, a note struck soft hardly moves, and a loud new note pulls every note still ringing up with it for as long as it is loud: a chord is bent by whichever of its notes is loudest, and settles back together. How much of the one core the keys share is a setting, from each key on a core of its own (each note bends only itself) to all of them on one. What the core is made of decides how it bends: nickel holds and then gives at once, steel bends early, rings shorter as it fills, and dips a little flat before it rises.

What is struck can be a sound of a person's own. Its overtones are found, each with its loudness and how long it rang, and all of them ride on the key's coil: a struck glass or a gong starts sharp and settles, and a chord of them is pulled up by a hard low note, as the bodies are.

## Nearest existing things

- **A drum whose pitch rises with how hard it rings** (tension modulation). GenericDrum (ryukau, free) shortens the delays of its feedback network by how loud they ring, "more tension means higher pitch", so a hard hit starts sharp (https://ryukau.github.io/VSTPlugins/manual/GenericDrum/GenericDrum_en.html). It is one drum: its notes do not bend each other, and its two membranes share settings, not a nonlinearity. Wound Bells has the same rise on each note, made a different way, and what is new is that the rise is shared between keys. A drum that rises with level is old; that is "X". "With Y" is one core under every key.
- **Instruments whose strikes meet in a resonator.** SWAM Percussion Designer (Audio Modeling): "each strike adds energy to an instrument that may still be resonating, successive hits can interact with one another", within one instrument, and its makers say nothing of pitch moving with level (https://synthtopia.com/content/2026/12/05/audio-modeling-swam-percussion-designer-uses-physical-modeling-to-create-percussion). RipplerX (free) couples two resonators of one note, "serial and parallel coupling", with no nonlinearity named (https://github.com/tiagolr/ripplerx).
- **Sympathetic resonance.** Kawai's US 6,762,357 (filed 2002, lapsed for fees in 2016) sums every tone into one network of delays that rings at chosen pitches: notes meet there, but the network is linear, so one note never moves another's pitch (https://patents.google.com/patent/US6762357). Piano models do the same with strings.
- **This line's own coils.** Yoke, Ballast and Henry wind an equaliser's bands on one core so a loud note moves the bands; Quench makes notes from valve oscillators. Wound Bells takes the kit's coil (`kit_dsp::Inductor`) and makes the coils the notes themselves, each rung by a strike and not by a sound going through.

## Where I looked

- The web, on 2026-12-10: synthesizer voices sharing one saturating core; a loud note bending other ringing notes; nonlinear inductor resonators in sound synthesis; modal percussion with pitch that depends on level; drum synths with tension modulation; voices that modulate one another through shared nonlinearity.
- Read: GenericDrum's manual, RipplerX's page, SWAM Percussion Designer's announcement, Synth Berry's notes on its resonator, a news piece on Physical Audio's Modus (strings and plates joined by springs and rattles; no level-dependent pitch said), and US 6,762,357.
- Could not read: Membrum's manual (krate-audio, which turned up for tension modulation; its page moved to another host that could not be reached), Chromaphone 3's pages, the KVR thread on Modus, and JP S57-19797 A ("Nonlinear musical tone generator for plural sound synthesizer", 1982 by its number, and lapsed by age whatever it says).
- Papers: DAFx on tension modulation in membranes and on nonlinear modes turned up by title; each is one object, not keys sharing one.

## What would change this

An instrument, hardware or software, whose separate notes are made to move one another's pitch through one shared nonlinear element by how loud they all are together. Membrum, which could not be read, is the first place to look: if its notes share a tension, this is not new. A modal synth with a "global tension" or "shared body" that rises with the summed level of all voices would be the same idea.

## Against the best of its kind

The best of the field: SWAM Percussion Designer (paid), RipplerX (free) and GenericDrum (free); `benchmark.json` has each.

- **The picture.** Each note as a line at its pitch over the last four seconds, bending up and settling, with the core's fill beside them: the notes pulling on each other is what is drawn. None of the three draws a note's pitch moving. Under in that a picture of the struck body (the leaders' bars and plates) is not drawn at all.
- **Precision, compare, explains, fits.** The kit's: typed values, fine drag, undo, A and B, every setting's line at the foot, resizing. A and B and the history are forgotten when the editor is closed (`docs/design.md`).
- **Character.** The house look. Four struck bodies of three partials each, and a sound of a person's own with up to 24, where the leaders have dozens of models and up to 64 partials. Under still in models, and in the strike: the hit a sound began with, and its noise, are not played, so a drum loses its slap.
- **Presets.** Eleven, five of them on a sound they bring, that show what the core does. Under: the leaders ship hundreds.
- Not heard by a person, and no modulation, which the kit has not got.
