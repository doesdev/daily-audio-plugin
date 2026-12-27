# What is new about Drip Feed

## What is new

Drip Feed is an instrument whose every key is a dripping tap. Each key held runs the dripping faucet as physicists model it, a hanging drop on a spring that water runs into, and every drop that falls sounds the key, as a bubble's ping that climbs a little as it rings. With plenty of water the drops fall evenly. With less, the water left swinging at the tap after each drop decides when the next one goes, and the drops fall long, short, short; then never alike; then in fives; then as a dotted note and the short one after it; then never alike again. One setting, Unrest, walks through all of them, and the faucet is hurried or slowed so that its drops still come at the song's Rate on average. A harder key can drip with more unrest, and each key can run at a pace a little its own, so a chord's taps drift apart. The rhythm is not drawn from a list or a random number: it is what a leaking tap does.

The drops need not be water. Given a sound, each drop rings with every mode found in it, on the key; or it is a slice of the sound, from later in it the bigger the drop. So the tap decides not only when the next piece of a sound is heard but which piece it is, and one Unrest gives both the rhythm and the order.

## Nearest existing things

- **Finneganeganegan Droplets** (https://www.kvraudio.com/product/droplets-by-finneganeganegan, review https://www.databroth.com/blog/droplets-review): a physics sequencer whose drippers let droplets fall onto bars that a person places, each bounce a note, the bar's size its pitch. The nearest in spirit and in name. Its drippers drip at an interval set by hand and the rhythm comes from where the drops bounce; nothing in it forms a drop, and nothing goes from steady to threes to never alike as the water runs slower. Drip Feed has no bars and no bounces: the timing is the tap's own.
- **A simple experiment demonstrating the connection between chaos and music**, Sakharwade and Dasgupta (https://arxiv.org/abs/1411.5334), and its write-up (https://www.vice.com/en/article/78xe74/physicists-use-a-leaky-faucet-to-find-chaos-in-music): a real leaking faucet recorded, its drop intervals turned into notes of a pentatonic scale and played back from MATLAB. A recording made into a piece, not an instrument, and the intervals set the pitch where here they are the rhythm.
- **Tsung-Lin Hsieh's project** at Illinois (https://courses.physics.illinois.edu/phys406/sp2017/Student_Projects/Spring12/Tsung-Lin_Hsieh_P406_Project_Report_Sp12.pdf): music made from measured drip data. Data, not a model played from keys.
- **John Gibson's Driptick** (https://johgibso.pages.iu.edu/pieces/driptick.html): a fixed piece of recorded faucet drips and clocks.
- **Newfangled Audio and Eventide Pendulate** (https://www.musicradar.com/music-tech/synths/fantastic-free-plugins-pendulate): a chaotic system, a double pendulum, as an oscillator. Chaos as a tone, where here it is a rhythm.
- **SoundGhost Cascade** (https://www.kvraudio.com/product/cascade-by-soundghost/details) and **xoxos Water** (https://www.kvraudio.com/product/water-by-xoxos): rain and water as instruments, by recordings scattered at random and by a synth of water sounds. Neither has a dripping model behind its timing.
- Chaotic maps sonified (the logistic map, https://medium.com/coemeta/the-logistic-map-the-onset-of-chaos-sonified-46fd73e25965) and chaotic modulators (Sinevibes Drift): a map's numbers turned into pitches or a control, not a tap that drips at a tempo.

## Where I looked

- KVR, by what it does: water and drip instruments (Droplets, Water, Cascade, Waterstream, Splash, Droplet by Sinevibes, a delay of randomised lines).
- The web for a dripping or leaky faucet as a synthesizer, plugin, Max or Pure Data patch, Eurorack or VCV Rack module: a VCV Rack thread on synthesizing drips with stock modules, a Eurorack drum voice called Drips (an analogue drum, nothing to do with water), a random walk module.
- GitHub and the papers on synthesizing drops and bubbles (Cornell's bubble sounds, Harmonic Fluids, Sounding Liquids): how a drop sounds, never when the next one falls.
- Papers on the dripping faucet as a chaotic system (Shaw's mass and spring, Coullet, Mahadevan and Riera's model, student theses at Wooster and Georgia Tech, Calahan's experiment) for the model, and for any use of it in music: only the recorded experiments above.
- Google Patents, by technique (a rhythm made by a chaotic dripping model, an instrument actuated by liquid): a liquid actuated electronic musical device (US 6,696,634) that real water plays, and old rhythm generators. Nothing on a simulated drip.

## What would change this

An instrument or module that runs a dripping faucet's mass and spring, or any model of a drop forming and falling, and sounds each drop as a note from a key held, with the flow as what is played. A drip model in a Max for Live device or a modular patch shared on a forum would be the likeliest place, and that was searched only as far as the web's own search reaches. A sequencer that walks a chaotic map from steady through period doubling to chaos as its rhythm at a tempo would be near too, though a map is not a tap.

## Against the best of its kind

- **The picture**: exceeds. The whole tree of the faucet's rhythms by Unrest, worked out by the sound's own sums, with the pattern of the setting now laid on the Rate and the drop at the tap. Droplets draws its drops and bars, which says where a note falls next and not what a setting does to the rhythm.
- **Precision**: meets. Every value can be typed, dragged finely and set back with one gesture.
- **Compare and recover**: meets, as Pendulate does, and forgotten when the editor closes, as the kit is.
- **Explains itself**: meets, and the picture names the pattern.
- **Fits the screen**: meets.
- **Character**: meets: the house look, purple for what is held.
- **Presets**: under. Fourteen, where Pendulate has over two hundred.

Under the bar, as the kit is: A and B and the undo history are forgotten when the editor is closed, and there is no modulation.

Under the bar in itself:

- With no sound brought in there is one voice for every drop, a sine that climbs. There is no filter, no envelope beyond Ring, and no modulation.
- Where in a sound the slices are taken from follows the drop's size and nothing else: a person cannot set the first place, the last, or the points between as a slicer lets them, and a slice does not start on a hit of the sound's own.
- A body is only as good as what falling tones can say of a sound. A bell, a string or a block of wood comes back as itself; a voice comes back as its vowel, and noise is mostly lost.
- The rhythm keeps the Rate on average and is not held to the beat: drops drift against the bar, and a pattern does not start on a downbeat unless the key is struck on one.
- Unrest walks the tree in the order the model gives it, threes before pairs, with windows where it breaks and windows where it settles into fives; a person cannot reorder them.
- A key struck between the forty points the faucet is worked out at starts from the nearest point, so a pattern there takes a few drops to settle.
- Pitch bend does nothing.
- Nobody has listened to it yet.
