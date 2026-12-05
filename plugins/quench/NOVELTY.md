# What is new about Quench

## What is new

An instrument whose every note is a valve oscillator that can quench
itself. A tank tuned to the key is kept ringing by a valve, and the
valve's grid, when the swing drives it positive, draws current and
charges the capacitor that feeds it. The charge pushes the valve's
resting point down and the leak lets it back up. Held gently, that is
how a valve oscillator steadies its own level. Pushed (more
Regeneration, a longer Leak, a faster Charge) the grid charges faster
than the tank can follow, the valve is driven past cutoff, the note
dies, the leak lets the valve back to life and the note builds again:
squegging, the radio engineer's word for a self-quenching oscillator.
So the note pulses on its own, at a rate no clock sets, that rises and
falls with how hard it is played and lands slightly differently each
time it builds out of the valve's hiss. Each note is two of these, one
a side, whose leaks can be set apart (Spread) and whose grid
capacitors can be tied together (Tie): tied, the two sides quench as
one and the pulse sits in the middle; untied, each quenches on its
own clock and the pulses walk between the sides.

What makes the rhythm is not an envelope, an LFO or a sequencer, but
the oscillator's own bias running away and leaking back. Nothing found
makes a playable instrument of squegging.

## Nearest existing things

- **Squegging itself** (https://en.wikipedia.org/wiki/Squegging): a
  radio engineering term, a contraction of self-quenching: a squegging
  or self-blocking oscillator "builds up and dies down with a much
  longer time constant than the fundamental frequency". Known as a
  fault in regenerative receivers and transmitters, and as
  "motorboating" in amplifiers. Quench takes the fault and makes the
  levers that set it (Regeneration, Leak, Charge, Ring) the playing
  controls of an instrument.
- **Superregenerative receivers**
  (https://electronics-notes.com/articles/radio/radio-receivers/super-regenerative-receiver.php):
  quench an oscillator on purpose, by a separate quench oscillator or
  by self-quenching, to gain enormously. A radio technique, never an
  instrument; Quench uses the self-quenched form and listens to the
  oscillator rather than to what it receives.
- **veles.audio Feedback Emulator**
  (https://www.kvraudio.com/product/feedback-emulator-by-veles-audio/details):
  synthesises guitar feedback from "a bank of resonators tuned to the
  harmonics of the note, driven by a true self-oscillating loop with
  automatic gain control", with Growl and Wander. The nearest
  self-oscillating loop found in a plugin. Its control holds the loop
  steady; it does not let it run away and quench, and it has no valve
  or grid leak.
- **Knif Audio Knifonium** by Brainworx
  (https://www.plugin-alliance.com/products/knifonium): a valve synth,
  "26 vacuum tubes", "two tube-driven oscillators", modelled whole.
  Its manual (https://manuals.online/brainworx/synthesizer/knifonium/user-manual/1g5p0)
  lists octave, type, pulse width, tune, sync and FM for its
  oscillators and says only its filter self-oscillates; nothing about
  an oscillator blocking or pulsing on its own. Pulsing there is the
  arpeggiator's.
- **OA-Labs Phosphor-1**
  (https://synthanatomy.com/2026/08/oa-labs-phosphor-1-free-virtual-analog-synth-with-controlled-instability.html):
  a synth built for "controlled instability", by a Lorenz chaos
  section and a shaper with bias. Its instability modulates; its
  oscillators do not quench.
- **Circuit Haze Howl**
  (https://bedroomproducersblog.com/2026/09/22/circuit-haze-howl/):
  a delay and reverb that rings into self-oscillation at the top of
  its feedback: a sustained tone, not one that stops and starts.
- **u-he Diva** (https://www.soundonsound.com/reviews/uhe-diva):
  analogue modelling with oscillator drift and a mixer feedback that
  "exudes dirt and instability". None of it quenches.
- **The kit's own valve** (`kit_dsp::Tube`): its Bloom is a grid that
  charges a capacitor and lets go, on a sound going through it. Quench
  is the valve in the loop that makes the sound, where the same
  charging decides whether there is a sound at all.
- **Electronic musical instrument patents of the valve era**
  (for example https://patents.google.com/patent/US2340002 and
  https://patents.google.com/patent/US2083246): valve oscillators,
  vibrato and tremolo circuits. All long lapsed, and in those found
  the pulsing, where there is any, is a separate oscillator's.

## Where I looked

- The web, for the behaviour by its several names: "squegging valve
  oscillator synthesizer plugin", "blocking oscillator grid leak
  self-pulsing synth VST instrument", "squegging oscillator music
  synthesis valve", "squegging audio OR synthesizer OR sound design
  OR plugin", "motorboating effect plugin oscillation bursts",
  "superregenerative receiver quench audio plugin synth emulation".
  What came back on squegging was radio engineering (Wikipedia, the
  r-type.org valve articles, oscillator handbooks); on motorboating,
  AudioThing's Things Motor, which is a tape-motor effect.
- KVR and the synth press for valve and circuit-modelled synths:
  "vacuum tube oscillator synthesizer emulation plugin LC tank
  regeneration instrument KVR" (Knifonium, AIR Tube Synth, Eplex7
  Klerhaim N1, Sidsonic Tubes), "Louis Bebe Barron circuit emulation
  plugin self-oscillating" (Veles Feedback Emulator, Klerhaim N1,
  Circuit Haze Howl), Phosphor-1, Diva.
- VCV Rack and Eurorack, for a self-quenching oscillator module:
  "VCV Rack module squegging OR self-quenching oscillator", "Blasser
  squeg OR squegging oscillator eurorack module". Nothing by either
  name; the nearest is Ciat-Lonbarde's style of bounded oscillation,
  which is a different circuit.
- Papers: DAFx's archive for virtual analog valve oscillators and grid
  leak ("DAFx virtual analog vacuum tube oscillator grid leak
  relaxation intermittent oscillation model"): valve amplifier and
  triode models, none of an oscillator quenching.
- Patents, by technique ("patent electronic musical instrument
  blocking oscillator intermittent tone grid leak tremolo"): organs
  and vibrato circuits of the 1930s to 1950s, all lapsed.

Not searched: closed hardware with no web presence, and Max, Pd and
SuperCollider patches shared only on forums.

## What would change this

A synth or module whose oscillator is a modelled self-quenching (grid
leak) oscillator offered as a sound: a Eurorack module called a
squegger, a VCV module, a Max for Live device, or a paper at DAFx or
ICMC that plays one. Any of these would make Quench the second, and
what would be left to it is the pair a note with the tie between
their capacitors.

## Against the best of its kind

The best valve and analogue modelled synths found are Knifonium and
Diva (`benchmark.json` has the detail).

- **Picture**: ahead of both. The glass draws the loop each note runs:
  how deep the grid is charged across, how loud the tank is up, so a
  steady note is a point and a squegging one a closed loop, foreseen
  from the settings and with the notes being played moving on it.
  Neither leader draws what its oscillators are doing.
- **Precision, compare, explains, fits**: the kit's, as in every
  plugin here. Its A and B and undo are forgotten when the editor
  closes (`docs/design.md`, "Where the kit is still under the bar").
- **Character**: the house look.
- **Presets**: under. A handful, where Knifonium ships over 300 and
  Diva about 1200.
- **Not there**: no modulation, no filter, no envelope beyond the
  release: the tone is the tank's and the valve's, and the movement is
  the quench. Notes arrive from the host; pitch bend and controllers
  into a VST3 do not yet (`docs/kit.md`).
