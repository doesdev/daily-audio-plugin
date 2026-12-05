// What Yoke's page works out to draw its picture: what a band made
// by a coil does at a pitch, as set and as its core has it. The sums
// are the sound's own (kit_dsp::Inductor): the state variable filter
// with its first sum kept as flux, whose current is the flux times
// how hard the core is to magnetise. With the core at rest that is
// the plain band.

// How much of its inductance a coil keeps when its core is full.
export const FLOOR = 0.15
// The pitches the picture runs between.
export const FROM = 20
export const TO = 20000
// The shapes a band can be, as the plugin lists them.
export const [BELL, LOW_SHELF, HIGH_SHELF] = [0, 1, 2]

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// How hard a core is to magnetise when it is `full`, 0 to 1: once
// at rest, and one over the floor when full.
export const hardAt = (full) => 1 + (1 / FLOOR - 1) * clamp(full, 0, 1)

// What a band does at a pitch, in dB, with its core `hard` to
// magnetise. A band is `{ shape, hz, gain, q }`.
export const bandDb = (band, hz, hard = 1) => {
  const amp = Math.pow(10, band.gain / 40)
  const q = clamp(band.q, 0.1, 40)
  // The filter's own three (after Simper): a shelf moves its corner
  // by the root of its gain so its middle stays where it was asked.
  const [corner, k, through, lift, low] = band.shape === LOW_SHELF
    ? [band.hz / Math.sqrt(amp), 1 / q, 1, (amp - 1) / q, amp * amp - 1]
    : band.shape === HIGH_SHELF
      ? [band.hz * Math.sqrt(amp), 1 / q, amp * amp, (1 - amp) * amp / q,
          1 - amp * amp]
      : [band.hz, 1 / (q * amp), 1, (amp * amp - 1) / (q * amp), 0]
  const w = hz / corner
  // Over s squared, plus k hard s, plus hard: its size squared.
  const under = (hard - w * w) ** 2 + (k * hard * w) ** 2
  // The sound itself, the current (hard s over that) and what is on
  // the capacitor (hard over that), as a real part and an imaginary.
  const re = through + (lift * hard * w * (k * hard * w) +
    low * hard * (hard - w * w)) / under
  const im = (lift * hard * w * (hard - w * w) -
    low * hard * (k * hard * w)) / under
  return 10 * Math.log10(Math.max(1e-12, re * re + im * im))
}

// What the three bands do together at a pitch: `hard` is each one's.
export const stackDb = (bands, hz, hard = [1, 1, 1]) =>
  bands.reduce((all, band, n) => all + bandDb(band, hz, hard[n]), 0)

// How hard each band's core is, from how full each band's own part
// is (its meter) and how much of one core they share: a band's core
// is as full as its own part, and as the fullest of the others by as
// much as is shared. The meters hold the fullest the core has lately
// been, and over a turn of the sound it is about half that.
export const hardOf = (full, share) => full.map((own, n) => {
  const others = Math.max(0, ...full.filter((_, m) => m !== n))
  return hardAt(0.5 * Math.max(own, others * clamp(share, 0, 1)))
})

// Where a pitch stands across the picture, 0 to 1, and back.
export const acrossOf = (hz) => Math.log(hz / FROM) / Math.log(TO / FROM)
export const hzAt = (across) =>
  FROM * Math.pow(TO / FROM, clamp(across, 0, 1))

// The band whose dot is nearest a place, within `reach` pixels, or
// -1: `spots` are the dots, each across and down in pixels.
export const nearest = (spots, [x, y], reach = 18) => spots
  .map(([sx, sy], n) => [Math.hypot(sx - x, sy - y), n])
  .filter(([far]) => far <= reach)
  .reduce((best, one) => (one[0] < best[0] ? one : best), [Infinity, -1])[1]
