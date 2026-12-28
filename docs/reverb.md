# Reverberation

Why `kit_dsp::Reverb` is built the way it is, what it is measured by, and where it is under the best. Read 3 December 2026; the papers and pages are listed at the end.

## What the best is

Two kinds of leader, and they are good at different things.

The published research (Aalto, Erlangen, CCRMA) has turned the feedback delay network from a craft into something that can be measured: how fast a room turns from echoes into a smooth wash, how closely its decay time can be set at each pitch, and how to keep any one pitch from ringing on. A decay time 5% off is about what an ear can tell, and that is the figure the accurate designs aim under.

The products people pay for (FabFilter Pro-R 2, the Valhalla line, Relab, LiquidSonics) add what makes a reverb usable in a mix: decay time drawn as a curve over pitch, an equaliser after the room, a sense of distance, ducking under the dry sound, a gate, freeze, and styles that are deliberately not clean (a plate, an old digital box).

## How ours is built

Eight channels wide, in two parts.

**A diffuser with no feedback.** Five steps; in each, every channel is delayed by a different amount, the channels are shuffled with some turned over, and a Hadamard mix spreads each echo over all eight. One echo in is 32,768 out. The older way, a row of allpass filters, builds density by feedback and rings like metal when it is turned up; this has no feedback to ring.

**A loop that loses nothing but what it is told to, through a mix that scatters.** Eight delay lines of unlike lengths. What they give goes through a Householder mix and then one more step like the diffuser's, a different delay on every channel and a Hadamard mix, and back in. That step is the "scattering feedback matrix" of Schlecht and Habets, of which the velvet-noise matrix is one kind: a mix that spreads what goes round in time as well as across the lines. Until 3 December the loop was sixteen lines and the Householder mix alone. Eight with the scattering step measure as even (see the table) for six tenths of the work. All of the decay is in one filter on each line, and its loss in decibels is in proportion to the time once round by that line (the line and the middle of the scattering step), so every line dies away at the same rate (Jot's rule). That is what lets the time be set in seconds.

**Decay by pitch, drawn at one to ten points.** Five by default, at 63, 250, 1,000, 4,000 and 16,000 Hz, two octaves apart; a plugin may put its own (`Decay::at`, `Decay::of`), up to ten, which an octave apart from 31.5 Hz is the graphic equaliser the accurate designs put on each line. A smooth line runs through them all. Each is kept a third of an octave or more over the one before, from 20 Hz to what the rate can carry; asked for closer, or out of order, they are moved apart. Each line's filter is a gain, a shelf for the lowest point and one for the highest, and a bell for each of the others, as wide as the ways to its two neighbours make it. Where two points stand over two octaves apart one more bell goes halfway, and where an end's neighbour is near, or a narrow point stands past it, the shelf moves out beyond it, so that the line levels off where it is drawn to. A point may be given a width of its own, a quarter of an octave to four, the ends and the middle as well: it then stands off the line the others make, as a bell, which is how a plugin draws a narrow dip at one pitch, or a broad one. How high the line and those bells stand is solved for together, since a bell reaches the points beside it.

**A point can be a notch or a shelf too** (`Stands`). A bell is the wider the further it stands off the line: a quarter of an octave at a tenth of the room's time leaves a third of the time a third of an octave away. A notch is drawn in by as much as it is deep, so that at the edge of its width the room rings for three quarters of what it would, and half as far out again for all but a twentieth. A shelf in the middle is two shelves turned opposite ways, one at each edge of its width, with the time level between them. A step of that kind falls 12 dB an octave at the most, so a shelf stands off the line by up to 8 dB each time round for each octave it is wide, and one asked for more is rounded, as a bell is; before that rule the fit leapt about from one setting to the next. The steps are a little gentler than they could be, since beside a steeper one the room rang for up to a tenth longer than it was asked to.

**A point can be moved, added or taken away while the room rings.** Inside a line one filter may cut by 60 dB what the next lifts by as much, and as they moved the least slip between the two was lifted too: until 28 December a room with narrow points thrown about came out at up to 25 times what it should. What each filter remembers is now put over into what means the same under its new numbers (the charge of the two integrators of the same filter made as a state variable one). Where there are filters more or fewer, or one has gone somewhere else altogether, the new ones begin empty and the line goes from the old to the new over 10 ms with both running. An empty line cannot ring up, since it gives less than it is given at every pitch.

