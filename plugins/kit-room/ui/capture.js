// A recorded room let go of on Kit Room: what the side read of it
// (src/side.rs) made into settings, and said in words. Nothing here is
// of the page, so it can be tested without one.

import { AUTO, POINTS } from './room.js'

// As much of a recording as is listened to, in seconds.
export const LONGEST = 30
// How many bands there are after the room.
export const BANDS = 8

// Every setting that makes the room ring as that one did, by its key and
// in its own terms. `bands` give what comes out of ours the tone of
// theirs, and `rows` is every setting there is: the equaliser after the
// room is put back to how it starts first, so that a second room is not
// set on top of the one before it. What is not here stays as it is.
export const settingsFor = (now, bands, rows) => {
  const cleared = rows.filter(({ key }) => key.startsWith('post'))
    .map((row) => [row.key, row.kind === 'list'
      ? Math.round(row.default * (row.choices.length - 1))
      : row.lo + row.default ** row.skew * (row.hi - row.lo)])
  const placed = bands.flatMap((band, n) =>
    Object.entries({ on: 1, ...band })
      .map(([field, plain]) => [`post${n + 1}_${field}`, plain]))
  const points = POINTS.flatMap(([time, pitch, wide], i) => [
    [pitch, now.points[i][0]], [time, now.points[i][1]], [wide, AUTO]
  ])
  return Object.fromEntries([
    ...cleared,
    ...placed,
    ...points,
    ['size', now.size],
    ['distance', now.distance],
    ['predelay', now.predelay],
    ['style', 0],
    ['shape', now.shape],
    ...(now.shape ? [['walls', now.walls]] : [])
  ])
}

// How near it came, for the glass: on average, over every pitch read.
const LATE_MS = 5
export const nearSaid = ({ name, out, late }) => {
  const near = `${name}: times ${Math.max(1, Math.round(100 * out))}% off ` +
    'on average'
  return late < LATE_MS ? near : `${near}, begins ${late} ms later`
}
