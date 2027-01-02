# Kit Room: what changed

## 0.30.0 (2027-01-02)

- **At 100% Mix, a room with a Shape is all room.** Its nearest walls used to give the sound straight back, almost at once and the same in both speakers, so it seemed as if some of the dry sound was still there. Now the first echoes come a little later, each side has its own, and nothing of the sound itself is left. Rooms with Shape at None were always clean, and sound as they did.
- Presets and projects with a Shape sound a little different for it: less forward, and wider at the start.
- **A room matched to a recording by settings alone is nearer to it,** in most. A few begin up to a hundredth of a second later than they did. It takes about a second longer.
- Typing a preset's name, or looking for one, no longer loses its place after the first letter.

## 0.29.0 (2027-01-01)

- **A Mix by band can have no latency.** Linear phase, in the Mix sheet, is lit as it always was; turn it off and the bands add none, and the phase of the whole sound turns round each border instead.
- Your songs sound as they did.

## 0.28.1 (2027-01-01)

- Fixed: with either equaliser lifting the bass, a hit on the very first sample of a song or a render came out with a thump under it, many times too loud for a moment. It is turned as any later hit is.

## 0.28.0 (2027-01-01)

- **A room matched By settings alone comes much nearer its recording.** More than half of them used to begin late, mostly by 20 to 60 ms, and now nearly all begin when the recording does, with quiet walls where there were none. Size and Distance are no longer thrown off by a boomy recording. Matched with its own first echoes, a room is about as near as it was.
- Fewer ordinary rooms are taken for a plate when they are matched.
- A room you matched before stays as you left it. Match it again to have the nearer one.

## 0.27.0 (2027-01-01)

- **Eighties now sounds like a real studio box of the time.** It was made from what is written about them; it has now been measured beside recordings of one. Its first echoes stand apart for a tenth of a second or more, where they ran together at once, so there is more room round a voice or a snare. It has all its top, where it stopped at 15 kHz. And it holds still with Wander up to about half way, as the real one's halls and plates did. **A room in a song that uses Eighties will sound different:** for the slow chorus it had, turn **Wander** up to about 80%.
- A preset set the way that box's large hall was, **Eighties, a hall that holds**, thirty-five in all.

## 0.26.0 (2027-01-01)

- **Swell: a room that comes up, holds, and only then dies away.** A new setting, up to 500 ms, in the tab that was Ducking and is now **Dynamics**. A large hall does this and a small room does not, so a little of it makes a place sound bigger with no longer a tail. With a short decay the room stays for as long as you set and then stops. It is as loud in all as it was. At 0, where it opens, every room is the one you had.
- Two presets for it, **A hall that opens out** and **Stays, then stops**, thirty-four in all.
- **Dots set close together do what they say.** With many dots crowded on the decay line, one that stood out of its neighbours could ring for up to twice as long as you set it, or a **Shelf** among them could pull the others off. Each now gets its own time in nearly all such rooms. Where a shelf has no room for its steps it is rounded.
- **The deep bass no longer rings on past the decay you drew.** When the line sloped steeply toward its lowest dot, the pitches under that dot could go on ringing for two or three times your longest time. They now die away with the rest.
- A room with its dots well apart and no Swell sounds as it did.

## 0.25.0 (2027-01-01)

- **One short pitch no longer shortens the whole room.** With one dot of the decay pulled far under the others, every other pitch used to ring shorter than its own dot said: a six second room with its middle at a quarter of a second rang for about four. The rest of the room now keeps its length, and the low dot's pitch fades as quickly as it can beside it, which may be a little slower than asked.

## 0.24.0 (2027-01-01)

- **Thickness goes both ways.** Turned down from 0, the room gets airier: it has fewer echoes, and for the first tenth or two of a second you can hear them apart before they run together. It stays as loud, rings as long and is no less even. 0 is the room you had, in the middle of the knob now, and a saved song keeps the thickness it was saved with.
- Two more presets for it, **Air round a voice** and **Loose echoes for a snare**, thirty-two in all.
- It asks a little less of your computer with small buffers, and while a dot of the decay line is moved. It sounds the same for it.

## 0.23.0 (2027-01-01)

