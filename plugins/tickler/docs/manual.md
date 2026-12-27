# Tickler

A valve tuned to one note, which chokes itself and builds again a few times a second, and which your track tickles. A tank rings at the pitch Tickler is tuned to and a valve keeps it going, pushed so hard that its grid charges and cuts it off; the charge leaks away and the tone builds again. Your track goes into that tank, so each build starts from whatever of the track is at that pitch. The more the track plays the note, the sooner each pulse comes; play it loud enough and the tank never quite lets go, and the pulsing smooths into a held tone. The same loudness at any other pitch leaves the pulse at its own pace. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a bass line, a riff or a voice that keeps coming back to one note. Set **Tuned to** to that note, in Hz (A is 110 or 220, D is 147, E is 82 or 165). Play, and listen to the pulse quicken on the note and slow off it. **Mix** sets how much of the pulsing tone is heard beside the track; it starts at half.

How it works is old radio: a superregenerative receiver, Armstrong's of 1922, which hears a station by how soon a self-quenching valve builds up from it. Here the station is one note of your track, and the quenching is what you hear.

### The picture

Above, the track's spectrum, dashed, with the tank's tuning drawn into it as a peak: narrow with a long Ring, broad with a short one. Its pitch is written under it. Whatever of the track lies under the peak is what the tank hears.

Below, the last four seconds on one line of time. The columns are the tank's pulses, and the dashed line over them is how much of the track was at the tank's pitch. When the dashed line rises the columns close up. The words say how often it has been building lately, or that it is not pulsing, when the track holds it up or there is nothing coming in.

![The light theme](images/light.png)

![Held up by its note](images/held.png)

Drag the picture across for the pitch it is tuned to and up for Regeneration; hold Shift for fine. Holding a setting turns the part of the picture it shapes purple.

![Tuned to, held](images/tuning.png)

### Setting things

Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The settings are on three tabs, Tank, Grid and Sides; each tab's small chart shows where its values stand.

![The dense layout](images/dense.png)

## The settings

**Tuned to** is the pitch the tank rings at, from 40 Hz to 2 kHz. The more of the track there is at this pitch, the sooner each pulse comes. The tone you hear is this pitch.

**Regeneration** is how hard the tank drives the valve's grid, from 50 to 800%. Under 100% the valve cannot keep the tank going: it only rings with the track, a tuned resonance that never pulses on its own. A little over 100% and it would hold a steady tone. Well over, where it starts at 500%, the grid charges faster than the tank can follow and the tone chokes and builds again.

**Ring** is how long the tank rings on its own, from 3 to 300 ms. Longer is a narrower tuning, which hears only the note itself, and pulses that swell more slowly.

**Mix** is how much of what comes out is the tank; the track it is mixed with waits as long as the tank is late.

![The Grid tab, with Leak held](images/grid.png)

**Leak** is how long the grid's charge takes to leak away, from 5 ms to 2 s. It is the pulses' own pace, before the track hurries them: longer is slower.

**Charge** is how fast the grid charges once the swing drives it past where it conducts, from 0.2 to 50 ms. Short, and each pulse is cut off sharply; long, and it fades.

**Quench** is what cuts each pulse off. **Its own**, where it starts, is the grid's charge, at a pace of its own that the track hurries. The rest are a clock: the valve is cut off and let go again so many times a second, and each time the tone builds afresh out of what is in the tank. When the pulses come is then the clock's and how loud each gets is the track's. **Timed** is as often as **Rounds** says, from once in two seconds to 60 times a second; **1/4** to **1/32** are notes of your song's tempo, a T for triplets, and while the song plays a pulse begins on each note wherever you start from. If your host tells no tempo, Rounds sets the pace.

With a clock, **Regeneration** is how keenly Tickler listens. At 500% the tone builds up fully every round from almost nothing, a steady tremolo. At 150% it hardly gets anywhere before the round is over unless the note is there: a tone at its pitch 40 dB down makes a pulse at least 20 dB louder than one as loud two octaves up, and nothing at its pitch makes none. A short **Leak**, 10 ms or so, lets each pulse start clean of the last.

