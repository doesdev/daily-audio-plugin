# What is new about Roundabout

## What is new

Movement from side to side that comes out of the notes themselves.
Two notes a little apart beat: together they swell and fade, as many
times a second as they are hertz apart. Roundabout cuts the sound into
up to twenty-four parts from low to high, reads the beat in each, and
moves that part across the stereo field once for every beat of its
own: it climbs on one side, is loudest as it crosses the middle, fades
on the other, and comes back round while it is quiet. So a detuned
pad or a twelve-string chord goes round by itself, slowly in the bass
and quickly up high, each part at the speed its own strings set, and a
note with no beat in it stays in the middle. There is no oscillator
and no tempo. The swell can be taken out of the level at the same time
(Swell), so that what was heard as a throb is heard only as movement.
What moves is put on the sides alone, so in mono it is the sound as it
came in.

What decides where a part stands is not how loud it is, which is what
a panner with a follower on it goes by, but where it is in its own
beat: the same loudness is on the left on the way up and on the right
on the way down.

## Nearest existing things

- **SoundGhost Orbit** (https://soundghost.net/product/orbit/): an
  auto-panner in three bands, each with modulators for position,
  width and volume, whose shapes include "a live envelope that reacts
  to how loud it actually gets". The nearest found. Its envelope puts
  a band where its loudness says, so a swelling band goes out and
  comes back the same way, and a hit or a dying note moves it as much
  as a beat does. It does not look for beats, has three bands, where
  a chord has many more beats than that, and offers a meter to watch
  mono by, where here mono is untouched.
- **Cableguys PanShaper** (https://www.cableguys.com/panshaper): three
  bands, each with a drawable panning shape and an envelope follower
  that can "pan harder as volume increases". The same difference.
- **Melda MAutopanMB**
  (https://www.adsrsounds.com/product/software/mautopanmb/): up to six
  bands, any setting moved by an oscillator, a level follower, an
  envelope, chance or a pitch detector. The same again; and
  **MSpectralPan**
  (https://www.soundgym.co/blog/item?id=melda-productions-mspectralpan)
  pans each pitch by a drawn curve with the same modulators on it.
- **Sound Particles Brightness Panner**
  (https://www.soundparticles.com/products/brightnesspanner) and its
  siblings pan the whole sound by its brightness, pitch, level or the
  host's beat.
- **The Beating Equalizer** (Rauhala, DAFx 2007,
  https://dafx.de/paper-archive/2007/Papers/p181.pdf): adds or alters
  the beating of single partials of a piano tone by moving the gain of
  a filter on each. The other half of the thought, the beat as a thing
  to be worked on, with nothing in its title or summary about where
  the sound stands. The paper itself would not open from here.
- **US 6,005,946 and EP 0,825,800** (mono to several channels): bands
  each through a comb of its own. Fixed; nothing follows the sound.
- **EP 1,613,129** (a pseudo-stereo signal): a note and its harmonics
  to one channel and what is left to the other. Not by beats.
- **US 8,035,024** (phase-staggered panning): several panners moved by
  one varying control at different phases. The control is an
  oscillator or a triggered shape. Not read in full.
- **Stillwide** (this line): width that opens while one note holds.
  It follows pitch and moves one width; nothing in it goes round.

## Where I looked

- The web, for what it does and not what it is called: "plugin
  converts beating between detuned notes into stereo panning
  movement", "multiband auto-pan envelope follower per band level
  drives pan position", "auto panner driven by the sound's own
  amplitude envelope derivative", "spectral plugin per-bin amplitude
  fluctuation stereo", "remove or exaggerate beating between
  partials", and for effects by the well known free makers that widen
  a detuned chord by its beats.
- KVR, Plugin Boutique and the round-ups of auto-panners, through
  those searches.
- DAFx's archive, for effects that work on the slow modulation of each
  band: modulation extraction, envelope shaping and the Beating
  Equalizer. Nothing that moves the sound by it.
- Patents, by technique, through the same searches: stereo made from
  mono by band, and panning set by a beat frequency or by the swell of
  a band.
- Not read: the Beating Equalizer's own pages and a KVR thread on
  moving the levels of partials, neither of which would open; the
  manuals of the panners above, beyond their makers' and sellers'
  pages; Max for Live devices and Reaktor patches, where a person
  could build an envelope's slope on a pan in each band.

## What would change this

- A panner or widener that moves each part of a sound by where it is
  in its own swell and not by how loud it is or by an oscillator.
- A patent in force on placing a band by the phase or the slope of its
  own amplitude modulation. Then it is withdrawn.

## Against the best of its kind

The leaders in `benchmark.json` are SoundGhost Orbit and Cableguys
PanShaper.

- **Picture**: every part of the sound as a dot going round its own
  ring, low at the foot and high at the top, loud in front and quiet
  behind, so the speed and the reach of each beat are seen. Orbit
  draws a stereo field over a spectrum and PanShaper the curve a
  person drew. Neither has rings, since in neither does the sound go
  round by itself.
- **Precision**: the kit's values, typed or dragged. Neither leader's
  page says what theirs do.
- **Compare and recover**: undo, redo and A/B, where PanShaper's page
  promises undo of its curves. Forgotten when the editor closes, the
  kit's gap.
- **Explains itself**: an about for every setting at the foot.
  PanShaper has help built in as well.
- **Fits the screen**: any size and three densities, as both resize.
- **Character**: the house look.
- **Presets**: six of its own. Under both, which ship more and, in
  PanShaper's case, whole banks of curves.

Where the sound itself is under:

- It is 45 ms late, which a host makes up for and a person playing
  through it does not. A panner that only turns a gain has none.
- One length of frame serves every pitch, so in the bass two notes
  less than about 60 Hz apart are in one hill of the spectrum and go
  round as one.
- It needs a beat to work on: a dry lone voice is left where it is.
- There is no way to set the speed, on purpose. Orbit and PanShaper
  are the ones to reach for to pan in time with a song.
