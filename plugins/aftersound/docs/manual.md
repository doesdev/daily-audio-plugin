# Aftersound

Aftersound is an instrument in which every note is two strings, one heard in the left channel and one in the right, joined at a shared bridge as the strings of a piano's note are. Struck together, the two strings move as one, and the bridge takes that motion away quickly: that is the bright, short prompt sound, and since the two channels are the same it sits in the middle. Tuned a hair apart, the strings drift out of step, and the part of their motion where they swing against each other hardly moves the bridge at all, so it rings on for a long time: that is the aftersound, and since the two channels are then opposite it is heard in the sides.

So each note starts narrow and blooms wide as it dies. This is the same law that gives a piano note its two decays; Aftersound lets you hear the two strings themselves, one in each ear, so the two decays become two places.

![The editor at its defaults, after three notes](images/editor.png)

## Getting started

Put Aftersound on an instrument track and play. Slow notes and held chords show it best: listen to how each note settles out of the middle into the space around it. Then:

- Turn **Mistune** up to make the sides take over sooner and, past a point, beat against the middle; down for a note that stays in the middle longer.
- Turn **Prompt** down for a sharper, shorter attack in the middle; up for a fuller one.
- Set **Aftersound** for how long the wide tail rings.

Aftersound needs to be heard in stereo. In mono you hear only the middle: the prompt sound and a little of the tail.

### The picture

The dark glass shows a note's two decays as the settings make them, for a note at A below middle C, struck at the left edge. Up is louder, in decibels, down to 60 dB below the strike.

- The **line** is the middle. It falls fast at first, while the bridge takes what the two strings do together.
- The **columns** are the sides. They rise out of nothing as the strings drift apart, then ring on, falling slowly.
- The **dashed line** and the dot mark where the sides first become louder than the middle, with the time written above it.

With a large Mistune the two strings beat: the line and the columns swap places again and again, and both die sooner.

![Mistune at 2.5 Hz: the strings beat](images/beating.png)

The curves are worked out by the same law the strings follow, at the note's fundamental. The upper partials of a real note are tuned apart by as many times the Mistune as their number, so they spread into the sides sooner than the picture shows: the shimmer of the strike is wide before the body of the note is.

Along the foot of the glass, the last four seconds of what you played: each column above the line is the middle's level at that moment, each below it the sides'. Each strike is a tall column up, and the sides' columns below show the aftersound gathering.

**Mid** and **Side**, at the left of the glass, are the peak levels of the middle and the sides: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it.

The glass is also a control: drag it across for more or less Mistune, and up or down for a longer or shorter Prompt. Double-click it to put both back.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and the curve it shapes on the glass turns purple with it: the line for Prompt, the columns for Aftersound, Mistune and Strike.

![Mistune being dragged](images/held.png)

