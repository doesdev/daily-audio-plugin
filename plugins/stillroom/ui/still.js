// What Stillroom's page works out to draw its picture: how still the
// pitch is, the decay that stillness gives, and the scales of the two
// meters. Each is the same as in the sound (src/lib.rs) and held to
// the same numbers by a test on each side (tests/sound.rs and
// ui/test.js): change one and change the other.

export const SHORTEST = 0.2
export const LONGEST = 60
export const LOWEST_HZ = 100
export const HIGHEST_HZ = 1200

// How slowly the note a held pitch is measured against drifts, and
// how sure a reading must be to count, as in the sound.
const DRIFT_SECS = 0.4
const SURE = 0.5

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// The decay at stillness `still` between `moving` and `held` seconds,
// evenly in a log.
export const decayAt = (moving, held, still) => {
  const [m, h] = [Math.max(moving, SHORTEST), Math.max(held, SHORTEST)]
  return m * Math.pow(h / m, clamp(still, 0, 1))
}

// The Note meter's scale: a pitch from LOWEST_HZ to HIGHEST_HZ, evenly
// in octaves; and back.
export const noteFraction = (hz) => clamp(
  Math.log2(hz / LOWEST_HZ) / Math.log2(HIGHEST_HZ / LOWEST_HZ), 0, 1)
export const hzOfNote = (fraction) =>
  LOWEST_HZ * Math.pow(HIGHEST_HZ / LOWEST_HZ, fraction)

// The Room meter's scale: a decay from SHORTEST to LONGEST, evenly in
// a log.
export const roomFraction = (seconds) => clamp(
  Math.log(seconds / SHORTEST) / Math.log(LONGEST / SHORTEST), 0, 1)

// How still the pitch is, step by step: `next(hz, dt)` with a reading
// in hertz (or null for no note) and the step in seconds gives the
// stillness after it, 0 to 1. Settle and Let go in milliseconds,
// Steady in cents, and what a rest does: 0 keeps the room, 1 counts
// as held, 2 as moving.
export const stillness = ({ settle, letGo, steady, rests }) => {
  const settleSecs = Math.max(settle * 0.001, 0.001)
  const tau = Math.max(letGo * 0.001 / 3, 1e-4)
  let middle = null
  let heldSecs = 0
  let still = 0
  const next = (hz, dt, sure = 1) => {
    if (hz > 0 && sure >= SURE) {
      const cents = 1200 * Math.log2(hz / 440)
      if (middle !== null && Math.abs(cents - middle) <= steady) {
        middle += (cents - middle) * (1 - Math.exp(-dt / DRIFT_SECS))
        heldSecs += dt
      } else {
        middle = cents
        heldSecs = 0
      }
    } else if (rests === 1) {
      heldSecs += dt
    } else if (rests === 2) {
      middle = null
      heldSecs = 0
    } else {
      return still
    }
    const want = Math.min(heldSecs / settleSecs, 1)
    still = want >= still
      ? want
      : still + (want - still) * (1 - Math.exp(-dt / tau))
    return still
  }
  return { next, middle: () => middle }
}

// A phrase to draw when no sound is playing, so the picture at rest
// still shows what these settings do: a run up a scale, a note every
// eighth of a second, a held note with vibrato coming in, and a rest.
// Each step is `{ t, hz, still, decay, middle }`, `hz` null in the
// rest.
export const PHRASE_SECS = 4
export const modelPhrase = (settings, step = 0.01) => {
  const { moving, held } = settings
  const model = stillness(settings)
  const run = [0, 2, 4, 5, 7, 9, 11, 12]
  const n = Math.round(PHRASE_SECS / step)
  return Array.from({ length: n }, (_, i) => {
    const t = i * step
    let hz = null
    if (t < 1) {
      hz = 220 * Math.pow(2, run[Math.min(7, Math.floor(t / 0.125))] / 12)
    } else if (t < 3.5) {
      const since = t - 1
      const depth = 30 * clamp((since - 0.4) / 0.4, 0, 1)
      const swing = depth * Math.sin(2 * Math.PI * 5.5 * since)
      hz = 440 * Math.pow(2, swing / 1200)
    }
    const still = model.next(hz, step)
    const decay = decayAt(moving, held, still)
    return { t, hz, still, decay, middle: model.middle() }
  })
}
