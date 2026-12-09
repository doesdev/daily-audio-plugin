// What Lamina's page works out for itself, to draw: how far the core
// stretches for a flux, how wide a gap Loose opens, and the flux of a
// stretch of the sound. The first two are held to the sound by tests
// in tests/sound.rs with the same numbers as ui/test.js.

// As src/lib.rs has it: how far the core stretches with flux `flux`
// driven by `push` through a core of `iron`, given the core's curve
// (the kit's `ironCurve`): the square of its magnetisation, from
// nought empty to one full, whichever way.
export const strainWith = (curve) => (flux, push, iron) => {
  const p = Math.max(1, push)
  const m = curve(flux, p, iron) * p
  return Math.min(1, m * m)
}

// How far a loose plate may travel before it strikes, at Loose
// `loose`, 0 to 1: none when tight, then a fiftieth to a half.
export const gap = (loose) => {
  if (loose <= 0) return null
  const open = Math.min(1, loose)
  return 0.02 + 0.48 * open * open
}

// The flux on the core's own scale, from samples of the sound at
// `rate`, through a core whose size is `size` hertz: the sound added
// up, with what it started from taken off so the swing stands round
// nought.
export const fluxOf = (samples, rate, size) => {
  const scale = 2 * Math.PI * size / rate
  const summed = samples.reduce((out, x) =>
    [...out, (out.length ? out[out.length - 1] : 0) + x * scale], [])
  const mid = summed.length
    ? (Math.max(...summed) + Math.min(...summed)) / 2
    : 0
  return summed.map((u) => u - mid)
}

// What the stack is doing, in words, from Loose and the two meters.
export const said = (loose, stretch, struck) => {
  if (stretch < 0.01) return 'The iron is still'
  if (loose <= 0) return 'Clamped tight'
  if (struck > 0.3) return 'Rattling'
  return 'Loose, not thrown'
}
