# Undertow: what changed

## 0.16.0 (2027-01-01)

- **A Mix by band can have no latency.** Linear phase, in the Mix sheet, is lit as it always was; turn it off and the bands add none, and the phase of the whole sound turns round each border instead.
- Your songs sound as they did.

## 0.15.0 (2027-01-01)

- **The bass on the sides can be turned down and not only taken away.** **Taken**, beside **Sides from** in the Stereo sheet, is how much of it goes: all of it, which is where it starts, or part, and what is left stays in step with the middle.
- **Sides from goes as high as you like.** It stopped at 300 Hz and now goes to 20 kHz, by its number or by dragging its line in the sheet given the whole window.
- Your songs sound as they did.
- Fixed: with the bass lifted in the sidechain's equaliser, a hit on the very first sample of a song or a render was heard by the plugin as many times too loud.

## 0.14.5 (2026-12-30)

- Fixed: with Input up and Output down by as much, or the other way about, the first moments of a song or a render were too loud, by 13 dB at the worst, and so was the moment a preset moved them both. It is now as loud from the first sample as it is once settled, and stays so as the two move.

## 0.14.4 (2026-12-29)

- Fixed: with **Always wait for it** picked for a sidechain another DAP plugin sends, some hosts stopped your song every two seconds to make it a little later each time, and the sidechain stayed late all the same. It is now on time, and your song is stopped at most once or twice, as it settles.
- The track a sidechain is sent from is now held back as long as the plugin that waits for it, and your host is told. That is what puts the two on time in a host that starts a late track sooner. Both plugins have to be from this day on.

## 0.14.3 (2026-12-29)

- The first few milliseconds after it starts, in a render as well, are oversampled as much as the rest.
- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.14.2 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.14.1 (2026-12-28)

- Lighter with the valve's Feedback turned up, for the same sound.
- Fixed: one bad sample from whatever plays before it could leave Undertow silent or broken until it was started again. It now carries on at once.
- Fixed: a host that asked the CLAP for its editor's size, or closed the editor, while it was still opening could be brought down by it.
- Fixed: with Undertow in your song and inside Kit Chain as well, taking one of them out could keep the other's editor from opening again.
- Takes less of the room a host has for making plugins, for the same sound, so there is more to spare inside a chain.

## 0.14.0 (2026-12-27)

- Under Sides from in the Stereo sheet, Slope is how fast the sides fall away below it: 12, 24 or 48 dB an octave. Songs you have keep the 12.
- Makeup, beside Sides from, puts the bass it takes off the sides into the middle, so a bass that leans to one side or is out of phase is as strong as it was. The headphones beside it play only what is taken.
- Laid over the whole window, the Stereo sheet shows how much bass was on the sides before Sides from as well as after it, so you see what it takes.
- The Stereo sheet shows more. A faint line stays round all the sound has done since you opened it. Given the whole window, five bands say how alike the two sides are, the furthest each went, and which side was the louder over the last ten seconds; drag a line between two bands to move them.
- The sidechain can be a pulse at the tempo or the notes played to Undertow, with no track behind it: pick either from the list under Sent. Both can be filtered and heard like any other.
- The Sidechain can listen to the left or the right alone, beside all of it, its middle or its sides. One of its Bands can be heard alone, with the headphones beside it, and a cut among them can be a Wall: all that is three semitones past it is gone.
- A sidechain sent to Undertow can be waited for, in a render or always, so the two are on time whichever your host runs first. Your host is told. It works between programs at different sample rates too.
- When playing, in Settings, can be As rendered: you hear just what a render at Best makes before you make it. It is heavy, for a listen, and starts at Light.
- How loud the sidechain is taken can be set, by 24 dB either way, wherever it comes from.
- Filters, in Settings: Least delay makes it 34 samples sooner, for playing through it live, and turns the very top of what it adds a little for that. It opens In step, which is as it always was, and a render never uses Least delay.
- Match catches up a second and a half after a big drop in level.
- The presets Undertow comes with are tagged by what they are for, and your own can be sorted into folders on disk. Rename a preset of your own where you tag it, and its tags go with its file when you send it to someone. Copy all the settings from the menu on the preset's name and paste them into another Undertow, or drop a preset's file on the editor.
- Fixed: with about thirty or more DAP plugins open at once on a busy Windows machine, one could bring the host down.
- Every instance, in Settings and in the header where there is room, has all the DAP plugins that are open, up to 256, in the order of your tracks. Each has a small live picture of what goes in and what comes out, its level and its main settings: bypass one, or choose one to have all it has in front of you. Pin the ones you are working on, show them alone, and keep a set of them under a name.
- A and B, and what you can undo, are saved with your project: open the song next week and B is still there, and so are the steps back. One of A and B can be copied to the other: right-click it, or press the button beside them where there is room.
- Settings can have every DAP plugin render at Best, play at its lightest, or play with the least delay, whatever each one is set to, and each has its own choice back when you stop.
- Teach your hardware once: in Settings, under Controllers, Keep these has every new instance start with the controllers this one follows. A button on your controller can turn a switch over, or go to the next in a list, with each press.
- F11, or Full screen in Settings, gives the editor the whole screen. Escape brings it back.
- Undertow can have a theme of its own while every other plugin keeps theirs: Theme is for, in Settings. You can make a theme there too, with each colour seen as you pick it, or drop a theme's file on the editor to keep it and wear it.
- Move one end of a link without the others: drag it with Alt held, or choose Move this one alone from its menu. It keeps the distance you leave it at, and still follows the rest.
- The menu of a setting you have moved since its preset offers to put it back to what the preset has. What your host offers in groups opens there under each group's name, and the arrow keys walk the menu.
- The bars of In and Out carry a small mark where the average over a third of a second is, beside the peak. The input counts clipped samples as the output does.
- With help on, every button says what it does. The presets, their stars and tags, links and a Mix by bands said nothing before.
- A panel taller than the sheet opens over the foot of the picture and no longer moves it, and one you widen opens wide the next time. Shut it and the keyboard is back on what opened it. An arrow key held down is one step to undo.
- The VST3 no longer lets an old tail ring on when your host stops and starts it again.

