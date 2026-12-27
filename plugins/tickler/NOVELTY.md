# What is new about Tickler

## What is new

An effect that is a superregenerative receiver tuned to a note, with
the track as what it receives. A valve keeps a tank ringing at the
pitch Tickler is tuned to, pushed so hard that its grid charges and
chokes it: the tone dies, the charge leaks away, and the tone builds
again, a few times a second, the way a squegging valve does
(`kit_dsp::ValveLoop`, Quench's oscillator). The sound coming in goes
into that tank, so each build starts from whatever of the sound is
at the tank's pitch, not from the valve's hiss. The more of the track
there is at that one pitch, the sooner each pulse comes; the same
loudness anywhere else leaves the pulse at its own pace; and enough
of it at the pitch keeps the tank swinging through the quench, so
the pulsing smooths into a held tone. The pulse is a tone the plugin
makes, mixed in with the track, and what speeds it up or holds it
still is how much the track plays the note it is tuned to.

That is Armstrong's superregeneration (1922), whose whole point is
that the build-up time follows how much signal is at the tuned
pitch, turned from a way of hearing a radio station into an effect
that hears one note of a mix. Nothing found does that.

## Nearest existing things

- **Quench** (this repo, `plugins/quench`): the same valve
  oscillator, as an instrument whose notes squeg out of the valve's
  hiss. Nothing goes into its tank but a key's strike. Tickler lets a
  track into the tank, which is the whole of what makes the pace
  follow the sound.
- **Superregenerative receivers**
  (https://en.wikipedia.org/wiki/Superregenerative_receiver,
  Armstrong's paper https://earlyradiohistory.us/1922sup.htm): the
  technique, for radio. The quench runs at tens of kilohertz far
  above what is heard and what is wanted is the station's sound,
  recovered from the pulses; here the quench is the rhythm heard,
  the tank is tuned inside the audio band, and what is wanted is the
  pulse itself.
- **Soundtoys Tremolator**
  (https://www.soundtoys.com/wp-content/uploads/Tremolator-Manual.pdf):
  a tremolo whose Rate mod and Depth mod follow the input's envelope.
  The rate there follows how loud the whole sound is and moves a
  tremolo on the sound itself. In Tickler the pace follows how much
  of the sound is at one pitch, a loud sound elsewhere does nothing
  to it, and what pulses is a tone the plugin makes. With Quench at a
  note of the song's tempo both keep time, and in Tickler how loud
  each pulse gets is still what there is of one note.
- **Resonators**: Kilohearts Resonator
  (https://www.kilohearts.com/products/resonator), Steinberg HALion's
  Resonator
  (https://steinberg.help/halion/v7/en/halion/topics/effects_reference/resonator_effect_r.html),
  and filter pinging in modular synthesis
  (https://www.perfectcircuit.com/signal/modular-synthesizer-filter-pinging):
  a tuned ring a sound excites, steady while it is fed. None quenches
  and builds again, so none has a pace for the sound to change.
- **AudioThing and Hainbach Gong Amp**
  (https://www.audiothing.net/docs/AudioThing_GongAmp.pdf): a gong
  behind an amplifier, with a Howl that moves the gong when
  overloaded. A feedback that rings, not one that chokes itself and
  builds again on a pace the sound sets. Shiver in this repo is the
  same kind (a valve's wire that howls).
- **veles.audio Feedback Emulator**
  (https://www.kvraudio.com/product/feedback-emulator-by-veles-audio/details)
  and **Circuit Haze Howl**
  (https://bedroomproducersblog.com/2026/09/22/circuit-haze-howl/):
  self-oscillating loops held steady by a gain control, or rung into
  a held tone. Neither quenches.
- **Patents**: superregenerative detectors are claimed as radio
  circuits (US 2,644,080, self-quench superregenerative amplifier,
  https://patents.google.com/patent/US2644080, long lapsed; US
  5,751,197, low-power self-quenching superregenerative detector,
  https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5751197,
  filed 1996 and so lapsed). Nothing found claims a superregenerative
  stage as a musical effect. This is not legal advice.

## Where I looked

- KVR and Plugin Boutique by what it does: a resonator that pulses,
  a self-oscillating effect locked or synced by the input, a tremolo
  whose rate the sound sets; Kilohearts, Soundtoys, Steinberg and
  Apple's own effects.
- GitHub and free plugins: "super-regenerative audio effect plugin"
  (Regrader by igorski is a degrading delay, Kilohearts' and
  EffeTune's lists have nothing of the kind).
- Papers: DAFx and the radio literature on superregeneration and
  injection locking (Superregeneration Revisited, ResearchGate
  338974670); nothing musical.
- Patents, by technique: "self-quenching superregenerative", "musical
  effect self-quenching oscillator driven by audio".

What was not covered: hardware pedals and Eurorack modules sold
without a manual online, and anything in a language other than
English.

## What would change this

An effect, pedal or module whose own tone quenches and builds again
with the input fed into its tank, so that the input's content at its
pitch sets the pace. A tremolo or gate whose rate follows a band
pass of the input would be near, though it pulses the sound and not
a tone of its own.

## Against the best of its kind

The kind is a resonator or a tremolo on a track; `benchmark.json`
holds it against Kilohearts Resonator, Soundtoys Tremolator and
Gong Amp.

- **Picture**: the sound at the tank's pitch and the pulses it set
  off, on one line of time, over the sound's spectrum with the
  tank's tuning drawn into it. None of the three shows what it
  hears; Tremolator draws its shape. Under in that the pulses are
  drawn from meters a block at a time, not from the tank's swing
  itself.
- **Precision**: the kit's values: typed, fine, a default a double
  click away. Meets.
- **Compare and recover**: the kit's undo, redo, A/B and Match.
  Meets, with the kit's gap: forgotten when the editor closes.
- **Explains itself**: every setting has words at the foot. Meets.
- **Fits the screen**: the kit's scaling and densities. Meets.
- **Character**: the house look, and a sound nobody else makes.
  Nobody has listened to it.
- **Presets**: seven. Tremolator and Resonator ship many more. Under.
