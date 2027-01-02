# Kit EQ: what changed

## 0.30.1 (2027-01-01)

- Fixed: a hit on the very first sample of a song or a render came out with a thump under it wherever the equaliser lifted the bass, many times too loud for a moment. It is turned as any later hit is.

## 0.30.0 (2026-12-31)

- **A whole old console channel under Curve: Channel.** It is for a shelf, a bell, and a cut at either end, and is the first old unit here with a high cut. Turn up **Width** on one of its shelves and the shelf becomes a broad peak that comes back down past its top. Its bells are broader at a little gain than turned all the way.
- Two presets with it: "A desk channel, on a mix" and "A desk channel's peaks, on a drum bus".

## 0.29.0 (2026-12-31)

- **Two more old units under Curve.** **Lifting**, for a high shelf or a bell, is a mastering equaliser's known for its air: never steep, and more of it reaches further down. Try it at 20 kHz. **Opened**, for a shelf or a bell, is the first equaliser that gave every band a pitch, a width and a gain: its bell is as wide at any gain, and its shelves are gentle.
- Two presets with them: "Air that only lifts" and "A little at both ends, never steep".
- A bell set to narrow with its gain now does so where its Curve is one that has no bell, as the picture already showed.
- A band set above 20 kHz has a dot again, at the right edge of the picture, and can be dragged from there. It had none, so it could only be reached by its number.

## 0.28.0 (2026-12-31)

- **A bell can be an old passive equaliser's:** choose **Passive** under **Curve** while a bell is chosen. A little lift is narrow, 5 to 10 dB is broad, and all the way up it is narrow again. A dip is broad until it is deep. **Width** is how narrow it is turned all the way.
- A bell that was made from a shelf with Curve on Passive kept that and sounded clean. It now sounds Passive: set its Curve to Clean to have it as it was.
- A preset with them, for a voice: "Two old passive boxes, one over the other".

## 0.27.0 (2026-12-31)

- **Auto gain can go by the sound you are playing.** Play the loud part for a few seconds and press **By this sound**, the headphones beside Auto gain. The level then stays where it was as you move bands, much nearer than before on a single instrument. It is still there at once and never moves with the song, and is kept with your project.
- **Hear what a band that turns what stands out is taking.** With the headphones on, **Change** plays only that, also in linear phase.
- **Freeze goes on gathering:** each pitch stands as loud as it has been since you pressed it. Hold Shift as you press for one moment, as it was before.
- **Rest the pointer on an empty place** and you see the band a double-click would put there.
- **Alt and drag** one of several chosen bands, and all of their gains get larger or smaller together, each keeping its share. A click with Alt still switches bands off and on.
- While you listen to a band, **Ctrl and drag** its dot across for how wide it is.

## 0.26.0 (2026-12-31)

- **The piano keys work.** Press one and the chosen band goes to that note; drag along them and it goes from note to note. Double-click a key for a new band there. N takes a band to the note it is nearest.
- **Grab a peak** goes on gathering while it is on, so a note that comes and goes is found. The band it puts there is as wide as the peak. Hold Ctrl to take one peak after another.
- The headphones can play a band **Before** any band changed it as well as **After**: what there is to work on, and for a cut what you are taking away.
- What you listen to alone can be turned up or down by 24 dB: drag the band's dot up, or the number over the picture. It is as it was once you stop.
- **Match once**, at the top of the column, sets Output so it goes out as loud as it came in, and then leaves it alone.
- A band's pitch is kept to a tenth of a hertz, so low notes are in tune: E1 was 8 cents flat. A band low down in a project you have may move by up to half a hertz.

## 0.25.0 (2026-12-31)

- **Match tone** can match the left and the right each by itself, as it does the middle and the sides. Choose which where **Mid and side** was; all of it is heard at once, so you can choose after.
- **Width**, beside that choice, matches how wide the other sound is as well as its tone, and **Lean** which way it leans. One undo takes it back with the bands.
- **They hear ahead by** works however the EQ runs, where it was for linear bands alone. A band that follows the level has moved before a hit is heard, so none of it slips by. As filters or Analog the sound is 5, 10 or 20 ms later for it, only while a band follows, and the phase button says so. Linear is no later for it. If you had it set in a project that runs as filters, it takes effect now.
- Playback started again no longer begins with a band still turned by what played before.
- The sound behind the curve can lean: **Slope of the sound**, in Settings under Look, lifts each octave by 3, 4.5 or 6 dB, so a balanced mix stands near level. **Depth of the sound** is how far down it is drawn, 60 to 120 dB. Both start as it was.

