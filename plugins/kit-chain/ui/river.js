// The river: the sound through the whole chain at one moment, pitch by
// pitch. Where everything lies is worked out here without a page, and
// drawn with a pen.

import { isSplit, laneName, splitName, stepsOf } from './chain.js'

// How many streams there are, one for each step of pitch, as the side
// reads them, and how far down a stream is drawn from the loudest.
export const STREAMS = 32
const REACH_DB = 50
const QUIET_DB = -48
// The room under a road for what its steps are called, and over it for
// what a split is.
export const NAMES = 42
const OVER = 24
// Over a lane is its own name, and where there are more than two what
// is under it is on one line.
const LANE_OVER = 20
const SHORT = 24
// Where there are more than this many, all of their names are on that
// one line over them, a lane's own first: it has a stretch to itself
// before the first step.
const FEW = 4
const TIGHT = 17
const LEAD = 0.55
// The least a step is wide, for its name to be read. A chain of more
// than there is room for goes on past the glass, and under it is the
// whole of it, this tall.
export const LEAST = 108
export const WHOLE = 26

const clamp = (v, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v))

// ---- where everything lies

const leadOf = ({ lanes }) => lanes.length > FEW ? LEAD : 0
const long = (item) => isSplit(item)
  ? 0.5 + leadOf(item) + Math.max(1, ...item.lanes.map(({ steps }) => steps.length))
  : 1
const unitsOf = ({ steps }) => steps.reduce((sum, item) => sum + long(item), 0)

// How wide the roads of `chain` are where the glass is `width`.
export const wideFor = (chain, width) =>
  Math.max(width, unitsOf(chain) * LEAST)

// Where the glass begins along a road `wide` for `x` to `x + w` to be
// on it, with some of what is beside them: as little further than
// `along` as it takes.
export const alongTo = (along, { x, w }, width, wide) => {
  const more = LEAST / 3
  const [least, most] = [x + w + more - width, x - more]
  return clamp(Math.min(most, Math.max(least, along)), 0, wide - width)
}

// How far up all the pitches there are `hz` is.
const [LOWEST_HZ, TIMES] = [25, 720]
const pitchOf = (hz) => clamp(Math.log(hz / LOWEST_HZ) / Math.log(TIMES))

// The pitches a lane of a split by pitch has for its own.
const ownOf = ({ at }, lane) =>
  [lane ? pitchOf(at[lane - 1]) : 0, lane < at.length ? pitchOf(at[lane]) : 1]
// How much of a low road is kept for what is over a lane's own pitches,
// and as much for what is under them: what a step makes lands there.
const BESIDE = 0.12

// How far down a road a pitch is drawn, both from nought to one. Where
// the road is one of many its own pitches have most of it.
export const downOf = ({ own }, pitch) => {
  if (!own) return 1 - pitch
  const [lo, hi] = own
  const [under, over] = [lo > 0 ? BESIDE : 0, hi < 1 ? BESIDE : 0]
  if (pitch < lo) return 1 - pitch / lo * under
  if (pitch > hi) return (1 - pitch) / (1 - hi) * over
  return over + (hi - pitch) / Math.max(1e-6, hi - lo) * (1 - under - over)
}

