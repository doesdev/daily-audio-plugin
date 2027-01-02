# Kit Chain

Kit Chain holds other plugins, up to 64 of them, and plays them as one. You can move them, rest them, part the sound between them and take them out while the music plays, and the whole chain is drawn as one picture: your sound on its way through every plugin, by pitch. It holds DAP plugins and any other CLAP or VST3 effect or instrument you have installed. It is free, and it stays free.

![A chain of four plugins with a band playing through it](images/editor.png)

## Getting started

Put Kit Chain on a track as an insert. With nothing in it the sound goes through exactly as it came.

![The editor before anything is in the chain](images/start.png)

Press **Add a plugin** and pick one from the list. It goes at the end of the chain. To put one somewhere else, press the small plus in that gap.

![What there is to put in](images/add.png)

The list is of the CLAP and VST3 plugins installed on this computer, by the names of their files. Nothing is opened to make it, so it is there at once, and a file with several plugins in it asks which when you pick it. An instrument is marked as one there, and in the whole list once you have picked it or have it in your chain: until then nobody has asked the file what it holds.

Each row says at its end which format the plugin is there in. One that is there as both is one row, and pressing it puts the CLAP in. For the VST3, press the button at the row's end, or the right arrow key and Enter, and choose Use the VST3. Nearly always the two are one plugin and sound the same, so there is seldom a reason to. A step stays the one it was put in as, and what it was set to is kept for that one: on a computer that has only the other, the step is gone by and says so.

A song or a preset with a VST3 in its chain needs this version of Kit Chain or a later one. An earlier one opens it without that step.

## The river

The picture is the sound going through the chain, from left to right, with the lows at the bottom and the highs at the top. Each band of it is one pitch. Bands grow wide where the sound is loud. Where a plugin makes a pitch louder its stretch is lit, and where it makes it quieter it goes dark, so you can see at a glance who does what, and follow a pitch through the whole chain.

Under each stretch is the plugin's name and how much louder or quieter it makes the sound. That is before it is matched, so it is what the plugin itself does.

The river is worked by hand:

- **Press** a stretch to pick it. The sheet below is then about that plugin. Press it again to go back to the whole chain.
- **Drag it along** to move it. A line shows the gap it will go in.
- **Pull it down** and let go to rest it: the sound then goes by it. Do the same again to have it play.
- **Double-click** it to open its own editor, or its settings where it has none.

![Kit Room on its way to a new place](images/moving.png)

With the keyboard, Tab goes from one to the next, the left and right arrows move it, down rests it, up has it play and Delete takes it out. All of it can be undone.

### A long chain

About eight plugins fit side by side with their names. A longer chain goes on past the ends of the glass, and a strip under it shows the whole of it in little: a mark for each plugin, bright where it does much to the sound and dim where it does little, an outline where it rests. The frame on the strip is the part you are looking at.

![Twenty plugins, with the whole chain in little under them](images/long.png)

Press or drag on the strip to go there, or turn the wheel over the river. With the keyboard, Tab to the strip and use the arrows, Home and End. Hold a plugin near either end of the glass while you move it and the chain goes by under it, and one you move with the arrow keys is followed.

![The same in the light theme, with one of them picked](images/long-light.png)

### Changing it while it plays

Nothing you do to the chain stops the music. A plugin that is moved is stood in for by a copy of itself that has already heard the last two seconds of what it will hear in its new place, so that a room comes in with the room already sounding and a compressor already holding. You hear a short fade from one to the other. Then the real one takes over from its copy, so what you see in its editor is what you hear.

A few plugins do not take well to being copied. For one of those choose **More** and **Never run a copy of it**: the sound then dips for a moment when it is moved. It is left out of What would be missed, which says so, and Kit Introspect does not test it.

A plugin that needs time to look ahead makes the chain later. Your host is told, and keeps the track in time with the rest. Some hosts only take that in when they next start the plugin, and until then the foot of the glass says **It changes when the host next starts it**.

## One plugin in the chain

![Kit Valve picked](images/light.png)

- **Plays**: off, it rests.
- **Matched**: what comes out of it is brought to as loud as what went in, so you judge what it does and not that it is louder. It is on from the start. A plugin that is there to change the level, a gate or a fader, wants it off.
- **Mix**: how much of the plugin you hear against what went into it. The button beside it sets that by pitch, as described under Mix by band.
- **Trim**: turns what comes out of it up or down, after the matching, from -24 to +24 dB.
- **What it does by pitch**: how much louder or quieter it makes each pitch now. The number at the top is the height of the picture.
- **Its editor**: the plugin's own window, where it has one. It floats over your host's and closes with Kit Chain's.
- **Its settings**: everything it can be set to, in its own words. Type in the field to find one.
- **Solo**: hear the sound as it leaves this plugin, with nothing that comes after it.
- **Who hears its notes**: there only for a plugin that plays notes of its own, as described under Plugins that play notes.
- **More**: part the sound here, never run a copy of it, keep the notes from it where it takes any, or take it out.

