# Sore Spot

Sore Spot cuts the sound into three bands and puts a valve on each, and pushes each valve by how roughly the notes rub inside its own band. As the sound plays it listens to its partials and to how close each pair lies, the way an ear finds two close notes rough, and it counts each pair in the band where the rub is. A bass a whole tone off its root grits up the low band alone; a sour pair of voices in the middle drives only the middle; a lone high line over them stays clean. When a band's notes resolve, its grit goes, and the other bands are not touched. How loud a band is plays no part in its reading, so a quiet clash under a loud clean part is still heard and driven, and what each push adds in level is taken off again after its valve: a band that rubs comes out grittier, not louder. Turned the other way round, each band blooms where its notes agree.

![The editor at its defaults, on a bass a whole tone off its root under a clean chord](images/editor.png)

## Getting started

Put Sore Spot on anything with more than one part in it: a bus of keys and bass, a guitar's chords, a pad, strings, a choir, a whole mix. Play it. Wherever the notes rub, in the bass, the middle or up high, that band is pushed into its valve, from **Smooth** towards **Rough**; where they agree, the band goes through as Smooth leaves it, which at its default is clean.

**From** and **To** say how rough a band must read for its push to start and to be all the way to Rough. **Rise** and **Fall** are how fast each band's push follows its harmony. **Low split** and **High split** are where the three bands meet.

### The picture

The dark glass shows what Sore Spot hears. Along the bottom runs a line of pitch from 30 Hz to 16 kHz, an octave as wide everywhere, cut into the three bands by two dashed lines: the low band, the middle and the top. Each partial it finds in the sound now is a soft tick standing on that line, as tall as it is loud beside the loudest. Over every pair of partials that rub there is a bow in ink, its feet on the two partials and its height that pair's share of its own band's roughness: the taller the bow, the more those two rub. A pair counts in the band its lower partial is in. Two partials a semitone apart are closer than the line can show, so their bow swells out past its feet to be seen.

Behind each band its push rises as a soft block: up to the top at +24 dB, at the line at -12. A band whose notes rub stands tall; a band whose notes agree lies at Smooth. Over each band, in words, is how rough it reads and how hard its valve is pushed.

![A cluster in the middle: a knot of tall bows there, and the middle pushed to Rough](images/cluster.png)

![The same in the light theme](images/cluster-light.png)

![Two high voices a little apart, in the light theme: the top pushed, the middle left alone](images/top.png)

![The same in the dark theme](images/top-dark.png)

A reading is counted against two pure tones as loud as each other at the spacing where they rub most, which read 100%. A chord of several voices can be rougher than any two, so a reading goes to 300%. Deep notes rub with their own harmonics, as the ear has it: a low E alone, with a few harmonics, reads about 80% in the low band, and an A an octave higher about 50%, where a lone note in the middle reads under 10%. So a bass alone is pushed a little at the defaults. Raise **From** if that is too much, or bring **Low split** down so the deepest notes are a band of their own.

With no sound playing yet, the glass draws a bass a whole tone off its root under a clean fifth, softly, as it would read.

![No sound yet](images/resting.png)

![No sound yet, in the light theme](images/resting-light.png)

Beside the picture, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

The glass is also a control: drag it up for Rough and across for To. Double-click it to put both back.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it: Low split and High split their dashed lines, and Smooth, Rough, From, To, Rise and Fall the tops of the push blocks and the bands' names.

![Low split being dragged: its line turns purple, and the bows are counted again](images/split.png)

