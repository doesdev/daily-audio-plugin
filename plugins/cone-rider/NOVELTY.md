# What is new about Cone Rider

## What is new

Cone Rider puts the sides of a stereo sound on a loudspeaker cone that
the middle's bass moves. A cone that carries a bass note goes back and
forth, and anything else it plays comes from a little nearer and then a
little further away: higher on the way out, lower on the way back. That
is the Doppler distortion of a single full range speaker, which speaker
makers work to remove. Here the cone is a model, filled by the middle
(or by another track through the sidechain), and only the sides ride
it. So the stereo halo bends in pitch in time with every swing of the
bass, while the middle, and so the sound in mono, comes out as it went
in.

The cone is a cone and not a low-pass on a modulator. It is a mass on a
spring: it moves as far as it is pushed below its own resonance
(**Cone**) and falls away by 12 dB an octave above it, so a low note
throws it far and a high one hardly at all. **Damping** sets how much
it rings at its resonance. Its travel is said in centimetres
(**Throw**), and its suspension stops it softly at the end of that
travel, as a real one does at its limit. The bend the sides get is
the cone's speed over the speed of sound, which is what a listener in
front of a moving cone hears.

The Doppler of one sound by its own bass has been done (below). What
has not been found is one sound riding a cone that a different sound
fills, and in particular the sides riding the middle's, so that the
bend is only ever in the stereo image.

## Nearest existing things

- **Logic Pro Phase Distortion**. "Based on a modulated delay line,
  similar to a chorus or flanger effect", where the delay is moved "by
  a lowpass-filtered version of the input signal itself, using an
  internal sidechain", with Cutoff, Resonance, Max Modulation and
  Intensity. That is the nearest: a resonant low-pass of the bass
  moving a delay is close to a cone. It moves the whole sound by
  itself, with no way for one half to ride the other and no external
  input; its one stereo option, Phase Reverse, shortens the right
  channel's delay. Cone Rider leaves the middle alone, so mono is not
  touched, and can take its push from another track.
  https://help.apple.com/logicpro/mac/9.1.6/en/logicpro/effects/chapter_3_section_6.html
- **Kilohearts Phase Distortion**. "Lets the signal modulate the phase
  of itself, essentially resulting in something similar to feedback
  FM", with Drive, Normalize, Tone, Bias, Spread (left against right)
  and Mix. Its product page also lists "Sidechain: Allow a secondary
  input to control the phase shift amount"; its manual does not
  mention a sidechain and says the offset "is controlled by the signal
  itself". If that sidechain is the modulator itself, then a person
  could build part of Cone Rider by routing: split a sound into mid
  and side in the host, send the middle to the sidechain of a Phase
  Distortion on the side. That would have no cone (no resonance, no
  travel to stop at, no fall above it) and no units a person could
  read. https://kilohearts.com/products/phase_distortion and
  https://kilohearts.com/docs/snapins
- **EffeTune Doppler Distortion** (Frieve, free, open source). It
  "simulates the gentle distortions created by the physical movement
  of a speaker cone", with Coil Force, Speaker Mass, Spring Constant
  and Damping Factor: a mass and spring like Cone Rider's, driven by
  the sound itself. Every channel rides its own cone. Cone Rider's
  sides ride the middle's, or another track's.
  https://raw.githubusercontent.com/Frieve-A/effetune/main/docs/plugins/modulation.md
- **A private prototype on the Renoise forum, 2024**. Someone asked
  for a phase modulator device fed by a sidechain, and another wrote
  that they had made a VST3 that "modulate[s] the delay of the delay
  line by the sidechain input". Not released, no cone, no mid and
  side. It is also the clearest sign found that a shipped device
  doing this was not known to the people asking.
  https://forum.renoise.com/t/phase-modulator-dsp-device/74187
- **Rotary speaker simulators and Doppler panners** (EffeTune Rotary
  Speaker, Sound Particles Doppler, Tonsturm DopplerPRO, Doppler
  Dome). The pitch moves with a rotor or with a path drawn in time,
  not with a sound. https://www.kvraudio.com/product/dopplerpro-by-tonsturm
- **Igorski Delirion**, a "Doppler shifter that works across three
  different frequency bands", whose speed is a setting per band, not
  a sound. https://www.igorski.nl/plugins/delirion
