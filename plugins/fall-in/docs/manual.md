# Fall In

Fall In is an instrument whose struck notes tune themselves as they ring. Each key strikes a body: a bar, a bowl, a drumhead or a stiff wire. Like real ones, these ring with overtones that lie between the harmonics of the note, which is what makes a bell clang and a drum thud rather than sing.

From the moment of the strike, each overtone is pulled towards the harmonic of the note nearest it, and the pull grows over **Settle**. An overtone near its harmonic is caught early; one further off holds out longer, sliding towards its place and snapping onto it once the pull is strong enough. One too far off for the pull is never caught: it is drawn nearer and goes on beating beside its harmonic. So a note begins as a clang and falls into a tone, one overtone at a time.

The rule each overtone follows is the one that pulls one clock into step with another, known to engineers as Adler's and to physicists as the one-sided form of Kuramoto's. It is not a fade from one sound to another: every overtone is caught at its own moment.

The overtones not yet caught stand apart to the left and right, and each comes to the middle as it is caught. The clang is on the sides, and the tone in the middle; in mono you hear the tone and its tuning alone.

![The editor at its defaults, a note struck almost a second ago](images/editor.png)

What is struck can also be a sound of your own: see [Striking a sound](#striking-a-sound).

## Getting started

Put Fall In on an instrument track and play a note, then hold it and listen. At the defaults a bowl is struck, and over about three seconds two of its overtones are pulled onto harmonics while a third never quite gets there. Then:

- Turn **Pull** to 100% and every overtone is caught in the end; turn it down and more of them go on beating.
- Turn **Settle** down for a note that is in tune almost at once; up, for one that takes its time.
- Play softly, then hard: with **Hold** up, a harder strike holds out longer before it falls in.
- Try each **Body**: a bar's overtones are far apart and far from the harmonics; a drumhead's are many and close together; a wire's lie sharp, more so the higher they are.

### The picture

The dark glass shows each overtone of the body, one lane each, the highest at the top. The number beside a lane is the harmonic it is pulled to, and the **dashed line** through the middle of the lane is that harmonic: up from it is sharp of it, down is flat, half a note each way. Across is time, from the strike.

- The **open circle** at the left is where the body puts the overtone, before any pull.
- The **solid line** is its path, worked out from the settings by the same rule the sound follows. It bends towards the harmonic as the pull grows and lands on it with a **tick**. On the right of the lane it says when, or that it is **never caught**.
- While you play, a **thin line** across the lanes is the last note struck, as long since as it is, and a **dot** in each lane is where that overtone is now, larger the louder it is.
- Under the picture it says what was struck and how many overtones are caught.

The paths are drawn for the strike you last played, or a fairly firm one before you have played. How far an overtone is heard from its harmonic and when it is caught are held to the picture by a test.

![Just struck: every dot still where the body put it](images/struck.png)

![Settled, in the light theme: the line of the last note is past the last tick](images/settled.png)

Each body looks different on the glass. A bar has three overtones under the ninth harmonic, each far from it; a drumhead has many, several to a harmonic, and the glass shows its lowest eight; a wire's start close and lie further sharp the higher they are.

![A bar, pulled to the full over three seconds](images/bar.png)

![A drumhead, in the light theme](images/drum.png)

![A wire, pulled only part of the way: two of its overtones are never caught](images/wire.png)

### Striking a sound

Let go of a sound file anywhere on the window, or press **Sound** at the foot to choose one. WAV, AIFF, FLAC, MP3, Ogg and M4A files can be read. It plays up to a second and a half, from where the sound starts.

To play another part of the file, press **Sound**: the first minute of it is drawn there from end to end, with the part that is played marked. Drag that part along, or either end of it, or press where it is to begin; hold **Shift** to go finely. The arrow keys move it a hundredth of a second at a time, a thousandth with **Shift**, and where it begins and how long it is can be typed: double-click either. It is played once you let go, and each part you try is one step to undo. Only the part is kept in your project. When you open the project again on the same computer, the file is read from where it was, so you can still take another part of it; if it has been moved, changed or thrown away, the sound plays as before and you choose the file again to have it drawn.

To look closer at the file, turn the wheel over it, or press **+**; **-** goes back out, and **Shift** with the wheel goes along it. With the keyboard on the part, **+**, **-** and **0** do the same, 0 showing all of it.

To try the other sounds in the same folder, press the arrows at **In its folder**. They play the one before or after this one, by name, and each is one step to undo. A file that turns out to be no sound is said to be, and the next press goes past it.

From then on a key strikes that sound in place of the body. The twelve overtones heard most in it are found, and each starts where it was in the sound, tuned to the key, as loud as it was and dying as soon as it did. Then they are pulled onto the harmonics by the same rule as any other. A gong, a pan lid, a glass or a bell is the most fun, since its overtones have the furthest to go. A string or a voice is nearly in tune from the start, and mostly just rings.

The **Own** pill at the foot goes between the two: on, a key strikes your sound; off, or with a body pressed, it strikes the body. It is switched on for you when you bring a sound in. With no sound in, it does nothing.

![A gong brought in, two and a half seconds after it was struck](images/gong.png)

![The same in the light theme](images/gong-light.png)

The picture draws its overtones as it does a body's. Several can share a harmonic. One below the note is pulled up to the note itself.

**Bright** and **Damp** at their defaults leave the sound's own balance and rings alone, at a middling strike. Above and below them they do to it what they do to a body. **Decay** is how long the main note rings, whatever it was in the file.

Press **Sound** to see it closer, with its note and how long it is; to choose a file; to take it out; or to have one of the six that come with Fall In: Glass, Gong, Wood, String, Voice and Snare. The sound that is played is kept in your project, and in a preset you save, so the file can be moved or thrown away. A preset made with no sound leaves the one you have where it is. Bringing a sound in is one step to undo, and **A** and **B** can each have their own.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it: the paths for Pull, Settle and Hold, and the starting circles for Body and Own. While you hold **Pull**, a band about each harmonic shows how far it reaches: an overtone that starts inside its band will be caught.

![Pull being dragged: the band each harmonic catches within](images/reach.png)

![The same in the light theme](images/reach-light.png)

You can also drag on the glass itself: across for Settle, up for Pull.

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. **Balance** and **Output** rest in the middle of their ranges, so their lines fill from their defaults.

The settings are on three tabs, **Pull**, **Ring** and **Level**; each tab's small bars show its settings even while another is open. The foot of the sheet says what the control under the pointer does.

![The Ring tab, in the light theme](images/ring.png)

![The Level tab](images/level.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone.

At the far right of the top row is **On**, the plugin's **Bypass**. Press it to silence Fall In: it fades out in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

### Comparing and undoing

Undo and redo are the arrows in the top row (or Ctrl+Z and Ctrl+Shift+Z). **A** and **B** hold two settings of the whole plugin: make a change, press the other letter to hear where you were, and press back. Both are saved with your project, and so are the steps back.

### Presets

The menu at the top left of the glass holds Fall In's own presets and your own. Pointing at one plays it until you move away; clicking it loads it, as one step you can undo.

- **A bowl falls in**: the defaults.
- **Bar into a tone**: a bar pulled all the way over three seconds; a long, low clang that turns into an organ-like tone.
- **Drumhead finds its note**: a bright drumhead caught in under a second, a thud with a pitch.
- **Half-caught wire**: a wire pulled less than half way, so its upper overtones never settle and stand wide.
- **Hard strikes hold out**: a quick settle that a hard strike stretches to four times as long.
- **Wide while it settles**: a slow pull with the strays all the way out, so each note starts wide and narrows.
- **Never quite in**: a bar whose far overtones are only drawn nearer, beating for as long as it rings.
- **Quick and in tune**: caught at once; a plain, short struck tone.

These three bring a sound with them:

- **Gong comes to order**: a gong whose overtones fall in one after another over nine seconds, wide until they do.
- **Glass, a hair out**: a struck glass with a pull that catches some of its overtones and leaves two beating.
- **Blocks that find a note**: a wood block that is in tune before it has died.

![Hard strikes hold out, in the light theme](images/hard.png)

### Size, density and theme

The editor fills its window at any size and shape. The density button in the top row trades the size of the numbers for room on the glass.

![Dense, in the light theme: smaller numbers, more glass](images/dense.png)

The theme button switches the sheet between light and dark; the glass is dark in both.

![The light theme](images/light.png)

![With nothing played yet, the paths are drawn for a fairly firm strike](images/resting.png)

## The settings

### Pull

**Pull** is how far off its harmonic an overtone can be and still be caught, from 0 to 100%. At 100% it reaches half way to the next harmonic, so every overtone is caught in the end. At 0% nothing is pulled and the body rings as it is.

**Settle** is how long the pull takes to grow to its full strength after a strike, from 10 ms to 10 s. An overtone a quarter of the way to its next harmonic, with Pull at 100%, is caught half way through Settle.

**Hold** is how much longer a harder strike holds out, from 0 to 100%. At 100%, a strike at full force takes four times as long as Settle to be pulled in full; a soft one hardly longer than Settle.

**Strays** is how far to the sides the overtones not yet caught stand, from 0 to 100%. Each overtone stands to one side or the other by turns, the note itself in the middle, and comes to the middle as it is caught. Strays never changes what is heard in mono. At 0% the instrument is mono.

### Ring

**Bright** is how much of the upper overtones a strike rings with, from 0 to 100%. A harder strike rings brighter than this, a softer one duller.

**Decay** is how long the note itself rings, to 60 dB down, from 0.2 to 30 s.

**Damp** is how much sooner the upper overtones die than the note, from 0 to 100%. At 0% every overtone rings as long as the note.

**Release** is how long a note takes to die once it is let go, from 20 ms to 5 s. The sustain pedal holds notes as a piano's does.

### Strike

**Own** strikes the sound you bring in, in place of the body. See [Striking a sound](#striking-a-sound).

**Body** is what a key strikes, at the foot of the sheet:

- **Bar**: a bar free at both ends, as a glockenspiel's. Its overtones are far apart: under the ninth harmonic, near the third, the fifth and the ninth.
- **Bowl**: a ring bending, as a bowl or a bell's rim. Near the third, the fifth and the ninth, and the fifth too far off to be caught at the default Pull.
- **Drum**: a round drumhead. Many overtones close together, several to each of the second, third and fourth harmonics, which, once caught, sound as one.
- **Wire**: a stiff wire, as a piano's string, only far stiffer. Its lowest overtones lie just sharp of their harmonics, and each one up lies further sharp, so that the higher ones are drawn to harmonics other than their own.

A note keeps the body it was struck with; a change is heard from the next strike.

### Level

**Balance** weighs the middle against the sides, from -100 to 100%. Below 0% the sides are turned down, above it the middle; neither is ever turned up.

**Output** is the level of everything, from -24 to +24 dB.

**Listen** is the three buttons on the glass above the meters. **Both**, **Mid** and **Side** choose what you hear: everything, the middle alone, or the sides alone, which is what has not yet been caught.

The meters beside them are the peak levels of the **Mid** and the **Side**.

### Stereo

Under the Listen buttons a line shows how alike the left and the right are, from -1 to +1, with the number beside it, measured over the last third of a second. It is only read. The round button before it opens the Stereo sheet, which draws left against right and has the levels of the middle and the sides. Under it **Leans** says which side is louder and by how much, over the same third of a second: L 2.0 is the left by 2 dB. The ends of its line are 12 dB, and the number goes on past them.

**Sides from** keeps bass in the middle. Below the frequency you set, anywhere up to 20 kHz, the sides are taken away and the middle is left at its full level. At its lowest it reads Off and does nothing at all. Four more things are beside it in the Stereo sheet. **Sides slope** is how fast the sides fall away: 12 dB an octave, 24, or 48, and the steeper it is the less bass is left on them below that pitch and the less is taken from what is just above it. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number.

## Troubleshooting

**Nothing seems to change as a note rings.** Pull is at 0%, or Settle is so short that the note is in tune almost from the strike. Raise Settle to a second or two to hear it fall in.

**An overtone beats for ever.** It starts too far from its harmonic for Pull. Raise Pull, or choose that sound on purpose.

**High notes are plainer than low ones.** Overtones above the top of what the sample rate can carry are left out, so the highest notes have fewer of them.

**The sustain pedal does nothing.** Some hosts do not pass controllers to a VST3 plugin yet. The CLAP version hears it.

**Notes cost more than expected.** Each note is twelve overtones, each worked out at every sample. Twelve notes can sound at once; a thirteenth takes the quietest.

## Sending

Any DAP plugin that listens to a sidechain can listen to Fall In, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Fall In from the list. Picking it there also works on its own: Fall In is then switched on for you.

What you hear from Fall In is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% all that Fall In plays, and less of it as it comes down. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Fall In". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Fall In's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Fall In start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Fall In alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Fall In's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Fall In stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Fall In in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Fall In starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Fall In alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Fall In's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Fall In needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. From then on, moving the setting in any of them moves it in all, in its own units. Links are saved with your project. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
