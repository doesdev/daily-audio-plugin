# What is new about Slow Clap

## What is new

Slow Clap is an echo whose repeats listen to each other. Every sound is
answered by up to twelve voices, scattered across the beat, each with a
pace a little its own. Between one repeat and the next each voice moves
towards the others by how far out of step with them it is, the way a
clapping audience does, so the echo closes up from a clatter to a flam
to one beat. Whether it ever gets there is decided by how hard they
pull against how unlike their paces are: too little, and they never
agree. They can also settle into two, three or four camps spaced evenly
round the beat, so that a scatter turns into a rhythm nobody drew, or
be pushed apart, so that one clean echo comes undone. The voices stand
across the field and come in to the middle as they agree. Every repeat
is the sound itself, not shifted in pitch, and the same settings always
answer the same way.

The rule is an old one: Kuramoto's, for things that beat and hear each
other. What was not found anywhere is an effect that sets the times of
an echo's repeats by it.

## Nearest existing things

- **The Collective Rhythms Toolbox** (Lem, 2023,
  https://www.academia.edu/105456501/The_Collective_Rhythms_Toolbox_an_audio_visual_interface_for_coupled_oscillator_rhythmic_generation)
  and **Kuroscillators** (the same author,
  https://github.com/nolanlem/Kuroscillators): the same rule making
  rhythm. An event is triggered "when an oscillator completes one
  cycle", or the oscillators are sounded as sinusoids. They take no
  sound in; there is nothing to echo. The nearest thing in idea.
- **Synchronization of van der Pol Oscillators with Delayed Coupling**
  (Henrici and Neukom, ICMC 2016,
  https://core.ac.uk/download/189169378.pdf): eight oscillators in a
  ring hear each other through delay lines. The delays there carry the
  coupling of a synthesizer; here the coupling sets the delays of an
  effect.
- **Coupled Oscillator Networks** (Moon, NIME 2024,
  https://nime.org/proceedings/2024/nime2024_60.pdf): networks like
  these made into tones and placed in space, with no sound coming in.
- **ToneCarver Boids**
  (https://www.kvraudio.com/product/boids-by-tonecarver): a granular
  delay where "each grain stream and delay tap is associated with one
  of the boids in the swarm" and a tap's settings can be moved by its
  boid's place. A flock moves the taps from outside; the repeats do not
  hear each other, and nothing said they come to a beat. Its own site
  refused the run's machine, so this is from the product page.
- **The Swarm** (Morpheral Machines,
  https://morpheral-machines.com/manuals/the-swarm/): a synthesizer
  whose delay gives each voice eight taps that follow that voice's
  flock. As above, and part of an instrument. Much of its long manual
  was read only in summary.
- **Eventide UltraTap**
  (https://www.soundonsound.com/reviews/eventide-ultratap-delay): up to
  64 taps whose Spread bunches them at one end of the burst. One curve
  through one line of taps, the nearest thing found to a spacing that
  changes as the echo goes on.
- **br.delay.swarm** (Max for Live,
  https://github.com/guaguanco127/br.delay.swarm): up to twelve voices,
  each of which "keeps jumping" to a new random delay. Scattered, and
  stays so: no voice knows of another.
- **Any multitap with times set by hand**, Logic's Delay Designer
  (26 taps) among them: with enough taps and patience one such pattern
  could be drawn. It would be one pattern, for one setting.
- **This line's own Pecking Order**: the order of the repeats worked out
  from the notes. Here it is their timing, from each other.

## Where I looked

- The web, by what it does: "Kuramoto coupled oscillators delay audio
  effect", "firefly synchronization delay effect", "repeats converge,
  scattered echoes tighten", "each repeat gradually aligns", "loops
  gravitate toward each other", "swarm delay echoes flocking".
- KVR, Pluginboutique, Max for Live devices and the best known multitap
  delays (UltraTap, PSP 608, Deleight, TTAP, Ripple Delay, Sirial,
  Delay Designer, the 4ms Tapographic Delay).
- GitHub, for flocking, fireflies and coupled oscillators in effects.
- Papers: NIME, SMC, ICMC and DAFx, on coupled oscillators in music.
- Patents by technique: coupled oscillators and tap times that
  converge. None found that covers it; the search was of the web's
  index and not of a patent office's own.
- Hand clap machines, for a crowd that tightens: they spread a clap's
  hits once and have no repeats that close up.
- Not read: the author's earlier paper at SMC 2019, "Sound in
  multiples" (its site was down), ToneCarver's own pages, and the
  thread for a crowd clap synthesizer on KVR.

## What would change this

- A delay, in a paper or a patch, whose taps are set by coupled
  oscillators. Those who make rhythms with them are one step from it.
- A multitap with a setting that tightens its repeats towards the beat
  as they go on. That would hold the plain case, though not the camps
  or the point where agreement fails.

## Against the best of its kind

The kind is a multitap delay. UltraTap and Logic's Delay Designer are
the best known, and Boids the nearest in spirit (`benchmark.json`).

- **The picture**: exceeds. A thread for each voice from clap to clap,
  drawing together as they agree, over the claps as they are heard, left
  and right, with the sound passing through them.
- **Precision**: meets, with every setting a kit value, and under in one
  way: a single tap cannot be moved by hand, as Delay Designer's can.
- **Compare and recover**: meets, with undo, redo and A/B; under where
  the kit is, as both are forgotten when the editor closes.
- **Explains itself**: meets: every setting has a line in the foot, and
  the glass says in words how the crowd gets on.
- **Fits the screen**: meets.
- **Character**: meets: nobody else's picture.
- **Presets**: under: six, where the leaders ship a library.

Also under: no tap has a filter, a pitch or a level of its own, all of
which Delay Designer gives; there is no feedback, so an echo ends after
twelve repeats at most; and nothing follows the sound that comes in.
