# Kit EQ

The kit's equaliser, alone: up to 24 bands, drawn as one curve and set on it. It is the equaliser every Daily Audio Plugin that shapes tone is built on, given away. It is in VST3 and CLAP, for Windows.

![The editor](images/editor.png)

## Getting started

Put it on a track. With no bands it does nothing at all: what goes in comes out, sample for sample.

![With no bands yet](images/empty.png)

Double-click the glass where you want a band. At the very bottom it is a low cut, at the very top a high cut, and a bell anywhere between. Drag its dot: across is its pitch and up is its gain.

### The picture

Pitch runs along the bottom, from 20 Hz to 20 kHz, and dB up the side. The line is what every band does together. Where bands work on different parts of the sound there is a line for each part, with its name by it, and the part the chosen band works on is the bright one; where every part gets the same there is one. Behind it, as dim columns, is the sound coming out, and the dash across each column is how loud that pitch was coming in: a dash standing clear over its column is what was taken away, and one under the top is what was added, by the bands and by Output, Balance and Match. **Before the equaliser**, in Settings under Look, puts the dashes away. Each band is a dot; the chosen one is larger, with a ring, and its own shape is drawn dotted.

A piano stands along the bottom, each key at its own pitch, with the key nearest the chosen band lit. The note is said too, over the number and in the pill while a dot is held: `D7 +37` is 37 cents over D7, and can be typed as it is said. Press a key and the chosen band goes to that note; keep hold and drag along, and it goes from note to note. A key with another band on it takes hold of that band instead, and a double-click puts a new band there. N on the keyboard takes the band to the note it is nearest, and so does **To the nearest note** on a dot's right-click; with several chosen, each goes to its own. **Piano**, in Settings under Look, puts the keys away. More there are for the sound behind the line. **Detail of the sound** is how narrow its columns are, and **Pace of the sound** how quickly they go to where it is; Slow is nearer to how loud each pitch is over a second or so than to each moment. **Slope of the sound** lifts each octave over the one under it by 3, 4.5 or 6 dB, turning about 1 kHz: most music falls about that much, and with 4.5 a balanced mix stands near level. **Depth of the sound** is how far down it is drawn: 60 dB for the loud of it alone, 120 for the tail of a reverb. **Lowest notes**, at Fine, tells bass notes apart that are one lump at Quick, 30 Hz from 35 for one, and takes a second longer to show them. All of these are for every editor, and change nothing you hear.

![A band taken to the note of a key](images/keys.png)

The upper number at the left, **+12** to begin with, is how far up and down the picture goes. Press it to have its lines at 3, 6, 12 or 24 dB: closer in, small moves are easy to see and to make. A band that is set, or can move, past what is shown opens the picture out by itself, so none is ever out of sight. It is for every editor and changes nothing you hear.

![Close in, with lines at 3 dB](images/close-in.png)

**Freeze**, at the top of the picture, holds the sound there, to look at and to set bands by, and goes on gathering: each pitch stands as loud as it has been since you pressed it, so a few bars show you all of them. Hold Shift as you press for this one moment and no more. What you hear goes on, and the line still moves as you drag. Press it again to let it go.

**Grab a peak** rings the pitches that stand out, up to eight. The columns only rise while it is on, so a note that comes and goes is found too: let it gather for a few bars. Press a ring to put a bell there, as wide as the peak is, and drag as you press to turn it up or down: one undo takes back both. Hold Ctrl as you press and it goes on to the next, for as many as you want; the pitch then stays on the peak while you drag. With the keyboard, the arrows go from ring to ring and Enter takes one, or with Ctrl takes it and goes on. Escape leaves it, and so does a press anywhere else.

![Peaks ringed in the sound](images/peaks.png)

**Draw** puts bands where you draw a curve. Press it, then draw the curve you want across the picture in one stroke: when you let go, the fewest bands that come to it are placed, all of them chosen so you can move them together, and one undo takes them away. Draw off the bottom at the left or the right and you get a cut there, as steep as you drew it. Where you draw nothing, nothing changes. If there are bands already, what you draw is what all of them together come to.

![A curve being drawn](images/drawn.png)

**Parts of the sound**, in Settings under **Look**, draws what comes out as two: the middle as columns with the sides as a dashed line, or the left and the right. The dash across each column is then how loud that part alone was coming in. Another track you draw beside it, and the sidechain a band goes by, are drawn as two as well: the middle, or the left, as the line and the sides, or the right, as dots. The columns are then lit where the two middles, or the two lefts, are about as loud. **Together** is one again.

![The middle as columns and the sides as a dashed line, thin in the bass](images/parts.png)

**Another track** draws the sound of another plugin over this one as a line, as it leaves that plugin. Press it and choose from the list: every other Daily Audio Plugin that is open is there, by its track where your host says it. Press it again to add another, up to four: each is its own kind of line, whole, dashed or dotted, with its name beside a piece of it in the corner. Press one that is chosen to let go of it, or **Nothing beside it** to let go of them all. The columns are lit where one of them and this are about as loud as each other and neither is far down for itself. That is where one can hide the other, and where a cut in one makes room for the other. Nothing is routed and nothing of it is heard. They are not lined up to the sample, so read it for tone and not for timing. It is a way of looking and not a setting, so no preset has it and undo leaves it alone. Your project keeps them as you save, and has the same plugins beside it when it is opened again, even if their tracks go by other names by then. Until one is open the picture says whose it waits for.

![A bass on another track as a line, with the columns lit where it and this sound are as loud](images/beside.png)

![Three other tracks at once](images/several.png)

![A band being dragged](images/held.png)

While a dot is held it turns purple with its shape filled in, and a pill over it reads its pitch and gain. Hold Shift for a tenth of the speed, and Ctrl to keep the pitch and move the gain alone. The wheel over a dot is its width. Right-click a dot for its shape, or to take the band away. A double-click on a dot puts its gain back to nothing.

Rest the pointer on an empty place for a moment and the band a double-click would put there is dotted in, with what it is. It goes as soon as you move.

![The band a double-click would make](images/offered.png)

### Several bands at once

Drag from an empty place to draw a box, and every band whose dot is in it is chosen. Shift and a click on a dot chooses one more, or lets it go again. Drag any of them and all go, with how far apart they are kept; the first to come to the end of its range stops them all. The sheet shows the one pressed last, and a number, the shape, the part, the power button or the bin is then for all of them. Each is one step to undo. Escape, or a click on an empty place, lets them go.

Hold Alt as you drag and it is their gains alone that change, each by its share: the one under your hand goes where you take it, and one half as far up or down goes half as far. It is how to have more or less of a few bands together and leave the rest.

The picture works from the keyboard too, once it is clicked or tabbed to:

| Keys | What they do |
| --- | --- |
| Left, Right | Move what is chosen down or up in pitch, with Shift for fine |
| Up, Down | Turn it up or down, with Shift for fine; while you listen to a band, how loud you hear it |
| Ctrl with Left or Right | The band before or after |
| Ctrl and Shift with Left or Right | That one as well |
| Ctrl+A | Every band |
| N | To the nearest note |
| Enter | Off, or on again |
| Delete | Take away |
| Escape | Let several go |

### Making one sound stand like another

**Match tone**, at the top of the picture, sets bands so that this sound has the tone of another. The sheet then has what is needed for it, and nothing you hear changes until you place the bands.

![Matching one sound to another](images/tone.png)

