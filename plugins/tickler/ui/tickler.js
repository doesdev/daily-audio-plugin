// What Tickler's page works out to draw its picture: how sharply the
// tank is tuned, which is the sound's own sum (`kit_dsp::tank_q`, held
// to it by a test on each side), how much a tank so tuned passes at
// each pitch, and how often the pulses lately have built.

// The pitches the picture runs between.
export const FROM = 30
export const TO = 4000
// The least a tank is tuned to ring for, as the kit has it.
export const LEAST_Q = 2

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// How sharply the tank at `hz` is tuned for a ring of `ringMs`.
export const tankQ = (ringMs, hz) =>
  Math.max(LEAST_Q, Math.PI * hz * ringMs * 1e-3 / Math.log(1000))

// How much a tank tuned to `tuned` with sharpness `q` passes at `hz`,
// 1 at its pitch: the plain band-pass.
export const passes = (tuned, q, hz) => {
  const off = hz / tuned - tuned / hz
  return 1 / Math.sqrt(1 + q * q * off * off)
}

// Where `hz` is across the picture, 0 to 1, and back.
export const acrossOf = (hz) =>
  clamp(Math.log(hz / FROM) / Math.log(TO / FROM), 0, 1)
export const hzAt = (across) => FROM * (TO / FROM) ** across

// How many times a second a trail of the tank's swing, read 30 times
// a second, came up out of a tenth of the one before: each pulse is
// held to its own height, so a quiet one counts as a loud one does. A
// swing already up when the trail starts is not a build.
export const buildsOf = (trail, perSecond = 30) => {
  if (trail.length < 2) return 0
  const { builds } = trail.reduce(({ builds, top }, v) => {
    if (top > 0) {
      return { builds, top: v < 0.1 * top ? 0 : Math.max(top, v) }
    }
    return v > 0.02 ? { builds: builds + 1, top: v } : { builds, top }
  }, { builds: 0, top: Math.max(trail[0], 0.02) })
  return builds / (trail.length / perSecond)
}

// What the picture says of the pulses, in words. By a clock one comes
// each round, if there is anything at its pitch to build from.
export const said = (builds, timed = false) => {
  if (builds <= 0) {
    return timed
      ? 'not pulsing: too little at its pitch'
      : 'not pulsing: the track holds it, or it rests'
  }
  const each = builds >= 10 ? Math.round(builds) : builds.toFixed(1)
  return `building ${each} times a second${timed ? ', in time' : ''}`
}
export const saidShort = (builds) => builds <= 0
  ? 'not pulsing'
  : `${builds >= 10 ? Math.round(builds) : builds.toFixed(1)} a second`
