# Brimful: what changed

## 0.1.2 (2026-12-09)

- A When rendering setting, in Settings, starting at Best. Best is what
  a render already got; As playing renders exactly what you hear
  while playing, for when a render must be what was heard.

## 0.1.1 (2026-12-09)

- A render to a file at 88.2 kHz and up holds the ceiling with true
  peak as it does at 48 kHz, taking off only what lies over 92% of the
  way to the top, where playing there takes off everything over
  22 kHz to save the processor. A tone at 30 kHz under the ceiling
  now comes through a render untouched; the ceiling holds the same.

## 0.1.0 (2026-12-09)

- First release: a limiter that rides three bands into a ceiling that
  holds by true peak, shows how far the riding moves the balance of
  the mix, and gives as much of it back as you want with Hold.
