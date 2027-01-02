# Brimful: what changed

## 0.9.0 (2027-01-02)

- **Learn**, the first tab, sets it for your song. Choose how open or how slammed the master should be, press Learn, play the loudest part and press Set it. It plays what it heard through itself each way it might be set, all at the same loudness, takes the one that does the least damage, and says what it did and why. It sets how hard the sound is pushed and how the bands and the ceiling work, once; from then on Brimful goes on riding the music moment by moment as it always has. Undo puts it all back in one step.
- Learn never does more damage than the plugin does as it opens, and where a mark would cost too much it stops short and says by how much.
- **From a record** takes the mark from a track you like: play it through, and Aim is set to how open it is.
- Reading a moment of the picture now says how far over full scale a band was, where it had stopped at 0 dB.
- Your songs sound as they did.

## 0.8.0 (2027-01-02)

- It sounds different, and cleaner at Light: with two gains, a hit no longer pulls the bass and everything else down with it for longer than it lasts. A bass line under drums holds steadier, a dense mix moves less, and the same loudness takes as much push or less: 2.5 dB less on a track that is mostly sub.
- What it costs: a single held bass note pushed hard is a little less clean than it was, though you are unlikely to hear it.
- **Link strikes** does more than it did for a hit on one side with no bass in it. Turn it up if the picture moves more than you like.
- Projects you have already made will sound this way too. **Gains** at One is as it was.
- Typing a preset's name, or looking for one, no longer loses its place after the first letter.

## 0.7.0 (2027-01-01)

- **A Mix by band can have no latency.** Linear phase, in the Mix sheet, is lit as it always was; turn it off and the bands add none, and the phase of the whole sound turns round each border instead.
- Your songs sound as they did.

## 0.6.0 (2026-12-31)

- It sounds different at Light, and cleaner: two gains now hold the ceiling where there was one. A slow one takes what is over most of the time and holds steady, and a quick one only what sticks out. The front of a drum hit is kept better, and a held bass no longer roughens. Projects you have already made open with two; set **Gains** to One, on the new Gains tab, and **Ahead** to 3 ms for what it was.
- The new Gains tab has how far the two sides are turned down together, for what lasts (**Link sides**) and for a strike (**Link strikes**), and **Auto release**, which lets the gain come back slowly where the sound keeps it down.
- Ahead opens at 2 ms in a new instance, where it was 3, so it is 1 ms sooner. What you have saved keeps its own; two gains sound best at 2.
- Fixed: with Ahead under a millisecond, the hardest noise could pass the ceiling between the samples by five thousandths of a decibel. It no longer does.

## 0.5.4 (2026-12-29)

- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.5.3 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.5.2 (2026-12-28)

- Fair, Fine and Pristine take about a third less of the processor and sound the same. A file made with them is quicker to make.
- At 96 kHz with a small buffer, the three no longer ask for more time than a buffer has on a current machine, so they can be played there without breaking up.
- The cost said under each is measured again: 2, 4 and 9 times Light's.

## 0.5.1 (2026-12-28)

- Fixed: one bad sample from whatever plays before it could leave Brimful silent or broken until it was started again. It now carries on at once.
- Fixed: a host that asked the CLAP for its editor's size, or closed the editor, while it was still opening could be brought down by it.
- Fixed: with Brimful in your song and inside Kit Chain as well, taking one of them out could keep the other's editor from opening again.
- Takes less of the room a host has for making plugins, for the same sound, so there is more to spare inside a chain.

## 0.5.0 (2026-12-27)

