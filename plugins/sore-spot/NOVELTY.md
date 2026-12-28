# What is new about Sore Spot

## What is new

Sore Spot cuts the sound into three bands and puts a valve on each, and pushes each valve by how roughly the notes rub inside its own band. As the sound plays it hears its partials and how close each pair lies, in the way an ear finds two close notes rough, and it counts each pair in the band where the rub is. A bass a semitone off the kick's ring grits up the low band alone; a sour pair of voices in the middle drives only the middle; a lone high line over them stays clean, and when a band's notes resolve its grit goes and the others are not touched. How loud a band is plays no part, so a quiet clash under a loud clean part is still heard and driven, and what each push adds in level is taken off again after its valve. Turned round, each band blooms where its notes agree. Another track can do the hearing, so a pad's harmony decides where a guitar bites.

## Nearest existing things

- **This line's own Rough Patch** (2026-12-23): one valve on the whole sound, pushed by the roughness of the whole sound. Sore Spot is its leftover "the reading taken a band at a time, so only the band where the notes rub is driven". With one reading, a rough pair anywhere drives the whole sound, a loud clean bass hides a rub higher up (the reading is against the whole sound's power), and the grit lands on everything. Here the reading, the push and the valve are each a band's own.
- **William A. Sethares, US 5,504,270** (1994, expired, https://patents.google.com/patent/US5504270): reads an input's dissonance from its partials and moves the partials to change it. It moves pitches and drives nothing. Its measure, Plomp and Levelt's curve as Sethares fitted it, is the one used here.
- **Hoffman and Cook, "Real-time dissonancizers"** (DAFx 2008, https://dafx.de/paper-archive/details/qNVoBYc3QODfZfL--MXyKw), **Hyrkas, roughness control by moving and attenuating partials** (CMMR 2023, https://zenodo.org/records/10113480/files/cmmr2023_4b-1.pdf), **Pluta, partials attenuated in rough pairs** (2023, https://yadda.icm.edu.pl/yadda/element/bwmeta1.element.baztech-9ceb6082-c2b1-4338-9ae4-dbf77f6b1302/c/Pluta_Impact_2_2023.pdf) and **Villegas and Cohen, local dissonance minimisation in real time** (SIGMAP 2007, https://scitepress.org/PublishedPapers/2007/21388/pdf/index.html): each makes roughness the target, adding it or taking it out by moving or quietening partials. None reads it to drive a saturation, by band or whole.
- **Presti and others, TheMasker** (SMC 2024, https://iris.polito.it/retrieve/54c1a1ab-f951-4b28-b02d-8f1b1d309c3a/SMC2024_paper_id126.pdf): a per-band gain, 32 bands, driven by a masking threshold worked out from a sidechain. The nearest in shape (a reading a band drives that band), but its reading is masking, not roughness, and what it drives is an equaliser's gain.
- **Masking and unmasking tools** (Trackspacer, Fuser, Neutron's unmask, pure:unmask; `benchmark.json`): bands of one track turned down where another track overlaps them. Overlap of energy, not the beating of close partials, and a cut, not a drive.
- **Multiband saturators** (FabFilter Saturn 2, iZotope Trash, and the "underdub" research note on saturating in many bands so fewer notes share each, https://underdub.pages.dev/research-imd): each band has its own drive, set by hand or moved by an envelope follower, an LFO or MIDI. Their bands' drive follows level at most; none hears the harmony. The underdub note uses roughness only to measure what its fixed split saves.
- **Roughness readers** (Essentia's Dissonance, https://essentia.upf.edu/reference/std_Dissonance.html, and MIRtoolbox's mirroughness, https://code.soundsoftware.ac.uk/hg/camir-ismir2012/raw-annotate/tip/toolboxes/MIRtoolbox1.3.2/MIRToolbox/mirroughness.m): one number a frame for the whole spectrum, for analysis. Nothing is driven, and neither reads by band.
- **Adaptive and cross adaptive effects** (Verfaille and Depalle, Reiss and Brandtsegg's survey, both in Rough Patch's record): a feature steering an effect, in general. None of those found reads roughness.

Dropped on the way today: a valve driven by how this track rubs against another track. US 8,269,091 claims working out a consonance or dissonance index between a first sound and a second, with a priority of 2008, and may still be in force; unsure is dropped (`ideas/backlog.md`). Sore Spot reads one sound's partials against each other, as Sethares' lapsed patent and Rough Patch do; with the sidechain on it reads the other track's partials against each other and never one track against the other.

## Where I looked

- The web, by what it does: "multiband saturation each band drive follows dissonance roughness in that band", "frequency-dependent sensory dissonance per critical band audio effect real-time control", "saturation driven by dissonance between two tracks sidechain roughness plugin", "plugin detects clashing notes between two tracks dissonance sidechain effect reacts", "cross-adaptive audio effect inter-track dissonance feature modulates distortion".
- Shops and makers: KVR and Plugin Boutique saturation and multiband listings, Saturn 2's own help pages, iZotope's page for Trash, Nest Acoustics Delta (a saturator a sidechain drives through, whose page says nothing of how it reads it), the unmasking tools.
- Papers: DAFx, CMMR, SMC, SIGMAP, the adaptive effects literature carried from Rough Patch's search, and Gebhardt, Davies and Seeber on harmonic mixing by roughness (DAFx 2015, which picks a pitch shift for a DJ's mix).
- Patents, by technique: "audio processing parameter controlled by dissonance between first audio signal and second audio signal" and "multiband distortion amount controlled by spectral analysis of harmonic content per band". US 5,504,270, US 8,269,091 and US 12,328,556 (a lesson system's echo and noise suppression) were read; EP 1128360 could not be opened again.
- Rough Patch's own record, for everything it found on roughness driving a valve.

## What would change this

A saturator, a multiband processor or a paper in which each band's drive, or any nonlinearity's, follows the roughness or sensory dissonance of the partials in that band. The A-DAFx paper of 2006 and EP 1128360, which neither Rough Patch's run nor this one could open, are where it would most likely be.

## Against the best of its kind

The best of its kind are the multiband saturators: FabFilter Saturn 2 and iZotope Trash (`benchmark.json` has each on the seven points).

- **Picture**: theirs is the bands across the spectrum with each band's drive, over the sound. Sore Spot's is the same three bands across pitch, but what stands in each is the partials it hears and every pair that rubs, drawn as a bow between them as high as it rubs, and the band's push rising behind them: you see where the notes rub and what that does. Nobody else's shows the rub.

Known limits, said plainly: deep notes rub with their own harmonics by the ear's measure, so a bass alone reads 50 to 80% in the low band and is pushed a little at the defaults; a semitone under about 150 Hz is closer than a frame parts; nothing over 6 kHz is read; a sound cut off dead reads rough for a moment; the sound is about 85 ms late; and As rendered, with six valves, costs a fifth of a core at 48 kHz.
- **Precision**: the kit's numbers, typed, stepped and reset, a border typed as a note if you like. Saturn drags its crossovers on its display, has more band controls and can solo a band; Sore Spot's borders are numbers on the sheet, shown on the picture, and it cannot solo a band yet.
- **Compare and recover**: the kit's undo, redo and A/B, as Saturn has.
- **Explains itself**: every setting says what it does in the foot. Theirs have a manual first.
- **Fits the screen**: the kit's scaling; Saturn also resizes and goes full screen.
- **Character**: the house's glass, and the bows.
- **Presets**: a handful for where it is for. Under the leaders, who ship many.

Under the bar: no solo of a band, borders set on the sheet and not dragged on the picture, no modulation of its own beyond the reading (Saturn modulates almost everything), three bands where Saturn has as many as a person makes, and few presets.
