# Small Hours

A loudness contour that steps back by itself. Played quietly, the ear loses the bass and the top, so a contour lifts both. It should ease as the sound gets louder, and on a hi-fi that is a knob ganged to the volume. Here the two lifts are made by coils on one core, each taken off a second winding: the louder the sound, the fuller the core, and the less of each lift there is. Nothing measures the level, and there is no attack or release to set. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a mix or a track that has to carry at low level. Set **Bass** and **Top** for how it should sound in the quiet parts. Then play a loud part and set **Drive** so that the bar under the picture fills there and the solid line drops toward the faint one.

![Played quietly](images/quiet.png)

### The picture

Pitch runs along the bottom. The dotted line is the contour as it is set, which is how it is when played quietly. The solid line, with the room under it filled, is the contour as the core has it now. The faint line is the least it can be: what a full core still passes, about a sixth of what each lift adds.

Under them is the core, as one bar, with how full it is and what the bass lift has come to against what it was set to.

The line is worked out from how full the core is, to show how much of the contour is left. It is not a measurement of the sound.

Drag the picture across for the pitch the bass is lifted under and up for how far it is lifted; hold Shift for fine.

### Setting things

Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there.

![The light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

**Bass** is how far the bass is lifted, played quietly, and **Under** the pitch it is lifted under.

**Top** is how far the top is lifted, played quietly, and **Over** the pitch it is lifted over.

**Drive** is how hard the sound is pushed into the core. The harder, the sooner the contour steps back as the sound gets louder. At nothing it never does, and this is two plain shelves.

![Drive held](images/held.png)

It is the bass that fills a core, far sooner than the top. So it is loud bass that takes the contour away, and it takes it off both lifts, since they are on one core. Loud treble with no bass under it keeps its lift.

### The coil's window

![The coil's window](images/coil.png)

Coil, at the foot, opens the core: **Drive** again, with **Size** and **Iron**, and a character to choose.

**Size** is the pitch at which a full level fills the core. Higher, and more of the sound fills it, so the contour goes sooner.

**Iron** is what the core is made of. Nickel holds the contour and then lets go of it at a level. Steel eases it early and gently.

A character sets those three. At rest puts them back. The small picture there is the bass lift drawn as the kit's plain band, which moves as the core fills; in this plugin it gives way instead, as the main picture shows.

### Levels, Mix and quality

**Input** and **Output** are the knob of two rings beside the meters, and **Link levels** ties them so that pushing the input harder does not make it louder. Input is the other way to fill the core. **Mix** is how much of what comes out is the contour; the sound it is mixed with waits as long as it is late. **Match**, the two bars on the header, holds how loud it goes out to how loud it came in. **Bypass** is the power button.

**Oversampling** and **When rendering**, in Settings, set the rate the coils run at. A coil bends the sound, and at a higher rate what it adds does not fold back into hearing.

**Filters**, in Settings beside them, is for playing through Small Hours live. **In step**, where it starts, is Small Hours as it always was. **Least delay** makes it 34 samples sooner while you play, 0.7 ms at 48 kHz, and tells your host so. The price is at the very top, and only in what Small Hours adds: at 10 kHz that is turned in phase by up to an eighteenth of a turn, and by more above it, so a bright sound driven hard can be up to a decibel different at 15 kHz. The sound itself goes round the filters either way, so nothing is lost where the two are mixed. A render has the time, and never uses it.

**When playing**, beside them, is what you hear while playing. **Light**, where it starts, goes by the settings above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: sixteen times the rate whatever Oversampling says, and the steeper filters. It is heavy, and meant for a listen and not to be left on. On the machine it was measured on it took 30% of a core at 48 kHz, where Light takes 3%, and 60% at 96 kHz; at 192 kHz it took more than a whole core, so it cannot keep up there. It is 26 samples later than In step, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

The output never goes past 18 dB over full scale.

## What it cannot do

It is not calibrated to hearing or to how loud your speakers are: the contour is two shelves you set, and how soon it goes is Drive. And the lift is taken away inside each turn of the wave, so a loud low note is not only lifted less but bent a little, which adds harmonics.

## Troubleshooting

**The contour never eases.** Turn Drive up, or push the Input. Loud treble alone will not do it: it is bass that fills the core.

**It eases on everything.** Turn Drive down, or lower Size in the coil's window.

**Loud bass sounds rough.** That is the lift being bent as it is taken away. Less Drive, a smaller Bass, or some steel in Iron softens it.

**The line on the picture is not what I hear exactly.** It is worked out from how full the core is, not measured.

## Sending

Any DAP plugin that listens to a sidechain can listen to Small Hours, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Small Hours from the list. Picking it there also works on its own: Small Hours is then switched on for you.

What you hear from Small Hours is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Small Hours makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Small Hours". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Small Hours's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Small Hours start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Small Hours alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Small Hours's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Small Hours stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Small Hours in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Small Hours starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Small Hours alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Small Hours's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Small Hours needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
