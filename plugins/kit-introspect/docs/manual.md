# Kit Introspect

Kit Introspect shows what another DAP plugin, or a whole chain, is doing to the sound: which pitches it makes louder and softer, how it handles level, what it adds, how late it is and what it costs to run. It reads all of that while your music plays, and it can also measure with test sounds that nobody hears. It changes nothing in the sound it passes on. It is free, and it stays free.

![A plugin looked at while a voice plays through it](images/editor.png)

## Getting started

1. Put Kit Introspect on any track. The master is a good place, since it is always there and always running.
2. Press **Look at** at the top and pick a plugin. Every other DAP plugin that is open is in the list, by its name and its track. Nothing has to be put before it or after it.
3. Press play.

That is all. The glass shows what the plugin does, and beside it are the four figures and anything worth knowing.

![Before anything is picked](images/start.png)

Your choice is saved with the project, so it is looking at the same one when you open it again.

### The music and the tests

Everything on the glass comes from one of two places, and the line above the picture says which.

**The music** is what is playing now. It is what the plugin really does to your sound, and it can only tell about the pitches and the levels your sound has in it. Where it cannot be sure it draws dots in place of a line, or nothing.

**Tests** are sounds made to measure with: a glide through every pitch, steady notes, a low and a high note together, steps of level, a loud stretch between two quiet ones, and silence. A silent copy of the plugin, at the settings it has now, is given them. The music goes on as it was and nobody hears a thing. So the tests are there with nothing playing, and they reach every pitch and every level.

### The four figures

**Louder by** is how much louder the music comes out than it went in, in LU over the last three seconds. **Peak out** is the highest the wave has reached between samples as well as on them; it turns orange over full scale, and **Count the peak again** starts it over. **Late** is how late the sound comes out in all, which your host makes up for when the plugin has told it. **Costs** is how much of the time there is for a block of sound the plugin takes.

Under them is what was found: a plugin that is later than it tells the host, harmonics that fold back below the note, a render that will differ from what you hear, left and right that are not treated alike, and so on. An orange dot is something wrong. No dot is something worth knowing.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Point at the picture to read a value where the pointer is.

Beside the name is the preset that is loaded: press it to open the presets, and **Save as new** keeps your own. Kit Introspect comes with four: What an equaliser does, What a compressor does, What a drive adds, and What I just changed.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on. There is no On button, since there is nothing to switch off: the sound goes through to the bit.

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller.

## The pictures

The six choices on the left of the sheet are six ways to look. In a host's list they are **Show**.

### Tone

How much louder each pitch comes out than it went in. The line is solid where it is sure of it. With left and right treated differently there are two lines, the second one dim.

Under it is one of three things, chosen at the right above the picture: **What was added** is the sound that came out which nothing that went in accounts for, so harmonics, hiss and a tail; **Phase** is how far each pitch is turned; **Delay** is how late each pitch is, which only the tests read.

![One setting tried five ways, from tests](images/fan.png)

With Tests on, **One setting, five ways** takes any setting of the plugin and draws what it would do at its lowest, a quarter, half, three quarters and its highest, all at once. The plugin itself is not touched.

### Level

On the left, the level out for the level in. The dots are the music, the newest brightest. The line is from tests. On the straight line from corner to corner nothing is changed; above it is louder, and a line that bends over is a compressor.

![Level, with a voice playing](images/level.png)

On the right is the gain. With The music on, it is the last six seconds. With Tests on, it is the gain before, during and after a second of loud sound, with how far it moved, how fast it went and how fast it came back.

![Level, from tests](images/level-tested.png)

### Distortion

A row for each harmonic from the 2nd to the 7th, drawn over the pitch that made it, with the worst of each at its right in dB under the note. The last row is what folded back: harmonics that ran past the top of what can be recorded and landed where they do not belong. It turns red when it is loud enough to matter and lands where it is heard, under 18 kHz.

![Distortion](images/distortion.png)

That is **Each harmonic**. The list at the right above the picture has four more ways to draw the same bend.

**Each power** tells the bend apart into the powers that make it: squared, cubed and on up to the 7th, drawn over the pitch that comes out. A bend that treats up and down alike has only the odd ones. It is what you would type in to make the same bend yourself.

![Each power of a bend](images/powers.png)

