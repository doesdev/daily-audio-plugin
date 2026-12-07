// What Small Hours' page works out to draw its picture, over the
// kit's sums for a band made by a coil (`coilBandDb`, `coilHardAt`):
// two shelves on one core, each taken off a second winding, so that
// what each adds is only what the core passes.

// The pitches the picture runs between.
export const FROM = 20
export const TO = 20000
// The kit's numbers for a coil's shelves, and how much each rings at
// its corner (the plugin's `RING`).
const [LOW_SHELF, HIGH_SHELF] = [1, 2]
export const RING = 0.7

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// The two lifts as the kit's coil bands.
export const liftsOf = ({ bass, under, top, over }) => [
  { shape: LOW_SHELF, hz: under, gain: bass, q: RING },
  { shape: HIGH_SHELF, hz: over, gain: top, q: RING }
]

// What a lift of `db` is when the winding is given `keep` of what it
// adds: a lift is the sound and something added, and only the added
// part comes by way of the core.
export const keptDb = (db, keep) =>
  20 * Math.log10(1 + (Math.pow(10, db / 20) - 1) * clamp(keep, 0, 1))

// How hard the core is, given the kit's sum for a core, from its
// meter. The meter holds the fullest the core has lately been, and
// over a turn of the sound it is about half that.
export const hardWith = (hardAt) => (full) => hardAt(0.5 * clamp(full, 0, 1))

// How much of what a lift adds a core that hard passes: all of it at
// rest, and one part in that many as it fills.
export const keepOf = (hard) => 1 / Math.max(1, hard)

// The contour at a pitch, given the kit's sum for one band: both
// lifts, each moved as far as the core has moved it and kept as far
// as the core passes it.
export const contourWith = (bandDb) => (set, hz, hard = 1) => liftsOf(set)
  .reduce((all, band) => all + keptDb(bandDb(band, hz, hard), keepOf(hard)), 0)

// Where a pitch stands across the picture, 0 to 1, and back.
export const acrossOf = (hz) =>
  clamp(Math.log(hz / FROM) / Math.log(TO / FROM), 0, 1)
export const hzAt = (across) =>
  FROM * Math.pow(TO / FROM, clamp(across, 0, 1))

// How many dB the picture shows over nothing: the least of three
// scales that holds the taller lift.
export const spanOf = ({ bass, top }) =>
  [6, 9].find((span) => Math.max(bass, top) <= span * 0.92) ?? 13

const one = (db) => db.toFixed(1)

// What the picture says under itself: how full the core is, and what
// the bass lift is now against what it was set to.
export const said = (full, now, set) => (full < 0.03
  ? 'The core: nearly empty. The contour is all there'
  : `The core: ${Math.round(full * 100)}% full. ` +
    `The bass lift is at ${one(now)} of ${one(set)} dB`)

// The same in fewer words, for a picture too narrow for the rest.
export const saidShort = (full, now, set) => (full < 0.03
  ? 'The contour is all there'
  : `Bass lift ${one(now)} of ${one(set)} dB`)
