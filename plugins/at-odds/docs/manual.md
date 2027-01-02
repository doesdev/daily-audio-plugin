# At Odds

At Odds puts the partials of a sound that rub against each other on opposite sides of the stereo field, and leaves those that rub with nothing in the middle. It listens for the single pitches a sound is made of, and weighs every pair of them by how roughly the two beat, as an ear hears it: two a semitone apart in the middle of the piano rub their most, and a fifth, an octave or two far apart not at all. Each partial that rubs goes out from the middle as far as its roughest pair asks, on the side away from what it rubs with, so a cluster's notes go left, right, left, right, and the beating two partials would make in one ear is split between two. What agrees stays where it was. In mono the sound is exactly as it came in.

![The editor at its defaults](images/editor.png)

## Getting started

Put At Odds on something that holds harmony with some grit in it: a pad or an organ playing clusters and seconds, a choir or a section a little out of tune with itself, a detuned synth, a piano with its upper partials crowding, guitar chords with added seconds. It works on mono as well as stereo. Listen on headphones or two speakers and play a sweet chord, then a sour one: the sour one opens out and the sweet one stays put. Turn **Apart** up for more, and **From** down to let gentler rubs part too.

It does nothing to a single pure tone, nor to a fifth or an octave, and little to a sound with no clear partials, such as drums. It is about 178 ms late at 48 kHz as it opens, or 89 ms with the shorter **Frame**, which your host makes up for in a mix but which you will notice if you play through it.

### The picture

The glass shows the stereo field from left to right, with the dashed line for the middle, and pitch up the side, over as much of it as the partials take, so those that lie close stand apart. Each partial it hears is a short bar where it has been put, as long as it is loud. One that rubs with nothing is drawn in the softer tone on the middle. Each pair that rubs is tied by a cord, pulled across the middle as far as the two have been put apart. The cord shakes as fast as the two beat, once for every five beats a second, and the harder they rub the wider it shakes. Over the picture it says how many pairs are at odds and how much of the middle has gone to the sides.

With no sound playing, a cluster at A4 is drawn (A, B flat and B, with D under them and the A an octave up) parted as your settings would part it, so you can see what Apart, From and To will do before you play.

![A cluster of four notes heard: each pair that rubs tied by its cord](images/heard.png)

![The same in the light theme](images/heard-light.png)

![A minor second an octave over a low E: the upper partials that clash part, the low E stays](images/second.png)

The picture is also a control. Drag it across for **Apart**; double-click it to put Apart back.

![Apart being dragged: the partials that are out and their cords turn purple](images/held.png)

### Setting things