// The roads of `chain` in a box `width` by `height`. `steps` are the
// boxes of steps, `gaps` where something may be put, `splits` where
// they part and what they are, and `runs` is the river itself: spans
// from one joint to another, `key` the step that lies between them.
// A joint is `{ after, lane }`. `nameIn(split, lane)` is what a lane is
// called.
export const laid = (chain, width, height, nameIn = laneName) => {
  const unit = width / Math.max(1, unitsOf(chain))
  const over = chain.steps.some(isSplit) ? OVER : 0
  const main = { y: over, h: height - over - NAMES, over: 0, under: NAMES }
  const out = { steps: [], gaps: [], splits: [], runs: [] }

  const step = (item, x, road, from, place) => {
    const box = { x, w: unit, ...road, key: item.key }
    const to = { after: item.key, lane: null }
    out.steps.push({ ...box, place })
    out.runs.push({ ...box, from, to })
    return to
  }
  const gap = (x, road, place) =>
    out.gaps.push({ x, ...road, place })

  const last = chain.steps.reduce(({ x, from }, item, at) => {
    gap(x, main, { at })
    if (!isSplit(item)) {
      return { x: x + unit, from: step(item, x, main, from, { at }) }
    }
    const wide = long(item) * unit
    const bend = unit * 0.25
    const many = item.lanes.length
    const lead = leadOf(item) * unit
    const [above, under] = lead
      ? [TIGHT, 0]
      : [LANE_OVER, many > 2 ? SHORT : NAMES]
    const tall = (main.h + NAMES) / many
    // How many streams of one pitch lie on each other where they meet.
    const meet = item.split === 'pitch' ? 1 : many
    const ends = item.lanes.map(({ steps }, lane) => {
      // The highs are drawn over the lows, as in the river itself.
      const down = item.split === 'pitch' ? many - 1 - lane : lane
      const road = {
        y: main.y + down * tall + above,
        h: tall - above - under,
        over: above,
        under,
        own: lead && item.split === 'pitch' ? ownOf(item, lane) : null
      }
      const into = { after: item.key, lane }
      const place = (at) => ({ split: item.key, lane, at })
      out.runs.push({
        x, w: bend, y: main.y, h: main.h, to: into, from: into, ends: road, meet
      })
      const first = x + bend + lead
      if (lead) {
        out.runs.push({ x: x + bend, w: lead, ...road, from: into, to: into })
      }
      const { x: end, from: went } = steps.reduce(({ x, from }, one, at) => {
        gap(x, road, place(at))
        return { x: x + unit, from: step(one, x, road, from, place(at)) }
      }, { x: first, from: into })
      gap(end, road, place(steps.length))
      const rest = x + wide - bend - end
      if (rest > 0.5) {
        out.runs.push({ x: end, w: rest, ...road, from: went, to: went })
      }
      out.runs.push({
        x: x + wide - bend, w: bend, ...road, from: went, to: went, ends: main, meet
      })
      return {
        lane,
        name: nameIn(item, lane),
        // As far as the first step where it is on the steps' own line.
        room: lead && steps.length ? lead + bend : wide - bend,
        ...road,
        x: x + bend
      }
    })
    out.splits.push({
      key: item.key, x, w: wide, name: splitName(item), lanes: ends
    })
    return { x: x + wide, from: { after: item.key, lane: null } }
  }, { x: 0, from: { after: 0, lane: null } })
  gap(last.x, main, { at: chain.steps.length })
  if (!chain.steps.length) {
    out.runs.push({ x: 0, w: width, ...main, from: last.from, to: last.from })
  }
  return out
}

// Where something let go of at `x`, `y` goes: the nearest gap, across
// first among those of the road it is over.
export const nearest = (gaps, x, y) => gaps
  .map((gap) => [
    Math.max(0, gap.y - gap.over - y, y - gap.y - gap.h - gap.under) * 4 +
      Math.abs(gap.x - x),
    gap
  ])
  .reduce((best, one) => one[0] < best[0] ? one : best, [Infinity, null])[1]

// ---- what goes by

const nameOf = ({ after, lane }) => `${after}:${lane ?? ''}`

// How much of each look goes into what a joint is on the whole, which
// is what one is told from the next by: from moment to moment a room
// or a delay is ahead of or behind what it was given.
const ON_THE_WHOLE = 0.08
const powerOf = (db) => Math.pow(10, db / 10)

// The joints as they are shown: up at once, down over a few looks, and
// beside that what each is on the whole.
export const flowed = (shown, joints) => Object.fromEntries(
  joints.map((joint) => {
    const was = shown[nameOf(joint)]
    const follow = (db, k) => db > (was?.db[k] ?? -Infinity)
      ? db
      : was.db[k] + (db - was.db[k]) * 0.3
    const whole = joint.db.map((db, k) => {
      const mean = was?.whole[k] ?? powerOf(db)
      return mean + (powerOf(db) - mean) * ON_THE_WHOLE
    })
    return [nameOf(joint), { ...joint, db: joint.db.map(follow), whole }]
  }))

// What is at a joint, or `or` where nothing says.
export const at = (shown, joint, or) => shown[nameOf(joint)] ?? or

