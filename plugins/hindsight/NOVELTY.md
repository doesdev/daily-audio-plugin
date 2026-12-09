# What is new about Hindsight

## What is new

A plugin on the master, after whatever squeezes the mix, with the
buses that went into the mix sent to its two side inputs as they left
their own channels. It finds each bus in the finished mix as it sits
there (the kit's fitted keys, `TransientSplit::next_fitted`: an echo
canceller's way of finding a sound in another, done in the split's
bands), so it has both ends of the chain at once: the bus as it was
sent and the same bus as the chain left it. From the two it reads
what the chain did to each bus, moment by moment, and shows it: the
bus as sent behind the bus as it goes out, so what shows of the one
behind is what the chain took. Then it gives some of that back.

- **Back** gives a bus again, moment by moment, what the chain took
  off it: at 100 it is as loud as it was sent, past that louder. On
  made sounds a compressor took 4.5 dB off the first 20 ms of each
  kick and Back at 100 gave 4.3 of it back, moving what is between
  the kicks 30 dB or more under itself; on the bass under the kick it gave 4.2 of the
  4.5 dB the bass dipped, and the kick's top did not move.
- **Edge** lifts the top of one bus's hits above a pitch, and nothing
  else of them or of the mix: 6 dB asked gave 5.7 dB over 9 kHz in the
  first 5 ms of each hit and moved the hits under 400 Hz 0.02 dB.
- **Level** trims one bus where it sits, after everything: the bass 6
  dB down moved the chord 0.02 dB.
- **Hear** plays the mix, one bus as found in it (13 dB clear of what
  is not it on made sounds), as sent, or the mix without it.