## 0.13.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Undertow opens with.
- In the Mix's sheet you can hear one band alone, or only what Undertow changes, in a band or in the whole sound. A render is never touched by it.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- Under Alike, Leans says which side is louder and by how much, on the glass and in the Stereo sheet. Samples that clipped are red in the Stereo picture.
- What the Sidechain listens to can be shaped with six bands of an equaliser, from Bands in its sheet: a lift, a dip or a cut as steep as 96 dB an octave, each on both sides, the left, the right, the middle or the sides. The sound you hear is not filtered. The strip shows what is followed as it is heard.
- With Oversampling on Auto, a change of rate passes unheard. Each could leave the low end very slightly off for a moment, some 50 dB down.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.12.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Undertow stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Undertow or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Undertow's presets.

## 0.11.1 (2026-12-25)

- The valve no longer pushes the half it carries off centre. A loud passage left a steady offset on it, too low to hear, that took headroom and could click where a clip was cut. The bass on that half stays in step with the other.

## 0.11.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.
- The Sidechain sheet has a third choice, Sent: listen to another DAP plugin, picked by name, with nothing routed. Projects saved before open as they were.

## 0.10.2 (2026-12-06)

- The words at the foot of the sheet no longer show the top of a third line under the second when a long one is drawn small, as it is beside a busy row of buttons.

## 0.10.1 (2026-12-03)

- The window opens a fifth larger than before, 984 pixels wide where it was 820. It can still be dragged to any size.
- Icons sit in the middle of their buttons: the chain on the link button and the bars on the Mix by band button were a few pixels to the right, and a few others a pixel high or low.
- A setting linked to another instance catches up if the message that it moved was lost, which could happen on a busy machine.

## 0.10.0 (2026-12-02)

- The Sidechain switch has a round button set inside it that opens a Sidechain sheet. There you choose which part of the sidechain, or of the input, pushes (its middle or its sides), and between which two pitches, by dragging the edges of a strip that shows how loud that sound is at each pitch. The sound itself is not filtered and nothing is made late.
- Hear it plays what is followed, by a click or for as long as it is held, so the rest can be set by ear. With Both, Mid and Side on the glass there is now Followed, which is the same switch.
- Four new settings for a host to automate: Part followed, Followed from, Followed to and Hear followed. Projects saved before open as they were.

## 0.9.3 (2026-12-01)

- The Stereo sheet has more to show when it is given the whole window (the small button beside Done): the picture drawn as Dots or as a Fan, Alike over the last ten seconds with any time under 0 filled in red, and how much of each pitch is on the sides, with Sides from as a line on it that you drag to where the bass is.
- A host that works in doubles (64-bit) is given its sound back in doubles. Bypassed, or wherever the plugin leaves the sound alone, it comes back exactly as it went in, where it was rounded on the way through.

## 0.9.2 (2026-12-01)

- A quiet sound through a triode no longer has a hiss under it. The hiss was far below hearing at any ordinary level, 155 dB under full, but it stayed there as the sound fell, so under a sound 66 dB down it was only 90 dB under. It now goes down with the sound.
- The filter that finds the bass is exact at low corners and high rates, where it was off by as much as 111 dB under the sound.
- A mix by band costs about a third of what it did, and a change of band fades from the old to the new where it stepped across in thirty small steps.
- The picture in the Stereo sheet remembers a second of sound: what is playing now as before, and behind it, fainter the older, where the sound has just been. A moment that swings wide is seen to have.
- The Alike number is measured from every sample over the last third of a second, where it was a glance at the last few hundredths, so it holds still enough to read and can be quoted.

## 0.9.1 (2026-12-01)

- Rendered with When rendering at Best, Sides from keeps bass in the middle with no turn of phase at all: the middle is left exactly as it was. It adds latency to the render, which your host accounts for. Playing, nothing changes.

## 0.9.0 (2026-12-01)

- New: Mix by band. The small button beside Mix opens a sheet where the mix is set for each part of the spectrum: up to six bands, drawn by cutting one in two with a double click and dragging its borders. Only what Undertow changed is divided, so the sound that came in is never filtered.
- A mix by band adds latency, 5 to 40 ms as the bands need, shown in the sheet. With one band, which is the plain Mix, nothing changes and there is none.