- **Long tails are smoother.** A room that rings for several seconds used to settle on some notes more than others. It now stays much more even as it fades, at every size, and small rooms with a long decay gain the most. It costs no more to run.
- **A recording dropped on the room is matched more closely.** The size is found again once the walls are chosen, so the first moments come out nearer to the place you recorded. Drop it on again to hear it.
- Plate and the two old boxes keep the character they had.

## 0.22.0 (2027-01-01)

- **Small rooms with a long tail are smoother.** Turn Size down and the decay up and the room used to ring at a few notes of its own, like a tiled box, so some notes of a tune stood out. Those are now much closer to the evenness of a real hall. Larger rooms change only a little, and it costs no more to run.
- Plate and the two old boxes keep the character they had.

## 0.21.0 (2026-12-31)

- **Thickness**, under Room, makes the room fuller. The quiet ends of what you play feed it nearly as much as the starts, and the sound is bent a little on its way in, as much for a quiet take as for a loud one. Something at mix level keeps its loudness, and the dry sound is never touched. It starts at 0, where the room is the one you had.
- **Oversampling** and **Filters**, in Settings, are for the bend in Thickness. Leave Oversampling at Auto.
- Thirteen more presets, thirty in all: thick rooms and plates for voices and drums, a room for a bass that stays put, tiled and wooden rooms, and a cloud to play under.
- Kit Room is now 39 samples late, under a millisecond, and your host is told and lines it up. To play through it live, choose **Least delay** under Filters and it is 5. In a render at Best it is 65.
- It takes about a tenth less of your processor with ten decay points in small buffers, and sounds the same for it.

## 0.20.0 (2026-12-31)

- The picture shows the sound really in the room. Under the line each pitch stands as tall as the seconds it has left to ring, and sinks as it dies, so you can see which notes build up and what is still ringing when the next one comes. It was a glow as bright as the room was loud, the same at every pitch.

## 0.19.0 (2026-12-31)

- The equalisers before and after the room each have an **Auto gain**, beside their names while one is open. It takes back what the bands add, so cutting the lows from what goes in no longer makes the room quieter, and you hear the change as tone. It says how many dB that is, starts off, and never touches the dry sound.

## 0.18.0 (2026-12-31)

- In the equalisers before and after the room, a band that follows the level is clean. Hold a low note or a chord down and nothing is added to it, where the gain used to wobble a little with the wave. It turns on average about as much at the same threshold, give or take half a dB.
- A band there set near the top keeps its shape as it follows the level, up to 20 kHz.

## 0.17.1 (2026-12-30)

- Fixed: switching on a low cut with a **Slope** between the sixes, or changing its slope, could let a low note into or out of the room far too loud for a moment, worst at 7 dB an octave, up to 25 dB. If you use slopes such as 7, 8 or 19, take this version.
- The arrow keys keep moving an equaliser's **Slope** for as long as you press them, where they moved it once and let go.
- **Ring** is shown only for a cut steeper than 6 dB an octave, since there is nothing to ring at 6.

## 0.17.0 (2026-12-30)

- The equalisers before and after the room have any **Slope** from 6 to 96 dB an octave for a cut and from 6 to 12 for a shelf, not only every sixth. Drag the number to go by sixes as before, hold Shift to go by ones, or type it. Songs and presets from before have the slopes they had.
- A low cut put above about 1.4 kHz is a little nearer what an analog one does, most of all one with a high **Ring** near the top. Low cuts under that sound as they did.

## 0.16.0 (2026-12-30)

- Dots on the decay line can stand as close as a quarter tone. They stopped a third of an octave apart, so two boomy notes near each other had to share one dip. Each can have a **Notch** of its own now, and the rest of the bass rings on.
- A project or a preset from before this sounds as it did: its dots keep their third of an octave. To let them closer, right-click the glass and tick **Dots may stand close**. Nothing moves until you drag it, and one undo takes it back. Your host has it as **Close points**.
- The line on the glass is the room's own now. It was worked out from the dots, and between dots close together, or beside a **Shelf**, it could be drawn far from what you heard, at worst several times too long. Where the room cannot quite meet a time you ask for, the dot now stands off the line by as much. The sound has not changed.

## 0.15.3 (2026-12-29)

- Fixed: a room with a dot set to **Shelf** could, rarely, grow louder and louder instead of dying away, up to a dangerous level. It took a short shelf close beside longer dots, most often in a small room. If you have used a shelf since 0.13.0, take this version.
- A few rooms with shelves rang on at some pitch for far longer than any dot asked. Those die away sooner now, so such a room can sound shorter than it did. Rooms with no shelf sound as they did.

