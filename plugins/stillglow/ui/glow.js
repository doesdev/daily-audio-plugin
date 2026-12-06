// What Stillglow's page works out to draw its picture: the push and
// the lean a stillness gives, what a quiet sound is made up by, the
// harmonics the valve gives a tone, the Note meter's scale and a
// phrase played through the kit's stillness. Each is the same as in
// the sound (src/lib.rs) and held to the same numbers by a test on
// each side (tests/sound.rs and ui/test.js): change one and change
// the other.

export const LOWEST_HZ = 100
export const HIGHEST_HZ = 1200
export const LEAN_MOST = 1
export const RUNGS = 8
export const CYCLE = 64

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))
const gainOf = (db) => Math.pow(10, db / 20)

// The push in dB at stillness `still`, between Moving and Held.
export const pushAt = (moving, held, still) =>
  moving + (held - moving) * clamp(still, 0, 1)

// How far the resting point leans at stillness `still`.
export const leanAt = (lean, still) =>
  LEAN_MOST * lean / 100 * clamp(still, 0, 1)

// How steeply the curve rises where it rests. `curve` is the kit's
// tubeCurve, handed in so this runs under node as well as the page.
export const slopeAt = (curve, rest, grid, stage) => {
  const h = 1e-3
  return (curve(rest + h, grid, stage) - curve(rest - h, grid, stage)) /
    (2 * h)
}

// What a quiet sound is made up by after the valve: the push, and
// what the lean takes off the slope, at least a tenth.
export const madeUp = (curve, pushDb, bias, swing, grid, stage) => {
  const lean = swing === 0
    ? 1
    : Math.max(0.1, slopeAt(curve, bias + swing, grid, stage) /
      Math.max(1e-3, slopeAt(curve, bias, grid, stage)))
  return gainOf(pushDb) * lean
}

// The harmonics a tone of `level` is given, the second to the ninth,
// each in dB against what it keeps of itself: the curve alone,
// pushed, leant and made up.
export const ladder = (curve, level, pushDb, bias, swing, grid, stage) => {
  const push = gainOf(pushDb)
  const rest = bias + swing
  const floor = curve(rest, grid, stage)
  const up = madeUp(curve, pushDb, bias, swing, grid, stage)
  const cycle = Array.from({ length: CYCLE }, (_, n) => {
    const x = level * push * Math.sin(2 * Math.PI * n / CYCLE)
    return (curve(x + rest, grid, stage) - floor) / up
  })
  const part = (k) => {
    const [re, im] = cycle.reduce(([re, im], y, n) => {
      const a = 2 * Math.PI * k * n / CYCLE
      return [re + y * Math.cos(a), im + y * Math.sin(a)]
    }, [0, 0])
    return Math.sqrt(re * re + im * im)
  }
  const own = Math.max(part(1), 1e-30)
  return Array.from({ length: RUNGS }, (_, i) =>
    20 * Math.log10(Math.max(part(i + 2) / own, 1e-9)))
}

// The Note meter's scale: a pitch from LOWEST_HZ to HIGHEST_HZ, evenly
// in octaves.
export const noteFraction = (hz) => clamp(
  Math.log2(hz / LOWEST_HZ) / Math.log2(HIGHEST_HZ / LOWEST_HZ), 0, 1)

// A phrase to draw when no sound is playing, so the picture at rest
// still shows what these settings do: a run up a scale, a note every
// eighth of a second, a held note with vibrato coming in, and a rest.
// Each step is `{ t, hz, still }`, `hz` null in the rest. `stillness`
// is the kit's (kit.js), handed in so this runs under node as well.
export const PHRASE_SECS = 4
export const modelPhrase = (settings, stillness, step = 0.01) => {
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
    return { t, hz, still: model.next(hz, step) }
  })
}
