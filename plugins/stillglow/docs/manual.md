# Stillglow

Stillglow is a valve whose character follows whether the note is standing still. It listens to the pitch of what is played or sung, and while one note holds its pitch the valve is pushed harder and leans off the middle of its curve, so the held note thickens into the even, blooming harmonics of a valve run lopsided. The moment the pitch moves (a run, a new note, a slide) it goes back to how it was. What the push adds in level is given back after the valve, so a held note grows richer, not louder. From one take and with no automation, a lead line's runs stay clear and its long notes glow.

![The editor at its defaults](images/editor.png)

## Getting started

Put Stillglow on a voice, a lead guitar, a solo line: one note at a time is what it listens to, or chords when you ask it to. It works on a mono track as well as a stereo one.

Play a run and then hold a note. The run goes through the valve as hard as **Moving** pushes it, which at its default is a little warmth and no more. The held note is pushed toward **Held** over **Settle** and leaned by **Lean**, and the next note takes that back over **Let go**. **Steady** is how far the pitch may waver and still count as held.

### The picture

The dark glass shows the harmonics the valve gives a note, the second to the ninth, each in its own slot along the bottom. Each is drawn against the note itself, from 0 dB at the top line to -72 dB at the bottom: the higher, the louder that harmonic is beside the note.

- The filled column is where each harmonic stands now.
- The dashed mark is where it would stand while the pitch moves, at **Moving**.
- The solid mark is where it would stand on a note held for Settle, at **Held** and **Lean**.

The even harmonics' numbers are in full ink, the odd ones' softer. The valve run straight, as a pentode at rest is, gives only the odd ones; as a note holds and the valve leans, the even ones climb in between them. That turn is what Stillglow does.

Along the foot of the glass, in columns, is how still the pitch has been over the last four seconds, from nothing (it has just moved) to the full height (one note held for Settle). At the top left is how far along that the glow is now.

With no sound playing, the glass draws a phrase made up to show the settings: a run up a scale, a held note with vibrato coming in, and a rest, with the harmonics drawn for the held note. Change a setting and it is worked out again.

![Settle long and Let go slow: the glow takes over two seconds to come](images/settle.png)

The harmonics are worked out from the valve's curve as the tube window sets it, for a tone as loud as what is coming in. They leave out what moves with time (Bloom, Sag, Glow and Feedback), so they are a guide to which harmonics come, not a measurement.

Beside the picture, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

The glass is also a control: drag it across for Lean and up for Held. Double-click it to put both back.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![Held being dragged: the solid marks turn purple](images/held.png)

![Lean being dragged, in the light theme](images/lean.png)