## 0.15.2 (2026-12-29)

- Your host can list the settings in groups, for automation and its own controls: each point of the decay has one of its own, and so has each band of the two equalisers. The VST3 gave one long list until now.

## 0.15.1 (2026-12-29)

- Fixed: at 88.2 kHz and over, a part exported fast had its reverb up to eight tenths of a millisecond sooner than the same part played or exported in real time. They now begin together, to within a few hundredths of a millisecond. At 44.1 and 48 kHz nothing has changed.

## 0.15.0 (2026-12-29)

- **Plate** sounds more like a sheet of steel. It comes up quickly and runs level, where it began with a lump and then a dip. A project that uses it will sound different, softer at the front.
- A recording of a plate, matched by settings alone, is set to **Plate**. It was always set to Clean. A room you have matched already stays as it is: match it again to have it.
- See how loud what a band hears is, as a mark on the line under **Threshold**, for a band that follows the level.
- Let a band find its own threshold: press the button beside **Threshold** while the song plays. Six seconds later it is where the loud moments move the band all the way and the usual level leaves it be. One undo takes it back.
- See the middle and the sides of the sound apart, or the left and the right: Settings, Look, **Parts of the sound**.
- **Another track**, at the top of an equaliser's picture, draws the sound of any other Daily Audio Plugin in your project as a line over this one. Columns are lit where the two are about as loud as each other, which is where one can hide the other. Nothing needs routing, and your project keeps which.
- **Lowest notes**, in Settings under Look: at Fine, bass notes close together show as two where they were one lump. They take about a second longer to show.
- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.14.1 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.14.0 (2026-12-28)

- Set how wide the room is, on a new **Sides** tab. **Width** goes from all of it in the middle to as wide as it always was. **Lows** and **Lows under** put the bass of the room in the middle and leave the rest wide, so it holds together on one speaker.
- A room matched to a recording is as wide as the recording was, and as narrow in its lows. Many recorded rooms are nearly mono down there, and ours came out wide. A room you have matched already stays as it is: match it again to have its width.

## 0.13.1 (2026-12-28)

- Fixed: one bad sample from whatever plays before it could leave Kit Room silent or broken until it was started again. It now carries on at once.
- Fixed: a host that asked the CLAP for its editor's size, or closed the editor, while it was still opening could be brought down by it.
- Takes less of the room a host has for making plugins, for the same sound, so there is more to spare inside a chain.

## 0.13.0 (2026-12-28)

- Give a dot a shape: right-click it, or open the Shape tab. A **Notch** takes out one ringing pitch and leaves the room round it alone, however deep you pull it. A **Shelf** rings for one time across a whole stretch. **Bell** is how every dot was, and still is.
- Moving, adding or taking away a narrow dot while the room rings can no longer make a loud bang.
- A room matched to a recording rings nearer to it. Plates came out about twice as long as they were, and big halls too long in the bass. A room you have matched already stays as it is: match it again to have the better times.

## 0.12.0 (2026-12-27)

- Add dots to the line, up to ten: double-click where you want one. It goes on the line as it stands, so nothing changes until you drag it.
- Take one away with a right-click, down to a single dot for a room that rings the same at every pitch.
- A double-click now puts a dot back only when it is on the dot. It used to take the nearest, however far.
- Work the picture by key: Tab to it, arrows to move the ringed dot, Ctrl and an arrow for the next one, Enter to add, Delete to take away.
- The sheet lists the dots in order of pitch, in two rows when there are more than five.
- A room asked to ring long at one pitch and very short at the next now does. It could be cut far shorter everywhere than you asked. A song with times that far apart will ring longer than it did; any other sounds the same.
- Moving a time while the room rings can no longer crackle at small buffer sizes. The new time is there up to a hundredth of a second later, or a little more with ten dots.
- The first moment of playing takes less of the processor.

## 0.11.0 (2026-12-27)