## 0.24.0 (2026-12-31)

- **Draw** a curve straight onto the picture and the bands that come to it are placed. Draw off the bottom at either end for a cut, as steep as you drew it.
- **A handle at the right edge of the picture** turns every band up or down at once: half of what you set, twice as much, or under 0 the opposite. It snaps to quarters; hold Shift, or press the magnet under it, to move freely.
- A notch or a band pass can have **Steep sides**, 12 to 48 dB an octave, to take out a stretch and leave what is beside it.
- A band that follows the level can listen somewhere else than where it works: **Hears**, beside **Band** and **Level**, sets the pitch, the width and the part of the sound it goes by. Drag its mark on the picture, and press the headphones there to hear exactly what moves the band. With **Whole sound** on it also has how much of the whole sound counts.
- **Follows level** works at every slope: steep and gentle shelves, a bell with a **Flat top**, a **Straight line** and the console's low shelf move with the sound as well. If one of yours had it switched on from before, it moves now.
- A band that follows the level can go by **Only hits**, in its **Hears** view: a snare's crack moves it and its ring does not. Lift the hits, or turn them down, and what is held stays where it was.
- **L** and **R** beside Both, Mid and Side play the left or the right by itself.
- Press the number at the top left of the picture to have it go 3, 6, 12 or 24 dB up and down. Closer in, small moves are easy to see and to make.
- Right-click a band to copy, paste, duplicate or invert it, or to split it into left and right or into mid and side. Ctrl C, Ctrl V and Ctrl D work on the picture too, and a band copied here pastes into any plugin with the same equaliser.
- **Pan** and **Invert** for what goes out, behind a new knob above the meters.
- Linear phase takes 4 to 15% less to play. Everything you had set sounds the same.
- The **Console** low shelf no longer goes silent at some settings when there is no high shelf with it.

## 0.23.0 (2026-12-31)

- A band that follows the level is clean. Hold a low note or a chord down and nothing is added to it, where the gain used to wobble a little with the wave and put a faint grit on the bass. It is as quick as it was, and turns about as much at the same threshold.
- Boosts and cuts near the top keep their shape as they follow the level. One at 14 kHz that had moved a long way was over a dB out at 20 kHz, and is within a tenth.
- Mixed phase can be short enough to play through: with a pitch chosen under **Linear from**, **Length** goes down to 1 ms, and that pitch can be 4 or 8 kHz as well. From 2 kHz up, 5 ms is as right as 40 ms is from 250 Hz.
- Your projects open with the lengths and pitches they had, but automation of **Linear from** will point at other pitches than it did. Bands that follow the level will sound a little cleaner in them, and can turn by half a dB more or less than they did.

## 0.22.0 (2026-12-31)

- A render can have a longer linear phase than what you play: **Length of a render**, behind the phase pill. Work at 170 ms and the file gets 1.5 s, which is right for the lowest and steepest bands. Set **When playing** to **As rendered** to hear it before you export.
- It starts at **As set**, so your projects render as they did.

## 0.21.0 (2026-12-30)

- Three more old units under **Curve**, at the foot while a bell or a shelf is chosen. **Steady** and **Broad** are a later mixing desk's, whose EQ switches between two kinds of band. A **Steady** bell is as wide at 3 dB as it is at 12, or near it, so you can turn it up without it closing in. A **Broad** one is wide until you turn it a long way, so small moves shape the whole tone. Both have a **Width** to set. Their shelves differ too: Broad's dips a little before it rises.
- **Sliding** is the first tone control of its kind, from the article its inventor published in 1952. Its highs have no top to them: a high shelf does its Gain at its Frequency and goes on rising from there, and turned down it slides up out of hearing. Try it at 12 to 15 kHz for air. Its lows lift the bottom and take a little off just past it.
- All three follow the level if you ask, and each was held to published measurements of the real thing.
- Three more presets: a later desk, air that goes on rising, and two broad shelves for a master.
- **Narrows with gain** is not shown on a bell that is an old unit's, which says for itself what its Gain does to its width.
- Nothing you have saved changes.

