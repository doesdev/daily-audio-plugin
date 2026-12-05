// What Quench's page works out for itself, to draw: a note at A3
// struck and held, a swing at a time, as src/lib.rs's `foreseen` has
// it. How loud the tank is and how deep the grid is charged, every
// few milliseconds; and what that comes to once it has settled. Held
// to the sound by tests on each side with the same numbers
// (tests/sound.rs and ui/test.js): change one and change the other.

export const REFERENCE_HZ = 220
export const CONDUCTS = 0.5
export const DEEPEST = 8
export const LEAST_Q = 2
export const HISS_SWING = 2e-4
export const SECONDS = 3
export const EVERY_MS = 2
const STEP_MS = 0.125
const ROUND = 24

// How long the tank takes to follow a change, in seconds.
export const followsIn = (ringMs, hz = REFERENCE_HZ) => {
  const q = Math.max(LEAST_Q, Math.PI * hz * ringMs * 1e-3 / Math.log(1000))
  return q / (Math.PI * hz)
}

// The note's path: [swing, charge] every EVERY_MS for SECONDS. `curve`
// is the valve's, `tubeCurve` in the kit's page, taken as given so
// this can be tested without one.
export const foreseen = (shape, start, curve) => {
  const { regen, leakMs, chargeMs, ringMs, bias, grid, stage } = shape
  const dt = STEP_MS * 1e-3
  const tau = followsIn(ringMs)
  const [leak, charge] = [leakMs * 1e-3, chargeMs * 1e-3]
  const every = Math.round(EVERY_MS / STEP_MS)
  const steps = Math.round(SECONDS * 1e3 / STEP_MS)
  const floor = (b) => curve(b, grid, stage)
  const turns = Array.from({ length: ROUND },
    (_, k) => Math.sin(2 * Math.PI * (k + 0.5) / ROUND))
  const out = []
  let [a, b] = [start, 0]
  for (let n = 0; n <= steps; n++) {
    if (n % every === 0) out.push([a, -b])
    const rest = bias + b
    const atRest = floor(rest)
    let [fundamental, drawn] = [0, 0]
    for (const s of turns) {
      const g = regen * a * s
      fundamental += (floor(g + rest) - atRest) * s
      drawn += Math.max(0, g + rest - CONDUCTS)
    }
    fundamental *= 2 / ROUND
    drawn /= ROUND
    a = Math.max(HISS_SWING, a + (fundamental - a) / tau * dt)
    b = Math.max(-DEEPEST, b + (-drawn / charge - b / leak) * dt)
  }
  return out
}

// Over the last two seconds: how many times a second the note builds
// again past half its most, and the least swing over the most.
export const settles = (points) => {
  const tail = points.slice(-Math.round(2000 / EVERY_MS))
  const swings = tail.map(([a]) => a)
  const most = Math.max(...swings)
  const least = Math.min(...swings)
  const builds = swings.filter((a, i) =>
    i > 0 && swings[i - 1] <= most / 2 && a > most / 2).length
  const seconds = tail.length * EVERY_MS * 1e-3
  return [builds / seconds, least / Math.max(most, 1e-12)]
}
