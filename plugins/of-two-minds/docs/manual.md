# Of Two Minds

Of Two Minds is an echo with two crowds of repeats, one on the left and one on the right, that can come to opposite minds about the same beat. Every voice of each crowd answers your sound once a beat, a little early or a little late, and once a beat each moves towards the others: pulled hard by its own crowd, faintly by the other, and hearing them all a little late. Two crowds alike in every way need not end alike. One side can close into a single clean repeat on the beat while the other stays out of step, its voices in bunches that swing towards each other and apart, swelling towards agreeing and falling away again. Which side agrees is not set by you or by chance: it is where the rule takes them. Every repeat is the sound you made, not shifted in pitch, and the same settings from the same start always go the same way.

![The editor: the right in step, the left of many minds](images/editor.png)

## Getting started

Put Of Two Minds on something with room between its sounds: a clap, a rim, a pluck, a short vocal phrase, a hat pattern. Give it twenty beats or so. At its defaults the two crowds of six begin apart, the left bunched near the beat and the right spread all round it, and within a few seconds one side claps back as one while the other keeps coming apart and half together. Then:

- turn **Across** to 100%: the two hear each other as hard as their own, and both close into one;
- turn Across down to 20%: each goes its own way, and each comes into step by itself;
- turn **Lag** down towards 80°: the voices hear each other more nearly on time, and the side out of step is drawn in;
- turn **Voices** down to 3 for a sparer texture, where the side out of step is three claps that wheel round each other;
- on the Beat tab, set **Tempo** to 1/8 to step with your project, and **Spread** up for a wider clatter.

### The picture

There is a dial for each crowd, the left's on the left. The mark at its top is the beat; each dot is a voice, standing where in the beat it claps, early to the left of the top and late to the right, a whole turn being Spread of a beat. Voices that clap together stand one inside another, so a crowd in step is a short line of dots at one place. The hand from the middle points to where the crowd as a whole is and is as long as it agrees. Under each dial is how far it agrees, as a share.

Under the dials is how agreed each side has been, the left upward and the right downward from the middle line, with the newest at the upright mark. Past that mark, dashed, is where the rule takes the two crowds from where they stand now, beat by beat, for the next 24 beats. A side in step runs flat along the edge; a side that breathes rises and falls.

Along the top it says in words which side claps as one.

![Both sides of one mind, with Across at 100%](images/one-mind.png)

![The same in the light theme](images/one-mind-light.png)

![Three a side: the left wheels, the right holds](images/three.png)

![The same in the dark theme](images/three-dark.png)

Drag across the picture to set Across, up and down to set Lag.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and the part of the picture it shapes turns purple with it.

![Across being dragged: the beats ahead turn purple](images/held.png)

