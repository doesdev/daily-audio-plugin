// What Rough Patch's page works out to draw: how rough two partials
// are together, how rough a set of them is, and the push a reading
// gives. The same sums as src/rub.rs and src/lib.rs, held to the same
// numbers by a test on each side.

// Sethares' fit of Plomp and Levelt's curve.
const [B1, B2, S1, S2, DSTAR] = [3.5, 5.75, 0.0207, 18.96, 0.24]

// Two pure tones as loud as each other where they rub most, against
// their power: a reading of one.
export const WORST = 0.09038726

// The top of From, To and the Rough meter, in percent.
export const RUB_TOP = 300

// How rough two pure tones are together.
export const pair = (f1, a1, f2, a2) => {
  const low = Math.min(f1, f2)
  const apart = Math.abs(f2 - f1)
  const s = DSTAR / (S1 * low + S2)
  return a1 * a2 * (Math.exp(-B1 * s * apart) - Math.exp(-B2 * s * apart))
}

const powerOf = (partials) =>
  partials.reduce((sum, [, a]) => sum + a * a, 0)

// Every pair of partials, each a pitch in Hz and an amplitude, with
// how much of the reading it makes, in percent.
export const pairs = (partials) => {
  const power = powerOf(partials)
  if (power <= 0) return []
  return partials.flatMap(([f1, a1], i) => partials.slice(i + 1)
    .map(([f2, a2], k) => ({
      low: Math.min(f1, f2),
      high: Math.max(f1, f2),
      one: i,
      other: i + 1 + k,
      rough: pair(f1, a1, f2, a2) / power / WORST * 100
    })))
}

// How rough a set of partials is against its power, in WORSTs.
export const roughness = (partials) =>
  pairs(partials).reduce((sum, { rough }) => sum + rough, 0) / 100

// The partials as the page is told them, [hz, dB], as [hz, amplitude].
export const amplitudes = (told) =>
  told.map(([hz, db]) => [hz, Math.pow(10, db / 20)])

// How far from Smooth toward Rough a reading pushes, as in src/lib.rs.
export const shareAt = (rub, from, to) => to > from
  ? Math.min(1, Math.max(0, (rub - from) / (to - from)))
  : (rub >= from ? 1 : 0)

export const pushAt = (smooth, rough, from, to, rub) =>
  smooth + (rough - smooth) * shareAt(rub, from, to)

// What is drawn with no sound yet: an organ's A3 and B flat 3, five
// harmonics each, a semitone apart.
export const RESTING = [57, 58].flatMap((note) => [1, 2, 3, 4, 5]
  .map((k) => [440 * Math.pow(2, (note - 69) / 12) * k, -6 - 20 *
    Math.log10(k)]))