1. Under **Sound like**, let it hear the sound you want. **Sidechain** hears the track routed to the sidechain, and this sound along with it, so you play the song once and are done. **This input** hears what comes into Kit EQ: play the other sound through this track and press it again when enough has gone by. **A file** reads a song or any other sound from your computer, all of it at once: a song of five minutes takes about five seconds. You can also drop one anywhere on the window, whether or not Match tone is open. What This input or a file gave is kept, here and for any other Kit EQ, so it can come from another song. Only its tone is kept, and a file's name. The sound itself is not.
2. Under **This sound**, press **Hear** and play the sound you are changing. The sidechain way has done this already.
3. A dotted line is what would make the one like the other, and the bright line is what the bands offered would do. **Bands** is the most it may use, and **How much** how much of the difference is made up. The sheet says how near they come.
4. **Both sides** opens a list of what is matched. **Mid and side** matches the tone of the middle and of the sides each by itself, with bands on the one and on the other; **Left and right** does the same for the two ears, for a guitar on one side that has to stand as another does. The brighter line is then the middle or the left and the fainter the other, and each ring shows which its band is on. The bands are shared out by which brings it nearer, and a part that is hardly there gets few or none. All of them are always heard, so you can choose after. **Width**, which is there with Mid and side, matches how wide the other sound is as well: placing the bands sets **Balance** too. With Left and right it is **Lean**, and sets **Pan**. The sheet says by how much first.
5. **Place** puts them in. They are bands like any other, beside those you had: drag them, change them, switch them off. One undo takes them all away.

Ten seconds or more of each is better than one. How loud each is makes no difference, only its tone. Where one of them has nothing at a pitch, nothing is asked for there, and never more than 18 dB anywhere. By **Both sides** it sets the two alike. Match tone is not **Match**, which holds the level. **Leave**, or Escape, goes back with nothing placed.

### The handle beside the picture

The handle at the right edge of the picture turns the gain of every band up or down at once. At 50% each does half of what it is set to, at 0 nothing, at 200% twice as much, and under 0 the opposite, which is a quick way to hear what you have done. How far a band moves with the level is scaled as well. The numbers stay what you set, the picture shows what comes of them, and the foot says what the chosen band comes to. Cuts and notches have no gain and stay as they are.

It snaps to quarters. Hold Shift to go between them, or press the magnet at its foot to have it always move freely; that choice is kept. Double-click the line for 100%, or the number over it to type one. Your host calls it **Gain scale**.

![The handle held at 50%, with every band at half its gain](images/scaled.png)

### The column beside the picture

A band can work on the middle of the sound or on its sides, so the column shows the sound as those two halves. **Both**, **Mid** and **Side** choose what is heard, and **L** and **R** play the left or the right by itself, on its own side. **Alike** says how alike the left and the right are, and **Leans** which of the two is louder and by how much. Each half has a bar, as long as that half is loud going out, with a tick where it came in. Under them are the levels in and out, and two small numbers to drag: Output and Balance.

The knob above the column opens two things that are done to all that goes out. It is lit while either of them does something.

- **Pan** leans what goes out to the left or the right by turning the other side down.
- **Invert** turns what goes out upside down. You hear nothing of it alone; against another microphone on the same thing it can be the difference between thin and full.

The arrow above the column puts it away, and the picture takes its width; the levels in and out stay as two thin bars. Press it again to bring the column back.

![The column put away](images/away.png)

The mark at a corner of the picture gives the picture the whole window: the sheet keeps its row, with the band's numbers small in a line under it, still there to drag. Press it again, or Escape, to come back. The mark has no ground of its own and stands in whichever corner has nothing drawn in it.

![The picture as large as the window](images/full.png)

![As large as the window, in the light theme](images/full-light.png)

![A band in the corner: the mark has moved](images/corner.png)

### Setting things

The sheet shows the chosen band. The arrows step through the bands, lowest first, and the pill between them lists every band to choose from. The plus adds a band and the bin takes the chosen one away.

![The list of bands, in the light theme](images/bands.png)

The power button beside the part switches the chosen band off and keeps it: it stays on the glass as a ring, with its numbers, and the curve is the sound without it. Alt and a click on a dot is the same switch, and every band has its own in the list. The bin is different: it takes the band away.

The headphones listen to the chosen band alone. What is heard is the sound round the band's pitch, as wide as the band, after every band has changed it, so what the other bands do there is heard too; a shelf or a cut is heard on the side of its pitch it works on, and a band on one part of the sound plays that part alone. The glass goes dark but for what is heard. Drag the dot across to sweep, with Ctrl for how wide it is, choose another band to hear that one, and press the button again, or Escape, to stop. Listening is never saved and never in a render: a project cannot come back playing one band. Match stands aside while it lasts.

A click on the headphones stays; hold them and it lasts as long as they are held. While it lasts the line over the picture offers which is heard. **After** is the sound there after every band has worked. **Before** is the same before any of them: what there is to work on, and for a cut what it is taking away. **Change** is only what the band adds or takes away, with every other band still in it; a band that is off changes nothing, and is silence. In linear phase a band is not apart from the rest to be heard so, and that one is not offered, but for a band set to **Stands out** (below), where it is what that takes out of the sound, whatever the phase.

A band heard alone is often quiet. The number beside those is how loud it is heard, up to 24 dB more or less: drag it up or down, or drag the band's dot, or keep hold of the headphones and drag. A sudden hit in what you turned up is held at full scale. The song is as it was once you stop.

![A band as it came in, turned up, in the light theme](images/listening-in.png)

![Listening to what a band changes](images/listening-change.png)

![A band switched off](images/off.png)

A right-click on a dot has the rest of what can be done to the band, or to all that are chosen:

- **Copy this band** and **Paste** take it to another place, or to another plugin of ours with the same equaliser. It is words on the clipboard, so it can be sent to someone too. Ctrl C and Ctrl V do the same while the picture has the keyboard.
- **Duplicate**, or Ctrl D, puts a second one on top of it.
- **Invert** has it do the opposite: what it lifted it cuts.
- **Split into left and right**, or **into mid and side**, makes two of a band on both sides, one for each part. The sound is as it was until you move one of them.

A right-click where there is no dot adds a band there or pastes one.

![Switched off, in the light theme](images/off-light.png)

![Listening to one band](images/listening.png)

![The list with a band off](images/bands-off.png)

Drag a number to change it, hold Shift for fine, double-click it to type one, or double-click its line for the default. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. Ctrl+Z undoes and A and B hold two sets of settings to flip between.

