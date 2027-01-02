# Stillroom

Stillroom is a reverb whose room grows while the note holds still. It listens to the pitch of what is played or sung, and while one note holds its pitch the room grows longer, from a short room toward a long one. The moment the pitch moves (a run, a new note, a slide) the room shortens again. So a held note blooms into a long hall and a fast passage stays clear in a small room, from one take, without riding a fader.

![The editor at its defaults](images/editor.png)

## Getting started

Put Stillroom on a voice, a lead line, a solo instrument: one note at a time is what it listens to. It starts all room and no dry sound, as a reverb on a send is. On the track itself, set **Mix** to about 30%, or pick one of the presets, which do.

Sing or play a run and then hold a note. The run stays in a room as short as **Moving**; the held note grows its room toward **Held** over **Settle**, and the next note brings it back over **Let go**. **Steady** is how far the pitch may waver and still count as held.

### The picture

The dark glass shows the last four seconds.

The dashed line in the upper part is the note: it climbs and falls with the pitch, and has gaps where there is no note. Behind it, in columns, is the room it was given: each column as tall as the room was long at that moment, on a scale from 0.2 seconds at the foot to a minute at the top. Two rules cross the glass at **Moving** and **Held**, with their values at the right. While a run plays the columns stay near Moving; while a note holds they climb toward Held, and a new note cuts them back. Round a note that has held half way, two thin lines show the band **Steady** lets it waver in. At the top left is how long the room is now.

With no sound playing, the glass draws the same for a phrase made up to show what the settings do: a run up a scale, a held note with vibrato coming in, and a rest. Change a setting and the phrase is worked out again.

![Settle long and Let go slow: the room takes three seconds to grow](images/settle.png)

At the left of the glass, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back.

The glass is also a control: drag it across for Settle and up for Held. Double-click it to put both back.

### Setting things

The settings are on two tabs. **Stillness** has how the room follows the note, and the Mix; **Room** has the room itself and the Output. Each tab's small chart shows where its settings stand.

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and what it shapes on the glass turns purple with it.

![Held being dragged: its rule and the room turn purple](images/held.png)

