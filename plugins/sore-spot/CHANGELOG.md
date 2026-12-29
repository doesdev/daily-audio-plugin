# Sore Spot: what changed

## 0.1.2 (2026-12-29)

- The first few milliseconds after it starts, in a render as well, are oversampled as much as the rest.
- Kit Introspect can show what your host has asked of it, in the order it asked, and a capture takes that along, so that what goes wrong in one host alone can be found.

## 0.1.1 (2026-12-28)

- Fixed: in the VST3, a setting you moved while the host was running no sound, with no audio device or on a track it had put to sleep, was not saved with the project. It is now.

## 0.1.0 (2026-12-28)

- First release: three bands, each with a valve pushed by how roughly the notes rub inside that band, so only the part of the sound that clashes grits up.