![Moving being dragged: the dashed marks turn purple](images/moving.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Stillglow\Presets`. Stillglow comes with four: Lead line: runs clear, long notes bloom; Vocal: a warm swell on held vowels; Held notes burn; and A guitar glows with the singer.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Push

**Moving** is how hard the valve is pushed while the pitch is moving, from -12 to +24 dB on top of Input. At 0 dB a run goes through the valve as Input sets it, and below that it is cleaner still.

**Held** is how hard it is pushed once a note has held still for Settle, from -12 to +24 dB. Between Moving and Held the push goes in a straight line in dB as the note settles. Whatever the push, a quiet sound comes out as loud as the valve alone would make it: the push is taken off again after the valve, so what grows is the bend, not the level. Held may be under Moving, and then a held note cleans up instead.

**Lean** is how far a held note leans the valve off the middle of its curve, from -100 to 100%, on top of the tube window's Bias. A valve in the middle of its curve bends both halves of the wave alike and adds odd harmonics; leaned, it bends one half harder than the other and adds even ones, which is the bloom. At 100% a held note leans it as far again as Bias can set it; at 0% a held note is only pushed; below 0% it leans the other way, which a triode, lopsided already, hears differently from above. What the lean takes off a quiet sound is made up as well.

![A triode with no lean: the glow is the push alone](images/triode.png)

### Stillness

**Settle** is how long a note must hold before the glow is all the way to Held, from 50 ms to 4 s. Short and every note longer than a few tenths of a second glows; long and only the longest do.

**Let go** is how quickly it goes back to Moving once the pitch moves, from 10 ms to 1 s. Short and the first note of a run is already clean; long and a run comes out of a held note still glowing.

**Steady** is how far the pitch may waver and still count as held, from 5 to 300 cents. Vibrato, a slow drift or a scoop into the note inside it is still the one note. A semitone is 100 cents.

**In rests** is what a rest does to the glow. **Keep** holds it where it was until the next note; **Held** lets it grow through the rest, so the next note starts glowing; **Moving** takes it back in the rest, so every note starts clean.

![In rests Moving with a short Settle](images/rests.png)

Stillglow listens to one note at a time unless you ask for chords; until then a chord, which has no one pitch, counts as moving. It listens from about G2 (100 Hz) to the top of a soprano (1200 Hz): notes under G2 are not heard as notes, and do not glow.

Beside In rests is what Stillglow listens for, on a pill that says **One note** or **Chords** and opens two choices.

- **Hears**: **One note** is told by its pitch. **Chords** is for a guitar, a piano or a pad: the chord counts as held while most of what sounds stays where it was. A note added on top leaves it held, and the next chord lets it go, even one that shares notes with it. It takes about a tenth of a second to tell.
- **Struck again**: what a note played again on the same pitch does. **Holds on**, where it rests, takes it as the one note it was. **12 dB**, **6 dB** and **3 dB** take it as a new one when it comes that much louder than the sound had been: 12 for hard picking only, 3 for soft. The pill has a dot while one of them is chosen.

### Sidechain

**Sidechain**, at the foot of the sheet, hands the listening to another track. Route that track to Stillglow's sidechain input in your host (the second input, named Sidechain), then switch it on. That track's notes now decide when this track glows, and this track's own pitch decides nothing: a singer's held notes can make a guitar under them bloom. The sidechain itself is never heard. With it on and nothing routed, no note is ever held and Stillglow stays at Moving.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Stillglow in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain listened to](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the listening hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Stillglow makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself or makes it late: it changes only what the pitch is read from.

![The Sidechain sheet, in the light theme](images/follow.png)

### The tube window

**Tube**, at the foot of the sheet, opens a window on the valve itself. Every plugin of ours with a valve in it has this same window. It draws the curve its settings make; the dashed line is a sound left alone. A dot on the Tube button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window. In Stillglow, Moving, Held and Lean work this valve: the window sets what it is, and the stillness how hard and where it is worked.

![The tube window, set as an EF86 pentode, open](images/tube.png)

**Character** is a list of settings of the whole window, each after a kind of valve stage: an EF86 as a pentode, open or tight; an EF86 strapped as a triode; a 12AX7 stage; a starved plate; a push-pull pair. Choosing one sets everything in the window in one step, which one undo takes back. They are places to start from, not copies of a part.

**Stage** is how the valve is wired. **Pentode**, where it rests, has a curve that is the same either side, so it adds odd harmonics until a held note leans it. **Triode** is lopsided: it adds the second harmonic at any level, cuts off on the way down, and its top is a little darker. **Strapped** is a pentode wired as a triode, between the two.

**Bias** is where on its curve the valve rests, from -100 to 100%. Off 0% it adds even harmonics whether the note is held or not; Lean adds to it on a held note.

**Grid** is how suddenly the top half of the curve gives out, from 0 to 100%. Higher is harder and brighter.

**Bloom** is what a loud sound leaves behind, from 0 to 100%: after a hit the sound is thinner for a moment and then fills out again.

**Feedback** is how much the stage holds itself straight, from 0 to 100%. Higher is cleaner and firmer up to the point where it runs out.

**Sag** is how far a held loud sound eases back, from 0 to 100%, as a valve's supply droops under load. A long held note, pushed hard, sags with it.

**Glow** is how high the harmonics the valve adds sit, from 0 to 100%. Only what the curve adds is made brighter.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the glow in the middle and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

Only what Stillglow changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms, as the bands you have drawn need. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no more latency than the valve's own, turn Linear phase off.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with three bands](images/mix-bands.png)

### Output

**Mix** blends what Stillglow makes with the sound that came in, from 0 to 100%. What it is mixed with waits as long as the valve, so the two stay in step.

**Input** and **Output** are the two rings of the knob on the glass, under "Level". The inner ring is Input: the level of the sound as it comes in, before anything else, from -24 to +24 dB. It is how hard the valve is worked before Moving and Held add to it, and it does not change what is listened to: a pitch is a pitch at any level. The outer ring is Output: the level after everything else, from -24 to +24 dB. Each ring fills from the top, to the right for more and to the left for less. The number in the middle is Input's, and Output's while you are on the outer ring.

![Input up and Output down by the same](images/levels.png)

**Link levels** is the round button at the foot of the knob, and it starts on. With it on the whole knob is one control: drag it up and Input rises while Output falls by the same amount, so you hear the valve work harder and not simply more level. Turn it off and each ring is its own. The link is the editor's: automation of Input from your host moves Input alone.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, so you hear what the glow does to the tone and are not fooled by its being louder or quieter. It works before Output and moves over a few tenths of a second, so it never pumps.

### Quality

A valve adds harmonics, and pushed hard it adds them high enough that at an ordinary sample rate the highest would fold back down as tones that were never played. Stillglow runs its valves at a higher rate inside where there is room. Two settings say how, in Settings (the button with two sliders), under the line that says they are Stillglow's own.

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto: it follows how far up its curve each valve is driven, held note or not, and spends only what would be heard.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters and a more exact valve. **As playing** uses the Oversampling setting, and the rest are a rate by hand.

**Filters**, in Settings beside them, is for playing through Stillglow live. **In step**, where it starts, is Stillglow as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Stillglow adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 10% of a core at 48 kHz, where Light takes under 1%, and 15% at 96 kHz and 37% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Stillglow starts, and sets every Stillglow open in the project to match: **For Stillglow**. **For every DAP plugin** does the same for all of ours that have these settings.

![Quality, in Settings, in the light theme](images/quality.png)

Stillglow comes out a little late for this: 39 samples while playing and 65 when rendering, at 48 kHz. It tells your host, which lines the other tracks up with it.

### Left and right

Each side has its own valve, and both are worked by the one stillness, read from the middle of the sound: a held note glows on both sides alike. Stillglow never splits the sound into middle and side.

## Troubleshooting

**Nothing glows.** Stillglow has to hear one note at a time between G2 and the top of a soprano, or a chord with **Chords** chosen. A drum, or a bass under G2, is never held. Watch the columns along the foot of the glass: if they stay low on a held note, raise **Steady** (the note may be wavering more than it allows) or shorten **Settle**.

**Every note glows, runs too.** **Settle** is shorter than the notes of the run, or **Let go** longer than the gaps between them. Lengthen Settle or shorten Let go.

**The held notes get quieter.** A valve pushed hard flattens the note's peaks and gives some of its level to the harmonics; the push is taken off a quiet sound, not a loud one. Turn on **Match**, or bring **Held** down.

## Sending

Any DAP plugin that listens to a sidechain can listen to Stillglow, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Stillglow from the list. Picking it there also works on its own: Stillglow is then switched on for you.

What you hear from Stillglow is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Stillglow makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Stillglow". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Stillglow's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Stillglow start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Stillglow alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Stillglow's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Stillglow stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Stillglow in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Stillglow starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Stillglow alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Stillglow's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Stillglow needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. Settle, Let go, Steady and In rests link with the same settings in Stillroom and Stillwide, and the tube window's with any other DAP plugin with a valve. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
