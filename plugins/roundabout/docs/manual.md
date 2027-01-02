# Roundabout

Roundabout turns the beating between notes into movement from side to side. Two notes a little apart swell and fade together, as many times a second as they are hertz apart. Here each part of the sound crosses from one side to the other once for every beat of its own, so a detuned chord goes round by itself: slowly in the bass, quickly up high, at the speeds its own notes set. A note with no beat in it stays in the middle, and in mono it is the sound as it came in.

![The editor at its defaults](images/editor.png)

## Getting started

Put Roundabout on something that beats: a pad with its voices detuned, a twelve-string, a piano, a choir, two takes of one part. Hold a chord and listen on headphones or two speakers. Turn **Swing** up for more. If a sound hardly moves, its beats are faint: turn **Reach** down. If you would hear the movement without the throb, turn **Swell** down to -100.

It does nothing to a lone, steady note, since there is no beat in one. It is also 45 ms late at 48 kHz, which your host makes up for in a mix but which you will notice if you play through it.

### The picture

The glass shows the sound cut into its parts, low at the foot and high at the top, with the pitch marked up the side. Each part is a dot going round a ring of its own, as if you looked at it from a little above:

- **Across** is where you hear it, left to right. The dashed line is the middle.
- **In front**, lower and larger, is loud. **Behind**, higher and smaller, is quiet.
- **The line it trails** is where it has been for the last second, so a part that beats fast has closed its ring and one that beats slowly has drawn a piece of it.

A part that stands still on the dashed line has no beat in it, or one too slow, too fast or too faint for your settings. With no sound playing, the rings are drawn for a chord made up to show the settings by, a little out of tune all the way up.

The picture is also a control. Drag it up for more **Swing** and across for **Loudest at**; double-click it to put both back.

![Swing being dragged: the rings turn purple](images/held.png)

### Setting things

