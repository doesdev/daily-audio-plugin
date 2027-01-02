# Rough Patch

Rough Patch is a valve that grits up where the notes rub. As the sound plays it listens to how rough it is, the way an ear finds two notes rough: how many of its partials sit close enough to each other to beat fast, and how strongly. The rougher the sound, the harder the valve is pushed, from **Smooth** to **Rough**. A cluster, a minor second, a sour chord, or two voices a little out with each other drive it hard; a lone note, an octave or a fifth leave it clean, and when the harmony resolves the grit goes with it. Turned the other way round it blooms on the sweet chords and keeps the rough ones clean. How loud the sound is plays no part in the reading, and what the push adds in level is taken off again after the valve, so a sour chord comes out grittier, not louder.

![The editor at its defaults, on a semitone](images/editor.png)

## Getting started

Put Rough Patch on anything that plays more than one note at once: keys, a pad, a guitar's chords, strings, a choir, two singers, a bus of several parts. Play a few chords. Those that rub (a semitone, a cluster, a seventh with a flat ninth) are pushed into the valve; those that sit sweetly (a fifth, an octave, a lone note) go through as **Smooth** leaves them, which at its default is clean.

**From** and **To** say how rough the sound must read for the push to start and to be all the way to Rough. **Rise** and **Fall** are how fast the push follows the harmony, into a rough chord and out of it.

### The picture

The dark glass shows what Rough Patch hears. Along the bottom runs a line of pitch from 40 Hz to 6 kHz, an octave as wide everywhere. Each partial it finds in the sound now is a soft tick standing on that line, as tall as it is loud beside the loudest. Over every pair of partials that rub there is an arch in ink, its feet on the two partials and its height that pair's share of the roughness: the taller the arch, the more those two rub. Two partials a semitone apart are closer than the line can show, so their arch swells out past its feet to be seen.

A semitone is one tall arch and a few smaller ones over its harmonics; a cluster is a knot of tall arches; a major chord a few low ones; a lone pure note none at all.

![A cluster of four notes a semitone apart: a knot of tall arches, the push at Rough](images/cluster.png)

![The same in the light theme](images/cluster-light.png)

![A major chord: a few low arches, a little push](images/major.png)

![A fifth low down, in the light theme: two low arches and hardly any push](images/fifth.png)

On the right is the reading on its own scale, from 0 to 300%, with the column filled to how rough the sound reads now (eased by Rise and Fall). The dashed line across it is **From** and the solid line **To**. At the top left, in words, is the reading and how hard it pushes the valve.

The reading is counted against two pure tones as loud as each other at the spacing where they rub most, which read 100%. A chord of several voices can be rougher than any two, so the scale goes to 300%. As a guide, from an organ with a few harmonics: a lone note reads under 10%, a fifth 15 to 45% (more the lower it is), a major chord about 60%, a major seventh about 75%, a semitone about 95%, a seventh with a flat ninth about 110%, and four notes a semitone apart about 250%.

With no sound playing yet, the glass draws a semitone of an organ softly, as it would read.

![No sound yet](images/resting.png)

![No sound yet, in the light theme](images/resting-light.png)

Beside the picture, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

The glass is also a control: drag it up for Rough and across for To. Double-click it to put both back.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it: From and To their lines on the scale, Rise and Fall the column, Smooth and Rough the words that say how hard the valve is pushed.

![From being dragged: its line on the scale turns purple](images/from.png)

