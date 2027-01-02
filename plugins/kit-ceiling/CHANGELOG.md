# Kit Ceiling: what changed

## 0.7.0 (2027-01-02)

- **Learn**, the first tab, sets it for your song. Choose how open or how slammed the sound should be, press Learn, play the loudest part and press Set it. It finds how hard to drive it, how far the two sides should be held together and how the gain should come back, by playing what it heard through itself each way, and says what it did and why. Undo puts it all back in one step.
- Learn never does more damage than the plugin does as it opens, and where a mark would cost too much it stops short and says by how much.
- **From a record** takes the mark from a track you like: play it through, and Aim is set to how open it is.
- Fixed: **Taken**, and the most that was taken, now count a peak over full scale whole. They had stopped counting at 0 dB, so a sound driven hard read about 1 dB taken where it was 6 or more.
- Your songs sound as they did.

## 0.6.0 (2027-01-02)

- It sounds different, and cleaner at Light: with two gains, a hit no longer pulls the bass and everything else down with it for longer than it lasts. A bass line under drums holds steadier, a dense mix moves less, and the same loudness takes as much push or less: 2.5 dB less on a track that is mostly sub.
- What it costs: a single held bass note pushed hard is a little less clean than it was, though you are unlikely to hear it.
- **Link strikes** does more than it did for a hit on one side with no bass in it. Turn it up if the picture moves more than you like.
- Projects you have already made will sound this way too. **Gains** at One is as it was.
- Typing a preset's name, or looking for one, no longer loses its place after the first letter.

## 0.5.0 (2026-12-31)

- It sounds different at Light, and cleaner: two gains now hold the ceiling where there was one. A slow one takes what is over most of the time and holds steady, and a quick one only what sticks out. The front of a drum hit is kept better, and a held bass no longer roughens: on a 60 Hz tone 6 dB over, what is added to it is 45 dB under it where it was 23. Projects you have already made open with two; set **Gains** to One, on the new Gains tab, and **Ahead** to 3 ms for what it was.
- **Link strikes**, beside Link sides: how far a strike on one side turns the other down with it for as long as it lasts, where Link sides is now how the slow gain holds them. It opens at 50%.
- Ahead opens at 2 ms in a new instance, where it was 3, so it is 1 ms sooner. What you have saved keeps its own; two gains sound best at 2.
- A track that is little else than a loud sub bass needs more push than before to be brought very loud. Gains at One has the old way.
- Fixed: with Ahead under a millisecond, the hardest noise could pass the ceiling between the samples by five thousandths of a decibel. It no longer does.

## 0.4.5 (2026-12-30)

- Fixed: two presets left a switch where it was. **A safety on a bus** now has True peak off, so nothing is taken off the top, and **The least change, and all of its work in the file** now has File as heard off, so the file is made at Pristine.
- A linked setting moved alone no longer now and then takes the others with it, on a busy machine.

## 0.4.4 (2026-12-29)

- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.4.3 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.4.2 (2026-12-28)

- Fair, Fine and Pristine take about a third less of the processor and sound the same. A file made with them is quicker to make.
- At 96 kHz with a small buffer, the three no longer ask for more time than a buffer has on a current machine, so they can be played there without breaking up.
- The cost said under each is measured again: 3, 5 and 14 times Light's.

## 0.4.1 (2026-12-28)

- Fixed: one bad sample from whatever plays before it could leave Kit Ceiling silent or broken until it was started again. It now carries on at once.
- Fixed: a host that asked the CLAP for its editor's size, or closed the editor, while it was still opening could be brought down by it.
- Fixed: with Kit Ceiling in your song and inside Kit Chain as well, taking one of them out could keep the other's editor from opening again.
- Takes less of the room a host has for making plugins, for the same sound, so there is more to spare inside a chain.

## 0.4.0 (2026-12-27)

- Look closer at the picture: the word at its foot goes from 1x to 2x and 4x, and stays as you leave it.
- The release can follow the sound: at once after a lone peak, slowly where the gain is kept down. And you choose how far the two sides may be turned down apart.
- Settings can put away what hangs from the ceiling in the picture, for a simpler one.
- Pictures of the past start with what was heard in the two minutes before you opened the editor.
- The picture goes further back: All shows everything since you opened it, and the wheel goes closer to the moment you point at, or further out. Settings has which of the levels are drawn.
- Match catches up a second and a half after a big drop in level.
- The presets Kit Ceiling comes with are tagged by what they are for, and your own can be sorted into folders on disk. Rename a preset of your own where you tag it, and its tags go with its file when you send it to someone. Copy all the settings from the menu on the preset's name and paste them into another Kit Ceiling, or drop a preset's file on the editor.
- Fixed: with about thirty or more DAP plugins open at once on a busy Windows machine, one could bring the host down.
- Every instance, in Settings and in the header where there is room, has all the DAP plugins that are open, up to 256, in the order of your tracks. Each has a small live picture of what goes in and what comes out, its level and its main settings: bypass one, or choose one to have all it has in front of you. Pin the ones you are working on, show them alone, and keep a set of them under a name.
- A and B, and what you can undo, are saved with your project: open the song next week and B is still there, and so are the steps back. One of A and B can be copied to the other: right-click it, or press the button beside them where there is room.
- Settings can have every DAP plugin render at Best, play at its lightest, or play with the least delay, whatever each one is set to, and each has its own choice back when you stop.
- Teach your hardware once: in Settings, under Controllers, Keep these has every new instance start with the controllers this one follows. A button on your controller can turn a switch over, or go to the next in a list, with each press.
- F11, or Full screen in Settings, gives the editor the whole screen. Escape brings it back.
- Kit Ceiling can have a theme of its own while every other plugin keeps theirs: Theme is for, in Settings. You can make a theme there too, with each colour seen as you pick it, or drop a theme's file on the editor to keep it and wear it.
- Move one end of a link without the others: drag it with Alt held, or choose Move this one alone from its menu. It keeps the distance you leave it at, and still follows the rest.
- The menu of a setting you have moved since its preset offers to put it back to what the preset has. What your host offers in groups opens there under each group's name, and the arrow keys walk the menu.
- The bars of In and Out carry a small mark where the average over a third of a second is, beside the peak. The input counts clipped samples as the output does.
- With help on, every button says what it does. The presets, their stars and tags, links and a Mix by bands said nothing before.
- A panel taller than the sheet opens over the foot of the picture and no longer moves it, and one you widen opens wide the next time. Shut it and the keyboard is back on what opened it. An arrow key held down is one step to undo.
- The VST3 no longer lets an old tail ring on when your host stops and starts it again.

## 0.3.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Kit Ceiling opens with.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- The picture can be 4, 10 or 30 seconds long, chosen at its foot and kept for every plugin that has it. The most that was taken is held, as a line and in words, until you press it. Point at the picture, or use the arrow keys on it, to read any moment: how long back, the level in, the level out and what was taken.
- By true peak, nothing passes the ceiling on a meter built on the figures the broadcast standard prints either. One could read up to 0.3 dB over. On a hot mix it costs less than a hundredth of a decibel of level.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.2.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Kit Ceiling stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Kit Ceiling or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Kit Ceiling's presets.

## 0.1.0 (2026-12-25)

- First release: a level nothing goes past, between the samples either. It can be held by a gain that looks ahead, with a release you can set, or by the least change that holds it, at three depths, and a file can be made another way than you play. It shows the peaks as they come and go on, what was taken, and the highest true peak. Free.