- **Undertow and Ironside** (this repo). The middle's bass steers what
  is done to the sides there too, through a valve's resting point and
  a core's choke. Both bend the sides' level or tone. Cone Rider
  bends their time, and so their pitch, and adds no harmonic and no
  filter of its own.
- **Modular environments** (Bitwig's Grid, Reaktor, VCV Rack) can
  patch any signal into any delay's time at audio rate. Anything here
  can be built there by someone who knows how; what is claimed is the
  plugin, not the arithmetic.
- **Patents.** Those found on loudspeaker Doppler are for taking it
  away: US 12,342,140 B2, "Signal processing device and method for
  reducing doppler distortion" (2025), and Klippel's work on
  compensation. Making it on purpose, in software, from a different
  signal, is outside what their titles claim; the claims of
  US 12,342,140 could not be read here. The rotary speaker and Doppler
  patents found (US 4,308,422, US 4,308,428, US 4,031,795) are from
  the 1970s and 1980s and long expired. Phase modulation of one signal
  by another is frequency modulation, whose patents expired in the
  1990s. This is not legal advice and a run is not a lawyer.

## Where I looked

- The web, on 2026-11-29: loudspeaker Doppler distortion as a plugin;
  a delay modulated at audio rate by a sidechain or by another track;
  mid and side Doppler, and the side's delay moved by the middle's
  bass; cone excursion with Doppler or intermodulation; a phase
  modulation effect with an external input; plugins named Cone Rider.
- KVR and Plugin Boutique through those searches: Doppler effects,
  rotary speakers, phase distortion, mid and side tools.
- Makers' own pages and manuals: Apple's Phase Distortion (two
  versions of the manual), Kilohearts' product page and manual,
  EffeTune's modulation manual, Igorski's Delirion page.
- Forums: the Renoise thread above. A KVR thread on multiband Doppler
  in Melda's plugins came up and could not be opened.
- Papers: CCRMA's notes on variable delay lines (the textbook way of
  making Doppler), with nothing on one signal riding another's cone.
  DAFx, AES and arXiv were only reached through the searches above,
  so this is the weakest part of the search.
- Patents, by technique: loudspeaker Doppler simulation and reduction,
  rotary speaker simulation. US 5,649,015 ("Speaker simulator") came
  up and its scan had no text to read.

## What would change this

- A plugin or unit in which one signal moves the delay of a different
  signal at audio rate, built round a cone (a resonance and a travel),
  and in particular one with the sides riding the middle.
- Kilohearts' sidechain turning out to be an audio-rate modulator with
  a mid and side mode of its own, or any Doppler or phase distortion
  plugin with a mid and side mode in which one half drives the other.
- A paper on Doppler distortion used across the halves of a stereo
  image on purpose.

## Against the best of its kind

Its kind is modulation driven by a sound: a delay moved by audio, not
by an oscillator. The leaders in `benchmark.json` are Kilohearts Phase
Distortion and Logic Pro's Phase Distortion, with Goodhertz Midside
for the mid and side side of it.

- **The picture.** Above the bar. The cone itself, in profile, at the
  place the middle has thrown it, dashed where it rests and stopped at
  its travel, and behind it what the cone did over the last stretch of
  sound, worked out from the sound itself, carried away from it the
  way its sound is. Logic draws its filter; Kilohearts draws nothing
  of the modulation. Under in one respect: with the sidechain on, the
  page is not sent the other track, so the cone's path is drawn from
  the meter at the rate the page is sent it, and the swing of a fast
  bass is heard and not seen.
- **Precision.** At the bar: the kit's values, with units.
- **Compare and recover.** At the bar: undo, redo and A/B. They are
  forgotten when the editor is closed, the kit's gap.
- **Explains itself.** At the bar: the foot of the sheet.
- **Fits the screen.** At the bar: any window, three densities.
- **Character.** The house look.
- **Presets.** Under: four, against a library. Enough to show what it
  is for.
- **Auto oversampling** is chosen from how fast the cone moves, not
  from how bright the sides are, so it spends a little more than it
  must on a dark sound (`docs/quality.md` has the kit's own gaps).
