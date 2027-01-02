# Kit Iron

Kit Iron is a transformer on its own. It is the transformer every Daily Audio Plugin with one in it is built on (Ironside's, Lodestone's, Grit Iron's), with nothing put in front of it and nothing after: the same core, the same seven settings, the same oversampling. It is free, and it stays free.

A transformer passes sound through an iron core, and the core can only hold so much. Low notes fill it soonest, so the bass thickens and rounds off while the top stays clean: that is the weight people put a transformer on a track for. Its windings also ring a little at the very top, which is the sheen.

![The editor at its defaults](images/editor.png)

## Getting started

Put Kit Iron on something with low end, a bass, a kick, a whole mix, and turn up **Drive**. That is how hard the sound is pushed into the core. Then set **Size** to where in the bass the core should give: it is the note at which a full level fills it, so lower is a bigger transformer that only the deepest notes reach.

**Iron** is what the core is made of, from nickel, which is clean until it gives all at once, to steel, which lags and can be heard on quiet sounds too.

### The picture

The dark glass shows the core's curve. Along the bottom is how hard the core is pushed, up the side how much flux it holds. The dashed line is a core that never fills, which gives back what it is given. The curve is this core: where it leaves the dashed line and flattens, the core is full and the sound is being rounded.

The dot is where the core rests with nothing coming in. The heavy stretch is how far the sound is filling it now, and the words under it say how full that is: at 100% the curve has bent right over. Because low notes fill a core soonest, the stretch grows on the bass and shrinks on the treble at the same level.

![A big nickel core, pushed](images/pushed.png)

Drag the picture across for Drive and up for Iron.

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![Drive being dragged: the sound fills more of the core](images/held.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass (**Bypass** in a host's list). Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Kit Iron\Presets`. Kit Iron comes with five: A little iron, Big nickel pushed, Small steel, Gapped and Old line input.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### The transformer

**Drive**, from 0 to 100%, is how hard the sound is pushed into the core. The lower the note, the sooner it fills. At 0% the core never fills and the transformer is a plain wire. It opens at 25%.

**Size**, from 20 to 1000 Hz, is how much iron there is, said as the note at which a full level fills the core. Lower is a bigger transformer. At 60 Hz, where it opens, only the bottom octave of a bass reaches it; at 200 Hz a guitar's low strings do.

**Iron**, from 0 to 100%, is what the core is made of. At 0% it is nickel: clean until a sudden knee. At 100% it is steel, which bends earlier and more gently, lags behind the sound, and is heard when the sound is quiet as well as when it is loud. It opens at 25%.

![Iron dragged to steel, with a standing current](images/steel.png)

**Source**, from 0 to 100%, is how much what feeds the transformer resists. More, and more of the core is heard, with less bass until the sound is loud.

**Grip**, from 0 to 100%, is a standing current in a gapped core, as an output transformer carrying a valve's current has. The core then rests off centre, the dot in the picture moves along the curve, and one half of every wave fills it before the other: even harmonics, and some bass given up.

**Top**, from 0 to 100%, is how far down into hearing the windings' own resonance comes. At 0% it is out of earshot.

**Ring**, from 0 to 100%, is how little the load damps that resonance: low, a smooth roll off at the top; high, a peak with an edge. It opens at 20% and is only heard once Top brings the resonance down.

Source, Grip and Top rest at 0%, where they do nothing.

### The transformer window

**Transformer**, at the foot, opens the same transformer in its own window, as every Daily Audio Plugin with one has it: the curve, the seven settings, and a list of characters, each a transformer of a known kind set up for you. Choosing a character sets the seven; they are the same seven as on the main sheet, so either place moves both.

![The transformer window, with a character chosen](images/transformer.png)

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Kit Iron changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Output

**Mix** blends what the transformer makes with the sound that came in, from 0 to 100%. The sound that came in is taken after the input level, so at 0% with the two levels parted you hear it as loud as Input and Output leave it.

The knob at the left of the glass is two rings, with their numbers under "Level". The inner ring is **Input**: how hard the sound is pushed in before the transformer, from -24 to +24 dB. The outer ring is **Output**: the level after everything else, from -24 to +24 dB. Each ring fills from the top, the way the number goes. Drag in the middle for the inner ring and nearer the edge for the outer.

![Input dragged up: with the link on, Output comes down to meet it](images/levels.png)

The button under the knob is the **link** (**Link levels** in a host's list). On, moving one ring moves the other the opposite way by the same amount, so pushing the transformer harder does not make the track louder. Off, each ring is its own. The link is the editor's: automation of Input from the host does not move Output.

The two meters beside the knob are the level coming **In** and the level going **Out**.

**Match**, beside the bypass at the top, holds what goes out at the loudness of what came in, so you hear what the transformer does to the tone and are not fooled by its being louder. It follows slowly, over about a second, so it never pumps. Output is still yours on top of it.

### Quality

A core that fills adds harmonics, and the ones above half the sample rate would fold back down as tones that were never played. Kit Iron runs its core at a higher rate inside to keep them out. How much higher is set in the settings (the button with two sliders).

![The settings, with Oversampling and When rendering](images/quality.png)

**Oversampling** is what you hear while playing. **Auto**, where it rests, uses what the sound needs at that moment: nothing for a quiet sound that is not being bent, more as it is pushed. **Off**, **2x**, **4x**, **8x** and **16x** fix it.

**When rendering** is what an export to a file gets. **Best** is 16 times with the finest of everything else, **As playing** is whatever Oversampling says, and the rest fix it.

**Filters**, in Settings beside them, is for playing through Kit Iron live. **In step**, where it starts, is Kit Iron as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Kit Iron adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 10% of a core at 48 kHz, where Light takes 2%, and 20% at 96 kHz and 39% at 192. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

Kit Iron comes out a little late for this: 39 samples while playing and 65 when rendering. It tells your host, which lines the other tracks up with it.

### Left and right

Each side has its own core, set the same. Kit Iron never splits the sound into middle and sides.

## Troubleshooting

**Nothing changes.** The core is not filling. Watch the words under the picture: turn Drive up, or Size up so higher notes reach it, until the heavy stretch gets to where the curve bends.

**The bass has gone thin.** Source or Grip is up: both give up some bass until the sound is loud. Bring them down.

**It got louder, or quieter.** Turn the link under the knob on, or turn Match on.

**There is a hard edge at the top.** Ring is up with Top bringing the resonance into hearing. Lower Ring for a smooth roll, or Top to put it out of earshot.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kit Iron, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kit Iron from the list. Picking it there also works on its own: Kit Iron is then switched on for you.

What you hear from Kit Iron is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Kit Iron makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kit Iron". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Kit Iron's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit Iron start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit Iron alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit Iron's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit Iron stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kit Iron in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit Iron starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit Iron alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit Iron's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit Iron needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
