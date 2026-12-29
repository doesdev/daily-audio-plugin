# Ballast

Three bands of an equaliser, made by coils on one core, and a key that fills the core. The key is another track, routed to the sidechain. It is never heard here: for as long as it sounds, every band that is on moves up and widens, so there is less of it where it was set, and when the key stops the bands come back. Where a ducker turns a track down, this moves bands of it out of the way. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on the track that should make room: a pad under a vocal, a bass under a kick. Route the other track to its sidechain and turn **Sidechain** on, at the foot. Set the middle band where the track is in the way, and turn **Key**, on the Core tab, up until the bar under the picture fills when the other track sounds.

With no sidechain routed it still works: the key is then the sound itself, between the pitches the Sidechain sheet sets.

![As it starts](images/starts.png)

### The picture

Pitch runs along the bottom and dB up the side. The line is what the bands that are on do together, and each band has a dot. A band that is off is a ring on the line of nothing.

Along the top is the key, as its last few seconds. Under the bands is the core, as one bar in two parts: the stronger part is what the key has put into it, and the fainter part after it is what the sound itself has, which **Drive** sets.

When the core fills, the line moves away from where the bands were set, which stays as a dotted line: each band further up and wider.

The line is worked out from how full the core is, to show which way the bands have gone and about how far. It is not a measurement of the sound.

Drag a dot across for its band's pitch and up for its gain; hold Shift for a tenth of the speed. A double-click on a dot puts its gain back to nothing.

### Setting things

The sheet has four tabs: one for each band and one for the core. Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

![The low band's tab, in the light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

### The three bands

Each band has a switch, a **Shape** (Bell, Low shelf or High shelf), a **Frequency**, a **Gain** and a **Width**. These are the band with the key silent.

The switch is whether the band is there at all. Off, it does nothing to the sound and puts nothing in the core, whatever it is set to. Ballast starts with the middle band on and the other two off.

![The top band off](images/off.png)

A host lists them by band:

- **Low band**, **Middle band**, **Top band**, the three switches;
- **Low shape**, **Low frequency**, **Low gain**, **Low width**;
- **Middle shape**, **Middle frequency**, **Middle gain**, **Middle width**;
- **Top shape**, **Top frequency**, **Top gain**, **Top width**.

### The core

![Key held](images/held.png)

**Key** is how hard the key is pushed into the core. At nothing the key does nothing. A low key fills the core far sooner than a high one at the same level, as a coil's flux falls with pitch: a kick moves the bands a long way and a hi-hat hardly at all.

**Drive** is how hard the sound itself is pushed into the core, as in Yoke. At nothing only the key moves the bands.

**Size** is the pitch at which a full level fills the core, for the key and for the bands alike.

**Iron** is what the core is made of. Nickel holds straight and then gives way at once. Steel bends early and gently, gives up its lift sooner, and remembers which way it was last pushed.

### The sidechain

![The Sidechain sheet](images/sidechain.png)

**Sidechain**, at the foot, is the switch: on, the key is the track routed to the sidechain; off, it is the sound itself. The button in it opens the sheet for what is followed. **Part followed** is all of it, its middle or its sides, and **Side followed** is its left or its right alone in place of those: the sheet has the five in one row. **Followed from** and **Followed to** are the pitches it is followed between. **Hear followed** plays what is followed in place of the sound, to set those by ear.

**Bands**, in the sheet, opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are:

- **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**;
- **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**;
- **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**;
- **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**;
- **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**;
- **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**.
- **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Ballast in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

With the switch on and nothing routed, nothing pushes the core but Drive.

### The coil's window

![The coil's window](images/coil.png)

Coil, at the foot, opens the core by itself: Drive, Size and Iron, which are the same three as on the Core tab, with a character to choose. A character is a kind of core to start from; it sets those three and leaves Key and everything else alone. At rest puts the three back. The small picture is the first band that is on.

### Levels, Mix and quality

**Input** and **Output** are the knob of two rings beside the meters, and **Link levels** ties them so that pushing the input harder does not make it louder. **Mix** is how much of what comes out is the bands; the sound it is mixed with waits as long as they are late. **Match**, the two bars on the header, holds how loud it goes out to how loud it came in. **Bypass** is the power button.

**Oversampling** and **When rendering**, in Settings, set the rate the coils run at. A coil bends the sound, and at a higher rate what it adds does not fold back into hearing.

**Filters**, in Settings beside them, is for playing through Ballast live. **In step**, where it starts, is Ballast as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Ballast adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 12% of a core at 48 kHz, where Light takes 1%, and 28% at 96 kHz; at 192 kHz a block of it can take longer than the block lasts, so it may crackle there. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

The output never goes past 18 dB over full scale.

## What it cannot do

It does not find where two tracks clash: the bands are set by hand. Nothing slows the core: the key fills it at the pace of its own wave, so a low key moves the bands at its own pitch and can be heard in the sound as a roughness. And it only moves bands up.

## Troubleshooting

**Nothing moves.** Turn Sidechain on and check the other track is routed to it: the Key meter shows what is coming. Then turn Key up.

**The sound is rough while the key plays.** That is the core following the key's own wave. Less Key, some steel in Iron, or following the key from a higher pitch softens it.

**A band does nothing.** Its switch is off: its dot is a ring.

**The line on the picture is not what I hear exactly.** It is worked out from how full the core is, not measured.

## Sending

Any DAP plugin that listens to a sidechain can listen to Ballast, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Ballast from the list. Picking it there also works on its own: Ballast is then switched on for you.

What you hear from Ballast is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Ballast makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Ballast". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Ballast's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Ballast start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Ballast alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Ballast's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Ballast stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Ballast in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Ballast starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Ballast alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Ballast's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Ballast needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
