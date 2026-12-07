# What is new about Ballast

## What is new

An equaliser whose bands are moved by another track through the
iron. Three bands made by coils share one core, and the core has one
more winding that a key is sent through: the track routed to the
sidechain, or with none the sound itself between two pitches. The key
is never heard. It fills the core, so for as long as it sounds every
band that is on is harder to magnetise: its pitch moves up, it
widens, and there is less of it where it was set. When the key stops
the bands come back.

What the plugins found do with a sidechain is turn something down: a
band's gain, or a spectrum's worth of bands. Here nothing is turned
down. The band is still there, as tall, somewhere else. And there is
no detector, no attack and no release: the core is what follows.

It is a narrow claim. A core filled by a second winding is as old as
the saturable reactor, and filters moved by one are in hardware
(below). Sending another track's sound through that winding to move
the bands of an equaliser is what was not found.

## Nearest existing things

- [Wavesfactory Trackspacer](https://www.pluginboutique.com/product/2-Effects/71-Dynamics-Processor/3259-Trackspacer):
  32 bands that read the sidechain's spectrum and cut the same shape
  out of the track, with attack and release. It finds where to cut by
  itself, which Ballast cannot; it cuts, where Ballast moves.
- [ZL Equalizer](https://zl-audio.github.io/plugins/zlequalizer/manual)
  and the dynamic equalisers like it (FabFilter Pro-Q, TDR Nova): a
  band's gain follows a level, the track's own or a sidechain's,
  through a detector. The band's pitch and width stay where they are.
- [MeldaProduction MAutoDynamicEq](https://r2.gear4music.com/media/85/854136/download_854136.pdf):
  each band with a level processor of its own, which can measure a
  sidechain and move the band's gain, and by its settings its pitch
  and width. The nearest in effect: a band another track can move.
  It is a detector and a mapping; nothing saturates.
- The Rotor Sound phaser and Hammond's vibrato, as described in
  [a thread on diyAudio](https://www.diyaudio.com/community/goto/post?id=8012396):
  filters made with saturable reactors whose control winding an
  oscillator drives, so the filters sweep. The same mechanism in
  hardware, moved by an oscillator and not by another sound.
- Ironside, in this repo: the middle fills a core the sides are
  wound on, and a sidechain can fill it instead. A choke on the
  sides, not the bands of an equaliser.
- Yoke, in this repo: the same three bands on one core, moved by
  their own sound.

## Where I looked

On 7 December 2026: Plugin Boutique, KVR and makers' pages for
sidechain equalisers and unmasking tools (Trackspacer, ZL Equalizer,
MAutoDynamicEq, and what I know of Pro-Q, Nova and soothe); and one
search for an equaliser or filter moved by a saturable reactor's
control winding from a sidechain, which found the hardware above and
the Natalus equaliser, whose transformer limits peaks. Two searches
and what I remember, not a survey: a plugin or a patent could exist
that they missed. No patent search by technique was done beyond
that.

## What would change this

A plugin or a unit in which an audio sidechain drives a winding (or
a model of one) on the core of an equaliser's coils. MAutoDynamicEq
set so that a sidechain moves a band's pitch gets a like result by
other means, and if that is what a person wants, it does more.

## Against the best of its kind

Against Trackspacer, MAutoDynamicEq and ZL Equalizer, by
`docs/design.md`'s seven:

- The picture: the bands as set and as the core has them now, the
  key's last few seconds, and the core as one bar in two parts, the
  key's and the sound's own. Under: there is no spectrum of either
  sound behind the curve, which Trackspacer and ZL both draw, and
  the curve is worked out from how full the core is, not measured.
- Precision: every number typed, stepped and fine with Shift; dots
  drag for pitch and gain.
- Comparing: undo, redo, A/B, Match, a Mix that waits, and Hear for
  what is followed.
- Explaining itself: every setting says what it does at the foot,
  and the bar says whose doing the core is.
- Fitting the screen: scales whole, three densities.
- Character: the house look. Its sound is this kit's own notion and
  no unit's. Nobody has listened to it.
- Presets: five, and five characters of core. Fewer than any leader.

## Where it is under, in short

- Nobody has heard it. The key fills the core at the pace of its own
  wave, so a low key moves the bands at its own pitch and marks the
  sound with it. There is nothing to slow that.
- It does not find where two tracks clash: the bands are set by
  hand. Trackspacer does that by itself.
- With no sidechain it is close to Yoke with a filter on what fills
  the core. The owner would sooner it needed a sidechain, and chose
  this so that it does something as soon as it is put on a track.
- A low key fills the core far sooner than a high one. That is a
  coil's own way, and it means a hi-hat barely moves anything.