The gains are the ones that come nearest, all at once (least squares), to what is asked at every point and at three pitches between each two, the points counting four times as much. They are found by trying: each try measures what every filter really gives at every one of those pitches and solves again, since a filter's reach is not in proportion once its gain is large. A line that would lose less than two fifths of the least it was asked to anywhere, or gain, is turned down. A room with narrow points that would come to that is fitted again with those points reaching less far, up to three times more.

**How far off it is, and making way.** `Room.distance` is 1 for the room alone, which is what it was, to the last bit; nearer, the first echoes of the diffuser are heard by themselves and the room after them is lower. `MakeWay` is a gain for the room by what the sound is doing: `duck_db` while it is there, back over `back_ms`, and shut `gate_ms` after it stops. It goes by the sound's own fall and not by a level set by hand, so a quiet take is ducked as a loud one is.

**Lines that wander.** Two of the eight change length slowly, each at its own pace, by well under a millisecond. Dattorro did this to stop a tail ringing, and the mix carries the wander to every line. A wandering line is read between two samples through an allpass, which delays by a part of a sample and loses nothing at any pitch. Until 3 December it was read along a curve drawn through the samples, which dulls the top a little every time round: a frozen room that wandered lost 3.8 dB in a minute, and a long tail fell faster at the top than was asked. Now it loses under half a dB.

**The lines of a step are kept as one.** A sample of each side by side, so a write is eight neighbours in memory and not eight places, and a line whose length is a whole number of samples and is not moving, which is six of the loop's eight and all of the diffuser's unless the size is gliding, is read without working out where between two samples it is. That, and a wander that swings on two arcs in place of a sine worked out four times a sample, took the room from 4.0% of a core to 1.4% (`docs/performance.md`), with every measure below as it was; the scattering loop then took it to 0.9%.

**A predelay before it all.** `set_predelay` holds the sound back before the room, by 0 to 250 ms, none unless it is asked for. It is kept at the host's own rate, so it is a whole number of the host's samples whatever rate the room runs at, and at nought the room is what it was without one, to the last bit. Moved while something sounds, it is read at the old place and at the new and fades from one to the other in 30 ms, by a curve with no corner in it: a read that slid there would bend the pitch of all it held, and one that jumped clicks (51 dB under a low note, over 5 kHz, where the fade adds nothing to what is there with it still). Dragged, it fades from place to place and ends exactly where it was let go. While the room is frozen what is played is not kept in it, or the last of it would come in once the room was let go. It is apart from the room's other settings because moving it costs nothing, where setting a room works out its filters.

**Freeze.** The loop's filters are stepped round and nothing is let in.

**Styles.** `Room.style` says what the room is made of. The decay is the same filters in every one, so each falls in the times that are drawn. Clean is the room above, to the last bit. A change of style fades the room out, empties it and fades the new one in, 25 ms each way.

- **Plate.** The plates that studios used are steel, about two metres by one and half a millimetre thick. A bend in a plate travels faster the higher it is pitched: how fast its energy goes at a pitch is twice the root of the stiffness times the angular frequency, and the stiffness of half a millimetre of steel comes to 0.764 square metres a second (Bilbao). So a tap arrives as a chirp, top first, and there are no echoes to tell apart, since every distance has been smeared by the time it gets there. Here each of the eight channels goes through 48 first order allpasses, tuned so that each pitch is as much later than 1 kHz as it would be over 0.45 to 1.6 metres of that steel, within a tenth from 80 to 500 Hz. What comes out of the diffuser is heard at once, where a room waits for its first echo.
- **Seventies.** What is written of the boxes of the time: twelve bit converters whose gain steps to fit the sound, rates of 20 to 24 kHz, about 10 or 11 kHz of top, few echoes to begin with, and delays that move to hide how few there are. Here the room runs at half of 44.1 or 48 kHz, is cut off to match, begins with fewer of the diffuser's steps, reads what it is given to twelve bits against one of a few gains (about 72 to 75 dB under the sound at any level, and silence stays silent), and all eight lines move, by whole samples.
- **Eighties.** Up to 15 kHz, no grain, and all eight lines swing wider and smoothly: a held note is a slow chorus.

