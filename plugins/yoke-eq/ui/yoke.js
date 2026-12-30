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

// The note nearest a pitch, as a pitch.
export const noteAt = (hz) =>
  440 * Math.pow(2, Math.round(12 * Math.log2(hz / 440)) / 12)

// Where one of the bands catches a held note and where it lets go,
// given the kit's sums for one band (`coilHold`, `coilBandDb`): the
// band that lifts it most of those that catch it under full scale, or
// null. The bands are in a row, so a note comes to each lifted by the
// ones before it, and to the first pushed in by `pushed` dB. `from`
// and `to` are all three bands together, just before each. What a
// shared core adds is a dB or so and is left out
// (plugins/yoke-eq/tests/sound.rs).
export const holdWith = (holdOf, bandDb) => (bands, coil, pushed, hz) =>
  bands.reduce((best, band, n) => {
    if (band.gain <= 0) return best
    const hold = holdOf(band, coil, hz)
    if (!hold) return best
    const lifts = bands.map((one) => bandDb(one, hz))
    const before = lifts.slice(0, n).reduce((all, db) => all + db, pushed)
    const rest = lifts.reduce((all, db, m) => (m === n ? all : all + db), 0)
    const [catches, letsGo] = [hold.catches - before, hold.letsGo - before]
    if (catches > 0 || hold.after <= (best?.lift ?? 0)) return best
    return {
      band: n,
      lift: hold.after,
      catches,
      letsGo,
      from: rest + hold.before,
      to: rest + hold.after
    }
  }, null)

// The stretches of the picture where a note is held, each a list of
// `{ across, from, to }`: `at` says what is held at a pitch, and
// `steps` how finely it is looked at.
export const stretches = (at, steps = 160) =>
  Array.from({ length: steps + 1 }, (_, i) => i / steps)
    .map((across) => ({ across, ...at(hzAt(across)) }))
    .reduce((all, one) => {
      const last = all[all.length - 1]
      if (one.to === undefined) return last?.length ? [...all, []] : all
      return last ? [...all.slice(0, -1), [...last, one]] : [[one]]
    }, [])
    .filter((stretch) => stretch.length > 1)