![The settings of a held plugin](images/settings.png)

### Instruments and notes

![Wound Bells between an equaliser and a compressor, with a chord played to it](images/instrument.png)

An instrument goes in like any other plugin. What it plays is added to the sound that reaches it: put one after an equaliser on a guitar and you hear the guitar with the instrument over it, and whatever comes next hears both. Kit Chain is an effect and not an instrument itself, so put it on a track with sound on it, or a silent one, and send it MIDI as your host does for an effect.

Every note, pedal, bend and controller your host sends to Kit Chain goes to every plugin in the chain that takes them, whichever lane it is in. Where the plugins before one make the sound late, the notes wait as long for it, so what is played stays with what you hear. Move a plugin while keys are down and it goes on holding them in its new place. Rest it and it is not heard, and when it plays again only the keys still down sound. Take it out and what it held is let go.

With an instrument picked, the sheet says **Instrument** by its maker's name, and two things on it are different:

- **Hears the notes** takes the place of Matched, which would have nothing to go by. Switch it off and the instrument lets go of what it holds and is not played to: with two in a chain, you choose which one plays.
- **Mix** is how much of it is added. The sound that reached it is always there whole.

Other plugins may take notes too, and one of ours takes the controllers it has been taught. For those, **Keep the notes from it** is under **More**.

![Wound Bells in the light theme](images/instrument-light.png)

### Instruments with several outputs

![A drum instrument with six outputs, one of them left out](images/outputs.png)

Some instruments have an output for each of their sounds: a drum kit with one for the kick, one for the snare and so on. Put one in and all of them are heard together. With it picked, **Every output** on its sheet opens a list of them by the names its maker gave them:

- **Heard** leaves an output out, or has it back as loud as it was.
- The line beside it is how loud that output is among the others, from -60 to +12 dB. Double-click the number to type it.
- **Its first alone** listens to nothing but the first. Some instruments then play everything into that one, and others play only what belongs there. Changing between the two starts the plugin again, so it fades out and in and lets go of what it was playing.

Unless you give them lanes of their own, they come together into one sound, which goes on down the chain with the instrument's Mix and Trim round it. Up to 64 are heard, and one that is a single channel goes to both sides.

An instrument that is already in a chain of yours has its first output alone, as it did when you saved it. The button then says **Its first output**: press it to have the rest. An effect with more than one output starts that way too.

![The same in the light theme](images/outputs-light.png)

#### An output in a lane of its own

![A drum kit with a compressor on its kick, a room on its snare and toms, and an equaliser on its hats](images/drums.png)

To put a compressor on the kick and a room on the snare, pick the instrument and press **Give each output a lane** under **More**. The sound parts straight after it: the first output is **The rest**, and each of the others has a lane with its name on it, to put plugins in like any other. With nothing in the lanes you hear what you heard before. There are eight lanes at most, so any outputs past those are with the rest.

![Where each output goes](images/drums-goes.png)

**Outputs of** the instrument, on the sheet of the split or under **Every output** on its own, has a list beside each output that says where it goes. Send several down one lane to have them done together, or any of them back to the rest. Its Mix, its Trim and whether it plays are for all of it, whichever lanes it is in.

What has a lane goes straight there, past any plugin you put between the instrument and the split: that one hears only the rest. With two instruments before the split, both can play into its lanes. **One road again** brings everything together, and so does moving the split to before the instrument.

An effect with several outputs has them all in one sound.

![The same in the light theme](images/drums-light.png)

![Where each output goes, in the light theme](images/drums-goes-light.png)

### Plugins that play notes

![An arpeggiator before Wound Bells, with its notes going on along with what is played](images/notes.png)

An arpeggiator, a chord maker or a sequencer plays notes of its own. With one picked, a button on its sheet says who hears them:

- **Nobody**: those after it hear only what they did. This is how any plugin that also has a sound starts, so a synth with a sequencer in it does not play the one after it until you ask.
- **Those after it, with what is played**: they hear both, for a harmony or a part doubled.
- **Those after it, and only them**: what you play goes to this plugin and no further, and what it makes of it plays the rest. This is how one that is there only for its notes starts.

They come to each plugin with the sound of the same moment, however late those between make it. In a chain with lanes, the notes a plugin plays are heard in its own lane and by whatever comes after the lanes meet, not in the lanes beside it. Rest the plugin and your own notes go by it as they came. One plugin hears at most eight at once: what you play, and the seven nearest before it that play notes.