They are made from what is written about such things and what a plate's sums say. None was measured against the real thing, and none is called by the name of one.

**Walls.** `Room.shape` gives a plan: a box, a long and tall one, a fan, a ring of ten walls, a passage. The first reflections are worked out by mirrors: each wall stands for a copy of the sound as far behind it as the sound is in front, a copy of a copy for a second wall and so on up to three, and one counts only where its way to the ear meets the wall between the wall's own ends. The 28 loudest at each ear are kept, each as late, as far down and from as far round the head as its way is long and turned, with what the walls take worked out from the room's own decay at 1 and 6 kHz, and spread a little from the second wall on, since a wall is not a mirror. They grow later with `size`, and move with `distance`. A plan that is moved fades from the old to the new in 30 ms. Left and right are exact mirrors of each other.

**Set from a recorded room.** Five points, as Kit Room asks for: more were tried on eight made rooms (27 December 2026), and six, eight or ten follow what was read more nearly (half as far out for the unevenest) and are no nearer the times the rooms were made with, a third further for one. What is read has a few per cent of chance in it, and that is what the rest of the points go to. `likeness` is given an impulse response and gives back a `Room`, a predelay, and how loud each of the two is by pitch for an equaliser after the room to make up. That is settings, to be moved like any others, with nothing of the recording in them. With it comes `echoed`, the same room begun with the recording's own first echoes. It is read and matched like this.

