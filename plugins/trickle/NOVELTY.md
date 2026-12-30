# What is new about Trickle

## What is new

Trickle is a gate whose rhythm is a dripping tap, and the sound it cuts is the water. How loud the part is played is how much water runs into the tap, a hanging drop on a spring as physicists model a leaking faucet, and each drop that falls opens the gate for as long as the drop is big, and with Weight as far. Played hard, the water runs freely and the drops fall evenly, so the part is chopped on the Rate like any gate; played softly, less water runs and the water left swinging at the tap after each drop decides when the next one goes, so the cuts fall long, short, short, then in pairs, then never the same twice. Louder is turns that round, so the harder it is played the wilder it drips. The tap is hurried or slowed so that its drops still come at the song's Rate on average, whatever the flow. Another track can be the water through the sidechain, so a drum part can pour while a pad is cut by the drops. The rhythm is not drawn from a list or a random number, and it is not set by hand: it is what a leaking tap does with what is played into it.

## Nearest existing things

- **Drip Feed**, this line's own instrument (`plugins/drip-feed`): the same tap, with a key held as the water and a ping for each drop, and Unrest set by hand. Trickle takes the tap to an effect, where the flow is the sound's own loudness and what each drop does is open a gate on the sound. Its leftover "the flow as a sidechain's level, so a track pours the water and the taps drip in answer" is what Trickle is, with the track's own level as well.
- **Ableton Chaos Effects, Stutter Switch** (https://www.ableton.com/en/packs/chaos-effects/, and in the Max for Live library, https://maxforlive.com/library/device/2949/chaos-effects): "a rhythmic gating and stuttering effect" in which the sound "is rhythmically 'switched' on and off by a stream of envelopes/gates", each switch cut into a fixed or randomly varying number of stutters, and "envelope following" shapes the gating. The nearest gate. Its rhythm is a generator with random counts, not a model, and nothing says the level sets how regular the rhythm is; in Trickle the level is the only thing that does.
- **Sinevibes Droplet** (https://www.kvraudio.com/product/droplet-by-sinevibes): a "raindrop delay", 32 delays in series with each one's time and pan randomised from a seed chosen at load. Drops by name, a delay by what it does: nothing is gated and nothing forms a drop.
- **DaisySP Drip** (https://electro-smith.github.io/DaisySP/classdaisysp_1_1_drip.html), Perry Cook's physical model of the sound of dripping water: a sound source begun by a trigger, with no sound in. How a drop sounds, never when the next falls.
- **Finneganeganegan Droplets** (https://www.kvraudio.com/product/droplets-by-finneganeganegan): a physics sequencer of drippers whose drops bounce on bars a person places, at an interval set by hand. No sound in, and nothing forms a drop.
- Gates in time with the song (trance gates, step gates, shapers drawn on a grid) and chaotic modulators (a logistic map or an attractor as an LFO, which a modular patch could put to a gate's rate and an envelope follower to the map's parameter): a pattern drawn or a map's numbers. No product was found that puts the two together, and a map is not a tap: a map has no Rate it keeps on average as the flow changes, and no drop whose size says how long it holds.

## Where I looked

- KVR and the makers' catalogues, by what it does: rhythmic gates, stutter gates, trance gates, chaos gates, drip and raindrop effects (Droplet, Droplets, Chaos Effects, the trance gates listed on plugins4free).
- The web for a gate whose rhythm comes from a chaotic system, for one whose rhythm follows the input's level, and for a dripping or leaky faucet as an effect, a synth module or a patch: a VCV Rack thread on synthesising drips, DaisySP's Drip, Csound's dripwater, a modular's liquid sounds. Every drip found is a sound and not a rhythm cut into another sound.
- GitHub: a ChaosTrigger repository turned up and could not be read (the site refused the fetch for its rate), so what it does is not known. Its name says triggers from chaos, and if those gate a sound by its own level it would be near.
- Papers: Drip Feed's search (Shaw's model, Sakharwade and Dasgupta's faucet made into a tune, the bubble sound papers) and a DAFx 2025 paper that came up for chaotic audio processing, not read beyond its title.
- Patents, by technique: a gate's pattern made by a chaotic system with a parameter set by the input's amplitude. Nothing came up near it.
- Before this, the run set out to make an echo whose repeats are retuned to the note being played now, so they never clash with it, and dropped it for US 7,514,620 (Apple), which claims shifting one signal's pitch toward a wanted relation with a reference signal and looks in force until 2027 (`ideas/backlog.md`, Dropped).

## What would change this

A gate or a stutter whose rhythm is a model of a drop forming and falling, or any chaotic system, with the sound's own level as its parameter. ChaosTrigger, unread, is the likeliest; then a Max for Live device or a modular patch shared on a forum, which the search reached only as far as the web's own search does.

## Against the best of its kind

The best gates in time with a song are Cableguys VolumeShaper (its shapes drawn on the bar) and Xfer LFOTool; `benchmark.json` has both, looked up.

- **The picture**: meets. The tap with its drop hanging as the sound has it, the water running in as the level, and each drop as it fell and the gate it opened, running across the glass. The leaders draw the shape a person has drawn, which is the rhythm; here nobody draws the rhythm, and the picture is where it is seen.
- **Precision**: meets. Every value can be typed, dragged finely and set back with one gesture.
- **Compare and recover**: meets: undo, redo and A and B, kept with the project.
- **Explains itself**: meets: every setting has a line.
- **Fits the screen**: meets.
- **Character**: meets: the house look, purple for what is held.
- **Presets**: under. Six, where the leaders ship hundreds of shapes.

Under the bar, as the kit is: there is no modulation.

Under the bar in itself:

- A rhythm cannot be drawn, by design, and it keeps the Rate on average but is not held to the beat: drops drift against the bar and a pattern starts where the water first came, not on a downbeat.
- There is one gate for the whole sound, as wide as both sides: no bands, no middle and sides apart.
- The level is read as it is, with no look ahead, so the edge of a drop is not lined up with a hit in the sound.
- Nobody has listened to it yet.
