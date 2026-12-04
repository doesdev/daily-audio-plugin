# Kit Room

Kit Room is a reverb on its own. It is the room every Daily Audio
Plugin that puts a sound in a room is built on (Stillroom's), with
nothing put in front of it and nothing after: the same room, set by
the room's own settings. It is free, and it stays free.

What it lets you set that most free reverbs do not is how long the
room rings at each of five pitches, in seconds. A real room does not
ring as long at the top as in the bass, and what makes one room dark
and another bright is mostly that. Here it is five numbers, and a
picture of them.

![The editor at its defaults](images/editor.png)

## Getting started

Put Kit Room on a track and bring **Mix** down until the sound sits
in the room rather than behind it, about 30%. On a send, leave Mix at
100%, where it opens, so that only the room comes back.

Then set how long it rings. The five numbers at the left of the
sheet are the time, in seconds, for the room to fall 60 dB at 63 Hz,
250 Hz, 1 kHz, 4 kHz and 16 kHz. Drag one, or drag its dot on the
glass.

### The picture

The dark glass shows how long each pitch rings. Pitch runs along the
bottom, from 20 Hz to 20 kHz, and seconds up the side, to 30. The
line is where the room has fallen 60 dB: high where a pitch rings
long, low where it dies soon. The five dots on it are the five
times. Between two dots the room's time runs smoothly from one to
the other; the line drawn there is close to the room's own and is
not measured from it.

Under the line the sound is drawn dying away: bright at the bottom,
where it has only just been made, and fading up to the line. It is
brighter the more the room is ringing now, so a room with nothing in
it is dim.

Drag a dot up or down to set that time. Double-click near a dot to
put it back to its default.

![A long, dark room: the bass rings five seconds and the top half of one](images/dark.png)

### Setting things

The numbers are the controls. Drag a number, or the line under it,
left and right. While you hold it, it turns purple, the ends of its
range and a mark at its default appear, and what it shapes on the
glass turns purple with it.

![The 4 kHz time being dragged: its dot and its pitch turn purple](images/held.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for
single steps, and double-click a line to put it back to its default.
Double-click a number to type one. The foot of the sheet says what
the control under the pointer does.

Right-click a number for its menu: type a value, return to the
default, copy, paste, lock it so a preset leaves it alone, or learn a
controller for it. With a number selected you can also start typing
digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass (**Bypass** in a host's list). Beside
the name is the preset that is loaded. Press it to open the presets:
point at one to hear it, press it to keep it, and **Save as new**
keeps your own, as a file under
`%APPDATA%\doesdev\Kit Room\Presets`. Kit Room comes with six: A hall,
A small bright room, A plate, more or less, Long and dark, A stone
church, and Only the top rings.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z),
and **A B** flips between two sets of settings. The stacked bars step
through three densities, the split disc switches theme, the two
sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller.
Every setting can be automated by the host, and the host saves them
with the project. A and B and the undo history are not saved.

## The settings

### The five times

**63 Hz**, **250 Hz**, **1 kHz**, **4 kHz** and **16 kHz** are each
how long the room rings at that pitch: the seconds it takes to fall
60 dB there, from 0.1 to 30.0. They open at 2.6, 2.2, 2.0, 1.6 and
0.8 s, which is a hall: the bass rings longest and the top dies
first, as it does in air.

All five alike is a room that rings the same at every pitch, which
no real room does and which sounds bright and a little metallic. The
top two shorter than the rest is a dark room. The top two longer is
a plate, or nothing that was ever built.

![A small bright room: every pitch about half a second](images/small.png)

The room meets the time you ask at each of the five pitches. Two
times far apart side by side (a tenth of a second beside thirty) are
more than its filters can do, and it then gives the nearest it can:
the long one shorter than asked.

### The room

**Size**, from 25 to 200%, is how big the room is. Bigger, and its
echoes are further apart and slower to gather into a tail: the
sound takes longer to arrive and longer to become smooth. Size does
not change how long the room rings; the five times do that.

**Wander**, from 0 to 100%, is how far some of the room's lines
drift in length, slowly. It keeps a long tail from settling on any
one pitch and ringing there. At 0% nothing moves, which is cleanest
on a piano or anything else whose pitch must not waver. It opens at
50%.

**Freeze**, at the foot, holds what is in the room for as long as it
is on. Nothing dies away and nothing new goes in. The line on the
glass turns dashed and the sound under it stops fading, since
nothing in it is dying. Turn it off and the room rings out from
where it was.

![Frozen: the room holds what it had](images/frozen.png)

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet,
where the mix is set for each part of the spectrum instead of for the
whole of it: all of the effect in the low mids and none of it in the
bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it
is one band, which is the plain Mix. Double-click the band to cut it
in two where you clicked; do it again for more, up to six. Each band
is as tall as its mix: drag a band up or down to set it. Drag the
border between two bands left or right to move it, and double-click a
border to take it away. With the keyboard, the arrow keys set a band
or move a border, Enter cuts a band in two and Delete takes a border
away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not
step at a border, it crosses it, and the crossing is the same width
in Hz wherever the border is: wide to look at in the bass and a hair
in the treble.

Only what Kit Room changed is divided into bands. The sound that came
in is never filtered, so with every band at 0% you get it back
exactly, and with every band at the same mix you get exactly the
plain Mix.

**A mix by band adds latency**, and the sheet says how much beside
its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn.
Wide bands high up need little, and a narrow band low down needs the
most, because telling 90 Hz from 190 Hz takes a longer look at the
sound than telling 2 kHz from 5 kHz. The sheet says when a move
changes it. Your host is told the new figure when you let go, and
keeps the track in time; expect a short gap in the sound as it does.
There is no way of doing this with no latency that leaves the dry
sound untouched, so there is none here: for no latency, keep to one
band.

While Mix is set by band the Mix number on the main sheet is replaced
by the bands themselves. Press them, or the button, to open the sheet
again.

In a host's automation list these are **Bands**, the count of bands;
**Border 1**, **Border 2**, **Border 3**, **Border 4** and
**Border 5**, counted from the bottom; and **Band 1 mix**,
**Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and
**Band 6 mix**. Borders and mixes past the count of bands are kept
but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Output

**Mix** blends the room with the sound that came in, from 0 to 100%.

**Output** is the level after everything else, from -24 to +24 dB.

The two meters at the left of the glass are the level coming **In**
and the level going **Out**.

**Match**, beside the bypass at the top, holds what goes out at the
loudness of what came in, so adding the room does not make the track
louder. It follows slowly, over about a second, so it never pumps.
Output is still yours on top of it.

### Left and right

The room is one stereo room: what goes in on the left is heard on
both sides, as in a real one, and the two sides of its tail are
unlike. Kit Room never splits the sound into middle and sides.

Kit Room adds no latency unless Mix is set by band. It tells your
host how long it rings, so a render does not cut the tail short.

## Troubleshooting

**The sound is all room.** Mix opens at 100%, for a send. On a
track, bring it down.

**A long tail rings at one note.** Turn Wander up.

**A piano wavers in the tail.** Turn Wander down.

**Nothing new goes into the room.** Freeze is on.

**A time does not ring as long as its number says.** Its neighbour
is set far shorter. The room gives the nearest it can; bring the two
closer.

**The tail is cut off at the end of a render.** Kit Room tells the
host how long it rings, but some hosts ask only when playback
starts. Stop and start again after changing the times.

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
