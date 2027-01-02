# Undertow

Undertow is a saturator for the sides of a stereo sound, steered by the middle. The sides go through a valve-like curve, and the low end of the middle decides, sample by sample, where on that curve they sit. When the bass swings up it pushes the sides up the curve, and when it swings down it pushes them down. Off its centre the curve is lopsided and flatter, so the sides take on a sheen of even harmonics and give a little ground in time with the bass itself.

The middle is never changed and never heard in the sides. A mono sound, which has no sides, comes out exactly as it went in.

![The editor at its defaults](images/editor.png)

## Getting started

Put Undertow on a stereo bus or track that has something in the middle with weight (a kick, a bass, a vocal with body) and something wide around it (a room, doubles, pads, a stereo reverb). At its defaults the sides lean gently on the middle's low end. Raise **Push** until the sides move with the bass in the way you want, then set **Drive** for how much colour the sides take on their own.

### The picture

The dark glass shows the valve's curve: flat at both ends, steep in the middle. The faint line is the whole curve. The dashed stretch at its centre is where the sides would swing if nothing pushed them. The solid stretch, with a dot at its centre, is where they are swinging now: the line along the axis from the centre to under the dot is how far the middle's bass has pushed them, and the dotted line goes up from there to the curve. While sound plays, the dot rides along the curve with the bass, and short ticks show where it has been.

The farther the dot is from the centre, the more lopsided the bit of curve the sides are on, and the more even harmonics they get. Where the curve is flat, the sides are held back a little.

At the foot of the glass, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

The glass is also a control: drag it up for more Push and down for less, and across for more or less Drive. Double-click it to put both back.

![Pushed all the way, with more drive](images/pushed.png)

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and the riding stretch on the glass turns purple with it.

