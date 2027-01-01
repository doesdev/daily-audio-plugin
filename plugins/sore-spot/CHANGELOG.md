# Sore Spot: what changed

## 0.1.5 (2027-01-01)

- A little lighter on your CPU, and it sounds the same to the last digit.

## 0.1.4 (2026-12-30)

- Fixed: with Input up and Output down by as much, or the other way about, the first moments of a song or a render were too loud, by 24 dB at the worst, and so was the moment a preset moved them both. It is now as loud from the first sample as it is once settled, and stays so as the two move.

## 0.1.3 (2026-12-29)

- Fixed: with **Always wait for it** picked for a sidechain another DAP plugin sends, some hosts stopped your song every two seconds to make it a little later each time, and the sidechain stayed late all the same. It is now on time, and your song is stopped at most once or twice, as it settles.
- The track a sidechain is sent from is now held back as long as the plugin that waits for it, and your host is told. That is what puts the two on time in a host that starts a late track sooner. Both plugins have to be from this day on.

## 0.1.2 (2026-12-29)

- The first few milliseconds after it starts, in a render as well, are oversampled as much as the rest.
- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.1.1 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.1.0 (2026-12-28)

- First release: three bands, each with a valve pushed by how roughly the notes rub inside that band, so only the part of the sound that clashes grits up.