A plugin that makes notes and no sound can go in as well: the sound goes by it untouched. It needs to come before what it plays.

![The same in the light theme](images/notes-light.png)

### What its sidechain hears

A plugin with a sidechain has one more list in its foot. It can hear the track's sidechain, what comes into the chain, or what comes out of any plugin before it. A compressor late in the chain can be worked by the sound as it was at the start, say.

Where it hears the track's sidechain, the list beside that says whose sound that is: the track your host routes to Kit Chain, or any other DAP plugin that sends. That is one choice for the whole chain. In a host's list it is **Sidechain source**. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Kit Chain in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**.

## Parting the sound

Pick a plugin, press **More**, and choose a way to part the sound there. The river parts, the plugin you picked is in the first lane, and each lane takes plugins of its own.

![Parted by pitch, with one plugin for the highs and two for the lows](images/split.png)

| | What each lane gets |
|---|---|
| Side by side | The whole sound, in each of two to eight lanes, shared out so that lanes with nothing in them add up to what came in |
| By pitch | Two to eight parts of the spectrum. **Border** is where one ends and the next begins |
| Middle and sides | What the two speakers share, and what they do not |
| Hits and the rest | The start of every hit, and all that goes on after it |
| By output | What each output of the instruments before it plays, as described under An output in a lane of its own. It is there to pick once an instrument with several outputs comes before |

Lanes with nothing in them add back to the sound that came in, closer than anyone could hear. Parting by pitch makes the chain about 5 ms late with its border at 900 Hz, more with one lower down or two close together, and hits and the rest about 4 ms. The others add nothing.

Press the line over the lanes to change how the sound parts, how many lanes there are and where the borders are. **One road again** puts all its plugins in one row. There can be four of these in a chain, one after another and not one inside another.

![The same in the light theme](images/split-light.png)

With more than four lanes their names, and those of the plugins in them, are on one line over each. Where a lane is too narrow for a plugin's number beside its name, point at it and the foot says it. In a split by pitch each lane is drawn mostly as its own part of the spectrum, with a little room either side for what a plugin adds.

![Eight lanes by pitch](images/lanes.png)

![The same in the light theme](images/lanes-light.png)

## What would be missed

With music playing, press **What would be missed**. The last two seconds are played again, unheard, through a copy of the chain: once whole, and once without each plugin in turn. Each then wears how far the sound is from the whole without it, once both are as loud. A big number is a plugin that is doing a lot. A small one is a plugin you could take out and hardly hear gone.

![What each plugin is worth to this sound](images/missed.png)

It is about those two seconds. A plugin that only works in the chorus is worth nothing in the verse, so ask where it matters. A sound with chance in it, such as a chorus that drifts, is a little different every time it is played, and a number under one decibel can be only that. It is a measure and not a judgement: a gentle plugin with a small number may be the one that makes the song.

The numbers go when you change the chain, since they were about the one before. Press it again to put them away yourself.

![The same in the light theme](images/missed-light.png)

## Hands

Your host cannot see inside the chain, so Kit Chain has sixteen Hands it can see. Each can move any settings of any plugins inside, and can be automated or put on a knob.

