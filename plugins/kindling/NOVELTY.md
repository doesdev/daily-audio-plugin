# What is new about Kindling

## What is new

An instrument whose every key switches on the heater of its own
valve, and whose notes are what that valve does as its cathode warms
and cools. Each key is a valve oscillator: a tank tuned to the key,
kept ringing by a valve whose pull depends on how much its cathode
emits, and a cathode emits only once it is hot. So a cold key
answers at once with the ping of its tank, then nothing holds the
note up until the cathode is warm enough for the loop to carry
itself; the note builds out of the valve's hiss, thin and flattened
at first, since a cathode not yet at its heat can give the plate only
so much current, and opens out round as the heat comes up. Let go,
the heater is off, and the note goes on for as long as the cathode
stays warm enough, starving back to a buzz before it stops. Each key
keeps its own heat between notes, so a key played again soon speaks
at once and one left alone takes its time; a softer touch heats the
cathode less (a note held soft stays thin); and every key's heater
hangs on one supply, so a chord sags it and warms slower than a
single note, and each key let go gives the others back a little
heat.

What shapes each note is not an envelope with a memory but one
temperature: the start, the tone while it comes up, the end and how
long it lingers all follow from it, and so does the way one key's
heat leans on the others. Nothing found plays a valve's warm-up.

## Nearest existing things

- **This line's Quench** (`plugins/quench`): valve oscillators on the
  same loop (`kit_dsp::ValveLoop`), whose grid runs away and leaks
  back so a note pulses on its own. Its cathodes are always at their
  heat; nothing about a note's start or end comes from a temperature.
  Kindling holds the loop steady and moves its heat instead.
- **Knif Audio Knifonium** by Brainworx
  (https://www.plugin-alliance.com/en/products/knif_audio_knifonium.html):
  "two tube-driven oscillators, a 4th order ladder filter, a ring
  modulator", "up to 208 carefully-modeled vacuum tubes", with
  tolerance modelling "to recreate the natural variations in envelope
  parameters, pitch, LFO speed". Its envelopes are envelopes; nothing
  on its page, Synthtopia's
  (https://www.synthtopia.com/content/2020/07/10/new-software-synth-knif-audio-knifonium-emulates-sound-of-208-vacuum-tube-polysynth/)
  or Attack's review
  (https://www.attackmagazine.com/reviews/gear-software/knif-audio-knifonium/)
  says its valves warm, cool or starve.
- **AIR TubeSynth** (https://www.airmusictech.com/virtual-instruments/tubesynth/):
  a polysynth that "emulates the sound of classic vintage analog
  poly-synths", with a Drift shape for its modulation. Nothing of a
  valve's heat.
- **Eplex7 Klerhaim N1**
  (https://www.gearnews.com/klerhaim-n1-analog-synthesizer-plugin-that-emulates-circuit-behaviour):
  a circuit-emulating synth where "every part of the synth is a bit
  wobbly, prone to drifting out of tune": drift, not a warm-up.
- **Low pass gates** (vactrol, the Buchla 292 and its followers, for
  example https://www.perfectcircuit.com/signal/best-eurorack-envelope-modules):
  a lamp and a photocell whose slow, history-bound response gives a
  struck sound its envelope, opening faster when struck again soon.
  The nearest thing to an envelope with a physical memory. A gate
  shapes a sound made elsewhere; here the heat decides whether the
  oscillator oscillates at all, how starved it is while it does, and
  every key's heat leans on the others through one supply.
- **Hammond Novachord** and the photoelectric organs of the 1940s
  (https://ia803106.us.archive.org/31/items/originalhammondnovachordservicemanual/Original_Hammond%20Novachord_Service_Manual.pdf;
  US 2,513,109, https://patents.google.com/patent/US2513109A/en, lapsed):
  valve and neon-lamp instruments whose attack and decay are
  capacitors charging and discharging per key. The patent's neon
  bulbs light and dim with "transient current effects"; no heater
  is the envelope.
- **Starve controls** (Cherry Audio Atomika's Starve,
  https://cherryaudio.com/news/secrets-of-atomika, and the starved
  plate pedals of the guitar world): a fixed starving of a stage, set
  by hand. Here the starving is each note's own and comes and goes
  with its heat.
- **The CGS65 tube VCA**
  (https://elby-designs.com/webtek/cgs/cgs65/cgs65_vca.html): a
  subminiature valve used as a module's VCA, its heater on a steady
  supply.

## Where I looked

- The web, by what it does: "synth plugin tube heater warm-up
  simulation each note cathode warms", "warm-up valve oscillator
  instrument plugin emission starved filament", "synth plugin warm up
  setting simulates cold analog synth drift after power on", "plugin
  models vacuum tube warm-up time when switched on", "starved valve
  synth plugin heater voltage control instrument", "kvraudio tube
  warm-up emulation plugin". What came back was tube saturators named
  for warmth (Voxengo Warmifier, ToneLib TubeWarmth, Antares Warm,
  Studio Devil), forum threads on warming up hardware, and Atomika's
  Starve.
- Valve synths by name: Knifonium (its page and two reviews read),
  AIR TubeSynth (its page and KVR's read), Klerhaim N1 (Gearnews
  read), and this line's Quench and Tickler.
- Modules: "VCV Rack OR eurorack module warm up tube heater envelope
  vactrol thermal": envelopes and low pass gates, the CGS65 tube VCA
  (read).
- Papers: "DAFx vacuum tube cathode temperature emission model
  warm-up simulation audio": valve models for amplifiers (DAFx 2007,
  2016, 2023 and the quadric surface model), none with a heater.
- Patents, by technique: "electronic musical instrument tone envelope
  produced by heating filament lamp per key", "synthesizer envelope
  thermal model heater temperature", "organ each key switches on the
  filament heater of its own vacuum tube oscillator": envelope
  circuits of the 1970s and 1980s, photoelectric organs and the
  Novachord's manual. US 2,513,109 read: its envelopes are
  capacitors.

Not searched: closed hardware with no web presence, and Max, Pd and
SuperCollider patches shared only on forums. Knifonium's manual and
TubeSynth's user guide were not read, only their pages.

## What would change this

A synth, module or paper whose notes come from a modelled heater
warming a cathode: an instrument with a warm-up per voice, a VCV
module that plays a valve switched on, or a valve synth whose manual
says its voices warm. Knifonium's manual is the first place to look.
Any of these would leave Kindling the shared supply and the starving
as its own.

## Against the best of its kind

The best valve modelled synths found are Knifonium and TubeSynth
(`benchmark.json` has the detail).

- **Picture**: ahead of both. The glass draws every key's heat over
  the last four seconds against the line where its valve can hold a
  note up and the line the heater brings it to: a note is heavy where
  it sounds and thin while it is only warming or cooling, so a cold
  key is seen climbing to the line and a chord seen climbing slower.
  Neither leader draws what its valves are doing.
- **Precision, compare, explains, fits**: the kit's, as in every
  plugin here. Its A and B and undo are forgotten when the editor
  closes (`docs/design.md`, "Where the kit is still under the bar").
- **Character**: the house look.
- **Presets**: under. A handful, where Knifonium ships hundreds and
  TubeSynth some 300.
- **Not there**: no filter, no envelope, no modulation: the tone is
  the tank's, the valve's and its heat. Both sides get the same
  sound. Notes arrive from the host; pitch bend and controllers into
  a VST3 do not yet (`docs/kit.md`).
