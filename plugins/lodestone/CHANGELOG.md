# Lodestone: what changed

## 0.2.2 (2026-12-01)

- A host that works in doubles (64-bit) is given its sound back in
  doubles. Bypassed, or wherever the plugin leaves the sound alone,
  it comes back exactly as it went in, where it was rounded on the
  way through.

## 0.2.1 (2026-12-01)

- Fixed: a low note had a faint hiss under it, and a render at Best
  made it louder, not quieter. At its defaults at 192 kHz the hiss
  was 86 dB under a 30 Hz note playing and 74 dB under rendered at
  Best. It is now 125 dB under both ways.
- A mix by band costs about a third of what it did, and a change of
  band fades from the old to the new where it stepped across in
  thirty small steps.

## 0.2.0 (2026-12-01)

- New: Mix by band. The small button beside Mix opens a sheet where
  the mix is set for each part of the spectrum: up to six bands,
  drawn by cutting one in two with a double click and dragging its
  borders. Only what Lodestone changed is divided, so the sound that
  came in is never filtered.
- A mix by band adds latency, 5 to 40 ms as the bands need, shown in
  the sheet. With one band, which is the plain Mix, nothing changes
  and there is none.

## 0.1.1 (2026-12-01)

- Fixed: the Transformer window opened in the sheet was cut off and given
  scrollbars when it needed more height than the sheet had, most
  easily seen with the rows set to dense. The sheet grows for it
  again, and nothing in it scrolls unless it is laid over the whole
  editor.
- Fixed: with the rows set to dense, the button that widens a panel
  sat partly under Done.

## 0.1.0 (2026-11-30)

- First release: a transformer whose core remembers the last hit,
  leaning the way the hit swung until what follows wipes it, and
  holding it through silence.