![Steady being dragged, in the light theme: the band round the held note](images/steady.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. The foot of the sheet says what the control under the pointer does.

Right-click a number for its menu: type a value, return to the default, copy, paste, lock it so a preset leaves it alone, or learn a controller for it. With a number selected you can also start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**, the plugin's bypass. Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Stillroom\Presets`. Stillroom comes with five: Voice: runs dry, long notes bloom; Lead line halo; Held notes hang in the air; Send: rests bloom too; and A pad follows the singer.

At the top right, the arrows undo and redo (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings. The stacked bars step through three densities, the split disc switches theme, the two sliders open the settings, and the question mark turns help on.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Stillness

**Moving** is how long the room rings while the pitch is moving, from 0.2 to 10 seconds: the time to fall 60 dB in the middle of the range. A run, a slide or a run of new notes keeps the room here.

**Held** is how long the room rings once a note has held still for Settle, from 0.5 to 60 seconds. Between Moving and Held the room grows evenly in ratio: half way is the length whose ratio to Moving is the same as Held's to it. Held may be shorter than Moving, and then a held note tightens the room instead.

**Settle** is how long a note must hold before the room has grown all the way to Held, from 50 ms to 4 seconds. It grows steadily over that time. A note shorter than Settle gets part of the way.

**Let go** is how quickly the room shortens again once the pitch moves, from 10 ms to 1 second: in that time it falls most of the way back toward where a new note starts. Short, and a new note snaps the room small; long, and a held note's room carries on a while into the next.

**Steady** is how far the pitch may waver and still count as held, from 5 to 300 cents (a hundred cents is a semitone). The note is measured against its own middle, which drifts slowly with it, so vibrato within Steady counts as held and so does a slow glide. Narrow, and a singer's vibrato counts as moving; wide, and small steps between notes count as held.

**In rests**, at the foot of the sheet, is what a rest does to the room, and what anything with no clear pitch does (noise, a breath, a drum): **Keep** leaves the room as it was, so the tail of a held note rings long through the rest after it; **Held** lets the room go on growing, so rests bloom too; **Moving** shortens it, so the room is long only while a note is sounding.

![In rests set to Held: the room goes on growing after the note](images/rests.png)

Stillroom listens to notes from G2 (100 Hz) to D6 (1.2 kHz): a baritone's lowest notes to a soprano's highest. A note under G2 is taken for no note, so it does what In rests says. It listens to one note at a time unless you ask for chords; until then a chord is heard as whichever note is clearest, or as no note.

Beside In rests is what Stillroom listens for, on a pill that says **One note** or **Chords** and opens two choices.

- **Hears**: **One note** is told by its pitch. **Chords** is for a guitar, a piano or a pad: the chord counts as held while most of what sounds stays where it was. A note added on top leaves it held, and the next chord lets it go, even one that shares notes with it. It takes about a tenth of a second to tell.
- **Struck again**: what a note played again on the same pitch does. **Holds on**, where it rests, takes it as the one note it was. **12 dB**, **6 dB** and **3 dB** take it as a new one when it comes that much louder than the sound had been: 12 for hard picking only, 3 for soft. The pill has a dot while one of them is chosen.

### Room

![The Room tab](images/room.png)

**Size** is how big the room is, from 25% to 200%: how far apart its echoes fall. It does not change how long the room rings.

**Dark** is how much sooner the top dies away than the middle, from 0 to 100%. At 0% the room rings as long at every pitch; at 100% the very top dies away five times as fast, and the bass rings a little longer.

**Wander** is how far the room's echoes drift, from 0 to 100%, so no one pitch rings on in a long tail.

**Pre-delay** is how long after the sound the room begins, from 0 to 200 ms. At sample rates over 64 kHz the room starts about a millisecond later than this while playing, where it runs at half or a quarter of your session's rate to save the processor. In a render to a file, and with When playing at As rendered, it runs at your session's own rate, starts within a millisecond of the pre-delay and keeps what is over 24 kHz.

### Sidechain

**Sidechain**, at the foot of the sheet, hands the listening to another track. Route that track to Stillroom's sidechain input in your host (the second input, named Sidechain), then switch it on. That track's notes now set how long the room is, and this track's own notes are not listened to. So a singer's held notes can lengthen the room on a pad. The sidechain itself is never heard and never goes into the room. With it on and nothing routed, no note is heard, and the room does what In rests says.

Nothing has to be routed for it. **Sent**, beside Sidechain in the Sidechain sheet, takes the sound of another DAP plugin: pick which one from the list. One marked "will send" is not sending yet and starts when you pick it. The bar says how late its sound arrives, or why none does. In a host's list this choice is **Sidechain source**, Routed or Sent. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Stillroom in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

![The sidechain's notes set the room](images/sidechain.png)

#### What it follows

The round button set inside the Sidechain switch opens the Sidechain sheet, which narrows down what is listened to. The button is filled whenever something there has been changed, so that is seen with the sheet shut.

- **Follows** chooses what is listened to: Input, Sidechain or Sent.
- **Of it** (a host lists it as **Part followed**) is which half of that sound is listened to: its **Middle** or its **Sides**. **Left** or **Right** is that side alone, which a host lists as **Side followed**.
- The strip runs from 20 Hz to 20 kHz, with how loud what is followed is at each pitch drawn behind it. Drag in from either end to set **Followed from** and **Followed to**: outside them less is heard the further out, by 24 dB an octave. Narrowing it is a way to listen to one part of a sound: a lead over a bass, say. Double-click the strip to put both back.
- **Bands** opens six bands of an equaliser that what is followed goes through first, for more than two edges can do: a cut as steep as a wall, or a lift or a dip at any pitch, each on both sides, the left, the right, the middle or the sides. A cut has a slope of up to 96 dB an octave, or **Wall**: with that on, all that is three semitones past it is gone, and nothing it keeps is turned down. Press the plus or double-click the glass to add one, and drag its dot. The headphones play what is followed at that band's pitch alone, by a click or for as long as they are held. Behind the curve is what is followed, before the bands and after. The sound itself does not go through them. In a host's list they are **Followed, band 1**, **Followed, band 1 shape**, **Followed, band 1 frequency**, **Followed, band 1 gain**, **Followed, band 1 width**, **Followed, band 1 slope**, **Followed, band 1 part**, **Followed, band 2**, **Followed, band 2 shape**, **Followed, band 2 frequency**, **Followed, band 2 gain**, **Followed, band 2 width**, **Followed, band 2 slope**, **Followed, band 2 part**, **Followed, band 3**, **Followed, band 3 shape**, **Followed, band 3 frequency**, **Followed, band 3 gain**, **Followed, band 3 width**, **Followed, band 3 slope**, **Followed, band 3 part**, **Followed, band 4**, **Followed, band 4 shape**, **Followed, band 4 frequency**, **Followed, band 4 gain**, **Followed, band 4 width**, **Followed, band 4 slope**, **Followed, band 4 part**, **Followed, band 5**, **Followed, band 5 shape**, **Followed, band 5 frequency**, **Followed, band 5 gain**, **Followed, band 5 width**, **Followed, band 5 slope**, **Followed, band 5 part**, **Followed, band 6**, **Followed, band 6 shape**, **Followed, band 6 frequency**, **Followed, band 6 gain**, **Followed, band 6 width**, **Followed, band 6 slope**, **Followed, band 6 part**, **Followed, band 1 wall**, **Followed, band 2 wall**, **Followed, band 3 wall**, **Followed, band 4 wall**, **Followed, band 5 wall**, **Followed, band 6 wall**.
- **Hear it** (**Hear followed** in a host) plays what is listened to in place of what Stillroom makes, for setting the rest by ear.

None of this filters the sound that goes into the room.

![The Sidechain sheet, listening from 100 Hz to 2 kHz](images/follow.png)

### The equalisers

Two equalisers stand either side of the room. **Before the room** shapes what goes into it: keep the bass out and the room does not boom; keep the top out and it does not hiss. **After the room** shapes what comes out of it. Neither touches the sound itself: with Mix part way, the dry sound is as it came, and the pitch the room follows is read from the sound itself (or the sidechain), not from what the equaliser lets into the room.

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

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the room in the middle and less of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it.

Only the room is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with three bands](images/mix-bands.png)

### Output

**Mix** blends the room with the sound that came in, from 0 to 100%. It starts at 100%, all room, as a reverb on a send is.

**Output** is the level after everything else, from -24 to +24 dB, on the Room tab.

**Bypass** passes the sound through unchanged. It is the On button at the top right and your host's own bypass for the plugin.

**Match** holds how loud it goes out to how loud it came in, so a longer room is heard as longer and not simply as louder. It works before Output, and moves over a few tenths of a second, so it never pumps.

A longer room carries more of the sound, so with nothing done a held note's minute-long room would be nearly 20 dB louder than a run's short one. Stillroom turns down what goes into a long room so that only about 4 dB of that is heard, from the shortest room to the longest: a held note blooms a little louder as well as longer.

### Left and right

The room is a stereo room: what comes in on the left and the right goes in on its own side, and the room's two sides are unlike each other, as a real room's are. The note is listened to in the middle of the sound, or as the Sidechain sheet says.

### When rendering, and When playing

**When rendering**, in Settings (the button with two sliders), is what an export to a file gets. **Best**, where it starts, runs the room at your session's own rate whatever it is, whatever that costs, since nobody is waiting on a render in time. **As playing** renders just what you hear while playing, which over 64 kHz runs the room at half or a quarter of the rate to save the processor. At 44.1 and 48 kHz the two are the same.

**When playing**, beside it, is what you hear while playing. **Light**, where it starts, is Stillroom made cheap as above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: it runs the room at your session's own rate over 64 kHz. On the machine it was measured on that takes a little under 3% of a core at 96 kHz, where Light takes 2%, and 6% at 192 kHz, where Light takes 3%. It is no later. At 44.1 and 48 kHz the two are the same. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default**, under them, makes both where every new Stillroom starts.

## Troubleshooting

**The room never grows.** The note is not holding still enough: widen **Steady**, or shorten **Settle**. A note under G2, or a chord, may not be heard as a note at all. With Sidechain on, check that a track is routed to it.

**The room grows on everything.** Narrow **Steady**, lengthen **Settle**, or set **In rests** to Moving if it is the rests that grow it.

**A held note's tail is cut short by the next note.** Lengthen **Let go**.

## Sending

Any DAP plugin that listens to a sidechain can listen to Stillroom, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Stillroom from the list. Picking it there also works on its own: Stillroom is then switched on for you.

What you hear from Stillroom is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Stillroom makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Stillroom". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Stillroom's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Stillroom start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Stillroom alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Stillroom's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Stillroom stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Stillroom in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Stillroom starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Stillroom alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Stillroom's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Stillroom needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**, and tick the ones to link. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.
