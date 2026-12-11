# Brimful: what changed

## 0.1.7 (2026-12-11)

- You can now hear what an export at Best will be before making it.
  When playing, in Settings, starts at Light, which is Brimful as it
  has always played. Set it to As rendered and playing holds the
  ceiling the export's way. That is about 35 ms later than Light, and
  heavy: on a loud mix it can take half a processor core or more at
  44.1 or 48 kHz, and more than a slow machine has at 96 kHz. It is for
  listening back to a master, not for tracking.
- With When playing at As rendered, an export is what you heard,
  whichever way When rendering is set.
- An export at Best is made in about two thirds of the time it took
  in 0.1.6. Its sound is the same to well under what can be heard.

## 0.1.6 (2026-12-11)

- An export with When rendering at Best holds the ceiling a better
  way than playing can afford. Where playing turns the whole sound
  down for a moment when a drum goes over, the export changes only
  what has to change, where the sound itself hides it: what rides
  on the drum stays where it was, the sides keep their clarity, and
  a hot stretch holds together better. The export will not sound
  exactly as what you heard while playing; As playing still renders
  just that.
- An export at Best is 21 ms later than before at 44.1 and 48 kHz,
  which your host is told and takes up. It is also slower to make:
  a minute of a loud mix takes most of a minute.

## 0.1.5 (2026-12-10)

- The manual says where the bands are cut in its own words, and names
  no other product.

## 0.1.4 (2026-12-10)

- It opens, and Init leaves it, doing nothing to a sound under full
  scale: no band is pushed and the ceiling is at 0 dB, where it used
  to open pushed for a loud mix with the ceiling at -1 dB. Songs you
  have saved keep their settings. The old opening is the first preset.
- The first preset is now called A loud mix, ridden, and each preset
  sets its own pushes and ceiling.
- A Mix on the Ride tab, plain or by band: how much of the ridden
  bands is heard against the sound as it was driven in. It comes
  before the ceiling and the dither, so the ceiling holds at any mix.

## 0.1.3 (2026-12-09)

- How loud the master is, under the ceiling: a lane with the loudness
  now and over three seconds across the same four seconds as the
  bands, your target dashed across it, and in words the integrated
  loudness against the target, its range and the true peak. It counts
  from when you press play, keeps what it read when you stop, and
  starts again at Restart.
- A Finish tab: Target, Dither, Shape and Restart. Dither rounds what
  goes out to 24, 22, 20, 18 or 16 bits, last of all, with its hiss
  Flat or shaped away from where the ear hears best for the session's
  rate; the ceiling still holds with the dither in, and silence stays
  silent.
- The window opens a little larger, so the bands keep their room
  beside the new lane.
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
