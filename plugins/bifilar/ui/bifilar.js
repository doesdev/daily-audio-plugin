// What Bifilar's page works out to draw its picture, over the kit's
// sums for a band made by a coil (`coilBandDb`, `coilHardAt`): a band
// on the middle and a band on the sides, on one core, either of which
// may be off, and what the core says of itself.

// The pitches the picture runs between.
export const FROM = 20
export const TO = 20000
// The shapes a band can be, as the plugin lists them: the kit's own
// numbers for a coil's band.
export const [BELL, LOW_SHELF, HIGH_SHELF] = [0, 1, 2]

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// What one band does at a pitch, given the kit's sum for a band. A
// band that is off is not there.
export const bandWith = (bandDb) => (band, hz, hard = 1) =>
  (band.on ? bandDb(band, hz, hard) : 0)

// How hard the core is, given the kit's sum for a core, from its
// meter. The meter holds the fullest the core has lately been, and
// over a turn of the sound it is about half that.
export const hardWith = (hardAt) => (full) => hardAt(0.5 * clamp(full, 0, 1))

// Where a band's dot stands, in dB: at its gain, or for a shelf half
// way up it, which is where a shelf is at its own pitch. Off, it is
// on the line of nothing.
export const dotDb = (band) => {
  if (!band.on) return 0
  return band.shape === BELL ? band.gain : band.gain / 2
}

// How hard each half's band finds the core: its own filling and the
// other's share of the core on top, as the sound has it. With none
// shared, each is on a core of its own.
export const hardsWith = (hardAt) => ([mid, side], share) => {
  const hard = hardWith(hardAt)
  const s = clamp(share, 0, 1)
  return [hard(mid + side * s), hard(side + mid * s)]
}

// The core's bar in its two parts, each 0 to 1 of the whole bar: what
// the middle put in, then what the sides did. Together they are no
// more than the bar.
export const parts = (mid, side) => {
  const [m, s] = [clamp(mid, 0, 1), clamp(side, 0, 1)]
  const over = Math.max(1, m + s)
  return [m / over, s / over]
}

// What the picture says under itself.
export const said = (mid, side, any) => {
  if (!any) return 'Both bands are off'
  const full = Math.min(1, mid + side)
  if (full < 0.03) {
    return 'The core: nearly empty. Both bands are as they are set'
  }
  const whose = mid >= side ? 'the middle' : 'the sides'
  return `The core: ${Math.round(full * 100)}% full, most of it ${whose}`
}

// The same in fewer words, for a picture too narrow for the rest.
export const saidShort = (mid, side, any) => {
  if (!any) return 'Both bands are off'
  const full = Math.min(1, mid + side)
  if (full < 0.03) return 'The core: nearly empty'
  return `${Math.round(full * 100)}% full, mostly ` +
    `${mid >= side ? 'the middle' : 'the sides'}`
}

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

// How many dB the picture shows either side of nothing: the least
// of three scales that holds the tallest band that is on, so small
// moves are not drawn flat and a scale is not changed by every drag.
export const spanOf = (bands) => {
  const most = Math.max(0, ...bands
    .filter((band) => band.on)
    .map((band) => Math.abs(band.gain)))
  return [9, 14].find((span) => most <= span * 0.8) ?? 20
}
