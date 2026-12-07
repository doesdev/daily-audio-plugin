# What is new about Bifilar

## What is new

A mid/side equaliser in which each half moves the other's band
through a shared core. One band is on the middle and one on the
sides, each made by a coil, and the two coils are wound on one core.
When the middle is loud in its band it fills the core, and the band
on the sides is harder to magnetise too: its pitch moves up and it
widens, for as long as the middle sounds. Loud sides do the same to
the middle. There is no detector, no threshold, no attack and no
release, and nothing is turned down: the bands move.

It is a narrow claim. One half of a stereo sound working the other's
equaliser is sold (below). Doing it through the saturation of a core
both bands are wound on, so that what changes is where the band is
and not how much of it there is, is what was not found.

## Nearest existing things

- [Brainworx bx_dynEQ V2](https://brainworx.audio/products/brainworx/bx-dyneq-v2.html):
  a dynamic equaliser with a mid/side mode whose "cross-feed" lets
  the middle and the sides trigger each other, each with a filter on
  what triggers it, a threshold, attack and release. The nearest by
  far: the same idea of one half working the other's band. It turns
  a band's gain up or down by a detector; nothing saturates and the
  band stays where it is.
- Ironside, in this repo: the middle fills a core the sides are
  wound on, as a choke that takes the bottom off the sides. One way
  round, and a filter's corner, not the bands of an equaliser.
- Yoke, in this repo: three bands on one core on the whole sound.
  Bifilar is the same core with a band on each half.
- Mid/side equalisers in general (Brainworx bx_digital, FabFilter
  Pro-Q): a band can be put on either half; the halves do not work
  each other.

## Where I looked

On 7 December 2026: one search for mid/side dynamic equalisers in
which the middle controls a filter on the sides, which found
bx_dynEQ V2 and its reviews (Sound On Sound, Mix, MusicRadar), and
what I know of other mid/side equalisers. One search, not a survey:
a plugin or a patent could exist that it missed. No patent search by
technique was done.

## What would change this

A mid/side processor in which the two halves share a modelled core
or transformer and each band's pitch moves with the other half. A
transformer-coupled mid/side matrix in hardware whose core saturates
would be the same thing found in the wild, by accident.

## Against the best of its kind

Against bx_dynEQ V2, and FabFilter Pro-Q as the mid/side equaliser
people know, by `docs/design.md`'s seven:

- The picture: both bands as set and as the core has them, told
  apart by the shape of the line and a word at each dot, with the
  core as one bar in two parts. Under: no spectrum of either half
  behind the curves, which Pro-Q draws, and the curves are worked
  out from the core's meters, not measured.
- Precision: every number typed, stepped and fine with Shift; dots
  drag for pitch and gain.
- Comparing: undo, redo, A/B, Match, a Mix that waits, and the kit's
  solo of either half.
- Explaining itself: every setting says what it does at the foot,
  and the bar says which half filled the core.
- Fitting the screen: scales whole, three densities. Its window is
  taller than the kit's usual to hold three meters and the solo.
- Character: the house look. Its sound is this kit's own notion and
  no unit's. Nobody has listened to it.
- Presets: five, and five characters of core.

## Where it is under, in short

- Nobody has heard it.
- A coil is filled by sound in its own band, and a low band far
  sooner than a high one. A loud low note far under the middle's
  band does not move the sides at all. So which half moves which
  depends on where the bands are set, and a band set high hardly
  fills the core however loud its half is. bx_dynEQ's trigger has a
  filter of its own and can be set anywhere.
- One band a half, by the owner's choice. bx_dynEQ has two.
- Above the host's own rate each coil is told the other's flux once
  a sample of the host's, not at the rate it runs at.
- The core fills at the pace of the wave, with nothing to slow it.
