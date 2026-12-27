// Pictures looked at closer. Each picture has one frame or more, and
// what is seen in a frame is a stretch of the whole across and one up,
// both from 0 to 1. A picture is drawn as large as it would be with
// all of it there, and the frame is cut out of it.

export const ALL = [0, 1]
// The least of a picture there is to see: past this there is nothing
// more in what was read.
const LEAST = 1 / 40

const within = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// `by` times as much of it, about the place `at` of what is seen now.
export const nearer = ([a, b], at, by) => {
  const wide = within((b - a) * by, LEAST, 1)
  const from = within(a + at * (b - a - wide), 0, 1 - wide)
  return [from, from + wide]
}

// From one place of what is seen now to another.
export const cut = ([a, b], from, to) => {
  const [lo, hi] = [Math.min(from, to), Math.max(from, to)]
    .map((at) => a + within(at, 0, 1) * (b - a))
  const wide = Math.max(LEAST, hi - lo)
  const start = within((lo + hi - wide) / 2, 0, 1 - wide)
  return [start, start + wide]
}

// As much of it, `by` of what is seen further along.
export const slid = ([a, b], by) => {
  const from = within(a + by * (b - a), 0, 1 - (b - a))
  return [from, from + b - a]
}

const isAll = ([a, b]) => a <= 0 && b >= 1

// What a page looks at of its pictures. An axis goes by a name, so that
// two frames over one another go along together.
export const lens = () => {
  const views = new Map()
  let frames = []
  const seen = (name) => views.get(name) ?? ALL
  const put = (name, view) => {
    if (!name) return
    if (isAll(view)) views.delete(name)
    else views.set(name, view)
  }
  // The frame a point is in, or beside: to the left of one only what is
  // up and down is meant, and under one only what is along.
  const under = ({ x, y }) => {
    const beside = (one) => {
      const { left, right, top, bottom } = one.frame
      const [inX, inY] = [x >= left && x <= right, y >= top && y <= bottom]
      const gutter = x < left && x > left - 48
      const foot = y > bottom && y < bottom + 22
      if (!(inX || gutter) || !(inY || foot)) return null
      if (gutter && foot) return null
      return {
        across: gutter ? null : one.across,
        up: foot ? null : one.up,
        at: [within((x - left) / (right - left), 0, 1),
          within((y - top) / (bottom - top), 0, 1)]
      }
    }
    return frames.map(beside).find(Boolean) ?? null
  }
  return {
    // What is drawn from here on is drawn anew.
    begin: () => { frames = [] },
    // The whole picture as large as `frame` asks for, with the frame.
    look: (frame, across, up) => {
      frames.push({ frame, across, up })
      const [x0, x1] = across ? seen(across) : ALL
      const [y0, y1] = up ? seen(up) : ALL
      const wide = (frame.right - frame.left) / (x1 - x0)
      const tall = (frame.bottom - frame.top) / (y1 - y0)
      return {
        left: frame.left - x0 * wide,
        right: frame.left + (1 - x0) * wide,
        top: frame.top - y0 * tall,
        bottom: frame.top + (1 - y0) * tall,
        frame,
        closerAcross: x1 - x0 < 1,
        closerUp: y1 - y0 < 1
      }
    },
    zoom: (point, by) => {
      const on = under(point)
      if (!on) return false
      if (on.across) put(on.across, nearer(seen(on.across), on.at[0], by))
      if (on.up) put(on.up, nearer(seen(on.up), on.at[1], by))
      return Boolean(on.across || on.up)
    },
    slide: (point, [dx, dy]) => {
      const on = under(point)
      if (!on) return false
      if (on.across) put(on.across, slid(seen(on.across), dx))
      if (on.up) put(on.up, slid(seen(on.up), dy))
      return true
    },
    // The frame a box begins in, and the box as far as that goes.
    boxed: (from, to) => {
      const one = frames.find(({ frame }) => from.x >= frame.left &&
        from.x <= frame.right && from.y >= frame.top && from.y <= frame.bottom)
      if (!one || !(one.across || one.up)) return null
      const { left, right, top, bottom } = one.frame
      const [x0, x1] = [from.x, to.x].map((x) => within(x, left, right))
      const [y0, y1] = [from.y, to.y].map((y) => within(y, top, bottom))
      // An axis that does not zoom is taken whole.
      return {
        ...one,
        x: one.across ? [Math.min(x0, x1), Math.max(x0, x1)] : [left, right],
        y: one.up ? [Math.min(y0, y1), Math.max(y0, y1)] : [top, bottom]
      }
    },
    into: ({ frame, across, up, x, y }) => {
      const [wide, tall] =
        [frame.right - frame.left, frame.bottom - frame.top]
      const share = (all, from, size) => all.map((at) => (at - from) / size)
      if (across) {
        put(across, cut(seen(across), ...share(x, frame.left, wide)))
      }
      if (up) put(up, cut(seen(up), ...share(y, frame.top, tall)))
    },
    // Whether any of what is drawn now is seen closer, and all of it
    // whole again.
    closer: () => frames.some(({ across, up }) =>
      views.has(across) || views.has(up)),
    whole: () => frames.forEach(({ across, up }) => {
      views.delete(across)
      views.delete(up)
    }),
    middle: () => {
      const [one] = frames
      return one && {
        x: (one.frame.left + one.frame.right) / 2,
        y: (one.frame.top + one.frame.bottom) / 2
      }
    }
  }
}

// ---- what is written along the edges

// Round numbers from `lo` to `hi`, no more than `most` of them.
export const ticks = (lo, hi, most = 6) => {
  if (!(hi > lo)) return []
  const rough = (hi - lo) / most
  const ten = 10 ** Math.floor(Math.log10(rough))
  const step = [1, 2, 5, 10].map((by) => by * ten).find((by) => by >= rough)
  const count = Math.floor(hi / step + 1e-9) - Math.ceil(lo / step - 1e-9) + 1
  const first = Math.ceil(lo / step - 1e-9)
  return Array.from({ length: Math.max(0, count) }, (_, i) =>
    Number(((first + i) * step).toPrecision(12)))
}

const PITCHES = [
  [1, 2, 5],
  [1, 1.5, 2, 3, 4, 5, 7],
  [1, 1.2, 1.4, 1.6, 1.8, 2, 2.5, 3, 3.5, 4, 5, 6, 7, 8, 9]
]
// Pitches from `lo` to `hi`: as close as they can stand and be read.
export const pitchTicks = (lo, hi, most = 9) => {
  const of = (set) => [10, 100, 1000, 10000]
    .flatMap((ten) => set.map((by) => Number((by * ten).toPrecision(6))))
    .filter((hz) => hz >= lo * 0.999 && hz <= hi * 1.001)
  if (hi / lo < 2) return ticks(lo, hi, 6)
  const fit = PITCHES.map(of).filter((all) => all.length <= most)
  return fit.at(-1) ?? of(PITCHES[0])
}
