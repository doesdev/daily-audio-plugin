# Stillroom

Stillroom is a reverb whose room grows while the note holds still. It
listens to the pitch of what is played or sung, and while one note
holds its pitch the room grows longer, from a short room toward a
long one. The moment the pitch moves (a run, a new note, a slide)
the room shortens again. So a held note blooms into a long hall and
a fast passage stays clear in a small room, from one take, without
riding a fader.

![The editor at its defaults](images/editor.png)

## Getting started

Put Stillroom on a voice, a lead line, a solo instrument: one note
at a time is what it listens to. It starts all room and no dry
sound, as a reverb on a send is. On the track itself, set **Mix** to
about 30%, or pick one of the presets, which do.

Sing or play a run and then hold a note. The run stays in a room as
short as **Moving**; the held note grows its room toward **Held**
over **Settle**, and the next note brings it back over **Let go**.
**Steady** is how far the pitch may waver and still count as held.

### The picture

The dark glass shows the last four seconds.

The dashed line in the upper part is the note: it climbs and falls
with the pitch, and has gaps where there is no note. Behind it, in
columns, is the room it was given: each column as tall as the room
was long at that moment, on a scale from 0.2 seconds at the foot to
a minute at the top. Two rules cross the glass at **Moving** and
**Held**, with their values at the right. While a run plays the
columns stay near Moving; while a note holds they climb toward Held,
and a new note cuts them back. Round a note that has held half way,
two thin lines show the band **Steady** lets it waver in. At the top
left is how long the room is now.

With no sound playing, the glass draws the same for a phrase made up
to show what the settings do: a run up a scale, a held note with
vibrato coming in, and a rest. Change a setting and the phrase is
worked out again.

![Settle long and Let go slow: the room takes three seconds to grow](images/settle.png)

At the left of the glass, **In** and **Out** are the levels before
and after: each number is the peak, and the segments under it break
at -24, -12, -6, -3 and 0 dB. The last segment lights if the level
clips, and stays lit until you click it.

The glass is also a control: drag it across for Settle and up for
Held. Double-click it to put both back.

### Setting things

The settings are on two tabs. **Stillness** has how the room follows
the note, and the Mix; **Room** has the room itself and the Output.
Each tab's small chart shows where its settings stand.

The numbers are the controls. Drag a number, or the line under it,
left and right. While you hold it, it turns purple, the ends of its
range and a mark at its default appear, and what it shapes on the
glass turns purple with it.

![Held being dragged: its rule and the room turn purple](images/held.png)

