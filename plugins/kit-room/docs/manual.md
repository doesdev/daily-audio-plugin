# Kit Room

Kit Room is a reverb on its own. It is the room every Daily Audio Plugin that puts a sound in a room is built on (Stillroom's), with nothing put in front of it and nothing after: the same room, set by the room's own settings. It is free, and it stays free.

What it lets you set that most free reverbs do not is how long the room rings at each of up to ten pitches, in seconds, and where those pitches are. A real room does not ring as long at the top as in the bass, and what makes one room dark and another bright is mostly that. Here it is five numbers to begin with, and a picture of them.

![The editor at its defaults](images/editor.png)

## Getting started

Put Kit Room on a track and bring **Mix** down until the sound sits in the room rather than behind it, about 30%. On a send, leave Mix at 100%, where it opens, so that only the room comes back.

Then set how long it rings. The five numbers at the left of the sheet are the time, in seconds, for the room to fall 60 dB at the pitch over each: 63 Hz, 250 Hz, 1 kHz, 4 kHz and 16 kHz to begin with. Drag one, or drag its dot on the glass.

The settings stand under eight tabs: **Time**, **Pitch**, **Width** and **Shape** for the dots on the line, **Room** for what the room is made of, **Place** for its walls and where you are in it, **Sides** for how wide it is, and **Dynamics** for a room that comes up slowly or makes way for the sound. Mix and Output are beside them whichever is open.

### The picture

The dark glass shows how long each pitch rings. Pitch runs along the bottom, from 20 Hz to 20 kHz, and seconds up the side, to 30. The line is where the room has fallen 60 dB: high where a pitch rings long, low where it dies soon. Each dot on it is a time at a pitch: five to begin with, and up to ten. Between two dots the room's time runs smoothly from one to the other. The line is what the room's own filters come to as they are set, and is not measured as you play. A dot that stands off it is a time the room cannot quite meet: it is out by as far as the dot is from the line.

Under the line is the sound in the room as it is now, measured, before the equaliser after it. Each pitch stands as tall as the seconds it has left to ring. A pitch as loud as the loud ones of a mix reaches the line, and a quieter one stands lower. When you stop playing, each sinks as it dies and reaches the ground after about the time the line says. So you see which notes build up, and which ones are still there when the next comes.

Drag a dot up or down to set that time, and across to move it to another pitch. Turn the wheel over a dot for how far it reaches: one with a width of its own has a bar through it that long. Right-click a dot for its shape: **Bell**, **Notch** or **Shelf**. The bar through a notch or a shelf has an end to it at each side, since those keep to their width. Double-click a dot to put its time, its pitch, its width and its shape back to their defaults.

Double-click anywhere else over the room to add a dot at that pitch. It is put on the line as it stands, so nothing changes until you drag it. Right-click a dot and choose **Take it away** to be rid of it, or right-click the glass between dots for **Add a dot here**. There can be ten, and there is always one. Where two dots are too near for another between them, or all ten are in use, a double-click does nothing. Taking away or adding is one step to undo.

Dots can stand as close as a quarter tone. **Dots may stand close**, in the same menu, is ticked in a new room. Untick it to keep a third of an octave between them. In a project from before version 0.16 it is not ticked, and that project's dots stand where they did: tick it to drag two closer. None of them moves for being let.

![Two notches a whole tone apart in the bass, under Shape](images/close.png)

![The menu of the glass between two dots](images/close-menu.png)

![Eight dots: three added to the five, and their times in two rows](images/added.png)

It can all be done by key too. Press Tab until a dot has a ring round it. The arrows move that dot, up and down for its time and left and right for its pitch, finely with Shift. Ctrl with an arrow goes to the next dot. Enter adds one beside it, and Delete takes it away.

![A dot added by key, with the ring round it](images/by-key.png)

![The dots moved, with a narrow dip in the middle, and the second pitch being dragged](images/moved.png)

While there is a **Predelay** the room stands off the ground. The dashed line at the bottom is the sound going in, the room begins over it, and the empty gap between them is the wait, higher the longer it is. Drag anywhere under the room, up or down, to set it; a double-click there puts it back to none. The seconds up the side are counted from where the room begins.

![A predelay of 70 ms: the room begins off the ground, over the sound going in](images/predelay.png)

![A long, dark room: the bass rings five seconds and the top half of one](images/dark.png)

While **Place** is the tab that is open, the glass is the room seen from above instead: its walls, the sound as two dots, one for each side of it, and you as a ring. The dashed lines are the sound coming straight to you, and the others are the way each wall sends it on, brighter the louder it comes. Drag the sound for how far off it is, drag a wall for the size of the room, and turn the wheel for how loud the walls are. A double-click puts what is under it back to its default. Along the foot are the room's length and width, how long after the sound the first wall is heard, and a scale. Only walls the sound meets once are drawn; you hear the floor, the ceiling, and ways by two and three walls as well.

![The room from above: a fan, the sound at its narrow end](images/place.png)

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![The 4 kHz time being dragged: its dot and its pitch turn purple](images/held.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass (**Bypass** in a host's list). Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Kit Room\Presets`. Kit Room comes with thirty-five. Most are clean rooms with no walls, from Close, in a small room to A stone church and A cloud to play under, with some made for one thing: A hall behind the voice, A bass that stays put, A still room for a piano, No boom, no hiss. Eight are of another style, such as A sheet of steel and An old box, dark and grainy. Eight have walls, such as A wooden room, A tiled room, and A fan with you at the back. Eight use Thickness, such as Thick, behind a voice and Air round a voice. And three use Swell: A hall that opens out, Stays, then stops, and Eighties, a hall that holds.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### The times

**Bass time**, **Low mid time**, **Middle time**, **High mid time** and **Top time** are each how long the room rings at one pitch: the seconds it takes to fall 60 dB there, from 0.10 to 30.00, in hundredths. Under the Time tab each is named by the pitch it stands at. They open at 2.60, 2.20, 2.00, 1.60 and 0.80 s, which is a hall: the bass rings longest and the top dies first, as it does in air.

All of them alike is a room that rings the same at every pitch, which no real room does and which sounds bright and a little metallic. The top two shorter than the rest is a dark room. The top two longer is nothing that was ever built.

![A small bright room: every pitch about half a second](images/small.png)

**Bass pitch**, **Low mid pitch**, **Middle pitch**, **High mid pitch** and **Top pitch**, under Pitch, are where those five stand, from 20 Hz to 20 kHz. They open two octaves apart, at 63 Hz, 250 Hz, 1 kHz, 4 kHz and 16 kHz. They keep their order and at least a quarter tone between them, or a third of an octave with **Close points** off, which is **Dots may stand close** on the glass by the name your host has for it: set two closer than that and the room moves them apart. Below the lowest and above the highest the room rings about as long as it does there.

A dot you add has a time, a pitch and a width of its own: **Time 6**, **Time 7**, **Time 8**, **Time 9** and **Time 10**, **Pitch 6**, **Pitch 7**, **Pitch 8**, **Pitch 9** and **Pitch 10**, **Width 6**, **Width 7**, **Width 8**, **Width 9** and **Width 10**. They open at 2.39, 2.10, 1.78, 1.07 and 2.60 s, and 125 Hz, 500 Hz, 2 kHz, 8 kHz and 32 Hz, though one added on the glass takes its time and its pitch from where you add it. The sheet has them in order of pitch among the others. With more than five dots the numbers stand in two rows. For your host each of the ten has a setting that says whether it is in use: **Bass point**, **Low mid point**, **Middle point**, **High mid point** and **Top point**, which open on, and **Point 6**, **Point 7**, **Point 8**, **Point 9** and **Point 10**, which open off. Once a dot has been added or taken away they no longer keep the order of their names: they go by pitch, and can be dragged only as far as the ones beside them.

![The same eight under Pitch, one of the added ones being moved](images/added-pitch.png)

**Bass width**, **Low mid width**, **Middle width**, **High mid width** and **Top width**, under Width, are how far each one reaches, from a quarter of an octave to four. On **Auto**, where they open, the time runs straight from one dot to the next. With a width of its own a dot is a dip or a ring round its pitch, and the line goes straight from the dot before it to the one after. Narrow takes out one boom that a room makes too much of; wide is a gentle hill. One that stands close to another reaches less far than you ask, so that both can be met. Two close together with very different times are met best when each has a width or a **Notch** of its own: on Auto, a quarter tone apart, a time twice the other comes out about a fifth short.

![A dip most of an octave wide at 1 kHz, under Width](images/width.png)

**Bass shape**, **Low mid shape**, **Middle shape**, **High mid shape** and **Top shape**, under Shape, and **Shape 6**, **Shape 7**, **Shape 8**, **Shape 9** and **Shape 10** for the dots you add, are how each stands off the line. They open on **Bell**.

- **Bell** is rounded, and the deeper it goes the wider it is heard.
- **Notch** keeps to its width however deep it goes. It is for one pitch that a room rings at: pull it down there, and the pitches beside it ring on as they did. Pull it up, and that pitch alone rings on. With its width on Auto it is half an octave wide.
- **Shelf** rings for one time across its whole width, with a step at each side: a middle that is short between a long bottom and a long top, say. With its width on Auto it is two octaves wide. One that is both narrow and very short beside what is round it is more than its filters can do, and is rounded as a bell is.

![A notch at 95 Hz and a shelf at 1 kHz, under Shape](images/shapes.png)

![The shelf being pulled down by its time](images/shapes-held.png)

The room meets the time you ask at each dot, even ten times as long at one as at the next where there is room between them. Two times further apart than that (a tenth of a second beside thirty), or many dots close together with times far apart, are more than its filters can do, and it then gives the nearest it can: the long one shorter than asked.

### The room

These are under Room, but for Freeze.

**Style** is what the room is made of. Whichever it is, it rings for the times you set. A change of style lets the old room go and brings the new one in, in a twentieth of a second.

- **Clean**, where it opens, is a room with nothing of its own but its times.
- **Plate** is a sheet of steel, two metres by one, hung up and driven by the sound. It is dense from the first moment, with no echoes to be told apart, and the top of a sound gets across it before the bottom does, so a hit has a soft chirp at its front. It suits a voice or a snare that is to be thick and near rather than in a place.
- **Seventies** is an early digital box: nothing over about 10 kHz, a grain under the sound that comes and goes with it, few echoes to begin with, and everything in it on the move. The picture has no sound drawn over 10 kHz, and a dot up there does nothing.
- **Eighties** is a later one, held to recordings of a real studio unit: all of its top, no grain, and few enough echoes that you can hear them apart for the first tenth of a second or more, which leaves room round a voice. With Wander up to about 50% it hardly moves, as the real one's halls and plates did not. From there up it swings wide and slowly, so that at 90% a held chord turns as it rings.

How far the last two move is set by Wander: at 0% they are still.

![Seventies: nothing over 10 kHz](images/seventies.png)

**Predelay**, from 0 to 250 ms, is how long after the sound the room begins. A short gap, 20 to 60 ms, lets a word or a hit be heard clear of its own room, which then sounds further behind it; past about 100 ms it is heard as an echo that turns into a room. It moves only the room: the sound itself, in the Mix, is never late, and the times still count from where the room begins. It can be moved while something plays, with no click and no slide in pitch. While Freeze is on nothing waits in it to come in afterwards. It opens at 0, where the room begins at once.

**Wander**, from 0 to 100%, is how far some of the room's lines drift in length, slowly. It keeps a long tail from settling on any one pitch and ringing there. At 0% nothing moves, which is cleanest on a piano or anything else whose pitch must not waver. It opens at 50%.

**Thickness**, from -100 to 100%, makes the room fuller or airier. It opens at 0, in the middle, where nothing is done.

Turned up, two things are done to what goes into the room. Its level is evened: the quiet end of a phrase is turned up and a hard hit down, by up to 12 dB either way, so more of what you play is still ringing. And the evened sound is bent a little, which adds overtones and fills in between the notes, as much on a quiet take as on a loud one. Up to about 40% it is heard as weight; toward 100% a snare swells and a voice is held up by its own room. A sound at mix level, about -18 dB, keeps its loudness, a quieter one brings up more room and a louder one less. Hiss is left where it is.

Turned down, the room has fewer echoes. It is usually smooth from its first moment, so many echoes that none is heard by itself. At -50% some stand out over the rest, and at -100% you can hear them apart for the first tenth or two of a second, longer where the room is large or rings long, before they run together into the same smooth tail. A voice sits in it with more space round each word; a snare leaves a scatter of taps behind it. The room is as loud as it was, rings as long, and holds its pitches as evenly.

Either way it does nothing to a room that is frozen, and the sound itself, in the Mix, is never touched.

![Thickness, under Room](images/thickness.png)

![Turned down, for a room with fewer echoes](images/airy.png)

**Freeze**, at the foot, holds what is in the room for as long as it is on. Nothing dies away and nothing new goes in. The line on the glass turns dashed and the sound under it stays as tall as it was, since nothing in it is dying. Turn it off and the room rings out from where it was.

![Frozen: the room holds what it had](images/frozen.png)

### The place

These are under Place, and the glass shows them from above.

**Shape** is the plan of the room its first reflections come from. Those are what tell you where you are, before the rest has run together: how soon each wall answers, how loud, and from which side. **None**, where it opens, has no walls, and is the room as it always was. **Box** is a plain room. **Long** is long, narrow and tall, as an old concert hall is, with its strongest answers from the sides. **Fan** is narrow where the sound is and wide behind you. **Round** is ten walls in a ring, which send the sound back together. **Passage** is hardly wider than you are, and very long. What the walls take of the sound follows the five times, so a room that rings short at the top has walls that are dull.

**Walls**, from -24 to +12 dB, is how loud those reflections are. At 0 dB, where it opens, they are as loud against the sound as they would be there. While Shape is None it does nothing, unless the room begins with a recorded one's own echoes: then it is how loud those are.

**Size**, from 25 to 200%, is how big the room is. Bigger, and its echoes are further apart and slower to gather into a tail: the sound takes longer to arrive and longer to become smooth. Its walls stand further off by as much. Size does not change how long the room rings; the five times do that.

**Distance**, from 0 to 100%, is how far off the sound is. Near, its first echoes are heard clearly and the room after them is low, as it is when someone stands close to you in a big room. At 100%, where it opens, there is the room alone, with its walls if it has a Shape. The sound itself is still set by Mix.

![Distance being dragged in a long, tall room: the sound and its way to you turn purple](images/place-held.png)

![A passage](images/passage.png)

### The sides

These are under Sides. They are about how unlike the room is on the left and on the right, which is what makes it wide; the Width tab is something else, how much of the line each dot moves.

**Stereo width**, shown as Width, from 0 to 100%, is how wide the whole room is. At 100%, where it opens, the two sides have next to nothing in common. At 0% it is all in the middle, and as loud as it was.

**Lows width**, shown as Lows, from 0 to 100%, is how much of that width the lows have. At 100%, where it opens, they are as wide as the rest. At 0% they are in the middle: the bass of the room stays put, and holds together on one speaker or a big system, while the rest of it is as wide as before. Two microphones near each other hear any room that way.

**Lows under**, from 40 to 2000 Hz, is the pitch those lows are under. It is half way from the one width to the other there. While Lows width is at 100% it does nothing.

The sound itself is as wide as it came: these are the room's alone.

![Sides: the room's lows in the middle under 320 Hz](images/sides.png)

![The same on the light sheet](images/sides-light.png)

### A recorded room

An **impulse response** is a recording of a room answering a click: a balloon, a clap board, or a slow sweep made into a click afterwards. Drop one on the window, or press **Match a room** at the foot of the sheet and choose it. Kit Room listens to it for a few seconds, off to one side, while the sound goes on playing, and then begins as that room does and rings on as it did. It is all one step: undo takes it all back.

![Matched to a recorded room: the five dots where its times turn, and what was heard of it dotted behind them](images/captured.png)

**The first echoes are the recording's own.** What came back in up to the first fifth of a second is what tells you which room you are in, so that part is played as it was recorded, left and right. This room gathers under it and takes over as it fades. Under Place the glass shows it in place of the walls: a line for each thousandth of a second, as high as it is loud. Drag up or down, or turn the wheel, for how loud it is, which is **Walls** by another name.

![The recording's own first echoes, under Place](images/captured-echoes.png)

What follows is this room, and every setting of it is yours to move: how long it rings and at which pitches, **Size**, **Distance**, how wide it is, the ducking, Freeze. It is set as wide as the recording was, and as narrow in its lows. The echoes stay as they were recorded whatever you do to the rest. The tone of the recording comes with them, so the equaliser after the room is as you left it. Predelay goes to 0, since the echoes keep their own timing; turn it up and all of it waits. Choose a **Shape** other than None and its walls are heard instead of the echoes.

**By settings alone**, in the same list, has nothing of the recording in it. It sets the times, the width, **Size**, **Distance**, **Predelay**, nearly always a **Shape** with its **Walls**, often very quiet, since they are what lets it begin as soon as the recording does, and up to eight bands in the equaliser after the room for its tone, in place of any you had there. It is a room like that one and further from it than with its echoes, and all of it moves together when you change the size. Go from the one to the other as you like: each is one step to undo.

![The tone of that room by settings alone, as bands after it](images/captured-tone.png)

With its own echoes **Style** goes to Clean. By settings alone it goes to Plate if what you gave it is a recording of one, and to Clean if not; a plate with hiss ahead of it can be missed, and then Style is yours to choose. Either way there are five dots again, each a Bell with its width on Auto; add more where you want them. Mix and the equaliser before the room stay as you left them, and so does a setting you have locked.

The dotted line on the glass is how long each pitch of the recording rang. It has a gap where the recording's own noise hid it. Over it is how much of the recording is played, how far off your room's times are from those, as an average over every pitch, and by settings alone how much later it begins if it could not begin as soon.

It is not the recording from end to end. After the first moments the room is this one. Its width follows the recording's with one turn, from the lows to the rest, and a recording whose width turns more often than that is met as near as one turn allows. The five dots it is given cannot follow every turn it takes. To have the whole recording and nothing else, a convolution reverb is the thing.

**What a song keeps.** Those first echoes, a fifth of a second at most, are saved in your project, so it opens the same on another computer without the file. Nothing else of the recording is kept, and none of it is sent anywhere. The last four rooms you matched are kept, so that undo, and A and B, have the echoes they had. **Recorded echoes** is the setting that says which of the four is played, 1 to 4, or Off; your host has it in its list. A preset you save takes with it the one it plays. If you share a preset or a project, that piece of the recording goes with it, so mind whose it is.

Once a room has been matched the button has its name, and offers another recording, the two ways to match it, and **Let it go**, which takes the echoes and the dotted line away and leaves the rest.

The first thirty seconds of a file are listened to. WAV, AIFF, FLAC, MP3, Ogg and M4A are read. Music, hiss, and a sweep nobody has made into an impulse response do not die away as a room does: they are turned down, the glass says why, and nothing moves.

### Dynamics

**Swell**, from 0 to 500 ms, is how long the room takes to come up and hold before it dies away: about half of it to come up and half to hold. At 0, where it opens, the room is at its fullest almost at once, as a small room or a plate is. A large hall comes up gradually, so 100 to 250 ms makes a place sound bigger while the music goes on, with no longer a tail after it. It is not a predelay: the room begins at once and grows. With the times set short, a third of a second or so, you hear the swell by itself: the room stays behind a snare for as long as you set, and then it stops. The room is as loud in all as it was, and it falls in the times you set once the hold is over. While Freeze is on nothing waits in it to come in afterwards.

![Swell, under Dynamics](images/swell.png)

The other three are for a room that makes way for the sound that made it. They go by how the sound itself rises and falls and not by a level you have to set, so a quiet take is treated as a loud one is.

**Duck**, from 0 to 24 dB, is how far the room is turned down while the sound is there. A voice stands clear in front of a long room, and the room comes up in the gaps between the words. At 0, where it opens, the room is left alone.

**Back in**, from 20 to 2000 ms, is how long the room takes to come back up once the sound stops. Short and it swells in every gap; long and it comes up only at the end of a line. It does nothing while Duck is at 0.

**Gate**, up to 2000 ms, shuts the room that long after the sound stops, however long it would have rung. Short, on a drum, is a big room that stops dead. It opens at **Off**. While Freeze is on the room is held open whatever the gate says.

![Ducking: the room 9 dB down under the sound, and shut 300 ms after it](images/ducking.png)

### The equalisers

Two equalisers stand either side of the room. **Before the room** shapes what goes into it: keep the bass out and the room does not boom; keep the top out and it does not hiss. **After the room** shapes what comes out of it. Neither touches the sound itself: with Mix part way, the dry sound is as it came.

![The equaliser after the room](images/eq-after.png)

Press either name on the glass and that equaliser takes the picture and the sheet. Press it again, or **Done**, to go back to the room.

The picture is the curve: pitch along the bottom, dB up the side, and a dot for each band. Behind it, as dim columns, is the sound coming out of this equaliser, and the dash across each column is how loud that pitch was going in: a dash standing clear over its column is what the bands took away, and one under the top is what they added. **Before the equaliser**, in Settings under Look, puts the dashes away. Double-click the glass to add a band where you click: at the very bottom it is a low cut, at the very top a high cut, and a bell anywhere between. Drag a dot to move its band's pitch and gain; hold Shift for a tenth of the speed and Ctrl to keep the pitch. The wheel over a dot is its width. Right-click a dot for its shape, or to take the band away. A double-click on a dot puts its gain back to nothing.

On the sheet, the arrows step through the bands, lowest first, and the pill between them lists every band to choose from. The plus adds a band and the bin takes the chosen one away. Each equaliser has up to eight.

**Auto gain**, beside the names on the glass while an equaliser is open, takes back what its bands add or take away, and says how many dB that is. It is worked out from the bands as they are set, for a sound with as much at each pitch as music has on average, so it is there as soon as you move a band and stays put while the song plays. Cut the lows from what goes into the room and the room stays about as loud. Each of the two has its own, it starts off, and it turns only what goes into the room or what comes out of it: the dry sound is never touched. While you listen to one band alone it stands aside.

The mark at a corner of the equaliser's picture gives the picture the whole window: the sheet keeps the band's row, with its numbers small in a line under it. Press it again, or Escape, to come back.

![The equaliser's picture as large as the window](images/eq-full.png)

The power button beside the part switches the chosen band off and keeps it: it stays on the glass as a ring, with its numbers, and the curve is the sound without it. Alt and a click on a dot is the same switch, and every band has its own in the list. The bin is different: it takes the band away.

The headphones listen to the chosen band alone. What is heard is the sound round the band's pitch, as wide as the band, after every band has changed it, so what the other bands do there is heard too; a shelf or a cut is heard on the side of its pitch it works on, and a band on one part of the sound plays that part alone. The glass goes dark but for what is heard. Drag the dot across to sweep, choose another band to hear that one, and press the button again, or Escape, to stop. Listening is never saved and never in a render: a project cannot come back playing one band. Listening to a band before the room, what goes into the room is that band alone.

A click on the headphones stays; hold them and it lasts as long as they are held. While it lasts the foot offers which is heard: the sound round the band, or what it changes, which is only what the band adds or takes away, with every other band still in it. A band that is off changes nothing, and is silence.

![The equaliser before the room, in the light theme](images/eq-before.png)

A band has a **Shape**: Bell, Low shelf, High shelf, Low cut, High cut, Notch, Band pass, Tilt or All pass. Its numbers follow its shape. A bell has a **Frequency**, a **Gain** and a **Width** (its Q: higher is narrower). A shelf or a tilt has a Frequency, a Gain and a **Slope** of 6 to 12 dB an octave. A cut has a Frequency, a Slope of 6 to 96 dB an octave and a **Ring**, which is how much it lifts at its corner: 0.71 is flat. A **Slope** is any whole number of dB an octave: drag it to go by sixes, hold Shift to go by ones, or type it.

The pill at the right of the row is the part of the sound the band works on: **Both** sides alike, the **Left** or the **Right** alone, the **Mid** (what the two sides share) or the **Side** (what differs between them). A low cut on the sides alone keeps a room's bass in the middle.

**Follows level**, at the foot, makes a bell, a shelf or a tilt move its gain with how loud the sound is where the band listens, and the row gains a second view, **Level**. There, **Threshold** is the level where the gain starts to move, **Range** how far it moves at most and which way, **Reach** how far past the threshold the level is when it has moved all of that, and **Attack** and **Release** how fast it goes and comes back. A mark on Threshold's line is how loud what the band hears is now. The small button beside the name finds a threshold for you: press it while the song plays, and after six seconds Threshold is where the loudest of what the band hears moves it all the way and the usual level does not move it. Press it again to have it sooner. Moves when is **Over**, which moves it as the level rises past the threshold, or **Under**, as it falls below. Whole sound, which a host lists as **Against the whole sound**, takes the level against everything else, so a loud take and a quiet one are treated alike. On the picture, a faint line is where the band was set, a dotted one where it goes at most, and the curve is where it is now.

A host lists every band's settings by name, for automation. Before the room:

- **Before, band 1**, **Before, band 1 shape**, **Before, band 1 frequency**, **Before, band 1 gain**, **Before, band 1 width**, **Before, band 1 slope**, **Before, band 1 part**, **Before, band 1 follows level**, **Before, band 1 threshold**, **Before, band 1 range**, **Before, band 1 reach**, **Before, band 1 attack**, **Before, band 1 release**, **Before, band 1 over or under**, **Before, band 1 against the whole sound**, **Before, band 1 key**, **Before, band 1 bypass**.
- **Before, band 2**, **Before, band 2 shape**, **Before, band 2 frequency**, **Before, band 2 gain**, **Before, band 2 width**, **Before, band 2 slope**, **Before, band 2 part**, **Before, band 2 follows level**, **Before, band 2 threshold**, **Before, band 2 range**, **Before, band 2 reach**, **Before, band 2 attack**, **Before, band 2 release**, **Before, band 2 over or under**, **Before, band 2 against the whole sound**, **Before, band 2 key**, **Before, band 2 bypass**.
- **Before, band 3**, **Before, band 3 shape**, **Before, band 3 frequency**, **Before, band 3 gain**, **Before, band 3 width**, **Before, band 3 slope**, **Before, band 3 part**, **Before, band 3 follows level**, **Before, band 3 threshold**, **Before, band 3 range**, **Before, band 3 reach**, **Before, band 3 attack**, **Before, band 3 release**, **Before, band 3 over or under**, **Before, band 3 against the whole sound**, **Before, band 3 key**, **Before, band 3 bypass**.
- **Before, band 4**, **Before, band 4 shape**, **Before, band 4 frequency**, **Before, band 4 gain**, **Before, band 4 width**, **Before, band 4 slope**, **Before, band 4 part**, **Before, band 4 follows level**, **Before, band 4 threshold**, **Before, band 4 range**, **Before, band 4 reach**, **Before, band 4 attack**, **Before, band 4 release**, **Before, band 4 over or under**, **Before, band 4 against the whole sound**, **Before, band 4 key**, **Before, band 4 bypass**.
- **Before, band 5**, **Before, band 5 shape**, **Before, band 5 frequency**, **Before, band 5 gain**, **Before, band 5 width**, **Before, band 5 slope**, **Before, band 5 part**, **Before, band 5 follows level**, **Before, band 5 threshold**, **Before, band 5 range**, **Before, band 5 reach**, **Before, band 5 attack**, **Before, band 5 release**, **Before, band 5 over or under**, **Before, band 5 against the whole sound**, **Before, band 5 key**, **Before, band 5 bypass**.
- **Before, band 6**, **Before, band 6 shape**, **Before, band 6 frequency**, **Before, band 6 gain**, **Before, band 6 width**, **Before, band 6 slope**, **Before, band 6 part**, **Before, band 6 follows level**, **Before, band 6 threshold**, **Before, band 6 range**, **Before, band 6 reach**, **Before, band 6 attack**, **Before, band 6 release**, **Before, band 6 over or under**, **Before, band 6 against the whole sound**, **Before, band 6 key**, **Before, band 6 bypass**.
- **Before, band 7**, **Before, band 7 shape**, **Before, band 7 frequency**, **Before, band 7 gain**, **Before, band 7 width**, **Before, band 7 slope**, **Before, band 7 part**, **Before, band 7 follows level**, **Before, band 7 threshold**, **Before, band 7 range**, **Before, band 7 reach**, **Before, band 7 attack**, **Before, band 7 release**, **Before, band 7 over or under**, **Before, band 7 against the whole sound**, **Before, band 7 key**, **Before, band 7 bypass**.
- **Before, band 8**, **Before, band 8 shape**, **Before, band 8 frequency**, **Before, band 8 gain**, **Before, band 8 width**, **Before, band 8 slope**, **Before, band 8 part**, **Before, band 8 follows level**, **Before, band 8 threshold**, **Before, band 8 range**, **Before, band 8 reach**, **Before, band 8 attack**, **Before, band 8 release**, **Before, band 8 over or under**, **Before, band 8 against the whole sound**, **Before, band 8 key**, **Before, band 8 bypass**.
- **Before, auto gain**.

And after it:

- **After, band 1**, **After, band 1 shape**, **After, band 1 frequency**, **After, band 1 gain**, **After, band 1 width**, **After, band 1 slope**, **After, band 1 part**, **After, band 1 follows level**, **After, band 1 threshold**, **After, band 1 range**, **After, band 1 reach**, **After, band 1 attack**, **After, band 1 release**, **After, band 1 over or under**, **After, band 1 against the whole sound**, **After, band 1 key**, **After, band 1 bypass**.
- **After, band 2**, **After, band 2 shape**, **After, band 2 frequency**, **After, band 2 gain**, **After, band 2 width**, **After, band 2 slope**, **After, band 2 part**, **After, band 2 follows level**, **After, band 2 threshold**, **After, band 2 range**, **After, band 2 reach**, **After, band 2 attack**, **After, band 2 release**, **After, band 2 over or under**, **After, band 2 against the whole sound**, **After, band 2 key**, **After, band 2 bypass**.
- **After, band 3**, **After, band 3 shape**, **After, band 3 frequency**, **After, band 3 gain**, **After, band 3 width**, **After, band 3 slope**, **After, band 3 part**, **After, band 3 follows level**, **After, band 3 threshold**, **After, band 3 range**, **After, band 3 reach**, **After, band 3 attack**, **After, band 3 release**, **After, band 3 over or under**, **After, band 3 against the whole sound**, **After, band 3 key**, **After, band 3 bypass**.
- **After, band 4**, **After, band 4 shape**, **After, band 4 frequency**, **After, band 4 gain**, **After, band 4 width**, **After, band 4 slope**, **After, band 4 part**, **After, band 4 follows level**, **After, band 4 threshold**, **After, band 4 range**, **After, band 4 reach**, **After, band 4 attack**, **After, band 4 release**, **After, band 4 over or under**, **After, band 4 against the whole sound**, **After, band 4 key**, **After, band 4 bypass**.
- **After, band 5**, **After, band 5 shape**, **After, band 5 frequency**, **After, band 5 gain**, **After, band 5 width**, **After, band 5 slope**, **After, band 5 part**, **After, band 5 follows level**, **After, band 5 threshold**, **After, band 5 range**, **After, band 5 reach**, **After, band 5 attack**, **After, band 5 release**, **After, band 5 over or under**, **After, band 5 against the whole sound**, **After, band 5 key**, **After, band 5 bypass**.
- **After, band 6**, **After, band 6 shape**, **After, band 6 frequency**, **After, band 6 gain**, **After, band 6 width**, **After, band 6 slope**, **After, band 6 part**, **After, band 6 follows level**, **After, band 6 threshold**, **After, band 6 range**, **After, band 6 reach**, **After, band 6 attack**, **After, band 6 release**, **After, band 6 over or under**, **After, band 6 against the whole sound**, **After, band 6 key**, **After, band 6 bypass**.
- **After, band 7**, **After, band 7 shape**, **After, band 7 frequency**, **After, band 7 gain**, **After, band 7 width**, **After, band 7 slope**, **After, band 7 part**, **After, band 7 follows level**, **After, band 7 threshold**, **After, band 7 range**, **After, band 7 reach**, **After, band 7 attack**, **After, band 7 release**, **After, band 7 over or under**, **After, band 7 against the whole sound**, **After, band 7 key**, **After, band 7 bypass**.
- **After, band 8**, **After, band 8 shape**, **After, band 8 frequency**, **After, band 8 gain**, **After, band 8 width**, **After, band 8 slope**, **After, band 8 part**, **After, band 8 follows level**, **After, band 8 threshold**, **After, band 8 range**, **After, band 8 reach**, **After, band 8 attack**, **After, band 8 release**, **After, band 8 over or under**, **After, band 8 against the whole sound**, **After, band 8 key**, **After, band 8 bypass**.
- **After, auto gain**.

A band a host switches on appears on the picture; the bands are counted there from the lowest pitch up, not by these numbers.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Kit Room changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Output

**Mix** blends the room with the sound that came in, from 0 to 100%.

**Output** is the level after everything else, from -24 to +24 dB.

The two meters at the left of the glass are the level coming **In** and the level going **Out**.

**Match**, beside the bypass at the top, holds what goes out at the loudness of what came in, so adding the room does not make the track louder. It follows slowly, over about a second, so it never pumps. Output is still yours on top of it.

### When rendering, and When playing

**When rendering**, in Settings (the button with two sliders), is what an export to a file gets. **Best**, where it starts, runs the room at your session's own rate whatever it is, whatever that costs, since nobody is waiting on a render in time. **As playing** renders just what you hear while playing, which over 64 kHz runs the room at half or a quarter of the rate to save the processor. At 44.1 and 48 kHz the two are the same but for the bend in Thickness, which Best runs at 16 times the rate.

**Oversampling** is for that bend too, while playing. **Auto**, where it rests, uses what the sound needs at that moment. With Thickness at 0 nothing is bent and it does nothing. **Filters**, beside it, is for playing through Kit Room live: **Least delay** makes it 5 samples late where **In step**, where it rests, makes it 39. What that turns in phase goes into a room, where it is not heard.

**When playing**, beside it, is what you hear while playing. **Light**, where it starts, is Kit Room made cheap as above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: it runs the room at your session's own rate over 64 kHz. On the machine it was measured on that takes 2% of a core at 96 kHz, where Light takes 1.5%, and 5% at 192 kHz, where Light takes a little over 2%. It is 26 samples later, and your host is told. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default**, under them, makes them all where every new Kit Room starts.

### Left and right

The room is one stereo room: what goes in on the left is heard on both sides, as in a real one, and the two sides of its tail are unlike. Kit Room never splits the sound into middle and sides.

Kit Room is 39 samples late while playing, 0.8 ms at 48 kHz, whatever Thickness is at: 5 with Filters at Least delay, and 65 in a render at Best. A Mix set by band adds more. Your host is told, and lines it up. Kit Room also tells your host how long it rings, Predelay included, so a render does not cut the tail short. At sample rates over 64 kHz it runs the room at half or a quarter of your session's rate while playing, to save the processor, and at the session's own rate in a render to a file and with When playing at As rendered, where nothing over 24 kHz is left out.

## Troubleshooting

**The sound is all room.** Mix opens at 100%, for a send. On a track, bring it down.

**The room smears the words.** Give it a Predelay of 20 to 60 ms, or bring the times down.

**The room is heard as an echo.** Predelay is long. Bring it down under about 60 ms.

**A long tail rings at one note.** Turn Wander up.

**A piano wavers in the tail.** Turn Wander down.

**Nothing new goes into the room.** Freeze is on.

**A time does not ring as long as its number says.** Its neighbour is set far shorter. The room gives the nearest it can; bring the two closer.

**The tail is cut off at the end of a render.** Kit Room tells the host how long it rings, but some hosts ask only when playback starts. Stop and start again after changing the times.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kit Room, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kit Room from the list. Picking it there also works on its own: Kit Room is then switched on for you.

What you hear from Kit Room is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Kit Room makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kit Room". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Kit Room's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit Room start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit Room alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit Room's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit Room stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kit Room in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit Room starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit Room alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit Room's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit Room needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
