# Bifilar

An equaliser with one band on the middle of a stereo sound and one on its sides. Each band is made by a coil, and the two coils are wound on one core. When the middle is loud in its band it fills the core, and the band on the sides moves up and widens along with the middle's own; loud sides do the same to the middle. There is no detector and no sidechain. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a stereo track or a mix. Set the middle's band where the middle is strong, a voice's body or a bass, and the sides' band where you want the sides to change while that plays. Turn **Drive** up, on the Core tab, until the bar under the picture fills on the loud parts.

A coil is filled by sound in its own band, and a low band far sooner than a high one. So the half whose band is set low and has sound there is the one that moves the other.

![Played quietly](images/quiet.png)

### The picture

Pitch runs along the bottom and dB up the side. The whole line is the band on the middle, and the line of two strokes is the band on the sides; each has a dot with its name. A band that is off is a ring on the line of nothing.

Under them is the core, as one bar in two parts: the filled part is what the middle has put into it, and the outlined part after it what the sides have.

When the core fills, each line moves away from where its band was set, which stays as a dotted line.

The lines are worked out from the core's meters, to show which way the bands have gone and about how far. They are not a measurement of the sound.

Drag a dot across for its band's pitch and up for its gain; hold Shift for a tenth of the speed. A double-click on a dot puts its gain back to nothing.

### Setting things

The sheet has three tabs: one for each band and one for the core. Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

![The sides' tab, in the light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

### The two bands

Each band has a switch, a **Shape** (Bell, Low shelf or High shelf), a **Frequency**, a **Gain** and a **Width**. These are the band played quietly.

The switch is whether the band is there at all. Off, its half comes out as it went in, and it puts nothing in the core.

![The middle's band off](images/off.png)

A host lists them by band:

- **Middle band**, **Sides band**, the two switches;
- **Middle shape**, **Middle frequency**, **Middle gain**, **Middle width**;
- **Sides shape**, **Sides frequency**, **Sides gain**, **Sides width**.

### The core

![Share held](images/held.png)

**Share** is how much of one core the two bands are on. At all of it, where Bifilar starts, each half moves the other's band as far as its own. At nothing each has a core of its own, and the plugin is two coil bands that do not know of each other.

**Drive** is how hard the sound is pushed into the core. At nothing neither band ever moves.

**Size** is the pitch at which a full level fills the core. A band set under it fills sooner, and one set over it later.

**Iron** is what the core is made of. Nickel holds straight and then gives way at once. Steel bends early and gently.

**Mix** is how much of what comes out is the bands; the sound it is mixed with waits as long as they are late.

**Balance** leans the result toward the middle or the sides.

### The coil's window

![The coil's window](images/coil.png)

Coil, at the foot, opens the core by itself: Drive, Size and Iron, the same three as on the Core tab, with a character to choose. A character sets those three and leaves Share alone. At rest puts the three back. The small picture is the first band that is on.

### Listening, levels and quality

**Listen**, the three pills over the knob, plays both halves, the middle alone or the sides alone. The Stereo sheet, from the header, has **Sides from**: below that pitch the sides are taken away, to keep bass in the middle. **Sides slope**, beside it, has them fall away faster, at 24 or 48 dB an octave in place of 12. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number.

Under the pills **Alike** says how alike the left and the right are, from -1 to +1, over the last third of a second. Below 0 they work against each other, and it turns red: on a single speaker some of the sound will vanish. **Leans** says which side is louder and by how much: L 2.0 is the left by 2 dB. Both only read the sound.

**Input** and **Output** are the knob of two rings beside the meters, and **Link levels** ties them so that pushing the input harder does not make it louder. **Match**, the two bars on the header, holds how loud it goes out to how loud it came in. **Bypass** is the power button.

**Oversampling** and **When rendering**, in Settings, set the rate the coils run at. Both halves always run at the same rate, so neither is later than the other.

**Filters**, in Settings beside them, is for playing through Bifilar live. **In step**, where it starts, is Bifilar as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Bifilar adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 19% of a core at 48 kHz, where Light takes 2%, and 39% at 96 kHz; at 192 kHz a block of it can take longer than the block lasts, so it may crackle there. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

The output never goes past 18 dB over full scale.

## What it cannot do

It has one band a half. A band set high hardly fills the core, so it moves the other only a little however loud its half is. Nothing slows the core: it fills at the pace of the wave. And bands only move up.

## Troubleshooting

**Nothing moves.** Turn Drive up, and check Share is not at nothing. Then check the band that should do the moving is set where its half is loud. A band set high fills late: raise **Size** to make it fill sooner.

**A half comes out unchanged.** Its band is off: its dot is a ring.

**The lines on the picture are not what I hear exactly.** They are worked out from the core's meters, not measured.

## Sending

Any DAP plugin that listens to a sidechain can listen to Bifilar, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Bifilar from the list. Picking it there also works on its own: Bifilar is then switched on for you.

What you hear from Bifilar is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Bifilar makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Bifilar". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Bifilar's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Bifilar start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Bifilar alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Bifilar's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Bifilar stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Bifilar in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Bifilar starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Bifilar alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Bifilar's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Bifilar needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
