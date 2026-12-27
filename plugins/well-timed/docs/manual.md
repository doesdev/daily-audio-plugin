# Well Timed

An instrument whose chords beat in time with your song. Two notes that are nearly in tune swell and sink together, where an overtone of one lies close beside an overtone of the other. A piano tuner counts those swells. On an ordinary keyboard they go at whatever pace the chord happens to have; here each note is moved by a few cents as you play it, so that the swells land on the beat. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Play your song, or set its tempo, and hold a chord of two notes or more. The lowest note stands where you played it. Each note above it is moved a little and swells against it every eighth. Play a key late and it still swells with the rest.

Then try these:

- Set **Beats** to 1/4, and then to 1/8T for triplets.
- Set **Beats** to Nearest. Each interval takes the note value closest to what it was doing already, so the chord is hardly moved and each note has a pace of its own.
- Set **Each above** to Double and **Beats** to 1/2, and hold four notes: halves, quarters, eighths, sixteenths.
- Turn **Apart** up to 100%. The left swells on the beat and the right between the beats.
- Hold one key with **Second string** at 100%.

Sixteen notes sound at once; past that the quietest gives way, one already let go before one still held. The sustain pedal holds notes as your fingers would.

### The picture

Across the glass are four beats of your song, and the upright line is where the song is now. Each interval you hold has a row, the highest at the top. The solid shape is its swells: over the line is the left side, under it the right. The dashed line is how the same two keys would have swelled in equal temperament, starting together on the first beat. It shows how fast they would go, and not where in their turn they would really be.

On the left of a row is the note, the note it beats against, and which overtones meet: "3 to 2" is the third of the lower beside the second of the upper. The dot fills as the row swells. On the right is how often it swells, and how far the note was moved to do it, in cents (hundredths of a semitone). Six rows are shown, the lowest six.

![Nearest: each interval at a pace of its own, and hardly
moved](images/nearest.png)

![Each above at Double: halves, quarters, eighths and
sixteenths](images/climbing.png)

![Apart at 100%: the two sides take turns](images/turns.png)

![Triplets, each note against the one below it](images/below.png)

![One key and its second string](images/alone.png)

![Waiting to be played](images/resting.png)

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![Reach being dragged](images/held.png)