**Two notes together** plays a low note and a high one at once, about 60 Hz and 7 kHz. A plugin that bends the sound has the low one shake the high one, which is what makes a full mix go rough. The dim bar in the middle is the high note, each bar beside it is a pitch it was moved to, and the line at the top says how far under it they all are together. Along the foot is everything that came out.

![What a low note does to a high one](images/pair.png)

**By pitch and level** is how strong what is added is, for each pitch at each level from -60 to 0 dB. Brighter is stronger. Read it across to see which pitches the plugin works hardest, and up to see where it starts to. Pick **All harmonics** or one of them beside it.

![How bent each pitch is at each level](images/map.png)

**All that comes out** has the pitch that goes in along the foot and every pitch that comes out up the side. The bright line from corner to corner is the note itself and each line over it is a harmonic. What folded back runs the other way, down from the top, in red.

![Every pitch that comes out](images/scan.png)

The last two take a few seconds and are only read while they are on the glass. They need tests that nobody hears.

### Wave

The wave as it went in, dashed, and as it came out, solid, lined up to the sample. Below it is the difference between the two. On the right the one is drawn against the other: a straight line is only louder or softer, a bent one is a drive, and one that opens into a loop is a filter.

![Wave](images/wave.png)

With Tests on it is the shape itself: how high the wave comes out for how high it goes in, from a steady note. On the thin line from corner to corner nothing is changed. A line that lies flatter is softer, one that bends over at the ends rounds the peaks, one that stops dead cuts them off, and one that bends at one end only treats up and down differently. The note is chosen at the right above the picture. How far the plugin turns the note is taken out first and said underneath, so that a filter does not open the line into a loop.

![What each height of the wave comes out as](images/shape.png)

### Cost

What the plugin takes now, the worst single block of late, and what the copy takes at each size of block a host might use.

![Cost](images/cost.png)

### Changes

Each setting that was moved while you watched, from what to what, and what that did, by tests before and after. Moves made close together are told together. Leave **Test as it changes** on for this one.

![Changes](images/changes.png)

The list at the right above it has **What the host asked** too. Your host sets a plugin up, starts it, stops it, saves it and sends it sound in blocks, and each does so in an order of its own. Here is what yours has asked of the plugin you look at, the latest first: what it was, how long the plugin took over it, and how long ago. Blocks of sound in a row are one line. When a plugin plays well and goes wrong in an export, or comes back in a project other than you left it, this is where to look, and a capture takes it along.

![What the host asked](images/asked.png)

The first 128 calls and the last 384 are kept. It is there for our own plugins from 29 December 2026 on, and not for those of other makers. Nothing of yours is in it: no names, no sound, no files.

## Looking closer

Drag a box on any picture but Cost and Changes to see that part of it as large as the whole. The mouse wheel goes closer and further about the pointer. Over the numbers at the side it does that up and down only, and over the ones along the foot only across. Shift and the wheel go along. From the keyboard, `+` and `-` go closer and further, the arrows go along and `0` is all of it. **Whole picture** above the glass, or a double-click on it, puts it back. The numbers beside the picture get finer as you go.

![A box drawn to look closer](images/closer.png)

## Reading a sound of your own

You need not play the song to see what a plugin does to a part of it. Drop a sound file on the picture, or press **A sound of mine** beside Tests and choose one. The silent copy of the plugin plays it, and Tone, Level, Wave and the four figures are read from that in place of what is playing. Nobody hears it, and the song can be stopped or going.

![A verse, read from its file](images/mine.png)

Any file your computer's browser can read will do: WAV, FLAC, MP3, M4A, OGG. Of a long one the loudest ten seconds are taken, and the line above the picture says from where. The same button goes back to **What is playing**, takes **Another file** or has you **Let it go**. The file is read on your computer, goes nowhere, and is not saved with the project or in a capture. It needs a copy that nobody hears, so the button is not there for a chain that can only be tested out loud.

## Hearing what it changes

**Hear what it changes** plays only what the plugin does, where it stands in your track: what goes out less what came in. One that takes out a hum plays the hum. While it is on, **Level matched** is beside it, and is on to begin with: what came in is first made as loud as what goes out, so that a change of level alone leaves silence and you hear the rest of what the plugin does. Turn it off to hear the level too: a plugin that turns the sound up by 6 dB then plays the sound itself. Press Hear what it changes again for the whole sound. It is also whole again when you look at another plugin or close this window, and a render never has it. All of a Kit Chain can be heard this way, and any one plugin in it. Of a chain that starts at a Kit Send only one plugin at a time can.