## 0.20.0 (2026-12-30)

- Linear phase can be for the high bands alone: choose a pitch under **Linear from**, behind the phase pill. Bands an octave or more under it work as an analog equaliser's do, so a low cut or a boost in the bass no longer sounds a moment before its note, while the bands above stay linear. The pill says Mixed.
- With it, low bands are exact at a short **Linear length**: a narrow boost at 60 Hz is right at 40 ms, where it needed 680.
- **Linear length** goes to 1.5 s, for the lowest and narrowest bands: a boost at 30 Hz with a Q of 4 is within a tenth of a dB. The lengths that were there are as they were.
- Linear phase takes less of a small buffer at its worst moments at the longest lengths.
- A band's threshold can go on finding itself: press the second small button beside **Threshold**, in the band's **Level** view. The loudest of what the band hears moves it all the way and what is usual does not move it, and it stays so when the song gets quieter or the track is turned down. The number shows where it has got to. Move it by hand and it is yours again, from there.
- The presets that follow the level use it, so they suit a sound of any loudness, **Tames a harsh top when it is loud** among them, which had a fixed threshold.
- A band can go both ways and stay one band: press the plus beside **Moves when**, and it holds what is loud and lifts what is quiet, with one dot. **Over** and **Under** choose which way's numbers you see. Before, the plus gave you two bands that came apart when you dragged one. Two you made that way are one now.
- **Another track** can be up to four at once, each its own kind of line with its name in the corner, and your columns are lit where any of them is about as loud. Press the words again to add one, and press one in the list to let go of it. Your project keeps them all.
- Eighteen more presets, twenty-four in all: a kick, a snare, overheads, basses, guitars, voices, a master, old units, and a few effects.
- Nothing changes until you choose a pitch: **Linear from** starts at **All**.

## 0.19.0 (2026-12-30)

- Fixed: switching on a cut with a slope between the sixes, or changing its slope, could let a low note through far too loud for a moment, worst at 7 dB an octave, up to 25 dB. If you use slopes such as 7, 8 or 19, take this version. A band now comes in and goes out as a whole, with no swell.
- **Slope** goes under 6 dB an octave, to 1, for cuts, shelves and tilts: a low cut of 3 leans the bottom away so gently that you hear no edge. Drag the number on down past 6, or type it. A shelf or a tilt that gentle does not follow the level.
- **Ring** is shown only for a cut steeper than 6 dB an octave. At 6 and under there is nothing to ring, and it did nothing.
- The arrow keys keep moving **Slope** for as long as you press them, where they moved it once and let go.
- A low cut can be an old mixing desk's: choose **Console** under **Curve** at the foot while a low cut is chosen. It is the switch at the bottom of the desk's channel, 18 dB an octave, with a slope and a small rise of its own at each pitch, so all you set is where. As on the desk, the pitch it says is a little over where it starts to take hold: 80 Hz is 3 dB down at 61.
- The console's low shelf is nearer a real one: it lifts less than it cuts, so a lift is shaped differently from what it was in 0.18.0: it reaches a little further up before it lets go, by up to 0.7 dB at a gain of 6, 1.3 at 10 and 3 at 24. A cut is within 0.7 of what it was. The rest of the console is as it was, and all of it is now held to published measurements of a real desk's channel.
- With a console's low shelf there, the high one does up to 2 dB more round 1 kHz, where it was 2.5.
- If you left **Curve** at **Console** on a band and then made that band a low cut, it is the console's low cut now, where the curve did nothing to it before. Choose **Clean** to have it as it was.

## 0.18.0 (2026-12-30)

