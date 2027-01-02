# Force of Habit

Force of Habit is a compressor with no threshold. It learns how loud your part usually is at each place in the bar, and holds every moment to its own place. A hit louder than that beat usually is comes back to its usual level, one softer is lifted to it, and one that is as it always is passes untouched, however loud it is. The accents and the ghost notes of a groove stay as far apart as you played them; only the hits that stray are moved.

![The editor, on an uneven beat with a fill in it](images/editor.png)

## Getting started

Put Force of Habit on a part that comes round: drums, a bass line, a strummed or picked guitar, a loop. Play the song. The first time round it only listens. From the second on, what strays is brought back. Then:

- set **Round** to how long the part takes to come round: a bar for most beats, two or four for a pattern that answers itself;
- turn **Tame** up for hits that jump out and **Lift** up for those that drop away;
- turn either under 0 to make more of every slip instead;
- press **Keep** once it has heard enough, and what it has learned is saved with the project.

A part that never repeats has no habit to be held to. This is the wrong tool for a solo.

### The picture

The glass is one time round the part, from left to right, with a line a beat. The small caps are what is **usual**: how loud each place has been over the last few times round. Under them stands a column for each place, as tall as it came **out** this time. The upright line is where the song is now; the columns to its right are dimmer, since they are still the time before.

Where a column would have stood over its cap, what was taken off is drawn above it in dashes. Where it would have fallen short, what was put on stands on top of it, parted by a thin gap. A column over its cap with no dashes is a hit where there usually is none, left alone.

Along the top it says how many times it has heard the place it is at, up to Memory, and by how much it is moving the sound now.

![A bass line, held to its accents](images/bass.png)

![The same line in the light theme](images/bass-light.png)

The first time round there are no caps to reach for yet, only what is being heard.

![The first time round](images/first.png)

Until something has been played, the glass shows a bar of its own, so you can see what the settings will do, and says so.

![At rest, a bar shown](images/resting.png)

![At rest, in the light theme](images/resting-light.png)

Drag up and down on the picture to set Tame, across to set Lift.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and the part of the picture it shapes turns purple with it.

![Tame being dragged, and what it takes off](images/held.png)

![The same in the light theme](images/held-light.png)

