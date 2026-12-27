# Roshambo

An instrument on which a held chord plays itself. The notes you hold stand in a ring and play rock, paper, scissors: each can be beaten by the next one round and by no other. So whichever note is loudest is already losing to the one after it, none of them can win, and the lead goes round for as long as you hold the keys. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Hold a chord of three notes or more. You hear all of it as you strike it, then one note comes forward, gives way to the next one up, and so on round. Add a key and it takes its place in the ring; let one go and it fades, and the rest close up round it. If you let go of the note that leads, the one after it takes over at once.

Then try these:

- Move **Overlap**. At 0 one note leads at a time, with a long hold and a quick change. At 100% the notes melt through each other.
- Strike one key much harder than the rest and raise **Weight**. It holds its turn longer and comes to it sooner.
- Set **Rests** to 1 or 2. Silence joins the ring and takes turns of its own, so the chord becomes a figure with gaps in it.
- Hold one key alone with **Overtones** at 100%. The note stands, and its overtones take turns inside it.

Two notes take turns with each other. One note alone has nobody to lose to and simply sounds, unless there are rests beside it: then it comes and goes. Sixteen notes sound at once; past that the quietest gives way, one already let go before one still held. The sustain pedal keeps notes in the game as your fingers would.

### The picture

On the left is the ring. Each note you hold is a circle, the small arrows show the way round, and a circle fills as its note comes forward. Circles with a broken edge are rests. The small dot is where the notes pull it between them, and the line behind it is the path it took over the last four seconds. One note at a time, the path runs straight from corner to corner and the dot rests in each. The more the turns overlap, the more it cuts the corners.

The three arcs round the note that leads are its overtones' own game: the heavy one is the hand that leads inside it.

On the right are the same four seconds laid out, a row a note, each as thick as the note stood. Now is at the right. Under them it says who leads and who is next. The ring and the rows show the first twelve hands.

![One key struck harder, with Weight up: it holds its turn
longer](images/hard.png)

![All the Overlap there is: the path rounds its
corners](images/melting.png)

![Three notes and two rests](images/rests.png)

![One note alone, its overtones taking turns](images/alone.png)

![Waiting to be played](images/resting.png)

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![Overlap being dragged](images/held.png)

