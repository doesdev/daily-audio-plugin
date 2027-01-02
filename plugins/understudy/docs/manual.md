# Understudy

Understudy plays the hit your part left out. It learns how loud each place in the bar usually is and keeps the last time round as it was played; where a moment falls well under what is usual there, it plays in that moment's place what was there the time before: the snare the drummer skipped, the bass note that did not speak, the same hit at the same place in the bar. Everything played as usual passes through as it was.

![The editor, on a beat with the snare left out on four, just past it](images/editor.png)

## Getting started

Put Understudy on a part that comes round: a drum track or a single drum, a bass line, a riff, a loop. Play the song. The first time round it only listens and nothing is played. From the second time on, a hit that is usually there and this time is not is played in its place. Then:

- set **Round** to how long the part takes to come round: a bar for most beats, two or four for a pattern that answers itself;
- turn **Missing** down to stand in for hits that were only played much too softly, up to stand in only for hits left out altogether;
- set **Learn** to **Held** if a hit left out again and again should still be stood in for, or if the part stops and should play on.

What stands in is the whole sound of that moment the time before. On one drum or one instrument that is the hit itself. On a mixed loop it is everything that was playing there, which is the same as long as the rest of the loop is played alike.

A part that never repeats has no habit and nothing to stand in with. This is the wrong tool for a solo.

### The picture

The glass is one time round the part, from left to right, with a line a beat. The pale ground is what is **usual**: how loud each place has been over the last few times round, with its edge drawn as a line. Over it stands a column for each place, as loud as the part was played there this time. Where a hit was left out the columns fall short of the ground, and what was played in its place is lit above them, as loud as it played, marked **stood in**. Columns the song has not reached yet this time round are dimmer. The upright line across the whole glass is where the song is now.

Along the top it says how many times it has heard the place it is at, up to Memory, and how many times it stood in this time round, or that it is standing in now.

![A bass line with a note that did not speak, stood in for](images/bass.png)

![The same line in the light theme](images/bass-light.png)

When the part is played whole, nothing is lit and the part passes as it was.

![The same beat with nothing left out](images/whole.png)

The first time round there is nothing usual yet, only what is being heard, and nothing is played.

![The first time round](images/first.png)

Until something has been played, the glass shows a bar of its own, with the backbeat on four left out and stood in for, so you can see what the settings will do, and says so.

![At rest, a bar shown](images/resting.png)

![At rest, in the light theme](images/resting-light.png)

Drag up and down on the picture to set Missing, across to set Stand-in.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and the part of the picture it shapes turns purple with it.

![Missing being dragged, and how far under what is usual a moment must fall](images/missing.png)

