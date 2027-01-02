# Grit Iron

Grit Iron is a transformer whose core crackles. Iron is magnetised in small regions, and the walls between them do not slide smoothly as the sound moves through the core: they stick on flaws in the metal, then break free all at once and stick again. Each break is a click. That is Barkhausen noise, far too quiet to hear in a real transformer. Grit Iron turns it up.

The clicks follow the core's flux, which is the sound added up over time, so it is the low end that makes them. A bass line crackles and a hi-hat as loud hardly does. After each turn of the bass's swing the walls hold until the flux has come back far enough to pull them free, so each swing starts clean and crackles as it crosses, in time with the note. A swing too small to free them makes no grit at all, and where the core is full the clicks thin out again.

![The editor at its defaults](images/editor.png)

## Getting started

Put Grit Iron on something with a low end: a bass, a drum bus, a synth pad, a whole mix. At its defaults the louder bass notes crackle and the quiet ones do not. Raise **Crackle** for more grit, lower **Pinning** to let quieter swings crackle too, and set **Grain** and **Tone** for what the grit sounds like. **Grit alone** plays the crackle by itself, which is the quickest way to hear what is making it.

### The picture

The dark glass shows the core's loop as a staircase.

The dashed curve in the middle is the curve the core bends on: steep in the middle and flat at both ends, where the core is full. Either side of it is the loop that **Pinning** makes. The domain walls stand still until the flux has pulled them that far, so as the flux rises the core follows the curve set to the right, and as it falls the curve set to the left. The wider Pinning, the wider the loop.

Over it, in ink, is the sound's own flux walked along the loop: one and a half swings of a low note as loud as **In**, or while sound plays, the last moments of the sound itself. Where the walls are pinned the walk runs flat across the loop; where they break free it climbs or falls in steps, and each step is a click. Under it, how many breaks that stretch took, or that the walls stayed pinned.

![Too quiet to free the walls: pinned, no breaks](images/pinned.png)

![Coarse grain: one big step, in the light theme](images/coarse.png)

On the right is the grit lately: how loud the sound came in, dashed, and the grit it made, in columns, up to **Now**.

At the left of the glass, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

The glass is also a control: drag it across for Pinning and up for Crackle. Double-click it to put both back.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![Pinning being dragged: the loop and its walk turn purple](images/held.png)

