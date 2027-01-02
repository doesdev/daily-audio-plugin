# Elbow Room

Elbow Room is a widener that gives the notes room where they rub. As the sound plays it hears how rough the harmony is, the way your ear finds two close notes rough: how many of its partials lie near enough to each other to beat fast, and how strongly. The rougher it is, the wider the sound is put. A cluster, a minor second, a sour chord or two voices a little out of tune with each other open out across the speakers; a fifth, an octave or a lone note stay in the middle; and when the harmony resolves, the sound comes back in. Turned round, the sweet chords bloom wide and the sour ones close in. How loud the sound is plays no part. The width is made from the middle and put on the sides alone, so on one speaker, or summed to mono, you hear the sound exactly as it came in.

![The editor, with a made-up phrase drawn](images/editor.png)

## Getting started

Put Elbow Room on anything that plays more than one note at a time: a pad, a keyboard part, a strummed guitar, a choir, a string section, a bus of several of them. It works on a mono track as well as a stereo one; a mono sound is made wide.

Play the part. While the notes agree it stands at **Smooth**, the middle alone at first; as they rub, past **From**, it opens towards **Rough**, all the way once they rub as much as **To**. It follows the harmony over **Rise** and comes back over **Fall**. Listen on two speakers or headphones: the width is the effect.

### The picture

The dark glass shows the stereo field seen from above over the last few seconds, the oldest at the left. The line across the middle of the upper part is the middle of the field, and the edges marked Left and Right are its sides. Each moment stands on that line as far out towards both sides as it was put: soft where it stood at the narrower of Smooth and Rough, and solid where the harmony opened it. Two pairs of dashed rules cross the field at **Smooth** and **Rough**.

At the right of the field, after a thin upright line, is now. The partials sounding are laid along it by pitch, low to high, each a stroke about the middle as far out as the sound stands, shorter the quieter it is. Every pair of them that rubs is joined at the elbow: a line from the top of one up and over to the top of the other, and the same below. A lone note has none; a semitone is a row of them.

Under the field is how rough each moment read, a line that climbs as the notes rub, with **From** and **To** dashed across it. So a moment that opened can be seen to stand over From, and why. At the top left the glass says in words how rough the sound reads, and at the top right how wide it is now.

![The light theme: the glass stays dark](images/light.png)

With no sound playing, as here, the glass draws a phrase of its own to show what the settings do: a lone note, a cluster, a fifth and a semitone, each read as Elbow Room would read it and put as wide as the settings would put it, with the semitone's partials at the head. Once sound plays, it draws what it hears.

![Turned round: Smooth at 70% and Rough at 10%, so the lone note and the fifth stand wide and the cluster and the semitone close in](images/turned.png)

![Turned round, in the light theme](images/turned-light.png)

At the left of the glass, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it.

The glass is also a control: drag it up for Rough and across for Fall. Double-click it to put both back.

### Setting things

The settings are on three tabs. **Width** has how wide and how the width is made, **Reading** has how the harmony is read, and **Output** has the Mix, the balance of the two halves, the guard for bass and the Output. Each tab's small chart shows where its settings stand.

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![Rough being dragged: its rules and the moments it opened turn purple](images/rough.png)

