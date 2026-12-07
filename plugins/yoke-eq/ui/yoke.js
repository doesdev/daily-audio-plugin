// What Yoke's page works out to draw its picture, over the kit's
// sums for a band made by a coil (`coilBandDb`, `coilHardAt`): three
// such bands together, and how hard each one's core is when they
// share it.

// The pitches the picture runs between.
export const FROM = 20
export const TO = 20000
// The shapes a band can be, as the plugin lists them: the kit's own
// numbers for a coil's band.
export const [BELL, LOW_SHELF, HIGH_SHELF] = [0, 1, 2]

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// What the three bands do together at a pitch, given the kit's sum
// for one band (`coilBandDb`): `hard` is each band's.
export const stackWith = (bandDb) => (bands, hz, hard = [1, 1, 1]) =>
  bands.reduce((all, band, n) => all + bandDb(band, hz, hard[n]), 0)

// How hard each band's core is, given the kit's sum for a core
// (`coilHardAt`), from how full each band's own part is (its meter)
// and how much of one core they share: a band's core is as full as
// its own part, and as the fullest of the others by as much as is
// shared. The meters hold the fullest the core has lately been, and
// over a turn of the sound it is about half that.
export const hardWith = (hardAt) => (full, share) => full.map((own, n) => {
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
