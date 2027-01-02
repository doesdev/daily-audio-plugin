# Second Wind: what changed

## 0.7.0 (2027-01-02)

- **Repeats with more of the hit in them.** What is played again has more of each hit's front, kicks above all, and the ring under it has less. Some more of what plays under a hit is repeated with it; Sensitivity a little lower takes that back.
- A song you have already made will sound a little different where it plays hits again.

## 0.6.0 (2027-01-01)

- **A Mix by band can have no latency.** Linear phase, in the Mix sheet, is lit as it always was; turn it off and the bands add none, and the phase of the whole sound turns round each border instead.
- Your songs sound as they did.

## 0.5.3 (2026-12-29)

- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.5.2 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.5.1 (2026-12-28)

- Fixed: one bad sample from whatever plays before it could leave Second Wind silent or broken until it was started again. It now carries on at once.
- Fixed: a host that asked the CLAP for its editor's size, or closed the editor, while it was still opening could be brought down by it.
- Fixed: with Second Wind in your song and inside Kit Chain as well, taking one of them out could keep the other's editor from opening again.
- Takes less of the room a host has for making plugins, for the same sound, so there is more to spare inside a chain.

## 0.5.0 (2026-12-27)

- Match catches up a second and a half after a big drop in level.
- The presets Second Wind comes with are tagged by what they are for, and your own can be sorted into folders on disk. Rename a preset of your own where you tag it, and its tags go with its file when you send it to someone. Copy all the settings from the menu on the preset's name and paste them into another Second Wind, or drop a preset's file on the editor.
- Fixed: with about thirty or more DAP plugins open at once on a busy Windows machine, one could bring the host down.
- Every instance, in Settings and in the header where there is room, has all the DAP plugins that are open, up to 256, in the order of your tracks. Each has a small live picture of what goes in and what comes out, its level and its main settings: bypass one, or choose one to have all it has in front of you. Pin the ones you are working on, show them alone, and keep a set of them under a name.
- A and B, and what you can undo, are saved with your project: open the song next week and B is still there, and so are the steps back. One of A and B can be copied to the other: right-click it, or press the button beside them where there is room.
- Settings can have every DAP plugin render at Best, play at its lightest, or play with the least delay, whatever each one is set to, and each has its own choice back when you stop.
- Teach your hardware once: in Settings, under Controllers, Keep these has every new instance start with the controllers this one follows. A button on your controller can turn a switch over, or go to the next in a list, with each press.
- F11, or Full screen in Settings, gives the editor the whole screen. Escape brings it back.
- Second Wind can have a theme of its own while every other plugin keeps theirs: Theme is for, in Settings. You can make a theme there too, with each colour seen as you pick it, or drop a theme's file on the editor to keep it and wear it.
- Move one end of a link without the others: drag it with Alt held, or choose Move this one alone from its menu. It keeps the distance you leave it at, and still follows the rest.
- The menu of a setting you have moved since its preset offers to put it back to what the preset has. What your host offers in groups opens there under each group's name, and the arrow keys walk the menu.
- The bars of In and Out carry a small mark where the average over a third of a second is, beside the peak. The input counts clipped samples as the output does.
- With help on, every button says what it does. The presets, their stars and tags, links and a Mix by bands said nothing before.
- A panel taller than the sheet opens over the foot of the picture and no longer moves it, and one you widen opens wide the next time. Shut it and the keyboard is back on what opened it. An arrow key held down is one step to undo.
- The VST3 no longer lets an old tail ring on when your host stops and starts it again.

## 0.4.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Second Wind opens with.
- In the Mix's sheet you can hear one band alone, or only what Second Wind changes, in a band or in the whole sound. A render is never touched by it.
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

- It is kept with each song. Whenever you save a project, how Second Wind stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Second Wind or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Second Wind's presets.

## 0.2.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.

## 0.1.5 (2026-12-24)

- You can now hear what a render at Best will be before making it. When playing, in Settings, starts at Light, which is Second Wind as it has always played. Set it to As rendered and at 96 kHz and up the hits come back with their top over 20 kHz, for about twice the processor. Below 96 kHz the two are the same.
- With When playing at As rendered, a render is what you heard, whichever way When rendering is set.

## 0.1.4 (2026-12-09)

- A When rendering setting, in Settings, starting at Best. Best is what a render already got; As playing renders exactly what you hear while playing, for when a render must be what was heard.

## 0.1.3 (2026-12-09)

- A render to a file at 96 kHz and up finds, keeps and plays the hits again at your session's own rate, so what is played again keeps its top over 20 kHz. Playing still works at half the rate there, to save the processor.

## 0.1.2 (2026-12-09)

- At 96 kHz and up it costs about half what it did, about what it costs at 48 kHz: the strikes are found, kept and played again at half the session's rate. What it takes and leaves under 20 kHz is the same to half a decibel, measured on a kick, a hat, a burst in a chord and a click, and Tone works at the session's rate as before. The hits played again lose only what is over 20 kHz. It is a millisecond later at 96 kHz (4.8 ms) and a little earlier at 192 kHz (4.1 ms). At 88.2 kHz nothing changes.

## 0.1.1 (2026-12-08)

- Less of what is not a hit is played again with the hit. Under noise, cymbals and anything else that will not hold still, the kit's split no longer guesses at what it cannot know, and a sound that has only just begun is no longer mistaken for a moment. In a loud, flat mix where something is striking nearly all the time, the ring could build up in what was played again: it cannot now. Measured on 23 real bands, what comes with the hits in such a mix is about a decibel less. Held notes are parted from a hit as before.

## 0.1.0 (2026-12-08)

- First release: a sound's hit, played again each time its own ring has fallen as far as Depth, so each sound comes again at the pace of its own decay.
