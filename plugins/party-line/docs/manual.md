# Party Line

One input module of a large console of about 1970: a gain stage with a pad and a mic transformer, then three bands of coils that all hang from one point in the circuit. Turn one and the others move. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a drum, a bass, a voice or a bus. Pick a pitch for each band and drag its number, and watch the solid line and not the numbers: with two bands lifting near each other you get less than you asked for, and the picture says how much. Then turn the **Input** up until the triangles fill, for the sound of the module working.

### How true it is

The way the bands fit together, their gains and their pitches are worked out from a real module's circuit. How it bends is not measured yet: how loud the coils and the transformer fill, where the amplifiers run out, and how broad a band is when it is only turned a little are our best guesses. When they are measured a later version will be put right, and a song that uses Party Line may then sound a little different. If that matters for a song, print it.

### The picture

![At rest](images/resting.png)

The top half is what the three bands do together. Pitch runs along the bottom and dB up the side, and each band has a dot where you asked for it to be. When the bands lean on one another by more than a decibel, a dotted line shows what they would have come to had each been alone and all been added, and the words over it say the difference where it is widest.

The bottom half is the module, on one wire. From the left: the transformer (on the mic side), the first amplifier, the point where the three coils hang, each under its own pitch, and the last amplifier. Each is filled as far as the sound is filling it now. A triangle that is full has run out, and turns red.

![The last amplifier run out](images/run-out.png)

Drag a dot across for its band's pitch, which goes to the nearest of its four, and up for its gain; hold Shift for a tenth of the speed. A double-click on a dot puts its gain back to nothing. A band at nothing is off the line, and its dot is a ring.

![A gain held](images/held.png)

### Setting things

Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

![The sheet](images/controls.png)

![The light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

### The way in

**Side** is which way in: **Line** goes straight to the first amplifier, and **Mic** goes through the transformer the mic side has. Both come out the same way up and as loud as each other.

**Pad** takes 20 dB off before anything else. It is for how hard things are driven and not only for how loud: with the pad in and the Input turned up 20 to make up for it, the transformer is eased and the amplifiers are driven as before.

**Input** is the module's gain. At nothing the whole module is as loud as what came in, and the last amplifier is 6 dB nearer its limit than the first. A band that lifts drives the last amplifier harder still, and one that cuts eases it.

### The three bands

Each band is a coil and a switch of four capacitors, with a gain of 16 dB either way.

- **Low gain** and **Low frequency**: 30, 60, 120 or 240 Hz.
- **Middle gain** and **Middle frequency**: 500 Hz, 800 Hz, 1.2 kHz or 2 kHz.
- **Top gain** and **Top frequency**: 3, 5, 7 or 10 kHz.

There is no setting for width, since the circuit has none. A band is broad when it is turned a little and tighter the further it goes, a cut is far narrower than a lift, and the higher of a band's four pitches are the narrower. At nothing a band is out of the circuit altogether, and with all three at nothing the sound goes by them untouched.

Going from one pitch to another, a band goes by way of nothing, over a few hundredths of a second, so the switch is not heard.

### The coils

![The coil's window](images/coil.png)

**Coil**, at the foot, opens a window on the three coils. Each has a core of its own, and one that is pushed hard enough fills: its band moves up and gives way, and since they share a circuit the bands beside it move too. A coil that lifts is worked far harder than one that cuts.

**Drive** is how hard the coils are pushed. At nothing the bands are plain at any level. **Size** is the pitch at which a full level fills a coil. **Iron** is what the cores are made of, from nickel, which gives way at once, to steel, which bends early and gently. A character sets the three in one step, and **At rest** puts them back. The small picture is the band turned the furthest.

A host lists them as **Coil drive**, **Coil size** and **Coil iron**.

### The transformer

![The transformer's window](images/transformer.png)

**Transformer**, at the foot, opens a window on the mic side's transformer. On Line it is not in the way of the sound, and nothing in here is heard. **Character** sets the whole window in one step, after a kind of transformer.

- **Drive** is how hard the core is pushed: the lows thicken and then fold.
- **Size** is the note at which a full level fills it, from 20 Hz to 1 kHz.
- **Iron** is what it is made of, from nickel to steel.
- **Source** is how much what feeds it resists: more of its bend is heard, and less bass until it is loud.
- **Grip** leans the core one way, which adds even harmonics.
- **Top** brings the windings' resonance down into hearing, and **Ring** is how little it is damped.

### Levels, Mix and quality

**Input** and **Output** are the knob of two rings beside the meters. Input is the module's own gain, and **Link levels** ties the two so that driving the amplifiers harder does not make it louder. **Mix** is how much of what comes out has been through the module; what it is mixed with is the sound as it came in, pushed in as hard, and it waits as long as the module is late. **Match**, the two bars on the header, holds how loud it goes out to how loud it came in. **Bypass** is the power button.

![Mix held](images/held-dark.png)

**Oversampling** and **When rendering**, in Settings, set the rate the module runs at. Its coils, its amplifiers and its transformer bend the sound, and at a higher rate what it adds does not fold back into hearing.

**Filters**, in Settings beside them, is for playing through Party Line live. **In step**, where it starts, is where every filter is matched. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what the module does: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 24% of a core at 48 kHz, where Light takes 3%, and 46% at 96 kHz; at 192 kHz it took nearly a whole core, and some blocks took longer than there was, so it may not keep up there. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

## Troubleshooting

**Two bands do not add up.** They are not meant to: they share one circuit. The dotted line is what they would come to if they did, and the words over it say how much less you are getting.

**A band I set to cut is not cutting.** Its neighbours are lifting there. On this circuit a broad lift reaches a long way when it is turned only a little. The line is what you get; the dot is what you asked.

**An amplifier is red.** It has run out of supply and is flattening the peaks. If it is the last one, turn a lift down or the Input down. If it is the first, turn the Input down, or the Pad on.

**The Transformer does nothing.** It is on the mic side alone. Press **Mic**.

**The line on the picture is not what I hear exactly.** It is worked out from how full the coils are, not measured.

## Sending

Any DAP plugin that listens to a sidechain can listen to Party Line, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Party Line from the list. Picking it there also works on its own: Party Line is then switched on for you.

What you hear from Party Line is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Party Line makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Party Line". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Party Line's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Party Line start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Party Line alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Party Line's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Party Line stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Party Line in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Party Line starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Party Line alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Party Line's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Party Line needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
