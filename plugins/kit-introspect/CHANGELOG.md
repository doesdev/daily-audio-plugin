# Kit Introspect: what changed

## 0.5.0 (2026-12-29)

- **Changes** has a second list, **What the host asked**: every call your host made to the plugin you look at, the latest first, with how long each took and how many blocks of sound it played between them. It is there for each of our plugins from this version on.
- Says when a host asks for sound while it is still setting a plugin up, sends more of it at once than it said it would, or is kept waiting by the plugin for nearly half a second or more.
- A capture holds what the host asked of each of our plugins, and which host it was. None of it is yours: no names, no sound, no files.

## 0.4.2 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.4.1 (2026-12-28)

- Fixed: one bad sample from whatever plays before it could leave Kit Introspect silent or broken until it was started again. It now carries on at once.
- Fixed: a host that asked the CLAP for its editor's size, or closed the editor, while it was still opening could be brought down by it.
- Fixed: with Kit Introspect in your song and inside Kit Chain as well, taking one of them out could keep the other's editor from opening again.
- Takes less of the room a host has for making plugins, for the same sound, so there is more to spare inside a chain.

## 0.4.0 (2026-12-27)

- Looks at any plugin inside a Kit Chain, whoever made it, with silent tests and what it costs.
- Hear what it changes can match the level first, so you hear more than a change of volume. It works on a whole Kit Chain too.
- What a Kit Chain costs counts everything in it, and a capture holds what every plugin in one was set to and would save.
- With Tests on, Wave shows the shape a plugin bends a wave into, level in against level out, at any of twelve notes.
- Distortion can be drawn five ways: each harmonic, each power of the bend, two notes together, by pitch and level, and all that comes out for every note that goes in, with what folds back in red.
- Drop a sound file on it, or choose one, and see what the plugin makes of that sound. A silent copy plays it, you never hear it, and it never leaves your computer.
- Look closer at any picture but Cost: drag a box, turn the wheel or use the keys. Whole picture puts it back.
- The presets Kit Introspect comes with are tagged by what they are for, and your own can be sorted into folders on disk. Rename a preset of your own where you tag it, and its tags go with its file when you send it to someone. Copy all the settings from the menu on the preset's name and paste them into another Kit Introspect, or drop a preset's file on the editor.
- Fixed: with about thirty or more DAP plugins open at once on a busy Windows machine, one could bring the host down.
- Every instance, in Settings and in the header where there is room, has all the DAP plugins that are open, up to 256, in the order of your tracks. Each has a small live picture of what goes in and what comes out, its level and its main settings: bypass one, or choose one to have all it has in front of you. Pin the ones you are working on, show them alone, and keep a set of them under a name.
- A and B, and what you can undo, are saved with your project: open the song next week and B is still there, and so are the steps back. One of A and B can be copied to the other: right-click it, or press the button beside them where there is room.
- Settings can have every DAP plugin render at Best, play at its lightest, or play with the least delay, whatever each one is set to, and each has its own choice back when you stop.
- Teach your hardware once: in Settings, under Controllers, Keep these has every new instance start with the controllers this one follows. A button on your controller can turn a switch over, or go to the next in a list, with each press.
- F11, or Full screen in Settings, gives the editor the whole screen. Escape brings it back.
- Kit Introspect can have a theme of its own while every other plugin keeps theirs: Theme is for, in Settings. You can make a theme there too, with each colour seen as you pick it, or drop a theme's file on the editor to keep it and wear it.
- Move one end of a link without the others: drag it with Alt held, or choose Move this one alone from its menu. It keeps the distance you leave it at, and still follows the rest.
- The menu of a setting you have moved since its preset offers to put it back to what the preset has. What your host offers in groups opens there under each group's name, and the arrow keys walk the menu.
- The bars of In and Out carry a small mark where the average over a third of a second is, beside the peak. The input counts clipped samples as the output does.
- With help on, every button says what it does. The presets, their stars and tags, links and a Mix by bands said nothing before.
- A panel taller than the sheet opens over the foot of the picture and no longer moves it, and one you widen opens wide the next time. Shut it and the keyboard is back on what opened it. An arrow key held down is one step to undo.
- The VST3 no longer lets an old tail ring on when your host stops and starts it again.

## 0.3.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Kit Introspect opens with.
- **Hear what it changes** plays only what one of our plugins does to the sound: what comes out of it less what went in. A render is never touched by it.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.2.1 (2026-12-26)

- Nothing you will hear or see: it is built with a newer compiler, and a few lines are written the way that one asks for.

## 0.2.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Kit Introspect stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Kit Introspect or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Kit Introspect's presets.

## 0.1.0 (2026-12-25)

- First release: pick any other DAP plugin that is open and see what it does to your sound while it plays: tone, level, distortion, the wave, its cost, and what each setting you move does. It also measures with test sounds that nobody hears, tries one setting five ways at once, and says in words what is wrong. With Kit Send at the head of a chain it looks at the whole chain, other makers' plugins and all. Capture keeps everything as a folder of plain files. Free.
