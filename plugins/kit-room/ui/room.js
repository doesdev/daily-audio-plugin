// Where Kit Room's picture puts things, with nothing of the page in
// it, so it can be tested without one.

// The points there can be: the settings of each one's time, its pitch,
// how far it reaches, whether it is in use and its shape. The first five
// are the ones a room has to begin with, lowest first.
export const FIVE = ['decay_63', 'decay_250', 'decay_1k', 'decay_4k',
  'decay_16k']
export const POINTS = [...FIVE, ...[6, 7, 8, 9, 10].map((n) => `decay_${n}`)]
  .map((time, i) => [time, `hz_${i + 1}`, `wide_${i + 1}`, `on_${i + 1}`,
    `stands_${i + 1}`])
export const TIMES = POINTS.map(([time]) => time)
// The pitches the picture runs between.
const HZ = [20, 20000]
// The highest a point is put, and how long one can ring.
const HIGHEST = 19200
const SECONDS = [0.1, 30]
// What a room with no points at all rings for, at every pitch.
const NONE = 2
// How near two points may stand, as the room keeps them: a third of an
// octave, or a quarter tone where they are let close.
export const APART = 2 ** (1 / 3)
export const CLOSE = 2 ** (1 / 24)
// A width at the lowest it goes is as its neighbours make it.
export const AUTO = 0.2
const NARROWEST = 0.25
// How a point stands off the line, as the setting has them, and how wide
// each is where its width is as it comes: a bell then is on the line.
export const [BELL, NOTCH, SHELF] = [0, 1, 2]
const OWN_WIDTH = { [NOTCH]: 0.5, [SHELF]: 2 }
export const widthOf = ({ wide, stands }) =>
  wide > AUTO ? wide : OWN_WIDTH[stands] ?? AUTO
// The furthest one reaches, in ways to the nearest other.
const WAYS = 1.6
// How much of the picture's height the longest predelay takes.
const LIFT = 0.22

const clamp = (x, lo, hi) => Math.max(lo, Math.min(hi, x))

// Where a pitch stands across the picture, 0 to 1, and back.
export const acrossOf = (hz) =>
  Math.log(hz / HZ[0]) / Math.log(HZ[1] / HZ[0])
export const pitchAt = (share) => HZ[0] * (HZ[1] / HZ[0]) ** share

// Of all the points those in use, each with its `place` among them all,
// as the room takes them: the five a room begins with keep the order they
// have, and any others go by pitch.
export const inUse = (all) => {
  const used = all.map((point, place) => ({ ...point, place }))
    .filter(({ on }) => on)
  const five = used.length === FIVE.length &&
    used.every(({ place }, i) => place === i)
  return five ? used : used.sort((a, b) => a.hz - b.hz)
}

// The points as the room places them, however they are asked for: in
// order, `apart` or more from each other, each given room for those over
// it.
export const placed = (points, apart) => points.reduce((done, point, k) => {
  const floor = k ? done[k - 1].hz * apart : HZ[0]
  const over = points.length - 1 - k
  const ceiling = Math.max(floor, HIGHEST / apart ** over)
  return [...done, { ...point, hz: clamp(point.hz, floor, ceiling) }]
}, [])

// How far one point may be moved with the others where they are.
export const roomFor = (points, k, apart) => [
  k ? points[k - 1].hz * apart : HZ[0],
  k < points.length - 1 ? points[k + 1].hz / apart : HZ[1]
]

// The seconds a sound takes once round a room of the usual size, by which
// a time is so many dB each way round, as its filters have it.
const ROUND = 0.17
const lost = (fall) => 60 * ROUND * fall

