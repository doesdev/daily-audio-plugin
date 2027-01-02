# Switchgear

Put Switchgear on a drum bus, a bass, a whole mix: a track with hits in it. Every hit the plugin finds leans a transformer's core, the way switching a transformer on does, by the strength of the strike, and the lean relaxes away over Settle. Hits that come before the last has relaxed stack, so a fill leans the core further than its last hit alone, and while the core leans the sound playing through it is bent round the lean: even harmonics, and some of the bass given up, swelling after each hit and settling away. A quiet strike leans the core little; a loud one leans it far. With the sidechain on, it is another track's hits that do the leaning.

![The editor at its defaults](images/editor.png)

## Getting started

Put Switchgear on a track as an insert. At its defaults it adds a little weight on each hit that settles well before the next. Slide **Inrush** up until each hit leans the core as far as you want to hear, then move **Settle** to decide how long that weight lasts: short, each hit is its own event; long, they pile up and the sound swells across a whole bar. **Sense** says how soft a strike has to be still to switch the core.

### The picture

The glass shows the one thing this plugin does: how far the core is leaned, over time.

- The soft line is what one standard strike draws at the settings as they stand: it rises as the strike is weighed in and relaxes away over Settle, to a thousandth of itself by the end of the window. It is the plugin's model of the sound, drawn across the whole window so you can see where the hits are heading.
- The white line is what the core has really held over the last Settle: the readings the plugin took as it played, the newest at the right, at **Now**. It is drawn on the same scale of time as the soft line, so the times along the bottom measure both, and a hit's real fall can be laid against the model's. A run of hits shows as a line above the soft one, and silence lets it fall away. The readings come about thirty times a second, so with a short Settle the white line is only a few of them.
- Up the side is how far the lean goes: **Full** is the furthest a core can be leaned from outside, **Upright** is no lean at all. Across the bottom are the times, in milliseconds below a second and seconds above.

The picture is also a control: drag it across for **Settle** and up for **Inrush**. While you hold either, the soft line turns purple, because it is the one these two shape.

![Inrush being dragged: the soft line turns purple](images/dragged.png)

With a long Settle the window stretches to it, and a single hit's lean is drawn across the whole width, still relaxing at the right:

![Settle at two seconds: one strike, still leaning at the end](images/settled.png)

Beside the picture, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back. The Inrush meter in the sheet shows how far the core is leaned right now, on the picture's own scale.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear.

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

