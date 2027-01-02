# Kit Sides

Kit Sides is the middle and the sides of a stereo sound, to listen to and to weigh. The middle is what the left and the right share: a vocal, a kick, a bass. The sides are what differs between them: the width of a room, a doubled guitar, a reverb's spread. Kit Sides lets you hear either alone, turn either down, and keep the bass out of the sides.

It is the last step of every Daily Audio Plugin that works on the middle and the sides apart (Undertow, Ironside, Cone Rider), with nothing in front of it. It is free, and it stays free.

![The editor at its defaults](images/editor.png)

## Getting started

Put Kit Sides on a stereo track or a mix. At its defaults it changes nothing. Press **Mid** or **Side** on the left to hear one half alone: that is the quickest way to find out what is really in the middle of a mix and what is only at its edges.

Then use **Balance** to make the sound narrower (toward the middle) or wider (toward the sides), and **Sides from** to keep the bass in the middle.

### The picture

The dark glass shows what the sound is made of.

At the top are two bars, **Middle** and **Sides**, each with how loud that half is. A bar is soft as far as that half came in and solid as far as it is going out, after Listen, Balance, Sides from and Output. At rest the two are the same, so the bars are solid. Turn Balance toward the middle and the sides' bar goes soft past where it now stops, with how loud the sides now go out written at its right. Raise Sides from and a bass on the sides goes the same way, until it is gone. Output moves both solid bars. Turned up, a solid bar runs past where its half came in, and a notch in it marks that place. A half you are not listening to, or one with nothing left of it, says **not heard**.

![Listening to the middle alone](images/mid.png)

Under the bars are the last four seconds, up to now at the right: the middle in columns going up, the sides in columns going down, soft and solid as the bars are. A sound that is all in the middle has nothing below the line. A wide one has as much below as above.

Drag the picture across for Balance.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it: both bars for Balance and Output, the sides' alone for Sides from.

![Balance being dragged toward the middle: the sides' bar goes soft](images/held.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass (**Bypass** in a host's list). Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Kit Sides\Presets`. Kit Sides comes with four: Bass in the middle, A little narrower, A little wider and Mono.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Listen

**Listen** is which half is heard: **Both**, **Mid** or **Side**. Mid plays what the two sides share, out of both speakers. Side plays what differs, the same out of each speaker but turned over in one, which is what a side is. It is for listening and finding out; put it back to Both before you bounce.

Under the pills is a line, **Alike**, that shows how alike the left and the right are at this moment: at the right end they are the same, a sound in the middle; in the centre they have nothing to do with each other; at the left end they are opposite, and would cancel if the mix were played in mono. The line under it, **Leans**, says which side is louder and by how much, over the last third of a second: L 2.0 is the left by 2 dB. Its ends are 12 dB, and the number goes on past them.

### Balance

**Balance**, from -100 to 100%, weighs the two halves. Toward -100% the sides are turned down, until at -100% only the middle is left: mono. Toward 100% the middle is turned down, until only the sides are left. It only ever turns one half down. Neither is turned up, so a wider sound from Balance is also a quieter one; make that up with Output. The first half of the travel is gentle.

### Sides from

**Sides from**, from 0 to 20 kHz, takes the sides away below that pitch, so the bass is in the middle alone. A cutting lathe wants that, a club's system wants it, and a mix often sounds firmer for it. At 0 it is **Off**.

The sides fall away gently, 12 dB for every octave below. **Sides slope**, beside it in the Stereo sheet, has them fall faster: at 24 dB an octave, an octave below, less than a third of what the gentlest slope leaves is left, at 48 next to nothing is, and just above the pitch less is taken. Take the gentle one to tidy a mix, and a steep one when the bass has to be out of the sides and the low middle has to stay. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number.

It is done so that the picture does not turn: taking the bass off the sides with an ordinary filter would shift them against the middle and blur where things sit. Here the middle is shifted to match, and loses none of its level.

![Sides from being dragged up: the bass on the sides came in and does not go out](images/wide.png)

### The Stereo sheet

The round button beside Alike opens the **Stereo** sheet, as every Daily Audio Plugin with a Listen has it. It draws the sound as a cloud of dots: upright for a sound in the middle, spread sideways for a wide one. A sample that clipped is drawn in red. Beside it are Alike and Leans as numbers, the levels of the middle and the sides, and Sides from. **Mono** there is Balance at -100%.

![The Stereo sheet](images/stereo.png)

### Output

**Output**, from -24 to +24 dB, is the level after everything else.

At the far right of the top row is **On**, the plugin's bypass (**Bypass** in a host's list).

The two meters on the left are the level coming **In** and the level going **Out**.

Kit Sides adds no latency and has no Mix: it changes nothing but the level of each half, so there is nothing to blend.

## Troubleshooting

**Nothing changes.** At its defaults nothing should. If Balance does nothing, the sound is mono: watch the Sides bar, which will be empty.

**The sound has gone thin and odd.** Listen is on Side. Put it back to Both.

**It got quieter when I made it wider.** Balance only turns one half down. Make it up with Output.

**The bass moved.** Sides from is up, which is what it is for. Turn it down to Off to leave the bass where it was.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kit Sides, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kit Sides from the list. Picking it there also works on its own: Kit Sides is then switched on for you.

What you hear from Kit Sides is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Kit Sides makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kit Sides". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Kit Sides's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit Sides start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit Sides alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit Sides's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit Sides stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kit Sides in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit Sides starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit Sides alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit Sides's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit Sides needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