// How many dB louder `step` alone makes the sound, before it is
// matched and trimmed. One just put in the chain has no trim to say yet,
// and one that plays into silence is not so much louder than anything.
export const louder = (step, from, to) => {
  if (!from || !to || from.rms < -80) return null
  const by = to.rms - from.rms - (step.trim ?? 0) -
    (step.match ? to.up ?? 0 : 0)
  return Math.abs(by) < 0.05 ? 0 : by
}

// How many dB more of each pitch there is at `to` than at `from`, on
// the whole. Where there is next to nothing at either there is nothing
// to say.
export const between = (from, to) => {
  const least = powerOf(-REACH_DB) *
    Math.max(1e-9, ...from.whole, ...to.whole)
  return from.whole.map((was, k) => Math.max(was, to.whole[k]) < least
    ? 0
    : 10 * Math.log10((to.whole[k] + least / 10) / (was + least / 10)))
}

export const louderSaid = (by) => by === null
  ? ''
  : `${by > 0 ? '+' : ''}${by.toFixed(1)} dB`

// What a step is worth: how many dB the sound is out by without it, once
// both are as loud. Under half of one is about what nobody hears.
export const missedSaid = (by) => by < 0.05
  ? 'Not missed'
  : by < 0.5 ? 'Hardly missed' : `Missed by ${by.toFixed(1)} dB`

// How wide each stream is, of the most it may be, given the loudest.
export const wideOf = (db, top) => {
  const up = clamp((db - top + REACH_DB) / REACH_DB)
  return up * up * (3 - 2 * up)
}

export const topOf = (shown) => Math.max(QUIET_DB, ...Object.values(shown)
  .flatMap(({ db }) => db))

// ---- the drawing

// How far a change has come on, across a span: most of it about the
// middle, where the step is.
const smooth = (t) => {
  const on = clamp(t)
  return on * on * (3 - 2 * on)
}
const eased = (t) => smooth((t - 0.25) / 0.4)
const TURNS = 12

// The tone of a stream that nothing is done to, and how many dB make
// it as bright as it can be, or all but gone.
const PLAIN = 0.4
// The tone of one of `many` streams that lie on each other, for them to
// be as bright as one.
export const withOthers = (many) => 1 - Math.pow(1 - PLAIN, 1 / many)
const MUCH_DB = 9
export const toneOf = (by) => by >= 0
  ? PLAIN + (1 - PLAIN) * clamp(by / MUCH_DB)
  : PLAIN - (PLAIN - 0.1) * clamp(-by / MUCH_DB)

// One stream across a span, its middle `mid(t)` and half its width
// `wide(t)`.
const ribbon = (ctx, { x, w }, mid, wide) => {
  const at = (side) => Array.from({ length: TURNS + 1 }, (_, i) =>
    [x + w * i / TURNS, mid(i / TURNS) + side * wide(i / TURNS)])
  ctx.beginPath()
  ;[...at(-1), ...at(1).reverse()].forEach(([px, py], i) =>
    i ? ctx.lineTo(px, py) : ctx.moveTo(px, py))
  ctx.closePath()
  ctx.fill()
}

// How much a step does, from nought to one, where it is only a mark:
// over all the pitches it has any of.
export const muchOf = (from, to) => {
  if (!from || !to) return 0
  const by = between(from, to).map(Math.abs)
  return clamp(by.reduce((sum, db) => sum + db, 0) / by.length / 6)
}

