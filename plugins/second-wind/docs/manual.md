# Second Wind

Second Wind plays a sound's hit again each time the sound's own ring has fallen a set number of decibels. It parts each strike from the ring after it, keeps the strike, and follows the ring down: when the ring has fallen **Depth** below where it stood highest, the strike is played again over it, and the ring is followed from there to the next. A ring that dies fast brings its hit back soon; one that hangs on brings it back late; one that does not fall never brings it back. Nothing sets the pace but the sound.

![The editor, with a line of plucks going through it](images/editor.png)

## Getting started

Put Second Wind on a track of plucks, a drum, a piano, anything that is struck and rings. At its defaults each hit comes again four times, each time the ring has fallen 9 dB, a little quieter each time. Then:

- turn **Depth** down for the hits to come sooner and closer together, up for fewer and later;
- set **Repeats** to how many times each comes again;
- set **First** and **Fall** for how loud the first comes back and how much quieter each after it is;
- for a beat, try two repeats at Depth 9 dB with First and Fall at -6 dB: each drum gets a ghost of itself on its own pace, the kick late, the snare sooner.

A hit comes again over the same ring, so a long note held up by a damper pedal or a sustained string can bring its hit back slowly for seconds, and a muted or damped note in a quick flurry: the same setting does both, and that is the point.

### The picture

The glass shows the last four seconds, the newest at the right. The **ring**, dashed, is how loud the sound is once its strikes are taken out of it, in dB, with lines at -12 and -36 dB. Each hit heard is a dim dashed mark the height of the glass. The solid line under the ring is the level the ring must fall to for the hit to come again: it starts Depth under where the ring stood highest, and steps down Depth each time the hit comes again, until Repeats are used up. Each hit played again is a solid column with a dot, rising from where the ring stood when it came.

Above it, in words, is how fast the ring has been falling, read from the latest stretch between hits long enough to read, and what that makes the time between hits at this Depth: "Falling 13 dB a second: again every 713 ms".