- Look closer at the picture: the word at its foot goes from 1x to 2x and 4x, and stays as you leave it.
- Settings can put the loudness under the picture away, and the bands have its room.
- A Timing tab: give the low, middle and top bands a longer or shorter Rise and Fall than the two that are set, and choose with Together how far the bands go down with the one ridden hardest. As it opens nothing has changed. With it comes a preset, The bands as one.
- Settings can put away what hangs from the ceiling in the picture, for a simpler one.
- Pictures of the past start with what was heard in the two minutes before you opened the editor.
- The picture goes further back: All shows everything since you opened it, and the wheel goes closer to the moment you point at, or further out. Settings has which of the levels are drawn.
- A setting chosen from a list, standing among numbers, has its line and its words on a level with theirs, and keeps to one line, a little smaller where its words are long.
- Match catches up a second and a half after a big drop in level.
- The presets Brimful comes with are tagged by what they are for, and your own can be sorted into folders on disk. Rename a preset of your own where you tag it, and its tags go with its file when you send it to someone. Copy all the settings from the menu on the preset's name and paste them into another Brimful, or drop a preset's file on the editor.
- Fixed: with about thirty or more DAP plugins open at once on a busy Windows machine, one could bring the host down.
- Every instance, in Settings and in the header where there is room, has all the DAP plugins that are open, up to 256, in the order of your tracks. Each has a small live picture of what goes in and what comes out, its level and its main settings: bypass one, or choose one to have all it has in front of you. Pin the ones you are working on, show them alone, and keep a set of them under a name.
- A and B, and what you can undo, are saved with your project: open the song next week and B is still there, and so are the steps back. One of A and B can be copied to the other: right-click it, or press the button beside them where there is room.
- Settings can have every DAP plugin render at Best, play at its lightest, or play with the least delay, whatever each one is set to, and each has its own choice back when you stop.
- Teach your hardware once: in Settings, under Controllers, Keep these has every new instance start with the controllers this one follows. A button on your controller can turn a switch over, or go to the next in a list, with each press.
- F11, or Full screen in Settings, gives the editor the whole screen. Escape brings it back.
- Brimful can have a theme of its own while every other plugin keeps theirs: Theme is for, in Settings. You can make a theme there too, with each colour seen as you pick it, or drop a theme's file on the editor to keep it and wear it.
- Move one end of a link without the others: drag it with Alt held, or choose Move this one alone from its menu. It keeps the distance you leave it at, and still follows the rest.
- The menu of a setting you have moved since its preset offers to put it back to what the preset has. What your host offers in groups opens there under each group's name, and the arrow keys walk the menu.
- The bars of In and Out carry a small mark where the average over a third of a second is, beside the peak. The input counts clipped samples as the output does.
- With help on, every button says what it does. The presets, their stars and tags, links and a Mix by bands said nothing before.
- A panel taller than the sheet opens over the foot of the picture and no longer moves it, and one you widen opens wide the next time. Shut it and the keyboard is back on what opened it. An arrow key held down is one step to undo.
- The VST3 no longer lets an old tail ring on when your host stops and starts it again.

## 0.4.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Brimful opens with.
- In the Mix's sheet you can hear one band alone, or only what Brimful changes, in a band or in the whole sound. A render is never touched by it.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- The loudness words end with PLR, how far the true peak stands over the integrated loudness, where there is room.
- The picture can be 4, 10 or 30 seconds long, chosen at its foot and kept for every plugin that has it. The most that was taken is held, as a line and in words, until you press it. Point at the picture, or use the arrow keys on it, to read any moment: how long back, the level in, the level out and what was taken.
- What the ceiling takes is shown at its most: a brief moment could be missed before.
- By true peak, nothing passes the ceiling on a meter built on the figures the broadcast standard prints either. One could read up to 0.3 dB over. On a hot mix it costs less than a hundredth of a decibel of level.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.3.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Brimful stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Brimful or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Brimful's presets.

## 0.2.1 (2026-12-25)

- What Brimful is made of can now be had on its own, free: Kit Limiter is its three ridden bands, Kit Ceiling its ceiling, and Kit Dither its dither. Brimful is built from the same parts as they are, and sounds exactly as it did.

## 0.2.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.

## 0.1.8 (2026-12-13)

