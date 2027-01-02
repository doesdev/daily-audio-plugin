# Stillwide

Stillwide is a widener that opens out while the note holds still. It listens to the pitch of what is played or sung, and while one note holds its pitch the sound spreads out to the sides, from narrow toward wide. The moment the pitch moves (a run, a new note, a slide) it closes back toward the middle. So a held note blooms out across the speakers and a fast line stays focused in the centre, from one take, without automation. The width is made from the middle and put on the sides alone, so on one speaker, or summed to mono, you hear the sound exactly as it came in.

![The editor at its defaults](images/editor.png)

## Getting started

Put Stillwide on a voice, a lead line, a solo instrument: one note at a time is what it listens to. It works on a mono track as well as a stereo one; a mono sound is made wide.

Sing or play a run and then hold a note. The run stays as narrow as **Moving**; the held note opens out toward **Held** over **Settle**, and the next note closes it again over **Let go**. **Steady** is how far the pitch may waver and still count as held. Listen on two speakers or headphones: the width is the effect.

### The picture

The dark glass shows the last four seconds.

The dashed line in the upper part is the note: it climbs and falls with the pitch, and has gaps where there is no note. Under it, in columns either side of a dashed centre line, is the width it was given: each column opens above and below the centre as far as the sides were opened at that moment, from nothing at the centre to 100% at the edges. The centre line is the middle of the sound, which is what one speaker plays and which nothing here touches. Two pairs of rules cross the glass at **Moving** and **Held**, with their values at the right. While a run plays the columns stay near Moving; while a note holds they open toward Held, and a new note closes them again. Round a note that has held half way, two thin lines show the band **Steady** lets it waver in. At the top left is how wide it is now.

With no sound playing, the glass draws the same for a phrase made up to show what the settings do: a run up a scale, a held note with vibrato coming in, and a rest. Change a setting and the phrase is worked out again.

![Settle long and Let go slow: the width takes three seconds to open](images/settle.png)

At the left of the glass, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

The glass is also a control: drag it across for Settle and up for Held. Double-click it to put both back.

### Setting things

The settings are on two tabs. **Stillness** has how the width follows the note, and the Mix; **Width** has how the sides are made, the balance of the two halves, the guard for bass and the Output. Each tab's small chart shows where its settings stand.

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![Held being dragged: its rules and the width turn purple](images/held.png)

