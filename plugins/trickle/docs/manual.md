# Trickle

Trickle is a gate cut to the rhythm of a dripping tap, and the sound you play into it is the water. The louder you play, the more water runs into the tap; every drop that falls opens the gate, for longer the bigger the drop. With plenty of water the drops fall evenly and the sound is chopped on the beat. With less, the water left swinging at the tap after each drop decides when the next goes, and the cuts fall long, short, short, then in pairs, then never the same twice. Nobody draws the rhythm: it is what a leaking tap does with what you play, and it keeps your song's **Rate** on average whatever the flow.

![The editor, a pad swelling up through the tap](images/editor.png)

## Getting started

Put Trickle on a track that holds notes: a pad, a chord on keys, a held guitar, a vocal. At its defaults a drop falls every eighth note on average. Play it loud, over -12 dB, and the drops fall evenly; play it quietly, under -36 dB, and they fall unevenly; between the two the tap walks through its patterns. Then:

- set **Quiet** and **Loud** to where your part plays softest and hardest, so that its whole range walks the tap;
- turn **Louder is** to **Wilder** for the other way round: the harder you play, the wilder it drips;
- set **Open** for how long a drop holds the gate, and **Weight** for how much louder a big drop lets the sound through;
- on a pad, switch **Sidechain** on and route a drum part to it: the drums pour the water, and the pad is cut by the drops.

A part that holds one level all through drips one way all through. Trickle is heard best on a part that swells and falls back.

### The picture

On the right is the **tap**, and under it the drop hanging, drawn out as far as it is: it lets go at the bottom. Running away to the left are the last four seconds. At the top, between the two lines marked with Loud and Quiet, the dashed line is how loud the sound came in, and the solid line is the water that runs, which follows it over **Settle**. Under that, each drop as it fell stands over the opening of the gate it made: as long as the drop held it open, and as high as it let the sound through. The line under them is how far the gate stays open between drops, or the floor if it shuts.

Along the top is the pattern the last drops have made, in words: **Falling evenly**, **Long and short**, **Long, short, short** or **Never the same twice**, and under it which way round the tap is set.

![Played loud: the drops fall evenly](images/loud.png)

![The same in the light theme](images/loud-light.png)

![Wilder: loud, and never the same twice](images/wilder.png)

![The same in the light theme](images/wilder-light.png)

![A pad cut by the drops of a drum part on the sidechain](images/poured.png)

Until something has been played, the glass shows the tap with nothing run through it, and says so.

![At rest](images/resting.png)

![At rest, in the light theme](images/resting-light.png)

Drag across the picture to set Open, up and down to set Weight.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and the part of the picture it shapes turns purple with it.

![Open being dragged, and the openings it sets](images/held.png)

