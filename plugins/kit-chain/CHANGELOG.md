# Kit Chain: what changed

## 0.11.0 (2027-01-02)

- **Hits and the rest come further apart.** In a chain split into hits and what follows, more of each hit's front goes to the hits, kicks above all. Some more of what plays under a hit goes with it.
- A song with a chain split that way will sound a little different. No other chain changes.

## 0.10.0 (2027-01-01)

- **A Mix by band can have no latency.** Linear phase, in the Mix sheet, is lit as it always was; turn it off and the bands add none, and the phase of the whole sound turns round each border instead. The Mix round each plugin in the chain has the same choice.
- Your songs sound as they did.

## 0.9.3 (2026-12-31)

- Fixed: some makers' synths in a chain could take your host down with them where it did not say how fast the song goes. Another maker's plugin in a chain is now always told a tempo.
- Fixed: a tick, or a scrap of what was playing before, as you moved to another place in a song with some makers' plugins in a chain. They hold back as much sound as they are late and let it go once they are played again; what is left over is now silent.

## 0.9.2 (2026-12-30)

- Fixed: with Input up and Output down by as much, or the other way about, the first moments of a song or a render were too loud, by 13 dB at the worst, and so was the moment a preset moved them both. It is now as loud from the first sample as it is once settled, and stays so as the two move.

## 0.9.1 (2026-12-29)

- Fixed: with **Always wait for it** picked for a sidechain another DAP plugin sends, some hosts stopped your song every two seconds to make it a little later each time, and the sidechain stayed late all the same. It is now on time, and your song is stopped at most once or twice, as it settles.
- The track a sidechain is sent from is now held back as long as the plugin that waits for it, and your host is told. That is what puts the two on time in a host that starts a late track sooner. Both plugins have to be from this day on.

## 0.9.0 (2026-12-29)

- An instrument's outputs can go down lanes of their own: a compressor on the kick, a room on the snare, all from one drum plugin. Pick the instrument and press Give each output a lane under More, then put plugins in the lanes. Where each output goes is in the list of its outputs.
- An instrument that plays into silence no longer says it makes the sound 75 dB louder.
- What Kit Introspect shows of what your host has asked is in the order it asked, on a busy computer too.

## 0.8.3 (2026-12-29)

- Fixed: an export made faster than real time could come out as silence, or lose everything after its first moment, with a plugin in the chain that is at its best only in a render: Kit Valve is one, as it comes. If you have exported with Kit Chain, in any version up to this one, listen to those files again. One exported in real time with 0.8.1 or 0.8.2 is right.
- Fixed: the chain could drop out for an instant just after playing began, or after a change of block size or sample rate, while a plugin in it was started a second time for nothing.
- A render begins clean: nothing still ringing in a plugin from an earlier one is at the start of the file.

## 0.8.2 (2026-12-29)

- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.8.1 (2026-12-28)

- Fixed: in the VST3, an export, or a change of block size or sample rate, left every plugin in the chain out: the file had the sound as it came in, and each plugin then said it was already playing until you had it tried again. The chain is now in every export, and plays on after. If you have exported with Kit Chain before, listen to those files again.
- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.
- Fixed: double-clicking a plugin in the chain opens its editor again. It only picked it and let it go.
- The list of plugins opens with the cursor in its search, so you can type a name straight away.
- Fixed: in What it does by pitch, the bars no longer run over the words that say how far they go.

## 0.8.0 (2026-12-28)

- Every output of an instrument is heard: a drum kit with one each for its kick, snare and hats plays whole, where only its first output did. A button on its sheet opens them by name, each with a level and a switch to leave it out.
- An instrument already in a chain of yours goes on with its first output alone, so every song and preset plays as it did. Its button says so, and has the rest for one press. An older version opens a chain with every output in it, and plays the first.

## 0.7.0 (2026-12-28)