![Steady being dragged, in the light theme: the band round the held note](images/steady.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Stillwide\Presets`. Stillwide comes with seven: Lead vocal: long notes open out; Solo line: tight runs, wide holds; Slow bloom, smeared wide; Always a little wide, more when held; A pad opens with the singer; Picked strings, wide and tight; and Held notes wide, no colour.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Stillness

**Moving** is how wide it is while the pitch is moving, from 0 to 100%. At 0% a run, a slide or a run of new notes stays as narrow as it came in.

**Held** is how wide it opens once a note has held still for Settle, from 0 to 100%. At 100% the sides it makes are as loud as the middle they are made from. Between Moving and Held the width goes in a straight line. Held may be narrower than Moving, and then a held note closes in instead.

**Settle** is how long a note must hold before it has opened all the way to Held, from 50 ms to 4 seconds. It opens steadily over that time. A note shorter than Settle gets part of the way.

**Let go** is how quickly it closes toward Moving once the pitch moves, from 10 ms to 1 second: in that time it falls most of the way back toward where a new note starts. Short, and a new note snaps it narrow; long, and a held note's width carries on a while into the next.

**Steady** is how far the pitch may waver and still count as held, from 5 to 300 cents (a hundred cents is a semitone). The note is measured against its own middle, which drifts slowly with it, so vibrato within Steady counts as held and so does a slow glide. Narrow, and a singer's vibrato counts as moving; wide, and small steps between notes count as held.

**In rests**, at the foot of the sheet, is what a rest does to the width, and what anything with no clear pitch does (noise, a breath, a drum): **Keep** leaves it as it was, so a held note's last moment stays wide through the rest after it; **Held** lets it go on opening, so rests open out too; **Moving** closes it, so it is wide only while a note is sounding.

![In rests set to Held, Moving at 20%: the width goes on opening after the note](images/rests.png)

Stillwide listens to notes from G2 (100 Hz) to D6 (1.2 kHz): a baritone's lowest notes to a soprano's highest. A note under G2 is taken for no note, so it does what In rests says. It listens to one note at a time unless you ask for chords; until then a chord is heard as whichever note is clearest, or as no note.

Beside In rests is what Stillwide listens for, on a pill that says **One note** or **Chords** and opens two choices.

- **Hears**: **One note** is told by its pitch. **Chords** is for a guitar, a piano or a pad: the chord counts as held while most of what sounds stays where it was. A note added on top leaves it held, and the next chord lets it go, even one that shares notes with it. It takes about a tenth of a second to tell.
- **Struck again**: what a note played again on the same pitch does. **Holds on**, where it rests, takes it as the one note it was. **12 dB**, **6 dB** and **3 dB** take it as a new one when it comes that much louder than the sound had been: 12 for hard picking only, 3 for soft. The pill has a dot while one of them is chosen.

### Width

![The Width tab](images/width.png)

**Spread** is how far apart in time the sides are made, from 2 to 40 ms: what it does to the sound goes by **Sides by**, beside it. Whichever that is, the sides come out opposite on the two speakers and cancel in mono.

**Sides by** is how the sides are made out of the middle. Each way but **Room** leaves every pitch as loud as it was.

- **Smear**, which it opens with, sends the middle through four stages one after another, the first Spread long and the others shorter, so that every pitch comes out in a different order in time. A short Spread is a close shimmer, a long one a wide smear with a sense of space. A hit is smeared with the rest.
- **Pitch** parts the middle by pitch: going up the scale, the sound leans to the left, then to the right, and back. Each part is late by a wave or two of its own pitch and no more, so a hit keeps its edge: use it for drums, picked strings and anything you want wide and tight. Spread is how finely it is parted, from about once an octave at 2 ms to three times at 40.
- **Echo** is the middle once more, Spread later: the oldest way there is. Short, it is a hollow width; from about 20 ms, a hit is heard to answer itself.
- **Turn** puts the sides a quarter of a turn behind the middle at every pitch. Each speaker then has every pitch as loud as the other has it, so neither is coloured and neither is louder, and nothing is strewn in time: it is the one to try on a held note or a voice. There is no time in it, so **Spread** is dimmed. What it is added to is turned with it, which cannot be heard by itself: in mono every pitch is as loud as it came, though not the same wave.
- **Room** is the first echoes off the walls of a small room, each on the side it would reach first. Spread is how large the room is. Low notes stay in the middle, and in mono the room is gone and the sound is as it came.

To your host these are two settings: Turn and Room are in **Sides by, further**, which goes before **Sides by** whenever it is on one of them. Automate that one to come and go between them and the rest.

![Sides by at Turn: Spread is dimmed, having no part in it](images/turned.png)

![The five ways to make the sides, open as a menu, with Room picked](images/room.png)

**Balance** weighs the two halves, from -100 to 100%. Below 0% the sides are turned down, to nothing at -100%; above, the middle is. Neither is ever turned up.

**Output** is the level after everything else, from -24 to +12 dB. It stops at +12 dB where some DAP plugins go to +24: the sides Stillwide makes add to the peak of a sound in the middle, as much as three and a half times on full-scale noise at its widest, and a widener has no need of more make-up on top of that.

### Mid and side

**Listen** is the first three buttons on the glass above the meters. **Both**, **Mid** and **Side** choose what you hear: everything, the middle alone, or the sides alone. **Mid** is what one speaker plays, and is the sound as it came in; **Side** is the width alone, which is the quickest way to hear what Spread does. The fourth, **Followed**, plays what the width listens to: it is **Hear it** on the Sidechain sheet by another name. They are for listening while you work and come in without a click. Set it back to Both before you print, since it is a setting like any other and your host saves it.

![Listening to the sides alone, in the light theme](images/solo.png)

### Stereo

Under the Listen buttons a line shows how alike the left and the right are, from -1 at its left end to +1 at its right, with the number beside it, measured over the last third of a second. At +1 both sides carry the same sound. Near 0 they have little in common, which is a wide sound. Below 0 the two sides are working against each other: the dot and the number turn red, and what you hear will thin out or vanish on a single speaker. The line shows nothing while nothing plays, and it is only read. Under it **Leans** says which side is louder and by how much, over the same third of a second: L 2.0 is the left by 2 dB. The ends of its line are 12 dB, and the number goes on past them.

The round button before the line opens the Stereo sheet. Its picture draws left against right, turned so that a sound in the middle stands upright and a sound on the sides alone lies flat. It is drawn to fill the square however quiet the sound is, so it shows a shape and not a level. It remembers the last second: what is playing now is bright, and behind it, fainter the older, is where the sound has just been. A faint line is round all it has done since you opened the sheet. A sample that clipped is drawn in red. Beside it are **Alike** and **Leans**, the same numbers as on the glass, and the peak levels of the **Middle** and the **Sides**. **Mono** plays the middle alone, which is exactly what one speaker would play. It is the Mid button on the glass by another name, and like it is saved with the project.

The small button beside Done gives the sheet the whole window, and with the room it shows more. Under the picture, **Dots** and **Fan** choose how it is drawn: every sample a dot, which shows the shape of the sound, or a ray for each direction, as long as the sound reaches that way, which is quicker to read. **Alike, the last ten seconds** draws the number against time, newest at the right, and fills in red wherever it went under 0, so a moment out of phase is still there to see after it has passed. **Leans** beside it is which side was the louder over the same ten seconds, the left over the middle and the right under it. **On the sides, by pitch** shows how much of the sound is on the sides from 20 Hz to 20 kHz: nothing at the bottom, all of it at the top. The line on it is **Sides from**. Press or drag anywhere along the strip to put it there, under the bass you can see on the sides. While it is at work, a dashed line shows how much was there before it, so what lies between the two lines is what it takes. Under the strip, in five bands from low to high, is how alike the two sides are, red under nought, and which of them is the louder and by how many dB. The fainter pair under those is the furthest that band went in the last ten seconds. Drag a line between two bands to move where they part, and double-click it to put them back.

**Sides from**, on the Width tab and in the Stereo sheet, keeps bass in the middle. Below the frequency you set, anywhere up to 20 kHz, the sides are taken away and the middle is left at its full level, so a low end that has wandered to one side comes back to the centre, where a club system or a cutting lathe needs it. At its lowest it reads Off and does nothing at all. Four more things are beside it in the Stereo sheet. **Sides slope** is how fast the sides fall away: 12 dB an octave, 24, or 48, and the steeper it is the less bass is left on them below that pitch and the less is taken from what is just above it. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number. It works on what comes out, after everything else. With it on, Mix at 0% no longer gives back the dry sound sample for sample: the middle is turned in phase to stay in step with the filtered sides, which is not heard on its own.


### Sidechain

**Sidechain**, at the foot of the sheet, hands the listening to another track. Route that track to Stillwide's sidechain input in your host (the second input, named Sidechain), then switch it on. That track's notes now set how wide this one is, and this track's own notes are not listened to. So a singer's held notes can open out a pad. The sidechain itself is never heard. With it on and nothing routed, no note is heard, and the width does what In rests says.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Stillwide in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain's notes set the width](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which half of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them less is heard the further out, by 24 dB an octave. Narrowing it is a way to listen to one part of a sound: a lead over a bass, say. Double-click the strip to put both back.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is listened to in place of what Stillwide makes, for setting the rest by ear.

None of this filters the sound that is widened.

![The Sidechain sheet, listening from 100 Hz to 2 kHz](images/follow.png)

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the width in the middle and upper range and less of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it.

Only the widened sound is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with three bands](images/mix-bands.png)

### Output

**Mix** blends the widened sound with the sound that came in, from 0 to 100%. Since the middle is the same in both, it is a second way to set how wide it goes: at 50% every width is half as wide. It starts at 100%.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, so a wider sound is heard as wider and not simply as louder. Opening the sides adds to how loud it is (about 3 dB at 100% on a mono sound), so with Match on the whole is turned down as it opens, the middle with it, and mono is then a little quieter while a note is held. It works before Output, and moves over a few tenths of a second, so it never pumps.

## Troubleshooting

**It never opens out.** The note is not holding still enough: widen **Steady**, or shorten **Settle**. A note under G2, or a chord, may not be heard as a note at all. With Sidechain on, check that a track is routed to it.

**It opens on everything.** Narrow **Steady**, lengthen **Settle**, or set **In rests** to Moving if it is the rests that open it.

**A held note's width is cut short by the next note.** Lengthen **Let go**.

**The sound changes colour on one speaker.** On either speaker alone the made sides add to and take from the middle by pitch, which is how this kind of width is made. Summed to mono they cancel exactly. A longer **Spread** spreads that colour finer, and **Sides by** at Turn has none. With **Sides by** at Pitch it is broadest: whole parts of an octave stand nearer one speaker.

## Sending

Any DAP plugin that listens to a sidechain can listen to Stillwide, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Stillwide from the list. Picking it there also works on its own: Stillwide is then switched on for you.

What you hear from Stillwide is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Stillwide makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Stillwide". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Stillwide's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Stillwide start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Stillwide alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Stillwide's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Stillwide stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Stillwide in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Stillwide starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Stillwide alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Stillwide's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Stillwide needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. Settle, Let go, Steady and In rests mean the same in Stillwide as in Stillroom, so a voice's room and width can follow the note together. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
