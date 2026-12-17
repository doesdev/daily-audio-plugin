# What is new about Switchgear

## What is new

Switchgear is a transformer switched on by the track's own hits. Every
strike the detector finds offsets the core's flux the way an inrush
does, by the strike's own strength, and the offset relaxes back over
Settle. Hits that come before it has relaxed overlap, so a run of them
leans the core further than one, and while the core leans, the sound
playing through it is bent round the lean: even harmonics, and some of
the bass given up, swelling after each hit and settling away. With the
sidechain on it is another track's hits that switch this one's core.

Three things make it more than saturation that follows a level:

- **It is written by the strike, and it adds up.** Each hit
  contributes its own strength, weighed against how loud the sound is
  at that moment, so a quiet strike leans the core little and a loud
  one far. Runs of hits stack: a fill leans the core further than its
  last hit alone.
- **It relaxes on a time you set, not on what follows.** Every offset
  decays to a thousandth of itself over Settle, whatever plays in
  between; the sound does not erase it, time does.
- **It is one way.** A strike only ever leans the core further over,
  never back, the way an inrush offsets the flux whichever way the
  switching happened.

The levers it is built on: transient detection (Sense says how easily
a hit is found) and the kit's transformer, with all seven of its
settings in its own window.

## Nearest existing things

- **Lodestone** (this repo, 2026-11-30): a transformer whose core
  remembers the last hit, and the sound that follows wipes the memory
  as it plays. Switchgear's lean is not a memory of one hit: every hit
  adds its own offset, the offsets stack, and each decays over Settle
  no matter what plays. Lodestone's memory is erased by level and held
  through silence; Switchgear's is erased only by time.
- **Inrush** (this repo, 2026-12-11): the same physics as an
  instrument, where each note switches a transformer on and a key
  remembers how its last note was cut off. Switchgear is an effect on
  any track, driven by a detector finding hits in the audio, or in a
  sidechain.
- **FabFilter Saturn 2**'s modulation: an envelope follower that
  "will follow the loudness or transients of the audio signal it
  triggers on" and can move almost any setting. A follower could move
  a saturation setting by how loud the hits are. What it follows is
  the level now, continuously; it does not add up one strike's
  offset over the next, and it has no decay of its own set apart from
  the follower's. https://www.fabfilter.com/help/saturn/using/modulation
- **EffeTune Tube Simulator**: models an output transformer's core and
  shows a "Transformer Flux" reading the harder low frequencies push
  upward. The nearest found to showing flux, but it is a level-driven
  readout of one circuit's state, not an offset written by hits and
  relaxed over a time you set.
  https://github.com/Frieve-A/effetune/blob/main/docs/plugins/saturation.md
- **Fire** (open source, jerryuhoo): a multiband distortion whose
  Transformer mode uses the Jiles-Atherton hysteresis law with
  remanence. There the core's memory is a side effect of the loop,
  made by every swing of the signal; Switchgear writes the offset from
  detected hits alone and decides how long each lasts.
  https://github.com/jerryuhoo/Fire
- **Inrush current in power engineering**: the textbook describes a
  switched-on transformer's flux offsetting by the switching angle and
  the residual flux, decaying with a circuit time constant. That is
  the physics Switchgear borrows; no audio effect found applies it to
  a track's own hits.
  https://www.idc-online.com/technical_references/pdfs/electrical_engineering/Transformer_Inrush.pdf
- Also checked, and all static or level-driven with nothing hit-
  written: Kazrog True Iron, MELTDOWN (13x.audio), Magnetizer
  (VoxSamples), Stoke (VitricAudio), TransfoModel (b-hplugins),
  TR-SATURN (Pleaf Tea Audio), MTransient (MeldaProduction), Fe26
  (Stillwell Audio).

## Where I looked

- The web, on 2026-12-16: transformer saturation switched by
  transients or hits; inrush current as an effect; a flux offset that
  decays over a set time; saturation whose drive follows detected
  onsets; plugins named for inrush, magnetisation or switchgear.
- KVR and the makers' own pages, through those searches: the eight
  plugins above, plus Kazrog True Iron and FabFilter Saturn 2 as the
  field's leaders. True Iron's guide was read in full; it says nothing
  of hits or transients driving the core.
- GitHub, for open source: the saturation topic and searches pairing
  transformer, flux, inrush and transient. Fire and EffeTune's tube
  simulator came up; neither keys an offset from detected hits.
- Papers and patents, by technique: inrush and residual flux. What
  came up was power engineering (the reference above) and protection
  relays, none near an effect. This is not legal advice.

## What would change this

- A saturator or transformer emulation where a detected transient adds
  an offset to the core's flux, the offsets stack across hits, and
  each decays over a user-set time. Fire's Transformer mode is the one
  to re-check if it grows a hit-driven drive.
- A modular patch shipped as a preset that routes a transient detector
  to a saturation drive with a fixed decay. Possible to build in such
  tools; none was found built and shipped.

## Against the best of its kind

Its kind is the transformer and character saturator. The leaders are
Kazrog True Iron and FabFilter Saturn 2; `benchmark.json` has each of
the seven points. Where it is under:

- **The picture** is its own (the lean over the last few seconds, and
  the shape one strike draws at these settings), but it shows no
  spectrum of what is added, which Saturn 2 shows.
- **Characters**: six transformer voicings in True Iron against the
  kit's five transformer characters, none set against the hardware by
  ear.
- The kit's gaps: A/B and undo are forgotten when the editor closes,
  and nothing can be modulated, which Saturn 2 does broadly.
- Verified here, this run being on Windows: the whole check, the kit's
  editor tests in a real WebView2, and both validators, pluginval and
  clap-validator, run against the bundle. What no machine does is hear
  it; the ledger is where a person says that, and it waits.