# What is new about Stillwide

## What is new

A widener whose width follows whether the note is standing still. It
listens to the pitch of what is played or sung, and while one note
holds its pitch the sound opens out from the Moving width toward the
Held one over Settle; the moment the pitch moves (a run, a new note,
a slide) it closes back toward the middle within Let go. So a held
note blooms out to the sides and a fast line stays narrow and
focused in the middle, from one take, with no automation. The width
is made from the middle itself, put only on the sides, so what is
heard in mono is the sound as it came in, at every setting. A
sidechain can be the one whose notes are listened to, so a singer's
held notes can open out a pad.

What moves the width is not the level (which a dynamic widener or a
ducker follows), not the frequency (which a per band widener sets and
leaves) and not the pitch itself, but how still the pitch is.

## Nearest existing things

- **Blue Cat Audio AcouFiend**
  (https://www.bluecataudio.com/Doc/Product_AcouFiend/): brings in a
  simulated acoustic feedback as soon as it detects a sustained note
  or chord, and its Pitch sensitivity makes the feedback disappear
  when a note is bent. The nearest found to hearing a held note and
  acting on it, and the reason a delay whose repeats build on held
  notes was not made today. What it adds is a feedback tone at a
  harmonic, in the sound's own place; it does nothing to the stereo
  picture and has no notion of the middle and the sides.
- **Stillroom** (this line, `plugins/stillroom`): the same reading of
  a held note, steering a room's decay. Stillwide takes that reading
  to the stereo picture, where it moves nothing in time.
- **Dynawide** (https://www.pluginboutique.com/products/12557-Dynawide):
  width set by band, with Width Limit buttons as safety nets. The
  width is a setting per band; nothing on its page moves it with the
  sound.
- **HoRNet ZeroWidth** (https://www.kvraudio.com/news/67237): measures
  how alike left and right are in seven bands over a learn pass of
  ten to fifteen seconds, then sets an Auto Width on the side per
  band. It is learnt and then held; it does not follow the notes.
- **Softube Widener** (https://softube.com/user-manuals/widener):
  five fixed algorithms (Classic, Frequency Spread, Rotation, Ambience,
  Reflections), an Amount and an output Width that gains the side,
  with a goniometer and a correlation meter. Nothing in it responds
  to the dynamics or the notes.
- **Polyverse Wider** (https://polyversemusic.com/products/wider):
  widens a mono sound by up to 200% and stays in phase with itself in
  mono, with the lows kept out. Width is a fixed setting.
- **Zynaptiq WIDE**
  (https://www.production-expert.com/production-expert-1/zynaptiq-wide-review-we-check-out-width-that-works):
  finds the off centre parts of a mix in time and frequency and
  widens those; one mode keeps transients out. What it follows is
  where a part sits, not how still its pitch is.
- **Adaptive digital audio effects** (Verfaille, Zölzer and Arfib,
  IEEE TASLP 2006, and the DAFx line of work after it): the general
  idea that a feature of the sound, pitch among them, can steer any
  setting of an effect, width included. It names no stillness of
  pitch and no widener steered by one; a stillness of pitch steering
  a width is one point in the space it maps.

## Where I looked

- The web, for delays and wideners steered by pitch, held notes,
  legato against staccato, and for dynamic and automatic wideners:
  "delay plugin feedback controlled by pitch detection sustained
  note", "echo plugin repeats build while note is held, clear when
  pitch changes", "dynamic stereo width plugin width follows input
  envelope or pitch", "stereo widener sustained notes wide transients
  narrow plugin", "widener plugin pitch detection held note vocal
  width automatically".
- KVR and Plugin Boutique's stereo width category, through the
  searches above: Dynawide, ZeroWidth, StereoVault, Lifeline Width,
  Omega Width, A1StereoControl, Softube Widener, Polyverse Wider,
  Zynaptiq WIDE, Nugen Stereoizer. None follows the notes.
- DAFx's archive (2023 to 2026) through the search for adaptive
  effects steered by pitch stability: nothing on width.
- Stillroom's own search (`plugins/stillroom/NOVELTY.md`), which
  covered reverbs and freezes steered by pitch and level, and the
  adaptive effects literature.
- Not looked at: Google Patents, by technique. A widener steered by a
  feature of the sound is wide enough ground that a patent on
  "spatial processing controlled by a pitch tracker" may exist; none
  turned up in the web searches. Not looked at closely: Max for Live
  devices, where a pitch follower mapped to a width is a patch a
  person could make.

## What would change this

- A widener or an imager, plugin or hardware, whose width moves with
  how long a note has held its pitch, or that narrows on a pitch
  change. A Max for Live patch or a modular rig doing it by hand
  would make it a convenience and not new.
- A patent in force on a stereo width steered by a pitch stability
  measure. Then it is dropped.

## Against the best of its kind

The leaders named in `benchmark.json` are Softube Widener and
Dynawide, with Polyverse Wider beside them.

- **Picture**: the note's path over the last four seconds, with the
  width it gave drawn as a fan opening either side of a centre line,
  so a held note is seen to spread and a run to stay narrow. Softube
  Widener has a goniometer and a correlation meter; Dynawide a
  spectrum. Neither shows why the width is what it is, since in
  neither does it move by itself.
- **Precision**: the kit's values. Under in one way: no note names
  for a pitch (nothing here is set by one).
- **Compare and recover**: the kit's undo, redo and A/B, forgotten
  when the editor closes (the kit's gap). Dynawide's page lists A/B,
  copy and paste and undo; Softube's manual does not say.
- **Explains itself**: an about for every setting at the foot.
- **Fits the screen**: scales to any window, three densities.
- **Character**: the house look.
- **Presets**: five of its own, under Dynawide's library. Under until
  a person has listened and said which uses they reach for.

The kit's own gaps apply as well (`docs/design.md`, "Where the kit is
still under the bar"): A and B and the undo history are forgotten
when the editor is closed, and there is no modulation.