![The controls, with the pointer over Inrush](images/controls.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Switchgear\Presets`. Switchgear comes with four: Weight on every hit; Gone before the next; The kick leans the bass; and Only a little of it.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the sliders open the settings, and the question mark turns help on.

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### The inrush

**Inrush** is how far each hit leans the core, from 0 to 100%. It is the strength of the switch: at 0% hits are found and nothing leans; at 100% one hard strike leans the core well past half way, and a run of them can still lean it to the top.

**Settle** is how long a hit's lean takes to relax away, from 20 ms to 4 s: a thousandth of itself over Settle, whatever plays in between. The sound does not erase the lean, time does. Short is one hit at a time; long is weight that swells across a bar.

**Sense** is how easily a hit is found, from 0 to 100%: the more, the softer a strike still switches the core. A detector cannot tell a soft strike from the rise of a louder sound, so Sense works with the strength weighing, not instead of it.

### Sidechain

**Sidechain**, at the foot of the sheet, hands the striking to another track. Route that track to Switchgear's sidechain input in your host (the second input, named Sidechain), then switch it on. The line under the name says what switches the core: this sound's hits, or the routed track's. A kick drum on another track can lean a bass's core; the kick itself is never heard. With it on and nothing routed, nothing leans.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Switchgear in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain doing the leaning](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Of it** (a host lists it as **Part followed**) is which part of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them the listening hears less the further out, by 24 dB an octave, and that part of the strip is dimmed. Double-click the strip to put both back. Given the whole window (the button by Done) the two are also numbers to type.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is followed in place of what Switchgear makes, for setting the rest by ear. Click it to leave it on, or hold it for a quick listen.

None of this filters the sound itself or makes it late: it changes only where the hits are found.

### The transformer window

**Transformer**, at the foot of the sheet, opens a window on the core itself. Every plugin of ours with a transformer has this same window. It draws the curve its settings make; the dashed line is a sound left alone. A dot on the Transformer button means something in there has been moved, **At rest** puts it all back, and **Done** closes the window.

![The transformer window](images/transformer.png)

**Character** sets the whole window in one step, after a kind of transformer: a small iron one, a big output one, a gapped one, a clean input one. They are places to start from, not copies of a part.

**Drive** is how hard the sound is pushed into the core, from 0 to 100%. Switchgear starts it at 50%: the core is leaning from the first sample, because a lean in a core that is never pushed would change nothing heard.

**Size** is how much iron there is: the note at which a full level fills the core, from 20 Hz to 1 kHz. The lower the note, the more the core bends it.

**Iron** is what the core is made of, from nickel at 0% to steel at 100%: nickel holds straight until a sudden knee, steel bends sooner and more gently.

**Source** is how much what feeds the core resists, from 0 to 100%: more of the core's bend is heard, and less bass until the sound is loud.

**Grip** is a standing current in a gapped core, from 0 to 100%: the core leans one way before the sound comes.

**Top** brings the windings' resonance down into hearing, from 0 to 100%, and **Ring** is how little the load damps it, from 0 to 100%.

The lean a strike writes does not change any of this: it offsets the flux the way switching on does, and the curve is what bends the sound round it.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: the weight in the upper harmonics and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

Only what Switchgear made is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms, as the bands you have drawn need. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

### Levels and output

**Mix** blends what Switchgear makes with the sound that came in, from 0 to 100%. What it is mixed with waits as long as the core is late, so the two stay in step.

**Input** and **Output** are the two rings of the knob on the glass, under "Level". The inner ring is Input: the level of the sound as it comes in, before anything else, from -24 to +24 dB. It is how hard the core is worked before the strikes lean it. The outer ring is Output: the level after everything else, from -24 to +24 dB. Each ring fills from the top, to the right for more and to the left for less.

**Link levels** is the round button at the foot of the knob, and it starts on. With it on the whole knob is one control: drag it up and Input rises while Output falls by the same amount. Turn it off and each ring is its own.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in. Each hit adds weight and level to the sound, and Match takes that away so you hear the lean and not the level.

Nothing here limits the sound. Input and Output are plain levels: push both and what comes out is as loud as you asked, over full scale if that is where it lands.

### Quality

A core bent by a lean adds harmonics, and pushed hard it adds them high enough that at an ordinary sample rate the highest would fold back down as tones that were never played, and on the wrong side. Switchgear runs the core at a higher rate inside where there is room. Two settings say how, in Settings (the button with two sliders), under the line that says they are Switchgear's own.

**Oversampling** is the rate while you play: **Auto**, **Off**, or 2, 4, 8 or 16 times. Leave it at Auto: it follows how far up the core is driven and spends only what would be heard.

**When rendering** is what an export to a file gets. **Best** is 16 times with finer filters. **As playing** uses the Oversampling setting, and the rest are a rate by hand. Best is where nothing about the sound is made cheaper while it plays: what you hear is what the render takes.

**Filters**, in Settings beside them, is for playing through Switchgear live. **In step**, where it starts, is Switchgear as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Switchgear adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 13% of a core at 48 kHz, where Light takes 1%, and 25% at 96 kHz and 52% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default** makes the two, as they stand, where every new Switchgear starts, and sets every Switchgear open in the project to match: **For Switchgear**. **For every DAP plugin** does the same for all of ours that have these settings.

![Quality, in Settings](images/quality.png)

Switchgear comes out a little late for this: 39 samples while playing and 65 when rendering at Best, at 48 kHz. It tells your host, which lines the other tracks up with it. The strike detection itself adds nothing: it looks only back.

## Troubleshooting

**Nothing leans.** Check Inrush: at 0% hits are found and the core is left alone. Check Sense too: at its lowest only hard strikes switch the core.

**It leans too much.** Lower Inrush, or raise Settle so the lean goes away before the next hit arrives.

**It pumps.** The lean is following the hits, not the level, but a sound with no real hits, a pad for instance, can still nudge the core. Lower Sense, or take Mix down.

**The sidechain does nothing.** The routed track must reach Switchgear's sidechain input, and the switch must be on. Open the Sidechain sheet and press Hear followed to check what the plugin is listening to.

## Sending

Any DAP plugin that listens to a sidechain can listen to Switchgear, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Switchgear from the list. Picking it there also works on its own: Switchgear is then switched on for you.

What you hear from Switchgear is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Switchgear makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Switchgear". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Switchgear's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Switchgear start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Switchgear alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Switchgear's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Switchgear stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Switchgear in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Switchgear starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Switchgear alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Switchgear's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Switchgear needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. The transformer window's settings link with any other DAP plugin with a core. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.