# Kindling

An instrument whose every key switches on the heater of its own valve. Each key is a valve oscillator: a tank tuned to the key, kept ringing by a valve, and a valve can only keep it ringing once its cathode is hot enough to give it current. So a cold key answers at once with the ping of its tank, waits while its cathode warms, and then its note builds out of the valve's hiss: thin and flattened at first, since a cathode not yet at its heat can give only so much, and round once it is warm. Let go, the heater is off, and the note lasts as long as the cathode stays warm enough, thinning to a buzz before it stops. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Play a note and hold it: a ping, a moment of nothing, and then the note comes up out of a hiss. Let it go and play it again straight away: it speaks at once, because its cathode is still warm. Leave it a few seconds and it is cold again. Hold a chord and listen to it come up slower than one key does: all the heaters hang on one supply, and each one on pulls the others down.

Eight notes sound at once; a ninth takes the quietest. Every key keeps its own heat whether it has a voice or not. The sound is the same on both sides.

### The picture

Time runs across, the last few seconds, with now at the right. Up and down is each key's heat, from cold at the foot. The dashed line is where the heater brings a key, and the line marked "holds" is the heat over which the valve can carry a note on its own. Each key is a thin line while it warms or cools under that line, and heavy while it is over it and its note sounds. A key sounding now is named at the right, with a filled dot while its note holds and an open one while it rings out; names that would sit on each other share a line.

Under them, in words: the newest key, whether it is warming or cooling, how hot it is, and the heat the valve holds a note up over.

![A chord joining one key on a sagging supply](images/chord.png)

![The same in the light theme](images/chord-light.png)

Above, one key is held and comes up over the line; then three more are held beside it. The supply sags, so the first is pulled back down a little and the three climb slower than it did.

![Waiting to be played](images/resting.png)

![Waiting, in the light theme](images/resting-light.png)

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it: the keys for Warm, Cool, Supply and Touch, the heater's line for Heater, and the line it holds over for Regeneration and the valve.

![Warm being dragged, in the light theme](images/held.png)

