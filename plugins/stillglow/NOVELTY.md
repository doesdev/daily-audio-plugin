# What is new about Stillglow

## What is new

A valve whose character follows whether the note is standing still.
It listens to the pitch of what is played or sung, and while one note
holds its pitch the valve is pushed harder (from Moving toward Held)
and its resting point leans off the middle of its curve (Lean), so a
held note turns over from the clean, odd harmonics of a valve run
straight to the thick, even bloom of one run lopsided; the moment the
pitch moves (a run, a new note, a slide) it goes back within Let go.
What the push adds in level is taken off again after the valve, so a
held note grows richer, not louder. From one take and with no
automation, a lead line's runs stay clear and its long notes glow. A
sidechain can be the one whose notes are listened to, so a singer's
held notes can make a guitar bloom.

What moves the valve is not the level (which an envelope follower on
a saturator follows), not the pitch itself (which a pitch modulator
maps to a value) and not the frequency, but how still the pitch is,
and what it moves is the valve's operating point, so the harmonics
turn over from odd to even rather than only growing.

## Nearest existing things

- **Stillroom and Stillwide** (this line, `plugins/stillroom`,
  `plugins/stillwide`): the same reading of a held note, through the
  kit's `Stillness`, steering a room's decay and a width. Stillglow
  takes it to a valve, which neither has, and to the harmonics, which
  neither touches. The backlog named this (the stillness steering a
  valve's bias) as left for a later run; it had not been searched.
- **Blue Cat Audio AcouFiend**
  (https://www.bluecataudio.com/Doc/Product_AcouFiend/): brings in a
  simulated acoustic feedback once it detects a sustained note, and
  lets it go when a note is bent. It adds a feedback tone at a
  harmonic of the note; it does not move a saturator's drive or its
  operating point, and the sound itself is not bent harder.
- **Boss FB-2 Feedbacker/Booster**
  (https://www.boss.info/us/products/fb-2/) and **DigiTech FreqOut**
  (https://www.adorama.com/col/productManuals/DTFREQOUT.pdf): pedals
  that make a held note feed back, after an onset time, at a chosen
  harmonic. Again a tone added on a held note, not a change in how
  hard and where a valve is worked.
- **FabFilter Saturn 2**
  (https://www.fabfilter.com/products/saturn-2-multiband-distortion-saturation-plug-in):
  a modulation matrix with envelope followers can ride drive with the
  level. A held note and a run at the same level drive it the same;
  nothing in it hears pitch.
- **MeldaProduction modulators, Pitch mode**
  (https://www.meldaproduction.com/tutorials/modulators-pitch-mode):
  the detected pitch mapped to any setting, drive and bias included
  in its saturators. What steers is the pitch's height, not how long
  it has held: a held high note and a run around it move it alike.
- **Yamaha, US 6,816,833 / EP 0913808** ("Audio signal processor with
  pitch and effect control", filed 1998): an effect on a made harmony
  voice varied with the difference between the sung pitch and the
  harmony's; a new note begins when the pitch strays past a
  threshold. Nothing on a saturator, a bias, or how still the pitch
  is. The US patent was filed in 1998 and has expired by its term.
- **Adaptive digital audio effects** (Verfaille, Zölzer and Arfib,
  IEEE TASLP 2006): a feature of the sound steering a setting of an
  effect, in general. A stillness of pitch steering a valve's
  operating point is one point in the space it maps; it names none.

## Where I looked

- The web, for saturators steered by held notes and pitch: "saturation
  plugin drive increases on sustained held notes, clean on fast runs,
  pitch tracking", "tube distortion plugin modulated by pitch
  detection legato sustain detector bias", "\"held note\" distortion
  effect automatically adds saturation while note sustains plugin"
  (extended), "MeldaProduction modulator pitch mode ... saturation".
- Hardware that acts on a held note: Boss FB-2, DigiTech FreqOut.
- Patents, through the web: "patent audio effect parameter controlled
  by detected pitch stability sustained note distortion amount",
  which found the Yamaha patent above; its abstract and description
  were read at the EPO.
- The searches made by Stillroom and Stillwide
  (`plugins/stillroom/NOVELTY.md`, `plugins/stillwide/NOVELTY.md`),
  which covered effects steered by pitch, held notes and level, and
  the adaptive effects literature.
- Not looked at closely: Max for Live and modular rigs, where a pitch
  follower, a slew and a sample and hold could be patched by hand to
  something like a stillness and sent to a drive. Google Patents
  itself did not answer a fetch here.

## What would change this

- A saturator, amp sim or pedal whose drive or bias moves with how
  long a note has held its pitch, or that cleans up on a pitch change.
- A patent in force on a nonlinearity's operating point steered by a
  pitch stability measure. Then it is dropped.

## Against the best of its kind

The leaders in `benchmark.json` are FabFilter Saturn 2 and Soundtoys
Decapitator.

- **Picture**: the harmonics a note is given, second to ninth, as a
  ladder of columns: the ladder at Moving dashed, the ladder at Held
  in outline, and the ladder now filled in, with the last four
  seconds of how still the pitch has been along the foot. So the
  turn from odd to even is seen as a note holds. Saturn shows its
  bands over a spectrum and its modulation moving; Decapitator a
  needle for the drive going in. Neither shows which harmonics are
  given, nor why they change.
- **Precision**: the kit's values; the one knob for the levels.
- **Compare and recover**: the kit's undo, redo and A/B, forgotten
  when the editor closes (the kit's gap). Decapitator's manual names
  neither.
- **Explains itself**: an about for every setting at the foot.
- **Fits the screen**: scales to any window, three densities.
- **Character**: the house look.
- **Presets**: four of its own, far under Saturn's library. Under
  until a person has listened and said which uses they reach for.

The kit's own gaps apply as well (`docs/design.md`, "Where the kit is
still under the bar"): A and B and the undo history are forgotten
when the editor is closed, and there is no modulation.