![Memory being dragged, and the caps it shapes](images/memory.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one: `-50` for Tame, say. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

The settings are on three tabs, **Level**, **Habit** and **Output**, each with a small chart of where its settings stand. Keep and Sidechain are always at the foot of the sheet, which also says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone. With a number selected you can also just start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**. Press it to hear the sound without Force of Habit: it fades across in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

To put a setting on a knob of your own, right-click its number and choose **Learn a controller**, then move the knob. The setting shows the controller's number beside its name from then on, and your project remembers it. **Forget** in the same menu frees it, and Escape stops it waiting.

Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file you can copy to another machine. A dot beside the name means you have changed something since.

At the top right, the arrows undo and redo your changes (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings so you can hear which is better: B starts as a copy of A. The stacked bars step through three densities, Roomy, Regular and Dense, which trade the size of the numbers for room on the glass. The split disc switches between the dark and the light theme. The sun opens the settings (theme, density, how long a meter holds its peak, motion, fine drag), and the question mark turns help on: the foot of the sheet then also says each setting's range and where it rests. All of these are kept for every plugin of ours in the same host.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Level

**Tame** is how much of what is over the usual level is taken off, from -100 to 100%. At 100% a hit 5 dB louder than that beat usually is comes out as loud as it usually is. At 0 nothing is done about it. Under 0 it is pushed up instead: at -100% the 5 dB become 10.

**Lift** is the same for what is under the usual level: at 100% a soft hit is brought up to it, and under 0 it is pushed further down.

**Range** is the most anything is turned up or down, from 0 to 24 dB.

**New hits** is how much of Tame a hit gets where there usually is none, from 0 to 100%. At 0 a fill, a crash or one more snare is left as you played it. A hit counts as new where none usually starts, or where it is more than about 8 to 13 dB from the one that usually does. The other way round, a rest where there usually is a hit is never lifted, so no noise is drawn up into it.

### Habit

![The Habit tab](images/habit.png)

**Round** is how long the part takes to come round again: a quarter note, a half, or **1 bar**, **2 bars** or **4 bars** of the song's own time signature. A bar is counted from where your host says it began. If every other bar is different, at 1 bar the two are drawn towards each other, and at 2 bars each is held to its own. Changing it, or the song changing its time signature, starts the learning again; with Keep on, what is kept waits until its own Round comes back.

![Two bars to a round](images/two-bars.png)

**Memory** is how many times round it looks back over for what is usual, from 1 to 16. A short memory lets the part drift and follows it; a long one holds it to what it has been all along.

One stray hit teaches it nothing. A place that is well off its usual level, by more than 3 dB, is learned from only once it has been so twice running, the same way. So the first two times round of a louder chorus are held back, and after that it is let go over about Memory times round. If you want a change of section at once, automate Tame or Mix.

**Slack** is how early or late a hit may land and still be held to its usual place, from 0 to 12 ms. Turn it down for a part a machine plays and up for a loose player.

Under the picture is a mark for each hit, where it usually lands, and a line from it as long as the last one was early, to the left, or late, to the right. From 3 ms on it is said in words at the top as well: "8 ms late". Nothing is moved in time by it. It is there to tell you which hit to look at.

**Ease** is how gently the level moves, from 1 to 200 ms. Short, each hit is held from its first moment to its last. Past some 20 ms it no longer reaches a hit in time and rides the part instead, as a hand on a fader would.

**Keep**, at the foot of the sheet, stops the learning: what is usual stays as it is, whatever is played. What it has learned is then saved with the project, and is there from the first bar when you open it again. Places it has not heard yet are still learned, once. Switch it on before you render, if the first bars matter: without it a render starts by listening, as the song does.

### Output

![The Output tab](images/output.png)

**Mix** blends the sound as it came in with the sound moved. Half a Mix is about half the change.

**Output** sets the level after everything else, from -24 to +12 dB.

**In** and **Out** on the glass show the peak level before and after. If the level going out goes over full scale, the last segment lights and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

**Bypass** passes the sound through unchanged. It is the On button at the top right, and your host's own bypass for the plugin: the two are the same setting.

**Match** holds how loud it goes out to how loud it came in over a few tenths of a second. It is the button with two bars beside On. Leave it off while you set this plugin up: it would give back, slowly, some of what Tame and Lift do to a long stretch. It works on the level before Output and reaches at most 24 dB either way.

### Sidechain

**Sidechain**, at the foot of the sheet, has another track be what is listened to. Route that track to Force of Habit's sidechain input in your host (the second input, named Sidechain), then switch it on. Its habit is learned in place of this track's, and where it strays this track is moved, by as much. Send a close snare microphone to it on the overheads, and the overheads are evened out by the snare alone. The other track is never heard. With it on and nothing routed, nothing is moved.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Force of Habit in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: all of it in **Stereo**, its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the listening hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Force of Habit makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself: it changes only what the level is read from. With the Sidechain switch off and the edges drawn in, it is this track's own kick, say, that the whole of it is held by.

![What is followed, in its own sheet](images/follow.png)

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect on the drums' body and none on the cymbals, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Force of Habit changes, the difference between the sound and the sound moved, is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Latency

Force of Habit is 32 ms late, always: it has to know a hit is coming, however early in its Slack, to hold it from its first moment. Your host is told and keeps the track in time. It is too late to play through live; switch it off while you record. A mix by band adds its own latency to that.

## Troubleshooting

**Nothing happens.** The first time round it only listens. After that, a part that is played alike each time has nothing to move. And while the song is stopped it does nothing and learns nothing: it has no place in the bar to go by.

**It moves everything, all the time.** Round is probably too short for the part: try twice as long.

**A fill is held down.** Turn New hits to 0. If some of it still is, it lands on beats that usually have hits nearly as loud.

**A whole new section is held back.** It takes two times round to believe a change and about Memory more to let it go. Turn Memory down, or automate Tame.

**Every render starts differently from what I hear.** When you play, it may have been learning for minutes; a render starts afresh. Switch Keep on.

**A kick and a hat on the same beat are moved together.** One gain moves the whole sound. Use it on the tracks before they are mixed, or draw in the edges on the Sidechain sheet and set the Mix by band.

**My host gives no tempo.** It then counts bars of its own at 100 beats a minute, which is of little use unless the part is at that speed.

## Sending

Any DAP plugin that listens to a sidechain can listen to Force of Habit, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Force of Habit from the list. Picking it there also works on its own: Force of Habit is then switched on for you.

What you hear from Force of Habit is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Force of Habit makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Force of Habit". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Force of Habit's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Force of Habit start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Force of Habit alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Force of Habit's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Force of Habit stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself. Loading one brings back the settings and not what was learned of that song.

There is one for each Force of Habit in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Force of Habit starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Force of Habit alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Force of Habit's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Force of Habit needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
