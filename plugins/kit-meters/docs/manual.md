# Kit Meters

Kit Meters tells you how loud a sound is, the way broadcasters and streaming services measure it. It listens and changes nothing: what goes in comes out, to the bit.

A peak meter says how high the samples reach, which is not how loud a thing sounds. Loudness is measured in LUFS: the sound is weighted the way an ear weights it, less for deep bass and a little more for the top, and averaged. It is the number a streaming service turns your track down by, and the number a broadcaster will send a programme back for.

It is free, and it stays free.

![The editor at its defaults](images/editor.png)

## Getting started

Put Kit Meters last on your mix bus, after everything else. Set **Target** to where you are aiming: -14 LUFS for most streaming, -23 for broadcast in Europe, -24 in America. Play the whole track from the start. When it ends, **Integrated** is the track's loudness, and the words beside it say how far over or under the target that is.

The count begins each time you press play, and stopping keeps what was read. To count from a place in the middle, flip **Restart** as it goes by.

### The picture

The dark glass is the meter. Three bars, each with its figure in LUFS:

- **Momentary** is the last 400 thousandths of a second: how loud it is right now.
- **Short term** is the last three seconds: how loud this passage is.
- **Integrated** is everything since the count began, with the quiet stretches left out so that a pause, or silence before the first note, does not pull the figure down. This is the one a target is met by, and it is drawn brightest.

Momentary and Short term each have a white mark at the **highest** they have been since the count began, with its figure beside the name. A highest is only of a whole stretch, so the first comes after 400 thousandths of a second and the second after three seconds.

The dashed line down all three is the Target. Beside Integrated the words say **on target** within half a unit, or how far **over** or **under**.

![Aiming for -18, and a little under](images/held.png)

Under the bars, **Range** is how far the loudness moved between the quiet passages and the loud ones, in loudness units (LU): a few for a dense pop mix, ten or more for something with real quiet in it. **True peak** is the highest the wave has reached, including between the samples, where a converter will follow it even though no sample is there. Over -1 dB it says **too high**: that much room is what streaming services ask for, because their encoders overshoot. **PLR**, between the two, is the peak to loudness ratio: how far the true peak stands over Integrated, in LU. A loud, limited master may read 8 or less, and an open, dynamic one 14 or more.

![Too loud and too high](images/hot.png)

Between the bars and those figures is **the whole song so far**, from where the count began at the left to now at the right, however long it is. Its height is Short term, with the loudest moments as a darker edge over it. The dashed line across it is the Target, and what is over the Target is the brightest, so the passages that push a song over are plain to see. At its right, **How often** says how much of the song was at each loudness: a tall narrow heap is a song that stays put, and a long one a song that moves.

Point at the song to read when that was and how loud.

![Reading a place in the song](images/at.png)

The song is kept with the editor shut, and stays after you stop. So you can render a song, open Kit Meters and look at how all of it went. Silence with the song stopped is left out.

Before any sound has come in, each says **Nothing yet**, and there is no highest.

![Before any sound](images/empty.png)

On the left, **Peak** is the ordinary sample peak of what is coming in. If a sample goes over full scale the last segment under it lights, and how many have is counted in red beside the name. Both stay until you click there. That count is not part of the loudness count, so pressing play does not start it again.

### Setting things

Drag the Target number, or the line under it, left and right, or drag the picture across. Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click the line to put it back to its default. Double-click the number to type one. Typing `x2`, `/2`, `++3` or `--3` works from what is there. Right-click it for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it.

Beside the name is the preset that is loaded. Press it to open the presets, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Kit Meters\Presets`. Kit Meters comes with four targets: Streaming, Broadcast in Europe, Broadcast in America and Podcast.

At the top right, the arrows undo and redo, and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

## The settings

**Target**, from -36 to -6 LUFS in whole units, is the loudness you are aiming for. It changes nothing but where the line is drawn and what Integrated is told against. It opens at -14.

**Restart** counts again from now: Integrated, Range, True peak, PLR, both highest and the picture of the song. It is a switch, and it is the flip that counts: on to off restarts just as off to on does. Starting to play counts again too, and stopping keeps what was read. A host can automate Restart, so a point at the start of a chorus counts the song from there.

Kit Meters has no bypass, no Mix and no levels of its own: it changes nothing, so there is nothing to switch off, blend or trim. It adds no latency.

## How it measures

To ITU-R BS.1770 and EBU R 128, the standards the figures are named in, for a left and a right. Integrated uses both of the standard's gates. Range is to EBU Tech 3342. True peak fills the wave in at four points to a sample. It is tested against the EBU's own test signals: a tone at -23 reads -23.0, quiet either side of a programme does not move its figure, and a wave whose top falls between samples is found. A tone as long as the window is the highest wherever it starts, for Momentary and for Short term. Every one of the EBU's cases that can be made is tried; the four that are recorded programmes are not. Kit Meters measures stereo only. The picture of the song has 256 to 512 stretches: each is a tenth of a second at first and twice as long every time the song doubles, and keeps the highest there was in it.

## Troubleshooting

**Integrated does not match another meter.** Check that both began at the same moment: stop, and play from the same place with the other meter restarted. Two meters started a few seconds apart on a track with a quiet intro will differ.

**Integrated barely moves.** That is what it is for: it is the average of everything so far. Watch Short term for the passage and Momentary for the moment.

**The count does not start again when I play.** The host does not tell plugins when it plays. Flip Restart instead.

**It says Nothing yet while sound plays.** Nothing is reaching it: check it is on the track you are listening to. Sound under -70 LUFS counts as nothing.

**True peak is higher than my peak meter.** It should be, by up to a few dB: it finds what is between the samples.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kit Meters, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kit Meters from the list. Picking it there also works on its own: Kit Meters is then switched on for you.

What you hear from Kit Meters is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Kit Meters makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kit Meters". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Kit Meters's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit Meters start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit Meters alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit Meters's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit Meters stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kit Meters in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit Meters starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit Meters alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit Meters's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit Meters needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
