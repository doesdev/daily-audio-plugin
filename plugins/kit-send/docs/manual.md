# Kit Send

Kit Send lets another DAP plugin listen to this track. Put it on a kick, and the plugin on the bass can be worked by that kick, with nothing routed in your host. The track itself goes on exactly as it came. It is free, and it stays free.

Every DAP plugin can send its sound this way, so where one is on the track already you do not need this: press the button at its top with a dot and two waves. Kit Send is for a track with none of them on it.

![The editor, with three plugins taking the kick](images/editor.png)

## Getting started

1. Put Kit Send on the track you want listened to. It is sending from then on.
2. Open the plugin that is to listen, one with a Sidechain switch, and press the round button in that switch for its Sidechain sheet.
3. Choose **Sent** there, and pick this one from the list.

Its name then shows on Kit Send's glass, with a line to it.

### The picture

The bars are the track by pitch, from 20 Hz to 20 kHz. What is sent is solid and what is not is dim. On the right is each plugin that takes it, by its own track and name. The lines to them are bright while there is sound in them. With nobody taking it, the glass says so, and it says so too if it is off or bypassed.

![Only the lows sent](images/lows.png)

![The same in the light theme](images/lows-light.png)

![With nobody taking it yet](images/nobody.png)

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

![Send level being dragged](images/held.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it.

At the far right of the top row is **On**, the plugin's bypass (**Bypass** in a host's list). Bypassed, it sends nothing. Beside the name is the preset that is loaded: press it to open the presets, and **Save as new** keeps your own. Kit Send comes with five: All of it, Only the lows, Without the lows, The middle, where a voice is, and Only the top.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

**Name** is what the other plugins list it as. Left empty it goes by its track and its plugin, as in "Kick, Kit Send", and by a number where two would read alike. It is saved with the project.

**Send level**, from -24 to +24 dB, is how loud it is sent. The track is not changed.

**Send mix** is how much of the track is sent, from 0 to 100%. It can be set for each part of the spectrum: double-click the strip to cut it in two where you clicked, up to six bands, and drag each up or down. Drag a border to move it, and double-click it to take it away. **One band** puts it back to one. So the lows of a whole drum bus can be what a bass ducks under, without its cymbals.

One band adds no latency. More than one sends it 5, 10, 20 or 40 ms later, which the sheet says: narrow bands low down need the most.

**Send**, at the foot, is the switch.

**Chain**, beside it, is for Kit Introspect and changes nothing here.

In a host's list the bands are **Send bands**; **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, counted from the bottom; and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**.

## The chain

Kit Introspect shows what a plugin does to the sound. To have it show what several do together, put Kit Send ahead of the first of them, press **Chain**, and say what comes after it, in order.

![A chain of three, one of them another maker's](images/chain.png)

**Add ours** lists every other DAP plugin that is open. One of those says its own settings, so there is nothing to fill in.

**Add another maker's** is for anything else. Give it a name, and as much as you want to of who made it, how it is set (a line to each setting, such as `Ratio: 4:1`) and how it looks: paste a picture of it, drop one in, or press to find one. Up to four pictures each. Press a picture to take it away. None of that changes what is measured. It is there to be read beside the readings, and goes into a capture with them.

Press a step to pick it. **Earlier** and **Later** move it along, and **Take it out** removes it.

![One of ours picked](images/chain-light.png)

The last one says where the chain ends: at Kit Introspect, if you put that after the last plugin, or at what comes out of one of ours, and then Kit Introspect can be anywhere.

![With nothing in it yet](images/chain-empty.png)

The chain is saved with the project. The pictures are kept on this computer, under `%APPDATA%\doesdev\Pictures`, and the project only names them. The chain is not in the undo history.

When a chain has another maker's plugin in it, Kit Introspect can ask this Kit Send to play its test sounds in place of the track. That only happens when you press Test out loud there, and never in a render.

## What to know

**It lines up by the song.** The plugin that takes it is given the sound sent at the moment of the song it is itself playing. A host may run that plugin before this one, and then it hears it a block late; its Sidechain sheet says how late, and can have that plugin wait for it, in a render or always. Then this track is held back as long as that one, a block or two, and your host is told, so that everything still comes out together. What you play or sing through this track while you record is heard that much later, so leave waiting off until you are done.

In two programs at once, at different sample rates or on different devices, what is sent is read at the rate of whoever takes it and the two are kept together. If a plugin before Kit Send on the track is late by itself, so is what is sent: put Kit Send ahead of it.

**Both have to be open.** They can be in different programs on one computer, but not one run as administrator and one not. Up to 128 can send at once.

**The host does not know of it.** A host that rests a silent track sends nothing from it, which is right, and one that renders a single track alone renders it with nothing sent. To render a track that listens, render the project, or both together.

## Troubleshooting

**It is not in the other plugin's list.** The other plugin has to have a Sidechain switch. If this one was only just opened, give it a second.

**The other plugin says it is not here.** Kit Send was taken off its track, or its track is switched off in the host. It is found again when it comes back.

**The other plugin says nothing is coming.** Check that Send is on, that Kit Send is not bypassed, and that the band you want is up.

**The wrong one of two is taken.** Duplicating a track duplicates its Kit Send, name and all. Pick the one you want again in the list and they are told apart from then on.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit Send start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit Send alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit Send's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit Send stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kit Send in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit Send starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit Send alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit Send's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit Send needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
