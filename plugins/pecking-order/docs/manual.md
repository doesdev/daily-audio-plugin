# Pecking Order

Pecking Order is an echo that lines your notes up before it answers. It keeps the last few notes you played, as they sounded, and measures each one. When the phrase is over it plays the same notes back in order: lowest to highest, dullest to brightest, softest to loudest or shortest to longest. They come back in the rhythm you played them in, fanned across the field from left to right. Nothing is shifted in pitch or stretched: every note is the sound you made.

![The editor, answering a line of plucks](images/editor.png)

## Getting started

Put Pecking Order on a track that plays one note at a time: a guitar line, a voice, a synth lead, a drum part. At its defaults every four notes make a phrase. As the fifth starts, the first four come back from the lowest to the highest, a little quieter, under what you play next. Stop early and after a little over a second it answers with what there is. Then:

- set **Notes** to how many make a phrase;
- press **Bright**, **Loud** or **Length** to line them up by something other than **Pitch**;
- turn **Direction** to Turn and **Repeats** up to 3 for a climb, a fall and a climb;
- on a beat, set Notes to 8 and **Keep** to 60%: the kicks come back first, then the snares, then the hats.

Play phrases that jump about: a tune that already climbs comes back as it was.

### The picture

The top row is the phrase last answered, as it was **played**: each note a dashed bar, where it fell, as long as it sounded and as high as it measures. The row under it is the same notes as they are **answered**, solid and in line. A thread joins each note to its new place, so the more the threads cross, the more the order has changed. The note sounding now is bright, and so is its thread.

Over each note coming back is what it measured: the name of its pitch or the middle of its spectrum, its level, or its length, by what the line is ordered by. Under it, next to **Across**, a dot shows where it stands from left to right.

Along the top are the order in words, and the notes heard so far of the next phrase, a dot filled for each.

![A beat lined up: kicks, snares, hats](images/drums.png)

![The same beat in the light theme](images/drums-light.png)

Until something has been played, the glass shows a phrase of its own, so you can see what the settings will do, and says so.

![At rest, a phrase shown](images/resting.png)

![At rest, in the light theme](images/resting-light.png)

Drag across the picture to set Fan, up and down to set Keep.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and the part of the picture it shapes turns purple with it.

![Notes being dragged](images/held.png)

![Fan being dragged, and the dots it moves](images/fan.png)

