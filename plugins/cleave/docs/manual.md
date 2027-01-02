# Cleave

Cleave cuts a note in two by its own harmonics. It listens to the pitch of what is played or sung and lays the sound beside itself made late by half the note's period. What the two have in common is the note's even harmonics: the second, the fourth, the sixth, which on their own sound like the note an octave up. What they do not is its odd harmonics, the note itself among them, which on their own sound hollow, like a clarinet. Cleave puts one half on each side. The even half goes through a valve on the way and the odd half through a transformer, and each comes out keeping only its own kind of harmonic, however hard it is pushed: what a transformer adds to an odd half is odd again, and what a valve adds to an even half is even again. In mono the two halves add up to the note.

![The editor at its defaults](images/editor.png)

## Getting started

Put Cleave on a voice, a lead line, a bass line or a pad: anything that plays one note at a time between E2 and the top of a soprano. Listen on headphones first. At the defaults the left ear has the even harmonics, glassy and an octave up, and the right has the note, hollow and thickened by iron. Then listen in mono: it is the note again, coloured by the valve and the core.

**Split** is how far apart the two halves are put; **Evens to** is which side the even half goes to. **Valve** is how hard the even half is pushed into the valve, and **Drive**, in the transformer window, how hard the odd half is pushed into the core. **Glide** is how quickly the cut follows a new note.

A sound with no steady pitch, a drum or a noise, is not cut: it is left in the middle, through both colours.

### The picture

The dark glass lays the note's harmonics along a line across the middle, numbered from the note itself, 1. Above the line is the left side and below it the right, mirrored.

- The curved line on each side is what that side gives a tone at each pitch: a comb, tuned to the note now, its teeth on one kind of harmonic and its gaps on the other. The dashed line is the sound as it came, so the comb rises over it where that side gives more and falls to the middle line where it gives nothing.
- The columns are the note's harmonics as they come out of each side: how loud each is against the loudest, down to -42 dB. While a note plays they are read from the sound itself; while nothing plays, or the note is not sure, they are a model note's, and the glass says so at the bottom right.

The even numbers are drawn in ink and the odd ones soft, so the two kinds read apart. At the top right is the note being cut, by name and in hertz. With no note it says the sound is left in the middle: the combs are dashed then, as they would stand on a note, and the columns stand alike on both sides.

![No note: the combs dashed, nothing cut](images/no-note.png)

Beside the picture, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

The glass is also a control: drag it across for Split and up for Valve. Double-click it to put both back.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it: the combs for Split and Glide, the even columns for Valve.

![Split being dragged: the combs turn purple and shallow](images/split.png)