![Push being dragged](images/held.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one: `1k` and `1000 Hz` both work for Follow. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. **Balance** rests in the middle of its range, so its line fills from its default, not from the left.

![Drive being dragged, in the dark theme](images/held-dark.png)

The foot of the sheet says what the control under the pointer does.

![The controls, with the pointer over Push](images/controls.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone. With a number selected you can also just start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**. Press it to hear the sound without Undertow: it fades across in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

To put a setting on a knob of your own, right-click its number and choose **Learn a controller**, then move the knob. The setting shows the controller's number beside its name from then on, and your project remembers it. **Forget** in the same menu frees it, and Escape stops it waiting.

Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Undertow\Presets` that you can copy to another machine. A dot beside the name means you have changed something since. Undertow comes with four: Room on the kick, Sheen on the doubles, Gentle undertow and Sides on the middle.

At the top right, the arrows undo and redo your changes (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings so you can hear which is better: B starts as a copy of A. The stacked bars step through three densities, Roomy, Regular and Dense, which trade the size of the numbers for room on the glass. The split disc switches between the dark and the light theme. The two sliders open the settings (theme, density, how long a meter holds its peak and how fast it falls, motion, fine drag), and the question mark turns help on: the foot of the sheet then also says each setting's range and where it rests. All of these are kept for every plugin of ours in the same host.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Lean

**Push** is how far the low end of the leaning half moves the other half's resting point on the curve, from 0 to 100%. At 0% the sides sit at the centre of the curve whatever the bass does, and Undertow is a plain saturator on the sides. At 100% a full-scale bass can push them out to the flat of the curve.

**Follow** is how much of the leaning half does the pushing: only what is below this frequency, from 30 Hz to 1 kHz. Low, and only the deepest bass moves the sides, slowly. Higher, and the kick's click and the low mids push too, so the sides move faster and rougher.

**Steer** says which half leans on which. **Mid on side**, the default, is the middle's bass pushing the sides. **Side on mid** turns it round: the low end of the sides pushes the middle, and the sides pass untouched. That is for when the sides carry the weight, such as a wide synth bass under a mono vocal.

![Steered the other way: the sides lean on the middle](images/steered.png)

### Sidechain

**Sidechain**, at the foot of the sheet, hands the pushing to another track. Route that track to Undertow's sidechain input in your host (it is the second input, named Sidechain), then switch it on. The low end of that track's middle, below Follow, now moves the resting point, and nothing of this track's own does: a kick or a bass on another channel can lean on a pad's sides. Steer still chooses which half of this track is leaned on. The sidechain itself is never heard. With it on and nothing routed, nothing pushes. While it is on, the picture shows how far the resting point has moved but not which way, so the ticks are drawn both sides.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Undertow in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain doing the pushing](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down the bass that pushes. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the effect hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Undertow makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen. The same switch is the Followed pill beside Both, Mid and Side on the glass.

None of this filters the sound itself or makes it late: it changes only what the effect follows. Of this track's own sound the half is the one Steer names, so with Input chosen the sheet says so in place of the parts, and the two edges still apply. They come before Follow, which goes on taking the low end of whatever is left.

![The Sidechain sheet: the sidechain's low end, from 40 to 300 Hz](images/follow.png)

### Valve

**Drive** is how hard the carried half goes into the curve, from 0 to 24 dB. The swing drawn on the glass gets wider with it. A small sound comes out at its own level; louder ones are rounded off by the curve.

### The tube window

**Tube**, at the foot of the sheet, opens a window on the valve itself. It draws the curve its settings make; the dashed line is a sound left alone. Everything in it rests where Undertow has always sounded, so nothing changes until you move something. A dot on the Tube button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window. Every plugin of ours with a valve in it has this same window.

![The tube window, set as a 12AX7 stage](images/tube.png)

**Character** is a list of settings of the whole window, each after a kind of valve stage: an EF86 as a pentode, open or tight; an EF86 strapped as a triode; a 12AX7 stage; a starved plate; a push-pull pair. Choosing one sets everything in the window in one step, which one undo takes back, and its name stays on the button until you move something. They are places to start from, not copies of a part.

**Stage** is how the valve is wired. **Pentode**, where it rests, has a curve that is the same either side, so it adds odd harmonics and the push of the bass is what makes it lopsided. **Triode** is lopsided to begin with: it adds the second harmonic at any level, cuts off on the way down, and its top is a little darker. **Strapped** is a pentode wired as a triode, between the two.

**Bias** is where on its curve the valve rests before the bass pushes it, from -100 to 100%. It adds to the push and takes nothing from it: the bass still rides the sides along the curve, from wherever Bias has put them. Off 0% there are even harmonics even with Push at 0%.

**Grid** is how suddenly the top half of the curve gives out, from 0 to 100%. At 0% it rounds off as the stage's curve does. Higher, and the upward swing flattens sooner and lower, which is harder and brighter.

**Bloom** is what a loud sound leaves behind, from 0 to 100%. A valve driven until its grid conducts is pushed down its curve for a moment and comes back: after a hit the sound is thinner and then fills out again, over a thirtieth of a second at low settings and a third of a second at high ones.

**Feedback** is how much the stage holds itself straight, from 0 to 100%. Higher is cleaner and firmer up to the point where it runs out, and then gives way more suddenly.

**Sag** is how far a held loud sound eases back, from 0 to 100%, as a valve's supply droops under load. Quiet sounds are left alone.

**Glow** is how high the harmonics the valve adds sit, from 0 to 100%. The sound going in is not made brighter: only what the curve adds is.

### Mid and side

**Listen** is the three buttons on the glass above the meters. **Both**, **Mid** and **Side** choose what you hear: everything, the middle alone, or the sides alone. They are for listening while you work and come in without a click. Set it back to Both before you print, since it is a setting like any other and your host saves it.

**Balance** weighs the two halves, from -100 to 100%. Below 0% the sides are turned down, to nothing at -100%; above, the middle is. Neither is ever turned up, so with Output it sets the level of each.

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

Only what Undertow changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Output

**Mix** blends the leaned half with its own dry signal, from 0 to 100%. The other half is never touched, so Mix only ever changes the carried one.

**Input** and **Output** are the two rings of the knob on the glass, under "Level". The inner ring is Input: the level of the sound as it comes in, before anything else, from -24 to +24 dB. The more of it, the harder the valve is driven. The outer ring is Output: the level after everything else, from -24 to +12 dB. Each ring fills from the top, to the right for more and to the left for less. The number in the middle is Input's, and Output's while you are on the outer ring.

![Input up and Output down by the same](images/levels.png)

**Link levels** is the round button at the foot of the knob, and it starts on. With it on the whole knob is one control: drag it up and Input rises while Output falls by the same amount, so you hear the valve work harder and not simply more level. Turn it off and each ring is its own: drag on the inner ring for Input, on the outer for Output. Turn it on again and the two go on together from where they are. The wheel, the arrow keys, Shift for fine moves and a right click all work on a ring as they do on a number. The link is the editor's: automation of Input from your host moves Input alone.

**In** and **Out** beside the knob show the peak level before and after.

**Bypass** passes the sound through unchanged. It is the On button at the top right, and your host's own bypass for the plugin: the two are the same setting. Going in and out takes a hundredth of a second, so it can be automated without a click.

**Match** holds how loud it goes out to how loud it came in, so that when you change a setting you hear what it does to the tone and are not fooled by it simply being louder. It is the button with two bars beside On. It works on the level before Output, so Output is still yours to set on top, and it moves slowly, over a few tenths of a second, so it never pumps. It reaches at most 24 dB either way.

### Quality

A valve adds harmonics, and at an ordinary sample rate the highest of them have nowhere to go: they fold back down as faint tones that were never played. Undertow runs its valve at a higher rate inside, where there is room for them, and filters them off before coming back. Two settings say how. They are in Settings, the button with two sliders, under the line that says they are Undertow's own.

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto. It listens to how hard the valve is driven and how bright the sound is, and spends only what would be heard: a bass costs no more than with it off, and a bright sound driven hard gets 8 or 16 times. You will not hear it change.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters and a more exact valve, whatever it costs, since nobody is waiting on it in time. **As playing** uses the Oversampling setting, for when a render must be what you heard, and the rest are a rate by hand.

**Filters**, in Settings beside them, is for playing through Undertow live. **In step**, where it starts, is Undertow as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Undertow adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 5% of a core at 48 kHz, where Light takes under 1%, and 9% at 96 kHz and 17% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Undertow starts, and sets every Undertow open in the project to match: **For Undertow**. **For every DAP plugin** does the same for all of ours that have these settings. A project saved earlier keeps what it was saved with.

![Quality, in Settings](images/quality.png)

Undertow comes out a little late for this: 39 samples while playing and 65 when rendering, which is under a thousandth and a half of a second. It tells your host, which lines the other tracks up with it.

## Troubleshooting

**Nothing changes.** Undertow only works on a stereo sound: a mono track, or one with nothing in the sides, passes through as it is. Check Mix too: at 0% the dry sound is heard.

**The sides got quieter.** That is the curve flattening where the bass has pushed them. Ease Push or Drive, or lower Follow so less of the middle pushes.

**It sounds gritty.** Follow is high enough that fast sounds in the middle are moving the sides. Bring it down toward the bass.

## Sending

Any DAP plugin that listens to a sidechain can listen to Undertow, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Undertow from the list. Picking it there also works on its own: Undertow is then switched on for you.

What you hear from Undertow is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Undertow makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Undertow". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Undertow's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Undertow start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Undertow alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Undertow's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Undertow stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Undertow in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Undertow starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Undertow alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Undertow's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Undertow needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
