# Yoke

Three bands of an equaliser, each made by a coil, and all three wound on one core. Played quietly it is three plain bands. Played loud, the core fills, and the bands move. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a bass, a drum bus or a whole mix. Set the three bands as you would any equaliser's, then turn **Drive** up until the bar under the picture starts to fill on the loud notes.

### The picture

![Played quietly](images/quiet.png)

Pitch runs along the bottom and dB up the side. The line is what the three bands do together, and each band has a dot. Under them is the core, as one bar.

When the sound is loud enough to fill the core, two things show. The bar fills, in three parts: what the low band has put into it, then the middle, then the top. And the line moves away from where the bands were set, which stays as a dotted line: each band a little further up and a little wider.

The line is worked out from how full the core is, to show which way the bands have gone and about how far. It is not a measurement of the sound.

Drag a dot across for its band's pitch and up for its gain; hold Shift for a tenth of the speed. A double-click on a dot puts its gain back to nothing.

### Notes it holds

![A band that holds notes](images/holds.png)

Set a band narrow, lifting, on a core of nickel with some Drive, and it does something no plain equaliser does. A loud note a little above the band fills the core, which moves the band up towards the note, which fills the core more, until the band jumps onto it. As the note dies the band stays on it, lifting it more the quieter it gets, and then lets go all at once, a few dB under where it caught. A bass note rings on for longer than it was played, and then stops.

The picture shows where: the peak leans over towards the notes it can hold, and the words above it name the lowest and the highest. A note there is lifted by as much as the top edge or as little as the bottom one, by whether it was louder a moment ago.

![A note pointed at](images/holds-note.png)

Point at one and the foot says how loud that note has to be to be caught, and how quiet to be let go. The levels are the peak of the note's own lowest tone, which in a bright note is a few dB under the note as a whole, and are for one note by itself: others sounding with it fill the core too, and move them. The picture shows only notes that full scale or less would catch.

- **Drive**, or **Input**, moves both levels together: more, and quieter notes are caught.
- **Width** and **Gain** set how far apart they are. Narrower and taller hold for longer.
- **Iron** towards steel takes it away: what steel loses damps the band just as it would catch.
- A wide band, or one that cuts, holds nothing.

![The same in the light theme](images/holds-light.png)

### Setting things

The sheet has four tabs: one for each band and one for the core. Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

![A band's own numbers, in the light theme](images/band.png)

![The light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

### The three bands

Each band has a switch, a **Shape** (Bell, Low shelf or High shelf), a **Frequency**, a **Gain** and a **Width**. These are the band as it is played quietly.

The switch is whether the band is there at all. Off, it does nothing to the sound and puts nothing in the core, whatever it is set to, and its dot is a ring on the line. A band at no gain is not the same: its coil is still on the core and still fills it.

![The top band off](images/off.png)

A host lists them by band:

- **Low band**, **Middle band**, **Top band**, the three switches;
- **Low shape**, **Low frequency**, **Low gain**, **Low width**;
- **Middle shape**, **Middle frequency**, **Middle gain**, **Middle width**;
- **Top shape**, **Top frequency**, **Top gain**, **Top width**.

### The core

![Share held](images/held.png)

**Drive** is how hard the sound is pushed into the core. At nothing the bands are plain and never move.

**Share** is how much of one core the three bands are wound on. At all of it, a loud low note fills the core for every band, and the middle and the top move up and widen for as long as it sounds. At nothing each band has a core of its own, and only moves for what is at its own pitch.

![Each band on a core of its own](images/apart.png)

**Size** is the pitch at which a full level fills the core. A band set under it fills sooner, so the low band usually leans first.

**Iron** is what the core is made of. Nickel holds straight and then gives way at once. Steel bends early and gently, gives up its lift sooner, and remembers which way it was last pushed.

### The coil's window

![The coil's window](images/coil.png)

Coil, at the foot, opens the core by itself: Drive, Size and Iron, which are the same three as on the Core tab, with a character to choose. A character is a kind of core to start from, such as a large steel choke or a small nickel coil; it sets those three and leaves Share and everything else alone. At rest puts the three back. The small picture is the low band as it is set, dotted, and as the core has it now, over a bar for how full the core is.

![A character chosen, in the light theme](images/coil-light.png)

### Levels, Mix and quality

**Input** and **Output** are the knob of two rings beside the meters, and **Link levels** ties them so that pushing the input harder does not make it louder. **Mix** is how much of what comes out is the bands; the sound it is mixed with waits as long as they are late. **Match**, the two bars on the header, holds how loud it goes out to how loud it came in. **Bypass** is the power button.

**Oversampling** and **When rendering**, in Settings, set the rate the coils run at. A coil bends the sound, and at a higher rate what it adds does not fold back into hearing.

**Filters**, in Settings beside them, is for playing through Yoke live. **In step**, where it starts, is Yoke as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Yoke adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 39% of a core at 48 kHz, where Light takes 3%, and 81% at 96 kHz; at 192 kHz it took more than a whole core, so it cannot keep up there. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

The output never goes past 18 dB over full scale.

## Troubleshooting

**Nothing moves.** Turn Drive up, or push the Input: the core only fills when the sound is loud enough.

**The top band dips on every kick.** That is Share. Turn it down to give each band a core of its own.

**The line on the picture is not what I hear exactly.** It is worked out from how full the core is, not measured.

## Sending

Any DAP plugin that listens to a sidechain can listen to Yoke, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Yoke from the list. Picking it there also works on its own: Yoke is then switched on for you.

What you hear from Yoke is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Yoke makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Yoke". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Yoke's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Yoke start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Yoke alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Yoke's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Yoke stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Yoke in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Yoke starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Yoke alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Yoke's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Yoke needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
