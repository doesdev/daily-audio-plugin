// A recorded room let go of on Kit Room: what the side read of it
// (src/side.rs) made into settings, and said in words. Nothing here is
// of the page, so it can be tested without one.

import { AUTO, BELL, POINTS } from './room.js'

// As much of a recording as is listened to, in seconds.
export const LONGEST = 30
// How many bands there are after the room.
export const BANDS = 8

// As many points as were found, and the rest out of use.
const pointsOf = (points) => Object.fromEntries(
  POINTS.flatMap(([time, pitch, wide, on, stands], i) => i < points.length
    ? [[pitch, points[i][0]], [time, points[i][1]], [wide, AUTO],
        [stands, BELL], [on, 1]]
    : [[on, 0]]))

// How wide it was, how wide in its lows and what those are under. A room
// kept from before that was read is as wide as may be.
const WHOLE = [100, 100, 300]
const breadthOf = ({ breadth = WHOLE }) => Object.fromEntries(
  ['breadth', 'breadth_lows', 'breadth_under'].map((key, i) =>
    [key, breadth[i]]))

// Every setting that makes the room ring as that one did with nothing of
// the recording in it, by its key and in its own terms. `bands` give what comes out of ours the tone of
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
  return Object.fromEntries([
    ...cleared,
    ...placed,
    ...Object.entries(pointsOf(now.points)),
    ...Object.entries(breadthOf(now)),
    ['echoes', 0],
    ['size', now.size],
    ['distance', now.distance],
    ['predelay', now.predelay],
    ['swell', 0],
    // One kept from before plates were known for what they are has none.
    ['style', now.style || 0],
    ['shape', now.shape],
    ...(now.shape ? [['walls', now.walls]] : [])
  ])
}

// And those that begin it with the recording's own first echoes, kept in
// place `at` of the few there are, and have our room follow them. The
// tone comes with the echoes, so the equaliser is the person's own.
export const echoedFor = ({ echoed, breadth }, at) => ({
  ...pointsOf(echoed.points),
  ...breadthOf({ breadth }),
  echoes: at + 1,
  size: echoed.size,
  distance: 100,
  predelay: 0,
  swell: 0,
  style: 0,
  shape: 0,
  walls: 0
})

// Which of the recordings kept is this room's, by its place: the one it
// begins with, and with none of them the last to have been matched.
export const placeOf = ({ rooms, at }, echoes) => {
  const place = echoes > 0 ? echoes - 1 : at
  return rooms[place] ? place : null
}

// How near it came, for the glass: on average, over every pitch read.
const LATE_MS = 5
export const nearSaid = ({ name, out, late, echoed }, own = false) => {
  if (own) {
    return `${name}: its own first ${echoed.heard.length} ms, then times ` +
      `${Math.max(1, Math.round(100 * echoed.out))}% off on average`
  }
  const near = `${name}: times ${Math.max(1, Math.round(100 * out))}% off ` +
    'on average'
  return late < LATE_MS ? near : `${near}, begins ${late} ms later`
}