- Notes a plugin in the chain plays can be heard by those after it: an arpeggiator, a chord maker or a sequencer in front of an instrument plays it. They come on time, however late the plugins between make the sound, and no note is left hanging when either is moved, rested or taken out.
- Each plugin that plays notes says so on its sheet, with a button for who hears them: nobody, those after it along with what you play, or those after it in place of what you play.
- Plugins that make notes and no sound can go in the chain, where they were refused. The sound goes by them as it came, and those after them hear their notes in place of yours from the start.
- A plugin already in a chain of yours hands on no notes until you say so, so every song and preset plays as it did. An older version opens a chain with this set, and hands none on.

## 0.6.2 (2026-12-28)

- Fixed: a plugin you had just put in the chain could say "NaN dB" under its name, where how much louder it makes the sound should be. It says the number.
- Fixed: one bad sample from the plugin before Kit Chain had the plugins in it left out until you tried them again. They carry on.
- Fixed: a host that asked the CLAP for its editor's size, or closed the editor, while it was still opening could be brought down by it.
- Fixed: the host could go down where Kit Chain was taken out, or its song shut, while the editor of a plugin in it was still opening.
- Fixed: Kit Chain could bring the host down when a plugin was put in it, or as a copy of the chain was made to be tried, most of all with a large plugin such as Kit Valve, which was the one that was blamed. The chain filled nearly all the room a host has for this before the host had used any of it. It takes a quarter of what it did.

## 0.6.1 (2026-12-27)

- Nothing you will hear or see: a line is written the way the kit now asks for, so that a plugin can choose what its presets take along. Kit Chain's take what they did.

## 0.6.0 (2026-12-27)

- Instruments can go in the chain, CLAP or VST3. What one plays is added to the sound that reaches it, so nothing before it is lost and everything after it hears the two together.
- Notes, pedals, bends and controllers your host sends to Kit Chain reach every plugin in the chain that takes them, on time however late the plugins before it make the sound. Move, rest or take out a plugin while keys are down and no note is left hanging.
- Each instrument has Hears the notes, to play one of two and not the other. For any other plugin that takes notes, Keep the notes from it is under More.
- The sound can be parted into up to eight lanes, side by side or by pitch, where it could be four. Each has a name, and every name still fits in the smallest window.
- What would be missed counts what was played, so an instrument is told by what it adds.
- Fixed: a few VST3s by other makers brought the host down as it closed, having never been told they were done with.
- Fixed: a plugin that writes past the end of its sound, as one we tried does when a note falls at the wrong moment, could bring the host down. It now spoils nothing.
- A song with an instrument in the chain, or with more than four lanes, needs this version. An older one goes by the instrument and opens only the first four lanes, and loses the rest if you save. Every other song opens as it was.
- Where lanes that share one sound part and meet, the picture is no brighter than the rest of the river.

## 0.5.0 (2026-12-27)