![Grain being dragged, in the light theme](images/held-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Grit Iron\Presets`. Grit Iron comes with five: Grit on the bass, Only the loud swings, Few big pops, Fine fizz on steel and The kick crackles it.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Grit

**Crackle** is how loud the grit is, from 0 to 100%. At 0% Grit Iron is a plain transformer, exactly. The grit is added to what the core makes, so it is under the Mix with the rest of the effect.

**Pinning** is how far the flux must come back after it turns before the walls break free, from 0 to 1 on the core's own scale, where a full level note at the core's **Size** swings it one either way at Drive 25%. Each swing of a note starts clean for that long and crackles after. A note whose whole swing is less than twice Pinning never crackles, however long it plays. Low, and nearly everything with a low end crackles; high, and only the loudest swings do. At 0 every bit of flux crackles, and the grit follows the low end closely.

**Grain** is many fine clicks or a few big ones, from 0 to 100%, at the same loudness. At 0% about four thousand avalanches are let go for each unit the walls travel, and the grit is a fine fizz; at 100% about a dozen, and it is a handful of pops. Their sizes are spread the way avalanches in iron are: many small, a few large.

**Tone** is where the clicks are heard, from 500 Hz to 12 kHz: low thuds to a fine fizz. The clicks are heard through a band round it.

**Grit alone**, at the foot of the sheet, plays the crackle by itself in place of the core, for setting the grit by ear. Mix still blends it with the sound that came in.

![The grit alone](images/alone.png)

Each side has its own core and its own walls, so the two sides crackle apart: a sound in the middle makes grit that is wide.

### Sidechain

**Sidechain**, at the foot of the sheet, hands the flux to another track. Route that track to Grit Iron's sidechain input in your host (the second input, named Sidechain), then switch it on. That track's low end now pulls the walls, and this track's own sound only passes through the core. So a kick on another channel can make the vocal's core crackle on each beat. The sidechain itself is never heard. With it on and nothing routed, nothing crackles. The picture still walks this track's own flux: the page is not sent the sidechain.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Grit Iron in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain making the core crackle](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what pulls the walls. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is counted: all of it in **Stereo**, each side its own, or its **Middle** or its **Sides** alone. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them less is counted the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Grit Iron makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself or makes it late: it changes only what pulls the walls. With Input chosen the same goes for this track's own sound: following from 40 Hz up, a sub that would fill the core no longer crackles it.

![The Sidechain sheet: the sidechain's middle, from 40 to 300 Hz](images/follow.png)

### The transformer window

**Transformer**, at the foot of the sheet, opens a window on the core. Every plugin of ours with a transformer has this same window. A dot on the button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window. In Grit Iron the core is also what crackles, so each setting here changes the grit as well as the tone.

![The transformer window, set as an O-12 kind](images/transformer.png)

**Character** sets the whole window in one step, after a kind of transformer: a T14 microphone output, an O-12 ouncer, a gapped LO1166 output, a clean nickel input or a big steel output. They are places to start from, not copies of a part.

**Drive** is how hard the sound is pushed into the core, from 0 to 100%, and is also on the sheet. Grit Iron starts it at 50%, so the core bends as it crackles. The more Drive, the further the sound swings along the core's curve: the more of it gets past **Pinning**, and the more crackle, as well as more of the core's own thickening.

**Size** is how much iron there is: the note at which a full level fills the core, from 20 Hz to 1 kHz. The lower the note, the further it swings the core, and the more it crackles: a bass crackles far more than a high part at the same level. Raise Size to let the low mids crackle too.

**Iron** is what the core is made of, from nickel at 0% to steel at 100%. Nickel holds straight until a sudden knee, so it crackles evenly right up to the top of a loud swing and then stops. Steel bends sooner and more gently, so its crackle thins out earlier as the swing climbs.

**Source** is how much what feeds the core resists, from 0 to 100%: more of the core's bend is heard, and less bass until the sound is loud.

**Grip** is a standing current in a gapped core, from 0 to 100%: the core leans one way before the sound comes, which adds even harmonics of its own and gives up some bass. It changes the tone; the crackle is counted from the sound's own flux.

**Top** brings the windings' resonance down into hearing, from 0 to 100%, and **Ring** is how little the load damps it, from 0 to 100%: a smooth roll at the top, or a peak with an edge.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Grit Iron changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Output

**Mix** blends what Grit Iron makes with the sound that came in, from 0 to 100%.

**Input** and **Output** are the two rings of the knob on the glass, under "Level". The inner ring is Input: the level of the sound as it comes in, before anything else, from -24 to +24 dB. The more of it, the further the sound swings the core and the more it crackles. A sidechain is left as it comes. The outer ring is Output: the level after everything else, from -24 to +24 dB. Each ring fills from the top, to the right for more and to the left for less. The number in the middle is Input's, and Output's while you are on the outer ring.

![Input up and Output down by the same](images/levels.png)

**Link levels** is the round button at the foot of the knob, and it starts on. With it on the whole knob is one control: drag it up and Input rises while Output falls by the same amount, so you hear the core work harder and not simply more level. Turn it off and each ring is its own: drag on the inner ring for Input, on the outer for Output. The wheel, the arrow keys, Shift for fine moves and a right click all work on a ring as they do on a number. The link is the editor's: automation of Input from your host moves Input alone.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, so you hear what the core and its grit do and are not fooled by their being louder. It works before Output, and moves over a few tenths of a second, so it never pumps.

### Quality

The core bends the sound, and bending makes a little above the top of hearing that would fold back down as tones that were never played. Grit Iron runs the core at a higher rate inside where there is room for it. Two settings say how, in Settings (the button with two sliders), under the line that says they are Grit Iron's own.

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto: it follows how far up the core each side is driven, and spends only what would be heard. The grit itself is made at the plain rate: clicks are not a bend, and nothing of them folds back.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters. **As playing** uses the Oversampling setting, and the rest are a rate by hand.

**Filters**, in Settings beside them, is for playing through Grit Iron live. **In step**, where it starts, is Grit Iron as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Grit Iron adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 10% of a core at 48 kHz, where Light takes 1%, and 19% at 96 kHz and 38% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Grit Iron starts, and sets every Grit Iron open in the project to match: **For Grit Iron**. **For every DAP plugin** does the same for all of ours that have these settings.

Grit Iron comes out a little late for this: 39 samples while playing and 65 when rendering. It tells your host, which lines the other tracks up with it.

### Left and right

Each side has its own core, its own walls and its own grit. A sound panned hard left crackles the left alone. Grit Iron never splits the sound into middle and side.

## Troubleshooting

**Nothing crackles.** The sound's swing is inside Pinning: lower **Pinning**, raise **Drive** or Input, or lower nothing and raise **Size** if the part has little low end. Turn on **Grit alone** to hear whatever grit there is. With Sidechain on, check that a track is routed to it.

**It crackles on everything.** Raise **Pinning** so only the louder swings crackle, or lower Drive.

**The grit is too loud on the peaks.** Lower **Grain**: the same loudness spread over many small clicks has lower peaks than a few big ones.

## Sending

Any DAP plugin that listens to a sidechain can listen to Grit Iron, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Grit Iron from the list. Picking it there also works on its own: Grit Iron is then switched on for you.

What you hear from Grit Iron is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Grit Iron makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Grit Iron". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Grit Iron's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Grit Iron start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Grit Iron alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Grit Iron's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Grit Iron stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Grit Iron in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Grit Iron starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Grit Iron alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Grit Iron's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Grit Iron needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. The transformer window's settings link with the same settings in any other DAP plugin with a transformer. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
