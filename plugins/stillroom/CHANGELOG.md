# Stillroom: what changed

## 0.16.0 (2027-01-01)

- **A Mix by band can have no latency.** Linear phase, in the Mix sheet, is lit as it always was; turn it off and the bands add none, and the phase of the whole sound turns round each border instead.
- Your songs sound as they did.

## 0.15.1 (2027-01-01)

- Fixed: with either equaliser lifting the bass, a hit on the very first sample of a song or a render came out with a thump under it, many times too loud for a moment. It is turned as any later hit is.

## 0.15.0 (2027-01-01)

- **A short, dark room keeps its length lower down.** With Dark nearly all the way up and a decay under about half a second, the lows and the middle could ring shorter than the decay said, for the sake of the top. They now keep their time, and the top fades as quickly as it can beside them. Longer and brighter rooms are as they were.

## 0.14.0 (2027-01-01)

- **Long tails are smoother.** A room that rings for several seconds used to settle on some notes more than others. It now stays much more even as it fades, at every size, and small rooms with a long decay gain the most. It costs no more to run.

## 0.13.0 (2027-01-01)

- **Small rooms with a long tail are smoother.** With Size down and a long decay the room used to ring at a few notes of its own, like a tiled box, so some notes of a tune stood out. Those are now much closer to the evenness of a real hall. Larger rooms change only a little, and it costs no more to run.

## 0.12.0 (2026-12-31)

- The equalisers before and after the room each have an **Auto gain**, beside their names while one is open. It takes back what the bands add, so cutting the lows from what goes in no longer makes the room quieter, and you hear the change as tone. It says how many dB that is, starts off, and never touches the dry sound.

## 0.11.0 (2026-12-31)

- In the equalisers before and after the room, a band that follows the level is clean. Hold a low note or a chord down and nothing is added to it, where the gain used to wobble a little with the wave. It turns on average about as much at the same threshold, give or take half a dB.
- A band there set near the top keeps its shape as it follows the level, up to 20 kHz.

## 0.10.1 (2026-12-30)

- Fixed: switching on a low cut with a **Slope** between the sixes, or changing its slope, could let a low note into or out of the room far too loud for a moment, worst at 7 dB an octave, up to 25 dB. If you use slopes such as 7, 8 or 19, take this version.
- The arrow keys keep moving an equaliser's **Slope** for as long as you press them, where they moved it once and let go.
- **Ring** is shown only for a cut steeper than 6 dB an octave, since there is nothing to ring at 6.

## 0.10.0 (2026-12-30)

- The equalisers before and after the room have any **Slope** from 6 to 96 dB an octave for a cut and from 6 to 12 for a shelf, not only every sixth. Drag the number to go by sixes as before, hold Shift to go by ones, or type it. Songs and presets from before have the slopes they had.
- A low cut put above about 1.4 kHz is a little nearer what an analog one does, most of all one with a high **Ring** near the top. Low cuts under that sound as they did.

## 0.9.2 (2026-12-29)

- Fixed: with **Always wait for it** picked for a sidechain another DAP plugin sends, some hosts stopped your song every two seconds to make it a little later each time, and the sidechain stayed late all the same. It is now on time, and your song is stopped at most once or twice, as it settles.
- The track a sidechain is sent from is now held back as long as the plugin that waits for it, and your host is told. That is what puts the two on time in a host that starts a late track sooner. Both plugins have to be from this day on.

## 0.9.1 (2026-12-29)

- Fixed: at 88.2 kHz and over, a part exported fast had its reverb up to eight tenths of a millisecond sooner than the same part played or exported in real time. They now begin together, to within a few hundredths of a millisecond. At 44.1 and 48 kHz nothing has changed.

## 0.9.0 (2026-12-29)