![The same in the dark theme](images/held-dark.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. Typing `x2`, `/2`, `++3` or `--3` works from what is there. **Output** rests in the middle of its range, so its line fills from its default.

The settings are on three tabs, **Heat**, **Valve** and **Keys**; each tab's small bars show its settings even while another is open. The foot of the sheet says what the control under the pointer does.

![The Valve tab, with the pointer over Plate](images/valve.png)

![The same in the dark theme](images/valve-dark.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone.

At the far right of the top row is **On**. Press it to silence Kindling: it fades out in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

### Comparing and undoing

Undo and redo are the arrows in the top row (or Ctrl+Z and Ctrl+Shift+Z). **A** and **B** hold two settings of the whole plugin: make a change, press the other letter to hear where you were, and press back. Both are saved with your project, and so are the steps back.

### Presets

The menu at the top left of the glass holds Kindling's own presets and your own. Pointing at one plays it until you move away; clicking it loads it, as one step you can undo.

- **Switched on**: the defaults.
- **Slow to warm, starved**: two seconds to warm, the heater run low and all of the valve's own current heard, so every note comes up buzzing and never quite opens out.
- **One supply for all**: a supply that sags hard and a touch that counts, so chords warm slowly and soft keys stay thin.
- **Lingers as it cools**: eight seconds to cool and a valve that holds at a low heat, so a note let go goes on, thinning, for seconds.
- **Run hot**: the heater over its rating and a quick warm, so notes come up almost at once and full.
- **Never quite warm**: the heater at about three quarters, so every note stays starved however long it is held.

### Size, density and theme

The editor fills its window at any size and shape. The density button in the top row trades the size of the numbers for room on the glass.

![Dense: smaller numbers, more glass](images/dense.png)

The theme button switches the sheet between light and dark; the glass is dark in both.

![The light theme](images/light.png)

## The settings

### Heat

**Heater** is how hot a held key's cathode gets, from 60 to 130% of its working heat. Under 100% a note never comes fully round and stays a little starved; low, with soft keys and a sagging supply, a note may not reach the line and not sound at all. Over 100% the valve is run hot: it holds a note sooner and gives more.

**Warm** is how long a cold cathode takes to come up to its heat once its key is held, from 0.05 to 8 seconds. A note starts sounding once the cathode passes the line the valve holds over, so a longer Warm is a later, slower start.

**Cool** is how long a cathode takes to cool once its key is let go, from 0.1 to 20 seconds. The note goes on while the cathode is over the line, starving as it falls, and a key played again before it is cold starts from what heat is left.

**Supply** is how much every other key held sags the one supply all the heaters share, from 0 to 100%. At 100% four keys held heat each to 70% of what one alone would reach, so a chord warms slower and less than a single note, and letting one key go gives the others back a little heat. At 0% every key is on its own.

### Valve

**Regeneration** is how hard the tank drives the valve, from 110 to 300%, as it is once the valve has its whole pull. Higher, and the valve holds a note up at a cooler heat: notes start sooner and last longer after they are let go. The line marked "holds" moves with it.

**Ring** is how long the tank rings on its own, from 5 to 300 ms. It is the ping every key answers with before its valve is warm, and how quickly a note dies once its cathode falls under the line.

**Plate** is how much of the valve's own current is heard beside the tank, from 0 to 100%. The tank takes most of the valve's harmonics out; the valve's own current has them all, and that is where the starving is heard: flattened tops while a key warms and when it is run low.

### Keys

**Touch** is how much less a softer key heats its cathode, from 0 to 100%. At 100% a key played at the softest reaches about two thirds of the heat of one played hardest, so a soft note held stays thin. At 0% every key heats alike. A harder key also strikes its tank harder and is louder.

**Output** sets the level after everything else, from -24 to +24 dB.

**Bypass** silences Kindling. It is the On button at the right of the top row.

Kindling has no **Mix** and no **Match**: an instrument has no sound coming in to blend with or to match.

### The tube window

**Tube**, at the foot of the sheet, opens a window on the valve every key has. Every plugin of ours with a valve in it has this same window. A dot on the Tube button means something in there has been moved, **At rest** puts it all back, and **Done** closes it.

**Character** is a list of settings of the whole window, each after a kind of valve stage. Choosing one sets everything in the window in one step, which one undo takes back.

**Stage** is how the valve is wired. **Pentode**, where it rests, is even either side. **Triode** is lopsided. **Strapped** is between. The stage changes the valve's slope where it rests, and so the heat it holds a note up over: the line on the glass moves with it.

**Bias** is where on its curve the valve rests, from -100 to 100%.

**Grid** is how suddenly the top half of the curve gives out, from 0 to 100%. Higher is harder and brighter.

**Bloom** is how much the grid holds back after a swell, from 0 to 100%.

**Feedback** is how much the stage holds itself straight, from 0 to 100%.

**Sag** is how far a held loud note eases back, from 0 to 100%, as a valve's plate supply droops under load. It is not the heaters' Supply.

**Glow** is how high the harmonics the valve adds sit, from 0 to 100%.

### Quality

The valve adds harmonics, and a hard-driven one more than an ordinary sample rate can carry. Kindling runs each key's valve at a higher rate inside where there is room, so it is the same oscillator at every rate. Two settings say how, in Settings (the button with two sliders).

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto: it follows how far up its curve each valve is driven and spends only what would be heard.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters and a more exact valve. **As playing** uses the Oversampling setting, and the rest are a rate by hand.

**Filters**, in Settings beside them, is for playing through Kindling live. **In step**, where it starts, is Kindling as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Kindling adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 16% of a core at 48 kHz, where Light takes 1%, and 31% at 96 kHz; at 192 kHz a block of it can take longer than the block lasts, so it may crackle there. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

The oversampler makes Kindling a fixed few samples late, which it tells your host; at Best a render is a few samples later than that.

## Troubleshooting

**A note never sounds, only a ping.** The heater does not bring the cathode over the line the valve holds over: on the glass the key climbs and stops under it. Raise Heater, Regeneration or (for soft keys) lower Touch, or hold fewer keys with Supply high.

**Notes start too late.** Shorten Warm, or raise Regeneration so the valve holds a note at a cooler heat.

**Notes go on too long after they are let go.** Shorten Cool, or lower Regeneration.

**It is quiet.** A single note sits about 20 dB under full scale, so that eight held hot stay under it. Raise Output.

**Notes cost more than expected.** Each sounding key runs a valve, and a key let go keeps running until its cathode falls under the line: about 0.7% of a core a note here. A long Cool keeps more notes running.

**The sustain pedal does nothing.** Some hosts do not pass controllers to a VST3 yet (`docs/kit.md` in the source); the CLAP gets them.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kindling, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kindling from the list. Picking it there also works on its own: Kindling is then switched on for you.

What you hear from Kindling is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% all that Kindling plays, and less of it as it comes down. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kindling". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Kindling's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kindling start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kindling alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kindling's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kindling stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kindling in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kindling starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kindling alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kindling's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kindling needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