![The same in the light theme](images/held-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one: `120` for Open, say. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.


The **Rate** is always at the foot of the sheet. The other settings are on three tabs, **Water**, **Gate** and **Level**, each with a small chart of where its settings stand. The foot also says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone. With a number selected you can also just start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**. Press it to hear the sound without Trickle: it fades across in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

To put a setting on a knob of your own, right-click its number and choose **Learn a controller**, then move the knob. The setting shows the controller's number beside its name from then on, and your project remembers it. **Forget** in the same menu frees it, and Escape stops it waiting.

Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file you can copy to another machine. A dot beside the name means you have changed something since.

At the top right, the arrows undo and redo your changes (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings so you can hear which is better: B starts as a copy of A. The stacked bars step through three densities, Roomy, Regular and Dense, which trade the size of the numbers for room on the glass. The split disc switches between the dark and the light theme. The sun opens the settings (theme, density, how long a meter holds its peak, motion, fine drag), and the question mark turns help on: the foot of the sheet then also says each setting's range and where it rests. All of these are kept for every plugin of ours in the same host.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

**Rate** is how often a drop falls on average, in notes of your song's tempo: 1/4, 1/8, 1/8T, 1/16, 1/16T or 1/32. With no tempo from the host it takes 100 beats a minute. However the drops fall, as many fall in a bar on average; they are not held to the beat, so a pattern drifts against the bar.

### Water

**Louder is** says which way round the tap goes. **Steadier**: the louder the sound, the more water runs and the more evenly the drops fall. **Wilder**: the louder, the less water and the wilder the drops.

**Quiet** is the level at or under which the tap runs as it does for the quietest playing, from -72 to 0 dB, and **Loud** the level at or over which it runs as for the loudest, from -60 to 0 dB. Between them it walks through every pattern the tap has. The level is the peak of what is followed, read as it comes. If Loud is set under Quiet, the two are taken a decibel apart.

**Settle** is how long the water takes to follow a change in how loud it is played, from 0 to 4,000 ms. Short, and every accent moves the tap; long, and only the shape of a phrase does. A tap that is moved does not jump to its new pattern: the water left swinging carries over, so a change is heard taking a few drops.

### Gate

![The Gate tab](images/gate.png)

**Open** is how long a drop of the usual size holds the gate open, from 5 to 485 ms. A bigger drop holds it longer, a smaller one less: from a quarter as long to four times, and never past two seconds. Openings that run into each other are one.

**Edge** is how long the gate takes to open and to close, from 0.5 to 32.5 ms, so that a cut does not click.

**Closed** is how much of the sound is let through between drops, from -60 dB, which is nothing, to 0 dB, which is everything.

**Weight** is how much louder a big drop lets the sound through than a small one, from 0 to 100%. At 0 every drop opens the gate as far; at 100% a drop twice the usual size lets it through twice as loud, up to twice, and a small one as much quieter.

### Level

![The Level tab](images/level.png)

**Mix** blends the sound as it came with the sound cut by the drops. At 100% you hear only the cut sound.

**Output** sets the level after everything else, from -24 to +12 dB.

**In** and **Out** on the glass show the peak level before and after. If the level going out goes over full scale, the last segment lights and stays lit until you click it, and beside **Out** is how many samples have clipped, put back by the same click: bring Weight or Output down.

**Bypass** passes the sound through unchanged. It is the On button at the top right, and your host's own bypass for the plugin: the two are the same setting.

**Match** holds how loud it goes out to how loud it came in, so that a gate that is mostly shut is not simply quieter. It is the button with two bars beside On. It works on the level before Output, and it moves slowly, over a few tenths of a second, so it never pumps. It reaches at most 24 dB either way.

### Sidechain

**Sidechain**, at the foot of the sheet, lets another track be the water. Route that track to Trickle's sidechain input in your host (the second input, named Sidechain), then switch it on. How loud it is then runs the tap, and how loud this sound is plays no part; the other track is never heard. With it on and nothing routed, the tap runs as it does for the quietest playing.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Trickle in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: all of it in **Stereo**, its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the listening hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Trickle makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself or makes it late: it changes only how much water runs.


![What is followed, in its own sheet](images/follow.png)

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Trickle makes, the sound cut by the drops, is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Latency

Trickle adds none: it hears the level as it comes. It listens for a hundredth of a second before its first drop, so that the first drops already fall in the pattern of the level played. A mix by band adds its own latency, as above. It costs little: under 1% of a core at 48 kHz and under 2% at 96 kHz, measured.

## Troubleshooting

**It always drips the same way.** The part stays at one level, or its level is outside Quiet and Loud. Set the two to where it plays softest and hardest.

**It never falls evenly.** The part never reaches Loud. Bring Loud down, or Louder is to Wilder and play softly.

**It changes too slowly, or too often.** Settle is too long or too short.

**The cuts click.** Turn Edge up.

**It is too quiet.** A gate that is shut most of the time takes level away. Turn Match on, or Closed up, or Open longer.

## Sending

Any DAP plugin that listens to a sidechain can listen to Trickle, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Trickle from the list. Picking it there also works on its own: Trickle is then switched on for you.

What you hear from Trickle is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Trickle makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Trickle". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Trickle's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Trickle start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Trickle alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Trickle's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Trickle stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Trickle in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Trickle starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Trickle alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Trickle's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Trickle needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