![Prompt being dragged, in the light theme](images/held-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. **Strike**, **Balance** and **Output** rest in the middle of their ranges, so their lines fill from their defaults, not from the left.

The foot of the sheet says what the control under the pointer does.

![The controls, with the pointer over Aftersound](images/controls.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone. With a number selected you can also just start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**. Press it to silence Aftersound: it fades out in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

### Comparing and undoing

Undo and redo are the arrows in the top row (or Ctrl+Z and Ctrl+Shift+Z). **A** and **B** hold two settings of the whole plugin: make a change, press the other letter to hear where you were, and press back. Both are saved with your project, and so are the steps back.

### Presets

The menu at the top left of the glass holds Aftersound's own presets and your own. Pointing at one plays it until you move away; clicking it loads it, as one step you can undo.

- **Grand unison**: the defaults, a piano's pair of strings.
- **Wide and slow**: a short prompt and a long aftersound, for pads of struck notes that open out slowly.
- **Beating pair**: strings far apart, so the note beats between the middle and the sides as it dies.
- **Felt, off centre**: a soft hammer that hits one string harder, so the sides are there from the first moment.

### Size, density and theme

The editor fills its window at any size and shape. The density button in the top row trades the size of the numbers for room on the glass: Regular, where Aftersound starts, Dense and Roomy.

![Dense: smaller numbers, more glass](images/dense.png)

![Roomy, in the light theme](images/roomy.png)

The theme button switches the sheet between light and dark; the glass is dark in both.

![The light theme](images/light.png)

## The settings

### Strings

**Prompt** is how long the middle takes to die away, from 0.05 to 4 seconds (to 60 dB down). It is how hard the bridge pulls on what the two strings do together. Short is a bright, quick strike; long lets the middle and sides trade for longer. When Prompt is as long as Aftersound or longer, the bridge does not pull at all.

**Aftersound** is how long the sides ring, from 0.5 to 30 seconds (to 60 dB down). It is how long the strings themselves ring when the bridge does not take from them.

**Mistune** is how far apart the two strings are tuned, from 0 to 4 Hz: one is half of it below the note and the other half of it above. At 0 the strings are the same string and never leave the middle. A little lets the sides take over and ring; a lot makes the two beat. The sweetest aftersound is usually between 0.3 and 1 Hz.

![Tuned alike: the sides never take over](images/tuned-alike.png)

**Release** is how fast the damper stops a note once its key is let go, from 0.05 to 3 seconds. A sustain pedal (controller 64) holds notes as a piano's does, where the host passes it on.

### Hammer

**Strike** is which string the hammer hits harder, from -100% (only the left) to 100% (only the right), resting at 0, even. Off centre, the strings start out of step, so the sides are there from the first moment and the note is wide from its start.

![Struck off centre with a soft hammer](images/off-centre.png)

**Brightness** is how hard the hammer is and how long the upper partials ring, from 0 to 100%. At 0 a partial at 2 kHz dies in about a tenth of a second, a felt thud; at 100% it rings for six seconds, or as long as Aftersound if that is shorter. Playing harder is brighter too.

### Mid and side

**Listen** is the three buttons on the glass above the meters. **Both**, **Mid** and **Side** choose what you hear: everything, the middle alone (the prompt sound and what of the tail lands there), or the sides alone (the aftersound).

**Balance** weighs the two halves, from -100 to 100%. Below 0% the sides are turned down, above it the middle; neither is ever turned up. Toward the sides is a quick way to bring the aftersound forward.

![Listening to the sides alone, with the balance toward them](images/sides.png)

### Stereo

Under the Listen buttons a line shows how alike the left and the right are, from -1 at its left end to +1 at its right, with the number beside it, measured over the last third of a second. At +1 both sides carry the same sound. Near 0 they have little in common, which is a wide sound. Below 0 the two sides are working against each other: the dot and the number turn red, and what you hear will thin out or vanish on a single speaker. The line shows nothing while nothing plays, and it is only read. Under it **Leans** says which side is louder and by how much, over the same third of a second: L 2.0 is the left by 2 dB. The ends of its line are 12 dB, and the number goes on past them.

The round button before the line opens the Stereo sheet. Its picture draws left against right, turned so that a sound in the middle stands upright and a sound on the sides alone lies flat. It is drawn to fill the square however quiet the sound is, so it shows a shape and not a level. It remembers the last second: what is playing now is bright, and behind it, fainter the older, is where the sound has just been. A faint line is round all it has done since you opened the sheet. A sample that clipped is drawn in red. Beside it are **Alike** and **Leans**, the same numbers as on the glass, and the peak levels of the **Middle** and the **Sides**. **Mono** plays the middle alone, which is exactly what one speaker would play. It is the Mid button on the glass by another name, and like it is saved with the project.

The small button beside Done gives the sheet the whole window, and with the room it shows more. Under the picture, **Dots** and **Fan** choose how it is drawn: every sample a dot, which shows the shape of the sound, or a ray for each direction, as long as the sound reaches that way, which is quicker to read. **Alike, the last ten seconds** draws the number against time, newest at the right, and fills in red wherever it went under 0, so a moment out of phase is still there to see after it has passed. **Leans** beside it is which side was the louder over the same ten seconds, the left over the middle and the right under it. **On the sides, by pitch** shows how much of the sound is on the sides from 20 Hz to 20 kHz: nothing at the bottom, all of it at the top. The line on it is **Sides from**. Press or drag anywhere along the strip to put it there, under the bass you can see on the sides. While it is at work, a dashed line shows how much was there before it, so what lies between the two lines is what it takes. Under the strip, in five bands from low to high, is how alike the two sides are, red under nought, and which of them is the louder and by how many dB. The fainter pair under those is the furthest that band went in the last ten seconds. Drag a line between two bands to move where they part, and double-click it to put them back.

![The Stereo sheet given the whole window, with a moment out of phase still in its trace](images/stereo-wide.png)

**Sides from** keeps bass in the middle. Below the frequency you set, anywhere up to 20 kHz, the sides are taken away and the middle is left at its full level, so a low end that has wandered to one side comes back to the centre, where a club system or a cutting lathe needs it. At its lowest it reads Off and does nothing at all. Four more things are beside it in the Stereo sheet. **Sides slope** is how fast the sides fall away: 12 dB an octave, 24, or 48, and the steeper it is the less bass is left on them below that pitch and the less is taken from what is just above it. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number. It works on what comes out, after everything else. With it on, Mix at 0% no longer gives back the dry sound sample for sample: the middle is turned in phase to stay in step with the filtered sides, which is not heard on its own.

![The Stereo sheet, with the guard at 120 Hz](images/stereo.png)

### Output

**Output** sets the level after everything else, from -24 to +12 dB.

**Bypass** silences Aftersound. It is the On button at the right of the top row, and the one your host's bypass works.

Aftersound has no **Mix** and no **Match**: an instrument has no sound coming in to blend with or to match its level to.

## Troubleshooting

**It sounds like an ordinary plucked string.** Check that you are listening in stereo, and that Mistune is above 0 and Prompt is shorter than Aftersound. Try listening to the sides alone.

**The tail is quiet.** That is how coupled strings behave: the aftersound is usually 15 to 25 dB under the strike, as on a piano. Move Balance toward the sides to bring it up.

**Notes beat or wobble.** Mistune is high. Bring it under 1 Hz for a smooth aftersound.

**High notes are short.** A high string loses its energy faster, as a piano's does; raise Brightness and Aftersound.

**The sustain pedal does nothing.** Some hosts do not pass controllers to a VST3 plugin yet. The CLAP version hears it.

## Sending

Any DAP plugin that listens to a sidechain can listen to Aftersound, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Aftersound from the list. Picking it there also works on its own: Aftersound is then switched on for you.

What you hear from Aftersound is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% all that Aftersound plays, and less of it as it comes down. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Aftersound". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Aftersound's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Aftersound start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Aftersound alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Aftersound's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Aftersound stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Aftersound in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Aftersound starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Aftersound alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Aftersound's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Aftersound needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