- A low or high shelf can be one of an old unit's: choose it under **Curve** at the foot while a shelf is chosen. **Passive** is an old passive equaliser's: most of the gain is there at its pitch, and a little gain reaches a long way past it, which makes a broad, easy lift. **Feedback** is an old tone control's: it begins at about the same pitch however far you turn it. It is the tone of each and not its grit.
- On a passive low shelf that lifts, **Width** over 0.71 turns up a cut along with the lift, as people do with both knobs of the real thing: more bottom, and a dip just past it that clears the mud.
- **Console**, for a bell as well as the shelves, is an old mixing desk's. The bell is broad for a little gain and narrows the further you turn it, so a small push is a tilt of the tone and a big one picks something out. The low shelf swells at the very bottom and dips a little past the lift. The high shelf reaches lower the less you turn it, and dips a little before it rises.
- A console's low and high shelf lean on each other as they do on the desk: with the low one there, even at no gain, the high one does up to 2.5 dB more round 1 kHz, and less of that the further the low one is turned.
- All of them can follow the level but the console's low shelf. Choose **Clean** for what you had. Your songs and presets open as they were, with every band clean.

## 0.17.0 (2026-12-30)

- A band can have any **Slope** from 6 to 96 dB an octave, not only every sixth: 9 for a gentler low cut, 27 for one between two you know. Drag the number to go by sixes as before, hold Shift to go by ones, or type it. It works for cuts, shelves and tilts, and from 12 to 48 for a bell with **Flat top**. A shelf between 6 and 12 does not follow the level.
- A slope between two sixes takes about twice as much of your processor as one of them, which is still very little. The sixes take what they did.
- Songs, presets and automation from before have the slopes they had.
- A low cut put above about 1.4 kHz is a little nearer what an analog one does, most of all one with a high **Ring** near the top. Low cuts under that sound as they did.

## 0.16.0 (2026-12-30)

- **Analog**, a third way for the phase, under the pill at the top: every band turns each pitch in time as an analog equaliser would, as well as in level, up to 20 kHz. You hear it most in steep cuts and big moves near the top. It is 64 samples late, a millisecond or so, and your host is told. Your projects open as they were, as filters or linear.

## 0.15.0 (2026-12-30)

- Choose how finely bands that turn only what **Stands out** find it, under the phase pill at the top. **Fine** tells notes about half as far apart, for chords that hold, and is about 190 ms late. **Quick** is about 50 ms late and catches short low notes better. **Even** is what it was, and what your projects open with.
- A bell can narrow with its gain, as on many a console: press the small bell beside **Width**. It is as wide as you set it at 6 dB, wider for less and narrower for more, and how narrow it is now is said beside it.
- A band that turns only what **Stands out** can go by the sidechain: press **Key** on its Level view. Route a voice there and the band turns a guitar down at the notes the voice is on, only while it is on them. A project that had both **Stands out** and **Key** on sounds as it did, since this **Key** is a setting of its own and starts off.
- **Flat top**, for a bell: it turns a whole stretch of pitches by the same and leaves what is past it alone, with sides from 12 to 48 dB an octave. Choose a bell and press it at the foot. Your width stays what it was. It does not follow the level.
- Shelves and tilts go to 96 dB an octave: choose the **Slope** as you do for a cut. A steep one turns everything past its pitch by the same and leaves the rest alone. One steeper than 12 does not follow the level.
- A shelf in a project from before, whose slope said more than 12 dB an octave and was 12 all the same, sounds as it did, and the foot now says it is held. Choose its slope again to have it that steep.
- Bands that turn what **Stands out** take about half as much of your processor at their busiest with many of them on, so they are easier on small buffers. They sound the same.
- With **Parts of the sound** drawing the sound as two, **Another track** and the sidechain are drawn as two as well: the middle as the line and the sides as dots, or the left and the right. The columns light where the two middles are about as loud, so you can see whether a wide part really stands in the way of a voice.
- The help at the foot of the window is no longer cut short when a band's switches leave it little room.
- A linked setting that you take aside and move on its own no longer now and then takes the others with it.

## 0.14.0 (2026-12-30)

- Hold what is loud and lift what is quiet at one pitch: press the plus beside **Moves when**, on the Level view of a band that follows the level. It puts a second band there that moves the other way on the other side of the same threshold, with numbers of its own. One undo takes it back.
- **Highs sooner**, for a band that goes by what stands out: its threshold is 3 dB lower for every octave over the band's own pitch and as much higher under it, so one wide band finds a whistle at the top as soon as a note that rings at the bottom. It is off until you press it.
- With **Parts of the sound** drawing the sound as two (Settings, Look), you can see what came in as well: the dash across each column is how loud the middle, or the left, was before the equaliser.

