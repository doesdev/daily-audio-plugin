// What Kit Send's picture is worked out from: the sound by pitch, and
// where the lines to whoever takes it run. No page in here, so it can
// be tested without one.

const clamp = (v, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v))

export const STEPS = 44
const [FROM, TO] = [20, 20000]
// The quietest that is drawn.
export const FLOOR_DB = -72

// The middle of step `k` in Hz, even steps of pitch from 20 Hz to
// 20 kHz.
export const stepHz = (k) => FROM * Math.pow(TO / FROM, (k + 0.5) / STEPS)

// How loud each step is, in dB, from a spectrum's `bins`: the loudest
// of those in it, or down low, where a step is narrower than a bin,
// what lies there between two of them.
export const stepsOf = (bins, rate) => {
  const wide = rate / 2 / bins.length
  const between = (at) => {
    const k = clamp(Math.floor(at), 0, bins.length - 2)
    return bins[k] + (bins[k + 1] - bins[k]) * clamp(at - k)
  }
  return Array.from({ length: STEPS }, (_, k) => {
    const half = Math.pow(TO / FROM, 0.5 / STEPS)
    const [lo, hi] = [stepHz(k) / half / wide, stepHz(k) * half / wide]
    const inside = bins.slice(Math.ceil(lo), Math.floor(hi) + 1)
    return inside.length ? Math.max(...inside) : between((lo + hi) / 2)
  })
}

// How tall a step `db` loud is drawn, from 0 to 1.
export const tallOf = (db) => clamp((db - FLOOR_DB) / -FLOOR_DB)

// What is left of `db` with a `share` of it sent, `level` dB up.
export const sentDb = (db, share, level) =>
  db + level + 20 * Math.log10(Math.max(1e-6, share))

// How far down each of `count` names sits, from 0 to 1, close about
// the middle while they are few.
export const seats = (count) => Array.from({ length: count }, (_, i) =>
  0.5 + (i - (count - 1) / 2) * Math.min(0.2, 0.9 / count))

// The names there is room to draw, and how many are left out.
export const named = (names, most = 5) => names.length <= most
  ? names
  : [...names.slice(0, most - 1), `and ${names.length - most + 1} more`]

// `text` cut to `room`, with dots where it was: `wideOf(text)` is how
// much of it a text takes.
export const cut = (text, room, wideOf) => {
  if (wideOf(text) <= room) return text
  const dotted = (n) => `${text.slice(0, n).trimEnd()}...`
  const fits = Array.from(text, (_, n) => n)
    .findLast((n) => wideOf(dotted(n)) <= room)
  return dotted(fits ?? 0)
}
