# Lodestone

Lodestone is a transformer whose core remembers the last hit. Each hit of the sound magnetises the core the way the hit swung: a drum pushed one way leaves the core leaning that way, one pulled the other way leaves it leaning the other. What follows plays through a core that leans, so it comes out with even harmonics, a fuller and more lopsided tone, and with them turned over when the core leans the other way.

The sound that follows the hit wipes the memory as it plays, the louder the faster, the way a fading tone takes the magnetism out of a tape head. Silence keeps it. So a hard hit colours the quiet note after it, even across a rest, a soft hit leaves the core as it was, and a note that rings on cleans itself as it goes.

![The editor at its defaults](images/editor.png)

## Getting started

Put Lodestone on something with hits and something after them: a bass with a kick in it, a drum bus, a plucked part, a piano. At its defaults each hard hit marks the core and the next notes carry the mark. Raise **Drive** to hear the core more, raise **Memory** for a deeper mark, and set **Wipe** and **Hold** for how long it lasts.

### The picture

The dark glass shows the core and its memory.

On the left is the core's curve: how it gives under the sound, steep in the middle and flat at both ends. The dashed curve is the core with nothing kept, even either way. The solid curve is the core as the last hit has left it, bent round where it now leans, with a dot where it rests. The heavy stretch is how far a full note at the core's **Size** swings it at this Drive. Under it, which way the core leans and how far, as a share of the most a hit can leave.

On the right is the memory over time, up for a core leaning up and down for one leaning down. The soft line is a story told with your settings: a hard hit, a note that rings and dies, a rest, and a softer hit the other way. You see the hit write the memory, the ringing note wipe some of it, the rest hold it, and the softer hit take some back. The columns along the foot are that story's sound. The ink line ends at **Now**, where the core's memory really is: while sound plays it draws the last few seconds, jumping at each hit and sliding as the sound wipes it.

![Nothing kept: the core even](images/even.png)

![Leaning down, after a hit the other way, on a steel core](images/down.png)

At the left of the glass, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

The glass is also a control: drag it across for Wipe and up for Memory. Double-click it to put both back.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![Wipe being dragged: the story wiped sooner](images/held.png)