## 0.13.0 (2026-12-30)

- Match the tone of a song on your computer without playing it. Drop the file anywhere on the window, or press **A file** under **Match tone**. All of it is read in a few seconds, so you only have to play your own sound. The tone is kept for next time, with the file's name. The file itself is not.
- Match the tone of the middle and of the sides each by itself: **Mid and side**, under **Match tone**. The bands are shared between the two by which brings the sound nearer, and each ring in the picture shows which its band is on. You can turn it on after both sounds have been heard.
- A band that turns only what **Stands out** has a **Spread**: how much of what is round a harsh note goes down with it. It is on the Level view, in octaves. At 0, where it starts and where every project you have is, only the note itself is turned, as before.
- With the phase **Linear**, a band that follows the level and is set **Linear** is as you drew it all the way across while it moves. One moving 12 dB was up to 0.6 dB out on its sides, and is now within 0.04, playing and in a render, so a project that has one can sound very slightly different. Such bands cost about half as much again as they did. At 192 kHz, several of them at once may break up with small buffers.
- Bands that follow the level and are set **Linear** are easier on small buffers: the most any moment asks of your computer is about half what it was.
- Fixed: a **Tilt** that follows the level and is set **Linear** strayed while it moved, more than a bell or a shelf did. It is as near as they are now.

## 0.12.1 (2026-12-29)

- Fixed: with **Always wait for it** picked for a sidechain another DAP plugin sends, some hosts stopped your song every two seconds to make it a little later each time, and the sidechain stayed late all the same. It is now on time, and your song is stopped at most once or twice, as it settles.
- The track a sidechain is sent from is now held back as long as the plugin that waits for it, and your host is told. That is what puts the two on time in a host that starts a late track sooner. Both plugins have to be from this day on.

## 0.12.0 (2026-12-29)

- See how loud what a band hears is, as a mark on the line under **Threshold**, for a band that follows the level.
- Let a band find its own threshold: press the button beside **Threshold** while the song plays. Six seconds later it is where the loud moments move the band all the way and the usual level leaves it be. One undo takes it back.
- See the middle and the sides of the sound apart, or the left and the right: Settings, Look, **Parts of the sound**.
- **Another track** is kept by your project, and found again when it is opened.
- Fixed: in linear phase, a band that goes against the whole sound moved further than it was set to, sometimes all the way. It now moves as it does in the other modes. A project that has one will sound different: the band does less, so listen to it again.
- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.11.1 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.11.0 (2026-12-28)

- **Another track**, at the top of the picture, draws the sound of any other Daily Audio Plugin in your project as a line over this one. Columns are lit where the two are about as loud as each other, which is where one can hide the other. Nothing needs routing.
- **Lowest notes**, in Settings under Look: at Fine, bass notes close together show as two where they were one lump. They take about a second longer to show.

## 0.10.1 (2026-12-28)

- Fixed: one bad sample from whatever plays before it could leave Kit EQ silent or broken until it was started again. It now carries on at once.
- Fixed: a host that asked the CLAP for its editor's size, or closed the editor, while it was still opening could be brought down by it.
- Fixed: with Kit EQ in your song and inside Kit Chain as well, taking one of them out could keep the other's editor from opening again.
- Takes less of the room a host has for making plugins, for the same sound, so there is more to spare inside a chain.

## 0.10.0 (2026-12-27)