![The same in the light theme](images/fan-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one: `800` for Wait, say. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.


What the line is ordered by is always at the foot of the sheet. The other settings are on three tabs, **Order**, **Answer** and **Level**, each with a small chart of where its settings stand. The foot also says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone. With a number selected you can also just start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**. Press it to hear the sound without Pecking Order: it fades across in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

To put a setting on a knob of your own, right-click its number and choose **Learn a controller**, then move the knob. The setting shows the controller's number beside its name from then on, and your project remembers it. **Forget** in the same menu frees it, and Escape stops it waiting.

Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file you can copy to another machine. A dot beside the name means you have changed something since.

At the top right, the arrows undo and redo your changes (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings so you can hear which is better: B starts as a copy of A. The stacked bars step through three densities, Roomy, Regular and Dense, which trade the size of the numbers for room on the glass. The split disc switches between the dark and the light theme. The sun opens the settings (theme, density, how long a meter holds its peak, motion, fine drag), and the question mark turns help on: the foot of the sheet then also says each setting's range and where it rests. All of these are kept for every plugin of ours in the same host.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Order

**Order by** is what the notes are lined up by. It can be changed while a phrase is being answered, and the rest of the answer follows.

- **Pitch**: from the lowest note to the highest. Pitches from E2 to about G6 are read. A sound with none, such as a drum, and a note lower than E2 are placed by the middle of their spectrum, which puts a kick under a snare and a snare under a hat.
- **Bright**: from the dullest to the brightest, by the middle of the spectrum whatever the pitch.
- **Loud**: from the softest to the loudest, by each note's loudest moment.
- **Length**: from the shortest to the longest, by how long each sounded, not by how long it was until the next.

Two notes that measure the same stay as they were played.

**Direction** is **Up**, which starts with the lowest (or dullest, softest, shortest), **Down**, which starts at the other end, or **Turn**, which goes up in the first answer, down in the second and so on, so it needs Repeats at 2 or more to be heard.

**Notes** is how many notes make a phrase, from 2 to 8. The answer starts as the next note does, so on a steady part it lands on the beat.

**Wait** is how long after the last note started, with no new one, the phrase is answered with however many notes there are, from 200 to 4,000 ms. Set it longer than the longest gap inside your phrases. A phrase is never longer than eight seconds: past that it is answered with what there is.

**Sensitivity** is how small a hit counts as the start of a note, from 0 to 100%. A new note also starts when the pitch slides to another and stays there, so a voice or a legato lead is cut where its notes change. Vibrato is not a new note, nor is a filter opening on a pad, nor a leap of a whole octave with no hit in it: an octave is too easily one note heard two ways.

### Answer

![The Answer tab](images/answer.png)

**Rhythm** is when each note comes back.

- **Played**: on the phrase's own beats. The first in line takes the first note's place, and so on. A long note in a short place is cut to fit it.
- **Even**: the phrase's whole length shared out equally.
- **Own**: each note for as long as it sounded, one straight after another.

If a phrase ended because nothing more was played, its last place is as long as the others were on average.

**Keep** is how much of its place each note may fill before it is cut, from 5 to 100%. Low is short and dry. A note is never made longer than it was.

**Repeats** is how many times a phrase is answered, from 1 to 4. The next phrase is answered over it if it comes before the last is done.

**Fan** spreads the line across the field, from -100 to 100%. At 100% the lowest (or dullest, softest, shortest) comes back in the left side alone and the highest in the right alone, and those between stand between. At 0 every note comes back where it was. Under 0 the line is turned round. Where a note stands follows its place in line and not the Direction, so a line called from the top runs from right to left.

### Level

![The Level tab](images/level.png)

**First** is how loud the first answer is against the notes as they were played, from -36 to +6 dB.

**Fall** is how much quieter each answer is than the one before, from 0 to -24 dB.

**Mix** blends the sound alone with the sound and its answers. At 100% you hear your playing whole with the answers over it; at 0% your playing alone.

**Output** sets the level after everything else, from -24 to +12 dB.

**In** and **Out** on the glass show the peak level before and after. If the level going out goes over full scale, the last segment lights and stays lit until you click it, and beside **Out** is how many samples have clipped, put back by the same click: bring First or Output down.

**Bypass** passes the sound through unchanged. It is the On button at the top right, and your host's own bypass for the plugin: the two are the same setting.

**Match** holds how loud it goes out to how loud it came in, so that you are not fooled by the answers simply making it louder. It is the button with two bars beside On. It works on the level before Output, and it moves slowly, over a few tenths of a second, so it never pumps. It reaches at most 24 dB either way.

### Sidechain

**Sidechain**, at the foot of the sheet, lets another track do the cutting. Route that track to Pecking Order's sidechain input in your host (the second input, named Sidechain), then switch it on. Every hit on it starts a new note in this sound, and only its hits do: slides in pitch no longer count. The other track is never heard. A pad with no notes in it can be cut up by a drum loop and answered from its dullest piece to its brightest. With it on and nothing routed, nothing is cut and nothing comes back.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Pecking Order in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![A pad cut by a beat, dullest to brightest](images/pad.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: all of it in **Stereo**, its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the listening hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Pecking Order makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself or makes it late: it changes only where the notes are cut.


![What is followed, in its own sheet](images/follow.png)

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Pecking Order adds, the notes coming back, is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Latency

Pecking Order adds none: it looks only back. The first note of an answer comes 5 to 20 ms after the hit that set it off, which it cannot know of before it lands, or a little under a tenth of a second after a slide to a new pitch, and the rest fall on the phrase's beats to within a few milliseconds. A mix by band adds its own latency, as above.

## Troubleshooting

**Nothing comes back.** There may be no starts to hear: a pad that swells in and stays on one chord is one long note. Turn Sensitivity up, or cut it with a sidechain.

**It comes back as it was.** The phrase was already in order. Try Direction at Down, or another thing to order by.

**It answers in the middle of my phrase.** Wait is shorter than one of your gaps, or Notes is fewer than you play. Turn either up.

**One note is cut in two, or two are taken for one.** Turn Sensitivity down or up. Two hits within a twentieth of a second are one note.

**A chord is in the wrong place.** A chord has no one pitch, so it is placed by the pitch they all share, which can be well under the lowest, or by the middle of its spectrum. Bright or Loud may suit it better.

**It is muddy.** Everything you play comes back over what you play next. Lower First, or Keep, or use Mix by band to keep the answers out of the bass.

**It uses more memory than most.** It keeps the last forty seconds, so that a long phrase can be answered four times: about 15 MB at 48 kHz and 60 MB at 192 kHz.

## Sending

Any DAP plugin that listens to a sidechain can listen to Pecking Order, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Pecking Order from the list. Picking it there also works on its own: Pecking Order is then switched on for you.

What you hear from Pecking Order is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Pecking Order makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Pecking Order". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Pecking Order's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Pecking Order start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Pecking Order alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Pecking Order's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Pecking Order stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Pecking Order in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Pecking Order starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Pecking Order alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Pecking Order's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Pecking Order needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
