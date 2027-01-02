# Shiver

Shiver is a valve whose grid shivers. Inside a preamp valve the grid is a fine wire wound round two rods, and in a vacuum almost nothing damps it. Stand the valve near the loudspeaker it feeds and the sound shakes the wire, which rings at a few thousand hertz; as it moves, the gap between the wire and the cathode changes, and with it the valve's gain. That is microphony, the fault an EF86 in an old guitar amplifier is known for. Shiver plays it on purpose.

What comes out of Shiver is the loudspeaker. Each hit shakes the wire, and the notes after it shimmer as the wire pulls the valve's gain up and down, then settle as it rings down. You can hear the wire's own ring too, a tiny bell after each hit. And because what comes out shakes the wire again, the loop can hold itself up: turned far enough, the ring never dies and the valve howls at the wire's pitch, as a real amplifier does beside a bad valve.

![The editor at its defaults](images/editor.png)

## Getting started

Put Shiver on something with hits and something that sustains between them: a drum bus with a pad under it, a guitar, a piano, a vocal with a snare in the room. At its defaults the hits make what follows them shimmer for a moment. Raise **Sway** for more shimmer, **Ring** for a longer one, and **Shake** for the wire to answer quieter sounds as well. Lower **Pitch** for a darker, slower ring.

### The picture

The dark glass shows the valve's grid and its ring.