![In time with the song](images/timed.png)

**Spread** is how much longer the right side's leak is than the left's, up to half again: their pulses drift apart. By a clock it is also how much later the right side's round comes, up to half a round, so at 100% the pulses go from side to side.

**Tie** is how much the two sides share one grid capacitor. Tied, they choke and build as one and the pulse sits in the middle; untied, each goes on its own and the pulses walk between the sides.

### The tube window

**Tube**, at the foot of the sheet, opens a window on the valve that keeps the tank going. Every plugin of ours with a valve in it has this same window. A dot on the Tube button means something in there has been moved, **At rest** puts it all back, and **Done** closes it.

![The tube window](images/tube.png)

**Character** is a list of settings of the whole window, each after a kind of valve stage. Choosing one sets everything in the window in one step, which one undo takes back.

**Stage** is how the valve is wired, and its three buttons are also at the foot of the sheet. **Pentode**, where it rests, is even either side. **Triode** is lopsided and cuts off sharply, so the pulses end more abruptly. **Strapped** is between.

**Bias** is where on its curve the valve rests, from -100 to 100%, which also moves where its grid starts to draw: a valve biased down needs a bigger swing to charge, and pulses more slowly.

**Grid** is how suddenly the top half of the curve gives out, from 0 to 100%. Higher is harder and brighter.

**Bloom** is the kit's own grid charge on top of Tickler's, from 0 to 100%: a little more held back after each swell.

**Feedback** is how much the stage holds itself straight, from 0 to 100%.

**Sag** is how far a held loud swing eases back, from 0 to 100%, as a valve's supply droops under load.

**Glow** is how high the harmonics the valve adds sit, from 0 to 100%.

### Levels and quality

**Input** and **Output** are the knob of two rings beside the meters, and **Link levels** ties them so that pushing the input harder does not make it louder. Input is how much of the track reaches the tank: more, and the note hurries the pulse more and holds it up sooner. **Match**, the two bars on the header, holds how loud it goes out to how loud it came in. **Bypass** is the power button.

**Oversampling** and **When rendering**, in Settings, set the rate the valve runs at. **Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times; Auto follows how far up its curve the valve is driven. **When rendering** is what an export to a file gets: **Best** is 16 times with finer filters and a more exact valve, **As playing** uses the Oversampling setting.

**Filters**, in Settings beside them, is for playing through Tickler live. **In step**, where it starts, is Tickler as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Tickler adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 11% of a core at 48 kHz, where Light takes under 1%, and 22% at 96 kHz and 43% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

The oversampler makes Tickler a fixed few samples late, which it tells your host. The output never goes past 18 dB over full scale.

When the track stops, the valve is let go after half a second and cools over half a second more, so a silent track leaves no pulse running on its own.

## What it cannot do

The track hurries the pulse, but not by a great deal: from nothing at its pitch to the note 30 dB under full scale, the pulses come about half again as often. What changes most is that a loud note holds the tank up. It hears one pitch, set by hand: it does not follow the notes played, and it has no tempo sync. The two sides tied all the way go together a little less than tied part of the way, which is not yet understood.

## Troubleshooting

**It never pulses.** Regeneration is under 100%, or the track is loud enough at the tank's pitch to hold it up. Raise Regeneration, or lower Input.

**The pulse does not change with the track.** The track has little at the tank's pitch. Set Tuned to the note it plays most, or raise Input.

**It just holds a tone.** The track is loud at the tank's pitch. Lower Input, or move Tuned to a little off the note.

**The pulses are too fast or too slow.** Leak sets their own pace: longer is slower.

## Sending

Any DAP plugin that listens to a sidechain can listen to Tickler, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Tickler from the list. Picking it there also works on its own: Tickler is then switched on for you.

What you hear from Tickler is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Tickler makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Tickler". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Tickler's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Tickler start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Tickler alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Tickler's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Tickler stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Tickler in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Tickler starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Tickler alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Tickler's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Tickler needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
