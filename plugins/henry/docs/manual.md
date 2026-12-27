# Henry

A wah that nothing sweeps but the note. Two narrow peaks, an octave apart, are made by coils on one core. Played quietly they stay where they rest. A loud note fills the core, and both go up together, then come back as the note dies. There is no pedal and no follower to set. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a guitar, a clavinet, a bass or a synth line. Play, and turn **Drive** up until the bar under the picture fills on the notes you dig into. Then set **Rests at** for where the voice starts.

### The picture

![Played quietly](images/quiet.png)

Pitch runs along the bottom. The line is what the two peaks do together, and each has a dot on the line of nothing. The darker stretch under each dot is how far that peak can go: from where it rests to where a full core leaves it, about an octave and a third up. Under them is the core, as one bar, with how full it is and where the peaks are in words.

When a note is loud enough to fill the core, the line leaves where the peaks rest, which stays as a dotted line. The fainter lines behind it are where the peaks were a moment ago.

The line is worked out from how full the core is, to show which way the peaks have gone and about how far. It is not a measurement of the sound.

Drag the picture across for where the peaks rest and up for how tall the lower one is; hold Shift for fine.

### Setting things

Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

![The light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

**Rests at** is the pitch of the lower peak, played quietly. The other rests an octave over it.

**Peak** is how tall the lower peak is, and **Upper** how tall the one an octave over it. With Upper at nothing there is one peak, as a pedal has.

![One peak](images/one.png)

**Width** is how narrow the peaks are: higher is narrower, and more of a voice. They widen as the core fills.

**Drive** is how hard the note is pushed into the core. The harder, the sooner the core fills and the further both peaks go. At nothing they never move.

![Drive held](images/held.png)

### The coil's window

![The coil's window](images/coil.png)

Coil, at the foot, opens the core: **Drive** again, with **Size** and **Iron**, and a character to choose.

**Size** is the pitch at which a full level fills the core. The peaks rest under it, and the further under, the sooner they move. Henry starts with it as high as it goes; lower makes the sweep less.

**Iron** is what the core is made of. Nickel, where Henry starts, holds straight and then gives way at once: the peaks stay put until a level and then go. Steel bends early and gently, damps the peaks as it fills, and leans them down a little before they go up.

A character is a kind of core to start from; it sets those three. At rest puts them back. The small picture is the lower peak as it is set, dotted, and as the core has it now.

![A character chosen, in the light theme](images/coil-light.png)

### Levels, Mix and quality

**Input** and **Output** are the knob of two rings beside the meters, and **Link levels** ties them so that pushing the input harder does not make it louder. Input is the other way to fill the core. **Mix** is how much of what comes out is the peaks; the sound it is mixed with waits as long as they are late. **Match**, the two bars on the header, holds how loud it goes out to how loud it came in. **Bypass** is the power button.

**Oversampling** and **When rendering**, in Settings, set the rate the coils run at. A coil bends the sound, and at a higher rate what it adds does not fold back into hearing.

**Filters**, in Settings beside them, is for playing through Henry live. **In step**, where it starts, is Henry as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Henry adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 19% of a core at 48 kHz, where Light takes 3%, and 39% at 96 kHz and 79% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

The output never goes past 18 dB over full scale.

## What it cannot do

It only goes up, as a coil does. There is no pedal, so the peaks cannot be held anywhere but where they rest. And nothing slows the movement: the core fills and empties inside each turn of the wave, so a low note moves the peaks at its own pitch, which adds harmonics of its own.

## Troubleshooting

**Nothing moves.** Turn Drive up, or push the Input: the core only fills when the note is loud enough.

**It moves on everything.** Turn Drive down, or lower Size in the coil's window.

**It is harsh on low notes.** That is the core following the wave itself. Less Drive, a wider Width or some steel in Iron softens it.

**The line on the picture is not what I hear exactly.** It is worked out from how full the core is, not measured.

## Sending

Any DAP plugin that listens to a sidechain can listen to Henry, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Henry from the list. Picking it there also works on its own: Henry is then switched on for you.

What you hear from Henry is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Henry makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Henry". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Henry's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Henry start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Henry alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Henry's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Henry stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Henry in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Henry starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Henry alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Henry's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Henry needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