- How the ceiling is held is now on the Ceiling tab, where you can see it: a line of four notches for Playing and another for Rendering. Light is the ceiling as a gain, as Brimful has always played. Fair, Fine and Pristine hold it by the least change that will hold it, at a tenth, a third and all of its work, each costing more of the processor than the one before. Pristine is what an export at Best was.
- The link between the two lines, on when a new Brimful opens, makes the file exactly what you hear, at whichever notch you play. Turn it off, or choose a notch on Rendering, and the file is made its own way: its line then says in yellow that the file will not be what you are hearing, and so does the ceiling's line on the picture, whatever tab is open.
- A new Brimful now starts with the file as heard, at Light, where it used to start with the export at Best. A project saved before opens as it was saved: Light to play and Pristine to a file, or Pristine for both where When playing was As rendered.
- Fair and Fine are new: most of what Pristine keeps for a fifth and a third of what it costs to play, about 3 and 5 times Light's cost where Pristine is about 13 times.
- Spare tones, under a line set past Light, puts less of the change under a voice or a held note, where it is heard soonest, and more under noise as loud, where it is not. It starts at 18 dB, so a file at Pristine sounds a little different from one made by 0.1.7; at 0 it is the same.
- Fair, Fine and Pristine can be changed between while playing with no break. Going to or from Light changes the latency by about 32 ms, so your host may restart the plugin to take it.
- When rendering and When playing have left Settings: the Ceiling tab is where they are now.

## 0.1.7 (2026-12-11)

- You can now hear what an export at Best will be before making it. When playing, in Settings, starts at Light, which is Brimful as it has always played. Set it to As rendered and playing holds the ceiling the export's way. That is about 35 ms later than Light, and heavy: on a loud mix it can take half a processor core or more at 44.1 or 48 kHz, and more than a slow machine has at 96 kHz. It is for listening back to a master, not for tracking.
- With When playing at As rendered, an export is what you heard, whichever way When rendering is set.
- An export at Best is made in about two thirds of the time it took in 0.1.6. Its sound is the same to well under what can be heard.

## 0.1.6 (2026-12-11)

- An export with When rendering at Best holds the ceiling a better way than playing can afford. Where playing turns the whole sound down for a moment when a drum goes over, the export changes only what has to change, where the sound itself hides it: what rides on the drum stays where it was, the sides keep their clarity, and a hot stretch holds together better. The export will not sound exactly as what you heard while playing; As playing still renders just that.
- An export at Best is 21 ms later than before at 44.1 and 48 kHz, which your host is told and takes up. It is also slower to make: a minute of a loud mix takes most of a minute.

## 0.1.5 (2026-12-10)

- The manual says where the bands are cut in its own words, and names no other product.

## 0.1.4 (2026-12-10)

- It opens, and Init leaves it, doing nothing to a sound under full scale: no band is pushed and the ceiling is at 0 dB, where it used to open pushed for a loud mix with the ceiling at -1 dB. Songs you have saved keep their settings. The old opening is the first preset.
- The first preset is now called A loud mix, ridden, and each preset sets its own pushes and ceiling.
- A Mix on the Ride tab, plain or by band: how much of the ridden bands is heard against the sound as it was driven in. It comes before the ceiling and the dither, so the ceiling holds at any mix.

## 0.1.3 (2026-12-09)

- How loud the master is, under the ceiling: a lane with the loudness now and over three seconds across the same four seconds as the bands, your target dashed across it, and in words the integrated loudness against the target, its range and the true peak. It counts from when you press play, keeps what it read when you stop, and starts again at Restart.
- A Finish tab: Target, Dither, Shape and Restart. Dither rounds what goes out to 24, 22, 20, 18 or 16 bits, last of all, with its hiss Flat or shaped away from where the ear hears best for the session's rate; the ceiling still holds with the dither in, and silence stays silent.
- The window opens a little larger, so the bands keep their room beside the new lane.
## 0.1.2 (2026-12-09)

- A When rendering setting, in Settings, starting at Best. Best is what a render already got; As playing renders exactly what you hear while playing, for when a render must be what was heard.

## 0.1.1 (2026-12-09)

- A render to a file at 88.2 kHz and up holds the ceiling with true peak as it does at 48 kHz, taking off only what lies over 92% of the way to the top, where playing there takes off everything over 22 kHz to save the processor. A tone at 30 kHz under the ceiling now comes through a render untouched; the ceiling holds the same.

## 0.1.0 (2026-12-09)

- First release: a limiter that rides three bands into a ceiling that holds by true peak, shows how far the riding moves the balance of the mix, and gives as much of it back as you want with Hold.
