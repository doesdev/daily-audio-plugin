# Wound Bells: what changed

## 0.7.4 (2026-12-30)

- Fixed: the presets that bring a sound of their own (the gong, the glasses, the blocks, the choir and the strings) brought it in and then went on striking the body. They strike the sound now, as they were made to.
- It takes a tenth less of the processor.
- A linked setting moved alone no longer now and then takes the others with it, on a busy machine.

## 0.7.3 (2026-12-29)

- Fixed: notes landed a little early in a host, by four tenths of a millisecond as you play and seven in an export, because Wound Bells said it was later than it is. They now land where they were put, and the same in both. The sound is the same.

## 0.7.2 (2026-12-29)

- The first few milliseconds after it starts, in a render as well, are oversampled as much as the rest.
- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.7.1 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.7.0 (2026-12-28)

- The other sounds in a file's folder are a press away: press **Sound**, then the arrows at **In its folder**, to play the one before or after it.
- Look closer at the file a sound is cut from: the wheel over it, or **+** and **-**, down to a twentieth of a second across.
- A project opened again has the file its sound was cut from, if it is still where it was, so another part of it can be taken without choosing it again.

## 0.6.1 (2026-12-28)

- Takes less of the room a host has for making plugins, for the same sound, so there is more to spare inside a chain.

## 0.6.0 (2026-12-27)

- Strike a sound of your own. Let go of a file anywhere on the window, or press Sound to choose one, and each key strikes that: up to twenty-four overtones of it, each as loud and as long as it was. The core bends them all, so a hard strike starts sharp and settles, and a loud note pulls the rest up with it. The new Own pill goes between it and the bodies.
- Choose which part of a file is played. The first minute of it is drawn from end to end: drag the part along it, or either end, or type where it begins and how long it is. Each part you try is one step to undo.
- Six sounds come with it: Glass, Gong, Wood, String, Voice and Snare, and five new presets are made of them.
- Mallet at its default leaves a sound's own balance alone. Shorter brightens it and longer darkens it.
- The sound that is played is kept in the project and in your presets, so it never asks where a file went. Undo brings the last one back, and A and B each have their own.
- With no sound brought in, Wound Bells sounds exactly as it did.

## 0.5.0 (2026-12-27)

- On steel, a coil pushed hard adds less that was never played.
- Filters, in Settings: Least delay makes it 34 samples sooner, for playing through it live, and turns the very top of what it adds a little for that. It opens In step, which is as it always was, and a render never uses Least delay.
- The presets Wound Bells comes with are tagged by what they are for, and your own can be sorted into folders on disk. Rename a preset of your own where you tag it, and its tags go with its file when you send it to someone. Copy all the settings from the menu on the preset's name and paste them into another Wound Bells, or drop a preset's file on the editor.
- Fixed: with about thirty or more DAP plugins open at once on a busy Windows machine, one could bring the host down.
- Every instance, in Settings and in the header where there is room, has all the DAP plugins that are open, up to 256, in the order of your tracks. Each has a small live picture of what goes in and what comes out, its level and its main settings: bypass one, or choose one to have all it has in front of you. Pin the ones you are working on, show them alone, and keep a set of them under a name.
- A and B, and what you can undo, are saved with your project: open the song next week and B is still there, and so are the steps back. One of A and B can be copied to the other: right-click it, or press the button beside them where there is room.
- Settings can have every DAP plugin render at Best, play at its lightest, or play with the least delay, whatever each one is set to, and each has its own choice back when you stop.
- Teach your hardware once: in Settings, under Controllers, Keep these has every new instance start with the controllers this one follows. A button on your controller can turn a switch over, or go to the next in a list, with each press.
- F11, or Full screen in Settings, gives the editor the whole screen. Escape brings it back.
- Wound Bells can have a theme of its own while every other plugin keeps theirs: Theme is for, in Settings. You can make a theme there too, with each colour seen as you pick it, or drop a theme's file on the editor to keep it and wear it.
- Move one end of a link without the others: drag it with Alt held, or choose Move this one alone from its menu. It keeps the distance you leave it at, and still follows the rest.
- The menu of a setting you have moved since its preset offers to put it back to what the preset has. What your host offers in groups opens there under each group's name, and the arrow keys walk the menu.
- The bars of In and Out carry a small mark where the average over a third of a second is, beside the peak. The input counts clipped samples as the output does.
- With help on, every button says what it does. The presets, their stars and tags, links and a Mix by bands said nothing before.
- A panel taller than the sheet opens over the foot of the picture and no longer moves it, and one you widen opens wide the next time. Shut it and the keyboard is back on what opened it. An arrow key held down is one step to undo.
- The VST3 no longer lets an old tail ring on when your host stops and starts it again.

## 0.4.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Wound Bells opens with.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- Hear what a render will be before you make it: When playing, in Settings, at As rendered plays what a render at Best gets. It is heavy, so it starts at Light, which is what you have heard until now.
- With Oversampling on Auto, the low end stays put when the rate changes. Each change could push it off for up to half a second, most of all when driven hard, so a mix with a deep bass will sound a little different, and steadier.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.3.1 (2026-12-26)

- Nothing you will hear or see: it is built with a newer compiler, and a few lines are written the way that one asks for.

## 0.3.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Wound Bells stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Wound Bells or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Wound Bells's presets.

## 0.2.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.

## 0.1.0 (2026-12-10)

- First release: an instrument of struck coils with every key on one core, so a hard note rings sharp and settles, and a loud note pulls every other ringing note up with it.
