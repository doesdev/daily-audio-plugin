# Ironside

Ironside winds the sides of a stereo sound on a transformer core that the middle fills. The middle goes through the core. The sides go through a second winding on it, a choke across their path, which holds back only their deepest lows while the core is empty. When the middle's bass fills the core, the choke gives way and the sides' corner climbs: their lows thin out, on each swing of the bass, and come back as it lets go.

A core fills on flux, the sound added up over time, so a low note fills it far sooner than a high one at the same level. A kick or a bass line clears room in the sides. A vocal at the same level barely touches them. The middle is never heard in the sides, and a mono sound, which has no sides, comes out exactly as it went in.

![The editor at its defaults](images/editor.png)

## Getting started

Put Ironside on a stereo bus or track with weight in the middle (a kick, a bass) and something wide with low middle in it (pads, a stereo synth, doubled guitars, a room). At its defaults the sides give way to the bass. Raise **Fill** until the sides make the room you want, then set **Ceiling** for how far up their lows may go and **Recover** for how fast they come back.

### The picture

The dark glass shows the two windings on one core.

On the left is the core's curve: steep in the middle, flat at both ends. The solid stretch is how far up it the middle has filled the core, either way, and the dot is where it stands. The dotted line through the dot is the curve's slope there, which is how much the sides' winding gets through: steep is open, flat is shut. Under it, how open the core is, as a share.

On the right is what the sides' path does to each frequency, from 10 Hz to 20 kHz, down to 27 dB. The dashed curve is where the sides' corner sits with the core empty, at **Corner**. The solid curve is where the middle has pushed it now, with a dot where the sides are 3 dB down and its frequency written under it. The columns between the two are what the middle has taken from the sides. The dotted line with **Ceiling** beside it is as high as the corner can go. Short ticks under the panel show where the corner has been over the last few seconds.

At the left of the glass, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

The glass is also a control: drag it across for Corner and up for Fill. Double-click it to put both back.

![Nothing in the middle: the core empty and the sides untouched](images/empty.png)

The picture is told how full the core is thirty times a second, so it shows where the corner is held. The opening and shutting at each swing of the bass is faster than that. You hear it, but the picture does not show it.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![Corner being dragged](images/held.png)