The settings are on three tabs. **Partials** has how far apart and the Mix; **Rub** has how rough a pair must be to part, and how fast a partial goes out and comes back; and **Output** has the balance of middle and sides, the guard for bass and the level. Each tab's small chart shows where its settings stand. **Frame** is at the foot of the sheet, whichever tab is open.

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\At Odds\Presets`. At Odds comes with five: A cluster pulled apart; Only what is sour; Voices out of tune, either side; Guitar chords, quick to part; and Pads that open slowly.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Partials

**Apart** is how far apart two partials that rub as much as **To** are put, from 0 to 100%. At 100% one is hard left and the other hard right. A pair that rubs less, between From and To, is put less far. At 0% nothing moves and the sound is as it came in.

### Rub

**From** is how roughly a pair must beat before its partials start to part, from 0 to 100%. 100% is two partials as loud as each other at the spacing where two partials rub most: about 26 Hz apart at A4, 36 Hz at 1 kHz and 18 Hz low in the bass. Partials further apart or closer than that rub less, and a fifth or an octave hardly at all. The quieter of a pair counts for less, by the root of how much quieter it is, and so does a pair far quieter than the loudest partial of the moment, so the faint upper partials of a bright chord, which crowd together, are not taken for what is sour in it. Starts at 15%.

**To** is how roughly a pair must beat to be put all the way to **Apart**. Between From and To a partial goes out in proportion. Starts at 60%. With To at or under From, anything that reaches From goes all the way.

![From held at 0%: even the fifth and the octave in the picture are tied to the cluster](images/held-light.png)

**Rise** is how quickly a partial goes out to its side once it starts to rub, from 5 ms to 1 second. **Fall** is how quickly it comes back to the middle once it rubs with nothing, from 10 ms to 4 seconds. A long Fall lets a clash that has resolved drift back in.

Which side a partial goes to is chosen once, as it leaves the middle: away from whatever it rubs with that is out on a side already, and with nothing out yet, the lower of a pair to the left. It keeps that side for as long as it is out, so a held note does not jump across when the chord under it changes; it comes back to the middle first.

![The Rub tab](images/rub.png)

**Frame** is how long a stretch of the sound the partials are read from. The longer it is, the closer two partials may lie and still be told apart, and the later everything is:

| Frame | Late at 48 kHz | A semitone apart, down to |
| --- | --- | --- |
| 85 ms | 89 ms | about 300 Hz |
| 170 ms, where it starts | 178 ms | about 150 Hz |

Take the shorter one for a quick part up high. Moving it tells your host the new delay, so expect a short gap in the sound.

### How partials are found

At Odds looks at the middle of the sound about a sixth of a second at a time, or half that by **Frame**, four times in each look's length. In each look it finds up to 32 of the loudest peaks of the spectrum under 6 kHz, and weighs every pair of them by Plomp and Levelt's curve of how rough two tones are by how far apart they are, in the fit Sethares gave it, which is the same ear the other DAP plugins that hear roughness use. Each partial's bins are then moved to the side it stands on, the more the nearer a bin is to the partial's top; what lies between the partials, and everything over 6 kHz, is left where it was. At 88.2 kHz and over, what is read and what is moved are worked at half the rate or less, which changes nothing under 6 kHz; the sound itself never goes through that.

Some things follow from that:

- Two partials closer together than the look can tell apart are heard as one and stay in the middle: at the long Frame, a semitone under about 150 Hz.
- Nothing over 6 kHz moves: the hiss of cymbals and breath rubs too, and would go everywhere.
- The first look over a hard start or stop spreads over many pitches, so a sound that starts or stops with a click moves a little of itself for a moment.
- A sound whose partials are all far apart (a lone note, a fifth, an open octave) is left as it came in.

### Mid and side

**Listen** is the three buttons on the glass above the meters. **Both**, **Mid** and **Side** choose what you hear: everything, the middle alone, or the sides alone. **Mid** is what one speaker plays, and is the sound as it came in; **Side** is the partials that have been put apart, with whatever the sound had on its sides already. They are for listening while you work and come in without a click. Set it back to Both before you print, since it is a setting like any other and your host saves it.

**Balance**, on the Output tab, weighs the middle against the sides in what comes out. Towards the middle it turns the sides down, until at one end there is nothing but the middle; towards the sides it turns the middle down. It never turns anything up.

### Stereo

Under the Listen buttons a line shows how alike the left and the right are, from -1 at its left end to +1 at its right, with the number beside it, measured over the last third of a second. At +1 both sides carry the same sound. Near 0 they have little in common, which is a wide sound. Below 0 the two sides are working against each other: the dot and the number turn red, and what you hear will thin out or vanish on a single speaker. The line shows nothing while nothing plays, and it is only read. Under it **Leans** says which side is louder and by how much, over the same third of a second: L 2.0 is the left by 2 dB. The ends of its line are 12 dB, and the number goes on past them.

The round button before the line opens the Stereo sheet. Its picture draws left against right, turned so that a sound in the middle stands upright and a sound on the sides alone lies flat. It is drawn to fill the square however quiet the sound is, so it shows a shape and not a level. It remembers the last second: what is playing now is bright, and behind it, fainter the older, is where the sound has just been. A faint line is round all it has done since you opened the sheet. A sample that clipped is drawn in red. Beside it are **Alike** and **Leans**, the same numbers as on the glass, and the peak levels of the **Middle** and the **Sides**. **Mono** plays the middle alone, which is exactly what one speaker would play. It is the Mid button on the glass by another name, and like it is saved with the project.

The small button beside Done gives the sheet the whole window, and with the room it shows more. Under the picture, **Dots** and **Fan** choose how it is drawn: every sample a dot, which shows the shape of the sound, or a ray for each direction, as long as the sound reaches that way, which is quicker to read. **Alike, the last ten seconds** draws the number against time, newest at the right, and fills in red wherever it went under 0, so a moment out of phase is still there to see after it has passed. **Leans** beside it is which side was the louder over the same ten seconds, the left over the middle and the right under it. **On the sides, by pitch** shows how much of the sound is on the sides from 20 Hz to 20 kHz: nothing at the bottom, all of it at the top. The line on it is **Sides from**. Press or drag anywhere along the strip to put it there, under the bass you can see on the sides. While it is at work, a dashed line shows how much was there before it, so what lies between the two lines is what it takes. Under the strip, in five bands from low to high, is how alike the two sides are, red under nought, and which of them is the louder and by how many dB. The fainter pair under those is the furthest that band went in the last ten seconds. Drag a line between two bands to move where they part, and double-click it to put them back.

**Sides from**, on the Output tab and in the Stereo sheet, keeps bass in the middle. Below the frequency you set, anywhere up to 20 kHz, the sides are taken away and the middle is left at its full level, so a bass note's low end stays in the centre wherever its partials have been put, as a club system or a cutting lathe needs. At its lowest it reads Off and does nothing at all. Four more things are beside it in the Stereo sheet. **Sides slope** is how fast the sides fall away: 12 dB an octave, 24, or 48, and the steeper it is the less bass is left on them below that pitch and the less is taken from what is just above it. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number. It works on what comes out, after everything else. With it on, Mix at 0% no longer gives back the dry sound sample for sample: the middle is turned in phase to stay in step with the filtered sides, which is not heard on its own.

![The Output tab](images/output.png)

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: the middle of the range parted fully and the bass and the top less, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it.

Only what At Odds changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency** to what there already is (178 ms at 48 kHz as it opens), and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no more than there is, turn Linear phase off.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with three bands](images/mix-bands.png)

### Output

**Mix** blends the parted sound with the sound that came in, from 0 to 100%. The middle is the same in both, so it is a second way to set how far everything goes.

**Output** sets the level after everything else, from -24 to +12 dB.

**In** and **Out** on the glass show the peak level before and after.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in. Putting a partial to one side makes it louder there and quieter on the other, which together comes to a little more (up to 3 dB for a partial at one end); Match takes that back. It works before Output, and moves over a few tenths of a second, so it never pumps.

## Troubleshooting

**Nothing moves.** Look at the glass: if it says there is no sound, nothing is reaching the plugin; if it says nothing rubs, the partials it hears are far enough apart to agree. Lower **From**, or choose the longer **Frame** so that close partials low down can be told apart.

**Too much moves.** A bright sound crowds its upper partials together, and they rub. Raise **From**, or use **Mix by band** to keep the top in the middle.

**The bass wanders off centre.** Turn **Sides from** up to keep the low end in the middle.

**It flickers on a quick part.** Lengthen **Fall**, so a partial that rubs for a moment drifts back rather than jumping.

## Sending

Any DAP plugin that listens to a sidechain can listen to At Odds, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick At Odds from the list. Picking it there also works on its own: At Odds is then switched on for you.

What you hear from At Odds is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what At Odds makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, At Odds". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by At Odds's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new At Odds start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for At Odds alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under At Odds's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how At Odds stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each At Odds in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as At Odds starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for At Odds alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among At Odds's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. At Odds needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
