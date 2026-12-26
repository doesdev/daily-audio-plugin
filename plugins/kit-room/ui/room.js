// Where Kit Room's picture puts things, with nothing of the page in
// it, so it can be tested without one.

// The five times, lowest pitch first, and the pitch each is set at.
export const TIMES = [
  ['decay_63', 63], ['decay_250', 250], ['decay_1k', 1000],
  ['decay_4k', 4000], ['decay_16k', 16000]
]
// The pitches the picture runs between.
const HZ = [20, 20000]
// How much of the picture's height the longest predelay takes.
const LIFT = 0.22

// Where a pitch stands across the picture, 0 to 1.
export const acrossOf = (hz) =>
  Math.log(hz / HZ[0]) / Math.log(HZ[1] / HZ[0])

// The room's time at any place across, for the five as they are set:
// each time at its own pitch, the outer two held to the edges, and
// between two an eased run from one to the other, on the scale the
// picture is drawn in. The room's own run between two is close to
// this and not exactly it.
export const timeAt = (heights) => (share) => {
  const at = TIMES.map(([, hz]) => acrossOf(hz))
  const next = at.findIndex((x) => x > share)
  if (next === 0) return heights[0]
  if (next < 0) return heights[heights.length - 1]
  const along = (share - at[next - 1]) / (at[next] - at[next - 1])
  const eased = (1 - Math.cos(Math.PI * along)) / 2
  return heights[next - 1] + (heights[next] - heights[next - 1]) * eased
}

// Which of the five is nearest a place across.
export const nearest = (share) => TIMES
  .map(([, hz], i) => [Math.abs(acrossOf(hz) - share), i])
  .reduce((a, b) => (b[0] < a[0] ? b : a))[1]

// The part of the picture the room is drawn in. The sound is made at
// `ground` and the room begins at `bottom`: with no predelay the two
// are one, and the room is lifted off the ground by as much as its
// setting (`wait`) is along its line, as a time stands as high as its
// own is.
export const frameOf = (width, height, wait) => {
  const [top, ground] = [14, height - 26]
  const lift = liftOf({ top, ground })
  return {
    left: 40, right: width - 14, top, bottom: ground - wait * lift, ground
  }
}

// How far off the ground the longest predelay lifts the room.
export const liftOf = ({ top, ground }) => LIFT * (ground - top)

// The setting a press takes hold of: the nearest time in the room, and
// anywhere under its foot the predelay.
export const heldAt = ({ left, right, bottom }, x, y) => y > bottom
  ? 'predelay'
  : TIMES[nearest((x - left) / (right - left))][0]