![The same in the light theme](images/held-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

The settings are on four tabs, **Turns**, **Notes**, **Overtones** and **Out**; each tab's small bars show its settings even while another is open. The order of the ring is at the foot of them all, and beside it is what the control under the pointer does.

![The Notes tab](images/notes.png)

![The Overtones tab, in the dark theme](images/sound.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone.

At the far right of the top row is **On**. Press it to silence Roshambo: it fades out in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

### Comparing and undoing

Undo and redo are the arrows in the top row (or Ctrl+Z and Ctrl+Shift+Z). **A** and **B** hold two settings of the whole plugin: make a change, press the other letter to hear where you were, and press back. Both are saved with your project, and so are the steps back.

### Presets

The menu at the top left of the glass holds Roshambo's own presets and your own. Pointing at one plays it until you move away; clicking it loads it, as one step you can undo.

- **Nobody wins**: the defaults.
- **Melting into each other**: slow turns, all the overlap there is, hardly any strike and the notes wide apart: a pad.
- **Eighths, one at a time**: a turn every eighth of the host's tempo, with nothing heard of a note outside its turn.
- **With two rests**: quick turns, two of them silent.
- **The hard key holds on**: a lot of Weight, so how you strike the chord is its rhythm.
- **One key is enough**: the overtones' game at its fullest, for lines and single held notes.
- **Nearly an organ**: the losers hardly drop, so the chord stands and only leans from note to note.

### Size, density and theme

The editor fills its window at any size and shape. The density button in the top row trades the size of the numbers for room on the glass.

![Dense: smaller numbers, more glass](images/dense.png)

The theme button switches the sheet between light and dark; the glass is dark in both.

![The light theme](images/light.png)

## The settings

### Turns

**Turn** is how long each note leads before the next overthrows it, from 60 ms to 8 seconds, when all the keys were struck alike. It is the same however many notes you hold, so a bigger chord takes longer to go round.

**Tempo** takes the turn from the host's tempo instead, from a sixteenth to a whole note of four beats. While the host plays, each turn is hurried or held back a little so that the lead changes on the beat. A chord struck off the beat takes a turn or two to get there, and with a lot of Weight the turns pull about the beat. **Free** uses Turn.

**Overlap** is how much of a turn is spent changing over, from 0 to 100%. Low, one note leads at a time. High, the next is well up before the last has gone.

**Rests** is how many hands silence has in the ring, from none to 4. They stand together after the last note, and each wins a turn as a note does.

**Order** is who beats whom. **Up**: each note is overthrown by the next one higher, and the highest by the lowest. **Down**: the other way. **As played**: by the one struck after it.

### Notes

**Weight** is how much a key struck harder than the others is stronger in the game, from 0 to 100%. It holds its turn longer and grows into it sooner. With a lot of it a soft key may be too weak ever to overthrow a hard one before it, and then the game stops there, with the hard note standing, until you let one of them go. At 0% a soft key is only quieter.

**Losers** is how far down a beaten note drops while it waits, from -60 to 0 dB. At 0 dB nothing drops and you hear the plain chord.

**Strike** is how much of a key is heard as you strike it, whoever's turn it is, from 0 to 100%. It dies away in about a second. At 0% a key joining a chord waits in silence for its turn.

**Release** is how long a note takes to fade by 60 dB once you let it go, from 20 ms to 10 seconds. It is out of the game from the moment you do.

### Overtones

**Overtones** is how far each note's overtones play the same game inside it, from 0 to 100%. They stand in three hands: the note itself with every third overtone above it, the octave with every third above that, and the octave and a fifth with the same. At 100% only the hand that leads is heard and the note seems to change pitch. At 0% the tone stands still.

**Inner turn** is how long each of the three hands leads, from 60 ms to 8 seconds. It is not tied to the host's tempo.

**Tone** is how bright a note is when it leads, from 0 to 100%. At 0% it is nearly a pure tone. A note is always duller while it loses, so it opens as it comes forward.

**Drift** is how far apart in pitch the overtones are on the two sides, from 0 to 30 cents (hundredths of a semitone). The note itself is the same on both, so the low end stays whole in mono.

### Out

**Width** is how far apart the notes stand from left to right, in the order they take turns, from 0 to 100%. At 100% the first is all on the left and the last all on the right, so the chord crosses as it goes round.

**Output** sets the level after everything else, from -24 to +24 dB.

**Bypass** silences Roshambo. It is the On button at the right of the top row.

Roshambo has no **Mix** and no **Match**: an instrument has no sound coming in to blend with or to match.

## Troubleshooting

**The chord just stands on one note.** Either Weight is high and the next key was struck much softer than the one that leads, or Losers is near 0 dB. Lower the first or the second.

**One note does not move.** That is how one note is: nobody beats it. Turn up Overtones, or set Rests to 1.

**The turns are not on the beat.** Set Tempo to a note, and play the host: while it is stopped there is no beat to fall on. Lower Weight if the keys were struck unevenly.

**A key I add is not heard until later.** Raise Strike.

**The sustain pedal does nothing.** Some hosts do not pass controllers to a VST3 yet (`docs/kit.md` in the source); the CLAP gets them.

**It costs more than expected.** Every note held or fading is summed: about 0.4% of a core a note at 48 kHz on the machine it was measured on, for low and bright notes. Shorten Release.

## Sending

Any DAP plugin that listens to a sidechain can listen to Roshambo, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Roshambo from the list. Picking it there also works on its own: Roshambo is then switched on for you.

What you hear from Roshambo is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% all that Roshambo plays, and less of it as it comes down. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Roshambo". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Roshambo's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Roshambo start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Roshambo alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Roshambo's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Roshambo stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Roshambo in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Roshambo starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Roshambo alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Roshambo's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Roshambo needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