![Rough being dragged, in the light theme](images/rough.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Sore Spot\Presets`. Sore Spot comes with five: Only where it rubs; A bass that bites on a clash; Sweet bands bloom; A gentle edge where voices rub; and The pad says where the guitar bites.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Another density, in the light theme: the words over the bands on one line](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Push

**Smooth** is how hard a band's valve is pushed while its notes agree, from -12 to +24 dB on top of Input: a reading at or under From. At 0 dB a band whose notes agree goes through its valve as Input sets it.

**Rough** is how hard a band's valve is pushed once its notes rub as much as To, from -12 to +24 dB. Between From and To the push goes in a straight line in dB. Whatever the push, a quiet band comes out as loud as the valve alone would make it: the push is taken off again after the valve, so what grows is the bend, not the level. Rough may be under Smooth, and then the bands whose notes agree are the ones driven, and those that rub go clean.

Every band has the same Smooth, Rough, From and To. What differs is what each band reads.

### Reading

**From** is how rough a band must read before its push starts to move from Smooth, from 0 to 300%.

**To** is how rough it must read to be pushed all the way to Rough, from 0 to 300%. With To at or under From the push is a step: Smooth under From, Rough from it up.

**Rise** is how quickly a band's push follows its notes as they turn rougher, from 5 ms to 1 s. Short and the grit is on the chord from its start; long and it comes in over the chord.

**Fall** is how quickly a band lets go as its notes resolve, from 10 ms to 4 s. Long and a resolution keeps some of the grit of the chord before it.

What Sore Spot hears is the sound's partials up to 6 kHz, the 24 loudest of them, read about a sixth of a second at a time. It needs that long to tell two close partials apart, and it waits that long's half before the valves, so each reading lies over the sound it pushes: Sore Spot comes out about 85 ms late, and tells your host, which lines the other tracks up with it. Under about 150 Hz two notes a semitone apart are closer than it can part, and read as one; a whole tone there is parted, and so are the notes' harmonics. Nothing over 6 kHz is read, so the top band hears only what lies between High split and 6 kHz: above that is the hiss of cymbals and breath, which would read as rough on every chord. A sound that stops dead, cut off and not let ring, reads rough for a moment as it stops, as a click does.

Each band's reading is taken against that band's own partials. A clash a hundred times quieter than the clean bass beside it reads as rough as it would alone. Read whole, it would be lost.

### Bands

**Low split** is where the low band meets the middle, from 40 to 900 Hz. A rub whose lower note is under it drives the low valve.

**High split** is where the middle meets the top, from 1 to 6 kHz. A rub whose lower note is over it drives the top valve.

Each border is 3 dB down where it is set and falls 24 dB an octave past it, with no turn of phase, so the three bands add up to the sound exactly. A border moved while the sound plays is crossed to over a few hundredths of a second, with no click.

### Sidechain

**Sidechain**, at the foot of the sheet, hands the listening to another track. Route that track to Sore Spot's sidechain input in your host (the second input, named Sidechain), then switch it on. That track's harmony now decides how hard each band of this track is driven, band by band, and this track's own decides nothing: a pad's sour chords low down can make a guitar's low band bite while its top stays clean. The sidechain itself is never heard. With it on and nothing routed, nothing rubs and every band stays at Smooth.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Sore Spot in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain listened to](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the listening hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type. Narrowing it keeps a kick or a hat out of the reading.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Sore Spot makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself: it changes only what the roughness is read from. Where a rub is read, it is still the band it lies in that is driven.

![The Sidechain sheet, in the light theme](images/follow.png)

### The tube window

**Tube**, at the foot of the sheet, opens a window on the valve itself. Every plugin of ours with a valve in it has this same window. It draws the curve its settings make; the dashed line is a sound left alone. A dot on the Tube button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window. In Sore Spot there are six of this valve, one for each band on each side, all set alike by this window: the window sets what they are, and each band's harmony how hard its own is worked.

![The tube window, set as an EF86 pentode, open](images/tube.png)

**Character** is a list of settings of the whole window, each after a kind of valve stage: an EF86 as a pentode, open or tight; an EF86 strapped as a triode; a 12AX7 stage; a starved plate; a push-pull pair. Choosing one sets everything in the window in one step, which one undo takes back. They are places to start from, not copies of a part.

**Stage** is how the valve is wired. **Pentode**, where it rests, has a curve that is the same either side, so it adds odd harmonics. **Triode** is lopsided: it adds the second harmonic at any level, cuts off on the way down, and its top is a little darker. **Strapped** is a pentode wired as a triode, between the two.

**Bias** is where on its curve the valve rests, from -100 to 100%. Off 0% it adds even harmonics.

**Grid** is how suddenly the top half of the curve gives out, from 0 to 100%. Higher is harder and brighter.

**Bloom** is what a loud sound leaves behind, from 0 to 100%: after a hit the sound is thinner for a moment and then fills out again.

**Feedback** is how much the stage holds itself straight, from 0 to 100%. Higher is cleaner and firmer up to the point where it runs out.

**Sag** is how far a held loud sound eases back, from 0 to 100%, as a valve's supply droops under load.

**Glow** is how high the harmonics the valve adds sit, from 0 to 100%. Only what the curve adds is made brighter.

### Output

**Mix** blends what Sore Spot makes with the sound that came in, from 0 to 100%. It is one Mix for the whole sound, across all three bands. What it is mixed with waits as long as the valves, so the two stay in step.

**Input** and **Output** are the two rings of the knob on the glass, under "Level". The inner ring is Input: the level of the sound as it comes in, before anything else, from -24 to +24 dB. It is how hard every band's valve is worked before Smooth and Rough add to it, and it does not change what is read: a chord is as rough at any level. The outer ring is Output: the level after everything else, from -24 to +24 dB. Each ring fills from the top, to the right for more and to the left for less. The number in the middle is Input's, and Output's while you are on the outer ring.

![Input up and Output down by the same](images/levels.png)

**Link levels** is the round button at the foot of the knob, and it starts on. With it on the whole knob is one control: drag it up and Input rises while Output falls by the same amount, so you hear the valves work harder and not simply more level. Turn it off and each ring is its own. The link is the editor's: automation of Input from your host moves Input alone.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, so you hear what the grit does to the tone and are not fooled by its being louder or quieter. It works before Output and moves over a few tenths of a second, so it never pumps.

### Quality

A valve adds harmonics, and pushed hard it adds them high enough that at an ordinary sample rate the highest would fold back down as tones that were never played. Sore Spot runs its six valves at a higher rate inside where there is room. Two settings say how, in Settings (the button with two sliders), under the line that says they are Sore Spot's own.

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto: it follows how far up its curve each valve is driven, band by band, and spends only what would be heard: a low band pushed hard needs less than a top band pushed the same.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters and a more exact valve. **As playing** uses the Oversampling setting, and the rest are a rate by hand. The reading of the harmony is the same playing and rendering.

**Filters**, in Settings beside them, is for playing through Sore Spot live. **In step**, where it starts, is Sore Spot as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Sore Spot adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. With six valves it is heavier here than in a plugin with one: on the machine it was measured on it took 22% of a core at 48 kHz, where Light takes 3%, and 44% at 96 kHz and 87% at 192, which may be more than a slow machine can play. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Sore Spot starts, and sets every Sore Spot open in the project to match: **For Sore Spot**. **For every DAP plugin** does the same for all of ours that have these settings.

![Quality, in Settings, in the light theme](images/quality.png)

### Left and right

Each side has its own valve in each band, and both sides of a band are worked by that band's one reading, taken from the middle of the sound: a sour chord bites on both sides alike, wherever in the field its notes sit. Sore Spot never splits the sound into middle and side.

## Troubleshooting

**Nothing bites.** Watch the words over each band: if a band's reading stays under **From**, its notes do not rub as much as From asks. Lower From and To.

**The bass always bites.** Deep notes rub with their own harmonics. Raise **From**, or bring **Low split** down so the deepest notes have the low band to themselves.

**The wrong band bites.** A rub counts in the band its lower note is in. Move the splits so the parts you want apart are apart.

**The grit comes in late.** Shorten **Rise**. The reading itself already lies over the sound it was taken from.

## Sending

Any DAP plugin that listens to a sidechain can listen to Sore Spot, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Sore Spot from the list. Picking it there also works on its own: Sore Spot is then switched on for you.

What you hear from Sore Spot is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Sore Spot makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Sore Spot". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Sore Spot's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Sore Spot start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Sore Spot alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Sore Spot's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Sore Spot stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Sore Spot in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Sore Spot starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Sore Spot alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Sore Spot's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Sore Spot needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. The tube window's settings link with any other DAP plugin with a valve. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