- A room you match now begins with the recording's own first echoes, up to a fifth of a second of them, and then rings on as this room, set to follow. It sounds far more like the place that was recorded, and you can still move everything after those first moments.
- See those echoes under Place, a line for each thousandth of a second, and drag them up or down for how loud they are.
- Prefer it as it was? Press the room's name at the foot and choose By settings alone. Nothing of the recording is in it then.
- Your project now keeps that first fifth of a second, so it opens the same anywhere without the file. A preset you save takes it along too. Nothing else of the recording is kept.
- The last four rooms you matched are kept, so undo, and A and B, have the echoes they had.
- Matching takes a second or two longer than it did.
- A song made before this sounds as it did.

## 0.10.0 (2026-12-27)

- Set the room from a recorded one: drop an impulse response on the window, or press Match a room. Kit Room listens to it for a second or two, then sets how long each pitch rings, the size, the distance, the predelay, the walls and the tone to come as near as it can. It is one step to undo, and every setting is yours to move afterwards.
- What was heard of the recording is drawn on the glass as a dotted line behind your own, with how far off yours is.
- WAV, AIFF, FLAC, MP3, Ogg and M4A files are read. A sweep that has not been made into an impulse response is turned down, and the glass says so.
- Times are set to a hundredth of a second, where they were set to a tenth, so a small room can be drawn as it is. A song you saved opens with the times it had.

## 0.9.0 (2026-12-27)

- The five times can stand at any pitch: drag a dot across as well as up and down, or type its pitch under Pitch. They keep a third of an octave apart.
- Each of the five can reach as far as you like, from a narrow dip or ring at one pitch to a broad one: turn the wheel over its dot, or set it under Width. On Auto it runs straight to the ones beside it, as before.
- Style, under Room: Clean, as before; Plate, a sheet of steel that is dense at once; Seventies, an early digital box, dark and grainy; and Eighties, a later one that is wide and turns slowly. Each rings for the times you set.
- Your room can have walls: pick a Shape under Place (Box, Long, Fan, Round or Passage) and its first reflections come as they would in a room of that shape and size, as loud as you like. The glass shows the room from above while Place is open, and the sound and the walls can be dragged.
- Distance, under Place: near, the sound's first echoes are clear and the room after them low; at 100% it is the room alone, as before.
- Duck, under Ducking, turns the room down while the sound is there and lets it back up in the gaps. Gate shuts it a set time after the sound stops. Both follow the sound itself, so a quiet take is treated as a loud one is.
- The room rings nearer to its line between the dots, within about a twentieth, which an ear can hardly tell. A song you saved will ring a very little differently between them.
- The settings stand under six tabs, with Mix and Output always beside them, and the picture's line is what the room really does.
- Fixed: once Size had been moved, the room cost up to three times what it should to run, until the plugin was started again.
- Eleven more presets, plates, old boxes and rooms with walls among them.

## 0.8.0 (2026-12-27)

- Match catches up a second and a half after a big drop in level.
- The presets Kit Room comes with are tagged by what they are for, and your own can be sorted into folders on disk. Rename a preset of your own where you tag it, and its tags go with its file when you send it to someone. Copy all the settings from the menu on the preset's name and paste them into another Kit Room, or drop a preset's file on the editor.
- Fixed: with about thirty or more DAP plugins open at once on a busy Windows machine, one could bring the host down.
- Every instance, in Settings and in the header where there is room, has all the DAP plugins that are open, up to 256, in the order of your tracks. Each has a small live picture of what goes in and what comes out, its level and its main settings: bypass one, or choose one to have all it has in front of you. Pin the ones you are working on, show them alone, and keep a set of them under a name.
- A and B, and what you can undo, are saved with your project: open the song next week and B is still there, and so are the steps back. One of A and B can be copied to the other: right-click it, or press the button beside them where there is room.
- Settings can have every DAP plugin render at Best, play at its lightest, or play with the least delay, whatever each one is set to, and each has its own choice back when you stop.
- Teach your hardware once: in Settings, under Controllers, Keep these has every new instance start with the controllers this one follows. A button on your controller can turn a switch over, or go to the next in a list, with each press.
- F11, or Full screen in Settings, gives the editor the whole screen. Escape brings it back.
- Kit Room can have a theme of its own while every other plugin keeps theirs: Theme is for, in Settings. You can make a theme there too, with each colour seen as you pick it, or drop a theme's file on the editor to keep it and wear it.
- Move one end of a link without the others: drag it with Alt held, or choose Move this one alone from its menu. It keeps the distance you leave it at, and still follows the rest.
- The menu of a setting you have moved since its preset offers to put it back to what the preset has. What your host offers in groups opens there under each group's name, and the arrow keys walk the menu.
- The bars of In and Out carry a small mark where the average over a third of a second is, beside the peak. The input counts clipped samples as the output does.
- With help on, every button says what it does. The presets, their stars and tags, links and a Mix by bands said nothing before.
- A panel taller than the sheet opens over the foot of the picture and no longer moves it, and one you widen opens wide the next time. Shut it and the keyboard is back on what opened it. An arrow key held down is one step to undo.
- The VST3 no longer lets an old tail ring on when your host stops and starts it again.