![Steady being dragged, in the light theme: the band round the held note](images/steady.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for
single steps, and double-click a line to put it back to its default.
Double-click a number to type one. The foot of the sheet says what
the control under the pointer does.

Right-click a number for its menu: type a value, return to the
default, copy, paste, lock it so a preset leaves it alone, or learn a
controller for it. With a number selected you can also start typing
digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside
the name is the preset that is loaded. Press it to open the presets:
point at one to hear it, press it to keep it, and **Save as new**
keeps your own, as a file under
`%APPDATA%\doesdev\Stillroom\Presets`. Stillroom comes with five:
Voice: runs dry, long notes bloom; Lead line halo; Held notes hang
in the air; Send: rests bloom too; and A pad follows the singer.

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

### Stillness

**Moving** is how long the room rings while the pitch is moving,
from 0.2 to 10 seconds: the time to fall 60 dB in the middle of the
range. A run, a slide or a run of new notes keeps the room here.

**Held** is how long the room rings once a note has held still for
Settle, from 0.5 to 60 seconds. Between Moving and Held the room
grows evenly in ratio: half way is the length whose ratio to Moving
is the same as Held's to it. Held may be shorter than Moving, and
then a held note tightens the room instead.

**Settle** is how long a note must hold before the room has grown
all the way to Held, from 50 ms to 4 seconds. It grows steadily over
that time. A note shorter than Settle gets part of the way.

**Let go** is how quickly the room shortens again once the pitch
moves, from 10 ms to 1 second: in that time it falls most of the way
back toward where a new note starts. Short, and a new note snaps the
room small; long, and a held note's room carries on a while into the
next.

**Steady** is how far the pitch may waver and still count as held,
from 5 to 300 cents (a hundred cents is a semitone). The note is
measured against its own middle, which drifts slowly with it, so
vibrato within Steady counts as held and so does a slow glide.
Narrow, and a singer's vibrato counts as moving; wide, and small
steps between notes count as held.

**In rests**, at the foot of the sheet, is what a rest does to the
room, and what anything with no clear pitch does (noise, a breath, a
drum): **Keep** leaves the room as it was, so the tail of a held note
rings long through the rest after it; **Held** lets the room go on
growing, so rests bloom too; **Moving** shortens it, so the room is
long only while a note is sounding.

![In rests set to Held: the room goes on growing after the note](images/rests.png)

Stillroom listens to notes from G2 (100 Hz) to D6 (1.2 kHz): a
baritone's lowest notes to a soprano's highest. A note under G2 is
taken for no note, so it does what In rests says. It listens to one
note at a time; a chord is heard as whichever note is clearest, or
as no note.

### Room

![The Room tab](images/room.png)

**Size** is how big the room is, from 25% to 200%: how far apart its
echoes fall. It does not change how long the room rings.

**Dark** is how much sooner the top dies away than the middle, from
0 to 100%. At 0% the room rings as long at every pitch; at 100% the
very top dies away five times as fast, and the bass rings a little
longer.

**Wander** is how far the room's echoes drift, from 0 to 100%, so no
one pitch rings on in a long tail.

**Pre-delay** is how long after the sound the room begins, from 0 to
200 ms. At sample rates over 64 kHz the room starts about a
millisecond later than this.

### Sidechain

**Sidechain**, at the foot of the sheet, hands the listening to
another track. Route that track to Stillroom's sidechain input in
your host (the second input, named Sidechain), then switch it on.
That track's notes now set how long the room is, and this track's
own notes are not listened to. So a singer's held notes can lengthen
the room on a pad. The sidechain itself is never heard and never goes
into the room. With it on and nothing routed, no note is heard, and
the room does what In rests says.

![The sidechain's notes set the room](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain
sheet, which narrows down what is listened to. The button is filled
whenever something there has been changed, so that is seen with the
sheet shut.

- **Follows** is the switch itself: Input or Sidechain.
- **Of it** (a host lists it as **Part followed**) is which half of
  that sound is listened to: its **Middle** or its **Sides**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed
  is at each pitch drawn behind it. Drag in from either end to set
  **Followed from** and **Followed to**: outside them less is heard
  the further out, by 24 dB an octave. Narrowing it is a way to
  listen to one part of a sound: a lead over a bass, say. Double-click
  the strip to put both back.
- **Hear it** (**Hear followed** in a host) plays what is listened to
  in place of what Stillroom makes, for setting the rest by ear.

None of this filters the sound that goes into the room.

![The Sidechain sheet, listening from 100 Hz to 2 kHz](images/follow.png)

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet,
where the mix is set for each part of the spectrum instead of for the
whole of it: all of the room in the middle and less of it in the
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
step at a border, it crosses it.

Only the room is divided into bands. The sound that came in is never
filtered, so with every band at 0% you get it back exactly, and with
every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside
its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn.
Your host is told the new figure when you let go, and keeps the
track in time; expect a short gap in the sound as it does. For no
latency, keep to one band.

In a host's automation list these are **Bands**, the count of bands;
**Border 1**, **Border 2**, **Border 3**, **Border 4** and
**Border 5**, counted from the bottom; and **Band 1 mix**,
**Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and
**Band 6 mix**. Borders and mixes past the count of bands are kept
but not heard.

![The Mix sheet with three bands](images/mix-bands.png)

### Output

**Mix** blends the room with the sound that came in, from 0 to 100%.
It starts at 100%, all room, as a reverb on a send is.

**Output** is the level after everything else, from -24 to +24 dB,
on the Room tab.

**Bypass** passes the sound through unchanged. It is the On button at
the top right and your host's own bypass for the plugin.

**Match** holds the level going out to the level coming in, so a
longer room is heard as longer and not simply as louder. It works
before Output, and moves over a few tenths of a second, so it never
pumps.

A longer room carries more of the sound, so with nothing done a held
note's minute-long room would be nearly 20 dB louder than a run's
short one. Stillroom turns down what goes into a long room so that
only about 4 dB of that is heard, from the shortest room to the
longest: a held note blooms a little louder as well as longer.

### Left and right

The room is a stereo room: what comes in on the left and the right
goes in on its own side, and the room's two sides are unlike each
other, as a real room's are. The note is listened to in the middle
of the sound, or as the Sidechain sheet says.

## Troubleshooting

**The room never grows.** The note is not holding still enough:
widen **Steady**, or shorten **Settle**. A note under G2, or a chord,
may not be heard as a note at all. With Sidechain on, check that a
track is routed to it.

**The room grows on everything.** Narrow **Steady**, lengthen
**Settle**, or set **In rests** to Moving if it is the rests that
grow it.

**A held note's tail is cut short by the next note.** Lengthen
**Let go**.

## Linking

Any setting can move with the same setting in other DAP instances,
whichever plugins they are. Right-click a setting and choose **Link
with other instances**, and tick the ones to link.
