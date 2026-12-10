# What is new about Lamina

## What is new

Lamina is a transformer whose iron sings. Iron grows a little longer
as it is magnetised, whichever way, and shrinks back as the flux
falls away: magnetostriction. It is why a mains transformer hums at
twice the mains frequency, and why a loose one buzzes. In an audio
transformer the same thing happens to the music, and is far too small
to hear. Lamina makes it the sound: the core's own stretch, played by
the music going through it, rings the stack of plates the core is
made of, and plates that are not clamped tight rattle against each
other.

What makes it its own sound, and not an octave fuzz or a buzz laid
over the music:

- **It sings on the flux, not the level.** Flux is the sound added up
  over time, so the bass makes nearly all of it, and the stretch goes
  with the square of the magnetisation, so a hi-hat as loud as the
  bass makes nothing at all and a quiet bass far less than a loud
  one. The iron only sings once the sound fills it.
- **At twice the note, whichever way the flux swings.** The stretch
  has no sign, so a bass note at 55 Hz makes the iron sing at 110 Hz
  and the even harmonics above, the hum a transformer is known by,
  in time with the playing.
- **It stops growing as the core fills.** Stretch follows the
  magnetisation, which the kit's core bends: once the core is full
  the stretch flattens, its top goes square and the voice turns from
  a hum to a harder, brighter drone. Nickel and steel get there
  differently, as they bend differently.
- **The plates ring and rattle.** The stretch moves a stack with a
  pitch of its own (**Stack**) and a time it rings for (**Decay**), so
  the harmonic of the hum nearest it rings out; **Loose** opens a gap
  the plates can travel across before they strike their neighbours,
  so a hard swing buzzes and a gentle one does not.

The listener's lever it is built on is transformer-inspired
saturation: the weight of iron with what it does to the low end. Here
the low end also plays the iron itself, as an instrument the sound
strikes, and nowhere found has that been heard as a sound.

It is the second of the line to make a sound out of a core's own
physics, after Grit Iron (the crackle of its domain walls). The two
are not alike: Grit Iron's clicks are noise, at random, inside each
swing once the flux has come back past Pinning; Lamina's voice is
pitched, at twice the note and its even harmonics, from the square
of the magnetisation, and rung by a body with a pitch of its own.

## Nearest existing things

- **Octave fuzz** (the Octavia and its plugins, such as Wire Grind's
  WOctavia): a rectifier folds the wave so its negative half is
  turned up, which doubles its pitch. That works on the sound's
  level, whatever its pitch, so a treble note doubles as readily as
  a bass, and it has no body that rings or rattles. Lamina's doubling
  comes from the flux, which the treble hardly makes, through the
  core's curve, into a ringing stack.
  https://www.kvraudio.com/product/woctavia-by-wire-grind
- **Wavesfactory SnareBuzz**: "simulates the sympathetic resonance
  produced by the wires of a snare drum when another sound source is
  playing near". A rattle the music sets off, and the nearest found
  to Loose; it models snare wires, not iron, and its rattle is not
  pitched at twice the note.
  https://rekkerd.org/wavesfactory-updates-snarebuzz-snare-rattle-simulator-to-v2-0/
- **Transformer saturators.** Kazrog True Iron, Eplex7's T42N ("gentle
  vintage color, harmonic distortion and saturation" to limiting),
  ChowTape, and the kit's own core: each models what the core does
  to the signal; none adds what the core does as an object.
  https://www.kvraudio.com/product/old-vintage-transformer-t42n-by-eplex7-dsp
- **Mains hum in lo-fi plugins.** A hum at a fixed 50 or 60 Hz, added
  whatever the music does. Lamina's is the music's own doubled.
- **Magnetostriction in engineering.** Transformer hum is a field of
  its own (why it is at 100 or 120 Hz and its harmonics, how loose
  laminations make it worse), written to quieten it.
  https://en.wikipedia.org/wiki/Electromagnetically_induced_acoustic_noise
- **CombOver by runagate** (2008) and other pitch-tracked combs came
  up on the way, as did a split of a sound's odd and even harmonics
  to left and right, which was this run's first idea: a Nord Modular
  G2 patch called Harmonic Disperser (PseudoStereo3) seems to do it,
  and its page could not be read. The idea was set aside rather than
  claimed, and waits in `ideas/backlog.md` with the patch as the bar a
  build of it must go past.

## Where I looked

On 2026-12-09:

- Web searches for magnetostriction in audio plugins and in sound
  synthesis (DAFx, plugins), transformer hum or lamination buzz
  emulation, singing output transformers in amp simulators, rattle
  and buzz plugins driven by the bass, octave fuzz and rectifier
  plugins. Results were engineering pages on transformer hum, amp
  simulators with no mechanical noise, SnareBuzz, octave fuzzes and
  transformer saturators.
- Read: SnareBuzz 2.0's release note, the T42N's KVR page, CombOver's
  release note and Sonic Spread's KVR page.
- Patents: a search on audio processors that simulate a transformer
  core's vibration or magnetostriction found only patents on
  magnetostrictive transducers (US 7,978,867, an audio system that
  drives surfaces), which turn a signal into motion and add nothing
  to it.

Not searched: hardware pedals one by one, and Reaktor, Max for Live
and VCV Rack patches one by one.

## What would change this

A plugin or patch whose added voice is the square of a modelled
core's magnetisation, or of the flux, rung through a resonator, or
any transformer emulation with a mechanical hum or rattle that
follows the signal. A patent on adding a transformer's acoustic
noise to the signal it carries.

## Against the best of its kind

The kind is transformer saturation with something added, so the bar
is the best transformer saturator found and the best lo-fi colour
plugin (`benchmark.json` has the detail):

- **Picture: exceeds.** The iron's butterfly: how much the core
  stretches against how full it is, the curve every textbook on
  magnetostriction draws, with the sound's own flux walked along it,
  and beside it the stack of plates moving with the stretch inside
  the gap Loose opens, the plates that strike marked. True Iron and
  RC-20 draw no picture of what they do.
- **Precision, explains, fits, character: meets**, from the kit, as
  every plugin.
- **Compare: meets.** Undo, redo and A/B, as True Iron and RC-20 2.
- **Presets: under.** Five of its own; RC-20 ships more than 250.
  Next: more once a person has listened.
- **Picture, with the sidechain on: under.** The page is sent the
  sound coming in and not the sidechain, so the butterfly walks this
  track's own flux while another track's makes the voice. Next: the
  kit sending the followed sound to the page beside the input.
- Under the bar as every kit plugin is: A and B and the undo history
  are forgotten when the editor closes, and there is no modulation.
- Not verified here: the editor in a real WebView2, and both
  validators. Nobody has heard it yet: the demos are how a person
  finds out whether the iron sings or only hums.
