# What is new about Grit Iron

## What is new

Grit Iron is a transformer whose core crackles. Iron is magnetised in
small regions, domains, and the walls between them do not slide
smoothly as the flux moves: they stick on flaws in the metal, then
break free all at once, a little avalanche of them, and stick again.
Each break is a click in the winding. That is Barkhausen noise, the
"magnetic crackle" a pick-up coil hears on a bar of iron as a magnet
is drawn past it. In an audio transformer it is far too quiet to hear
and builders choose cores that keep it so. Grit Iron turns it up.

What makes it its own sound, and not noise laid over the music, is
where the clicks fall:

- **On the flux, not the level.** Flux is the sound added up over
  time, so the low end makes nearly all of it. A bass line crackles;
  a hi-hat as loud makes almost none.
- **Inside each swing.** After the flux turns, the walls stay pinned
  until it has come back by as much as **Pinning** says, so each
  swing of a bass note starts clean and crackles as it crosses. The
  clicks come in bursts, twice a cycle, in time with the note.
- **Not on small swings.** A swing that never moves the flux further
  than Pinning frees nothing, so quiet passages stay clean however
  much they are turned up afterwards, and a sound has to fill the
  core to some depth before it crackles at all.
- **Quieter again as the core fills.** Where the core is full the
  magnetisation hardly moves, so the clicks thin out at the top of a
  loud swing, the way they do on a real loop.

The clicks themselves come from a power law, as avalanches do: many
small ones and a few large. **Grain** trades many fine clicks (fizz)
for few big ones (pops) at the same loudness, **Tone** sets where the
pick-up hears them, and the core is the kit's transformer, with all
seven of its settings, so a steel core with a slow knee and a nickel
one with a sudden knee crackle differently because they bend
differently. A sidechain can fill the core instead: the kick's flux
makes the vocal crackle.

The listener's lever it is built on is transformer-inspired
saturation: the weight of iron with what it does to the low end. Here
the low end also writes the iron's own grit, and nowhere found has it
been heard as a sound.

## Nearest existing things

- **XLN Audio RC-20 Retro Color, the Noise module.** Crackle, tape
  and other noises added to a sound, with a **Follow** control: "With
  Follow you can make the noise level follow the input signal level",
  and Duck the other way. That follows the level, smoothly, whatever
  the pitch: a hi-hat raises it as much as a bass. Grit Iron's clicks
  are made by the core's flux, so they fall inside each swing of the
  low end, in time with it, stop below a depth of swing and thin out
  where the core is full. Nothing in RC-20's noise is a model of a
  core. https://assets.xlnaudio.com/documents/rc-20-retro-color_manual.pdf
- **Transformer and hysteresis saturators.** Kazrog True Iron, Flux
  Audio's Hysteresis, ChowTape and the kit's own core model the loop
  and the bend; none adds the loop's noise. Hysteresis's page: "a
  form of saturation that is dependent on the previous states of
  magnetization", with no noise in it.
  https://github.com/Flux-Audio/hysteresis
- **Tape emulations.** Their noise is hiss at a level set by the tape
  speed (Softube Tape: "Noise levels differ for each Tape speed"), or
  learnt as additive and independent of the sound (Mikkonen, Wright,
  Moliner and Välimäki, "Neural modeling of magnetic tape recorders",
  2023: "Based on the assumption that the noises are additive").
  https://softube.com/user-manuals/tape and
  https://arxiv.org/abs/2305.16862
- **BARKHAUSEN by Syrophoam.** The name only: a spectral and vocoder
  effect built on the constant Q transform, with nothing magnetic in
  it. https://www.kvraudio.com/product/barkhausen-by-syrophoam
- **Barkhausen noise in physics.** A classroom demonstration (a coil
  on a bar of iron into an amplifier) and a field of its own,
  crackling noise, where the power law of avalanche sizes comes from
  (Sethna, Dahmen and Myers, "Crackling noise", Nature 2001). A
  GroupDIY thread from 2008 asks whether it is heard in audio
  transformers; nobody there describes modelling it.
  https://groupdiy.com/threads/barkhausen-noise-in-audio-transformers.49941/
  and https://hackaday.com/2022/11/19/the-barkhausen-effect-hearing-magnets-being-born

## Where I looked

On 2026-12-02:

- Web searches for Barkhausen noise in audio plugins, transformer
  saturation with crackle, saturators whose noise follows the bass
  or its zero crossings, tape emulations with modulation noise or
  noise that follows the signal, and Barkhausen crackle in sound
  synthesis (DAFx, plugins, VSTs). Results were transformer and tape
  saturators, vinyl crackle generators, RC-20, the Syrophoam plugin
  and physics pages.
- Read: RC-20's manual (the Noise module in full), Softube Tape's
  manual, the Syrophoam and Flux Audio Hysteresis pages, Klanghelm
  SDRR's page (no noise), the GroupDIY thread, and the neural tape
  paper (the first half in full, the rest in summary).
- Patents: searches on simulating Barkhausen noise in audio. Found
  US 12,425,770 B1 (Walters, 2025), a hysteresis distortion device
  with no noise in it, and an envelope shaping patent from the same
  search with nothing magnetic in it. Neither touches the crackle.

Dropped first, the same day: a reverse echo that plays each note
backwards once the next note starts. US 6,479,740 (Schwartz and Hohl,
2000, now lapsed) reverses "a series of notes", each played back
"after the end of the note is detected" (the backlog has it).

Not searched: hardware (a pedal or a box that does this would be prior
art in the world), and Max for Live or Reaktor patches one by one.

## What would change this

A saturator, tape or transformer plugin whose noise is driven by the
modelled core's flux or magnetisation rather than by the level of the
sound, especially one with a pinning or threshold on the swing. A
patent on noise added at a rate set by a magnetic model's state.

## Against the best of its kind

The kind is transformer saturation with grit in it, so the bar is
the best transformer saturator found and the best known lo-fi noise
plugin (`benchmark.json` has the detail):

- **Picture: exceeds.** The core's loop as a staircase: the curve the
  core bends on, the band either side of it that Pinning holds the
  walls in, and the last moments of the sound's own flux walked
  along it, stepping where the walls broke free. True Iron and RC-20
  draw no picture of what they do.
- **Precision, explains, fits, character: meets**, from the kit, as
  every plugin. True Iron has typed values in none of what was read.
- **Compare: meets.** Undo, redo and A/B, as True Iron and RC-20 2.
- **Presets: under.** Five of its own; RC-20 ships more than 250.
  Next: more once a person has listened.
- **Picture, with the sidechain on: under.** The page is sent the
  sound coming in and not the sidechain, so the staircase still walks
  this track's own flux while another track's makes the grit. Next:
  the kit sending the followed sound to the page beside the input.
- Under the bar as every kit plugin is: A and B and the undo history
  are forgotten when the editor closes, and there is no modulation.
- Not verified here: the editor in a real WebView2, and both
  validators. Nobody has heard it yet: the demos are how a person
  finds out whether the grit is a texture or a fault.
