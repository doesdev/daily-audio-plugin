// What Ballast's page works out to draw its picture, over the kit's
// sums for a band made by a coil (`coilBandDb`, `coilHardAt`): three
// such bands on one core, any of which may be off, and what the core
// says of itself.

// The pitches the picture runs between.
export const FROM = 20
export const TO = 20000
// The shapes a band can be, as the plugin lists them: the kit's own
// numbers for a coil's band.
export const [BELL, LOW_SHELF, HIGH_SHELF] = [0, 1, 2]
// How many of the key's last readings are drawn along the top.
export const LATELY = 56

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// What the bands that are on do together at a pitch, given the
// kit's sum for one band. They are on one core, so `hard` is the
// same for all of them. A band that is off is not there.
export const stackWith = (bandDb) => (bands, hz, hard = 1) => bands
  .filter((band) => band.on)
  .reduce((all, band) => all + bandDb(band, hz, hard), 0)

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

// The core's bar in its two parts, each 0 to 1 of the whole bar:
// what the key put in, and what the sound itself did on top.
export const parts = (full, byKey) => {
  const whole = clamp(full, 0, 1)
  const key = clamp(byKey, 0, whole)
  return [key, whole - key]
}

// What the picture says under itself.
export const said = (full, byKey, any) => {
  if (!any) return 'Every band is off'
  if (full < 0.03) {
    return 'The core: nearly empty. The bands are as they are set'
  }
  const [key, own] = parts(full, byKey)
  const whose = key >= own ? 'the key' : 'the sound itself'
  return `The core: ${Math.round(full * 100)}% full, most of it ${whose}`
}

// The same in fewer words, for a picture too narrow for the rest.
export const saidShort = (full, byKey, any) => {
  if (!any) return 'Every band is off'
  if (full < 0.03) return 'The core: nearly empty'
  const [key, own] = parts(full, byKey)
  return `${Math.round(full * 100)}% full, mostly ` +
    `${key >= own ? 'the key' : 'the sound'}`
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