On the left is the grid itself: the wire wound between its two rods, one half-turn above the next. Dashed is where the wire rests. Solid is where it is now, each half-turn bent in its middle as far as the wire is ringing, neighbours the other way, as a wire held at both ends bends. Under it, **Wire** says how far it moves, as a share of the most the gap to the cathode can close. With Spread up, the lower half (the right side's valve) is drawn a little out of step with the upper.

![At rest: nothing playing, the wire still](images/still.png)

On the right is the ring over four seconds, from 0 to -60 dB. The dashed line is how fast the wire alone would fall silent after a hit: Ring. The solid line is how fast it really falls, with the loop from the loudspeaker closed at these settings: the loop gives back part of what the wire loses, so it rings longer. When the loop gives back as much as it takes, the solid line runs flat along the top and the line above says it howls. The columns are how far the wire has really moved over the last four seconds, up to now at the right.

![Holding the wire up: Shake and Ping high enough that it howls](images/howl.png)

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it. Drag the picture itself across for Ring and up for Shake.

![Ring being dragged: the ring lasts longer](images/held.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one: `1.2k` for Pitch is 1200 Hz. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Shiver\Presets`. Shiver comes with five: Shaken on the backbeat, A loose wire, Low and wide, On the edge and Howl.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### The wire

**Shake** is how hard the sound coming out shakes the grid wire, from 0 to 100%. At 0% the wire never moves and Shiver is the plain valve. Higher, and quieter sounds move it too; at the defaults a hit near full scale throws it as far as it goes.

**Pitch** is where the wire rings, from 300 Hz to 8 kHz. It is the first way the wire bends; it also bends at 2.76 and 5.40 times that, as a wire clamped at both ends does, more faintly and dying faster. An EF86's grid rings near 2.8 kHz, where it starts.

**Ring** is how long the wire rings once shaken, from 0.02 to 4 seconds, to fall 60 dB, if nothing fed it back. With the loop closed it rings longer: the line on the glass and the words above it say how long.

**Sway** is how far the wire's movement moves the valve's gain, from 0 to 100%. This is the shimmer: every note going through grows faint copies of itself a wire's pitch above and below, which come and go with the ring. At 100% a wire thrown its furthest moves the gain all the way, from nothing to twice: a fault at its worst.

**Ping** is how much of the wire's own ring is heard, from 0 to 100%: the voltage it makes on the grid by moving, heard as a small bell after a hit. What you hear of it goes out of the loudspeaker too, so Ping is also how much the wire feeds itself.

Shake and Ping together close the loop. When Shake times Ping is past 40% the loop gives back as much as it takes, a ring holds itself up, and the valve howls at the wire's pitch. It grows until the wire meets the end of its travel, which holds it at about -18 dB at Ping 100%, under the music and not over it. Bring either down and it rings away. The loudspeaker is set a whole number of the wire's swings away, never nearer than a millisecond and a half, so that whatever the Pitch it is these two alone that decide.

**Spread** is how far apart the two sides' wires ring, from 0 to 100%: the right one higher, by up to 12%, as two valves of one type never ring quite alike. At 0% the two sides are one; higher, a mono sound comes out with a shimmer that moves across the stereo field.

### Sidechain

**Sidechain**, at the foot of the sheet, hands the shaking to another track. Route that track to Shiver's sidechain input in your host (the second input, named Sidechain), then switch it on. That track now shakes the wires, each side by the same side of it, and this track's own sound shakes nothing: a kick on the same stand rings the vocal's valve. The sidechain itself is never heard. With it on and nothing routed, nothing shakes the wire and Shiver is the plain valve.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Shiver in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain shaking the wire](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what shakes the wire. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: all of it in **Stereo**, each side following its own, or its **Middle** or its **Sides** alone. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the effect hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Shiver makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself or makes it late: it changes only what the effect follows. With Input chosen the same goes for the loudspeaker's own sound on its way back to the wire.

![The Sidechain sheet: the sidechain's low end, from 40 to 300 Hz](images/follow.png)

### The tube window

**Tube**, at the foot of the sheet, opens a window on the valve itself. Every plugin of ours with a valve in it has this same window. It draws the curve its settings make; the dashed line is a sound left alone. A dot on the Tube button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window. In Shiver everything the wire does goes through this valve.

![The tube window, set as an EF86 pentode, open](images/tube.png)

**Character** is a list of settings of the whole window, each after a kind of valve stage: an EF86 as a pentode, open or tight; an EF86 strapped as a triode; a 12AX7 stage; a starved plate; a push-pull pair. Choosing one sets everything in the window in one step, which one undo takes back. They are places to start from, not copies of a part.

**Stage** is how the valve is wired. **Pentode**, where it rests, has a curve that is the same either side, so it adds odd harmonics. **Triode** is lopsided: it adds the second harmonic at any level, cuts off on the way down, and its top is a little darker. **Strapped** is a pentode wired as a triode, between the two.

**Bias** is where on its curve the valve rests, from -100 to 100%. Off 0% it adds even harmonics.

**Grid** is how suddenly the top half of the curve gives out, from 0 to 100%. Higher is harder and brighter.

**Bloom** is what a loud sound leaves behind, from 0 to 100%: after a hit the sound is thinner for a moment and then fills out again.

**Feedback** is how much the stage holds itself straight, from 0 to 100%. Higher is cleaner and firmer up to the point where it runs out.

**Sag** is how far a held loud sound eases back, from 0 to 100%, as a valve's supply droops under load. A howl sags with it.

**Glow** is how high the harmonics the valve adds sit, from 0 to 100%. Only what the curve adds is made brighter.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the shimmer in the top and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

Only what Shiver changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms, as the bands you have drawn need. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Output

**Mix** blends what Shiver makes with the sound that came in, from 0 to 100%. The wire still rings at 0%; it is only not heard.

**Input** and **Output** are the two rings of the knob on the glass, under "Level". The inner ring is Input: the level of the sound as it comes in, before anything else, from -24 to +24 dB. The more of it, the harder the valve is driven, and the harder what comes out shakes the wire. A sidechain is left as it comes. The outer ring is Output: the level after everything else, from -24 to +24 dB. Each ring fills from the top, to the right for more and to the left for less. The number in the middle is Input's, and Output's while you are on the outer ring.

![Input up and Output down by the same](images/levels.png)

**Link levels** is the round button at the foot of the knob, and it starts on. With it on the whole knob is one control: drag it up and Input rises while Output falls by the same amount, so you hear the valve work harder and not simply more level. Turn it off and each ring is its own. The link is the editor's: automation of Input from your host moves Input alone.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, so you hear what the wire does to the tone and are not fooled by its being louder. It works before Output and moves over a few tenths of a second, so it never pumps. A howl with nothing coming in is not matched: there is nothing to match it to.

### Quality

A valve adds harmonics, and the wire's sway adds copies of every note a few thousand hertz up; at an ordinary sample rate the highest of them would fold back down as tones that were never played. Shiver runs its valves, and the wire's hold on them, at a higher rate inside where there is room. Two settings say how, in Settings (the button with two sliders), under the line that says they are Shiver's own.

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto: it follows how far up its curve each valve is driven and spends only what would be heard.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters and a more exact valve. **As playing** uses the Oversampling setting, and the rest are a rate by hand.

**Filters**, in Settings beside them, is for playing through Shiver live. **In step**, where it starts, is Shiver as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Shiver adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 11% of a core at 48 kHz, where Light takes 2%, and 23% at 96 kHz and 41% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Shiver starts, and sets every Shiver open in the project to match: **For Shiver**. **For every DAP plugin** does the same for all of ours that have these settings.

![Quality, in Settings](images/quality.png)

Shiver comes out a little late for this: 39 samples while playing and 65 when rendering. It tells your host, which lines the other tracks up with it.

### Left and right

Each side has its own valve and its own wire, and each wire is shaken by its own side's loudspeaker: a hit panned hard left rings the left wire alone. Shiver never splits the sound into middle and side.

## Troubleshooting

**Nothing changes.** The wire is shaken by what comes out at a few thousand hertz, so a dark sound with no hits barely moves it. Raise **Shake**, or Input on the knob, or lower **Pitch** toward where the sound has something to give. Watch Wire under the grid.

**It howls and will not stop.** Shake and Ping together are past the point where the loop holds itself up; the words over the ring say so. Bring either down. A howl carries on through silence, as a real one does.

**The shimmer sounds like a fault.** It is one, on purpose. Lower **Sway**, shorten **Ring**, or set the Mix by band so only the top of the sound carries it.

## Sending

Any DAP plugin that listens to a sidechain can listen to Shiver, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Shiver from the list. Picking it there also works on its own: Shiver is then switched on for you.

What you hear from Shiver is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Shiver makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Shiver". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Shiver's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Shiver start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Shiver alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Shiver's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Shiver stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Shiver in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Shiver starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Shiver alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Shiver's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Shiver needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. The tube window's settings link with the same settings in any other DAP plugin with a valve. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