![Memory being dragged, in the light theme](images/held-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Lodestone\Presets`. Lodestone comes with four: The drum marks the bass, Kept through the rests, Wiped as it rings and Steel remembers.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Memory

**Memory** is how much of a hit's swing the core keeps after it, from 0 to 100%. A hit that drives the core hard leaves nearly all of this; a gentle one leaves less. At 0% nothing is kept and Lodestone is a plain transformer. A harder hit always writes over what is there. A softer hit the same way leaves it alone. A softer hit the other way pulls it back, by as much as it is softer: a magnet's memory is only rewritten by a bigger swing.

**Sense** is how far a sound must leap over its own recent level to count as a hit, from 3 to 24 dB. Low, and every note's start is a hit. High, and only the sharpest drum is. A sound that swells in is never a hit, however loud it gets.

**Wipe** is how fast the sound that follows a hit wipes the memory, from 0 to 100%. The louder that sound, the faster: at 100% a full level note halves the memory in a sixtieth of a second, and one a tenth as loud in a sixth. At 0% nothing the sound does wipes it, and only Hold lets it go.

**Hold** is how long the memory lasts through silence, from 0.1 to 60 seconds: the time it takes to fall to about a third. Long, and a hit before a rest colours whatever plays after it. Short, and the memory lives only as long as the note it was left on.

![Kept through the rests: Memory full, Wipe at nought, Hold at a minute](images/kept.png)

### Sidechain

**Sidechain**, at the foot of the sheet, hands the hits to another track. Route that track to Lodestone's sidechain input in your host (the second input, named Sidechain), then switch it on. That track's hits now write the memory, each the way it swung, and this track's own hits write nothing. This track's own sound still wipes it. So a kick on another channel can magnetise the core a bass plays through. The sidechain itself is never heard. With it on and nothing routed, nothing writes the memory and the core stays as it was.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Lodestone in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain writing the memory, leaning down](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what the hits are heard in. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: all of it in **Stereo**, each side following its own, or its **Middle** or its **Sides** alone. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the effect hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Lodestone makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself or makes it late: it changes only what the effect follows. With Input chosen the same goes for this track's own sound: following up to 200 Hz, only its low hits magnetise the core.

![The Sidechain sheet: the sidechain's low end, from 40 to 300 Hz](images/follow.png)

### The transformer window

**Transformer**, at the foot of the sheet, opens a window on the core. Every plugin of ours with a transformer has this same window. A dot on the button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window. In Lodestone it is the core that remembers, so each setting here also changes how the memory is heard.

![The transformer window, set as an O-12 kind](images/transformer.png)

**Character** sets the whole window in one step, after a kind of transformer: a T14 microphone output, an O-12 ouncer, a gapped LO1166 output, a clean nickel input or a big steel output. They are places to start from, not copies of a part.

**Drive** is how hard the sound is pushed into the core, from 0 to 100%, and is also on the sheet. Lodestone starts it at 50%, because a core that is never pushed changes nothing heard however it leans. The more Drive, the more the memory is heard, and the more of the core's own thickening with it.

**Size** is how much iron there is: the note at which a full level fills the core, from 20 Hz to 1 kHz. The lower the note, the sooner it fills the core, and the more of a hit's swing goes into the memory: a low drum marks the core far more than a high one at the same level.

**Iron** is what the core is made of, from nickel at 0% to steel at 100%. Nickel holds straight until a sudden knee, so a leaning nickel core is heard on louder notes. Steel bends sooner and more gently, so its memory is heard on quieter ones.

**Source** is how much what feeds the core resists, from 0 to 100%: more of the core's bend is heard, and less bass until the sound is loud.

**Grip** is a standing current in a gapped core, from 0 to 100%: the core leans one way before any hit, which adds even harmonics of its own and gives up some bass. A hit's memory adds to it, or takes from it when the hit swung the other way.

**Top** brings the windings' resonance down into hearing, from 0 to 100%, and **Ring** is how little the load damps it, from 0 to 100%: a smooth roll at the top, or a peak with an edge.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Lodestone changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Output

**Mix** blends what Lodestone makes with the sound that came in, from 0 to 100%.

**Input** and **Output** are the two rings of the knob on the glass, under "Level". The inner ring is Input: the level of the sound as it comes in, before anything else, from -24 to +24 dB. The more of it, the harder each hit drives the core and the deeper its mark. A sidechain is left as it comes. The outer ring is Output: the level after everything else, from -24 to +24 dB. Each ring fills from the top, to the right for more and to the left for less. The number in the middle is Input's, and Output's while you are on the outer ring.

![Input up and Output down by the same](images/levels.png)

**Link levels** is the round button at the foot of the knob, and it starts on. With it on the whole knob is one control: drag it up and Input rises while Output falls by the same amount, so you hear the core work harder and not simply more level. Turn it off and each ring is its own: drag on the inner ring for Input, on the outer for Output. The wheel, the arrow keys, Shift for fine moves and a right click all work on a ring as they do on a number. The link is the editor's: automation of Input from your host moves Input alone.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, so you hear what the memory does to the tone and are not fooled by its being louder. It works before Output, and moves over a few tenths of a second, so it never pumps.

### Quality

The core bends the sound, and bending makes a little above the top of hearing that would fold back down as tones that were never played. Lodestone runs the core at a higher rate inside where there is room for it. Two settings say how, in Settings (the button with two sliders), under the line that says they are Lodestone's own.

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto: it follows how far up the core each side is driven, a leaning core included, and spends only what would be heard.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters. **As playing** uses the Oversampling setting, and the rest are a rate by hand.

**Filters**, in Settings beside them, is for playing through Lodestone live. **In step**, where it starts, is Lodestone as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Lodestone adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 12% of a core at 48 kHz, where Light takes 1%, and 25% at 96 kHz and 47% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Lodestone starts, and sets every Lodestone open in the project to match: **For Lodestone**. **For every DAP plugin** does the same for all of ours that have these settings.

Lodestone comes out a little late for this: 39 samples while playing and 65 when rendering. It tells your host, which lines the other tracks up with it.

### Left and right

Each side has its own core and its own memory, written by its own hits: a hit panned hard left marks the left core alone. A sound in the middle marks both alike. Lodestone never splits the sound into middle and side.

## Troubleshooting

**Nothing changes.** Lodestone is heard only through a driven core: check that **Drive** is up. Then check that the sound has hits: raise **Sense** if every note's start is counted and the memory never settles, or lower it if nothing is counted. A sound with no rests and no hits is a plain transformer here.

**The colour sticks around too long.** Raise **Wipe**, or shorten **Hold** if it is lasting through the rests.

**Hits that swing both ways cancel out.** That is the memory doing its job: a softer hit the other way takes some back. Use the sidechain to let one steady drum do the writing.

## Sending

Any DAP plugin that listens to a sidechain can listen to Lodestone, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Lodestone from the list. Picking it there also works on its own: Lodestone is then switched on for you.

What you hear from Lodestone is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Lodestone makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Lodestone". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Lodestone's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Lodestone start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Lodestone alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Lodestone's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Lodestone stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Lodestone in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Lodestone starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Lodestone alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Lodestone's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Lodestone needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. The transformer window's settings link with the same settings in any other DAP plugin with a transformer. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
