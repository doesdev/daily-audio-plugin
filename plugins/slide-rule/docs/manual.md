# Slide Rule

A passive equaliser of the fifties, worked by two slides: one for the bottom, one for the top. Its five coils run on cores made of real metals, which remember where they have been. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a voice, a bus or a whole mix. Drag up or down on the left half of the picture for the low slide and on the right half for the high one, and stop when it sounds right. Two to six decibels is where most of its work was done. Then, if you want the coils to be heard and not only the curve, press **Steel** or **Nickel** and turn the **Input** up.

### How true it is

The circuit is a real unit's, from a drawing somebody made of one by hand, with its coils measured. Two of its capacitors have no value on that drawing and were worked back from the parts they have to match. The curves are that circuit's, solved as it is wired: every notch is two decibels from the last, as the unit was sold to be.

What the coils do when pushed is worked out from what makers of core metals publish, and most of those figures are recent. No unit has been measured to check it, and that the original's coils were wound on dust is a reading of their resistance, not something anyone has looked at. Nickel and steel are there because they sound different, and not because it had them.

### The picture

![At rest](images/resting.png)

The slides stand at either edge, and are the scale too: a curve ends where its slide is. Behind the curve in use is every other one the slides can make at the pitches they are switched to.

Drag anywhere on a half to move its slide. It stops at each notch, two decibels apart, as the real one does. Hold Shift to stand between them, at a tenth of the speed. A double-click puts it back in the middle, where it does nothing.

Below is what makes the curve, and there are two of everything, since that is how such an equaliser works. To lift the lows it lets more of them over the top, by a coil, and at the same time lets fewer of them down to ground, by a capacitor that is the coil turned inside out. **Its answer** is that second part. Between them what feeds the unit is always asked for about the same.

Each coil is drawn as the loop its core is going round now: the current it takes along, how magnetised it is up. A straight line is a coil doing nothing but its job. A loop with an inside is a core that drags, and one whose ends lie flat is a core that is full. The bar beside it is how full it is.

![Nickel at its end](images/full.png)

When the cores are full enough to move the curve, a dotted line keeps where it would be with nothing in them.

![Both slides down](images/cut.png)

![A slide held](images/held.png)

### Setting things

Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

![The sheet](images/controls.png)

![The light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

### The two slides

**Low** goes from 16 dB down to 12 dB up. Up, it is a shelf, and **Low pitch** says where it is at its full height: 40 Hz or 100 Hz. Down, it is one shape whatever the switch says, and the switch is not heard.

**High** goes as far. Up, it is a broad peak at the **High pitch**: 3, 5, 10 or 15 kHz. Down, it is a slope that begins in the middle and is deepest at the top, again one shape for all.

The numbers on the sheet go between the notches, by a tenth of a decibel. There is no setting for width, since the circuit has none.

Changing a pitch or the core while a slide is off its middle takes the slide by way of the middle and back, over a tenth of a second or so, so the switch is not heard.

### The core

**Core**, at the foot, is what all five coils are wound on.

- **Dust** is powdered nickel alloy pressed into a ring, and most likely what such a unit had. It is hard to magnetise and hard to fill, and what it adds is very little until it is pushed far past what a line carries.
- **Nickel** is thin nickel alloy with a small gap. It is the cleanest when quiet, and gives way all at once. A high lift then loses its height and splits in two; a low lift keeps its height and adds harmonics.
- **Steel** drags at any level. What it adds does not go away when the sound is quiet, as it does with most things that bend: it only falls as fast as the sound does.

How soon a coil fills depends on the pitch. The low coil fills first by far, since a low note swings a core further than a high one as loud.

### Levels, Mix and quality

**Input** and **Output** are the knob of two rings beside the meters. Input is how hard the coils are worked: at 0 dB, full scale is a loud line, 24 dB over what a line is counted from. **Link levels** ties the two, so that working the coils harder does not make it louder. **Mix** is how much of what comes out has been through the circuit; what it is mixed with is the sound as it came in, pushed in as hard, and it waits as long as the circuit is late. **Match**, the two bars on the header, holds how loud it goes out to how loud it came in. **Bypass** is the power button.

The circuit takes 14 dB off whatever goes through it, as every such unit did, and an amplifier put it back. Here it is put back exactly, by an amplifier that adds nothing.

**Oversampling** and **When rendering**, in Settings, set the rate the circuit runs at. Its coils bend the sound, and at a higher rate what they add does not fold back into hearing. It is never run at less than 160 kHz, so that the top of its curves is right.

**Filters**, in Settings beside them, is for playing through Slide Rule live. **In step**, where it starts, is where every filter is matched. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what the circuit does: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound can be up to a decibel different at 15 kHz. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. On the machine it was measured on it took 3.6% of a core at 48 kHz, where Light takes 1.1%, 7% at 96 kHz and 14% at 192 kHz. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

## Troubleshooting

**I cannot hear the core.** With the slides in the middle there is no coil in the way of the sound, whatever it is wound on. Move a slide, turn the Input up, and try Steel.

**The pitch switch does nothing.** It is only for a lift. A cut has one shape.

**A high lift has gone flat, or has two peaks.** Its two coils are full, and they fill apart. Turn the Input down, or wind them on Dust. The dotted line is where it would be.

**The line on the picture is not what I hear exactly.** It is worked out from how full the coils have lately been, not measured from the sound.

## Sending

Any DAP plugin that listens to a sidechain can listen to Slide Rule, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Slide Rule from the list. Picking it there also works on its own: Slide Rule is then switched on for you.

What you hear from Slide Rule is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Slide Rule makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Slide Rule". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Slide Rule's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Slide Rule start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Slide Rule alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Slide Rule's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Slide Rule stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Slide Rule in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Slide Rule starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Slide Rule alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Slide Rule's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Slide Rule needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
