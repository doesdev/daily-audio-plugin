// Where Kit Room's picture puts things, with nothing of the page in
// it, so it can be tested without one.

// The five points, lowest first: the settings of each one's time, its
// pitch and how far it reaches.
export const POINTS = [
  ['decay_63', 'hz_1', 'wide_1'], ['decay_250', 'hz_2', 'wide_2'],
  ['decay_1k', 'hz_3', 'wide_3'], ['decay_4k', 'hz_4', 'wide_4'],
  ['decay_16k', 'hz_5', 'wide_5']
]
export const TIMES = POINTS.map(([time]) => time)
// The pitches the picture runs between.
const HZ = [20, 20000]
// How near two points may stand, as the room keeps them: a third of an
// octave.
export const APART = 2 ** (1 / 3)
// A width at the lowest it goes is as its neighbours make it.
export const AUTO = 0.2
const NARROWEST = 0.25
// The furthest one reaches, in ways to the nearest other.
const WAYS = 1.6
// How much of the picture's height the longest predelay takes.
const LIFT = 0.22

const clamp = (x, lo, hi) => Math.max(lo, Math.min(hi, x))

// Where a pitch stands across the picture, 0 to 1, and back.
export const acrossOf = (hz) =>
  Math.log(hz / HZ[0]) / Math.log(HZ[1] / HZ[0])
export const pitchAt = (share) => HZ[0] * (HZ[1] / HZ[0]) ** share

// The points as the room places them, however they are asked for: in
// order, a third of an octave apart or more, each given room for those
// over it.
export const placed = (points) => points.reduce((done, point, k) => {
  const floor = k ? done[k - 1].hz * APART : HZ[0]
  const over = points.length - 1 - k
  const ceiling = Math.max(floor, 19200 / APART ** over)
  return [...done, { ...point, hz: clamp(point.hz, floor, ceiling) }]
}, [])

// How far one point may be moved with the others where they are.
export const roomFor = (points, k) => [
  k ? points[k - 1].hz * APART : HZ[0],
  k < points.length - 1 ? points[k + 1].hz / APART : HZ[1]
]

// How much of each point's own a pitch has: of those on the line, a
// straight one over pitch from each to the next and level past the two
// ends; of a narrow one, its bell.
const sharesAt = (at, line, spans) => (hz) => {
  const next = line.findIndex((k) => at[k].hz > hz)
  const [a, b] = next < 0
    ? [line[line.length - 1]]
    : next ? [line[next - 1], line[next]] : [line[0]]
  const along = b === undefined
    ? 0
    : Math.log(hz / at[a].hz) / Math.log(at[b].hz / at[a].hz)
  return at.map(({ hz: middle }, k) => {
    if (k === a) return 1 - along
    if (k === b) return along
    if (!spans[k]) return 0
    const off = (hz / middle - middle / hz) * Math.sqrt(spans[k]) /
      (spans[k] - 1)
    return 1 / (1 + off * off)
  })
}

// What each unknown is where every row of `rows` times them comes to
// its `want`, by elimination.
const solved = (rows, want) => rows.reduce((left, _, col) => {
  const lead = left[col].map((x) => x / left[col][col])
  return left.map((row, i) => i === col
    ? lead
    : row.map((x, k) => x - row[col] * lead[k]))
}, rows.map((row, i) => [...row, want[i]])).map((row) => row.at(-1))

// The seconds the room takes to fall 60 dB at a pitch. What is drawn
// through the points is how fast the room falls, which is one over the
// time. A point with a width of its own stands off the line the others
// make (the middle one makes it if all have one), as a bell that goes
// little further than the nearest point. How high the line and each bell
// stand is solved for, since a bell reaches the points beside it and
// every one is to be met. `tests/figures.txt` is what the room really
// does, and both are held to it.
export const secondsAt = (points) => {
  const at = placed(points)
  const all = at.every(({ wide }) => wide > AUTO)
  const middle = Math.floor(at.length / 2)
  const spans = at.map(({ hz, wide }, k) => {
    if (wide <= AUTO || (all && k === middle)) return 0
    const near = [at[k - 1], at[k + 1]].filter(Boolean)
      .map((other) => Math.abs(Math.log2(hz / other.hz)) * WAYS)
    return 2 ** Math.min(Math.max(NARROWEST, wide), ...near)
  })
  const line = at.map((_, k) => k).filter((k) => !spans[k])
  const shares = sharesAt(at, line, spans)
  const falls = at.map(({ secs }) => 1 / secs)
  const heights = solved(at.map(({ hz }) => shares(hz)), falls)
  // The room never falls slower than half as fast as its slowest.
  const least = Math.min(...falls) / 2
  return (hz) => 1 / Math.max(least, shares(hz)
    .reduce((fall, share, k) => fall + share * heights[k], 0))
}

// Which of the points is nearest a place across.
export const nearest = (points, share) => points
  .map(({ hz }, i) => [Math.abs(acrossOf(hz) - share), i])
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

// What a press takes hold of: the nearest point in the room, by its
// place in the list, and anywhere under its foot the predelay.
export const heldAt = ({ left, right, bottom }, points, x, y) => y > bottom
  ? 'predelay'
  : nearest(points, (x - left) / (right - left))

// A pitch as it is said under its dot.
export const pitchSaid = (hz) => hz < 1000
  ? `${Math.round(hz)} Hz`
  : `${Number((hz / 1000).toFixed(hz < 10000 ? 1 : 0))} kHz`