Nothing found does this. Every plugin that moves one part of a
finished mix (iZotope's Master Rebalance and Stem EQ, Zynaptiq's
UNMIX::DRUMS) or puts back what a limiter took (iZotope's Unlimiter)
has only the mix, and guesses the part or the peaks from it with a
trained model. Here the part is given, as it was, and found rather
than guessed: what was done to it is measured, not inferred, and so
can be shown and undone in proportion. The papers that measure what
was done to each track of a mix given both ends do it offline, for a
whole song, and give back numbers, not a sound.

On the owner's song, measured privately and not kept, with its own
drum and bass buses sent: the drums as found sit 7.2 dB under the
drums as sent in the first 20 ms of each hit and 5.2 dB under a tenth
of a second before it, and the plugin's own reading says the chain
takes 2.9 dB more off the hits than off the rest, against the 2.0 dB
measured from the truth; on the owner's own print, 1.3 against 1.4. Back at 100 on the drums brought the hits to
4.3 dB under as sent and what is before them to 3.3: the 2.0 dB the
chain put between them is half closed.

## Nearest existing things

- **iZotope Ozone Master Rebalance and Stem EQ**
  (https://www.izotope.com/en/products/ozone/features/master-rebalance,
  https://www.soundonsound.com/reviews/izotope-ozone-12-advanced):
  vocals, bass or drums found in a stereo mix by trained networks and
  moved up to 8 dB, or each of four stems equalised, in real time
  (Stem EQ about 85 ms late in one review). The stems are guessed from
  the mix; nothing is known of what they were before the master
  chain, so what the chain did to them cannot be shown or undone, only
  more done on top.
- **Zynaptiq UNMIX::DRUMS**
  (https://www.pluginboutique.com/product/3-Studio-Tools/80-Drum-Tools/2708-UNMIX-DRUMS,
  https://www.soundonsound.com/reviews/zynaptiq-unmixdrums): drums in a
  finished mix boosted by up to 18 dB or taken nearly out by source
  separation. The same: a guess from the mix, and a level moved, not
  a squeeze undone.
- **iZotope Ozone 12 Unlimiter**
  (https://www.izotope.com/en/products/ozone/features/new-unlimiter):
  peaks a limiter took off a mix put back by machine learning, with a
  learnt threshold and an Amount. It guesses the peaks from the mix,
  for the whole mix; Hindsight measures what was taken off one bus
  from that bus as sent, and gives it back to that bus alone.
- **Stem mastering with a limiter's external side chain** (FabFilter
  Pro-L 2, https://fabfilter.com/help/pro-l/support/externalsidechaining):
  a stem limited by the gain the whole mix would get, so the stems
  carry the master's squeeze. The other way round: there the master's
  gain is put on a stem; here it is read from the stems and taken off.
- **Barchiesi and Reiss, "Reverse Engineering of a Mix"**, JAES 2010
  (https://joshreiss.github.io/documents/2010/BarchiesiReiss-ReverseEngineeringofaMix.pdf),
  and **Colonel and Reiss**, 2021 and 2023
  (https://www.eecs.qmul.ac.uk/~josh/documents/2023/Reverse%20engineering.pdf):
  given every raw track and the final mix, the gains, delays, filters
  and pans (and in the later papers compressors, by differentiable
  processing) that made the one from the others, found offline by
  least squares or gradient descent. The nearest in idea: the same
  two ends. They answer once, for a song, with parameters; Hindsight
  follows the chain as it plays, a few milliseconds behind, and
  changes the sound.
- **US 10,037,750, "Systems and methods for analyzing components of
  audio tracks"** (Rmxhtz Inc., filed 2017; Google lists it as
  expired for an unpaid fee;
  https://patents.google.com/patent/US10037750): a stem and a mix
  given, spectra of each compared to say whether the stem is in a
  remix, for sharing royalties. Detection, by fingerprint; nothing
  measured is given back.
- **The kit's own fitted keys** (`docs/transients.md`, "A key fitted
  to the mix"), built for a limiter in this repo and used by no plugin
  until this one.

## Where I looked

- Web searches, December 2026: rebalancing drums or bass in a
  finished mix; restoring transients a limiter took, with and without
  an unprocessed reference; plugins with two side inputs comparing
  stems with a master bus; per-stem gain reduction of a master
  limiter; reverse engineering a mix from stems.
- KVR, Plugin Boutique and the makers' own pages for iZotope Ozone 9
  to 12, Zynaptiq, FabFilter Pro-L 2, Brainworx bx_limiter, Voxengo
  Elephant and eBusLim (stem limiting with an external side chain).
- AES: Barchiesi and Reiss 2010; Colonel and Reiss 2021 and 2023;
  e-lib 15810 (transients restored where compression is likely,
  from the compressed sound alone); Lee and others 2025 on mixing
  graphs (arXiv 2509.15948).
- Google Patents: stem detected in a mix (US 10,037,750); remixing
  with source gains (LG, US 8,295,494 and US 8,213,641, object
  coding, where the sources are sent alongside the mix by design).

## What would change this

A plugin, free or paid, that takes a bus as it was sent and the mix
as a chain left it, finds the one in the other as it plays, and gives
back what was taken. A patent in force that claims taking a source
out of a processed mix by a filter adapted between the source as it
was and the mix: the echo canceller's way is old and widely used,
which is why it was thought safe, but this run is not a lawyer.

## Against the best of its kind

The leaders are the three above. `benchmark.json` has the seven
points; in short:

- **The picture**: exceeds. Each bus as sent behind the bus as it
  goes out, with what the chain does said in words. None of them can
  draw this, having no bus as sent.
- **Precision**, **compare**, **explains**, **fits**: meets, as the
  kit does; Hear on each bus is the delta the leaders have, and more.
- **Character**: under. Nobody has listened to it.
- **Presets**: under. Six of its own.

## Where it is under

- **A bus that only strikes cannot say what the chain took off its
  hits.** It was found on its own hits, pulled down as they were, so
  against that the hits read as not pulled down at all. What the
  chain takes is read from a bus that holds and dips under the hits:
  the bass. With the drums sent alone, Back gives them next to
  nothing and the lane says why. Next: a reading of the squeeze from
  the mix around the hits, for when there is no held bus.
- **25 ms late.** The split needs 5 ms and the reading of the squeeze
  20 more, over which each bus's own gain is worked out; everything
  waits until it is read. The leaders are later still (Stem EQ about
  85 ms), but a limiter is not.
- **Back raises the peaks the chain was there to hold.** On the
  owner's song through a chain of the tests' own, Back at 100 on the
  drums raised the mix's peak 5.6 dB; on the owner's print, 2.6 dB. What comes after it, or Output and Match, have to answer
  for that; a limiter that knows the buses is the next plugin.
- **A bus that arrives behind the mix is not made up for.** It is
  found only as far as the fit reaches, and the lane says by how many
  samples. A host that lines its side inputs up, or a bus sent from
  before the channel's own latency, avoids it.
- **What the chain did to a bus's tone** is known to the fit and is
  neither shown nor given back.
- **A bus that is not in the mix** is still found a little, by
  chance: sent with no bus that holds beside it, a bus that was never
  in the mix is found 10 dB under itself. Sent beside the bass, what
  Back, Edge and Level then do moves the mix 40 dB under itself.
- **Two side inputs** are tested in the kit's own hosts and not in a
  real one: this is the first plugin with two, and Cubase is said to
  take them.
- **It costs 4.2% of a core at 48 kHz** from a cold start with both
  buses playing, 4.8% with Edge on one bus and 5.7% on both; at
  96 kHz, where it works at half the rate, 4.9% to 6.1%.
- **Measured on made sounds and one song**, and listened to by nobody.
- **The editor**, by the kit's own: A, B and undo are forgotten when
  it closes.