- **How long it rings** is read at every third of an octave from 31.5 Hz to 16 kHz. The power of a band half an octave wide is followed down to where it goes under the recording's own noise, which is taken from its last tenth (Lundeby's way), and the time is the slope of what was still to come (Schroeder's), over 30 dB where there are as many and they are straight, and over 20 where they are not. A fall is not read from later than where 8 dB of the pitch has gone, so that a long faint tail behind a room is not taken for the room, and a pitch that comes out over 2.2 times as long or as short as its neighbour is left unread. The first echoes are often a slope of their own, so the slope is tried from seven starts and the first straight one is taken. A pitch with fewer than 15 dB clear of the noise is not read, and says so.
- **Where the points go** is worked out and not guessed: of all the places a point could stand, those that bring the line nearest to what was read, by dynamic programming.
- **How big, how far off and how late** have no sum. Rooms of ours at seven sizes and four distances are rung and the one whose first moments are nearest is kept: when it begins, how its energy is shared among the first few stretches of time, and how dense it is. Then closer round that one. It leans to the size a room of that time usually is, so that a long ring is not put in our smallest room.
- **Walls** are tried last, all five plans at five levels, and kept only if they bring it a good deal nearer. They are what answers for a real room beginning at once, where ours takes 29 to 76 ms to gather. The room begun with its own echoes has none.
- **Then ours is listened to in the same way,** and its times mended by what they came to, up to twice.

**Begun with its own echoes.** The first fifth of a second says which room it is, and no setting of ours comes near it: a plain stone room worked out by mirrors, with flat walls and nothing in it, was 17 dB out moment by moment. So `Echoed` has that part as it was recorded (`FirstEchoes`), for `Reverb::set_echoes` to play in the place of walls, and a room to go with it. `docs/decisions/0028-what-is-kept-of-a-recorded-room.md` has what is kept and why.

- **The echoes** begin 2.5 ms after the first arrival, so that the sound itself is not among them. Each is played by transform with its first part summed as it is, so nothing is late. What has to be worked out for that is worked out as it plays, each part before its echo is due, so a song that has just been opened begins with them and no block pays for them all. They are heard as recorded at any rate, and changed for others with no click.
- **The tail** is set to be as loud at each of nine octaves as the recording is from 150 ms on, by a filter on the way into the room, and its times are mended with the two heard together.
- **Where the one gives way to the other** is not a moment. Ours, rung alone, says what share of its own fall it has gathered at each moment, and the recording what share it still stands over the fall it settles to; the echoes are turned down by the one, held up by the other, and gone by 200 ms.

**Tried on real rooms** (28 December 2026): 103 impulse responses of about twenty places and 169 rooms of a library, none of them kept here. The times read were held to what another program reads (pyroomacoustics). Half the rooms are within 5% of it on average, where they were within 7 to 9 before what they showed up was mended: plates were read at twice their length for the hiss behind them, and halls half as long again in the lows. Now plates are within 10%, halls within 10% at 63 Hz and 8 at 125, and the middle within 2 to 4. The worst left are the insides of two cars and an oil tank, 21 to 57% out. After 20 ms the room begun with its own echoes keeps level with the recording to about half a dB through the middle. Four were turned down as no room (three drains and a very long tunnel). `cargo run --release -p kit-dsp --example likened -- FILE...` says the same of any others.

How far off it is, moment by moment in every octave over the first 0.4 s, with each octave's own level let go of, on rooms worked out by mirrors (the first three) or made:

| | By settings alone | With its own echoes | Of it kept |
|---|---|---|---|
| Stone, 9 by 6 by 4 m, 1.6 s | 16.8 dB | 2.5 dB | 130 ms |
| An office, 0.6 s | 9.3 dB | 2.5 dB | 146 ms |
| A chapel, 19 by 11 by 8 m, 2.5 s | 5.4 dB | 2.1 dB | 200 ms |
| A made hall, smooth from the start | 2.4 dB | 1.9 dB | 82 ms |
| A made small room, smooth from the start | 3.4 dB | 3.2 dB | 42 ms |

The times are as near either way. The last two have no echoes to tell apart, so there is little to gain.

A sweep that has not been made into an impulse response, music and hiss are told from a room and turned down: in a room every pitch begins together and falls. It allocates and takes two to four seconds, so it is for a thread of a side's own, and `likeness_while` stops it when the plugin is closed.

## What it is measured by

In `kit/dsp/src/reverb.rs`, each a test:

| Measure | What is held |
|---|---|
| Each line's loss at the five pitches | The time asked, within a fiftieth, at 44.1 to 192 kHz |
| The time between two of the five | Between their two times, give or take a tenth: no bump or dip of the filters' own |
| A hundred rooms drawn by chance, five points two fifths of an octave to nearly three apart | The fall between them within 5% of a straight line in half of them, 8.5% in nine of ten, 12% in all |
| Two hundred with narrow points among them, by chance | Every point met within 2% in 95 of 100, and within 10% in all |
| The distance | At 1 the room as it was, to the last bit; nearer, the first echoes over the room |
| Ducking and the gate | As deep as asked at any level, back in the time asked, shut the time asked after the sound stops |
| The lines against each other between the five | Within a twentieth for a hall, a twelfth for rooms with very unlike times |
| Decay time of what comes out (Schroeder's way) | Within a twentieth when one time is asked for every pitch |
| Echo density (Abel and Huang) | Over 0.7, which is heard as smooth, from a tenth of a second on at an ordinary size |
| Colour late against colour early, by third of an octave | No band more than 3 dB from the rest |
| The two sides | Alike by less than 0.1, and within a dB of each other |
| Frozen | Within 0.2 dB after half a minute, a loud sound put in meanwhile; with the lines wandering their furthest, within half a dB after a minute |
| The five pitches moved (five placings, an octave to more than three apart) | The time asked at each, within a fiftieth, and between two of them between their two times give or take a twentieth |
| Ten points an octave apart from 31.5 Hz, three shapes, at 44.1, 48 and 96 kHz | The time asked at every point, within a fiftieth, on every line |
| Any number of points from one to ten | The same; one point is one time at every pitch |
| A point with a width of its own, half an octave to four | The points still met within a fiftieth, and the narrower it is the less of it is left half an octave away |
| Ten points half an octave apart from 200 Hz, three shapes, three sizes | The time asked at every point, within a fiftieth, on every line |
| Two to five points far apart in time (ten to one between neighbours) | The time asked within 3% at each. Of 414 steep rooms drawn by chance with two to five points and none narrow, up to twelve to one, 9 miss one by more than 5%, where 45 did; with eight or more, close together, two in five still do |
| The fall between two points against a straight line from one to the other | Within 5% for ten points an octave apart, 3% closer than that, 5% for the hall at five |
| Sixty narrow bands of a flat four second tail, 200 Hz to 8 kHz, at four sizes, still and wandering | Their fall over the same stretch spread by 0.7 to 1.15 dB (one standard deviation); the sixteen-line loop was 0.54 to 1.24 |
| Pitches asked for too close, out of order or not numbers | Moved a third of an octave apart, in order, inside 20 Hz and what the rate carries; the room rings and dies |
| A change of size | A glide with no click |
| No predelay | The room without one to the last bit, set, moved, frozen, let go and reset, at 44.1 to 192 kHz, playing and rendering |
| A predelay of 0.02 to 250 ms, at the same rates both ways | The room as it would be had the sound come that many samples later, to the last bit |
| A predelay moved while a low note sounds: at once, by a hair, dragged and thrown about | What is over 5 kHz stays over 100 dB under the note; a move between two places where the note is the same sample is within 0.002 of no move |
| At 88.2, 96 and 192 kHz | The time asked at each pitch within a twentieth, the level of the plain rate within a dB, under a millisecond and a half later, nothing left over 34 kHz |
| A reset | Under 40 microseconds, and a click after it rings as in a new room |
| Another size | Every line gets to its new length and is still there, at 44.1 to 192 kHz |
| Every style | The times asked within 12% as heard, still and wandering, at every pitch it has; frozen, within half a dB after 20 seconds; into each and back at 44.1 to 192 kHz with no step more than half as steep again as the rooms' own; through all four and back, the room it was to the last bit |
| Plate | The time each pitch takes across the steel within a tenth of the sums, 80 to 500 Hz; begun within 10 ms where the clean room takes over 20; echo density over 0.8 from 15 ms on; as heard, 125 Hz at least 4 ms behind 1 kHz (10 measured) and that at least 1 ms behind 8 kHz (2.5 measured) |
| Seventies | Over 15 kHz, at least 30 dB less than the clean room at 44.1 to 192 kHz (56 to 89 measured); its grain 66 to 90 dB under a tone at any level (72 to 75 measured); silence out for silence in |
| Seventies and Eighties | A held 1 kHz bent off its pitch at least 6 dB more than by the clean room at half wander (11 measured), and with none what is bent at least 60 dB under it (72 measured) |
| Walls | Every reflection's time and level against the way it goes worked out by hand; everything inside the plan at every size and distance; no two shapes alike; what follows the first 400 ms within 0.05 dB of the room with none |
| A recorded room | Rooms made to known times, with noise 60 to 120 dB under them: each pitch over 100 Hz read within 12% and what one ring of a narrow band leaves to chance; ours then within 8% of what was read, on average (1.4 to 8% measured); a room of ours given back has its size within a fifth, its distance within 0.15 and its predelay within 6 ms |
| Begun with its own echoes | The first echoes are the recording's at one loudness, to a thousandth of their energy, without the sound itself; the first 0.4 s within 3.5 dB on average and under half as far off as by settings alone, with no moment 4.5 dB out where the one gives way to the other; what follows within 2 dB of the tone given; changed as it plays with no click; and a room that could have them and has none is what it was to the last bit |
| A room that cannot be met (the top in a twentieth of a second beside a minute, the largest size) | Every line's loss a number, and the room never grows |

It costs about 0.9% of one core at 48 kHz on the daily run's machine with five points and 1.35% with ten (4% until the lines were kept as one, 1.5% until the loop was eight lines and a mix that scatters), and a change of its settings 10 to 22 microseconds, so a plugin may move the decay every few milliseconds. On the owner's Windows machine on 27 December, before and after the finer fit: playing 0.62% and 0.7% of a core with five points, 0.93% and 0.95 to 1.0% with ten, about 0.07% more with the sound near; a change of settings 26 and 43 microseconds with five, and up to a tenth of a millisecond for a room that has to be fitted more than once. With ten points, some of them narrow, it came to 3 ms, so since that evening a room that is sounding is worked out a little a sample (`docs/performance.md`, "A room whose times are moved as it plays"): the same room to the bit, 2 to 35 ms later. With the styles, on the same machine at 48 kHz: clean 0.73%, a plate 1.13%, seventies 0.43%, eighties 0.77%, and walls 0.23 to 0.53% more; a plate with walls at 96 kHz, the most there is, 1.83%.

**Above 64 kHz it runs at half the host's rate** (a quarter above 128 kHz), between two of the oversampler's half-band filters, the same ones `docs/quality.md` describes. Run at the host's own 96 kHz the room's work was twice what it is at 48, about a tenth of a core, which is the whole of a plugin's budget; and nothing a room adds over 24 kHz is heard. Its pass band ends at 0.417 of the room's own rate, 20 kHz at 96 kHz and 18.4 kHz at 88.2, with 80 dB under from the far side of the half. The filters make the room start up to a millisecond and a half later, which is heard as a touch more predelay. Found when Stillroom, the first plugin on the room, went over the budget at 96 kHz.

**A reset marks the lines empty and does not clear them.** A host may reset a plugin on the audio thread, and clearing a large room's memory took a third of a millisecond at 96 kHz, longer than a buffer of 16 lasts (`docs/performance.md`, "dropouts at small buffers"). Each line counts what has been written since, and anything older reads as nought.

## Where it is under

- **Points stop a third of an octave apart**, where Pro-R 2's bands go anywhere. Ours are up to ten against its six, in the shapes it has and a shelf in the middle besides. A shelf both narrow and deep is rounded.
- **Rooms with points far and unevenly apart stray further between them** than the 5% an ear can tell: half of the hundred drawn by chance do somewhere, by a tenth at the worst.
- **A fall much shorter than the room is long cannot be met.** A large room's lines are a third of a second long. Asked to fall in a third of a second at the top beside two seconds lower down, a line would have to lose 60 dB in one pass at one pitch and little at the next, which second order filters cannot do. The nearest try is kept, and it is not near. Until 3 December the nearest try could be not a number at all, or could lose nothing between the five pitches and grow; now a try that is not a number is never kept, and a line whose filters could add up to a gain is turned down until they cannot (a shelf or a bell never gives more than the larger of its own gain and nothing). A plugin should make the room smaller as the times get shorter.
- **Half the pitches of its own, by the sums.** A loop holds as many pitches of its own a Hz as it is seconds long in all: 1.0 s now, where the sixteen lines came to 1.8. No measure tried shows it. Of a twenty second tail in the smallest room, where pitches stand furthest apart, the strongest pitch between 400 and 440 Hz stood 14 dB over the mean, against 19 dB for the sixteen lines, and in a room of ordinary size 9.5 dB against 14. But the sums say a very long tail in a very small room has fewer pitches to be made of, and that is a thing for an ear.
- **The wander evens a long tail, not the fall of narrow bands.** A flat four second room rung and split into sixty narrow bands: the bands' fall over the same stretch is spread no less with the lines wandering than still (see the table). But in the twenty second tail above, the mean stood 14 dB over the median with the lines still and 2 dB with them wandering: wandering fills in between a long tail's standing pitches, which is what it is for. A slowly turning mix beside it was planned, and is not built: neither the measures nor the owner's ear asked for more.
- **Nothing is tuned by ear or by training.** The lengths are scattered by rule. The research now trains small networks to be colourless; ours is checked for colour, not optimised for it.
- **A room set from a recording is near it and not it.** By settings alone the times and the tone are met, and the first reflections are those of the nearest of five plans. Begun with its own echoes it is the recording for a tenth of a second or so and a room of ours after that. How wide the tail is is not read: real rooms are nearly mono in the lows after the first moments (the two sides alike by 0.8 at 63 Hz, 0.6 at 250 and 0.4 at 500 on average, and by next to nothing over 1 kHz) and ours is as wide there as anywhere. The style is always Clean, and a room whose sound starts at once can begin later than it did (`Likeness::late_ms` says by how much). A room with two slopes, a short one and a long one behind it, is given one. A tail of fifteen seconds takes over ten to match, where a room takes under two. The echoes stay as they were whatever the size is moved to, and nothing in them crosses from one side to the other.
- **The styles are from reading, not from measuring one.** No plate and no old box was at hand. The walls are flat and take the same at every angle, a floor is no softer than a ceiling, and there are five plans and not any that is drawn.
- **Heard by one person, once.** The owner listened to the first demos (a hall, a small bright room, a long dark one, a hall with nothing wandering; hits and a sung phrase) on 3 December and had no notes. That was the loop of sixteen lines. A room drawn at ten points, the loop of eight lines that replaced it the same day, the styles and the walls have not been heard.

## What is next, in order

1. A person listens: the loop is a different loop from the one that was heard and passed, and the styles and the walls are new. `cargo run -p kit-test --example kit-demo -- OUT_DIR` renders the same five rooms on it, the three styles and the five plans.
2. A tail as narrow in the lows as real ones are, and a recording's width read. Then the styles tried as the plans are when a room is matched.
3. The same for Stillroom, which has a room too.

Done since this list was first written: the cost (4.0% to 0.9%: the lines kept as one, then eight lines and a mix that scatters in place of sixteen), decay points that can be moved, up to ten of them with widths of their own, as close as a third of an octave, and notches and shelves among them; a room set from recordings of real ones, and what it got wrong mended; the fall between points near a straight line; distance, ducking and a gate; a plate, two old boxes and walls; a room set from an impulse response, and begun with its own first echoes. The turning mix was weighed and left out.

## Read for this

- Geraint Luff, "Let's Write A Reverb", Signalsmith Audio, 2021: <https://signalsmith-audio.co.uk/writing/2021/lets-write-a-reverb>
- Schlecht and Habets, "Scattering in Feedback Delay Networks": <https://arxiv.org/pdf/1912.08888>
- Schlecht and Habets, "Accurate Reverberation Time Control in Feedback Delay Networks", DAFx 2017: <https://dafx.de/paper-archive/details/u4PbCcuhw94HZf0EWOML-g>
- Prawda, Schlecht and Välimäki, "Improved Reverberation Time Control for Feedback Delay Networks", DAFx 2019: <https://dafx.de/paper-archive/details/JbPmKKJc3yrN_fd36-MBoQ>
- Välimäki, Prawda and Schlecht, "Two-Stage Attenuation Filter for Artificial Reverberation", 2024: <https://cris.fau.de/publications/320208579>
- Dal Santo, Prawda, Schlecht and Välimäki, "Optimizing tiny colorless feedback delay networks", 2025: <https://arxiv.org/abs/2402.11216v4>
- Fagerström, Alary, Schlecht and Välimäki, "Velvet-Noise Feedback Delay Network", DAFx 2020: <https://acris.aalto.fi/ws/portalfiles/portal/52251303/DAFx2020_paper_23.pdf>
- Abel and Huang, "A Simple, Robust Measure of Reverberation Echo Density", AES 2006: <https://aes.org/publications/elibrary-page/?id=13819>
- Sean Costello, "Reverbs: Diffusion, allpass delays, and metallic artifacts", Valhalla DSP, 2011: <https://valhalladsp.com/2011/01/21/reverbs-diffusion-allpass-delays-and-metallic-artifacts/>
- Valley Audio, Plateau, on Dattorro's 1997 plate and why its lines are modulated: <https://valleyaudio.github.io/rack/plateau>
- FabFilter Pro-R 2 help: <https://www.fabfilter.com/help/pro-r/intro/fabfilterpror>, and on impulse responses <https://www.fabfilter.com/help/pro-r/using/irimport>
- On finding where a room's fall meets the noise (Lundeby and others, 1995), as compared at Inter-Noise 2014: <https://www.acoustics.asn.au/conference_proceedings/INTERNOISE2014/papers/p235.pdf>
- On setting a feedback delay network from a measured room, DAFx 2025: <https://www.dafx.de/paper-archive/2025/DAFx25_paper_17.pdf>
- Stefan Bilbao and Julian Parker, "Electromechanical effects" (plates and springs), in the DAFX book: <https://ccrma.stanford.edu/~bilbao/dafx10/electro.pdf>
- On the first digital reverberator (12 bits, 24 kHz, 19 taps), as its owner reads it: <https://www.preservationsound.com/the-emt-250-and-244-digital-reverbs/>
- Sound On Sound, on the hall box of 1978 and its settings: <https://www.soundonsound.com/reviews/ua-lexicon-224>
- Valhalla DSP, "ValhallaVintageVerb: the modes", 2023: <https://valhalladsp.com/2023/02/10/valhallavintageverb-the-modes/>
