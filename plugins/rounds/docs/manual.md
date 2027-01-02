# Rounds

Rounds is an echo that rings the changes on what you play, as a tower of bells does. The echo is a row of four to eight places, each a stroke long, in time with your song. Every time the sound goes round, the places swap in neighbouring pairs by the next change of a ringing method, so each repeat is the one before it rung one change further. Nothing ever moves more than one place a repeat, so the phrase is always nearly itself and never twice the same; and after a whole course it comes back round to the order you played it in. What you play joins the row as it is, so echoes of different ages, each rung a different number of changes, sound together. Every repeat is the sound you made, at another place in the row.

![The editor, eight places hunting](images/editor.png)

## Getting started

Put Rounds on something with a shape over a bar: a riff, a beat, an arpeggio, a phrase of eighth notes. At its defaults it rings Plain hunt on eight places of an eighth note each, which is one bar of 4/4: each repeat is a bar later, every place in it traded with a neighbour, and after sixteen bars the bar is as you played it. Then:

- press **Plain bob** for a longer course in which one place hunts while the others dodge round it;
- set **Bells** to 4 and play a beat: kick, snare and hats trade places a step at a time;
- press **Freeze** after a bar: nothing new goes in, and that bar rings the whole course at one level, back to rounds and round again;
- press **Held** to hear the same echo with nothing swapped, to compare.

### The picture

The glass is the course as ringers write it, turned on its side. Each column is one time round, from the left, and its places run from the first stroke at the top to the last at the foot, numbered down the side. A line is drawn for each place's sound as you played it, through every row, so you can follow one as it hunts out to the end and back, or dodges. The first and the last stroke as played are drawn heavier.

The row sounding now is numbered, each place by the stroke of yours that is in it, and the stroke being heard is ringed: the ring is wider the longer the Edges. Rows gone by are small dots. Rows to come shrink as what goes in now will fall by them, and with Freeze on they do not. A dashed line marks rounds, where the course comes back to the order as played. Along the foot the rows are counted, and along the top it says in words where in the course the ringing is and how long a stroke and a row are now.

Where the whole course fits, it is all shown. Plain bob on seven or eight has 84 or 112 rows, so the glass shows as many as fit, with the row now a third of the way in.

![Plain bob on six, at its nineteenth change](images/bob.png)

![The same in the light theme](images/bob-light.png)

![Four places, frozen](images/frozen.png)

![The same in the light theme](images/frozen-light.png)

Drag across the picture to set Bells, up and down to set Fall.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and the part of the picture it shapes turns purple with it.

![Bells being dragged: the lines it shapes turn purple](images/held.png)