## 0.7.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Kit Room opens with.
- In the Mix's sheet you can hear one band alone, or only what Kit Room changes, in a band or in the whole sound. A render is never touched by it.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- The equaliser's picture shows what its bands do to your sound: a dash across each column is how loud that pitch was going in, over the column where the bands took some away and under its top where they added. Low notes are drawn far more finely, so 40 and 50 Hz are two notes and not one lump. **Before the equaliser**, in Settings under Look, puts the dashes away.
- Each of the two equalisers now draws its own sound, where both drew what left the plugin.
- A Predelay, from 0 to 250 ms: how long after the sound the room begins, which keeps a voice or a hit clear of its own room. It moves with no click and no slide in pitch, and the sound itself is never late. On the glass the room stands off the ground by as much, and you can drag the gap. It opens at 0, so your projects sound as they did.
- Two presets begin a little later than they did: Long and dark after 25 ms and A stone church after 45. A project that already uses one is not changed.
- The large numbers on the sheet are a little smaller, so that ten fit in the row.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.6.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Kit Room stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Kit Room or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Kit Room's presets.

## 0.5.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.

## 0.4.3 (2026-12-24)

- You can now hear what a render at Best will be before making it. When playing, in Settings, starts at Light, which is Kit Room as it has always played. Set it to As rendered and the room runs at your session's own rate over 64 kHz: it starts a little sooner and keeps what is over 24 kHz, for about half as much processor again at 96 kHz. At 44.1 and 48 kHz the two are the same.
- With When playing at As rendered, a render is what you heard, whichever way When rendering is set.

## 0.4.2 (2026-12-09)

- A When rendering setting, in Settings, starting at Best. Best is what a render already got; As playing renders exactly what you hear while playing, for when a render must be what was heard.

## 0.4.1 (2026-12-09)

- A render to a file at 88.2 kHz and up runs the room at your session's own rate, where playing runs it at half or a quarter: it falls in the same time, starts a little sooner and keeps what is over 24 kHz. Playing is as it was.

## 0.4.0 (2026-12-07)

- Listening to a band: a click on the headphones stays, and a hold lasts as long as it is held. While it lasts the foot offers what is heard: the sound round the band, or only what the band adds or takes away.
- A band's Level view: Over and Under are among the numbers, as Moves when, and the foot has room for what it says.

## 0.3.2 (2026-12-07)

- The equalisers' picture can be given the whole window, with the mark at its corner; the band's numbers stay, small, under its row.
- The pill that names the chosen band stands by its dot.

## 0.3.1 (2026-12-06)

- The words at the foot of the sheet no longer show the top of a third line under the second when a long one is drawn small, as it is beside a busy row of buttons.

## 0.3.0 (2026-12-05)

- Each band of the equalisers before and after the room has a power button, which switches it off and keeps it, and headphones, which play the sound round that band alone, after every band has changed it. Listening is never saved or rendered.

## 0.2.1 (2026-12-05)

- Nothing you will notice: the way its two equalisers open and are put away is now the kit's own, so Stillroom's are the same.

## 0.2.0 (2026-12-05)

- An equaliser before the room and one after it, eight bands each: what goes into the room and what comes out of it, shaped apart. The sound itself, in the Mix, is left as it came. Open either from the glass; it takes the picture and the sheet until you press Done. A band can be a bell, a shelf, a cut, a notch, a band pass or a tilt, work on both sides or the left, right, middle or sides alone, and follow the level. Drag its dot, double-click the glass to add one.
- The editor is a little larger, for the row the equalisers open from.

## 0.1.0 (2026-12-04)

- First release: the kit's reverb on its own, free. The room's size, how long it rings at each of five pitches, how far its lines wander, a freeze, Mix (plain or by band), Match and an output level.