![The same in the light theme](images/held-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

The settings are on three tabs, **Beating**, **Sound** and **Level**; each tab's small bars show its settings even while another is open. What the notes are tuned against is at the foot of them all, and beside it is what the control under the pointer does.

![The Sound tab](images/sound.png)

![The Level tab, in the dark theme](images/level.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone.

At the far right of the top row is **On**. Press it to silence Well Timed: it fades out in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

### Comparing and undoing

Undo and redo are the arrows in the top row (or Ctrl+Z and Ctrl+Shift+Z). **A** and **B** hold two settings of the whole plugin: make a change, press the other letter to hear where you were, and press back. Both are saved with your project, and so are the steps back.

### Presets

The menu at the top left of the glass holds Well Timed's own presets and your own. Pointing at one plays it until you move away; clicking it loads it, as one step you can undo.

- **Eighths in the chord**: the defaults.
- **Hardly moved**: Nearest, with a slow start: a pad.
- **Left, right, left**: quarters that cross from side to side.
- **Off the beat**: quarters that swell halfway between the beats.
- **Each twice as fast**: four paces in one chord.
- **Triplets from note to note**: each note against the one below.
- **One key is enough**: the second string at its fullest, for lines.
- **Slow drone**: one swell in four beats, with a long start and end.

### Size, density and theme

The editor fills its window at any size and shape. The density button in the top row trades the size of the numbers for room on the glass.

![Dense: smaller numbers, more glass](images/dense.png)

The theme button switches the sheet between light and dark; the glass is dark in both.

![The light theme](images/light.png)

## The settings

### Beating

**Beats** is how often each interval swells, from once in four beats (1/1) to sixteenth triplets (1/16T). A T is a triplet. **Nearest** gives each interval the note value nearest to what it does by itself, up to 1/32.

**Each above** is how the notes further up compare. **Same**: all alike. **Double**: each note swells twice as often as the one before it. **Half**: half as often. **3 for 2**: three times for every two of the one before. Where the next step would pass thirty-two in four beats, or not come out whole, the notes from there up stay as the last one was. It changes nothing at Nearest.

**Against** is which note each is tuned against. **The bass** is the lowest note you hold. **The note below** is the next one down, so each is tuned to its neighbour; the notes then swell in time with their neighbours, and not always with the bass. Two notes more than two octaves apart may have no overtone low enough to meet at, and then the note is tuned to the one below it, or left as it was played.

**Reach** is how far a note may be moved, from 2 to 50 cents. A low note has to move further than a high one to swell as often. If what you asked for needs more than Reach allows, that note swells half as often, and half again, until it fits. If nothing fits, it takes the nearest whole number of swells in four beats to what it was doing, and low notes may then be moved a little past Reach to stay in time.

**Lands** is where in its turn each swell is loudest, from -50 to 50%. At 0 it is on the beat. At 50 it is halfway to the next one, and at -25 a quarter of a turn early.

### Sound

**Meet** is how far the overtones that beat are brought out over the rest of each note, from 0 to 100%. At 0% the beating is as faint as it is in any chord. At 100% it is most of what you hear.

**Second string** adds another string to every key, from 0 to 100% as loud as the first. It is tuned sharp of it so that the two beat in time, and one note alone then has a rhythm. It follows Beats (eighths at Nearest), Reach and Lands.

**Tone** is how bright a note is, from 0 to 100%. At 0% it is nearly a pure tone.

**Apart** is how much later the right side swells than the left, from 0 to 100%. At 100% they take turns. The left is always where Lands puts it. In mono the two sides are added: the more Apart, the later and shallower the swells are there, and at 100% the overtones that beat against another note stand still.

### Level

**Attack** is how long a note takes to come up, from 2 ms to 5 seconds.

**Release** is how long a note takes to fade by 60 dB once you let it go, from 20 ms to 10 seconds. It goes on beating in time as it does.

**Output** sets the level after everything else, from -24 to +24 dB.

**Bypass** silences Well Timed. It is the On button at the right of the top row.

Well Timed has no **Mix** and no **Match**: an instrument has no sound coming in to blend with or to match.

## Troubleshooting

**The beating is slower than I set.** Reach is in the way. The row says how often each note swells; turn Reach up, or play higher.

**It sounds out of tune.** Some of that is the idea: to beat, a note must be a little out. Set Beats to Nearest, or turn Reach down.

**I do not hear any rhythm.** Turn Meet up, and Tone a little. Check that two keys are held, or that Second string is up.

**The swells drift after I move the song's position.** They walk back to the beat over a second or so, by bending each note up to 12 cents, so that nothing clicks.

**It is not on the beat while the host is stopped.** A stopped host has no beat to be on. The swells keep the host's tempo, or 120 BPM if it gives none, from wherever they were.

**My song is not in four.** The picture and the counts are in four beats whatever the time signature. Quarters, eighths and their triplets land on every beat all the same.

**The sustain pedal does nothing.** Some hosts do not pass controllers to a VST3 yet (`docs/kit.md` in the source); the CLAP gets them.

**It costs more than expected.** Every note held or fading is summed: about 0.25% of a core a note at 48 kHz on the machine it was measured on. Shorten Release.

## Sending

Any DAP plugin that listens to a sidechain can listen to Well Timed, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Well Timed from the list. Picking it there also works on its own: Well Timed is then switched on for you.

What you hear from Well Timed is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% all that Well Timed plays, and less of it as it comes down. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Well Timed". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Well Timed's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Well Timed start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Well Timed alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Well Timed's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Well Timed stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Well Timed in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Well Timed starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Well Timed alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Well Timed's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Well Timed needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