The settings are on four tabs. **Movement** has how far and which way the parts go, and the Mix; **Beats** has what counts as a beat; **Parts** has how the sound is cut up and how much of it moves; and **Output** has the balance of middle and sides, the guard for bass and the level. Each tab's small chart shows where its settings stand.

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Roundabout\Presets`. Roundabout comes with six: A detuned pad goes round; The throb becomes movement; Twelve strings, top only; Six slow parts, one way; Hits thrown left and right; and Another track turns it.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Movement

**Swing** is how far from the middle each part goes, from 0 to 100%. At 100% a strong beat goes all the way to one side and then the other. A faint beat goes less far (see **Reach**).

**Swell** is what is done to the swelling itself. At 0% it is left as it was. Under 0 it is evened out, by up to 9 dB either way, so that at -100% what was a throb is heard mostly as movement. Over 0 it is deepened. It works on the middle as well as the sides, so away from 0 the sound is changed in mono too.

**Loudest at** is where a part is when it is loudest. At 0% it crosses the middle then, climbing on one side and fading on the other, and the two sides get as much as each other over time. Towards -100% it is loudest on the left and quietest on the right, and towards 100% the other way about, which leans the whole sound to that side.

![Loudest at being dragged towards the left](images/loudest.png)

**Way round**, the two buttons at the foot of the sheet, says whether neighbouring parts go round against each other (**Every other**) or the same way (**All one way**). Against each other, something is always on either side. All one way, a chord whose parts beat together swings over as one.

![Six parts, all going one way](images/one-way.png)

### Beats

**Slowest** and **Fastest** are the beats that count, in beats a second: a quarter of one to eight to begin with. Slower than Slowest is taken for the shape of the note and faster than Fastest for roughness, and neither moves anything, or not far. Neither is a sharp edge. A note dying away steadily is never a beat.

**Reach** is how deep a beat must be, from its loudest to its quietest, to go half of the way Swing allows: 5 dB to begin with. Twice as deep goes nearly all of the way and half as deep hardly at all. Turn it down for a sound that beats only faintly, such as a string section, and up to leave all but the strongest alone.

**After a hit** is how long everything stands in the middle after a note is struck, from 5 ms to a second, on top of the twentieth of a second the strike takes to go by. So hits stay in the middle and the ring after them opens out. At the bottom of its range it reads **Moves too**: hits are then not looked for, and are thrown to the side like any other swell.

![The Beats tab](images/beats.png)

### Parts

**Moves from** and **Moves to** are the pitches between which anything moves. Outside them the sound is left where it was. With Moves from at 80 Hz, where it starts, the deepest bass stays put; turn it up to 500 Hz to set only the top going. Each is drawn as a line across the glass when it is in from its end.

**Parts** is how many parts the sound is cut into: 6, 12 or 24, spaced as the ear spaces pitch. With 24, notes a few semitones apart go round by themselves. With 6, whatever lies in the same sixth of the range goes along with the strongest beat there. The cuts fall in the gaps between notes, so a note is never sent two ways at once.

![The Parts tab, with only 500 Hz to 6 kHz moving](images/parts.png)

### Mid and side

**Listen** is the first three buttons on the glass above the meters. **Both**, **Mid** and **Side** choose what you hear: everything, the middle alone, or the sides alone. **Mid** is what one speaker plays, and with Swell at 0% is the sound as it came in; **Side** is the movement alone, with whatever the sound had on its sides already. The fourth, **Followed**, plays what the movement follows: it is **Hear it** on the Sidechain sheet by another name. They are for listening while you work and come in without a click. Set it back to Both before you print, since it is a setting like any other and your host saves it.

**Balance**, on the Output tab, weighs the middle against the sides in what comes out. Towards the middle it turns the sides down, until at one end there is nothing but the middle; towards the sides it turns the middle down. It never turns anything up.

### Stereo

Under the Listen buttons a line shows how alike the left and the right are, from -1 at its left end to +1 at its right, with the number beside it, measured over the last third of a second. At +1 both sides carry the same sound. Near 0 they have little in common, which is a wide sound. Below 0 the two sides are working against each other: the dot and the number turn red, and what you hear will thin out or vanish on a single speaker. The line shows nothing while nothing plays, and it is only read. Under it **Leans** says which side is louder and by how much, over the same third of a second: L 2.0 is the left by 2 dB. The ends of its line are 12 dB, and the number goes on past them.

The round button before the line opens the Stereo sheet. Its picture draws left against right, turned so that a sound in the middle stands upright and a sound on the sides alone lies flat. It is drawn to fill the square however quiet the sound is, so it shows a shape and not a level. It remembers the last second: what is playing now is bright, and behind it, fainter the older, is where the sound has just been. A faint line is round all it has done since you opened the sheet. A sample that clipped is drawn in red. Beside it are **Alike** and **Leans**, the same numbers as on the glass, and the peak levels of the **Middle** and the **Sides**. **Mono** plays the middle alone, which is exactly what one speaker would play. It is the Mid button on the glass by another name, and like it is saved with the project.

The small button beside Done gives the sheet the whole window, and with the room it shows more. Under the picture, **Dots** and **Fan** choose how it is drawn: every sample a dot, which shows the shape of the sound, or a ray for each direction, as long as the sound reaches that way, which is quicker to read. **Alike, the last ten seconds** draws the number against time, newest at the right, and fills in red wherever it went under 0, so a moment out of phase is still there to see after it has passed. **Leans** beside it is which side was the louder over the same ten seconds, the left over the middle and the right under it. **On the sides, by pitch** shows how much of the sound is on the sides from 20 Hz to 20 kHz: nothing at the bottom, all of it at the top. The line on it is **Sides from**. Press or drag anywhere along the strip to put it there, under the bass you can see on the sides. While it is at work, a dashed line shows how much was there before it, so what lies between the two lines is what it takes. Under the strip, in five bands from low to high, is how alike the two sides are, red under nought, and which of them is the louder and by how many dB. The fainter pair under those is the furthest that band went in the last ten seconds. Drag a line between two bands to move where they part, and double-click it to put them back.

**Sides from**, on the Output tab and in the Stereo sheet, keeps bass in the middle. Below the frequency you set, anywhere up to 20 kHz, the sides are taken away and the middle is left at its full level, so a low end that has wandered to one side comes back to the centre, where a club system or a cutting lathe needs it. At its lowest it reads Off and does nothing at all. Four more things are beside it in the Stereo sheet. **Sides slope** is how fast the sides fall away: 12 dB an octave, 24, or 48, and the steeper it is the less bass is left on them below that pitch and the less is taken from what is just above it. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number. It works on what comes out, after everything else. With it on, Mix at 0% no longer gives back the dry sound sample for sample: the middle is turned in phase to stay in step with the filtered sides, which is not heard on its own.

![The Output tab](images/output.png)

### Sidechain

**Sidechain**, at the foot of the sheet, has the sound go round by another track's beats. Route that track to Roundabout's sidechain input in your host (the second input, named Sidechain), then switch it on. That track's beats, part by part, now move the same parts of this one, and this track's own beats move nothing: a steady organ can be turned by a detuned pad. The sidechain itself is never heard. With it on and nothing routed, nothing moves.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Roundabout in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![Going round by the sidechain's beats](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which half of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them less is heard the further out, by 24 dB an octave. Narrowing it is a way to listen to one part of a sound: a lead over a bass, say. Double-click the strip to put both back.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is listened to in place of what Roundabout makes, for setting the rest by ear.

None of this filters the sound that is moved.

![The Sidechain sheet, listening from 100 Hz to 2 kHz](images/follow.png)

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the movement in the middle and upper range and less of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it.

Only what Roundabout added is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency** to the 45 ms there already is, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no more than there is, turn Linear phase off.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with three bands](images/mix-bands.png)

### Output

**Mix** blends what goes round with the sound that came in, from 0 to 100%. With Swell at 0% the middle is the same in both, so it is a second way to set how far everything goes.

**Output** sets the level after everything else, from -24 to +12 dB.

**In** and **Out** on the glass show the peak level before and after.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in. Moving a sound adds a little to how loud it is (half a decibel on a pad at the defaults, three at the most), and Swell away from 0 can change it by more. Match works before Output, and moves over a few tenths of a second, so it never pumps.

## Troubleshooting

**Nothing moves.** Look at the glass. Dots standing on the dashed line have no beat that counts: turn **Reach** down, then **Slowest** down or **Fastest** up. A single voice, or a synth with no detuning, has nothing to beat. With Sidechain on, check that a track is routed to it.

**It only moves between my notes, or never gets going.** Each hit brings everything back to the middle, and a beat has to be heard before it can be followed. Turn **After a hit** down.

**It is too busy.** Turn **Parts** down to 6, bring **Fastest** down to 3 or 4, or have it go **All one way**.

**The bass wanders.** Turn **Moves from** up, or use **Sides from**.

**Two low notes go round as one.** Under about 60 Hz apart they are too close for it to tell apart.

## Sending

Any DAP plugin that listens to a sidechain can listen to Roundabout, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Roundabout from the list. Picking it there also works on its own: Roundabout is then switched on for you.

What you hear from Roundabout is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Roundabout makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Roundabout". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Roundabout's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Roundabout start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Roundabout alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Roundabout's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Roundabout stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Roundabout in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Roundabout starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Roundabout alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Roundabout's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Roundabout needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
