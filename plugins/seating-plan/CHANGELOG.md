# Seating Plan: what changed

## 0.2.1 (2026-12-26)

- Easier on the computer with small buffers at high sample rates. At 192 kHz with a buffer of 16 samples it could need more time than there was, and drop out; it now needs half. It sounds the same, to the last bit.

## 0.2.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.

## 0.1.0 (2026-12-24)

- First release: every note of a chord given a seat of its own across the stereo field, overtones and all, lowest to highest or from the middle out, walking to new seats as the harmony changes, with mono left as it came in.