## Holding lines to compare

**Hold these lines** keeps the lines as they are now, dashed, while everything else goes on. Change a setting, or look at another plugin altogether, and the two are on the glass together. **Let them go** takes them away. What is held is saved with the project.

![What it did before, dashed, and what it does now](images/held.png)

## Looking at a chain

To look at several plugins as one, put them in Kit Chain and pick that, or put Kit Send ahead of the first of them, press **Chain** and say what comes after it, in order. Then pick that Kit Send in Kit Introspect.

The chain is drawn across the top, in order, with how much each of ours changes the level and what it costs. **All of it** shows the chain from one end to the other. Press any one of ours to look at that one alone, and All of it to come back. In a Kit Chain you can press any plugin at all, whoever made it: Kit Chain holds it, so its curve, its settings, what moving one did and what it costs are read as they are for one of ours, and its tests are silent. One you told Kit Chain never to run a copy of is not tested, and is read from the music alone.

![A chain with another maker's plugin in it](images/chain.png)

![One plugin of that chain](images/step.png)

In a Kit Chain the tests are silent. Of a chain that starts at a Kit Send they are too if every plugin in it is ours: copies of them are run one after another. If any is not, nobody but your host can run a copy of it, so the music is all there is until you press **Test out loud**. Kit Send then plays the tests in place of the track, for up to twenty seconds. **They can be heard, so turn your speakers down first.** They are never more than 8 dB over Test level or over full scale, and they never play in a render. The transport has to be running, or the host has to keep the track running without it.

## Capturing

**Capture** writes down everything there is to see at that moment, as a folder of plain files: all the readings and findings, the last ten seconds that went in and came out, what each DAP plugin and each plugin in a Kit Chain would have saved with your project, and the pictures and settings you gave Kit Send for the ones that are not ours. Type a word on it first if there is something to say. **Show it** opens the folder, which is under `%APPDATA%\doesdev\Captures`.

`summary.md` in it is for reading. `capture.json` is for a program. A capture stays on your computer: nothing is ever sent anywhere. It has your music in it, so mind who you give it to.

## The settings

**Show** is which of the six pictures is on the glass.

**Read from** is The music or Tests. Distortion and Cost are always from tests.

**Two halves** is how the music is parted to be read: Left and right, or Middle and sides.

**Look back**, from 0.3 to 20 s, is how much of the music is averaged. Longer is steadier, shorter follows sooner.

**Test level**, from -60 to 0 dB, is how loud the tests are. A compressor or a drive does different things at different levels, so set it near the level of your sound.

**Test as it changes** runs the tests again by itself when a setting of what is looked at has moved. With it off there is a **Test** button above the picture.

## What to know

**It costs what you look at nothing you would notice.** A plugin does nothing extra until it is looked at, and stops four seconds after the last one looking has gone. With this editor closed, nothing is read.

**A copy starts from silence and has no sidechain.** A plugin that is worked by another track, or that learns from what it has heard, does not do that in a test. The music shows it as it is.

**A plugin has to be new enough.** One from before 25 December 2026 is in the list but does not answer. Update it from its release page.

**Both have to be open and at the same sample rate.** They can be in different programs on one computer, but not one run as administrator and one not.

## Troubleshooting

**The list is empty.** No other DAP plugin is open. If one was only just added, give it a second.

**No sound is running through it.** Press play. Some hosts rest a track that has nothing on it.

**The line is dots.** The music has too little at those pitches to be sure. Look back further, or turn Tests on.

**The chain has no end.** The plugin Kit Send says the chain ends at is not open. Press **Chain** in Kit Send and choose where it ends.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kit Introspect, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kit Introspect from the list. Picking it there also works on its own: Kit Introspect is then switched on for you.

What you hear is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is how much of the sound is sent, from 0 to 100%. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kit Introspect". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit Introspect start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit Introspect alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit Introspect's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit Introspect stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kit Introspect in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit Introspect starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit Introspect alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit Introspect's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit Introspect needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
