// What Henry's page works out to draw its picture, over the kit's
// sums for a band made by a coil (`coilBandDb`, `coilHardAt`): two
// peaks an octave apart on one core, and where a core as full as it
// is has moved them to.

// The pitches the picture runs between.
export const FROM = 80
export const TO = 5120
// The kit's number for a coil's band that lifts round a pitch.
const BELL = 0
// How far back the picture looks for where the peaks have been, in
// readings of the meter (30 a second), oldest first.
export const AGO = [24, 16, 8]

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// The two peaks as the kit's coil bands: the one that is set and the
// one an octave over it. With the upper at nothing there is one.
export const peaksOf = ({ rest, peak, upper, q }) => [
  { shape: BELL, hz: rest, gain: peak, q },
  ...(upper > 0 ? [{ shape: BELL, hz: 2 * rest, gain: upper, q }] : [])
]

// What the peaks do together at a pitch, given the kit's sum for one
// band: they are on one core, so `hard` is the same for both.
export const peaksWith = (bandDb) => (set, hz, hard = 1) =>
  peaksOf(set).reduce((all, band) => all + bandDb(band, hz, hard), 0)

// Where a peak resting at `rest` is when its core is `hard` to
// magnetise: a coil rings at the root of that, times its pitch.
export const placeOf = (rest, hard) => rest * Math.sqrt(hard)

// How hard the core is, given the kit's sum for a core, from the
// meter. The meter holds the fullest the core has lately been, and
// over a turn of the sound it is about half that.
export const hardWith = (hardAt) => (full) => hardAt(0.5 * clamp(full, 0, 1))

// How full the core was at each of the moments the picture looks
// back to, oldest first, from the meter's last readings (oldest
// first): only those it has, and only those unlike now.
export const before = (trail, now, ago = AGO, least = 0.03) => ago
  .map((back) => trail[trail.length - 1 - back])
  .filter((full) => full !== undefined && Math.abs(full - now) > least)

// Where a pitch stands across the picture, 0 to 1, and back.
export const acrossOf = (hz) =>
  clamp(Math.log(hz / FROM) / Math.log(TO / FROM), 0, 1)
export const hzAt = (across) =>
  FROM * Math.pow(TO / FROM, clamp(across, 0, 1))

// What the picture says under itself.
export const said = (full, places) => {
  const hz = places.map((at) => Math.round(at / 10) * 10)
  const [they, are, rest] = places.length > 1
    ? ['peaks', 'are', 'they rest']
    : ['peak', 'is', 'it rests']
  return full < 0.03
    ? `The core: nearly empty. The ${they} ${are} where ${rest}`
    : `The core: ${Math.round(full * 100)}% full. ` +
      `The ${they} ${are} at ${hz.join(' and ')} Hz`
}

// The same in fewer words, for a picture too narrow for the rest.
export const saidShort = (full, places) => (full < 0.03
  ? 'The core: nearly empty'
  : `${Math.round(full * 100)}% full: ` +
    `${places.map((at) => Math.round(at / 10) * 10).join(' and ')} Hz`)