![The same in the light theme](images/held-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one: `500` for Beat, say. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

The settings are on four tabs, **Crowds**, **Beat**, **Sound** and **Level**, each with a small chart of where its settings stand. The foot says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone. With a number selected you can also just start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**. Press it to hear the sound without Of Two Minds: it fades across in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

To put a setting on a knob of your own, right-click its number and choose **Learn a controller**, then move the knob. The setting shows the controller's number beside its name from then on, and your project remembers it. **Forget** in the same menu frees it, and Escape stops it waiting.

Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file you can copy to another machine. A dot beside the name means you have changed something since.

At the top right, the arrows undo and redo your changes (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings so you can hear which is better: B starts as a copy of A. The stacked bars step through three densities, Roomy, Regular and Dense, which trade the size of the numbers for room on the glass. The split disc switches between the dark and the light theme. The sun opens the settings (theme, density, how long a meter holds its peak, motion, fine drag), and the question mark turns help on: the foot of the sheet then also says each setting's range and where it rests. All of these are kept for every plugin of ours in the same host.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Crowds

**Voices** is how many echoes each side's crowd has, from 2 to 6. Each claps once a beat. Changing it starts both crowds again from where they begin.

**Pull** is how far each voice moves towards the others every beat, from 0 to 100%. At 0 nobody moves, and each crowd stays as it began. At 100% each moves as far as the rule says in one beat; lower, they take longer to get wherever they are going, and a split may not come at all.

**Across** is how hard each crowd hears the other against its own, from 0 to 100%. At 0 each hears only its own and comes into step by itself. At 100% the two are as one crowd and come into step together. Between, at about half and a little more, is where one side can agree while the other never does. The default, 60%, is in the middle of that.

**Lag** is how late the voices hear each other, as a share of a turn of the beat, from 0 to 90°. Heard on time, at 0, they always come into step. The nearer a quarter turn, 90°, the more each voice is pulled past where the others are and not onto it, and near it, from about 86° to 89°, is where the two sides part. At 90° nobody is drawn together.

### Beat

![The Beat tab](images/beat.png)

**Tempo** takes the beat from your host's tempo: 1/16, 1/8, 1/8 dotted, 1/4, 1/4 dotted or 1/2. A beat is never longer than two seconds or shorter than 60 ms. At **Free**, or in a host that tells no tempo, the beat is the one set by Beat.

**Beat** is how long it is from one round of claps to the next, from 60 to 1,500 ms, while Tempo is at Free. The crowds take one step every beat, so a shorter beat also gets them wherever they are going sooner.

**Repeats** is how many rounds of claps answer each sound, from 1 to 12. Each round is the crowds as they stand now: they move between beats, not between rounds.

**Spread** is how much of a beat a crowd out of step is spread over, from 0 to 100%. A whole turn of a dial is this much of a beat, so a voice half a turn off claps half of Spread early or late. At 0 every voice claps on the beat, whatever the crowds do.

### Sound

**Fall** is how much quieter each round is than the one before, from 0 to -12 dB.

**Tone** is where each round loses its top, from 500 to 20,000 Hz. Each round passes it once more than the last, so the echo grows duller as it goes. At the top it takes nothing.

**Width** is how far apart the two crowds stand, from 0 to 100%. At 100%, as it starts, the left crowd is on the left alone and the right on the right. At 0 both are in the middle, and you hear the two minds as one cloud.

### Level

![The Level tab](images/level.png)

**First** is how loud the first round is against the sound that set it off, from -36 to 0 dB. Each crowd is kept about as loud whether its claps are scattered or together. It cannot be exact for every sound: in step, a low note ends up some 5 dB louder than it began and a hiss that much quieter.

**Mix** blends the sound alone with the sound and its echoes. At 100% you hear your playing whole with the crowds over it; at 0% your playing alone.

**Output** sets the level after everything else, from -24 to +12 dB.

**In** and **Out** on the glass show the peak level before and after. If the level going out goes over full scale, the last segment lights and stays lit until you click it, and beside **Out** is how many samples have clipped, put back by the same click: bring First or Output down.

**Bypass** passes the sound through unchanged. It is the On button at the top right, and your host's own bypass for the plugin: the two are the same setting.

**Match** holds how loud it goes out to how loud it came in, so that you are not fooled by the echoes simply making it louder. It is the button with two bars beside On. It works on the level before Output, and it moves slowly, over a few tenths of a second, so it never pumps. It reaches at most 24 dB either way.

**Left agrees** and **Right agrees**, and **Left 1** to **Left 6** and **Right 1** to **Right 6**, are what the plugin tells the editor: how far each crowd agrees, and where in the beat each voice claps. A host may list them; they are read only.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Of Two Minds adds, the echoes, is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Latency

Of Two Minds adds none: the crowds answer after the sound. A mix by band adds its own latency, as above.

## Troubleshooting

**Both sides agree.** Across or Lag is outside where the two part: bring Across to between 50 and 70%, and Lag to between 86° and 89°. With Pull under 100% the split may take a long time, or not come.

**Neither side agrees.** Lag is at or very near 90°. Bring it down a degree or two.

**The same side agrees every time.** From the same start and the same settings the crowds always go the same way, as they should for a song to sound the same each time it plays. Change Voices, Across or Lag a little and the other side may be the one that holds. Changing Voices also starts them again.

**Nothing changes for the first few seconds.** The crowds move once a beat, and a split takes ten to forty beats to settle. A shorter Beat gets there sooner.

**It sounds hollow at moments.** Copies of one sound a few thousandths of a second apart cancel at some pitches, and the side out of step passes through that as its bunches swing close. A larger Spread keeps them further apart.

**It is muddy.** Twelve voices and twelve repeats is a lot of echoes. Lower First, or Tone, or use Mix by band to keep them out of the bass.

**Each beat changes with a short blur.** The claps cross from where they were to where they now are over about a thirtieth of a second, so that nothing clicks or bends in pitch.

**What it costs.** About half a percent of a core at 48 kHz, and a little over one at 96 kHz, measured on the machine it was made on.

**It uses more memory than most.** It keeps the last 28 seconds, for the slowest beat and the most repeats: about 11 MB at 48 kHz and 43 MB at 192 kHz.

## Sending

Any DAP plugin that listens to a sidechain can listen to Of Two Minds, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Of Two Minds from the list. Picking it there also works on its own: Of Two Minds is then switched on for you.

What you hear from Of Two Minds is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Of Two Minds makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Of Two Minds". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Of Two Minds's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Of Two Minds start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Of Two Minds alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Of Two Minds's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Of Two Minds stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Of Two Minds in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Of Two Minds starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Of Two Minds alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Of Two Minds's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Of Two Minds needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
