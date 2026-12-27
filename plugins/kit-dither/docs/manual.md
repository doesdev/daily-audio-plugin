# Kit Dither

Kit Dither is the last thing before a file. A mix is made of long numbers, and a file of 16 or 24 bits holds shorter ones. Cut short as they are, the quietest sounds break into steps that can be heard as grit. Dither rounds each sample with a little hiss added, so that quiet sound fades into the hiss instead. Kit Dither does that and nothing else, moves the hiss to where your ear hears least, and shows you both. It is the dither Brimful ends in, on its own, for any chain that ends in something else. It is free, and it stays free.

![The editor at its defaults](images/editor.png)

## Getting started

1. Put Kit Dither last on the master, after everything, limiter and all. Leave the master fader after it at 0 dB, and turn your host's own dither off.
2. Set **Dither** to the word length of the file you are making. It opens at 24 bits.
3. Render to that word length.

Leave it off, or take it out, for a file of 32 bits, for an MP3 or another file made from your master by something that dithers itself, and for a file that will be mixed or mastered again by someone who has not asked for it.

### The picture

The top of the glass is the words. Each row has 24 cells, a cell a bit, and those the sound uses are lit: **In** as it comes, **Out** as it goes. A sound straight from your host lights them all and says "floating point". A row says how long the longest word has been over the last quarter to half a second, so a sound that was cut down somewhere before it got here shows itself. If it comes in already as short as the file you are making, or shorter, that is said in yellow: something before Kit Dither has rounded it, a dither left on or a file of 16 bits played untouched, and a sound should be dithered once, last of all.

Under it is the hiss, by pitch from the bottom of your hearing to the top. The thick line is what a good ear can only just hear in silence. The solid line is the hiss Kit Dither puts on, and the dashed one the same hiss left flat. Where the solid line is under the thick one, nobody hears it. The words over it say how near it comes, with full scale taken to play at 105 dB, which is as loud as a loud room gets. Play quieter and it is further under. The hiss is counted over as wide a stretch of pitch as the ear hears together.

![16 bits: the hiss is moved out from under the ear's best pitches](images/held.png)

![The same in the light theme](images/light.png)

![Flat: the hiss just reaches what can be heard, near 3.5 kHz](images/flat.png)

![A sound that was cut to 16 bits before it got here](images/twice.png)

![The same on the way to 16 bits, in the light theme](images/twice-light.png)

### Setting things

Press a setting to choose from its list, or step through it with the arrow keys. The foot of the sheet says what the one under the pointer does. Beside the name is the preset that is loaded: press it for the others and to save your own. The arrows undo and redo, and **A B** flips between two sets of settings.

## The settings

**Dither** is the word length of the file: Off, or 24, 22, 20, 18 or 16 bits. A CD is 16 bits, and most masters are handed over at 24. The three between are for a converter or a machine that takes them. Off, the sound goes through to the bit.

**Shape** is how the hiss is spread. **Flat** is even across the pitch range, and the plainest: choose it for a file that will be worked on again. **Gentle** and **Strong** move it out of the middle, where the ear hears best, up to the top, where it hears least, by a curve worked out for the sample rate your session runs at. Strong, where it opens, makes the hiss about 16 dB quieter to the ear at 44.1 kHz and about 25 dB at 96 kHz. There is more of it in all, above 15 kHz.

![Off: nothing is rounded and nothing is put on](images/off.png)

**Hear** plays **Out**, what goes to the file, or **Hiss**, only what was put on, turned up until it can be heard, by the same however long the words are. It is loud beside what is really there: at 16 bits about 56 dB louder. Put it back to Out before you render.

**Bypass** passes the sound through untouched. It is the On button at the top right, and your host's own bypass.

There is no latency, and no level, Mix or Match: anything done to the sound after it is rounded would undo the rounding.

## Good to know

**After a ceiling.** Rounding can move a sample a very little way past where it was: at most 0.005 dB at 16 bits and Strong, and nothing worth writing down at 24. If a ceiling before Kit Dither has to be held exactly, set it 0.01 dB lower than you mean. Brimful, which has its own dither, does that for you.

**Silence stays silent.** Where the sound stops altogether the hiss stops with it.

**The same twice.** The hiss starts the same each time, so a song rendered twice from the same place gives the same file.

**It does nothing if something follows it.** A fader that is not at 0, another plugin, a host that adds dither of its own or a render at another sample rate each round the sound again. Out shows what leaves Kit Dither and cannot show what is done after it.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kit Dither, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kit Dither from the list. Picking it there also works on its own: Kit Dither is then switched on for you.

What you hear from Kit Dither is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Kit Dither makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kit Dither". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by a block, where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit Dither start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit Dither alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit Dither's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit Dither stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kit Dither in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit Dither starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit Dither alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit Dither's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit Dither needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 3 dB is 3 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project.

![The editor at its densest, in the light theme](images/dense.png)
