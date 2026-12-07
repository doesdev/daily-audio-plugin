# Bifilar

An equaliser with one band on the middle of a stereo sound and one
on its sides. Each band is made by a coil, and the two coils are
wound on one core. When the middle is loud in its band it fills the
core, and the band on the sides moves up and widens along with the
middle's own; loud sides do the same to the middle. There is no
detector and no sidechain. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a stereo track or a mix. Set the middle's band where the
middle is strong, a voice's body or a bass, and the sides' band
where you want the sides to change while that plays. Turn **Drive**
up, on the Core tab, until the bar under the picture fills on the
loud parts.

A coil is filled by sound in its own band, and a low band far sooner
than a high one. So the half whose band is set low and has sound
there is the one that moves the other.

![Played quietly](images/quiet.png)

### The picture

Pitch runs along the bottom and dB up the side. The whole line is
the band on the middle, and the line of two strokes is the band on
the sides; each has a dot with its name. A band that is off is a
ring on the line of nothing.

Under them is the core, as one bar in two parts: the filled part is
what the middle has put into it, and the outlined part after it what
the sides have.

When the core fills, each line moves away from where its band was
set, which stays as a dotted line.

The lines are worked out from the core's meters, to show which way
the bands have gone and about how far. They are not a measurement of
the sound.

Drag a dot across for its band's pitch and up for its gain; hold
Shift for a tenth of the speed. A double-click on a dot puts its gain
back to nothing.

### Setting things

The sheet has three tabs: one for each band and one for the core.
Drag a number to change it, hold Shift for fine, double-click it to
type one, or double-click its line for the default.

![The sides' tab, in the light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

### The two bands

Each band has a switch, a **Shape** (Bell, Low shelf or High shelf),
a **Frequency**, a **Gain** and a **Width**. These are the band
played quietly.

The switch is whether the band is there at all. Off, its half comes
out as it went in, and it puts nothing in the core.

![The middle's band off](images/off.png)

A host lists them by band:

- **Middle band**, **Sides band**, the two switches;
- **Middle shape**, **Middle frequency**, **Middle gain**,
  **Middle width**;
- **Sides shape**, **Sides frequency**, **Sides gain**,
  **Sides width**.

### The core

![Share held](images/held.png)

**Share** is how much of one core the two bands are on. At all of
it, where Bifilar starts, each half moves the other's band as far as
its own. At nothing each has a core of its own, and the plugin is
two coil bands that do not know of each other.

**Drive** is how hard the sound is pushed into the core. At nothing
neither band ever moves.

**Size** is the pitch at which a full level fills the core. A band
set under it fills sooner, and one set over it later.

**Iron** is what the core is made of. Nickel holds straight and then
gives way at once. Steel bends early and gently.

**Mix** is how much of what comes out is the bands; the sound it is
mixed with waits as long as they are late.

**Balance** leans the result toward the middle or the sides.

### The coil's window

![The coil's window](images/coil.png)

Coil, at the foot, opens the core by itself: Drive, Size and Iron,
the same three as on the Core tab, with a character to choose. A
character sets those three and leaves Share alone. At rest puts the
three back. The small picture is the first band that is on.

### Listening, levels and quality

**Listen**, the three pills over the knob, plays both halves, the
middle alone or the sides alone. The Stereo sheet, from the header,
has **Sides from**: below that pitch the sides are taken away, to
keep bass in the middle.

**Input** and **Output** are the knob of two rings beside the meters,
and **Link levels** ties them so that pushing the input harder does
not make it louder. **Match**, the two bars on the header, holds the
level going out to the level coming in. **Bypass** is the power
button.

**Oversampling** and **When rendering**, in Settings, set the rate
the coils run at. Both halves always run at the same rate, so
neither is later than the other.

The output never goes past 18 dB over full scale.

## What it cannot do

It has one band a half. A band set high hardly fills the core, so it
moves the other only a little however loud its half is. Nothing
slows the core: it fills at the pace of the wave. And bands only
move up.

## Troubleshooting

**Nothing moves.** Turn Drive up, and check Share is not at nothing.
Then check the band that should do the moving is set where its half
is loud. A band set high fills late: raise **Size** to make it
fill sooner.

**A half comes out unchanged.** Its band is off: its dot is a ring.

**The lines on the picture are not what I hear exactly.** They are
worked out from the core's meters, not measured.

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