![Valve being dragged: the even columns turn purple](images/valve.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Cleave\Presets`. Cleave comes with five: A voice parted: octave one side, hollow the other; Bass: iron under the note, glass above it; Lead pushed hard; A pad parted by the melody; and A light touch.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### The cut

**Split** is how far apart the two halves are put, from 0 to 100%. At 100% the even harmonics are all on one side and the odd all on the other; at 50% each side keeps a quarter of the other's; at 0% both halves are in the middle and the two sides are the same, though each half still has its colour.

**Evens to** is which side the even half goes to, **Left** or **Right**. The odd half, the note itself and the iron go to the other.

![Evens to Right, on a lower note, in the light theme](images/evens.png)

**Valve** is how hard the even half is pushed into the valve, from -12 to +24 dB. What the push adds in level is taken off again after the valve, so more Valve is more of the valve's colour on that side, not more level.

**Glide** is how quickly the cut follows a new note, from 1 to 200 ms: the half period moves to the new note's over Glide, and the cut comes in over Glide as a note starts and goes as it stops. Short is exact on a line of separate notes; longer smooths a slide or a voice that scoops into its notes.

Cleave reads the pitch from the middle of the sound and listens from E2, the lowest string of a guitar, to the top of a soprano. A note must have sounded for two of its periods before it is read, so the first few milliseconds of each note are in the middle.

### Sidechain

**Sidechain**, at the foot of the sheet, hands the listening to another track. Route that track to Cleave's sidechain input in your host (the second input, named Sidechain), then switch it on. That track's notes now cut this track, and this track's own pitch decides nothing: a melody can part a pad, its notes' combs laying the pad's partials left and right as the melody moves. The sidechain itself is never heard. With it on and nothing routed, nothing is cut.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Cleave in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain cutting, in the light theme](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the listening hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Cleave makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself or makes it late: it changes only what the pitch is read from.

![The Sidechain sheet](images/follow.png)

### The tube window

**Tube**, at the foot of the sheet, opens a window on the valve itself. Every plugin of ours with a valve in it has this same window. It draws the curve its settings make; the dashed line is a sound left alone. A dot on the Tube button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window. In Cleave the valve works on the even half alone, and whatever it is set to, what it adds there is even harmonics.

![The tube window, in the light theme](images/tube.png)

**Character** is a list of settings of the whole window, each after a kind of valve stage. Choosing one sets everything in the window in one step, which one undo takes back. They are places to start from, not copies of a part.

**Stage** is how the valve is wired. **Pentode**, where it rests, has a curve that is the same either side; **Triode** is lopsided and fuller; **Strapped** is a pentode wired as a triode, between the two. On the even half any of them adds only even harmonics, since the half repeats every half period and so does anything a curve makes of it.

**Bias** is where on its curve the valve rests, from -100 to 100%.

**Grid** is how suddenly the top half of the curve gives out, from 0 to 100%. Higher is harder and brighter.

**Bloom** is what a loud sound leaves behind, from 0 to 100%: after a hit the sound is thinner for a moment and then fills out again.

**Feedback** is how much the stage holds itself straight, from 0 to 100%. Higher is cleaner and firmer up to the point where it runs out.

**Sag** is how far a held loud sound eases back, from 0 to 100%, as a valve's supply droops under load.

**Glow** is how high the harmonics the valve adds sit, from 0 to 100%. Only what the curve adds is made brighter.

### The transformer window

**Transformer**, at the foot of the sheet, opens a window on the core. Every plugin of ours with a transformer has this same window. A dot on the button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window. In Cleave the core works on the odd half alone.

![The transformer window](images/iron.png)

**Character** sets the whole window in one step, after a kind of transformer. They are places to start from, not copies of a part.

**Drive** is how hard the odd half is pushed into the core, from 0 to 100%. Cleave starts it at 40%. A core's curve is the same either way up, so what it adds to the odd half is odd harmonics, and that side stays the note's own kind however hard it is driven.

**Size** is how much iron there is: the note at which a full level fills the core, from 20 Hz to 1 kHz. The lower the note, the more the core bends it.

**Iron** is what the core is made of, from nickel at 0% to steel at 100%: nickel holds straight until a sudden knee, steel bends sooner and more gently.

**Source** is how much what feeds the core resists, from 0 to 100%: more of the core's bend is heard, and less bass until the sound is loud.

**Grip** is a standing current in a gapped core, from 0 to 100%: the core leans one way before the sound comes. It is the one setting that lets the other kind in: a gripped core adds even harmonics of its own, so the odd side gains a little of the even side's sound.

**Top** brings the windings' resonance down into hearing, from 0 to 100%, and **Ring** is how little the load damps it, from 0 to 100%.

### Mid and side

**Listen** is the four buttons on the glass above the meters. **Both**, **Mid** and **Side** choose what you hear: everything, the middle alone, or the sides alone, which is the difference between the two halves. **Followed** plays what the cut is read from. They are for listening while you work and come in without a click. Set it back to Both before you print, since it is a setting like any other and your host saves it.

**Balance** weighs the middle against the sides, from -100 to 100%. Below 0% the sides are turned down, to nothing at -100%, which brings the two halves back towards the middle; above, the middle is.

Under the Listen buttons a line shows how alike the left and the right are, from -1 to +1, with the number beside it. A note cut all the way reads near 0: the two sides share nothing but the colours. Under it **Leans** says which side is louder and by how much, over the same third of a second: L 2.0 is the left by 2 dB. The ends of its line are 12 dB, and the number goes on past them.

The round button before that line opens the Stereo sheet: left against right, **Alike**, the peak levels of the **Middle** and the **Sides**, and **Mono**, which plays the middle alone.

![The Stereo sheet, in the light theme](images/stereo.png)

**Sides from** keeps bass in the middle. Below the frequency you set, anywhere up to 20 kHz, the sides are taken away and the middle is left at its full level. At its lowest it reads Off and does nothing at all. Four more things are beside it in the Stereo sheet. **Sides slope** is how fast the sides fall away: 12 dB an octave, 24, or 48, and the steeper it is the less bass is left on them below that pitch and the less is taken from what is just above it. **Sides taken**, Taken in the sheet, is how much of them goes: all of it, where it starts, or part, which turns the bass on the sides down and leaves some of it there. **Sides makeup**, Makeup in the sheet, puts what the sides lose into the middle: at 100% the bass is as strong over both speakers as it was, wherever it stood, and a bass that is opposite on the two sides, which one speaker alone would lose, is kept. At 0% what is taken is gone. The headphones beside it play only what is taken from the sides: a click and it stays, or hold them for a quick listen. It is never part of the sound you save or render. A host lists the part of Sides from over 300 Hz as a setting of its own, **Sides from, higher**, and the corner is at the higher of the two; here they are one number. On a bass line, set it to keep the note's lowest harmonics centred while the upper ones are cut. Rendered to a file with **When rendering** at Best it is done with no turn of phase, which adds latency to the render that your host accounts for; it is decided when the render starts. Some of the makeup turns the low end a little there too, the middle and the sides alike.

The input's own sides, if it has any, pass through as they came, as late as the rest: the cut and the colours are made from the middle.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: the cut in the upper harmonics and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

Only what Cleave changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms, as the bands you have drawn need. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

### Output

**Mix** blends what Cleave makes with the sound that came in, from 0 to 100%. What it is mixed with waits as long as the colours, so the two stay in step.

**Input** and **Output** are the two rings of the knob on the glass, under "Level". The inner ring is Input: the level of the sound as it comes in, before anything else, from -24 to +24 dB. It is how hard both colours are worked, before Valve and Drive add to it, and it does not change what is cut: a pitch is a pitch at any level. The outer ring is Output: the level after everything else, from -24 to +24 dB. Each ring fills from the top, to the right for more and to the left for less.

![Input up and Output down by the same, in the light theme](images/levels.png)

**Link levels** is the round button at the foot of the knob, and it starts on. With it on the whole knob is one control: drag it up and Input rises while Output falls by the same amount. Turn it off and each ring is its own.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in. A cut note is louder over the two sides than it came in, since each side carries its half twice over, and the colours change it again: Match takes that away so you hear the cut and not the level.

### Quality

A valve and a core add harmonics, and pushed hard they add them high enough that at an ordinary sample rate the highest would fold back down as tones that were never played, and on the wrong side. Cleave runs its colours at a higher rate inside where there is room. Two settings say how, in Settings (the button with two sliders), under the line that says they are Cleave's own.

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto: it follows how far up its curve each colour is driven and spends only what would be heard.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters and a more exact valve. **As playing** uses the Oversampling setting, and the rest are a rate by hand.

**Filters**, in Settings beside them, is for playing through Cleave live. **In step**, where it starts, is Cleave as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Cleave adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 12% of a core at 48 kHz, where Light takes 2%, and 23% at 96 kHz and 46% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Cleave starts, and sets every Cleave open in the project to match: **For Cleave**. **For every DAP plugin** does the same for all of ours that have these settings.

![Quality, in Settings](images/quality.png)

Cleave comes out a little late for this: 39 samples while playing and 65 when rendering, at 48 kHz. It tells your host, which lines the other tracks up with it. The cut itself adds nothing: it looks only back.

## Troubleshooting

**Nothing is cut.** Cleave has to hear one note at a time between E2 and the top of a soprano. A chord, a drum, or a bass under E2 is left in the middle. With a bass, try the sidechain with the same part an octave up on it, or move the part up.

**A chord is cut oddly.** The pitch read is one note's, so that note is cut cleanly and the chord's other notes are spread by the combs wherever their partials fall. This can be lovely on a pad; for a clean cut, play one note at a time.

**The cut wavers on a voice.** A voice that scoops and wobbles moves the combs with it. Lengthen **Glide**.

**It is louder than it came in.** Each side carries its half twice over, so a cut note is louder across the two. Turn on **Match**.

## Sending

Any DAP plugin that listens to a sidechain can listen to Cleave, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Cleave from the list. Picking it there also works on its own: Cleave is then switched on for you.

What you hear from Cleave is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Cleave makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Cleave". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Cleave's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Cleave start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Cleave alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Cleave's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Cleave stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Cleave in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Cleave starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Cleave alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Cleave's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Cleave needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. The tube window's settings link with any other DAP plugin with a valve, and the transformer window's with any with a core. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