- A line for each part of the sound: where bands work on the middle, the sides, the left or the right, each part has its own line in the picture, with its name by it.
- Several bands at once: draw a box round their dots, or Shift-click them, and move, turn, reshape, switch off or take away all of them together. How far apart they are is kept, and each is one step to undo.
- The picture works from the keyboard: arrows move the band, Ctrl with an arrow goes to the next, Ctrl+A chooses all, Enter switches off and Delete takes away.
- Freeze holds the sound in the picture still while you look and set bands by it.
- Grab a peak rings the pitches that stand out: press one to put a narrow band there, and drag as you press to pull it down.
- A piano along the bottom, with the chosen band's key lit, and its pitch said as a note beside its Hz. Settings, under Look, puts the keys away.
- Detail and pace of the sound, in Settings under Look: how narrow its columns are and how quickly they move.
- See the sidechain: while a band set to Key is chosen, the sidechain is drawn as a stepped line, or the picture says it is silent.
- Match tone: make this sound stand like another. It hears what you want from the sidechain or from what comes in here, then hears this sound, and places the bands that bring the one to the other. You choose how many bands and how much of the difference, and one undo takes them all back.
- Wall: a low or high cut can be as steep as can be, with all that is three semitones past it over 90 dB down. The foot says how long it rings. In linear phase a low one needs a long Length to be as steep.
- Straight line: a tilt can be one line from the bottom of hearing to the top, and the foot says how many dB an octave it is.
- Width for a shelf: a 12 dB an octave shelf can slide or step, with a dip and a rise either side of a sharp one.
- Auto gain takes back at once what your bands add to how loud it is, worked out from the bands, and says how much. Match still measures, and both can be on.
- Stands out: a band that follows the level can turn down only the pitches in it that stand out, so a ringing note goes and the sound round it stays. It makes the plugin about 100 ms late while any band is set so, and the header says so.
- The list of where the sidechain comes from shows only for a band with Key on.
- The sidechain can be a pulse at the tempo or the notes played to Kit EQ, with no track behind it: pick either where you choose which sender it takes.
- The Stereo sheet shows more. A faint line stays round all the sound has done since you opened it. Given the whole window, five bands say how alike the two sides are, the furthest each went, and which side was the louder over the last ten seconds; drag a line between two bands to move them.
- A sidechain sent to Kit EQ can be waited for, in a render or always, so the two are on time whichever your host runs first. Your host is told. It works between programs at different sample rates too.
- How loud the sidechain is taken can be set, by 24 dB either way, wherever it comes from.
- Match catches up a second and a half after a big drop in level.
- The presets Kit EQ comes with are tagged by what they are for, and your own can be sorted into folders on disk. Rename a preset of your own where you tag it, and its tags go with its file when you send it to someone. Copy all the settings from the menu on the preset's name and paste them into another Kit EQ, or drop a preset's file on the editor.
- Fixed: with about thirty or more DAP plugins open at once on a busy Windows machine, one could bring the host down.
- Every instance, in Settings and in the header where there is room, has all the DAP plugins that are open, up to 256, in the order of your tracks. Each has a small live picture of what goes in and what comes out, its level and its main settings: bypass one, or choose one to have all it has in front of you. Pin the ones you are working on, show them alone, and keep a set of them under a name.
- A and B, and what you can undo, are saved with your project: open the song next week and B is still there, and so are the steps back. One of A and B can be copied to the other: right-click it, or press the button beside them where there is room.
- Settings can have every DAP plugin render at Best, play at its lightest, or play with the least delay, whatever each one is set to, and each has its own choice back when you stop.
- Teach your hardware once: in Settings, under Controllers, Keep these has every new instance start with the controllers this one follows. A button on your controller can turn a switch over, or go to the next in a list, with each press.
- F11, or Full screen in Settings, gives the editor the whole screen. Escape brings it back.
- Kit EQ can have a theme of its own while every other plugin keeps theirs: Theme is for, in Settings. You can make a theme there too, with each colour seen as you pick it, or drop a theme's file on the editor to keep it and wear it.
- Move one end of a link without the others: drag it with Alt held, or choose Move this one alone from its menu. It keeps the distance you leave it at, and still follows the rest.
- The menu of a setting you have moved since its preset offers to put it back to what the preset has. What your host offers in groups opens there under each group's name, and the arrow keys walk the menu.
- The bars of In and Out carry a small mark where the average over a third of a second is, beside the peak. The input counts clipped samples as the output does.
- With help on, every button says what it does. The presets, their stars and tags, links and a Mix by bands said nothing before.
- A panel taller than the sheet opens over the foot of the picture and no longer moves it, and one you widen opens wide the next time. Shut it and the keyboard is back on what opened it. An arrow key held down is one step to undo.
- The VST3 no longer lets an old tail ring on when your host stops and starts it again.

