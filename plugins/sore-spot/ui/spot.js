// What Sore Spot's page works out to draw: how rough two partials are
// together, how rough each band's partials are, and the push a reading
// gives. The same sums as kit_dsp's ear and src/lib.rs, held to the
// same numbers by a test on each side.

// Sethares' fit of Plomp and Levelt's curve.
const [B1, B2, S1, S2, DSTAR] = [3.5, 5.75, 0.0207, 18.96, 0.24]

// Two pure tones as loud as each other where they rub most, against
// their power: a reading of one.
export const WORST = 0.09038726

// The top of From, To and each band's Rough meter, in percent.
export const RUB_TOP = 300

// The pushes a person can set, in dB: a Push meter's scale.
export const [PUSH_FLOOR, PUSH_CEILING] = [-12, 24]

// How rough two pure tones are together.
export const pair = (f1, a1, f2, a2) => {
  const low = Math.min(f1, f2)
  const apart = Math.abs(f2 - f1)
  const s = DSTAR / (S1 * low + S2)
  return a1 * a2 * (Math.exp(-B1 * s * apart) - Math.exp(-B2 * s * apart))
}

// The band a pitch lies in, for the two borders in Hz.
export const bandOf = (hz, [low, high]) =>
  (hz >= low ? 1 : 0) + (hz >= high ? 1 : 0)

// Each band's power: the partials whose pitch lies in it.
const powers = (partials, borders) => partials.reduce((sums, [hz, a]) => {
  const b = bandOf(hz, borders)
  return sums.map((sum, k) => k === b ? sum + a * a : sum)
}, [0, 0, 0])

// Every pair of partials, each a pitch in Hz and an amplitude, with
// the band it counts in (that of its lower partial) and how much of
// that band's reading it makes, in percent.
export const pairs = (partials, borders) => {
  const power = powers(partials, borders)
  return partials.flatMap(([f1, a1], i) => partials.slice(i + 1)
    .map(([f2, a2]) => {
      const low = Math.min(f1, f2)
      const band = bandOf(low, borders)
      return {
        low,
        high: Math.max(f1, f2),
        band,
        rough: power[band] > 0
          ? pair(f1, a1, f2, a2) / power[band] / WORST * 100
          : 0
      }
    }))
}

// How rough each band's partials are against that band's power, in
// WORSTs, low first.
export const roughnessByBand = (partials, borders) =>
  pairs(partials, borders).reduce((sums, { band, rough }) =>
    sums.map((sum, k) => k === band ? sum + rough / 100 : sum), [0, 0, 0])

// The partials as the page is told them, [hz, dB], as [hz, amplitude].
export const amplitudes = (told) =>
  told.map(([hz, db]) => [hz, Math.pow(10, db / 20)])

// How far from Smooth toward Rough a reading pushes, as in src/lib.rs.
export const shareAt = (rub, from, to) => to > from
  ? Math.min(1, Math.max(0, (rub - from) / (to - from)))
  : (rub >= from ? 1 : 0)

export const pushAt = (smooth, rough, from, to, rub) =>
  smooth + (rough - smooth) * shareAt(rub, from, to)

// A Push meter's fraction as a push in dB.
export const pushOf = (fraction) =>
  PUSH_FLOOR + fraction * (PUSH_CEILING - PUSH_FLOOR)

// What is drawn with no sound yet: a bass a whole tone off its root
// low down, a clean fifth in the middle, and a lone high line.
export const RESTING = [
  [110, -12], [123.5, -14], [220, -20], [247, -22],
  [440, -16], [659.25, -18], [880, -26], [1318.5, -28],
  [4186, -24]
]
