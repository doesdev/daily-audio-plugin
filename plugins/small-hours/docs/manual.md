# Small Hours

A loudness contour that steps back by itself. Played quietly, the
ear loses the bass and the top, so a contour lifts both. It should
ease as the sound gets louder, and on a hi-fi that is a knob ganged
to the volume. Here the two lifts are made by coils on one core, each
taken off a second winding: the louder the sound, the fuller the
core, and the less of each lift there is. Nothing measures the
level, and there is no attack or release to set. It is in VST3 and
CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a mix or a track that has to carry at low level. Set
**Bass** and **Top** for how it should sound in the quiet parts.
Then play a loud part and set **Drive** so that the bar under the
picture fills there and the solid line drops toward the faint one.

![Played quietly](images/quiet.png)

### The picture

Pitch runs along the bottom. The dotted line is the contour as it is
set, which is how it is when played quietly. The solid line, with
the room under it filled, is the contour as the core has it now. The
faint line is the least it can be: what a full core still passes,
about a sixth of what each lift adds.

Under them is the core, as one bar, with how full it is and what the
bass lift has come to against what it was set to.

The line is worked out from how full the core is, to show how much
of the contour is left. It is not a measurement of the sound.

Drag the picture across for the pitch the bass is lifted under and
up for how far it is lifted; hold Shift for fine.

### Setting things

Drag a number to change it, hold Shift for fine, double-click it to
type one, or double-click its line for the default.

![The light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

**Bass** is how far the bass is lifted, played quietly, and
**Under** the pitch it is lifted under.

**Top** is how far the top is lifted, played quietly, and **Over**
the pitch it is lifted over.

**Drive** is how hard the sound is pushed into the core. The harder,
the sooner the contour steps back as the sound gets louder. At
nothing it never does, and this is two plain shelves.

![Drive held](images/held.png)

It is the bass that fills a core, far sooner than the top. So it is
loud bass that takes the contour away, and it takes it off both
lifts, since they are on one core. Loud treble with no bass under it
keeps its lift.

### The coil's window

![The coil's window](images/coil.png)

Coil, at the foot, opens the core: **Drive** again, with **Size**
and **Iron**, and a character to choose.

**Size** is the pitch at which a full level fills the core. Higher,
and more of the sound fills it, so the contour goes sooner.

**Iron** is what the core is made of. Nickel holds the contour and
then lets go of it at a level. Steel eases it early and gently.

A character sets those three. At rest puts them back. The small
picture there is the bass lift drawn as the kit's plain band, which
moves as the core fills; in this plugin it gives way instead, as the
main picture shows.

### Levels, Mix and quality

**Input** and **Output** are the knob of two rings beside the meters,
and **Link levels** ties them so that pushing the input harder does
not make it louder. Input is the other way to fill the core.
**Mix** is how much of what comes out is the contour; the sound it
is mixed with waits as long as it is late. **Match**, the two bars
on the header, holds the level going out to the level coming in.
**Bypass** is the power button.

**Oversampling** and **When rendering**, in Settings, set the rate
the coils run at. A coil bends the sound, and at a higher rate what
it adds does not fold back into hearing.

The output never goes past 18 dB over full scale.

## What it cannot do

It is not calibrated to hearing or to how loud your speakers are:
the contour is two shelves you set, and how soon it goes is Drive.
And the lift is taken away inside each turn of the wave, so a loud
low note is not only lifted less but bent a little, which adds
harmonics.

## Troubleshooting

**The contour never eases.** Turn Drive up, or push the Input. Loud
treble alone will not do it: it is bass that fills the core.

**It eases on everything.** Turn Drive down, or lower Size in the
coil's window.

**Loud bass sounds rough.** That is the lift being bent as it is
taken away. Less Drive, a smaller Bass, or some steel in Iron
softens it.

**The line on the picture is not what I hear exactly.** It is worked
out from how full the core is, not measured.

## Linking

Any setting can move with the same setting in other DAP instances,
whichever plugins they are. Right-click a setting and choose **Link
with other instances**: every DAP instance open is listed with a box.
Tick the ones to link; one that has no such setting is dimmed.
**All** ticks every one that can be, and **None** unlinks. From then
on, moving the setting in any of them moves it in all, in its own
units: 6 dB is 6 dB everywhere, and a value past another's range
stops at its end.

Right-click the power button to link Bypass, so several come on and
off together. A linked setting has a small link mark by its name.
Links are saved with your project. Each instance is listed by the
track it is on and then its plugin, as in "Drum Bus, Undertow". Where
a host does not tell a plugin its track, or two would read alike,
they are numbered in the order they were added.