// What a notch and a shelf are made of, as the room's own (`Filter` in
// the kit's reverb): how many dB each gives where `x` is the pitch over
// the one it stands at.
const db = (over, under) => 10 * Math.log10(over / under)
const bellGives = (gain, sharp) => (x) => {
  const off = ((x - 1 / x) * sharp) ** 2
  return db(off + gain, off + 1 / gain)
}
const STEP = 0.54
const stepGives = (gain) => (x) => {
  const a = Math.sqrt(gain)
  const slope = 4 * STEP * STEP * a * x * x
  return db((1 - a * x * x) ** 2 + slope, (a - x * x) ** 2 + slope) +
    10 * Math.log10(gain)
}
// All but this of the line's own is gone by the edge of a notch, down or up.
const EDGE = [0.33, 0.25]
// A shelf deeper than this for each octave of it is rounded, as a bell is.
const STEEPEST = 8

// How much of what a notch or a shelf stands off the line a pitch has:
// `off` is how many dB it does at its own, and `there` what the line has.
const shapeOf = ({ hz, stands }, span, there, off) => {
  const sharp = Math.sqrt(span) / (span - 1)
  const least = 10 ** (-Math.abs(off) / 20)
  if (stands === NOTCH) {
    const [down, up] = EDGE.map((edge) => edge * there / Math.abs(off))
    const rest = clamp(off < 0 ? down : up, 0.001, 0.5)
    const edge = 10 ** (-rest * Math.abs(off) / 10)
    const drawn = Math.sqrt((edge / least - least) / (1 - edge))
    const gives = bellGives(10 ** (off / 20), sharp * drawn)
    return (at) => gives(at / hz) / off
  }
  const half = Math.sqrt(span)
  const gain = 10 ** (off / 20)
  const [up, down] = [stepGives(gain), stepGives(1 / gain)]
  const both = (x) => up(x * half) + down(x / half)
  return (at) => both(at / hz) / both(1)
}

