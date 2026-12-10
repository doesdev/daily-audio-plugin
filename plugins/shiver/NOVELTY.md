# What is new about Shiver

## What is new

Shiver is a valve whose grid shivers. A preamp valve's control grid
is a fine wire wound round two rods, and in a vacuum almost nothing
damps it: tap the valve, or stand it near the loudspeaker it feeds,
and the wire rings at a few kilohertz. As it moves, the gap between
its turns and the cathode changes, and with it the valve's gain. That
is microphony, and an EF86 in an old guitar amplifier is famous for
it. Builders spend
effort getting rid of it. Shiver plays it on purpose.

The sound going out of Shiver is the loudspeaker. It reaches the
valve at least a millisecond and a half later, as it would across a
cabinet (set a whole number of the wire's swings away, so that it is
the loop's gain alone and not where the speaker stands that decides
whether it howls), and shakes the grid wire: three ways of bending, at the pitch Pitch
sets and the bends a wire clamped at both ends has above it, ringing
for as long as Ring says. The wire's movement does two things to the
valve, and both are heard:

- **Sway**: it moves the valve's gain, so the music going through is
  pulled up and down at the wire's pitch. Every note grows faint
  sidebands a few kilohertz either side of it: a metallic shimmer
  that rises with the hits and dies with the wire.
- **Ping**: it is a voltage of its own on the grid, so the wire's own
  ring is heard through the valve, a tiny bell after every hit.

And because what comes out shakes the wire again, the loop can hold
itself up: past a point that Shake and Ping set together, the ring no
longer dies, and the valve howls at the wire's pitch, held where the
wire meets the end of its travel. A real amplifier does that when it is turned
up too far beside a bad valve. Here it is a setting.

Each side has its own valve and its own wire, each shaken by its own
side's loudspeaker; Spread tunes the right one's wire apart from the
left's,
as two valves of one type never ring at quite the same pitch. With
the sidechain on, another track shakes the wire instead of the
plugin's own sound: a kick on the same stand rings the vocal's valve.

The listener's lever it is built on is tube-inspired shimmer: the
bloom and sheen of valves in the upper harmonics, here made by the
one part of a real valve no plugin found models, and heard through
the kit's valve with all seven of its settings. The note on tone
(`docs/tone.md`) lists microphony as not built; this is it.

## Nearest existing things

- **AudioThing and Hainbach, Gong Amp.** An "experimental resonating
  amplifier" after a 1930s design with "a gong behind the amplifier
  circuitry": a metal tam resonates with what is played, with chains
  that rattle on it and a Howl control that "enables additional
  movement to the gong when overloaded". The nearest in sound and in
  spirit. Its manual describes "a complex mixture of convolution
  processing, physical modeling, and feedback systems", models no
  valve, and says nothing of a resonance that moves an amplifier's
  gain. Shiver's ringing part is a valve's own grid, its ring is heard
  as the valve's gain moving (sidebands on every note) as well as a
  tone of its own, and the loop that holds a howl runs from what comes
  out back into that grid.
  https://www.audiothing.net/docs/AudioThing_GongAmp.pdf
- **Amp simulators** (Fractal's Amp block, Helix, Kemper). They model
  the speaker's pull on the output transformer ("Thump", "speaker
  resonance"), sag, and in some, valve hiss and hum. Fractal's
  first-generation Amp page lists every parameter and none models a
  valve's mechanical ring; nothing found in Helix's or Kemper's model
  lists does either. https://wiki.fractalaudio.com/gen1/index.php?title=Amp
- **Acoustic feedback plugins** (for example 1310's Acoustic
  Feedback). They model a guitar's string driven by the speaker into
  a held note. The ringing thing there is the instrument, and the
  howl is at the note's pitch; in Shiver it is the valve, at the
  wire's pitch, on whatever goes through.
  https://www.pluginboutique.com/products/1310-Acoustic-Feedback
- **Ring modulators and resonators.** A ring modulator multiplies by
  a fixed oscillator; Shiver's multiplier is a resonance that only
  moves when the sound shakes it, rings down when it stops, and feeds
  on what it makes. A resonator (a comb or a bank of band-passes)
  adds a tone; it never moves the gain of what passes.
- **Microphony as a fault.** Written up at length, for example Tim
  Robbins' "Microphonics in Valves" (2024), which gives the physics
  used here: the grid's half-turns vibrate, the gain moves with the
  gap, an EF86's resonances near 2.8 kHz stand up to 25 dB over their
  neighbours, and a speaker in the same box closes the loop into a
  howl. Nothing found turns it into an effect.
  https://dalmura.com.au/static/Microphonics%20in%20valves.pdf

## Where I looked

On 2026-12-01:

- Web searches for tube microphonics plugins and simulation, valve
  ringing fed back from the speaker, "microphonic" plugin effects,
  "simulated microphonics", "emulates microphonics", microphonics in
  Axe-Fx, Helix and Kemper, and KVR for microphonic valve plugins.
  Results were tube preamps and saturators (Studio Devil, DDMF
  phi-L, HoRNet Valvola, AudioThing Valves, SwankyAmp, Freqport), amp
  sims, forum threads on fixing microphonic valves, and Gong Amp.
- Gong Amp's manual and CDM's hands-on, read in full for its signal
  flow and controls (Chain 1, Chain 2, Pillow, Dynamic, Pitch,
  Modulation, Howl, Speed, Spread, Drive, Mono, Stereo, Resonate, Dry,
  Wet, Soft Clip).
- Fractal's first-generation Amp page, for any parameter that moves
  the valve mechanically. None does.
- Papers: DAFx archive searches for vacuum tube models (Cohen and
  Hélie 2011, Dempwolf and Zölzer 2011, the wave digital and quadric
  surface models of 2018 and 2023) and arXiv's tube amplifier and
  black-box effect papers. All model the valve's electrical curve;
  none its mechanical ring.
- Patents: Google Patents for simulated microphonic valves and valve
  amplifier emulation (US8271109, US8275477, US5789689). They model
  distortion and the amplifier's circuit, not a vibrating grid.
- GitHub: tube emulation projects (SwankyAmp, GuitarAmp). None has
  microphony.

Not searched: amp sims' release notes one by one, and hardware
"microphonic" pedals, which would be prior art in the world but not
in software.

## What would change this

An amp simulator or saturator with a setting that rings the valve
mechanically and moves its gain with it, especially one whose ring is
fed by its own output. Gong Amp's internals, if it turned out that its
gong moves the gain of a modelled amplifier rather than ringing beside
it, would be the nearest thing and would narrow this to the valve and
the loop.

## Against the best of its kind

The kind is valve saturation with a ring in it, so the bar is the
best saturators and the one resonating amplifier found
(`benchmark.json` has the detail):

- **Picture: exceeds.** The grid itself: the wire wound round its two
  rods, each half-turn bent by as much as the wire is ringing now,
  and under it how the ring has risen and fallen over the last four
  seconds against the line where it would hold itself up. Saturn 2
  draws bands over a spectrum; Gong Amp draws a gong. Neither shows
  how close the thing is to howling.
- **Precision, compare, explains, fits, character: meets**, from the
  kit, as every plugin.
- **Presets: under.** Five of its own; Saturn and Gong Amp ship
  libraries. Next: more, once a person has listened.
- Under the bar as every kit plugin is: A and B and the undo history
  are forgotten when the editor closes, and there is no modulation.
- Not verified here: the editor in a real WebView2, and both
  validators. Nobody has heard it yet: the demos are how a person
  finds out whether the shimmer is a pleasure or a fault.
