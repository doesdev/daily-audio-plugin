// Trickle's page works out each opening as the sound does
// (`height_of` and `hold_s` in src/tap.rs, and the test of the same
// numbers in tests/sound.rs): change one and change the other.

export const SMALLEST = 0.25
export const BIGGEST = 4
export const FURTHEST = 2
export const LONGEST_OPEN_S = 2
// How many drops the count the sound shows goes up to, and the
// longest time it shows since a drop or between two, in seconds.
export const DROPS_SHOWN = 64
export const TIMES_SHOWN_S = 4
// The readings the page keeps, a second.
export const READINGS_A_SECOND = 30

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// How far a drop of `size` (against the usual) opens the gate.
export const heightOf = (size, weight) =>
  Math.min(FURTHEST,
    clamp(size, SMALLEST, BIGGEST) ** clamp(weight, 0, 1))

// How long it holds the gate open, in seconds, at an Open of `openMs`.
export const holdS = (openMs, size) =>
  Math.min(LONGEST_OPEN_S, openMs * 0.001 * clamp(size, SMALLEST, BIGGEST))

// Each drop that fell among the readings, found where the drop count
// moved on: `{ at, size, gap }`, `at` in readings, to the sample by
// how long before the reading it fell, and `gap` the seconds since the
// drop before it. The count goes round at `DROPS_SHOWN`; more than one
// between two readings is told as the last of them.
export const fallen = ({ counts, sizes, since, gaps }) => counts
  .map((count, i) => ({ count, i }))
  .filter(({ count, i }) => i > 0 && count !== counts[i - 1])
  .map(({ i }) => ({
    at: i - since[i] * TIMES_SHOWN_S * READINGS_A_SECOND,
    size: sizes[i] * BIGGEST,
    gap: gaps[i] * TIMES_SHOWN_S
  }))

// What the times between the last drops say, in words: one time over
// and over is even, two is long and short, and so on, each to within
// a fiftieth of their mean.
export const pattern = (gaps) => {
  if (gaps.length < 4) return 'Waiting for drops'
  const mean = gaps.reduce((a, b) => a + b, 0) / gaps.length
  const kinds = new Set(gaps.map((g) => Math.round(g / mean * 50))).size
  if (kinds === 1) return 'Falling evenly'
  if (kinds === 2) return 'Long and short'
  if (kinds === 3) return 'Long, short, short'
  return 'Never the same twice'
}
