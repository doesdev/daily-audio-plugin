# Cone Rider

Cone Rider puts the sides of a stereo sound on a loudspeaker cone that the middle's bass moves. A cone carrying a bass note goes back and forth, and anything else it plays comes from a little nearer and then a little further away: a touch higher in pitch on the way out, a touch lower on the way back. Here only the sides ride the cone, so the wide part of the sound bends in pitch in time with every swing of the bass, while the middle, and so the sound in mono, comes out as it went in.

The cone is a mass on a spring. Notes below its resonance throw it as far as they push it, notes above it far less, so a low bass moves the sides a great deal and a high one hardly at all. Its suspension stops it softly at the end of its travel, however hard it is pushed.

![The editor at its defaults](images/editor.png)

## Getting started

Put Cone Rider on anything with a bass in the middle and something wide beside it: a mix bus, a synth with a stereo pad over a sub, a band with doubled guitars. At its defaults the sides bend by a few cents with each swing of the bass, enough to make them shimmer. Raise **Throw** for more, and listen to the sides alone (**Side**, on the glass) to hear exactly what the cone is doing.

## The picture

On the left is the cone itself, in profile, facing you on the right. Dashed is where it rests; solid is where it is now. The marks above and below are the ends of its travel, with how far that is written over them. While audio plays the cone moves with the bass.

On the right is how far each note moves the cone, from 20 Hz to 2 kHz, for a bass at -12 dB: low notes on the left, high on the right. The solid curve is how far it goes; the dashed curve, where it shows, is how far the push would throw it with nothing to stop it, so the space between the two is the suspension at work. The line marked **End of travel** is as far as the cone can go, and **Lately** is as far as it has gone in the last moments. Above it all is what a 50 Hz bass at -12 dB bends the riders by, in cents either way at the cone's fastest.

Drag across the picture for **Cone** and up for **Push**. Whatever a held setting shapes turns purple: the cone and its curve for Push, Cone and Damping; the travel marks and the bend for Throw.

![Cone being dragged](images/held.png)

![Throw being dragged](images/held-dark.png)

## The settings

### Cone

**Throw** is how far the cone travels either way when it is pushed to its end, from 0 to 16 cm. The further it goes, the faster it moves, and the more what rides it bends. At 2 cm a bass bends the sides by a few cents; at 16 cm by over two semitones. At 0 the cone is still and the sound passes through untouched, only late.

**Push** is how hard the middle's bass pushes the cone toward the end of its travel, from -24 to +24 dB. Pushed hard, the cone spends more of each swing near its ends and the bend takes on a harder shape.

![A far throw, pushed hard](images/thrown.png)

**Cone** is the cone's resonance, from 20 to 400 Hz. Notes below it move the cone fully; above it, each octave moves it a quarter as far. Lower it so only the deepest bass rides; raise it to let the low mids move the cone as well.

**Damping** is how much the cone is held from ringing at its resonance, from 0 to 100%. At 100% it does not ring at all. Lowered, notes near the resonance throw it much further than the rest, so one note of a bass line can bend the sides far more than its neighbours.

![A ringing cone](images/ringing.png)

**Rides**, at the foot of the sheet, says what rides the cone. **Sides**, where it starts, puts only the sides on it and leaves mono untouched. **Both** puts the whole sound on it, as one full range speaker would: the middle bends too.

![Both halves riding](images/both.png)

### Sidechain

**Sidechain**, at the foot of the sheet, hands the pushing to another track. Route that track to Cone Rider's sidechain input in your host (the second input, named Sidechain), then switch it on. The middle of that track now moves the cone, and nothing of this track's own does: a kick or a bass on another channel can bend a pad's sides. The sidechain itself is never heard. With it on and nothing routed, nothing moves the cone. **Input** still sets how hard it pushes.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Cone Rider in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

The picture draws the cone from what this track hears. With the sidechain on the page is not sent the other track, so the cone is drawn from its travel meter, which moves more slowly than a bass.

