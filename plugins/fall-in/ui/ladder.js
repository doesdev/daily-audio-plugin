// The rule each overtone is pulled by, for the picture: the same sums
// as `src/law.rs`, held to the same numbers by a test on each side.

export const PARTIALS = 12
export const HOLD_MOST = 3

const DRUMHEAD = [
  1.0, 1.594, 2.136, 2.296, 2.653, 2.918, 3.156, 3.501, 3.600, 4.060, 4.231,
  4.602
]
const BAR_ROOTS = [4.73004, 7.85320, 10.99561, 14.13717, 17.27876]
const STIFF = 0.02

const barRoot = (i) => i < BAR_ROOTS.length
  ? BAR_ROOTS[i]
  : (2 * i + 3) * Math.PI / 2

const ring = (m) => m * (m * m - 1) / Math.sqrt(m * m + 1)

const BODIES = [
  (k) => (barRoot(k) / barRoot(0)) ** 2,
  (k) => ring(k + 2) / ring(2),
  (k) => DRUMHEAD[k],
  (k) => (k + 1) * Math.sqrt((1 + STIFF * (k + 1) ** 2) / (1 + STIFF))
]

// The overtones of a body over its lowest, from the lowest up.
export const ratios = (body) =>
  Array.from({ length: PARTIALS }, (_, k) => BODIES[body](k))

// Those of a sound brought in, whose modes are in the order they are
// heard most of: as many as a key strikes, from the lowest up.
export const ownRatios = (modes) => modes.slice(0, PARTIALS)
  .map(([ratio]) => ratio)
  .sort((a, b) => a - b)

// Whether an overtone is the note itself, to half a semitone.
export const isNote = (ratio) => Math.abs(ratio - 1) < 0.03

// The harmonic an overtone is pulled towards.
export const harmonic = (ratio) => Math.max(1, Math.round(ratio))

export const settleFor = (settle, hold, velocity) =>
  settle * (1 + HOLD_MOST * hold * velocity * velocity)

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

export const pullAt = (pull, settle, t) => settle > 0
  ? pull * clamp(t / settle, 0, 1)
  : pull

// Where an overtone `off` its harmonic (the harmonic less where it would
// be) is heard on average, less its harmonic: Adler's beat.
export const heardOff = (off, pull) => {
  const left = off * off - pull * pull
  return left > 0 ? -Math.sign(off) * Math.sqrt(left) : 0
}

// When it is caught, in seconds from the strike, or null if never.
export const caughtAt = (off, pull, settle) => {
  if (Math.abs(off) > pull) return null
  return pull > 0 ? settle * Math.abs(off) / pull : 0
}

// Each overtone of a body, or of the modes of a sound in its place, as
// the picture needs it: where it starts, the rung it is pulled to and
// when it lands there.
export const overtones = ({ body, own, pull, settle }) =>
  (own ? ownRatios(own) : ratios(body)).map((ratio) => {
    const rung = harmonic(ratio)
    const off = rung - ratio
    return { ratio, rung, off, caught: caughtAt(off, pull, settle) }
  })

// Its path over `seconds`, as [time, where it is heard] at `steps`
// moments: where it is in notes, from its start towards its rung.
export const path = (one, { pull, settle }, seconds, steps = 96) =>
  Array.from({ length: steps + 1 }, (_, i) => {
    const t = seconds * i / steps
    return [t, one.rung + heardOff(one.off, pullAt(pull, settle, t))]
  })