- VST3 effects can go in the chain beside CLAPs, with their own editors, their settings and what they save. A plugin you have as both is one row in the list: press it for the CLAP, or choose the VST3 from the button at its end.
- A song or preset with a VST3 in it needs this version. An older one opens it without that plugin, and loses it if you save. Songs with only CLAPs are as they were.
- Plugins in the chain are told where your loop is and which bar it is, so those that keep time by them do.
- A plugin you have only in the other format says so, in place of only saying it is missing.
- Star the plugins you reach for in the list of what is installed, and they come first from then on.
- The list of installed plugins opens as quickly with hundreds of them as with ten.
- Brings in a whole channel of another song as steps, with one undo.
- What went wrong is said at the foot, where before only a screen reader had it.
- A plugin by another maker in the chain can be looked at in Kit Introspect: its curve, silent tests, its settings, what it costs, and only what it changes to hear.
- Fixed: Never run a copy of it now keeps to tests and to What would be missed too, which says so.
- Every pill says what it does with help on: Hands, Add a plugin, What would be missed, Solo and the rest said nothing before.
- A chain holds up to 64 plugins, where it held twelve. Songs and presets open as they did.
- A chain too long for the picture goes on past its ends, with every plugin's name readable, and a strip underneath shows the whole of it, bright where a plugin does much. Press or drag the strip, or turn the wheel, to go along it.
- Hold a plugin near the end of the picture while you move it and the chain goes by under it.
- Rename a preset of your own where you tag it, and its tags go with its file when you send it to someone.
- The sidechain can be a pulse at the tempo or the notes played to Kit Chain, with no track behind it: pick either where you choose which sender it takes.
- A sidechain sent to Kit Chain can be waited for, in a render or always, so the two are on time whichever your host runs first. Your host is told. It works between programs at different sample rates too.
- How loud the sidechain is taken can be set, by 24 dB either way, wherever it comes from.
- Match catches up a second and a half after a big drop in level.
- Fixed: with about thirty or more DAP plugins open at once on a busy Windows machine, one could bring the host down.
- Every instance, in Settings and in the header where there is room, has all the DAP plugins that are open, up to 256, in the order of your tracks. Each has a small live picture of what goes in and what comes out, its level and its main settings: bypass one, or choose one to have all it has in front of you. Pin the ones you are working on, show them alone, and keep a set of them under a name.
- A and B, and what you can undo, are saved with your project: open the song next week and B is still there, and so are the steps back. One of A and B can be copied to the other: right-click it, or press the button beside them where there is room.
- Settings can have every DAP plugin render at Best, play at its lightest, or play with the least delay, whatever each one is set to, and each has its own choice back when you stop.
- Teach your hardware once: in Settings, under Controllers, Keep these has every new instance start with the controllers this one follows. A button on your controller can turn a switch over, or go to the next in a list, with each press.
- F11, or Full screen in Settings, gives the editor the whole screen. Escape brings it back.
- Kit Chain can have a theme of its own while every other plugin keeps theirs: Theme is for, in Settings. You can make a theme there too, with each colour seen as you pick it, or drop a theme's file on the editor to keep it and wear it.
- Move one end of a link without the others: drag it with Alt held, or choose Move this one alone from its menu. It keeps the distance you leave it at, and still follows the rest.
- The menu of a setting you have moved since its preset offers to put it back to what the preset has. What your host offers in groups opens there under each group's name, and the arrow keys walk the menu.
- The bars of In and Out carry a small mark where the average over a third of a second is, beside the peak. The input counts clipped samples as the output does.
- With help on, every button says what it does. The presets, their stars and tags, links and a Mix by bands said nothing before.
- A panel taller than the sheet opens over the foot of the picture and no longer moves it, and one you widen opens wide the next time. Shut it and the keyboard is back on what opened it. An arrow key held down is one step to undo.
- The VST3 no longer lets an old tail ring on when your host stops and starts it again.

## 0.4.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Kit Chain opens with.
- In the Mix's sheet you can hear one band alone, or only what Kit Chain changes, in a band or in the whole sound. A render is never touched by it.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.3.0 (2026-12-26)

- A preset is the whole chain. Save one and it has every plugin, how each was set, their order, how the sound is parted, and what is round each. Load it and the chain changes while the music plays; one undo brings back the one you had, as you had it. The list says which plugins are in each.
- What a song used comes back whole too. Press a Kit Chain under Songs and its plugins are there as they were, and Keep puts all of it among your own presets.
- Tidy no longer calls a chain "as it starts" when only the plugins in it had been touched, or two chains the same when only their plugins differed.
- A plugin put in after an undo always starts fresh. It could start with the settings of a plugin the undo had taken out.
- Presets saved before this version have no plugins in them, and leave the chain you have as it is.

## 0.2.1 (2026-12-26)

- Nothing you will hear or see: it is built with a newer compiler, and a few lines are written the way that one asks for.

## 0.2.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Kit Chain stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Kit Chain or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Kit Chain's presets.

## 0.1.1 (2026-12-25)

- Closed while it was still finding what would be missed, it could leave the plugins it held in memory until the host was shut. They always go with it now.

## 0.1.0 (2026-12-25)

- First release: put up to twelve plugins in one, ours or any CLAP you have installed, and move them, rest them or take them out while the music plays. The whole chain is one picture of your sound on its way through. Each plugin has a Mix, a trim and level matching of its own. Part the sound side by side, by pitch, into the middle and the sides, or into the hits and what follows, with different plugins on each. Ask what would be missed and it plays the last seconds again without each plugin in turn. Sixteen Hands let your host automate anything inside. Free.