## 0.8.0 (2026-12-01)

- New: a line under the Listen buttons shows how alike the left and the right are, from -1 to +1, and turns red below 0, where the sound would thin out on a single speaker.
- New: the round button before that line opens the Stereo sheet: a picture of left against right, the levels of the middle and the sides, and Mono.
- New: Sides from, in the Stereo sheet, takes the sides away below a frequency you set so the bass is in the middle alone. Off until you set it.

## 0.7.5 (2026-12-01)

- Fixed: the Tube window opened in the sheet was cut off and given scrollbars when it needed more height than the sheet had, most easily seen with the rows set to dense. The sheet grows for it again, and nothing in it scrolls unless it is laid over the whole editor.
- Fixed: with the rows set to dense, the button that widens a panel sat partly under Done.

## 0.7.4 (2026-12-01)

- Nothing to hear. Two more tests hold it to this: the half it does not bend comes out untouched, and it puts nothing on a half that was silent.

## 0.7.3 (2026-11-30)

- Presets, linking and Settings open without moving anything, and a button by Done lays any of them over the whole editor.
- Cleaner between the middle and the sides: only what it adds goes through the oversampling filters now, so the sound itself keeps its level to the top of the band and both halves stay in step.
- Fixed: a level or a balance put back where it started stopped a hair short of it, which left a faint leak from one side to the other.

## 0.7.2 (2026-11-30)

- The Both, Mid and Side pills keep clear of the name above them: the two meters under them are a size smaller.

## 0.7.1 (2026-11-29)

- Fixed: the valve's curve on the glass was drawn squeezed sideways when the editor opened, until a setting or a meter moved. It is now drawn at its true shape from the start.

## 0.7.0 (2026-11-29)

- New: an Input level, and a knob for it and Output together, in the glass beside the meters. The inner ring is Input and the outer Output. Drag the knob and Input goes up while Output comes down by the same, so the valve is driven harder and the result is no louder. The link at its foot parts the two, and then each ring is dragged by itself.
- Output has moved from the row of numbers to the knob's outer ring. It is the same setting, and projects and automation keep it.

## 0.6.1 (2026-11-28)

- On the dark theme the DAP mark and the name sit where they do on the light one, inside the corner of the glass.

## 0.6.0 (2026-11-28)

- New: the valve runs at up to 16 times the sample rate, so the harmonics it adds no longer fold back as tones that were never played. Left at Auto it picks the rate from the sound: a bass, or anything gently driven, costs what it did before, and a bright sound driven hard gets what it needs.
- New: Oversampling and When rendering, in Settings. A render to a file starts at Best: the highest rate and the finest of everything. Keep as default sets every open instance to match and is where new ones start, for Undertow or for every DAP plugin.
- Undertow is now 39 samples late (65 when rendering), which it tells the host, so tracks stay lined up. The dry sound and bypass wait as long.

## 0.5.5 (2026-11-28)

- Fixed: a linked setting moved straight after it was linked could stay unmoved on the other instance. On Windows, what other instances said could also be read late.

## 0.5.4 (2026-11-28)

- Fixed: as a VST3 it told the host of its meters every block, which at small audio buffers is a load on the host and can break up the sound. They are told thirty times a second now.

## 0.5.3 (2026-11-28)

- When linking, other instances are listed by the track they are on, as in "Drum Bus, Undertow", where the host tells a plugin its track.

## 0.5.2 (2026-11-27)

- The DAP mark is at the top left of the editor, with the name under it. The line that says which half leans on which now shows when the name is pointed at.

## 0.5.1 (2026-11-27)

- Hosts file it under Distortion. In Cubase it was under "Other".

## 0.5.0 (2026-11-27)

- Any setting can be linked to the same setting in other DAP instances: right-click it. Right-click the power button to link Bypass, or the Tube button to link the whole tube window.
- Fixed: in some hosts every setting went back to its default when a project was reopened.
- Fixed: a right-click on an empty part of the editor no longer opens a browser menu.
- The maker shows in hosts as Daily Audio Plugin.

## 0.4.0 (2026-11-26)

- The tube window gains Stage (Triode, Strapped, Pentode), Bloom and Feedback, and characters: settings of the whole window after a kind of valve stage. At rest it sounds as it did.

## 0.3.0 (2026-11-26)

- A sidechain input and a Sidechain switch: another track's low end can do the pushing.

## 0.2.0 (2026-11-26)

- Listen (Both, Mid, Side) to hear either half alone, and a Balance between them.
- A tube window on the valve itself: Bias, Grid, Sag and Glow.
- Nothing in the editor moves when it is pointed at, hints are drawn by the editor and not the browser, and the editor fills its window.
- Meters fall at a rate chosen in Settings.
- Fixed: Follow moves across its whole range when dragged or scrolled.

## 0.1.1 (2026-11-26)

- A Mix, and level matching.
- Fixed: the release zip opens in Windows' own zip handling.

## 0.1.0 (2026-11-26)

- First release: the middle's low end biases the valve the sides go through, or the other way round.