## 0.9.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Kit EQ opens with.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- Under Alike, Leans says which side is louder and by how much, on the glass and in the Stereo sheet. Samples that clipped are red in the Stereo picture.
- The equaliser's picture shows what its bands do to your sound: a dash across each column is how loud that pitch was going in, over the column where the bands took some away and under its top where they added. Low notes are drawn far more finely, so 40 and 50 Hz are two notes and not one lump. **Before the equaliser**, in Settings under Look, puts the dashes away.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.8.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Kit EQ stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Kit EQ or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Kit EQ's presets.

## 0.7.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.
- Key can listen to another DAP plugin, picked by name beside it, in place of the track the host routes.

## 0.6.1 (2026-12-24)

- You can now hear what a render at Best will be before making it. When playing, in the phase panel and in Settings, starts at Light, which is Kit EQ as it has always played. Set it to As rendered and the bands run at twice the rate in a 44.1 or 48 kHz project, 53 samples late, or in linear phase every band that follows the level is linear.
- With When playing at As rendered, a render is what you heard, whichever way When rendering is set.
- When rendering is no longer dimmed in the phase panel while the bands run as filters: it counts there too.
- The phase panel is in two columns, so it no longer covers the button it opens from, and in a small window it scrolls where its top could be out of reach. Its titles can be read in the light theme.

## 0.6.0 (2026-12-07)

- A render at Best with the phase as filters, in a 44.1 or 48 kHz project, runs the bands at twice the rate: a band near the top is the curve drawn to 19 kHz and beyond, where it was up to an eighth of a dB off. The render is 53 samples late, which the host is told. As playing is as it was heard.

## 0.5.0 (2026-12-07)

- Listening to a band: a click on the headphones stays, and a hold lasts as long as it is held. While it lasts the foot offers what is heard: the sound round the band, or only what the band adds or takes away.
- A band's Level view: Over and Under are among the numbers, as Moves when, and the foot has room for what it says.

## 0.4.2 (2026-12-07)

- The pill that names the chosen band stands by its dot, where it was at the top of the picture, far from it.
- With the picture as large as the window the band's numbers stay, small, in a line under its row, to read and to drag.

## 0.4.1 (2026-12-06)

- The words at the foot of the sheet no longer show the top of a third line under the second when a long one is drawn small, as it is beside a busy row of buttons.

## 0.4.0 (2026-12-05)

- A band that follows the level says for itself whether it is linear too, with Linear at the foot of its Level view, in place of the choice of two or four, lowest first. A project saved with that choice comes back with none set linear.
- When rendering, in the phase panel: at Best a render has every band that follows the level linear, where the parts allow, and is no later.
- Each band's dot is drawn as the part of the sound it works on: a disc for both sides, half a disc for the left or the right, the lens for the middle and two crescents for the sides.
- Whether the column is put away is remembered.

## 0.3.0 (2026-12-05)

- The column beside the picture is used: Both, Mid and Side to choose what is heard, how alike the two sides are, a bar for the middle and one for the sides, and Output and Balance as numbers to drag. Output had been a setting with no place on the face.
- The column can be put away with the arrow above it, and the picture given the whole window with the mark at its corner, which moves to whichever corner has nothing drawn in it.
- The window is taller: 960 by 720.

## 0.2.0 (2026-12-05)

- Every band has a power button: off, it keeps its place and its numbers and is not heard. Alt and a click on its dot does the same, and each band has one in the list. A host sees it as the band's bypass.
- Every band can be listened to alone, with the headphones: the sound round its pitch after every band has changed it. It latches, moves with the band chosen, and is never saved or rendered.

## 0.1.0 (2026-12-05)

- First release: the kit's equaliser on its own, free. Up to 24 bands, each a bell, a shelf, a cut, a notch, a band pass, a tilt or an all pass, on both sides or the left, right, middle or sides alone. Drag a band's dot on the picture or its numbers on the sheet. A band can follow the level, of the sound or of a sidechain. As filters with no latency, or in linear phase at five lengths. Match holds the level so a curve is judged by its tone.
