// What Stillroom's page works out to draw its picture: the decay a
// stillness gives, a phrase played through the kit's stillness, and
// the scales of the two meters. Each is the same as in the sound
// (src/lib.rs) and held to the same numbers by a test on each side
// (tests/sound.rs and ui/test.js): change one and change the other.

export const SHORTEST = 0.2
export const LONGEST = 60
export const LOWEST_HZ = 100
export const HIGHEST_HZ = 1200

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

// A phrase to draw when no sound is playing, so the picture at rest
// still shows what these settings do: a run up a scale, a note every
// eighth of a second, a held note with vibrato coming in, and a rest.
// Each step is `{ t, hz, still, decay, middle }`, `hz` null in the
// rest. `stillness` is the kit's (kit.js), handed in so this runs
// under node as well as in the page.
export const PHRASE_SECS = 4
export const modelPhrase = (settings, stillness, step = 0.01) => {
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
