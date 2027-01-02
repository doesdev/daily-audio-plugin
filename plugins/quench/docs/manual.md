# Quench

Quench is an instrument in which every note is a valve oscillator: a tank tuned to the key, kept ringing by a valve. Each time the swing drives the valve's grid past a point, the grid draws current and charges the small capacitor that feeds it. That charge pushes the valve toward cutoff, and a resistor, the leak, lets it drain away again.

Held gently, that is how a valve oscillator keeps its own level, and the note sounds steady. Pushed, the grid charges faster than the tank can follow: the valve is driven past cutoff, the note dies, the charge leaks back, and the note builds again out of the valve's own hiss. Radio engineers call it squegging, short for self-quenching. In Quench it is the instrument: each note pulses by itself, at a rate no clock sets, a little differently each time it builds.

Every note is two such oscillators, one for each side. Their leaks can be set apart, so their pulses drift out of step and walk between the speakers, and their capacitors can be tied together, so they quench as one.

![The editor at its defaults, with a note being played](images/editor.png)

## Getting started

Put Quench on an instrument track and hold a note. At the defaults it quenches about six times a second. Then:

- Turn **Leak** down until the note holds steady; up, and it quenches more slowly, with longer silences between.
- Turn **Regeneration** up for faster, harder pulses; down, toward 100%, for a note that only just holds itself up.
- Play harder: with **Touch** up, a harder key quenches sooner.
- Hold a chord: every note keeps its own time.

### The picture

The dark glass shows the loop a held note runs, worked out from the settings for A below middle C. Across is how deep the grid's capacitor is charged; up is how loud the tank swings, in decibels, down to the valve's hiss.

- The **dashed line** is how a struck note gets going: it swings out, and the charge builds as it does.
- The **solid line** is where it settles. A note that holds steady ends at a **point**. A note that quenches goes round a **loop**: it builds along the top while the grid charges, falls once the charge is too deep for the valve to keep it going, sits at the bottom while the charge leaks back, and builds again once it is back.
- The **dotted line** is **the edge**: a valve resting with a deeper charge than this gives a small swing less than it takes, so a note there dies, and a note to its left grows.
- Above it, what the loop comes to: how many times a second the note quenches, or that it holds steady.
- The **strip** underneath is the swing over the first three seconds, the settled part in ink.
- While you play, **dots** show the loudest note being played: where it has been lately, small, and where it is now, large.

![Leak at 5 ms: the note holds steady](images/steady.png)

The loop leaves out Touch, and the valve's Bloom, Feedback, Sag and Glow. How often the sound quenches is held to what the picture says by a test.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it: the loop for Regeneration, Leak, Charge and Ring, and the edge for Regeneration and the valve.

![Leak being dragged, in the light theme](images/held.png)

![Regeneration being dragged](images/held-dark.png)

You can also drag on the glass itself: across for Leak, up for Regeneration.

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. **Balance** and **Output** rest in the middle of their ranges, so their lines fill from their defaults.

The settings are on three tabs, **Quench**, **Playing** and **Sides**; each tab's small bars show its settings even while another is open. The foot of the sheet says what the control under the pointer does.