// The river of `lay` as `shown` has the joints. `rests` says whether a
// step is not heard, `held` which is in hand. A stream is as wide as it
// is loud, and in the stretch of a step it is as bright as that step
// has made more of it, or as dim as it has taken it away. Only what is
// on the glass is drawn, which begins `along` the road.
export const flow = (pen, lay, shown, { rests, held, along = 0 }) => {
  const { ctx } = pen
  const top = topOf(shown)
  const first = shown['0:']
  if (!first) return
  // A joint nobody speaks for is as what came to it.
  const known = {}
  const joint = (one, or) => {
    const name = nameOf(one)
    known[name] = at(shown, one, known[name] ?? or ?? first)
    return known[name]
  }
  lay.runs.forEach((run) => {
    const from = joint(run.from)
    const to = joint(run.to, from)
    if (run.x > along + pen.width || run.x + run.w < along) return
    const still = from === to || !run.key || rests(run.key)
    const by = still ? null : between(from, to)
    const ends = run.ends ?? run
    const turn = (a, b) => (t) => a + (b - a) * (run.ends ? smooth(t) : 0)
    ctx.fillStyle = run.key && run.key === held ? pen.accent : pen.ink
    const { fillStyle } = ctx
    const plain = run.meet > 1
      ? meeting(ctx, run, fillStyle)
      : `color-mix(in srgb, ${fillStyle} ${PLAIN * 100}%, transparent)`
    Array.from({ length: STREAMS }).forEach((_, k) => {
      const was = wideOf(from.db[k], top)
      const is = still ? was : wideOf(to.db[k], top)
      if (Math.max(was, is) < 0.02) return
      const midOf = (road) => road.y + downOf(road, (k + 0.5) / STREAMS) * road.h
      const roomOf = (road) => 0.44 * road.h *
        (downOf(road, k / STREAMS) - downOf(road, (k + 1) / STREAMS))
      const mid = turn(midOf(run), midOf(ends))
      const room = turn(roomOf(run), roomOf(ends))
      ctx.fillStyle = by
        ? toned(ctx, run, fillStyle, toneOf(by[k]))
        : plain
      ribbon(ctx, run, mid, (t) => (was + (is - was) * eased(t)) * room(t))
    })
  })
}

const inTone = (ink, much) =>
  `color-mix(in srgb, ${ink} ${(much * 100).toFixed(1)}%, transparent)`

// The tone across the bend of a lane that lies on others where it
// leaves the road, or where it comes back to it.
const meeting = (ctx, { x, w, ends, meet }, ink) => {
  const across = ctx.createLinearGradient(x, 0, x + w, 0)
  const tones = [withOthers(meet), PLAIN]
  const [from, to] = ends.over ? tones : tones.reverse()
  ;[0, 0.25, 0.5, 0.75, 1].forEach((at) =>
    across.addColorStop(at, inTone(ink, from + (to - from) * smooth(at))))
  return across
}

// The tone across a stretch: plain as it comes, what the step makes of
// it from the middle on, and plain again for the next.
const toned = (ctx, { x, w }, ink, tone) => {
  const across = ctx.createLinearGradient(x, 0, x + w, 0)
  ;[[0, PLAIN], [0.25, PLAIN], [0.5, tone], [0.86, tone], [1, PLAIN]]
    .forEach(([at, much]) => across.addColorStop(at, inTone(ink, much)))
  return across
}

// What is done to each pitch, as bars up and down from a line: `by` in
// dB, on a scale that holds the furthest of them.
export const SPANS = [6, 12, 24, 48]
export const spanOf = (by) => {
  const most = Math.max(...by.map(Math.abs))
  return SPANS.find((span) => most <= span) ?? SPANS.at(-1)
}
export const bars = ({ ctx, width, height, ink, soft, line }, by, font) => {
  // Under the words for how far they go, and over those for the pitch.
  const [top, bottom] = [18, height - 16]
  const [mid, tall] = [(top + bottom) / 2, (bottom - top) / 2]
  const wide = width / by.length
  const span = spanOf(by)
  ctx.fillStyle = line
  ctx.fillRect(0, mid - 0.5, width, 1)
  ctx.fillStyle = ink
  by.forEach((db, k) => {
    const up = clamp(db / span, -1, 1) * tall
    if (Math.abs(up) >= 0.5) {
      ctx.fillRect(k * wide + 1, Math.min(mid, mid - up), wide - 2, Math.abs(up))
    }
  })
  ctx.fillStyle = soft
  ctx.font = `12px ${font}`
  ctx.fillText(`+${span} dB`, 0, 12)
  ;[[100, '100 Hz'], [1000, '1 kHz'], [10000, '10 kHz']].forEach(([hz, text]) =>
    ctx.fillText(text, pitchOf(hz) * width -
      ctx.measureText(text).width / 2, height - 2))
}

// The names of every step in the order they are met, for a reader.
export const inWords = (chain, nameOf) => {
  const names = stepsOf(chain).map(nameOf)
  return names.length
    ? `The sound by pitch as it goes through ${names.join(', then ')}`
    : 'The sound by pitch, with nothing in its way'
}
