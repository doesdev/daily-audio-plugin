# Wound Bells

An instrument of struck coils, every key wound on one core. Each key is a coil and a capacitor that rings when it is struck, as a bar or a bell does. A coil's core fills as it rings, and the fuller the core, the higher every coil on it rings. So a note struck hard starts sharp and settles onto its pitch as it dies, a note struck softly rings true, and a loud note pulls every other note still ringing up with it, and lets them back down together. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Play a chord softly and let it ring, then strike a low note hard under it: the chord lifts and settles with it. Play the same key softly and then hard to hear one note bend itself. **Drive** is how far it all goes; at nothing every key rings at its pitch however hard it is struck.

It plays the 88 keys of a piano, A0 to C8. Keys outside them make no sound. Eight notes ring at once; a ninth takes the quietest.

What is struck can also be a sound of your own: see [Striking a sound](#striking-a-sound).

### The picture

Time runs across, the last few seconds, with now at the right. Up is how far each ringing note stands off its own key: the dashed line is on its key, then a semitone sharp, then an octave. Each note is a line, heavier the louder it rings, and the notes ringing now are named at the right; names that would sit on each other share a line. A hard note starts high and comes down to the dashed line. When a loud note is struck, every line that is ringing jumps up with it.

Under them is the core, as one bar, with how full it is and which note it has bent furthest in words.

The bends are read from the sound itself, from each note's own coil as it swings.

![Waiting to be played](images/waiting.png)

### Setting things

Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

![The light theme](images/light.png)

![The dense layout](images/dense.png)

### Striking a sound

Let go of a sound file anywhere on the window, or press **Sound** at the foot to choose one. WAV, AIFF, FLAC, MP3, Ogg and M4A files can be read. It plays up to a second and a half, from where the sound starts.

To play another part of the file, press **Sound**: the first minute of it is drawn there from end to end, with the part that is played marked. Drag that part along, or either end of it, or press where it is to begin; hold **Shift** to go finely. The arrow keys move it a hundredth of a second at a time, a thousandth with **Shift**, and where it begins and how long it is can be typed: double-click either. It is played once you let go, and each part you try is one step to undo. Only the part is kept in your project. When you open the project again on the same computer, the file is read from where it was, so you can still take another part of it; if it has been moved, changed or thrown away, the sound plays as before and you choose the file again to have it drawn.

To look closer at the file, turn the wheel over it, or press **+**; **-** goes back out, and **Shift** with the wheel goes along it. With the keyboard on the part, **+**, **-** and **0** do the same, 0 showing all of it.

To try the other sounds in the same folder, press the arrows at **In its folder**. They play the one before or after this one, by name, and each is one step to undo. A file that turns out to be no sound is said to be, and the next press goes past it.

From then on a key strikes that sound in place of the body. Up to twenty-four overtones are found in it, and each is tuned to the key, as loud as it was and dying as soon as it did. The key's own coil fills the core as it does for a body, and all the other overtones ride on it: struck hard, the whole sound starts sharp and settles, and a loud note under it pulls it up. Where the sound has no overtone at its own note, the coil still fills the core and is not heard.

![A gong brought in: a soft chord of it, lifted by a hard low note](images/gong.png)

The **Own** pill at the foot goes between the two: on, a key strikes your sound; off, or with a body pressed, it strikes the body. It is switched on for you when you bring a sound in. With no sound in, it does nothing. A note already ringing goes on as it was struck.

**Ring** is how long what is heard most of the sound takes to fall 60 dB, and the rest keep their lengths against it, up to ten seconds. **Mallet** at its default, 1.2 ms, leaves the sound's own balance alone, since it was struck by something once already; shorter brightens it and longer darkens it. **Release**, **Drive**, **Share** and the coil's window do what they do to a body.

![The same in the light theme](images/gong-light.png)

Press **Sound** to see it closer, with its note and how long it is; to choose a file; to take it out; or to have one of the six that come with Wound Bells: Glass, Gong, Wood, String, Voice and Snare. The sound that is played is kept in your project, and in a preset you save, so the file can be moved or thrown away. A preset made with no sound leaves the one you have where it is. Bringing a sound in is one step to undo, and **A** and **B** can each have their own.

Five of the presets bring a sound with them: **Gong that leans on the chord**, **Glasses in one hand**, **Blocks that yelp**, **A choir pulled sharp** and **Strings over a full core**.

## The settings

**Body** is what each key is: a **Bar**, whose three partials are those of a free bar, a **Bell**, with a bell's prime, tierce and nominal, a **Drum**, with a membrane's first three modes, or **Plain**, the key's own coil alone. Every partial is a coil of its own on the same core, so a key's partials bend each other too.

**Own** strikes the sound you bring in, in place of the body. See [Striking a sound](#striking-a-sound).

**Ring** is how long a held note takes to fall 60 dB, played quietly. Its higher partials ring shorter.

**Mallet** is how long the mallet stays on the key. Short is hard and bright; long is soft and dark, and quieter on the highest keys, as a soft mallet is on a real bar.

**Release** is how long a note takes to fall 60 dB once its key is let go. The sustain pedal holds notes until it is lifted.

**Output** is the level of the whole instrument.

### The core

**Drive** is how hard a strike fills the core: the harder, the sharper a loud note starts and the further it pulls the others. Soft notes barely move whatever it is set to; a hard one at the default starts about two semitones sharp on a middle key.

**Share** is how much of one core the keys are wound on. At all of it, a loud note pulls every ringing note up with it. At nothing each key has a core of its own and bends only itself.

![Drive held](images/held.png)

### The coil's window

![The coil's window](images/coil.png)

Coil, at the foot, opens the core: **Drive** again, with **Size** and **Iron**, and a character to choose.

**Size** is the pitch at which a full strike fills a coil: keys under it fill sooner. Wound Bells starts with it as high as it goes, so every bass note fills the core alike and a low note pulls the others about eight times as hard as a key near 1 kHz, and the treble less again.

**Iron** is what the core is made of. Nickel, where Wound Bells starts, holds straight and then gives way: a soft note rings true and a hard one jumps. Steel bends early, rings shorter as it fills, and holds back a little before it gives, so a soft strike rings a few tens of cents flat before a harder one rises.

![On steel, a dip then a rise, in the light theme](images/steel.png)

A character is a kind of core to start from; it sets those three. At rest puts them back. The small picture is one key's coil, A below middle C, as it is set and as the core has it now. It is drawn far wider than a struck coil rings, which would be no wider than a line, so that how far it moves can be seen.

![The coil's window in the light theme](images/coil-light.png)

### Quality

**Oversampling** and **When rendering**, in Settings, set the rate the coils run at. A coil bends the sound, and at a higher rate what it adds does not fold back into hearing. Auto chooses the rate from the settings alone, as the hardest note on any key would need it, so a note that is ringing is never moved to another rate by what is played. While playing, a partial that has rung down far under hearing is let go to save work; a render at Best works every one out to the end, and a render at As playing is what was heard.

**Filters**, in Settings beside them, is for playing through Wound Bells live. **In step**, where it starts, is Wound Bells as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Wound Bells adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, is Wound Bells made cheap as above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, the steeper filters, and every partial to the end of its ring. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on, up to three notes at a time took 31% of a core at 48 kHz, where Light takes 3%, and 56% at 96 kHz; at 192 kHz it took more than a whole core, so it cannot keep up there. It is 26 samples later than Light, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Bypass** is the power button.

## What it cannot do

Its notes go up, as a coil does when its core fills; only steel dips a little first. Both sides of the stereo field get the same sound: the keys are not spread across it yet. A body has at most three partials and a sound twenty-four, and the strike is a mallet alone, with no noise of a hit and no second body for it to ring into. Of a sound, only what rings is played: the hit it began with, and breath and hiss, are left out, so a snare loses its slap and a voice its words. Bends move about as fast as a note settles: a strike lifts the others within a few hundredths of a second, not at once.

## Troubleshooting

**Nothing bends.** Turn Drive up, or play harder: the core only fills when a note rings loud enough.

**Everything bends too far.** Turn Drive down, or lower Share so each key bends only itself.

**I pressed Own and nothing changed.** There is no sound in it yet. The foot says **Sound None**: let go of a file on the window, or press it and take one of the six.

**It sounds little like the file.** A sound is played as tones that fall. Bells, glasses, gongs, plucked strings and wood come back as themselves; what is mostly noise or speech does not.

**A high note is quiet.** Shorten Mallet: a long mallet takes little of a high key's pitch.

## Sending

Any DAP plugin that listens to a sidechain can listen to Wound Bells, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Wound Bells from the list. Picking it there also works on its own: Wound Bells is then switched on for you.

What you hear from Wound Bells is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% all that Wound Bells plays, and less of it as it comes down. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Wound Bells". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Wound Bells's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Wound Bells start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Wound Bells alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Wound Bells's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Wound Bells stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Wound Bells in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Wound Bells starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Wound Bells alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Wound Bells's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Wound Bells needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