![The same in the light theme](images/missing-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one: `12` for Missing, say. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

The settings are on three tabs, **Stand in**, **Habit** and **Output**, each with a small chart of where its settings stand. Sidechain is always at the foot of the sheet, which also says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone. With a number selected you can also just start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**. Press it to hear the sound without Understudy: it fades across in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

To put a setting on a knob of your own, right-click its number and choose **Learn a controller**, then move the knob. The setting shows the controller's number beside its name from then on, and your project remembers it. **Forget** in the same menu frees it, and Escape stops it waiting.

Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file you can copy to another machine. A dot beside the name means you have changed something since. It comes with five: **A hit left out**, **Ghost notes too**, **Loose player**, **Take ran out** and **Two-bar part**.

At the top right, the arrows undo and redo your changes (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings so you can hear which is better: B starts as a copy of A. The stacked bars step through three densities, Roomy, Regular and Dense, which trade the size of the numbers for room on the glass. The split disc switches between the dark and the light theme. The sun opens the settings (theme, density, how long a meter holds its peak, motion, fine drag), and the question mark turns help on: the foot of the sheet then also says each setting's range and where it rests. All of these are kept for every plugin of ours in the same host.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Stand in

![The Stand in tab](images/stand.png)

**Missing** is how far under what is usual at its place a moment must fall before something is played in its place, from 6 to 48 dB. A moment just past Missing plays a little of the stand-in; one 3 dB past it plays the whole. At 10 dB, where it rests, a hit left out is stood in for even with a hat still played over it, and a hit played 6 dB softer than usual is left alone. Hold it and the line it draws under the usual level turns purple: where the part falls under that line, it is stood in for.

A stand-in only ever begins where a hit usually begins, and once begun it plays the hit out, until the part is as loud as usual there again or the hit has rung away. So a hit is never started halfway down its tail.

**Stand-in** is how loud what is played in a missing hit's place is, against how it was played the time before, from -24 to +6 dB. At 0 it is the same hit, as loud.

### Habit

![The Habit tab](images/habit.png)

**Round** is how long the part takes to come round again: a quarter note, a half, or **1 bar**, **2 bars** or **4 bars** of the song's own time signature. A bar is counted from where your host says it began. If every other bar is different, at 1 bar the difference is taken for a hit left out, and at 2 bars each bar is held to its own. Changing it, or the song changing its time signature, starts the learning again. A round longer than 16 seconds is not stood in for.

**Memory** is how many times round it looks back over for what is usual, from 1 to 16.

**Slack** is how early or late a hit may land and still be the usual hit, and so not missing, from 0 to 12 ms. Turn it down for a part a machine plays and up for a loose player.

**Learn** is **Learning** or **Held**. Learning, a hit left out twice running is the part changing: it is stood in for twice, and from the third time it is let go, and taken as the part's habit over about Memory times round. Held, nothing more is learned, so a hit left out is stood in for every time, and a part that stops altogether plays on from what was kept.

What it has learned and kept is forgotten when the song is started again or the plugin is reset. Only what was played as usual is kept, so a hit left out twice is stood in for both times by the same hit.

### Output

**Mix** blends the sound as it came in with the sound stood in for. At 0 nothing is stood in for; at 100% a moment stood in for is the hit from the time before and nothing of the moment it replaced.

**Output** sets the level after everything else, from -24 to +12 dB.

**In** and **Out** on the glass show the peak level before and after. If the level going out goes over full scale, the last segment lights and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

**Bypass** passes the sound through unchanged. It is the On button at the top right, and your host's own bypass for the plugin: the two are the same setting.

**Match** holds how loud it goes out to how loud it came in over a few tenths of a second. It is the button with two bars beside On. A hit put back adds to the level, so with Match on the whole is turned down a little while it sounds; where nothing else is playing round the hit left out, Match holds still, as it does whenever what comes in falls away, and the hit goes out as it was. It works on the level before Output and reaches at most 24 dB either way.

### Sidechain

**Sidechain**, at the foot of the sheet, has another track say what is missing. Route that track to Understudy's sidechain input in your host (the second input, named Sidechain), then switch it on. Its habit is learned in place of this track's, and where a hit is left out of it this track's own sound from the time before is played in that moment's place. Send the snare's close mic to it on the room mics, and when the drummer skips a snare the room's snare from the bar before comes back with the close mic's. The other track is never heard. With it on and nothing routed, nothing is stood in for.


Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Understudy in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: all of it in **Stereo**, its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the listening hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Understudy makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself or what stands in: it changes only what the habit is learned from. With the Sidechain switch off and the edges drawn in, it is this track's own snare, say, that decides what is missing, and what is played in its place then is the whole sound of that moment the time before.

![What is followed, in its own sheet](images/follow.png)


### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: the low end of a hit put back and none of its top, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Understudy changes, a moment stood in for, is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Latency

Understudy holds the sound back by about 46 ms, and tells your host, which keeps the track in time. It needs to: a hit can only be known to be missing once its Slack has gone by with nothing played, and what stands in has to be all the way in by the moment the hit would have begun. So it is for mixing, not for playing through live. A mix by band adds its own latency.

## Troubleshooting

**Nothing is stood in for.** The first time round it only listens. After that, a part played whole has nothing missing. A hit left out under other sounds that are still played may not fall far enough under its usual level: turn Missing down. And while the song is stopped it does nothing and learns nothing: it has no place in the bar to go by.

**Hits are put in that were never left out.** Round is probably too short for the part, or the part does not repeat: try twice as long. A loose player may want more Slack and more Missing.

**A hit left out is put back twice and then not.** That is it learning that the part has changed. Set Learn to Held to keep putting it back.

**What is put back sounds doubled.** On a mixed loop, what stands in is the whole moment from the time before; if something else in the loop is played differently there, it is heard as it was the time before. Put Understudy on the one instrument, or give it that instrument on the Sidechain.

**My host gives no tempo.** It then counts bars of its own at 100 beats a minute, which is of little use unless the part is at that speed.

## Sending

Any DAP plugin that listens to a sidechain can listen to Understudy, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Understudy from the list. Picking it there also works on its own: Understudy is then switched on for you.

What you hear from Understudy is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Understudy makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Understudy". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Understudy's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Understudy start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Understudy alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Understudy's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Understudy stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Understudy in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Understudy starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Understudy alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Understudy's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Understudy needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
