# What is new about Small Hours

## What is new

A loudness contour that eases by itself with no measurement of how
loud the sound is. Played quietly the ear loses the bass and the
top, so a contour lifts both, and it ought to step back as the sound
gets louder. Every one found does that from outside: a knob ganged
to the volume, a level the person types in, or a meter that reads
the sound and moves the contour. Here the two lifts are shelves made
by coils on one core, each taken off a second winding. The louder
the sound, the fuller the core, and the less of each lift the
winding is given. Nothing reads the level, and there is no attack or
release: the iron is the whole of it.

It is a narrow claim, and it is not a better loudness contour. The
ones below follow the measured curves of hearing, and this follows a
core. What is claimed is the mechanism: a contour that gives way
because the thing that makes it saturates.

The kit's coil had to learn it. A plain coil band stays as tall as
its core fills and only moves up, which was measured (an 8 dB shelf
lost half a dB), so a band taken off a second winding was added to
the kit for this (`docs/tone.md`).

## Nearest existing things

- [APU Loudness Contour](https://www.kvraudio.com/product/apu-loudness-contour-by-apu-software):
  the standard curves (ISO 226, Fletcher and Munson and others), in
  linear or minimum phase, and an Adaptive SPL mode in which the
  reference level follows the loudness of what comes in, so the
  contour answers the material by itself. The nearest: the same
  behaviour, by measuring. It is truer to hearing than this is.
- [LSP Loudness Compensator](https://www.kvraudio.com/product/lsp-loudness-compensator-by-linux-studio-plugins-project):
  the equal-loudness curves applied for a level the person sets.
- [WOK Loudness](https://www.kvraudio.com/product/loudness-by-wok)
  and mda Loudness: the loudness button of an old amplifier, set by
  hand.
- A hi-fi amplifier's loudness control: a tapped volume pot, so the
  contour follows the knob, not the sound.
- Yoke and Henry, in this repo: coil bands that move as the core
  fills. These give way.

## Where I looked

On 7 December 2026: one search of KVR and makers' pages for
loudness contour and equal-loudness plugins that follow level by
themselves (APU, LSP, WOK, mda, a CLAP gain plugin with ISO 226
correction). One search, not a survey: a plugin or a patent could
exist that it missed. No patent search by technique was done.

## What would change this

A loudness or tone circuit, in a plugin or an amplifier, whose lift
is deliberately taken through a saturating core so that it eases
with level. A passive tone stack with a small output transformer may
do it by accident.

## Against the best of its kind

Against APU Loudness Contour and LSP Loudness Compensator, by
`docs/design.md`'s seven:

- The picture: the contour as set, as the core has it now, and the
  least it can be, with the core as a bar and the bass lift now in
  dB against what was set. Under: APU draws a spectrum behind its
  curve; this draws none, and its curve is worked out from how full
  the core is, not measured.
- Precision: every number typed, stepped and fine with Shift; the
  picture drags for the bass lift and its corner.
- Comparing: undo, redo, A/B, Match and a Mix that waits.
- Explaining itself: every setting says what it does at the foot,
  and the picture says in words what the bass lift has come to.
- Fitting the screen: scales whole, three densities.
- Character: the house look. Under by a long way on being right:
  its curves are two shelves, not the curves of hearing; it knows
  nothing of how loud the room is; and it eases at the pace of the
  wave, which bends the lift where a leader's contour is clean.
  Nobody has listened to it.
- Presets: five, and five characters of core.

## Where it is under, in short

- Nobody has heard it.
- It is not calibrated to anything. A contour should depend on how
  loud the speakers are, which a plugin cannot know and this does
  not ask.
- The lift is taken away inside each turn of the wave, so a loud low
  note is not only lifted less but bent: harmonics are added where a
  leader's adaptive contour only moves a clean curve.
- The bass is what fills the core, so loud treble with no bass under
  it keeps its lift.
- The coil's window draws its small picture as a plain band, which
  moves and does not give way.