![A beat through it: two ghosts a drum, each on that drum's pace](images/beat.png)

![The same beat in the light theme](images/beat-light.png)

With nothing playing, the glass shows a ring of its own falling 15 dB a second, so you can see what Depth and Repeats will do, and says so: "(a ring shown)".

![At rest, a ring shown](images/resting.png)

![At rest, in the light theme](images/resting-light.png)

Drag the picture up and down to set Depth.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and the part of the picture it shapes turns purple with it: Depth the line the ring falls to and the words; Repeats, First, Fall, Length, Tone and Spread the hits played again; Sensitivity the hits heard.

![Depth being dragged](images/held.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one: `3k` and `3000 Hz` both work for Tone. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

![Depth being dragged, in the dark theme](images/held-dark.png)

The settings are on three tabs, **Again**, **Hit** and **Out**, each with a small chart of where its settings stand. The foot of the sheet says what the control under the pointer does.

![The controls, with the pointer over Depth](images/controls.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone. With a number selected you can also just start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**. Press it to hear the sound without Second Wind: it fades across in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

To put a setting on a knob of your own, right-click its number and choose **Learn a controller**, then move the knob. The setting shows the controller's number beside its name from then on, and your project remembers it. **Forget** in the same menu frees it, and Escape stops it waiting.

Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file you can copy to another machine. A dot beside the name means you have changed something since.

At the top right, the arrows undo and redo your changes (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings so you can hear which is better: B starts as a copy of A. The stacked bars step through three densities, Roomy, Regular and Dense, which trade the size of the numbers for room on the glass. The split disc switches between the dark and the light theme. The sun opens the settings (theme, density, how long a meter holds its peak, motion, fine drag), and the question mark turns help on: the foot of the sheet then also says each setting's range and where it rests. All of these are kept for every plugin of ours in the same host.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Again

**Depth** is how far the ring falls, in dB, below where it last stood before the hit comes again, from 1 to 40 dB. It sets the pace: the time between hits is Depth over how fast the ring is dying. A note dying 20 dB a second at a Depth of 6 dB comes again every 0.3 s; at 12 dB, every 0.6 s.

The ring is followed from the highest it stands after a strike. For a note the split has not heard before, that is a little after the strike, as the split takes the first tenth of a second of any new note for the strike while it learns it, so the first hit again can come up to a tenth of a second later than the sum says. The ones after it keep the pace exactly.

**Repeats** is how many times a hit comes again, from 1 to 16. A new strike starts the count again, so on a busy part few hits use them all.

**First** is how loud the first hit again is against the hit as it was played, from -36 to +6 dB.

**Fall** is how much quieter each hit again is than the one before, from 0 to -24 dB a hit. At 0 every one is as loud as the first.

### Hit

**Length** is how much of each strike is kept to be played again, from 5 to 250 ms, with a millisecond before it so its front is whole. The last quarter fades out. Short keeps a click, long keeps the whole of a drum's crack and some of its body.

**Tone** is a low-pass on the hits played again, from 500 Hz to 20 kHz, open at its top. Lower it for the hits to come back softer than they went in, like an echo off a far wall.

**Spread** leans the hits played again left and right in turn, the first to the left, from 0 to 100%. At 100% the first is in the left alone and the next in the right alone.

**Sensitivity** is how small a rise counts as a strike to keep, from 0 to 100%. It is the kit's split's own sensitivity. A strike must also be sudden, its level jumping 15 dB within 3 ms, and no more than 10 dB under the ring it falls on, so a note that swells in is never taken for one.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Second Wind adds, the hits played again, is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency** on top of the split's (below), and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Out

**Mix** blends the sound with the hits played again and the sound alone. At 100% you hear the sound with every hit again, at 0% the sound alone.

**Output** sets the level after everything else, from -24 to +12 dB.

**In** and **Out** on the glass show the peak level before and after. If the level going out goes over full scale, the last segment lights and stays lit until you click it, and beside **Out** is how many samples have clipped, put back by the same click: bring First or Output down.

**Bypass** passes the sound through unchanged. It is the On button at the top right, and your host's own bypass for the plugin: the two are the same setting. Going in and out takes a hundredth of a second, so it can be automated without a click.

**Match** holds how loud it goes out to how loud it came in, so that when you add hits you hear what they do to the rhythm and are not fooled by it simply being louder. It is the button with two bars beside On. It works on the level before Output, so Output is still yours to set on top, and it moves slowly, over a few tenths of a second, so it never pumps. It reaches at most 24 dB either way.

### When rendering, and When playing

**When rendering**, in Settings (the button with two sliders), is what an export to a file gets. **Best**, where it starts, finds, keeps and plays the hits again at your session's full rate whatever it is, whatever that costs, since nobody is waiting on a render in time. **As playing** renders just what you hear while playing, which at 96 kHz and up works at half the rate to save the processor. Below 96 kHz the two are the same.

**When playing**, beside it, is what you hear while playing. **Light**, where it starts, is Second Wind made cheap as above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: it works at the full rate at 96 kHz and up. On the machine it was measured on that takes 5% of a core at 96 kHz, where Light takes 3%, and 11% at 192 kHz, where Light takes 6%. Below 96 kHz the two are the same. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default**, under them, makes both where every new Second Wind starts.

### Latency

Parting a strike from its ring takes a look a few milliseconds ahead, so Second Wind is up to 5 ms late, and tells your host so: the host plays the track that much earlier and keeps it in time. The sound that comes through is the sound exactly, as late as that; a mix by band adds its own on top. At 96 kHz and up, while playing, the strikes are found and played again at half the rate (see below), which makes it 4.8 ms late at 96 kHz and 4.1 ms at 192 kHz. In a render to a file, and with When playing at As rendered, it works at the full rate and is 3.8 ms late at 96 kHz and 4.3 ms at 192 kHz.

## Troubleshooting

**Nothing comes again.** The ring has to fall. A held organ note, a pad or a sustained synth does not, so nothing comes back: that is the idea. Lower Depth, or check that there are strikes to keep: a sound that swells in has none.

**The hits come again in a rush.** A ring that stops dead falls very fast, so all its Repeats come at once. Raise Depth, or lower Repeats.

**It is too busy on a beat.** Each drum's hit brings its own ghosts. Lower Repeats to one or two and First to -6 dB or less, or raise Depth.

**It costs more at a high rate.** The split that parts strikes from rings is the dearest part of the kit, about 4% of a core at 48 kHz on the machine it was measured on. At 96 kHz and up, while playing, it finds, keeps and plays the strikes at half your session's rate, so it costs about what it does at 48 kHz. A render to a file has no hurry, and gets the full rate, as playing does with When playing at As rendered. What it takes and leaves under 20 kHz is the same either way, to half a decibel, and Tone still works at your session's rate; only what is over 20 kHz is not played again, which Tone at its top already takes most of. At 88.2 kHz it works at the full rate, as before: there the filters that halve the rate would take 0.7 dB off the hits at 20 kHz.

## Sending

Any DAP plugin that listens to a sidechain can listen to Second Wind, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Second Wind from the list. Picking it there also works on its own: Second Wind is then switched on for you.

What you hear from Second Wind is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Second Wind makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Second Wind". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Second Wind's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Second Wind start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Second Wind alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Second Wind's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Second Wind stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Second Wind in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Second Wind starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Second Wind alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Second Wind's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Second Wind needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
