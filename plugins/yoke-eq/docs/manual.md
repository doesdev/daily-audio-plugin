# Yoke

Three bands of an equaliser, each made by a coil, and all three wound
on one core. Played quietly it is three plain bands. Played loud, the
core fills, and the bands move. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a bass, a drum bus or a whole mix. Set the three bands as
you would any equaliser's, then turn **Drive** up until the bar under
the picture starts to fill on the loud notes.

### The picture

![Played quietly](images/quiet.png)

Pitch runs along the bottom and dB up the side. The line is what the
three bands do together, and each band has a dot. Under them is the
core, as one bar.

When the sound is loud enough to fill the core, two things show. The
bar fills, in three parts: what the low band has put into it, then
the middle, then the top. And the line moves away from where the
bands were set, which stays as a dotted line: each band a little
further up and a little wider.

The line is worked out from how full the core is, to show which way
the bands have gone and about how far. It is not a measurement of
the sound.

Drag a dot across for its band's pitch and up for its gain; hold
Shift for a tenth of the speed. A double-click on a dot puts its gain
back to nothing.

### Setting things

The sheet has four tabs: one for each band and one for the core.
Drag a number to change it, hold Shift for fine, double-click it to
type one, or double-click its line for the default.

![A band's own numbers, in the light theme](images/band.png)

![The light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

### The three bands

Each band has a switch, a **Shape** (Bell, Low shelf or High shelf),
a **Frequency**, a **Gain** and a **Width**. These are the band as it
is played quietly.

The switch is whether the band is there at all. Off, it does nothing
to the sound and puts nothing in the core, whatever it is set to,
and its dot is a ring on the line. A band at no gain is not the
same: its coil is still on the core and still fills it.

![The top band off](images/off.png)

A host lists them by band:

- **Low band**, **Middle band**, **Top band**, the three switches;
- **Low shape**, **Low frequency**, **Low gain**, **Low width**;
- **Middle shape**, **Middle frequency**, **Middle gain**,
  **Middle width**;
- **Top shape**, **Top frequency**, **Top gain**, **Top width**.

### The core

![Share held](images/held.png)

**Drive** is how hard the sound is pushed into the core. At nothing
the bands are plain and never move.

**Share** is how much of one core the three bands are wound on. At
all of it, a loud low note fills the core for every band, and the
middle and the top move up and widen for as long as it sounds. At
nothing each band has a core of its own, and only moves for what is
at its own pitch.

![Each band on a core of its own](images/apart.png)

**Size** is the pitch at which a full level fills the core. A band
set under it fills sooner, so the low band usually leans first.

**Iron** is what the core is made of. Nickel holds straight and then
gives way at once. Steel bends early and gently, gives up its lift
sooner, and remembers which way it was last pushed.

### The coil's window

![The coil's window](images/coil.png)

Coil, at the foot, opens the core by itself: Drive, Size and Iron,
which are the same three as on the Core tab, with a character to
choose. A character is a kind of core to start from, such as a large
steel choke or a small nickel coil; it sets those three and leaves
Share and everything else alone. At rest puts the three back. The
small picture is the low band as it is set, dotted, and as the core
has it now, over a bar for how full the core is.

![A character chosen, in the light theme](images/coil-light.png)

### Levels, Mix and quality

**Input** and **Output** are the knob of two rings beside the meters,
and **Link levels** ties them so that pushing the input harder does
not make it louder. **Mix** is how much of what comes out is the
bands; the sound it is mixed with waits as long as they are late.
**Match**, the two bars on the header, holds the level going out to
the level coming in. **Bypass** is the power button.

**Oversampling** and **When rendering**, in Settings, set the rate
the coils run at. A coil bends the sound, and at a higher rate what
it adds does not fold back into hearing.

The output never goes past 18 dB over full scale.

## Troubleshooting

**Nothing moves.** Turn Drive up, or push the Input: the core only
fills when the sound is loud enough.

**The top band dips on every kick.** That is Share. Turn it down to
give each band a core of its own.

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
