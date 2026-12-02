// What Grit Iron's page works out for itself, to draw: where the
// domain walls stand as the flux moves, how many clicks a unit of
// their travel makes, and the staircase a stretch of flux walks along
// the core's loop. The first two are held to the sound by tests in
// tests/sound.rs with the same numbers as ui/test.js.

// As src/lib.rs has it: clicks a unit of the walls' travel, at
// Grain's two ends.
export const FINEST = 4000
export const COARSEST = 12

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// Where the walls stand once the flux is at `flux`, having stood at
// `wall`, pinned `pinning` either way.
export const pinned = (wall, flux, pinning) =>
  clamp(wall, flux - pinning, flux + pinning)

// Clicks a unit of travel at Grain `grain`, 0 (fine) to 1 (coarse).
export const clicksPerTravel = (grain) =>
  FINEST * Math.pow(COARSEST / FINEST, clamp(grain, 0, 1))

// The picture cannot draw four thousand steps across a unit, so it
// draws a fortieth as many, which keeps fine and coarse apart.
export const DRAWN = 1 / 40

// A number from 0 to 1, never 0, from a seed: the picture's steps
// fall at random, but the same each time it is drawn.
const next = (seed) => {
  const s = (Math.imul(seed, 1664525) + 1013904223) >>> 0
  return [s, (s + 1) / 4294967297]
}

// The walk a stretch of flux `fluxes` (on the core's own scale) takes
// along the loop, from walls at rest pulled to where the first is, as
// the sound's walls start: each point is where the flux is across and
// where the walls are, which is what the core's magnetisation
// follows; the walls stand while pinned, and as
// they are pulled they jump in steps, at random, `steps` a unit on
// average, so a run of them is a staircase. `jumps` marks the points
// where a step was taken.
export const walk = (fluxes, pinning, steps, seed = 7) => {
  const start = pinned(0, fluxes.length ? fluxes[0] : 0, pinning)
  const go = (i, state, out) => {
    if (i >= fluxes.length) return out
    const { wall, shown, owed, due, seed } = state
    const flux = fluxes[i]
    const moved = pinned(wall, flux, pinning)
    const pulled = owed + Math.abs(moved - wall) * steps
    const jumps = pulled >= due
    const [s, u] = next(seed)
    const point = { flux, wall: jumps ? moved : shown, jumps }
    return go(i + 1, {
      wall: moved,
      shown: point.wall,
      owed: jumps ? 0 : pulled,
      due: jumps ? -Math.log(u) : due,
      seed: jumps ? s : seed
    }, [...out, point])
  }
  return go(0, { wall: start, shown: start, owed: 0, due: 1, seed }, [])
}

// The flux on the core's own scale, from samples of the sound at
// `rate`, through a core whose size is `size` hertz pushed by `push`:
// the sound added up, with what it started from taken off so the
// swing stands round nought.
export const fluxOf = (samples, rate, size, push) => {
  const scale = 2 * Math.PI * size / rate * push
  const summed = samples.reduce((out, x) =>
    [...out, (out.length ? out[out.length - 1] : 0) + x * scale], [])
  const mid = summed.length
    ? (Math.max(...summed) + Math.min(...summed)) / 2
    : 0
  return summed.map((u) => u - mid)
}