![Rough being dragged, in the light theme](images/rough.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Rough Patch\Presets`. Rough Patch comes with five: Sour notes bite; Sweet chords bloom; A gentle edge on the rub; Two voices out of tune; and The pad drives the guitar.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Push

**Smooth** is how hard the valve is pushed while the notes agree, from -12 to +24 dB on top of Input: a reading at or under From. At 0 dB a sweet chord goes through the valve as Input sets it.

**Rough** is how hard it is pushed once the notes rub as much as To, from -12 to +24 dB. Between From and To the push goes in a straight line in dB. Whatever the push, a quiet sound comes out as loud as the valve alone would make it: the push is taken off again after the valve, so what grows is the bend, not the level. Rough may be under Smooth, and then the sweet chords are the ones driven and the rough ones go clean.

### Reading

**From** is how rough the sound must read before the push starts to move from Smooth, from 0 to 300%.

**To** is how rough it must read to be pushed all the way to Rough, from 0 to 300%. With To at or under From the push is a step: Smooth under From, Rough from it up.

**Rise** is how quickly the push follows the sound as it turns rougher, from 5 ms to 1 s. Short and the grit is on the chord from its start; long and it comes in over the chord.

**Fall** is how quickly it lets go as the notes resolve, from 10 ms to 4 s. Long and a resolution keeps some of the grit of the chord before it.

What Rough Patch hears is the sound's partials up to 6 kHz, the 24 loudest of them, read about a sixth of a second at a time. It needs that long to tell two close partials apart, and it waits that long's half before the valve, so the reading lies over the sound it pushes: Rough Patch comes out about 85 ms late, and tells your host, which lines the other tracks up with it. Under about 150 Hz two notes a semitone apart are closer than it can part, and read smoother than they sound. It hears roughness, the ear's and not the theorist's: it knows nothing of keys or of where a chord is going, and a bright sound rubs more than a pure one with the same notes, as it does to the ear.

### Sidechain

**Sidechain**, at the foot of the sheet, hands the listening to another track. Route that track to Rough Patch's sidechain input in your host (the second input, named Sidechain), then switch it on. That track's harmony now decides how hard this track is driven, and this track's own decides nothing: a pad's sour chords can make a guitar under them bite. The sidechain itself is never heard. With it on and nothing routed, nothing rubs and Rough Patch stays at Smooth.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Rough Patch in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain listened to](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the listening hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type. Narrowing it keeps a kick or a hat out of the reading.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Rough Patch makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself: it changes only what the roughness is read from.

![The Sidechain sheet, in the light theme](images/follow.png)

### The tube window

**Tube**, at the foot of the sheet, opens a window on the valve itself. Every plugin of ours with a valve in it has this same window. It draws the curve its settings make; the dashed line is a sound left alone. A dot on the Tube button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window. In Rough Patch, Smooth and Rough work this valve: the window sets what it is, and the harmony how hard it is worked.

![The tube window, set as an EF86 pentode, open](images/tube.png)

**Character** is a list of settings of the whole window, each after a kind of valve stage: an EF86 as a pentode, open or tight; an EF86 strapped as a triode; a 12AX7 stage; a starved plate; a push-pull pair. Choosing one sets everything in the window in one step, which one undo takes back. They are places to start from, not copies of a part.

**Stage** is how the valve is wired. **Pentode**, where it rests, has a curve that is the same either side, so it adds odd harmonics. **Triode** is lopsided: it adds the second harmonic at any level, cuts off on the way down, and its top is a little darker. **Strapped** is a pentode wired as a triode, between the two.

**Bias** is where on its curve the valve rests, from -100 to 100%. Off 0% it adds even harmonics.

**Grid** is how suddenly the top half of the curve gives out, from 0 to 100%. Higher is harder and brighter.

**Bloom** is what a loud sound leaves behind, from 0 to 100%: after a hit the sound is thinner for a moment and then fills out again.

**Feedback** is how much the stage holds itself straight, from 0 to 100%. Higher is cleaner and firmer up to the point where it runs out.

**Sag** is how far a held loud sound eases back, from 0 to 100%, as a valve's supply droops under load.

**Glow** is how high the harmonics the valve adds sit, from 0 to 100%. Only what the curve adds is made brighter.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the grit in the middle and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

Only what Rough Patch changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms, as the bands you have drawn need. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with three bands](images/mix-bands.png)

### Output

**Mix** blends what Rough Patch makes with the sound that came in, from 0 to 100%. What it is mixed with waits as long as the valve, so the two stay in step.

**Input** and **Output** are the two rings of the knob on the glass, under "Level". The inner ring is Input: the level of the sound as it comes in, before anything else, from -24 to +24 dB. It is how hard the valve is worked before Smooth and Rough add to it, and it does not change what is read: a chord is as rough at any level. The outer ring is Output: the level after everything else, from -24 to +24 dB. Each ring fills from the top, to the right for more and to the left for less. The number in the middle is Input's, and Output's while you are on the outer ring.

![Input up and Output down by the same](images/levels.png)

**Link levels** is the round button at the foot of the knob, and it starts on. With it on the whole knob is one control: drag it up and Input rises while Output falls by the same amount, so you hear the valve work harder and not simply more level. Turn it off and each ring is its own. The link is the editor's: automation of Input from your host moves Input alone.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, so you hear what the grit does to the tone and are not fooled by its being louder or quieter. It works before Output and moves over a few tenths of a second, so it never pumps.

### Quality

A valve adds harmonics, and pushed hard it adds them high enough that at an ordinary sample rate the highest would fold back down as tones that were never played. Rough Patch runs its valves at a higher rate inside where there is room. Two settings say how, in Settings (the button with two sliders), under the line that says they are Rough Patch's own.

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto: it follows how far up its curve each valve is driven, and spends only what would be heard.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters and a more exact valve. **As playing** uses the Oversampling setting, and the rest are a rate by hand. The reading of the harmony is the same playing and rendering.

**Filters**, in Settings beside them, is for playing through Rough Patch live. **In step**, where it starts, is Rough Patch as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Rough Patch adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 9% of a core at 48 kHz, where Light takes 2%, and 18% at 96 kHz and 37% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Rough Patch starts, and sets every Rough Patch open in the project to match: **For Rough Patch**. **For every DAP plugin** does the same for all of ours that have these settings.

![Quality, in Settings, in the light theme](images/quality.png)

### Left and right

Each side has its own valve, and both are worked by the one reading, taken from the middle of the sound: a sour chord bites on both sides alike, wherever in the field its notes sit. Rough Patch never splits the sound into middle and side.

## Troubleshooting

**Nothing bites.** Watch the column on the right of the glass: if it stays under the dashed line, the sound does not read as rough as **From** asks. Lower From and To. A bass line alone, a single voice or a drum has little to rub against; Rough Patch is for more than one note at once.

**Everything bites.** A bright, dense sound rubs a good deal even on a sweet chord, as it does to the ear. Raise **From** and **To** until the sweet chords sit under the dashed line, or narrow what is read in the Sidechain sheet.

**The grit comes in late.** Shorten **Rise**. The reading itself already lies over the sound it was taken from.

**The rough chords get quieter.** A valve pushed hard flattens the peaks and gives some of the level to the harmonics; the push is taken off a quiet sound, not a loud one. Turn on **Match**, or bring **Rough** down.

## Sending

Any DAP plugin that listens to a sidechain can listen to Rough Patch, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Rough Patch from the list. Picking it there also works on its own: Rough Patch is then switched on for you.

What you hear from Rough Patch is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Rough Patch makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Rough Patch". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Rough Patch's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Rough Patch start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Rough Patch alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Rough Patch's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Rough Patch stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Rough Patch in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Rough Patch starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Rough Patch alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Rough Patch's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Rough Patch needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. The tube window's settings link with any other DAP plugin with a valve. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