- See how loud what a band hears is, as a mark on the line under **Threshold**, for a band that follows the level.
- Let a band find its own threshold: press the button beside **Threshold** while the song plays. Six seconds later it is where the loud moments move the band all the way and the usual level leaves it be. One undo takes it back.
- See the middle and the sides of the sound apart, or the left and the right: Settings, Look, **Parts of the sound**.
- **Another track**, at the top of an equaliser's picture, draws the sound of any other Daily Audio Plugin in your project as a line over this one. Columns are lit where the two are about as loud as each other, which is where one can hide the other. Nothing needs routing, and your project keeps which.
- **Lowest notes**, in Settings under Look: at Fine, bass notes close together show as two where they were one lump. They take about a second longer to show.
- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.8.3 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.8.2 (2026-12-28)

- As the room grows longer or shorter it is worked out a little at a time and not all at once, so a small buffer has less to fear from it. It comes to the same room, a few thousandths of a second later.
- Fixed: one bad sample from whatever plays before it could leave Stillroom silent or broken until it was started again. It now carries on at once.
- Fixed: a host that asked the CLAP for its editor's size, or closed the editor, while it was still opening could be brought down by it.
- Takes less of the room a host has for making plugins, for the same sound, so there is more to spare inside a chain.

## 0.8.1 (2026-12-27)

- The room rings nearer to the times you set at the pitches between them, within about a twentieth, which an ear can hardly tell.
- Fixed: once Size had been moved, the room cost up to three times what it should to run, until the plugin was started again.

## 0.8.0 (2026-12-27)

- It can listen for chords as well as single notes: choose Chords at the foot, and a chord counts as held until the next one.
- A note played again on the same pitch can count as a new one, from the same pill: say how much louder it must come.
- The sidechain can be a pulse at the tempo or the notes played to Stillroom, with no track behind it: pick either from the list under Sent. Both can be filtered and heard like any other.
- The Sidechain can listen to the left or the right alone, beside all of it, its middle or its sides. One of its Bands can be heard alone, with the headphones beside it, and a cut among them can be a Wall: all that is three semitones past it is gone.
- A sidechain sent to Stillroom can be waited for, in a render or always, so the two are on time whichever your host runs first. Your host is told. It works between programs at different sample rates too.
- How loud the sidechain is taken can be set, by 24 dB either way, wherever it comes from.
- Match catches up a second and a half after a big drop in level.
- The presets Stillroom comes with are tagged by what they are for, and your own can be sorted into folders on disk. Rename a preset of your own where you tag it, and its tags go with its file when you send it to someone. Copy all the settings from the menu on the preset's name and paste them into another Stillroom, or drop a preset's file on the editor.
- Fixed: with about thirty or more DAP plugins open at once on a busy Windows machine, one could bring the host down.
- Every instance, in Settings and in the header where there is room, has all the DAP plugins that are open, up to 256, in the order of your tracks. Each has a small live picture of what goes in and what comes out, its level and its main settings: bypass one, or choose one to have all it has in front of you. Pin the ones you are working on, show them alone, and keep a set of them under a name.
- A and B, and what you can undo, are saved with your project: open the song next week and B is still there, and so are the steps back. One of A and B can be copied to the other: right-click it, or press the button beside them where there is room.
- Settings can have every DAP plugin render at Best, play at its lightest, or play with the least delay, whatever each one is set to, and each has its own choice back when you stop.
- Teach your hardware once: in Settings, under Controllers, Keep these has every new instance start with the controllers this one follows. A button on your controller can turn a switch over, or go to the next in a list, with each press.
- F11, or Full screen in Settings, gives the editor the whole screen. Escape brings it back.
- Stillroom can have a theme of its own while every other plugin keeps theirs: Theme is for, in Settings. You can make a theme there too, with each colour seen as you pick it, or drop a theme's file on the editor to keep it and wear it.
- Move one end of a link without the others: drag it with Alt held, or choose Move this one alone from its menu. It keeps the distance you leave it at, and still follows the rest.
- The menu of a setting you have moved since its preset offers to put it back to what the preset has. What your host offers in groups opens there under each group's name, and the arrow keys walk the menu.
- The bars of In and Out carry a small mark where the average over a third of a second is, beside the peak. The input counts clipped samples as the output does.
- With help on, every button says what it does. The presets, their stars and tags, links and a Mix by bands said nothing before.
- A panel taller than the sheet opens over the foot of the picture and no longer moves it, and one you widen opens wide the next time. Shut it and the keyboard is back on what opened it. An arrow key held down is one step to undo.
- The VST3 no longer lets an old tail ring on when your host stops and starts it again.