![The light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

### A band

A band has a **Shape**: Bell, Low shelf, High shelf, Low cut, High cut, Notch, Band pass, Tilt or All pass. Its numbers follow its shape. A bell has a **Frequency**, a **Gain** and a **Width** (its Q: higher is narrower). A shelf or a tilt has a Frequency, a Gain and a **Slope** of 1 to 96 dB an octave. It is half its gain at its Frequency, and the steeper it is the sooner it is level either side. A shelf at 12 dB an octave has a **Width** too, how sharp its bend is: at 0.71 it is plain, lower it slides, and higher it steps, with a dip on one side and a rise on the other. A cut has a Frequency, a Slope of 1 to 96 dB an octave and a **Ring**, which is how much it lifts at its corner: 0.71 is flat. One of 6 or under has no corner to lift, and no Ring. A notch, a band pass and an all pass have a Frequency and a Width.

A **Slope** is any whole number of dB an octave: drag it to go by sixes, hold Shift to go by ones, or type it. Under 6 it goes by ones: a cut of 3 has no edge to hear, only a lean, and nothing to ring. Your host lists that part as a setting of its own, a **gentler slope**. The sixes are the usual ones and the lightest to run: one between them, such as 9 or 27, takes about twice as much of your processor, which is still very little.

![A low cut of 3 dB an octave: a lean, with no edge](images/gentle.png)

**Wall**, at the foot while a cut is chosen, makes it as steep as can be: three semitones past its pitch all is over 90 dB down. Its slope and its ring are then nothing to it. So steep a filter rings on at its pitch once a sound stops, and the foot says for how long: 57 ms at 1 kHz, and longer the lower it is. In linear phase it rings before the sound as well, and a low one needs a long **Length** to be as steep: at 85 ms a cut is a wall from 250 Hz up, at 340 from 60 Hz.

![A cut that is a wall](images/wall.png)

**Narrows with gain**, the small bell beside **Width** while a bell is chosen, makes it wide for a little gain and narrow for a lot, so a small move shapes the tone and a large one takes out a ring. It is as wide as Width says at 6 dB, up or down, twice as wide near nothing and 1.4 times as narrow at 12. Width stays what you set, and beside it is how narrow the band is now. One that follows the level is as narrow as it is where it goes furthest.

**Flat top**, at the foot while a bell is chosen, makes it level across its top and steep at its sides: everything in a stretch is turned by the same, and what is past it is left alone. Width is what it was, so the curve is at half its gain at the same two pitches as before, and **Slope** is how fast it falls away, from 12 to 48 dB an octave. Set gentler or steeper than that, it stays at the nearest of the two, which the foot says. The steeper it is, the longer it rings at its edges.

![A stretch of the low middle turned down by the same all along it](images/flat.png)

**Steep sides**, there while a notch or a band pass is chosen, is the same for those: a notch that takes out a stretch and leaves what is beside it, or a band pass that keeps one and nothing round it. **Slope** is then how steep, 12 to 48 dB an octave in steps of 6, and Width what it was. Without it both have gentle sides, 6 dB an octave.

![A notch with steep sides](images/steep-notch.png)

In a project saved before there were steeper ones a shelf may say 24 and be 12, which the foot says; choose its slope again to have it as steep as it says, and any other such shelf is set to the 12 it was. That switches on **Steep shelves**, one setting for every band, which your host lists too.

![The lows turned down by a shelf of 48 dB an octave](images/steep.png)

**Curve**, at the foot while a bell, a cut or a low or high shelf is chosen, makes it one of an old unit's. A clean shelf is half its gain at its Frequency whatever its Gain, and a clean bell is as wide as you set it. In an old unit a knob is a part of the circuit, so turning it moves the pitch or the width as well, each its own way. The pill is lit and says which it is while it is one.

- **Passive** is a shelf of an old passive equaliser. Most of its gain is there at its Frequency, and past that it fades slowly: the less you turn it, the further it reaches, so 3 dB of it is a broad warmth and 15 is all at the bottom. On a low shelf that lifts, **Width** turns up a cut along with the lift: at 0.71 there is none, and higher there is a dip past the lift, 6 dB deep at the most for a gain of 12. That is the old trick of turning up both knobs at once, for more bottom with less mud. A bell can be one too, as such a unit's high boost and its fellow for the middle have them. A lift is narrow at a dB or two, broad from about 5 to 10, and narrow again turned all the way. A dip is broad from the start and closes in past 6 dB, so a few dB of it at 300 Hz clears a voice without a hole. **Width** is how narrow the bell is turned all the way, and the curve shows what it is where it stands.
- **Feedback** is a shelf of an old tone control. It begins at nearly the same pitch however far you turn it, and more gain is found further out.
- **Console** is an old mixing desk's, and a bell and a low cut can be one too. Its bell is made with a coil: a little gain is very wide, and it narrows the further you turn it, up or down, so there is no Width to set. Between 360 Hz and 3 kHz it is wider than above, as the desk's own switch has it. Its low shelf swells a little at the bottom, over its Gain where it is set under 150 Hz, and leaves a dip of a dB or so past the lift. It is a little broader lifting than cutting, as the desk's is. Its high shelf dips a little before it rises and starts lower than you may expect: set to 12 kHz it is half its Gain at 2 kHz for a little and at 4 for a lot, so a little of it reaches well into the voice. At 12 kHz it is still 2 dB short of a Gain of 18, and gets nearer above. Its low cut is the desk's own switch: 18 dB an octave, with a slope and a small rise that come with the pitch, so Frequency is all there is to set. It takes hold a little under what it says, as the desk's does: at 80 Hz it is 3 dB down at 61.

- **Steady** and **Broad** are a later desk's, whose EQ has a switch between two kinds of band. A Steady bell keeps its width: 3 dB of it is nearly as narrow as 12, so what you hear at a little is what you get more of. A Broad bell is wide at a little gain and only closes in past 12 dB or so, so a small move leans on everything round it. Turned to 21 dB they are the same bell. Both have a **Width**, which is how narrow the bell is turned all the way. The shelves are 6 dB an octave: Steady's only rises or falls, and Broad's dips a little first, 0.7 dB for a gain of 9, which keeps a lifted top from thickening the middle.
- **Sliding** is the first tone control of the kind that ended up in most amplifiers, as its inventor drew it in 1952. Its high shelf has no top: Gain is what it does at its Frequency, and it goes on from there, so 6 dB at 8 kHz is about 10 at 16. Turn it down and it is not less of the same lift but the same lift further up. It is most itself at 12 to 15 kHz, as air. Set low it does far more over its Frequency than its Gain says, 11 dB at 15 kHz for 3 at 2, and the curve shows it. Its low shelf crosses over: it lifts the bottom and takes up to a dB off just past it, unless you turn it all the way, to 21 dB, where it only lifts.

- **Lifting** is a mastering equaliser's whose top is known for lifting without getting harsh. Its high shelf is never steep, and its turn stays put as you turn it up, so more of it reaches further down: at 20 kHz, 6 dB of it is 3 at 10 kHz and 1 at 5, and 12 is 7 and 4. Set it higher than you would another, at 15 to 30 kHz. The unit can only lift; turned down here it is that unit's other high shelf. Its bell is three octaves wide lifting and narrower cutting, so there is no Width to set. It has no low shelf.
- **Opened** is the first equaliser that gave every band a pitch, a width and a gain. Its bell is exactly as wide at any gain, up or down, and **Width** says how wide. Its shelves are that same bell opened out on one side: 6 dB an octave, and reaching further the more you turn them. At its Frequency a shelf has most of its gain already: 10 dB of 12, or 4.4 of 6 for a low one.
- **Channel** is a whole channel of an old mixing desk, with a cut at each end. Its shelves have nearly all of their gain at their Frequency and dip a little before they rise, half a dB for a gain of 6. **Width** turns a shelf into a peak: at 0.71 it is a shelf, and at 2 it comes back down past its top, so 6 dB at 3.3 kHz is 3 at 20. That lifts a voice or a snare without lifting the hiss over it, and at the bottom it is weight without rumble. Its bells are broader at a little gain than turned all the way, and **Width** is how narrow one is there. A broad one can lift about 12 dB as the desk's can, and narrows past that. Its cuts are 18 dB an octave, about 3 dB down at their Frequency, and that is all there is to set.

In a host's list these are three settings: **Band 1 curve** has the first three, **Band 1 other unit** has Steady, Broad and Sliding, which go before the first where one is chosen, and **Band 1 further unit** has Lifting, Opened and Channel, which go before both. The places in that last one called Kept for later do nothing yet.

Each has a slope of its own, so there is no Slope to set. All but the cuts can follow the level. They are the tone of those units and add none of their grit.

A console's two shelves share one amplifier on the desk, so they lean on each other, and so do these. With a low one there, even at a Gain of 0, a high one does up to 2 dB more round 1 kHz, up or down, as it does on the desk when the low shelf is switched in. Turn the low one and that shrinks again. The curve shows it, as part of the low band; to have the high shelf by itself, turn the low band off or remove it. It is the first console low shelf and the first console high shelf that are paired, and only where both work on the same part of the sound. A high one that follows the level is leaned on as it is set, not as it moves.

![A passive low shelf with its cut turned up: a lift at the bottom and a dip past it](images/passive.png)

![Two passive bells, a broad dip in the low mids and a broad lift at the top](images/passive-bells.png)

![A console's low shelf, with its swell and the dip past it, and its wide bell](images/console.png)

![A console's low cut under its low shelf: nothing to set but where](images/desk-cut.png)

![A later desk's: a Steady bell between two Broad shelves, which dip before they rise](images/later-desk.png)

![The first tone control's: highs that go on rising, and lows that cross over](images/sliding.png)

![Air that only lifts, over a wide bell from the same unit](images/lifting.png)

![The first parametric's: two gentle shelves and a bell between](images/opened.png)

![A whole desk channel: a peak at each end, a bell between, and a cut past both](images/channel.png)

**Straight line**, at the foot while a tilt is chosen, makes it one line from the bottom of hearing to the top, the same number of dB for every octave: a fifth of its gain, which the foot says. A plain tilt is level again a few octaves either side of its pitch.

![A tilt in a straight line, and a narrow shelf](images/straight.png)

### The part a band works on

![Choosing the part](images/part.png)

The pill at the right of the row is the part of the sound the band works on: **Both** sides alike, the **Left** or the **Right** alone, the **Mid** (what the two sides share) or the **Side** (what differs between them). Its picture says which: two discs for left and right, two rings crossed for the middle and the sides.

### A band that follows the level

**Follows level**, at the foot, makes a bell, a shelf or a tilt move its gain with how loud the sound is where the band listens, and the row gains a second view, **Level**. It works at every slope: a flat top, a steep shelf and a straight line move as well.

![A low shelf of 48 dB an octave that turns the bass down as it gets loud](images/steep-level.png)


![How a band follows the level](images/level.png)

**Threshold** is the level where the gain starts to move, **Range** how far it moves at most and which way, **Reach** how far past the threshold the level is when it has moved all of that, and **Attack** and **Release** how fast it goes and comes back. A mark on Threshold's line is how loud what the band hears is now. The small button beside the name finds a threshold for you: press it while the song plays, and after six seconds Threshold is where the loudest of what the band hears moves it all the way and the usual level does not move it. Press it again to have it sooner. Moves when is **Over**, which moves it as the level rises past the threshold, or **Under**, as it falls below. The plus beside it has the band go the other way too, on the other side of the threshold: with it holding what is loud, it then lifts what is quiet. It stays one band, with one dot, and **Over** and **Under** choose which way's numbers are shown, each with a threshold, a range, a reach and times of its own. The cross that is there then takes away the way that is shown. It uses two of the twenty-four bands, and a host lists it as two, so to automate its pitch, automate both. Whole sound, which a host lists as **Against the whole sound**, takes the level against everything else, so a loud take and a quiet one are treated alike. **Key** listens to the plugin's sidechain and not to the sound itself. While a band set so is chosen, the sidechain is drawn in the picture as a stepped line, or the picture says that it is silent. It is both sides of it together. Beside it a pill says where that comes from, for every band that listens to it (**Sidechain source** in a host's list): the track the host routes there, or another DAP plugin, picked by name, with nothing routed. On the picture, a faint line is where the band was set, a dotted one where it goes at most, and the curve is where it is now. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

![A band that goes both ways](images/both.png)

![A threshold that finds itself](images/finds.png)

The button after it, **Keep finding it**, has the threshold go on finding itself for as long as the sound plays. The loudest of what the band hears moves it all the way, and what is usual does not move it, whether that is a loud chorus or a quiet verse: when the sound gets louder it follows almost at once, and when it gets quieter over some fifteen seconds. The number says where the threshold has got to, and **Listening** until it has heard half a second. Drag it, type one or turn the wheel over it and it is yours again, from where it had got to. As it goes by what it has heard, a render that begins in the middle of a song takes a few seconds to be as it was when you played up to there. In a host's list it is **Band 1 finds its threshold** and so on.

**Hears**, the third view, is what the band goes by. As it starts, that is the sound where the band is, on the part it works on. **Elsewhere** has it listen round another pitch, with a width of its own: a bell at 3 kHz can go by the S at 8 kHz, or a low shelf by the click of the kick. The hill on the picture is what it hears, and the mark on top of it drags to another pitch. **To** has it listen to another part than it works on, so the sides can go down when the middle is loud. The headphones play exactly what moves the band while this view is open, the sidechain too with **Key** on.

![A band on the middle that goes by the sides at 180 Hz](images/hears.png)

With **Whole sound** on, this view has how much of the whole sound counts. At 100% a loud take and a quiet one are treated alike. At 50% a take 10 dB louder is 5 dB louder to the band, so it still answers to how hard you play.

![Hearing what moves a band, from the sidechain](images/hears-light.png)

**Only hits** has the band go by what has just begun, and not by how loud it is. At 100% a hit moves it and what rings on after does not: lift 4 kHz with it and a snare gets its crack while the ring stays as it was, or turn it down and the pick goes and the note is left. A hit is what comes at least 6 dB over what is going on already, and counts for some twenty to forty milliseconds, longer for a low band; Release says how the band comes back from there. In between, a sound that goes on counts for less the higher this is: at 50% it is 20 dB quieter to the band than it is.

![A band that lifts only the hits](images/hits.png)

**Stands out**, at the foot of the same view, makes the band listen to each pitch in it by itself and turn only those that stand out from what is round them: a note that rings, a whistle, a harsh partial of a voice. The rest of what is in the band is left as it is. Threshold, Range, Reach, Attack and Release are then each pitch's own. **Spread** is how much of what is round such a pitch goes down with it: half as far this many octaves either side of it, and less from there. At 0, where it starts, only what stands out is turned, which can leave a voice thin where its harsh partial was; a third of an octave or so takes the harshness as one piece. **Highs sooner** leans the threshold with pitch: it is what you set at the band's own pitch, 3 dB lower for every octave over that and as much higher under it. Most music falls about so, so a band across the whole sound then finds a whistle at the top as soon as a note that rings at the bottom. **Key**, there, goes by what stands out in the plugin's sidechain: route a voice to it and the band turns a guitar down at the notes the voice is on, as it is on them, and leaves the rest of the guitar as it is. The curve stays where the band is set, since it is not moved as a whole; the sound shows what is turned, each column under the dash where it came in, and the pill by the dot says how much the one turned most is down. It makes the plugin about 100 ms late for as long as any band is set so, or 50 or 190 by its **Stands out resolution** (below), which the header says and your host is told. Such a band hears its own sound and not a key, and goes by what is over the threshold.

![A band that turns only the notes that stand out in it](images/stands.png)

The same list has two that need no other track at all. **A pulse at the tempo** beats with your song while it plays: pick how far apart the beats are, from a bar to a 1/16T, on the beat or off it, and then how much of the way to the next one each lasts. **Notes played to it** sounds for as long as a note is held, as hard as it was played: send MIDI to Kit EQ in your host. Either can be filtered and heard like any other sidechain. **How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**. Given the whole window (the button by Done) the sheet has it as a number too.

### Phase

The pill on the header says how the equaliser runs. **Phase** is one of three:

- **As filters** has no latency, unless bands that follow the level are to hear ahead (below).
- **Analog** turns every pitch in time as an analog equaliser would, as well as in level, all the way to the top. It is 64 samples late, a millisecond or so. Pick it for steep cuts and wide boosts high up, and wherever this track is mixed with a copy of itself that went through something analog. A wall stays as it is, and a band that follows the level is put right for where you set it, not where it has moved to.
- **Linear** has every pitch equally late, and the curve exactly as drawn to the top.

![The phase panel](images/phase.png)

**Linear length** is how late linear phase is: 40, 85, 170, 340 or 680 ms, or 1.5 s. Longer, and narrow bands are right further down: 1.5 s is for a very narrow band under 60 Hz, when mixing or mastering, and is too late to play through. It is a setting of its own to your host, **Longest linear length**, which goes before the other. At 96 kHz with small buffers, choose 340 ms or less if several bands that follow the level are linear. Your host is told the latency and keeps the track in time; expect a short gap in the sound when it changes.

**Linear from** is which bands linear phase is for. It starts at **All**. Linear phase has one fault, and it is a low one: a steep or narrow band in the bass begins to sound a moment before its note. Choose a pitch, 250 Hz to 8 kHz, and a band an octave or more under it turns in time as an analog equaliser's does, with nothing before the note, while every band from the pitch up stays linear. Between the two it is some of each. The pill then says Mixed. Low bands are right even at a short length, so 40 ms does where 680 did. A band that follows the level is linear only from the pitch up.

With a pitch chosen, **Length** has shorter ones as well: 1, 2, 5, 10 and 20 ms, which your host calls **Mixed length**. The higher the pitch, the shorter it can be. From 2 kHz up, 5 ms is as right as 40 ms is from 250 Hz: a boost of 12 dB at a **Width** of 1 is within 0.06 dB, and one of 4 within 0.6. That is short enough to play through. Go back to **All** and Linear length is as you left it.

![Linear from 2 kHz up, 5 ms late](images/mixed.png)

A band that follows the level can be linear too. Each says for itself: **Linear**, at the foot of its Level view, which is there while the phase is Linear. A band set so is the band as drawn at whatever gain it has moved to (within 0.04 dB for a range of 12), costs about twice what all the bands that stay as set cost together, and adds no latency; one not set runs as a filter after the rest. Changing it is a short gap in the sound, as changing the length is. The panel says how many are. A band on both sides can be linear only if no band is on a part alone, and one on the middle or the sides only if none is on the left or right alone.

![A band set linear as it follows the level](images/level-linear.png)

**Stands out resolution** is how finely the bands that turn only what **Stands out** take the sound apart. It is one choice for all of them, in the panel under the phase pill as **What stands out**.

- **Even**, where it starts, is about 100 ms late. It tells notes two semitones apart in the middle of a keyboard, and three or four an octave lower.
- **Fine** is about 190 ms late and tells notes about half as far apart: for a chord that holds, or a low note that rings beside another. It is slow to hear a short low note begin.
- **Quick** is about 50 ms late and catches short low notes better. Notes have to stand about twice as far apart.

Your host is told the latency; expect a short gap in the sound when it changes.

**Hears ahead** is how far ahead bands that follow the level listen: 5, 10 or 20 ms, so they have moved by the time a hit is heard and none of it slips by. Set it longer than the band's **Attack**. As filters or Analog the sound is later by as much, which your host is told, and only while a band follows the level: for mixing, not for playing through. With Linear it is no later than it was, since the sound is late already. Bands that turn what **Stands out** hear for themselves, and this is nothing to them.

**When rendering** is what a render to a file gets. With the phase as filters, in a 44.1 or 48 kHz project, Best runs the bands at twice the rate, where a band near the top is the curve drawn and not a tenth of a dB off it; the render is 53 samples late for it, which your host is told. With the phase Analog, a render is what you heard. With the phase Linear, Best makes every band that follows the level linear, where the parts allow, whatever each is set to: it costs time, which a render has, and is no later. As playing leaves each as it is set. A band that is linear turns no phase, and the same band run as a filter does, so at Best a render of bands not set linear is not quite what was heard.

**Length of a render**, under it, is how long linear phase is in a file, where that is longer than its **Linear length**: 170, 340 or 680 ms, or 1.5 s. Your host calls it **Linear length when rendering**. Work at a length you can play through, and the file still gets the longest. It starts at **As set**, needs **When rendering** at Best, and never makes a render shorter than what you heard. The longer the difference, the more the bass of the file can differ from what you mixed by: a steep, ringing cut at 46 Hz is 2 dB out at its edge at 170 ms and exact at 1.5 s, so give it a listen before you send it off. To hear it first, set **When playing** to **As rendered**. Your host is told that the render is later, and has to take that into account when it makes the file. An export in real time is what is played, at the length that is set.

**When playing**, beside it, is what you hear while playing. **Light**, where it starts, runs each band as it is set, at your session's own rate. **As rendered** plays what a render at Best gets, so you can hear it before you make it. As filters, in a 44.1 or 48 kHz project, that is 53 samples late, which your host is told, and costs about twice as much, still under 1% of a core for eight bands on the machine it was measured on. With the phase Linear it is no later, and each band that follows the level costs what one set **Linear** does: with four of them at 85 ms, 6% of a core at 48 kHz where Light takes 2% with none set so, and 17% at 96 kHz where Light takes 4%. At 192 kHz that is 40%, and it may break up, with small buffers most of all. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it. It is in Settings (the button with two sliders) as well, where **Keep as default** makes it where every new Kit EQ starts.

### Output, the two halves and Match

**Listen** is what is heard: everything, the middle alone, the sides alone, or the left or the right alone. **Balance** weighs the middle against the sides: one way turns the sides down, the other the middle. Both come after the bands and after Match.

**Auto gain** turns the sound by as much as the bands make it louder or quieter, and says how much that is. It is worked out from the bands as they are set, for a sound with as much at each pitch as music has on average, so it is there the moment you move a band and stays put while the song plays.

**By this sound**, the headphones beside it, has it go by the sound you are playing in place of that average. Play the loudest part for a few seconds, then press. It is worth it most on a single instrument: a bass with its lows turned up is made up for by as much as a bass needs. It is lit from then on, stays with your project and moves no more, and a preset leaves it as it is. Press it again for the average; if the sound has changed a good deal, press twice. Your host lists what it has heard as twenty settings, which you can leave alone.

Match, on the header, measures what is playing all the while, and moves with it. Both can be on: Match then does what is left.

**Output** is the level after everything else. **Match**, the two bars on the header, holds how loud it goes out to how loud it came in, so a curve is judged by its tone and not by being louder. **Match once**, the two bars with a point under them at the top of the column, does it a single time: it sets Output by the last ten seconds or so since you moved a band, and lets Match go, so nothing measures any more and the level stays put. With Match on, what you hear stays as it is. Play a second of the song first. **Bypass** is the power button.

The output never goes past 18 dB over full scale: bands stacked to lift far beyond sense stop there.

### What a host calls each band's settings

A host lists every band's settings by name, for automation:

- **Band 1**, **Band 1 shape**, **Band 1 frequency**, **Band 1 gain**, **Band 1 width**, **Band 1 slope**, **Band 1 part**, **Band 1 follows level**, **Band 1 threshold**, **Band 1 range**, **Band 1 reach**, **Band 1 attack**, **Band 1 release**, **Band 1 over or under**, **Band 1 against the whole sound**, **Band 1 key**, **Band 1 bypass**, **Band 1 linear**, **Band 1 wall**, **Band 1 straight line**, **Band 1 shelf width**, **Band 1 stands out**, **Band 1 spread**, **Band 1 highs sooner**, **Band 1 stands out by the key**, **Band 1 flat top**, **Band 1 narrows with gain**, **Band 1 curve**, **Band 1 gentler slope**, **Band 1 finds its threshold**, **Band 1 other unit**, **Band 1 further unit**, **Band 1 listens elsewhere**, **Band 1 listens at**, **Band 1 listening width**, **Band 1 listens to**, **Band 1 share of the whole sound**, **Band 1 only hits**.
- **Band 2**, **Band 2 shape**, **Band 2 frequency**, **Band 2 gain**, **Band 2 width**, **Band 2 slope**, **Band 2 part**, **Band 2 follows level**, **Band 2 threshold**, **Band 2 range**, **Band 2 reach**, **Band 2 attack**, **Band 2 release**, **Band 2 over or under**, **Band 2 against the whole sound**, **Band 2 key**, **Band 2 bypass**, **Band 2 linear**, **Band 2 wall**, **Band 2 straight line**, **Band 2 shelf width**, **Band 2 stands out**, **Band 2 spread**, **Band 2 highs sooner**, **Band 2 stands out by the key**, **Band 2 flat top**, **Band 2 narrows with gain**, **Band 2 curve**, **Band 2 gentler slope**, **Band 2 finds its threshold**, **Band 2 other unit**, **Band 2 further unit**, **Band 2 listens elsewhere**, **Band 2 listens at**, **Band 2 listening width**, **Band 2 listens to**, **Band 2 share of the whole sound**, **Band 2 only hits**.
- **Band 3**, **Band 3 shape**, **Band 3 frequency**, **Band 3 gain**, **Band 3 width**, **Band 3 slope**, **Band 3 part**, **Band 3 follows level**, **Band 3 threshold**, **Band 3 range**, **Band 3 reach**, **Band 3 attack**, **Band 3 release**, **Band 3 over or under**, **Band 3 against the whole sound**, **Band 3 key**, **Band 3 bypass**, **Band 3 linear**, **Band 3 wall**, **Band 3 straight line**, **Band 3 shelf width**, **Band 3 stands out**, **Band 3 spread**, **Band 3 highs sooner**, **Band 3 stands out by the key**, **Band 3 flat top**, **Band 3 narrows with gain**, **Band 3 curve**, **Band 3 gentler slope**, **Band 3 finds its threshold**, **Band 3 other unit**, **Band 3 further unit**, **Band 3 listens elsewhere**, **Band 3 listens at**, **Band 3 listening width**, **Band 3 listens to**, **Band 3 share of the whole sound**, **Band 3 only hits**.
- **Band 4**, **Band 4 shape**, **Band 4 frequency**, **Band 4 gain**, **Band 4 width**, **Band 4 slope**, **Band 4 part**, **Band 4 follows level**, **Band 4 threshold**, **Band 4 range**, **Band 4 reach**, **Band 4 attack**, **Band 4 release**, **Band 4 over or under**, **Band 4 against the whole sound**, **Band 4 key**, **Band 4 bypass**, **Band 4 linear**, **Band 4 wall**, **Band 4 straight line**, **Band 4 shelf width**, **Band 4 stands out**, **Band 4 spread**, **Band 4 highs sooner**, **Band 4 stands out by the key**, **Band 4 flat top**, **Band 4 narrows with gain**, **Band 4 curve**, **Band 4 gentler slope**, **Band 4 finds its threshold**, **Band 4 other unit**, **Band 4 further unit**, **Band 4 listens elsewhere**, **Band 4 listens at**, **Band 4 listening width**, **Band 4 listens to**, **Band 4 share of the whole sound**, **Band 4 only hits**.
- **Band 5**, **Band 5 shape**, **Band 5 frequency**, **Band 5 gain**, **Band 5 width**, **Band 5 slope**, **Band 5 part**, **Band 5 follows level**, **Band 5 threshold**, **Band 5 range**, **Band 5 reach**, **Band 5 attack**, **Band 5 release**, **Band 5 over or under**, **Band 5 against the whole sound**, **Band 5 key**, **Band 5 bypass**, **Band 5 linear**, **Band 5 wall**, **Band 5 straight line**, **Band 5 shelf width**, **Band 5 stands out**, **Band 5 spread**, **Band 5 highs sooner**, **Band 5 stands out by the key**, **Band 5 flat top**, **Band 5 narrows with gain**, **Band 5 curve**, **Band 5 gentler slope**, **Band 5 finds its threshold**, **Band 5 other unit**, **Band 5 further unit**, **Band 5 listens elsewhere**, **Band 5 listens at**, **Band 5 listening width**, **Band 5 listens to**, **Band 5 share of the whole sound**, **Band 5 only hits**.
- **Band 6**, **Band 6 shape**, **Band 6 frequency**, **Band 6 gain**, **Band 6 width**, **Band 6 slope**, **Band 6 part**, **Band 6 follows level**, **Band 6 threshold**, **Band 6 range**, **Band 6 reach**, **Band 6 attack**, **Band 6 release**, **Band 6 over or under**, **Band 6 against the whole sound**, **Band 6 key**, **Band 6 bypass**, **Band 6 linear**, **Band 6 wall**, **Band 6 straight line**, **Band 6 shelf width**, **Band 6 stands out**, **Band 6 spread**, **Band 6 highs sooner**, **Band 6 stands out by the key**, **Band 6 flat top**, **Band 6 narrows with gain**, **Band 6 curve**, **Band 6 gentler slope**, **Band 6 finds its threshold**, **Band 6 other unit**, **Band 6 further unit**, **Band 6 listens elsewhere**, **Band 6 listens at**, **Band 6 listening width**, **Band 6 listens to**, **Band 6 share of the whole sound**, **Band 6 only hits**.
- **Band 7**, **Band 7 shape**, **Band 7 frequency**, **Band 7 gain**, **Band 7 width**, **Band 7 slope**, **Band 7 part**, **Band 7 follows level**, **Band 7 threshold**, **Band 7 range**, **Band 7 reach**, **Band 7 attack**, **Band 7 release**, **Band 7 over or under**, **Band 7 against the whole sound**, **Band 7 key**, **Band 7 bypass**, **Band 7 linear**, **Band 7 wall**, **Band 7 straight line**, **Band 7 shelf width**, **Band 7 stands out**, **Band 7 spread**, **Band 7 highs sooner**, **Band 7 stands out by the key**, **Band 7 flat top**, **Band 7 narrows with gain**, **Band 7 curve**, **Band 7 gentler slope**, **Band 7 finds its threshold**, **Band 7 other unit**, **Band 7 further unit**, **Band 7 listens elsewhere**, **Band 7 listens at**, **Band 7 listening width**, **Band 7 listens to**, **Band 7 share of the whole sound**, **Band 7 only hits**.
- **Band 8**, **Band 8 shape**, **Band 8 frequency**, **Band 8 gain**, **Band 8 width**, **Band 8 slope**, **Band 8 part**, **Band 8 follows level**, **Band 8 threshold**, **Band 8 range**, **Band 8 reach**, **Band 8 attack**, **Band 8 release**, **Band 8 over or under**, **Band 8 against the whole sound**, **Band 8 key**, **Band 8 bypass**, **Band 8 linear**, **Band 8 wall**, **Band 8 straight line**, **Band 8 shelf width**, **Band 8 stands out**, **Band 8 spread**, **Band 8 highs sooner**, **Band 8 stands out by the key**, **Band 8 flat top**, **Band 8 narrows with gain**, **Band 8 curve**, **Band 8 gentler slope**, **Band 8 finds its threshold**, **Band 8 other unit**, **Band 8 further unit**, **Band 8 listens elsewhere**, **Band 8 listens at**, **Band 8 listening width**, **Band 8 listens to**, **Band 8 share of the whole sound**, **Band 8 only hits**.
- **Band 9**, **Band 9 shape**, **Band 9 frequency**, **Band 9 gain**, **Band 9 width**, **Band 9 slope**, **Band 9 part**, **Band 9 follows level**, **Band 9 threshold**, **Band 9 range**, **Band 9 reach**, **Band 9 attack**, **Band 9 release**, **Band 9 over or under**, **Band 9 against the whole sound**, **Band 9 key**, **Band 9 bypass**, **Band 9 linear**, **Band 9 wall**, **Band 9 straight line**, **Band 9 shelf width**, **Band 9 stands out**, **Band 9 spread**, **Band 9 highs sooner**, **Band 9 stands out by the key**, **Band 9 flat top**, **Band 9 narrows with gain**, **Band 9 curve**, **Band 9 gentler slope**, **Band 9 finds its threshold**, **Band 9 other unit**, **Band 9 further unit**, **Band 9 listens elsewhere**, **Band 9 listens at**, **Band 9 listening width**, **Band 9 listens to**, **Band 9 share of the whole sound**, **Band 9 only hits**.
- **Band 10**, **Band 10 shape**, **Band 10 frequency**, **Band 10 gain**, **Band 10 width**, **Band 10 slope**, **Band 10 part**, **Band 10 follows level**, **Band 10 threshold**, **Band 10 range**, **Band 10 reach**, **Band 10 attack**, **Band 10 release**, **Band 10 over or under**, **Band 10 against the whole sound**, **Band 10 key**, **Band 10 bypass**, **Band 10 linear**, **Band 10 wall**, **Band 10 straight line**, **Band 10 shelf width**, **Band 10 stands out**, **Band 10 spread**, **Band 10 highs sooner**, **Band 10 stands out by the key**, **Band 10 flat top**, **Band 10 narrows with gain**, **Band 10 curve**, **Band 10 gentler slope**, **Band 10 finds its threshold**, **Band 10 other unit**, **Band 10 further unit**, **Band 10 listens elsewhere**, **Band 10 listens at**, **Band 10 listening width**, **Band 10 listens to**, **Band 10 share of the whole sound**, **Band 10 only hits**.
- **Band 11**, **Band 11 shape**, **Band 11 frequency**, **Band 11 gain**, **Band 11 width**, **Band 11 slope**, **Band 11 part**, **Band 11 follows level**, **Band 11 threshold**, **Band 11 range**, **Band 11 reach**, **Band 11 attack**, **Band 11 release**, **Band 11 over or under**, **Band 11 against the whole sound**, **Band 11 key**, **Band 11 bypass**, **Band 11 linear**, **Band 11 wall**, **Band 11 straight line**, **Band 11 shelf width**, **Band 11 stands out**, **Band 11 spread**, **Band 11 highs sooner**, **Band 11 stands out by the key**, **Band 11 flat top**, **Band 11 narrows with gain**, **Band 11 curve**, **Band 11 gentler slope**, **Band 11 finds its threshold**, **Band 11 other unit**, **Band 11 further unit**, **Band 11 listens elsewhere**, **Band 11 listens at**, **Band 11 listening width**, **Band 11 listens to**, **Band 11 share of the whole sound**, **Band 11 only hits**.
- **Band 12**, **Band 12 shape**, **Band 12 frequency**, **Band 12 gain**, **Band 12 width**, **Band 12 slope**, **Band 12 part**, **Band 12 follows level**, **Band 12 threshold**, **Band 12 range**, **Band 12 reach**, **Band 12 attack**, **Band 12 release**, **Band 12 over or under**, **Band 12 against the whole sound**, **Band 12 key**, **Band 12 bypass**, **Band 12 linear**, **Band 12 wall**, **Band 12 straight line**, **Band 12 shelf width**, **Band 12 stands out**, **Band 12 spread**, **Band 12 highs sooner**, **Band 12 stands out by the key**, **Band 12 flat top**, **Band 12 narrows with gain**, **Band 12 curve**, **Band 12 gentler slope**, **Band 12 finds its threshold**, **Band 12 other unit**, **Band 12 further unit**, **Band 12 listens elsewhere**, **Band 12 listens at**, **Band 12 listening width**, **Band 12 listens to**, **Band 12 share of the whole sound**, **Band 12 only hits**.
- **Band 13**, **Band 13 shape**, **Band 13 frequency**, **Band 13 gain**, **Band 13 width**, **Band 13 slope**, **Band 13 part**, **Band 13 follows level**, **Band 13 threshold**, **Band 13 range**, **Band 13 reach**, **Band 13 attack**, **Band 13 release**, **Band 13 over or under**, **Band 13 against the whole sound**, **Band 13 key**, **Band 13 bypass**, **Band 13 linear**, **Band 13 wall**, **Band 13 straight line**, **Band 13 shelf width**, **Band 13 stands out**, **Band 13 spread**, **Band 13 highs sooner**, **Band 13 stands out by the key**, **Band 13 flat top**, **Band 13 narrows with gain**, **Band 13 curve**, **Band 13 gentler slope**, **Band 13 finds its threshold**, **Band 13 other unit**, **Band 13 further unit**, **Band 13 listens elsewhere**, **Band 13 listens at**, **Band 13 listening width**, **Band 13 listens to**, **Band 13 share of the whole sound**, **Band 13 only hits**.
- **Band 14**, **Band 14 shape**, **Band 14 frequency**, **Band 14 gain**, **Band 14 width**, **Band 14 slope**, **Band 14 part**, **Band 14 follows level**, **Band 14 threshold**, **Band 14 range**, **Band 14 reach**, **Band 14 attack**, **Band 14 release**, **Band 14 over or under**, **Band 14 against the whole sound**, **Band 14 key**, **Band 14 bypass**, **Band 14 linear**, **Band 14 wall**, **Band 14 straight line**, **Band 14 shelf width**, **Band 14 stands out**, **Band 14 spread**, **Band 14 highs sooner**, **Band 14 stands out by the key**, **Band 14 flat top**, **Band 14 narrows with gain**, **Band 14 curve**, **Band 14 gentler slope**, **Band 14 finds its threshold**, **Band 14 other unit**, **Band 14 further unit**, **Band 14 listens elsewhere**, **Band 14 listens at**, **Band 14 listening width**, **Band 14 listens to**, **Band 14 share of the whole sound**, **Band 14 only hits**.
- **Band 15**, **Band 15 shape**, **Band 15 frequency**, **Band 15 gain**, **Band 15 width**, **Band 15 slope**, **Band 15 part**, **Band 15 follows level**, **Band 15 threshold**, **Band 15 range**, **Band 15 reach**, **Band 15 attack**, **Band 15 release**, **Band 15 over or under**, **Band 15 against the whole sound**, **Band 15 key**, **Band 15 bypass**, **Band 15 linear**, **Band 15 wall**, **Band 15 straight line**, **Band 15 shelf width**, **Band 15 stands out**, **Band 15 spread**, **Band 15 highs sooner**, **Band 15 stands out by the key**, **Band 15 flat top**, **Band 15 narrows with gain**, **Band 15 curve**, **Band 15 gentler slope**, **Band 15 finds its threshold**, **Band 15 other unit**, **Band 15 further unit**, **Band 15 listens elsewhere**, **Band 15 listens at**, **Band 15 listening width**, **Band 15 listens to**, **Band 15 share of the whole sound**, **Band 15 only hits**.
- **Band 16**, **Band 16 shape**, **Band 16 frequency**, **Band 16 gain**, **Band 16 width**, **Band 16 slope**, **Band 16 part**, **Band 16 follows level**, **Band 16 threshold**, **Band 16 range**, **Band 16 reach**, **Band 16 attack**, **Band 16 release**, **Band 16 over or under**, **Band 16 against the whole sound**, **Band 16 key**, **Band 16 bypass**, **Band 16 linear**, **Band 16 wall**, **Band 16 straight line**, **Band 16 shelf width**, **Band 16 stands out**, **Band 16 spread**, **Band 16 highs sooner**, **Band 16 stands out by the key**, **Band 16 flat top**, **Band 16 narrows with gain**, **Band 16 curve**, **Band 16 gentler slope**, **Band 16 finds its threshold**, **Band 16 other unit**, **Band 16 further unit**, **Band 16 listens elsewhere**, **Band 16 listens at**, **Band 16 listening width**, **Band 16 listens to**, **Band 16 share of the whole sound**, **Band 16 only hits**.
- **Band 17**, **Band 17 shape**, **Band 17 frequency**, **Band 17 gain**, **Band 17 width**, **Band 17 slope**, **Band 17 part**, **Band 17 follows level**, **Band 17 threshold**, **Band 17 range**, **Band 17 reach**, **Band 17 attack**, **Band 17 release**, **Band 17 over or under**, **Band 17 against the whole sound**, **Band 17 key**, **Band 17 bypass**, **Band 17 linear**, **Band 17 wall**, **Band 17 straight line**, **Band 17 shelf width**, **Band 17 stands out**, **Band 17 spread**, **Band 17 highs sooner**, **Band 17 stands out by the key**, **Band 17 flat top**, **Band 17 narrows with gain**, **Band 17 curve**, **Band 17 gentler slope**, **Band 17 finds its threshold**, **Band 17 other unit**, **Band 17 further unit**, **Band 17 listens elsewhere**, **Band 17 listens at**, **Band 17 listening width**, **Band 17 listens to**, **Band 17 share of the whole sound**, **Band 17 only hits**.
- **Band 18**, **Band 18 shape**, **Band 18 frequency**, **Band 18 gain**, **Band 18 width**, **Band 18 slope**, **Band 18 part**, **Band 18 follows level**, **Band 18 threshold**, **Band 18 range**, **Band 18 reach**, **Band 18 attack**, **Band 18 release**, **Band 18 over or under**, **Band 18 against the whole sound**, **Band 18 key**, **Band 18 bypass**, **Band 18 linear**, **Band 18 wall**, **Band 18 straight line**, **Band 18 shelf width**, **Band 18 stands out**, **Band 18 spread**, **Band 18 highs sooner**, **Band 18 stands out by the key**, **Band 18 flat top**, **Band 18 narrows with gain**, **Band 18 curve**, **Band 18 gentler slope**, **Band 18 finds its threshold**, **Band 18 other unit**, **Band 18 further unit**, **Band 18 listens elsewhere**, **Band 18 listens at**, **Band 18 listening width**, **Band 18 listens to**, **Band 18 share of the whole sound**, **Band 18 only hits**.
- **Band 19**, **Band 19 shape**, **Band 19 frequency**, **Band 19 gain**, **Band 19 width**, **Band 19 slope**, **Band 19 part**, **Band 19 follows level**, **Band 19 threshold**, **Band 19 range**, **Band 19 reach**, **Band 19 attack**, **Band 19 release**, **Band 19 over or under**, **Band 19 against the whole sound**, **Band 19 key**, **Band 19 bypass**, **Band 19 linear**, **Band 19 wall**, **Band 19 straight line**, **Band 19 shelf width**, **Band 19 stands out**, **Band 19 spread**, **Band 19 highs sooner**, **Band 19 stands out by the key**, **Band 19 flat top**, **Band 19 narrows with gain**, **Band 19 curve**, **Band 19 gentler slope**, **Band 19 finds its threshold**, **Band 19 other unit**, **Band 19 further unit**, **Band 19 listens elsewhere**, **Band 19 listens at**, **Band 19 listening width**, **Band 19 listens to**, **Band 19 share of the whole sound**, **Band 19 only hits**.
- **Band 20**, **Band 20 shape**, **Band 20 frequency**, **Band 20 gain**, **Band 20 width**, **Band 20 slope**, **Band 20 part**, **Band 20 follows level**, **Band 20 threshold**, **Band 20 range**, **Band 20 reach**, **Band 20 attack**, **Band 20 release**, **Band 20 over or under**, **Band 20 against the whole sound**, **Band 20 key**, **Band 20 bypass**, **Band 20 linear**, **Band 20 wall**, **Band 20 straight line**, **Band 20 shelf width**, **Band 20 stands out**, **Band 20 spread**, **Band 20 highs sooner**, **Band 20 stands out by the key**, **Band 20 flat top**, **Band 20 narrows with gain**, **Band 20 curve**, **Band 20 gentler slope**, **Band 20 finds its threshold**, **Band 20 other unit**, **Band 20 further unit**, **Band 20 listens elsewhere**, **Band 20 listens at**, **Band 20 listening width**, **Band 20 listens to**, **Band 20 share of the whole sound**, **Band 20 only hits**.
- **Band 21**, **Band 21 shape**, **Band 21 frequency**, **Band 21 gain**, **Band 21 width**, **Band 21 slope**, **Band 21 part**, **Band 21 follows level**, **Band 21 threshold**, **Band 21 range**, **Band 21 reach**, **Band 21 attack**, **Band 21 release**, **Band 21 over or under**, **Band 21 against the whole sound**, **Band 21 key**, **Band 21 bypass**, **Band 21 linear**, **Band 21 wall**, **Band 21 straight line**, **Band 21 shelf width**, **Band 21 stands out**, **Band 21 spread**, **Band 21 highs sooner**, **Band 21 stands out by the key**, **Band 21 flat top**, **Band 21 narrows with gain**, **Band 21 curve**, **Band 21 gentler slope**, **Band 21 finds its threshold**, **Band 21 other unit**, **Band 21 further unit**, **Band 21 listens elsewhere**, **Band 21 listens at**, **Band 21 listening width**, **Band 21 listens to**, **Band 21 share of the whole sound**, **Band 21 only hits**.
- **Band 22**, **Band 22 shape**, **Band 22 frequency**, **Band 22 gain**, **Band 22 width**, **Band 22 slope**, **Band 22 part**, **Band 22 follows level**, **Band 22 threshold**, **Band 22 range**, **Band 22 reach**, **Band 22 attack**, **Band 22 release**, **Band 22 over or under**, **Band 22 against the whole sound**, **Band 22 key**, **Band 22 bypass**, **Band 22 linear**, **Band 22 wall**, **Band 22 straight line**, **Band 22 shelf width**, **Band 22 stands out**, **Band 22 spread**, **Band 22 highs sooner**, **Band 22 stands out by the key**, **Band 22 flat top**, **Band 22 narrows with gain**, **Band 22 curve**, **Band 22 gentler slope**, **Band 22 finds its threshold**, **Band 22 other unit**, **Band 22 further unit**, **Band 22 listens elsewhere**, **Band 22 listens at**, **Band 22 listening width**, **Band 22 listens to**, **Band 22 share of the whole sound**, **Band 22 only hits**.
- **Band 23**, **Band 23 shape**, **Band 23 frequency**, **Band 23 gain**, **Band 23 width**, **Band 23 slope**, **Band 23 part**, **Band 23 follows level**, **Band 23 threshold**, **Band 23 range**, **Band 23 reach**, **Band 23 attack**, **Band 23 release**, **Band 23 over or under**, **Band 23 against the whole sound**, **Band 23 key**, **Band 23 bypass**, **Band 23 linear**, **Band 23 wall**, **Band 23 straight line**, **Band 23 shelf width**, **Band 23 stands out**, **Band 23 spread**, **Band 23 highs sooner**, **Band 23 stands out by the key**, **Band 23 flat top**, **Band 23 narrows with gain**, **Band 23 curve**, **Band 23 gentler slope**, **Band 23 finds its threshold**, **Band 23 other unit**, **Band 23 further unit**, **Band 23 listens elsewhere**, **Band 23 listens at**, **Band 23 listening width**, **Band 23 listens to**, **Band 23 share of the whole sound**, **Band 23 only hits**.
- **Band 24**, **Band 24 shape**, **Band 24 frequency**, **Band 24 gain**, **Band 24 width**, **Band 24 slope**, **Band 24 part**, **Band 24 follows level**, **Band 24 threshold**, **Band 24 range**, **Band 24 reach**, **Band 24 attack**, **Band 24 release**, **Band 24 over or under**, **Band 24 against the whole sound**, **Band 24 key**, **Band 24 bypass**, **Band 24 linear**, **Band 24 wall**, **Band 24 straight line**, **Band 24 shelf width**, **Band 24 stands out**, **Band 24 spread**, **Band 24 highs sooner**, **Band 24 stands out by the key**, **Band 24 flat top**, **Band 24 narrows with gain**, **Band 24 curve**, **Band 24 gentler slope**, **Band 24 finds its threshold**, **Band 24 other unit**, **Band 24 further unit**, **Band 24 listens elsewhere**, **Band 24 listens at**, **Band 24 listening width**, **Band 24 listens to**, **Band 24 share of the whole sound**, **Band 24 only hits**.

And what Auto gain has heard, once you press **By this sound**: how much there is round each pitch beside music's average, and how much of it is in the middle.

- **Sound at 31 Hz**, **Sound at 63 Hz**, **Sound at 125 Hz**, **Sound at 250 Hz**, **Sound at 500 Hz**, **Sound at 1 kHz**, **Sound at 2 kHz**, **Sound at 4 kHz**, **Sound at 8 kHz**, **Sound at 16 kHz**
- **Middle at 31 Hz**, **Middle at 63 Hz**, **Middle at 125 Hz**, **Middle at 250 Hz**, **Middle at 500 Hz**, **Middle at 1 kHz**, **Middle at 2 kHz**, **Middle at 4 kHz**, **Middle at 8 kHz**, **Middle at 16 kHz**

A band a host switches on appears on the picture; the bands are counted there from the lowest pitch up, not by these numbers.

## Troubleshooting

**Nothing changes when I add a band.** A new bell has no gain until its dot is dragged up or down.

**The sound is late.** Linear phase is: the pill on the header says by how much. With the phase Analog it is 64 samples. As filters there is none, unless a band follows the level and **They hear ahead by** is set.

**A band will not follow the level.** Only a bell, a shelf or a tilt can: a cut, a notch, a band pass and an all pass have no gain to move.

**Key does nothing.** Route a track to the plugin's sidechain in your host first, or pick what it takes in the pill beside Key: another DAP plugin, a pulse at the tempo, or the notes played to it (send MIDI to Kit EQ in your host). A pulse beats only while the song plays. **How loud it is taken**, in the same list, turns it up or down.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kit EQ, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kit EQ from the list. Picking it there also works on its own: Kit EQ is then switched on for you.

What you hear from Kit EQ is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Kit EQ makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kit EQ". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Kit EQ's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit EQ start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit EQ alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit EQ's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit EQ stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kit EQ in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit EQ starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit EQ alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit EQ's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit EQ needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