// How much of each point's own a pitch has: of those on the line, a
// straight one over pitch from each to the next and level past the two
// ends; of one that stands off it, its shape.
const sharesAt = (at, line, shapes) => (hz) => {
  const next = line.findIndex((k) => at[k].hz > hz)
  const [a, b] = next < 0
    ? [line[line.length - 1]]
    : next ? [line[next - 1], line[next]] : [line[0]]
  const along = b === undefined
    ? 0
    : Math.log(hz / at[a].hz) / Math.log(at[b].hz / at[a].hz)
  return at.map((_, k) => {
    if (k === a) return 1 - along
    if (k === b) return along
    return shapes[k]?.(hz) ?? 0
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
// time. A point with a width or a shape of its own stands off the line the
// others make (the middle one makes it if all do), and goes little further
// than the nearest point. It is a likeness: the room has filters where
// this has curves, and the page puts it right by what the room says
// (`trued`). How high the line and each of those
// stand is solved for, since one reaches the points beside it and
// every one is to be met. `tests/figures.txt` is what the room really
// does, and both are held to it. The points are where the room has them
// (`placed`).
export const secondsAt = (at) => {
  if (!at.length) return () => NONE
  const all = at.every((point) => widthOf(point) > AUTO)
  const middle = Math.floor(at.length / 2)
  const spans = at.map((point, k) => {
    const { hz } = point
    const wide = widthOf(point)
    if (wide <= AUTO || (all && k === middle)) return 0
    const near = [at[k - 1], at[k + 1]].filter(Boolean)
      .map((other) => Math.abs(Math.log2(hz / other.hz)) * WAYS)
    return 2 ** Math.min(Math.max(NARROWEST, wide), ...near)
  })
  const line = at.map((_, k) => k).filter((k) => !spans[k])
  const falls = at.map(({ secs }) => 1 / secs)
  const along = sharesAt(at, line, [])
  const shapes = at.map((point, k) => {
    if (!spans[k]) return null
    const there = lost(along(point.hz)
      .reduce((fall, share, i) => fall + share * falls[i], 0))
    const off = there - lost(falls[k])
    const isRound = !point.stands || Math.abs(off) < 0.01 ||
      (point.stands === SHELF &&
        Math.abs(off) >= STEEPEST * Math.log2(spans[k]))
    if (!isRound) return shapeOf(point, spans[k], there, off)
    const sharp = Math.sqrt(spans[k]) / (spans[k] - 1)
    return (hz) =>
      1 / (1 + ((hz / point.hz - point.hz / hz) * sharp) ** 2)
  })
  const shares = sharesAt(at, line, shapes)
  const heights = solved(at.map(({ hz }) => shares(hz)), falls)
  // The room never falls slower than half as fast as its slowest.
  const least = Math.min(...falls) / 2
  return (hz) => 1 / Math.max(least, shares(hz)
    .reduce((fall, share, k) => fall + share * heights[k], 0))
}

// ---- the room's own line

// Where the room's side works out its line (`LINE` in side.rs), as shares
// of the way across.
const LINE = 241
const lineAt = (i) => i / (LINE - 1)

// How many times a line worked out here the room's own is, all the way
// across. `own` is the seconds it gave for the points `seconds` is for.
export const offBy = (seconds, own) => own
  .map((secs, i) => secs / seconds(pitchAt(lineAt(i))))

// A line worked out here put right by that. Until the room has answered
// for a dot that is being dragged, it is as far out as it last was, so
// nothing flickers.
export const trued = (seconds, off) => (hz) => {
  const at = clamp(acrossOf(hz), 0, 1) * (LINE - 1)
  const k = Math.min(Math.floor(at), LINE - 2)
  return seconds(hz) * (off[k] + (at - k) * (off[k + 1] - off[k]))
}

// ---- points added and taken away

// Where one more could stand, as near `hz` as there is room for it
// between the two it would be among, or null where there is none.
const spotFor = (points, hz, apart) => {
  const next = points.findIndex((point) => point.hz > hz)
  const [under, over] = next < 0
    ? [points.at(-1)]
    : [points[next - 1], points[next]]
  const lo = Math.ceil(under ? under.hz * apart : HZ[0])
  const hi = Math.floor(over ? over.hz / apart : HIGHEST)
  return lo > hi ? null : clamp(Math.round(hz), lo, hi)
}

// The settings that leave every point where the room has it now, however
// it was asked for: one more or fewer has them all go by pitch.
const settled = (points) => Object.fromEntries(points
  .map(({ place, hz }) => [POINTS[place][1], hz]))

// The settings that add a point at `hz`, at the time the room has there
// already, so that adding it moves nothing, and which place it has: null
// if there is no room for it there, or all are in use. `isFree` says no
// to a place that is not to be touched.
export const withOne = (all, hz, apart, isFree = () => true) => {
  const now = placed(inUse(all), apart)
  const at = spotFor(now, hz, apart)
  const free = all.map((_, place) => place)
    .filter((place) => !all[place].on && isFree(place))
  // One of the five is named for a pitch, so it is the last to be used.
  const place = free.find((k) => k >= FIVE.length) ?? free[0]
  if (at === null || place === undefined) return null
  const [time, pitch, wide, on, stands] = POINTS[place]
  return {
    place,
    plain: {
      ...settled(now),
      [time]: clamp(secondsAt(now)(at), ...SECONDS),
      [pitch]: at,
      [wide]: AUTO,
      [stands]: BELL,
      [on]: 1
    }
  }
}

// How many seconds the sound in the room has left at each step of pitch,
// from how loud it is there now in dB, null for nothing, and `seconds`,
// how long it takes to fall 60. One as loud as a pitch is in a loud
// mix has all of them, so the sound sinks as it dies, and by the clock.
const LOUD = -40
const DIES = 60
export const leftOf = (levels, seconds) => levels.map((db, i) => db === null
  ? 0
  : clamp(1 + (db - LOUD) / DIES, 0, 1) *
    seconds(pitchAt((i + 0.5) / levels.length)))

// The settings that take one away: null for the last there is.
export const without = (all, place, apart) => {
  const now = placed(inUse(all), apart)
  if (now.length < 2 || !all[place].on) return null
  return { ...settled(now), [POINTS[place][3]]: 0 }
}

// The settings that let points stand close, or keep them apart. None of
// them moves for being let: one set nearer than it could stand stays
// where the room had put it.
export const letClose = (all, isLet) => isLet
  ? { ...settled(placed(inUse(all), APART)), close: 1 }
  : { close: 0 }

// The settings that put one back: the five to how a room begins, which
// `rest(key)` says, and one that was added to where the line is without
// it, at the pitch it has.
export const backTo = (all, place, apart, rest) => {
  const [time, pitch, wide, , stands] = POINTS[place]
  if (place < FIVE.length) {
    return Object.fromEntries([time, pitch, wide, stands].map((key) =>
      [key, rest(key)]))
  }
  const now = placed(inUse(all), apart)
  const { hz } = now.find((point) => point.place === place)
  const others = now.filter((point) => point.place !== place)
  return {
    [time]: clamp(secondsAt(others)(hz), ...SECONDS),
    [wide]: AUTO,
    [stands]: BELL
  }
}

// Where the next would go with no pointer to say: halfway to the one over
// the `k`th, or to the one under it, or in the widest gap there is.
export const gapBy = (points, k, apart) => {
  const ends = [HZ[0] / apart, ...points.map(({ hz }) => hz), HIGHEST * apart]
  const gaps = ends.slice(1).map((hz, i) =>
    ({ wide: hz / ends[i], hz: Math.sqrt(hz * ends[i]) }))
  const widest = [...gaps].sort((a, b) => b.wide - a.wide)
  return [gaps[k + 1], gaps[k], ...widest]
    .find((gap) => gap && gap.wide >= apart ** 2 * 1.02)?.hz ?? null
}

// Which of some spots a pointer is on, or -1: `reach` is how far from the
// middle of one still is.
export const spotAt = (spots, [x, y], reach = 18) => spots
  .map(([sx, sy], i) => [Math.hypot(sx - x, sy - y), i])
  .reduce((a, b) => (b[0] < a[0] ? b : a), [reach, -1])[1]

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

// The highest pitch there is in a room of each style.
const TOPS = { Seventies: 10000, Eighties: 15000 }
export const topOf = (style) => TOPS[style] ?? HZ[1]

// ---- the floor plan

// The plans a room can have, in metres at a size of one: how long, and
// half of how wide at the end the sound is at and at the other. They
// are the kit's own (`kit_dsp::Plan`), and `tests/plans.txt` holds both
// to one another. The round one is a ring of walls.
const PLANS = {
  Box: { long: 18, half: [7, 7] },
  Long: { long: 30, half: [5.5, 5.5] },
  Fan: { long: 22, half: [4.5, 12] },
  Round: { long: 18 },
  Passage: { long: 32, half: [1.5, 1.5] }
}
export const SHAPES = Object.keys(PLANS)
const RING = 10

const cornersOf = ({ long, half }) => half
  ? [[half[0], 0], [half[1], long], [-half[1], long], [-half[0], 0]]
  : Array.from({ length: RING }, (_, k) => {
    const turn = 2 * Math.PI * (k + 0.5) / RING
    return [long / 2 * Math.sin(turn), long / 2 * (1 - Math.cos(turn))]
  })

const wallsOf = (corners) =>
  corners.map((corner, k) => [corner, corners[(k + 1) % corners.length]])

// Where everything stands: across from the middle, and along from the
// wall behind the sound. `from` is the left of the sound, the right is
// as far the other way, and `to` is where it is heard.
export const planOf = (shape, size, distance) => {
  const corners = cornersOf(PLANS[shape]).map(([x, y]) => [x * size, y * size])
  const long = PLANS[shape].long * size
  const to = 0.75 * long
  const apart = long * (0.08 + 0.54 * distance)
  const along = to - apart
  const halves = wallsOf(corners).flatMap(([[ax, ay], [bx, by]]) => {
    const share = (along - ay) / (by - ay)
    return share >= 0 && share <= 1 ? [Math.abs(ax + (bx - ax) * share)] : []
  })
  const across = Math.min(0.35 * apart, 0.6 * Math.min(...halves))
  return { corners, long, size, from: [-across, along], to: [0, to] }
}

// The way from each side of the sound to where it is heard by each wall
// that sends it there: where it meets the wall, and how long the way
// is. The wall is a mirror, and the way is straight to the sound in it.
export const bouncesOf = ({ corners, from, to }) =>
  [from, [-from[0], from[1]]].flatMap((one) =>
    wallsOf(corners).flatMap((wall) => {
      const [[ax, ay], [bx, by]] = wall
      const [dx, dy] = [bx - ax, by - ay]
      const off = 2 * ((one[0] - ax) * dy - (one[1] - ay) * dx) /
        (dx * dx + dy * dy)
      const image = [one[0] - off * dy, one[1] + off * dx]
      const [ux, uy] = [image[0] - to[0], image[1] - to[1]]
      const cross = ux * dy - uy * dx
      if (Math.abs(cross) < 1e-9) return []
      const along = ((ax - to[0]) * dy - (ay - to[1]) * dx) / cross
      const on = ((ax - to[0]) * uy - (ay - to[1]) * ux) / cross
      if (along <= 0 || along > 1 || on < 0 || on > 1) return []
      const hit = [to[0] + ux * along, to[1] + uy * along]
      return [{ from: one, hit, wall, way: Math.hypot(ux, uy) }]
    }))

// The largest a room gets.
const LARGEST = 2

// Where a plan is drawn: on its side, the sound at the left, in the
// middle of the picture. The largest of a shape fills it, and a smaller
// is as much smaller as the root of its size, so that the smallest is
// still large enough to take hold of.
export const floorOf = (width, height, { corners, long, size }) => {
  const [left, right, top, bottom] = [14, width - 14, 14, height - 30]
  const wide = Math.max(...corners.map(([x]) => x)) * 2
  const scale = Math.min((right - left) / long, (bottom - top) / wide) *
    Math.sqrt(size / LARGEST)
  const middle = [(left + right) / 2, (top + bottom) / 2]
  return {
    left,
    right,
    top,
    bottom,
    scale,
    middle,
    at: ([across, along]) =>
      [middle[0] + (along - long / 2) * scale, middle[1] + across * scale]
  }
}

const apartOf = ([ax, ay], [bx, by]) => Math.hypot(ax - bx, ay - by)

// The size a room comes to where a wall of it is dragged from one place
// to another, by how much further that is from its middle.
export const sizeFrom = ({ middle }, size, from, to) => {
  const least = 12
  const by = Math.max(least, apartOf(to, middle)) /
    Math.max(least, apartOf(from, middle))
  return size * by * by
}

// What a press on the plan takes hold of: the sound, or else the walls.
export const takenAt = (floor, { corners, from }, x, y) => {
  const sound = Math.min(...[from, [-from[0], from[1]]].map((one) =>
    apartOf(floor.at(one), [x, y])))
  const wall = Math.min(...wallsOf(corners.map(floor.at)).map(([a, b]) => {
    const [dx, dy] = [b[0] - a[0], b[1] - a[1]]
    const share = clamp(((x - a[0]) * dx + (y - a[1]) * dy) /
      (dx * dx + dy * dy), 0, 1)
    return apartOf([a[0] + share * dx, a[1] + share * dy], [x, y])
  }))
  return sound <= wall ? 'distance' : 'size'
}

// ---- a recording's own first echoes

// As much of one as is kept, in thousandths of a second, and how many
// decibels the picture of it is high: six of them over the loudest at 0.
export const ECHO_MS = 200
export const ECHO_DB = 48
const OVER = 6
export const echoTall = (db) => clamp((db + ECHO_DB - OVER) / ECHO_DB, 0, 1)
export const echoFrame = (width, height) =>
  ({ left: 16, right: width - 16, top: 18, ground: height - 44 })