![Rough being dragged, in the light theme](images/rough-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Elbow Room\Presets`. Elbow Room comes with seven: Sour chords wide, Sweet chords wide, Pad that breathes, Voices out of tune, Steered by the pad (which needs a sidechain routed), Clashes bloom, and Clashes step into a room.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Width

**Smooth** is how wide the sound is put while the notes agree, from 0 to 100%: a lone note, a fifth, an octave. At 0% it stays as it came in. At 100% the sides it makes are as loud as the middle they are made from.

**Rough** is how wide it is put once the notes rub as much as To, from 0 to 100%: a cluster, a minor second, voices out of tune. It may be narrower than Smooth, and then the sour chords close in and the sweet ones stand wide.

**Spread** is how far apart in time the sides are made, from 2 to 40 ms: what it does to the sound goes by **Sides by**, beside it. Whichever that is, the sides come out opposite on the two speakers and cancel in mono.

**Sides by** is how the sides are made out of the middle. Each way but **Room** leaves every pitch as loud as it was.

- **Smear**, which it opens with, sends the middle through four stages one after another, the first Spread long and the others shorter, so that every pitch comes out in a different order in time. A short Spread is a close shimmer, a long one a wide smear with a sense of space.
- **Pitch** parts the middle by pitch: going up the scale, the sound leans to the left, then to the right, and back. Each part is late by a wave or two of its own pitch and no more, so a struck chord keeps its edge. Spread is how finely it is parted, from about once an octave at 2 ms to three times at 40.
- **Echo** is the middle once more, Spread later: the oldest way there is. Short, it is a hollow width; from about 20 ms, a note is heard to answer itself.
- **Turn** puts the sides a quarter of a turn behind the middle at every pitch. Each speaker then has every pitch as loud as the other has it, so neither is coloured and neither is louder, and nothing is strewn in time: it is the one to try on a voice or a piano. There is no time in it, so **Spread** is dimmed. What it is added to is turned with it, which cannot be heard by itself: in mono every pitch is as loud as it came, though not the same wave.
- **Room** is the first echoes off the walls of a small room, each on the side it would reach first. Spread is how large the room is. Low notes stay in the middle, and in mono the room is gone and the sound is as it came.

To your host these are two settings: Turn and Room are in **Sides by, further**, which goes before **Sides by** whenever it is on one of them. Automate that one to come and go between them and the rest.

### Reading

![The Reading tab, with From being dragged](images/reading.png)

**From** is how rough the sound must read before the width starts to move from Smooth, from 0 to 300%.

**To** is how rough it must read to be put all the way to Rough, from 0 to 300%. With To at or under From the width is a step: Smooth under From, Rough from it up.

**Rise** is how quickly the width follows the sound as it turns rougher, from 5 ms to 1 s. Short and a clash opens from its start; long and it opens over the chord.

**Fall** is how quickly it comes back as the notes resolve, from 10 ms to 4 s. Long and a resolution keeps some of the width of the chord before it.

A reading of 100% is two pure tones as loud as each other at the spacing where they rub most, a little under a semitone apart in the middle of a piano. A chord of several voices, or notes with many harmonics, can read rougher than any two, which is why the scale goes to 300%. What Elbow Room hears is the sound's partials up to 6 kHz, the 24 loudest of them, read about a sixth of a second at a time. It needs that long to tell two close partials apart, and it waits that long's half before it widens, so the width lies over the sound it was read from: Elbow Room comes out about 85 ms late, and tells your host, which lines the other tracks up with it. Under about 150 Hz two notes a semitone apart are closer than it can part, and read smoother than they sound. It hears roughness, the ear's and not the theorist's: it knows nothing of keys or of where a chord is going, and a bright sound rubs more than a pure one with the same notes, as it does to the ear.

### Output

![The Output tab](images/output.png)

**Mix** blends the widened sound with the sound that came in, from 0 to 100%. Since the middle is the same in both, it is a second way to set how wide it goes: at 50% every width is half as wide. It starts at 100%.

**Balance** weighs the two halves, from -100 to 100%. Below 0% the sides are turned down, to nothing at -100%; above, the middle is. Neither is ever turned up.

**Output** is the level after everything else, from -24 to +12 dB.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, so a chord opened out is heard as wider and not simply as louder. It works before Output, and moves over a few tenths of a second, so it never pumps.

### Mid and side

**Listen** is the first three buttons on the glass above the meters. **Both**, **Mid** and **Side** choose what you hear: everything, the middle alone, or the sides alone. **Mid** is what one speaker plays, and is the sound as it came in; **Side** is the width alone, which is the quickest way to hear which chords open and what Spread does. The fourth, **Followed**, plays what the roughness is read from: it is **Hear it** on the Sidechain sheet by another name. They are for listening while you work and come in without a click. Set it back to Both before you print, since it is a setting like any other and your host saves it.

### Stereo

Under the Listen buttons a line shows how alike the left and the right are, from -1 at its left end to +1 at its right, with the number beside it, measured over the last third of a second. At +1 both sides carry the same sound. Near 0 they have little in common, which is a wide sound. Below 0 the two sides are working against each other: the dot and the number turn red, and what you hear will thin out or vanish on a single speaker. The line shows nothing while nothing plays, and it is only read. Under it **Leans** says which side is louder and by how much, over the same third of a second: L 2.0 is the left by 2 dB. The ends of its line are 12 dB, and the number goes on past them.

The round button before the line opens the Stereo sheet. Its picture draws left against right, turned so that a sound in the middle stands upright and a sound on the sides alone lies flat. It is drawn to fill the square however quiet the sound is, so it shows a shape and not a level. It remembers the last second: what is playing now is bright, and behind it, fainter the older, is where the sound has just been. A faint line is round all it has done since you opened the sheet. A sample that clipped is drawn in red. Beside it are **Alike** and **Leans**, the same numbers as on the glass, and the peak levels of the **Middle** and the **Sides**. **Mono** plays the middle alone, which is exactly what one speaker would play. It is the Mid button on the glass by another name, and like it is saved with the project.

The small button beside Done gives the sheet the whole window, and with the room it shows more. Under the picture, **Dots** and **Fan** choose how it is drawn: every sample a dot, which shows the shape of the sound, or a ray for each direction, as long as the sound reaches that way, which is quicker to read. **Alike, the last ten seconds** draws the number against time, newest at the right, and fills in red wherever it went under 0, so a moment out of phase is still there to see after it has passed. **Leans** beside it is which side was the louder over the same ten seconds, the left over the middle and the right under it. **On the sides, by pitch** shows how much of the sound is on the sides from 20 Hz to 20 kHz: nothing at the bottom, all of it at the top. The line on it is **Sides from**. Press or drag anywhere along the strip to put it there, under the bass you can see on the sides. While it is at work, a dashed line shows how much was there before it, so what lies between the two lines is what it takes. Under the strip, in five bands from low to high, is how alike the two sides are, red under nought, and which of them is the louder and by how many dB. The fainter pair under those is the furthest that band went in the last ten seconds. Drag a line between two bands to move where they part, and double-click it to put them back.

**Sides from**, on the Output tab and in the Stereo sheet, keeps bass in the middle. Below the frequency you set, anywhere up to 20 kHz, the sides are taken away and the middle is left at its full level, so a low end that has wandered to one side comes back to the centre, where a club system or a cutting lathe needs it. At its lowest it reads Off and does nothing at all. Four more things are beside it in the Stereo sheet. **Sides slope** is how fast the sides fall away: 12 dB an octave, 24, or 48, and the steeper it is the less bass is left on them below that pitch and the less is taken from what is just above it. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number. It works on what comes out, after everything else. With it on, Mix at 0% no longer gives back the dry sound sample for sample: the middle is turned in phase to stay in step with the filtered sides, which is not heard on its own.



### Sidechain

**Sidechain**, at the foot of the sheet, hands the listening to another track. Route that track to Elbow Room's sidechain input in your host (the second input, named Sidechain), then switch it on. That track's harmony now decides how wide this track stands, and this track's own decides nothing: a pad's sour chords can open a guitar out over them. The sidechain itself is never heard. With it on and nothing routed, nothing rubs and Elbow Room stays at Smooth.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Elbow Room in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the listening hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type. Narrowing it keeps a kick or a hat out of the reading.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Elbow Room makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound that is widened: it changes only what the roughness is read from.

![The Sidechain sheet, listening to the sidechain's middle](images/follow.png)


### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the width in the middle and upper range and none of it in the bass, say, so a bass line stays in the middle even under a cluster.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it.

Only the widened sound is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with three bands](images/mix-bands.png)

### Latency

Elbow Room is about 85 ms late, and tells your host so, which keeps the track in time: it needs a sixth of a second to tell close notes apart, and the width has to lie over the moment it was read from. So it is for mixing, not for playing live through. A mix by band adds its own latency.

## Troubleshooting

**Nothing ever opens.** The part may be smoother than From: watch the line under the field and lower **From** and **To** under where it runs. With Sidechain on, check that a track is routed to it.

**Everything is wide.** Bright sounds with many harmonics rub even on a fifth. Raise **From** and **To** over where the line runs on the chords that should stay narrow, or narrow what is followed in the Sidechain sheet so the top is not listened to.

**The bass goes wide on a sour chord.** Use the Mix by band to keep the bass dry, or **Sides from** to keep it in the middle.

**The sound changes colour on one speaker while it is open.** On either speaker alone the made sides add to and take from the middle by pitch, which is how this kind of width is made. Summed to mono they cancel exactly. A longer **Spread** spreads that colour finer, and **Sides by** at Turn has none.

## Sending

Any DAP plugin that listens to a sidechain can listen to Elbow Room, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Elbow Room from the list. Picking it there also works on its own: Elbow Room is then switched on for you.

What you hear from Elbow Room is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Elbow Room makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Elbow Room". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Elbow Room's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Elbow Room start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Elbow Room alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Elbow Room's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Elbow Room stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Elbow Room in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Elbow Room starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Elbow Room alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Elbow Room's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Elbow Room needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