![Hand 1, which moves the valve's Bias](images/hands.png)

Press **Hands**, choose one, press **Learn**, then move a setting, in the plugin's own editor or in its settings here. It is now on that Hand. Do it again to add more: one Hand can move several, and all the Hands together can hold 32. For each you set where it is with the Hand at 0% and at 100%, and they may be either way round. **Let go** takes it off.

The first two that hold something are on the sheet, by the name of what they move. In a host's list they are **Hand 1**, **Hand 2**, **Hand 3**, **Hand 4**, **Hand 5**, **Hand 6**, **Hand 7**, **Hand 8**, **Hand 9**, **Hand 10**, **Hand 11**, **Hand 12**, **Hand 13**, **Hand 14**, **Hand 15** and **Hand 16**.

## The whole chain

**Input** and **Output** are the two rings of the one knob, each from -24 to +24 dB. Input is how hard the chain is pushed. With **Link levels** on, the button in the middle of the knob, turning Input up turns Output down by as much. **In** and **Out** beside it are the peaks before and after.

**Mix** blends the whole chain with the sound that came in, lined up however late the chain is. **Match** brings what comes out of the whole chain to as loud as what came in, before Output. **Bypass** is the button at the top right, and your host's own bypass.

### Mix by band

The small round button beside a Mix opens it by pitch: all of the effect in the low mids and none in the bass, say. It is there for the whole chain and for each plugin in it. Double-click the picture to cut it into bands, up to six, drag a band up or down to set it and a border to move it. More than one band makes the sound 5 to 40 ms later, which the sheet says.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's list the whole chain's are **Bands**, **Border 1**, **Border 2**, **Border 3**, **Border 4**, **Border 5**, and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**.

## Projects, undo and presets

Your project keeps the chain, everything round each plugin, and everything each plugin saves. If a plugin is not on the computer you open it on, its place is kept with all its settings, the sound goes by it, and it plays again once it is installed.

![A plugin that is not here](images/missing.png)

Undo, and **A B**, cover the chain and what is round each plugin. Undo covers a held plugin's settings when you move them in Kit Chain, but not what you turn in its own editor. A and B do not keep what is inside the plugins.

![Presets of your own, with the plugins in each](images/presets.png)

A preset is the whole chain: which plugins, in what order and how the sound is parted, what is round each and on each Hand, and everything each plugin saves. Press the name at the top, then **Save as new**. Under the name of each preset you have saved the list says which plugins are in it. Press one to load it. The chain changes while the music plays, and one undo brings back the one that was there, with every plugin as you had set it. A preset with plugins in it is not played when you only point at it.

A preset that has no plugins in it, **Init** among them, changes Kit Chain's own settings and leaves the chain as it is. If a preset has a plugin that is not on this computer, its place is kept as it is in a project. The dot beside the name says that the settings or the chain have changed since you loaded it, but not that you turned something inside one of the plugins.

## Seen from outside

Kit Introspect can look at Kit Chain as one plugin and measure it with everything in it, and it is told what the chain is made of. DAP plugins inside the chain can be looked at and linked one by one, as they can anywhere. A plugin by another maker in the chain can be looked at too: pick this Kit Chain in Kit Introspect and press the plugin in the row at the top. What it does to each pitch, what it is set to, what it costs and only what it changes are there as for one of ours, and its tests are run on a copy nobody hears.

## What to know

**A plugin in the chain runs inside your host.** One that crashes takes the host with it, as it would on a track of its own. If that happens while Kit Chain is starting a plugin, it remembers which, and that one stays resting when you open the project again and says why. **Try it again** gives it another chance.

**A plugin that goes wrong is left out.** If one gives out something that is not a sound, or something forty decibels over full scale, it is gone by from that moment and says so.

**It costs next to nothing of its own**: about a seventh of a percent of one core, and as much again for each plugin on top of what that plugin itself costs, or a little more each in a very long chain. Parting the sound into hits and the rest costs about two percent. All of it is done on one core, lanes side by side included, so a chain of heavy plugins is as heavy as they are together. Each plugin also takes a little over 1 MB of memory at 48 kHz, four times that at 192 kHz, beside its own.

**What renders is what each plugin renders.** Every plugin inside is told when your host is rendering.

**A file in use cannot be replaced.** While your host is open the files of the plugins it holds are in use, so close it before you update them.

## Troubleshooting

**A plugin I have is not in the list.** CLAPs and VST3s are listed, from the folders each format names and any in `CLAP_PATH`. Plugins of any other format are not.

**A plugin seems to do nothing.** See whether it is resting, whether another is on Solo, and whether its Mix is up. If it is there to change the level, switch **Matched** off.

**An instrument makes no sound.** See whether your host sends MIDI to Kit Chain: most want an effect picked as where a MIDI track goes. Then see whether **Hears the notes** is on and its Mix is up.

**The river does not move.** Nothing is playing, or your host rests a silent track.

**Its editor does not open.** The foot of the glass says why. Its settings are still there under **Its settings**.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kit Chain, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kit Chain from the list. Picking it there also works on its own: Kit Chain is then switched on for you.

What you hear from Kit Chain is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what the chain makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kit Chain". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by the chain's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit Chain start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit Chain alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit Chain's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit Chain stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one.

![What two songs used](images/songs.png)

Press one to load it, with every plugin that was in the chain as it was set, and one undo takes you back. One that had no plugins in it is played when you point at it. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

**A whole channel** brings every DAP plugin that was on a channel of another song. Press **Add a plugin**, choose **A whole channel** and pick one. Each goes in at the end of the chain as a step, set as it was when that song was last saved and not matched in level, so that it does what it did there. What was in a Kit Chain on that channel comes as steps of its own, plugins by other makers with it. One undo takes them all out again. The list then says how many went in, what was left out and why: a plugin that is not on this computer, or more than the 64 a chain holds.

A host does not tell a plugin what stands before it. The steps are in the order they were added there or, once that song has been opened again, the order its host opened them in. Where even that is not known, as for what an earlier version kept, the list says so and has them by name. A Kit Chain's own Mix, levels and Hands stay behind, and so does how each plugin was sent and whose sound it took. Plugins by other makers that were on the channel itself, and not in a Kit Chain, are not kept and so are not brought.

There is one for each Kit Chain in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit Chain starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit Chain alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit Chain's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit Chain needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