![Fill being dragged, in the light theme](images/held-light.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. **Balance** rests in the middle of its range, so its line fills from its default. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Ironside\Presets`. Ironside comes with four: Bass makes room, Grain on every swing, Slow steel and Gentle thinning.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Core

**Fill** is how hard the middle's flux fills the core the sides are wound on, from 0 to 100%. At 0% the sides feel nothing and Ironside leaves them as they are. At 50%, where it rests, a bass at -12 dB at the core's size all but shuts the core. At 100% a quiet bass does.

**Recover** is how long the core takes to let the sides back after the middle fills it, from 0 to 500 ms. It closes at once whatever this is. At 0 the sides open and shut twice in every wave of the bass, at its crests either way up, which is heard as a grain in the stereo image. Longer, and the sides stay thinned through the note and come back smoothly after it, more like a duck.

### Sides

**Corner** is where the sides' lows start to go with the core empty, from 10 to 300 Hz. Below it they fall away at 6 dB an octave. With nothing in the middle this is all Ironside does to the sides.

**Ceiling** is the highest the middle can push the sides' corner, from 0.2 to 5 kHz. The corner climbs as the core shuts: half as open, twice as high. It never goes past Ceiling, so the sides' upper range is always kept. Low, and only the sides' lows give way. High, and a full core thins the sides up into their middle.

![Steel, with Fill and Ceiling raised](images/steel.png)

### Sidechain

**Sidechain**, at the foot of the sheet, hands the filling to another track. Route that track to Ironside's sidechain input in your host (the second input, named Sidechain), then switch it on. The middle of that track now fills the core, and nothing of this track's own does: a kick on another channel can clear room in a pad's sides. The sidechain itself is never heard. With it on and nothing routed, nothing fills the core and the sides pass at Corner.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Ironside in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain filling the core](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what fills the core. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the effect hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Ironside makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen. The same switch is the Followed pill beside Both, Mid and Side on the glass.

None of this filters the sound itself or makes it late: it changes only what the effect follows. With Input chosen the same goes for this track's own sound: Sides fills the core from its sides in place of its middle.

![The Sidechain sheet: the sidechain's low end, from 40 to 300 Hz](images/follow.png)

### The transformer window

**Transformer**, at the foot of the sheet, opens a window on the core itself. In Ironside it is the core both windings are on, so it shapes two things: what the middle hears of the core, and how the core fills for the sides. Everything in it rests where the middle passes untouched. A dot on the button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window. Every plugin of ours with a transformer has this same window.

![The transformer window, set as an O-12 kind](images/transformer.png)

**Character** sets the whole window in one step, after a kind of transformer: a T14 microphone output, an O-12 ouncer, a gapped LO1166 output, a clean nickel input or a big steel output. They are places to start from, not copies of a part.

**Drive** is how hard the middle is pushed into the core for its own sound, from 0 to 100%: the lows thicken and then fold. It is the middle's colour only. How hard the core fills for the sides is Fill.

**Size** is how much iron there is: the note at which a full level fills the core, from 20 Hz to 1 kHz. It is the same core for both windings, so it also says which notes in the middle thin the sides. At 60 Hz, where it rests, the kick and the bass do. Raised, the low mids join in.

**Iron** is what the core is made of, from nickel at 0% to steel at 100%. Nickel holds straight until a sudden knee. Steel bends sooner and more gently, so it starts to thin the sides on a quieter bass, and it lags behind the sound.

**Source** is how much what feeds the core resists, from 0 to 100%: more of the core's bend is heard on the middle, and less of its bass until it is loud.

**Grip** is a standing current in a gapped core, from 0 to 100%: the core leans one way, which adds even harmonics to the middle and gives up some of its bass. It also leans the core the sides read, so one half of a wave shuts it sooner than the other.

**Top** brings the windings' resonance down into hearing, from 0 to 100%, and **Ring** is how little the load damps it, from 0 to 100%: a smooth roll at the top of the middle, or a peak with an edge.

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

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Ironside changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Output

**Mix** blends what Ironside makes with the sound that came in, from 0 to 100%. It mixes both halves: the middle as the core left it and the sides as the choke left them.

**Input** and **Output** are the two rings of the knob on the glass, under "Level". The inner ring is Input: the level of the sound as it comes in, before anything else, from -24 to +24 dB. The more of it, the further the middle fills the core. A sidechain is left as it comes. The outer ring is Output: the level after everything else, from -24 to +12 dB. Each ring fills from the top, to the right for more and to the left for less. The number in the middle is Input's, and Output's while you are on the outer ring.

![Input up and Output down by the same](images/levels.png)

**Link levels** is the round button at the foot of the knob, and it starts on. With it on the whole knob is one control: drag it up and Input rises while Output falls by the same amount, so you hear the core work harder and not simply more level. Turn it off and each ring is its own: drag on the inner ring for Input, on the outer for Output. Turn it on again and the two go on together from where they are. The wheel, the arrow keys, Shift for fine moves and a right click all work on a ring as they do on a number. The link is the editor's: automation of Input from your host moves Input alone.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, so you hear what a setting does to the tone and are not fooled by its being quieter. Thinning the sides takes level away, and Match puts it back over the whole sound. It works before Output, and moves over a few tenths of a second, so it never pumps.

### Quality

The choke's corner moves very fast, and the core bends the middle. Both make a little above the top of hearing that would fold back down as tones that were never played. Ironside runs both at a higher rate inside where there is room for it. Two settings say how, in Settings (the button with two sliders), under the line that says they are Ironside's own.

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto. It spends only what would be heard: the middle's rate follows how far up the core it is driven, and the sides' rate follows how hard the core has shut.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters. **As playing** uses the Oversampling setting, and the rest are a rate by hand.

**Filters**, in Settings beside them, is for playing through Ironside live. **In step**, where it starts, is Ironside as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Ironside adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 6% of a core at 48 kHz, where Light takes under 1%, and 9% at 96 kHz and 23% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Ironside starts, and sets every Ironside open in the project to match: **For Ironside**. **For every DAP plugin** does the same for all of ours that have these settings.

Ironside comes out a little late for this: 39 samples while playing and 65 when rendering. It tells your host, which lines the other tracks up with it.

## Troubleshooting

**Nothing changes.** Ironside only thins the sides, so a mono track, or one with nothing wide in its low end, passes as it is. Check that something in the middle is low and loud enough to fill the core: raise Fill, or lower Size in the transformer window to let the low mids fill it too.

**The sides got thin all the time.** Corner is high, or Recover is long against a busy bass. Bring either down.

**It sounds gritty.** That is Recover near 0: the sides open and shut at every swing of the bass. Raise Recover to smooth it.

## Sending

Any DAP plugin that listens to a sidechain can listen to Ironside, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Ironside from the list. Picking it there also works on its own: Ironside is then switched on for you.

What you hear from Ironside is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Ironside makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Ironside". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Ironside's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Ironside start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Ironside alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Ironside's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Ironside stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Ironside in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Ironside starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Ironside alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Ironside's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Ironside needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. The transformer window's settings link with the same settings in any other DAP plugin with a transformer. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