![Fall being dragged, in the light theme: the rows to come turn purple](images/held-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one: `180` for Stroke time, say. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

The method and Freeze are always at the foot of the sheet. The other settings are on two tabs, **Ringing** and **Level**, each with a small chart of where its settings stand. The foot also says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone. With a number selected you can also just start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**. Press it to hear the sound without Rounds: it fades across in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

To put a setting on a knob of your own, right-click its number and choose **Learn a controller**, then move the knob. The setting shows the controller's number beside its name from then on, and your project remembers it. **Forget** in the same menu frees it, and Escape stops it waiting.

Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file you can copy to another machine. A dot beside the name means you have changed something since.

At the top right, the arrows undo and redo your changes (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings so you can hear which is better: B starts as a copy of A. The stacked bars step through three densities, Roomy, Regular and Dense, which trade the size of the numbers for room on the glass. The split disc switches between the dark and the light theme. The sun opens the settings (theme, density, how long a meter holds its peak, motion, fine drag), and the question mark turns help on: the foot of the sheet then also says each setting's range and where it rests. All of these are kept for every plugin of ours in the same host.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### At the foot

**Method** is how the places swap each time round.

- **Plain hunt** swaps the first two places and every pair after them, then the second and third and every pair after them, by turns. Every stroke hunts from its place out to one end of the row, back to the other and home, and the row comes back to rounds after twice as many repeats as it has places: 8 on four, 16 on eight.
- **Plain bob** is plain hunt, except that each time the first stroke as played gets back to the front, the first two places stay and the rest swap. That moves the others on by one, so the course is as many plain hunts as there are places less one: 24 repeats on four, 60 on six, 112 on eight. On four it rings every order the four can be in, each once.
- **Held** swaps nothing: a plain echo a row long, to hear the changes against.

**Freeze** stops anything new going round. What is in the row keeps ringing the changes, as loud as it is, for as long as Freeze is on. What comes in is still heard through it, as it is played.

### Ringing

**Bells** is how many places the row has, from 4 to 8. The echo is this many strokes long. Ringers call these Minimus, Doubles, Minor, Triples and Major, and the name under Rounds says which.

**Stroke** is how long one place is, as a note of your host's tempo: 1/32, 1/16, 1/8 triplet, 1/8, 1/4 triplet, 1/4 or 1/2. While your host plays, the rows are counted from the start of the song, so a bar rings the same row however you get to it. At **Free**, or in a host that tells no tempo, the stroke is Stroke time.

**Stroke time** is how long one place is with Stroke at Free, from 40 to 1,000 ms.

A row is never longer than six seconds. A longer one, say eight half notes at a slow tempo, is rung at half the stroke, or a quarter, so it still lands in time.

**Fall** is how much quieter each time round is than the one before, from -24 to -1 dB. At -1 dB the course of plain hunt on eight comes back to rounds 16 dB under where it began.

### Level

![The Level tab](images/level.png)

**Edges** is how long each place takes to give way to the next, from 1 to 30 ms, the one fading out as the other fades in. Short keeps the front of a drum crisp; long smooths a pad or a held note across the cut. With Freeze on, each pass fades at the same edges again, so a very long Edges wears a little dip into each one.

**Mix** blends the sound alone with the sound and its repeats. At 100% you hear your playing whole with the repeats over it; at 0% your playing alone.

**Output** sets the level after everything else, from -24 to +12 dB.

**In** and **Out** on the glass show the peak level before and after. If the level going out goes over full scale, the last segment lights and stays lit until you click it, and beside **Out** is how many samples have clipped, put back by the same click: bring Fall or Output down.

**Bypass** passes the sound through unchanged. It is the On button at the top right, and your host's own bypass for the plugin: the two are the same setting.

**Match** holds how loud it goes out to how loud it came in, so that you are not fooled by the repeats simply making it louder. It is the button with two bars beside On. It works on the level before Output, and it moves slowly, over a few tenths of a second, so it never pumps. It reaches at most 24 dB either way.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Rounds adds, the repeats, is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Latency

Rounds adds none. A mix by band adds its own latency, as above.

## Troubleshooting

**It sounds like a plain echo.** Held is chosen, or Freeze is on with nothing in the row. Or the sound is the same in every place, a held chord say, so swapping places changes nothing you can hear: Rounds wants something that differs from stroke to stroke.

**The swaps land off the beat.** Stroke is at Free, or your host tells no tempo, or Bells times Stroke is not a whole number of beats where you wanted bars: eight eighths or four quarters are a bar of 4/4, six eighths a bar of 6/8.

**There are small clicks at the cuts.** Turn Edges up. A note cut in the middle and joined to another always has some edge to it; Edges is how gentle it is.

**Frozen, a cut gets quieter over a long time.** Each pass fades across the same edges again. Keep Edges short while frozen.

**It uses more memory than most.** It keeps seven and a half seconds, for the longest row and a place over: about 3 MB at 48 kHz and 12 MB at 192 kHz.

## Sending

Any DAP plugin that listens to a sidechain can listen to Rounds, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Rounds from the list. Picking it there also works on its own: Rounds is then switched on for you.

What you hear from Rounds is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Rounds makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Rounds". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Rounds's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Rounds start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Rounds alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Rounds's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Rounds stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Rounds in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Rounds starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Rounds alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Rounds's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Rounds needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