![The sidechain moving the cone](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what pushes the cone. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the effect hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Cone Rider makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen. The same switch is the Followed pill beside Both, Mid and Side on the glass.

None of this filters the sound itself or makes it late: it changes only what the effect follows. With Input chosen the same goes for this track's own sound: Sides pushes the cone from its sides in place of its middle.

![The Sidechain sheet: the sidechain's low end, from 40 to 300 Hz](images/follow.png)

### Mid and side

**Listen** is the three buttons on the glass above the meters. **Both**, **Mid** and **Side** choose what you hear: everything, the middle alone, or the sides alone. Set it back to Both before you print.

**Balance** weighs the two halves, from -100 to 100%. Below 0% the sides are turned down, to nothing at -100%; above, the middle is.

![Listening to the sides alone](images/sides.png)

### Stereo

Under the Listen buttons a line shows how alike the left and the right are, from -1 at its left end to +1 at its right, with the number beside it, measured over the last third of a second. At +1 both sides carry the same sound. Near 0 they have little in common, which is a wide sound. Below 0 the two sides are working against each other: the dot and the number turn red, and what you hear will thin out or vanish on a single speaker. The line shows nothing while nothing plays, and it is only read. Under it **Leans** says which side is louder and by how much, over the same third of a second: L 2.0 is the left by 2 dB. The ends of its line are 12 dB, and the number goes on past them.

The round button before the line opens the Stereo sheet. Its picture draws left against right, turned so that a sound in the middle stands upright and a sound on the sides alone lies flat. It is drawn to fill the square however quiet the sound is, so it shows a shape and not a level. It remembers the last second: what is playing now is bright, and behind it, fainter the older, is where the sound has just been. A faint line is round all it has done since you opened the sheet. A sample that clipped is drawn in red. Beside it are **Alike** and **Leans**, the same numbers as on the glass, and the peak levels of the **Middle** and the **Sides**. **Mono** plays the middle alone, which is exactly what one speaker would play. It is the Mid button on the glass by another name, and like it is saved with the project.

The small button beside Done gives the sheet the whole window, and with the room it shows more. Under the picture, **Dots** and **Fan** choose how it is drawn: every sample a dot, which shows the shape of the sound, or a ray for each direction, as long as the sound reaches that way, which is quicker to read. **Alike, the last ten seconds** draws the number against time, newest at the right, and fills in red wherever it went under 0, so a moment out of phase is still there to see after it has passed. **Leans** beside it is which side was the louder over the same ten seconds, the left over the middle and the right under it. **On the sides, by pitch** shows how much of the sound is on the sides from 20 Hz to 20 kHz: nothing at the bottom, all of it at the top. The line on it is **Sides from**. Press or drag anywhere along the strip to put it there, under the bass you can see on the sides. While it is at work, a dashed line shows how much was there before it, so what lies between the two lines is what it takes. Under the strip, in five bands from low to high, is how alike the two sides are, red under nought, and which of them is the louder and by how many dB. The fainter pair under those is the furthest that band went in the last ten seconds. Drag a line between two bands to move where they part, and double-click it to put them back.

![The Stereo sheet given the whole window, with a moment out of phase still in its trace](images/stereo-wide.png)

**Sides from** keeps bass in the middle. Below the frequency you set, anywhere up to 20 kHz, the sides are taken away and the middle is left at its full level, so a low end that has wandered to one side comes back to the centre, where a club system or a cutting lathe needs it. At its lowest it reads Off and does nothing at all. Four more things are beside it in the Stereo sheet. **Sides slope** is how fast the sides fall away: 12 dB an octave, 24, or 48, and the steeper it is the less bass is left on them below that pitch and the less is taken from what is just above it. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number. It works on what comes out, after everything else. With it on, Mix at 0% no longer gives back the dry sound sample for sample: the middle is turned in phase to stay in step with the filtered sides, which is not heard on its own.

Rendered to a file with **When rendering** at Best, the guard is done another way, with no turn of phase at all: the sides lose the same bass and the middle is not touched, so even that holds. Some of the makeup turns the low end a little there too, the middle and the sides alike. It adds latency to the render, 5 to 40 ms by how low the frequency is, which your host accounts for. It is decided when the render starts: turn the guard on before you render, not part way through.

![The Stereo sheet, with the guard at 120 Hz](images/stereo.png)

### Levels

The knob on the glass beside the meters is two levels in one. The inner ring is **Input**, from -24 to +24 dB: how hard the sound comes in, which in Cone Rider is how hard the bass pushes the cone as well as how loud the rest is. The outer ring is **Output**, from -24 to +24 dB: the level after everything else. **Link levels**, the button at its foot, ties the two while it is on, which is how it starts: drag the knob and Input goes up while Output comes down by the same, so the cone is pushed harder and the result is no louder. Press it to part them, and each ring is dragged by itself.

![The knob being turned](images/levels.png)

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Cone Rider changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Output

**Mix** blends what Cone Rider makes with the sound that came in, from 0 to 100%. At 0% it is the sound that came in, only late.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, before Input, so a change is heard as tone and not as louder. Bending the pitch barely changes the level, so it matters most with Input up: then Input only pushes the cone. It works before Output and moves over a few tenths of a second, so it never pumps.

### Quality

A cone that moves fast bends what rides it by enough to put a little above the top of hearing, which would fold back down as tones that were never played. Cone Rider runs whatever rides the cone at a higher rate inside where that is needed, which also makes the in-between reading of the moving sound finer. Two settings say how, in Settings (the button with two sliders), under the line that says they are Cone Rider's own.

![Settings, on the plugin's own tab](images/quality.png)

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto. It spends only what would be heard: a half that is silent, or that is not riding, or a cone that is still, runs at the plain rate, and the faster the cone moves the higher the rate.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters. **As playing** uses the Oversampling setting, and the rest are a rate by hand.

**Filters**, in Settings beside them, is for playing through Cone Rider live. **In step**, where it starts, is Cone Rider as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Cone Rider adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 6% of a core at 48 kHz, where Light takes under 1%, and 11% at 96 kHz and 22% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Cone Rider starts, and sets every Cone Rider open in the project to match: **For Cone Rider**. **For every DAP plugin** does the same for all of ours that have these settings.

Cone Rider comes out a little late: the cone needs room to come toward you, and the higher rate needs its filters. At 48 kHz that is 63 samples while playing and 89 when rendering (61 and 87 at 44.1 kHz). It tells your host, which lines the other tracks up with it.

## Dense and light

Density, in the header, trades the size of the numbers for room on the glass, and the theme button sets light or dark.

![Dense, in the light theme](images/dense.png)

![The light theme](images/light.png)

![The sheet, with Throw under the pointer](images/controls.png)

## Troubleshooting

**Nothing changes.** Cone Rider only bends what rides the cone, and at Sides that is the sides, so a mono track passes as it is. Check that there is something wide, and something low in the middle to move the cone. Raise Throw, or Push, or lower Cone toward the bass.

**It sounds seasick.** Throw is far for this bass. Bring it down, or raise Cone so less of the bass moves it.

**One note jumps out.** Damping is low and that note sits on the cone's resonance. Raise Damping, or move Cone away from it.

## Sending

Any DAP plugin that listens to a sidechain can listen to Cone Rider, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Cone Rider from the list. Picking it there also works on its own: Cone Rider is then switched on for you.

What you hear from Cone Rider is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Cone Rider makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Cone Rider". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Cone Rider's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Cone Rider start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Cone Rider alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Cone Rider's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Cone Rider stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Cone Rider in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Cone Rider starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Cone Rider alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Cone Rider's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Cone Rider needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
