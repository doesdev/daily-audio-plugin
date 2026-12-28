# Inrush

An instrument whose every key switches a transformer on. Each key drives its own winding on its own iron core, and what is heard is the iron: a core stretches a little as it is magnetised, either way, which is why a transformer hums, and here the hum lands on the key you play. The cores are bolted to a stack of plates, which ring with the hum, and some are loose enough to rattle.

What makes it an instrument is the moment each key is switched on. A winding switched on as its voltage crosses nought starts its swing from where the core was, not from the middle, so the flux runs a whole swing off centre and the core is driven past full. It takes a while to drift back. While it does, the note growls an octave under itself and buzzes where the core is full, and then it settles onto its hum. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Play a low note and hold it: it starts with a growl under itself and settles. Play it again and again, short, and listen to each start come out a little different: a key's core keeps something of how its last note was cut off. Play harder and the hum fills out and buzzes.

It plays the 88 keys of a piano, A0 to C8. Keys outside them make no sound. Eight notes sound at once; a ninth takes the oldest. The sound is the same on both sides.

A held hum sits well under the growl it starts with, so the instrument is quiet at its defaults: turn **Output** up to taste.

A sound of your own can be bolted to the iron as well: see [Striking a sound](#striking-a-sound).

### The picture

Time runs across, the last few seconds, with now at the right. Up and down is each note's flux: the dashed line is the middle, and the two lines either side of it are where the core is full. Each note is a heavy line at the centre its flux swings about, with two thin lines for how far it swings either way. A note switched on at the worst moment starts with its centre high and its swing reaching up to full or past it; what reaches past full is drawn in columns, and that is what buzzes. As the note settles its centre drifts back to the middle. The notes sounding now are named at the right; names that would sit on each other share a line.

Under them is the fullest core of any note, as one bar, and in words how far off centre the newest note started, in whole swings.

![Inrush and a long Settle](images/growl.png)

![The same in the light theme](images/growl-light.png)

![Waiting to be played](images/resting.png)

![Waiting, in the light theme](images/resting-light.png)

### Setting things

Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The settings are on three tabs: the core, the keys, and the plates.

![The light theme](images/light.png)

![The dense layout](images/dense.png)

### Striking a sound

Let go of a sound file anywhere on the window, or press **Sound** at the foot to choose one. WAV, AIFF, FLAC, MP3, Ogg and M4A files can be read. It plays up to a second and a half, from where the sound starts.

To play another part of the file, press **Sound**: the first minute of it is drawn there from end to end, with the part that is played marked. Drag that part along, or either end of it, or press where it is to begin; hold **Shift** to go finely. The arrow keys move it a hundredth of a second at a time, a thousandth with **Shift**, and where it begins and how long it is can be typed: double-click either. It is played once you let go, and each part you try is one step to undo. Only the part is kept in your project. When you open the project again on the same computer, the file is read from where it was, so you can still take another part of it; if it has been moved, changed or thrown away, the sound plays as before and you choose the file again to have it drawn.

To look closer at the file, turn the wheel over it, or press **+**; **-** goes back out, and **Shift** with the wheel goes along it. With the keyboard on the part, **+**, **-** and **0** do the same, 0 showing all of it.

To try the other sounds in the same folder, press the arrows at **In its folder**. They play the one before or after this one, by name, and each is one step to undo. A file that turns out to be no sound is said to be, and the next press goes past it.

From then on it is bolted to every key's core. A core switched on off centre jumps, and the jump strikes the sound: up to twenty-four overtones are found in it, and each rings at the key, as loud as it was and for as long as it did. The hum is turned down beside it, and is what is left as the sound dies.

![A gong on the iron](images/gong.png)

How hard it is struck is how far off centre the flux starts. **Inrush** sets that: at 100% each key strikes as hard as it can, and at nothing, with no Memory, hardly anything is struck and there is only the hum. **Memory** makes the same key strike hard one time and softly the next, by how you let it go. **Fill** and **Touch** set how loud both are. **Release** lets the sound die with the hum. The plates are shaken as they were, so **Loose** rattles under a gong as it does under a hum; turn it down to hear the sound by itself.

![The same in the light theme](images/gong-light.png)

The **Own** pill at the foot takes the sound out of the way and puts it back. It is switched on for you when you bring a sound in, and if Inrush stands under 50% it is turned up to 90%, so that you hear what you let go of; one undo takes back all of it. With no sound in, Own does nothing. A note already sounding goes on as it was struck.

Press **Sound** to see it closer, with its note and how long it is; to choose a file; to take it out; or to have one of the six that come with Inrush: Glass, Gong, Wood, String, Voice and Snare. The sound that is played is kept in your project, and in a preset you save, so the file can be moved or thrown away. A preset made with no sound leaves the one you have where it is. **A** and **B** can each have their own.

Five of the presets bring a sound with them: **Gong on the mains**, **Glasses left humming**, **Blocks with a grudge**, **A choir over the substation** and **Snare with its wires loose**.

## The settings

### The core

**Fill** is how full a key's core runs once its note has settled, played hard. Below about 80% the settled hum is nearly pure; past it the hum itself buzzes, since the core is full at the top of every swing.

**Inrush** is how near the worst moment each key is switched on. At 100% it is switched on as its voltage crosses nought, and the flux starts a whole swing off centre; at nothing it is switched on at the voltage's peak, the flux starts in the middle, and a note is its hum from the first moment. The further off centre, the louder the growl an octave under the note, and the more of it reaches past full.

**Settle** is how long the flux takes to drift back to the middle, which is how long the growl lasts. While the core is driven past full it comes back far faster, as a real winding's current does, so a hard start loses its buzz quickly and its growl more slowly.

**Memory** is how much a key's core keeps of where its last note was cut off. A core let go at the top of a swing is left magnetised one way, at the foot the other, and the next note on that key starts from there: one way it adds to the inrush, the other it takes from it. So with Memory up, the same key played twice can start with a roar or with hardly any. At nothing every note on a key starts alike.

![Inrush held](images/held.png)

![Inrush held, dark](images/held-dark.png)

![Memory: the same key, each start a little different](images/memory.png)

![Memory, in the light theme](images/memory-light.png)

### The keys

**Touch** is how much how hard a key is played changes how full its core runs. At nothing every note runs at Fill; at all of it a soft note runs a tenth as full, quiet and pure, and a hard one at Fill.

**Release** is how long a winding's voltage takes to fall away once its key is let go. The sustain pedal holds notes until it is lifted.

**Output** is the level of the whole instrument.

### The plates

**Stack** is the pitch the stack of plates rings at: the harmonics of the hum nearest it ring out, and notes above it are a little duller.

**Decay** is how long the plates ring on once moved, to fall 60 dB.

**Loose** is how loose the plates are: the gap a loose plate crosses before it rattles on its neighbour. A little and they buzz softly on almost anything; more and only the hardest starts throw them, and they strike hard.

**Ring** is how long the sound you bring in rings, against how long it did: at 100% as long, at 50% half as long, and up to four times. None rings longer than ten seconds. It does nothing to the plates.

**Own** strikes the sound you bring in. See [Striking a sound](#striking-a-sound).

![The plates](images/plates.png)

### Quality

**Oversampling** and **When rendering**, in Settings, set the rate the cores run at. The stretch is a curve squared, and at a higher rate what it adds does not fold back into hearing. Auto chooses the rate from the settings alone, as the hardest start on the highest key would need it, so a note that is sounding is never moved to another rate by what is played. A render at Best runs at the highest rate, and a render at As playing is what was heard.

**Filters**, in Settings beside them, is for playing through Inrush live. **In step**, where it starts, is Inrush as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Inrush adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 6% of a core at 48 kHz, where Light takes 2%, and 10% at 96 kHz and 25% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Bypass** is the power button.

## What it cannot do

Both sides of the stereo field get the same sound. There is one stack of plates for every key and one sound at a time, with no filter, envelope or effect past what the iron and the plates do, and nothing modulates a setting. The core is nickel, which holds straight and then turns; it has no hysteresis of its own, so what a key keeps is set by Memory and not by the iron's loop. A note's pitch is its key's exactly: the iron does not bend it. Of a sound, only what rings is played: the hit it began with, and breath and hiss, are left out, so a snare loses its slap and a voice its words. The hum does not keep it ringing.

## Troubleshooting

**It is quiet.** Turn Output up. A settled hum is far under its start; that is the instrument.

**No growl.** Turn Inrush up, or Memory down: a key left magnetised the other way takes from the inrush.

**Every start sounds the same.** Turn Memory up, and play the same key again.

**It buzzes all the time.** Turn Fill or Loose down.

**I pressed Own and nothing changed.** There is no sound in it yet. The foot says **Sound None**: let go of a file on the window, or press it and take one of the six.

**My sound is hardly there.** Turn Inrush up, since that is what strikes it, or Loose down.

![Plates, dark](images/plates-dark.png)

## Sending

Any DAP plugin that listens to a sidechain can listen to Inrush, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Inrush from the list. Picking it there also works on its own: Inrush is then switched on for you.

What you hear from Inrush is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% all that Inrush plays, and less of it as it comes down. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Inrush". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Inrush's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Inrush start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Inrush alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Inrush's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Inrush stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Inrush in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Inrush starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Inrush alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Inrush's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Inrush needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