![The controls, with the pointer over Charge](images/controls.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone.

At the far right of the top row is **On**. Press it to silence Quench: it fades out in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

### Comparing and undoing

Undo and redo are the arrows in the top row (or Ctrl+Z and Ctrl+Shift+Z). **A** and **B** hold two settings of the whole plugin: make a change, press the other letter to hear where you were, and press back. Both are saved with your project, and so are the steps back.

### Presets

The menu at the top left of the glass holds Quench's own presets and your own. Pointing at one plays it until you move away; clicking it loads it, as one step you can undo.

- **Quench**: the defaults, about six pulses a second.
- **Motorboat**: a short leak and a hard push, quick and buzzing, about ten a second.
- **Held steady**: a leak too short to quench; a plain valve tone.
- **Walking sides**: the two sides untied and their leaks far apart, so the pulses walk from one speaker to the other.
- **Slow triode**: a triode, a long leak and a slow tank, played harder for faster pulses.

![Motorboat, in the light theme](images/motorboat.png)

![Slow triode](images/triode.png)

### Size, density and theme

The editor fills its window at any size and shape. The density button in the top row trades the size of the numbers for room on the glass.

![Dense: smaller numbers, more glass](images/dense.png)

![Roomy, in the light theme](images/roomy.png)

The theme button switches the sheet between light and dark; the glass is dark in both.

![The light theme](images/light.png)

## The settings

### Quench

**Regeneration** is how hard the tank drives the valve's grid, from 50 to 400%. At 100% the valve gives back exactly what the tank loses: below it a note is struck and rings away, above it a note holds itself up. Well above it the grid charges hard, and the note quenches.

**Leak** is how long the grid's charge takes to drain, from 1 ms to 2 s. Short, and the charge follows the note closely and steadies it. Long, and the charge outlasts the note: it quenches, and the longer the leak the longer it waits before it builds again.

**Charge** is how fast the grid charges its capacitor once the swing drives it past where it starts to draw, from 0.2 to 50 ms. Fast charging overshoots and quenches; slow charging smooths the note into a steady one.

**Ring** is how long the tank rings on its own, from 3 to 300 ms, to fall 60 dB. A short ring follows the valve quickly, which is what lets a note quench; a long one is a purer, slower tank. Every tank is tuned at least so sharply that it rings two of its own swings, so below about 20 ms the middle and low keys sound alike.

### Playing

**Touch** is how much a harder key adds to Regeneration, from 0 to 100%. At 100% a key at full velocity drives the valve half as hard again: played harder, a note quenches sooner and faster. At 0% velocity sets only the level.

**Release** is how fast the valve lets go once the key is let go, from 0.05 to 3 s. Then the tank rings out on its own.

**Output** sets the level after everything else, from -24 to +24 dB.

**Bypass** silences Quench. It is the On button at the right of the top row, and the one your host's bypass works.

Quench has no **Mix** and no **Match**: an instrument has no sound coming in to blend with or to match its level to.

Each note is kept in tune as it plays: a tank this loosely tuned is pulled flat by the grid's charge, so each one trims itself to its key from the swings it has just made, listening only to swings clear of the hiss. A note that has quenched keeps the trim it had.

### Sides

**Spread** is how much longer the right side's leak is than the left's, from 0 to 100%; at 100% half as long again. The two sides then quench at different rates and drift in and out of step.

**Tie** is how much the two sides share one capacitor, from 0 to 100%. At 100% they are one capacitor and quench together whatever the Spread, and the note stays in the middle. At 0% each keeps its own time. Both sides hear the one hiss, so with Spread and Tie at 0% they are the same note.

![The Sides tab, untied and spread, listening to the sides alone](images/sides.png)

**Listen** is the three buttons on the glass above the meters. **Both**, **Mid** and **Side** choose what you hear: everything, the middle alone, or the sides alone, which is the part of the pulses that walks.

**Balance** weighs the two halves, from -100 to 100%. Below 0% the sides are turned down, above it the middle; neither is ever turned up.

### Stereo

Under the Listen buttons a line shows how alike the left and the right are, from -1 to +1, with the number beside it, measured over the last third of a second. At +1 both sides carry the same sound; near 0 they have little in common; below 0 they work against each other, and the dot and the number turn red. It is only read. Under it **Leans** says which side is louder and by how much, over the same third of a second: L 2.0 is the left by 2 dB. The ends of its line are 12 dB, and the number goes on past them.

The round button before the line opens the Stereo sheet. Its picture draws left against right, turned so that a sound in the middle stands upright and a sound on the sides alone lies flat. Beside it are **Alike**, the peak levels of the **Middle** and the **Sides**, and **Mono**, which plays the middle alone.

![The Stereo sheet](images/stereo.png)

**Sides from** keeps bass in the middle. Below the frequency you set, anywhere up to 20 kHz, the sides are taken away and the middle is left at its full level. At its lowest it reads Off and does nothing at all. Four more things are beside it in the Stereo sheet. **Sides slope** is how fast the sides fall away: 12 dB an octave, 24, or 48, and the steeper it is the less bass is left on them below that pitch and the less is taken from what is just above it. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number.

### The tube window

**Tube**, at the foot of the sheet, opens a window on the valve that keeps every note going. Every plugin of ours with a valve in it has this same window. A dot on the Tube button means something in there has been moved, **At rest** puts it all back, and **Done** closes it.

![The tube window, with its characters open](images/tube.png)

**Character** is a list of settings of the whole window, each after a kind of valve stage. Choosing one sets everything in the window in one step, which one undo takes back.

**Stage** is how the valve is wired, and its three buttons are also at the foot of the sheet. **Pentode**, where it rests, is even either side. **Triode** is lopsided and cuts off sharply on the way down, so its notes fall silent more abruptly. **Strapped** is between. Every stage can quench.

**Bias** is where on its curve the valve rests, from -100 to 100%, which in Quench also moves where its grid starts to draw: a valve biased down needs a bigger swing to charge.

**Grid** is how suddenly the top half of the curve gives out, from 0 to 100%. Higher is harder and brighter.

**Bloom** is the kit's own grid charge on top of Quench's, from 0 to 100%: a little more held back after each swell.

**Feedback** is how much the stage holds itself straight, from 0 to 100%.

**Sag** is how far a held loud note eases back, from 0 to 100%, as a valve's supply droops under load.

**Glow** is how high the harmonics the valve adds sit, from 0 to 100%.

### Quality

The valve adds harmonics, and a hard-driven one more than an ordinary sample rate can carry; the highest would fold back down as tones that were never played. Quench runs each oscillator at a higher rate inside where there is room, loop and all, so it is the same oscillator at every rate. Two settings say how, in Settings (the button with two sliders).

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto: it follows how far up its curve each valve is driven and spends only what would be heard.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters and a more exact valve. **As playing** uses the Oversampling setting, and the rest are a rate by hand.

**Filters**, in Settings beside them, is for playing through Quench live. **In step**, where it starts, is Quench as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Quench adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 19% of a core at 48 kHz, where Light takes 2%, and 32% at 96 kHz; at 192 kHz a block of it can take longer than the block lasts, so it may crackle there. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

![Quality, in Settings](images/quality.png)

The oversampler makes Quench a fixed few samples late, which it tells your host.

## Troubleshooting

**A note just holds steady.** Leak is too short or Regeneration too low for this note: the picture says "holds steady". Lengthen Leak, or raise Regeneration or Touch. Low keys have slower tanks and need a longer leak to quench.

**A note dies and never comes back.** Regeneration is under 100%, or Bias has the valve so far down that the hiss cannot start it. Raise Regeneration.

**The pulses are all in the middle.** Tie is high. Bring it down and raise Spread.

**Notes cost more than expected.** Each note runs two valves, and at Auto each may run at several times the rate. Eight notes can sound at once; a ninth takes the quietest.

**The sustain pedal does nothing.** Some hosts do not pass controllers to a VST3 plugin yet. The CLAP version hears it.

## Sending

Any DAP plugin that listens to a sidechain can listen to Quench, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Quench from the list. Picking it there also works on its own: Quench is then switched on for you.

What you hear from Quench is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% all that Quench plays, and less of it as it comes down. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Quench". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Quench's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Quench start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Quench alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Quench's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Quench stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Quench in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Quench starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Quench alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Quench's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Quench needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. From then on, moving the setting in any of them moves it in all, in its own units. Links are saved with your project. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