## 0.7.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Stillroom opens with.
- In the Mix's sheet you can hear one band alone, or only what Stillroom changes, in a band or in the whole sound. A render is never touched by it.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- The equaliser's picture shows what its bands do to your sound: a dash across each column is how loud that pitch was going in, over the column where the bands took some away and under its top where they added. Low notes are drawn far more finely, so 40 and 50 Hz are two notes and not one lump. **Before the equaliser**, in Settings under Look, puts the dashes away.
- Each of the two equalisers now draws its own sound, where both drew what left the plugin.
- What the Sidechain listens to can be shaped with six bands of an equaliser, from Bands in its sheet: a lift, a dip or a cut as steep as 96 dB an octave, each on both sides, the left, the right, the middle or the sides. The sound you hear is not filtered. The strip shows what is followed as it is heard.
- Pre-delay can be moved while it plays without a click, and is exact to the sample. It was one sample short.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.6.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Stillroom stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Stillroom or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Stillroom's presets.

## 0.5.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.
- The Sidechain sheet has a third choice, Sent: listen to another DAP plugin, picked by name, with nothing routed. Projects saved before open as they were.
- A number too wide for its column is drawn smaller with its unit beside it. It could be cut off at the top with the unit under it.

## 0.4.3 (2026-12-24)

- You can now hear what a render at Best will be before making it. When playing, in Settings, starts at Light, which is Stillroom as it has always played. Set it to As rendered and the room runs at your session's own rate over 64 kHz: it starts a little sooner and keeps what is over 24 kHz, for about half as much processor again at 96 kHz. At 44.1 and 48 kHz the two are the same.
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

## 0.2.0 (2026-12-05)

- An equaliser before the room and one after it, eight bands each: what goes into the room and what comes out of it, shaped apart. The sound itself, in the Mix, is left as it came, and so is what the note's pitch is read from. Open either from the glass; it takes the picture and the sheet until you press Done. A band can be a bell, a shelf, a cut, a notch, a band pass or a tilt, work on both sides or the left, right, middle or sides alone, and follow the level.
- The editor is larger, for the row the equalisers open from.

## 0.1.5 (2026-12-04)

- The room cannot be knocked over. Settings thrown from one extreme to another while the room was ringing could, in the kit's reverb, make a bang or silence it for good; that is fixed in the kit. Stillroom's own settings never reached that far apart, and it sounds as it did.

## 0.1.4 (2026-12-04)

- Nothing to hear or see: how still the pitch is is now read by the kit, where a second plugin shares it. The room follows a held note exactly as it did.

## 0.1.3 (2026-12-03)

- The room is built a new way inside and takes about six tenths of the processor it did. Its times and its smoothness measure the same; it will not sound identical, and settings and projects are untouched.

## 0.1.2 (2026-12-03)

- Nothing to hear or see: rebuilt on the kit's reverb now that its decay can be drawn at up to ten pitches. Stillroom still sets it at five, and its room is the same to the sample.

## 0.1.1 (2026-12-03)

- Long held tails keep their top: with Wander up, the room lost a little brightness every time round that was not asked for, which over a long tail adds up (3.8 dB in a minute, measured on the kit's room held still). It now falls at the top as Dark sets it and no faster.
- The room inside takes about a third of the processor it did.

## 0.1.0 (2026-12-03)

- First release: a reverb whose room grows while the note holds still and shortens when the pitch moves, so held notes bloom and runs stay clear; a sidechain's notes can set it instead.
