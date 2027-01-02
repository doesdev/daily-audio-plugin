// The parts of a limiter's page that more than one plugin is made of:
// how a ceiling is held and what that costs, in words and as two lines
// of notches; three bands ridden down, a lane each; and what a ceiling
// took; and the picture they are drawn in, whose length is chosen, which
// keeps the most that was taken and reads any moment that is pointed
// at. A plugin asks for them by name, as it does for kit.js.

import {
  ALL_PAST, CLOSER, LENGTHS, TRAIL, WHOLE, choice, clamp, columnsOf, control,
  h, helped, onSide, normOf, pastShape, pastTo, picture, tellSide, toggle,
  wholeOf
} from './kit.js'

// ---- how a ceiling is held

// The four ways (`kit::HELD_WAYS`).
export const DEPTHS = ['Light', 'Fair', 'Fine', 'Pristine']
const LEAST = 'The least change'
const SHARES = ['', 'a tenth of its work', 'a third of its work', 'all of it']
const FILE_COST = [
  'A gain. Made as fast as it plays.',
  `${LEAST}, ${SHARES[1]}. Quick to make.`,
  `${LEAST}, ${SHARES[2]}. Slower to make.`,
  `${LEAST}, ${SHARES[3]}. The slowest to make.`
]

// How the ceiling is held: playing, and in a file, which is what is
// played where it follows.
export const heldOf = (playing, follows, file) => ({
  playing, file: follows ? playing : file, follows
})

export const heldNow = (p) =>
  heldOf(p.playing.plain, p.follow.plain > 0.5, p.file.plain)

// What stands under each line, in full and in short: its cost, and
// for a file whether it is what is heard. `costs` is what each way past
// Light costs this plugin to play, as so many times Light, measured
// (`docs/performance.md`).
export const costSaid = ({ playing, file, follows }, costs) => {
  const heard = file === playing ? 'As you hear it.' : 'Not what you hear.'
  const past = `32 ms later, ${costs[playing - 1]} times the cost.`
  return {
    playing: playing === 0
      ? ['A gain that looks ahead. Costs little.', 'Costs little.']
      : [`${LEAST}, ${SHARES[playing]}. ${past}`, past],
    file: follows
      ? ['The file is what you hear.', 'What you hear.']
      : [`${heard} ${FILE_COST[file]}`, heard],
    news: !follows && file !== playing
  }
}

// The lever each line has: how far a gain looks ahead, or how much the
// least change spares tones. A file's is shown only where it is not
// the one already under Playing.
export const leversOf = ({ playing, file, follows }) => {
  const lever = (depth) => (depth === 0 ? 'ahead' : 'tones')
  const apart = !follows && lever(file) !== lever(playing)
  return { playing: lever(playing), file: apart ? lever(file) : null }
}

// ---- what is drawn, in dB

// The lowest a meter's fraction stands for, in dB (kit::level).
const FLOOR_DB = -60
// How far either way a lean is told (`kit_dsp`'s `BandRide::lean`, sent
// as its share of this much either side of none).
const LEAN_DB = 12
// A lane runs from this far over its mark to this far under it.
const OVER_DB = 9
const UNDER_DB = 15
// The ceiling's strip shows this much taken at its foot.
const TAKEN_DB = 6
// News on the glass, which is dark in both themes.
const NEWS = '#F2C94B'

export const dbOf = (fraction) => FLOOR_DB + fraction * -FLOOR_DB
export const leanOf = (fraction) => fraction * 2 * LEAN_DB - LEAN_DB

// What a gain told as a meter took, in dB. A meter that was never told
// stands at nought, which is no gain a ceiling has.
export const tookOf = (fraction) => fraction > 0 ? 0 - dbOf(fraction) : 0

export const RIDDEN = [
  { key: 'low', name: 'Low', push: 'push_low' },
  { key: 'middle', name: 'Middle', push: 'push_middle' },
  { key: 'top', name: 'Top', push: 'push_top' }
]

const hertz = (hz) => hz >= 1000
  ? `${(hz / 1000).toFixed(hz % 1000 ? 1 : 0)} kHz`
  : `${Math.round(hz)} Hz`

const pushed = (db) => db === 0
  ? 'not pushed'
  : `${db > 0 ? 'pushed' : 'pulled'} ${Math.abs(db).toFixed(1)} dB`

// What a band reads as: where it reaches, and its push.
export const bandSaid = (band, { lowTo, middleTo, push }) => {
  const where = [
    `to ${hertz(lowTo)}`, `to ${hertz(middleTo)}`, `from ${hertz(middleTo)}`
  ][band]
  return `${where}, ${pushed(push)}`
}

// Where a band sits in the balance against where it came in.
export const leanSaid = (db) => {
  const size = Math.abs(db)
  if (size < 0.05) return 'in its place'
  return `${size.toFixed(1)} dB ${db < 0 ? 'lower' : 'higher'} in the balance`
}

// ---- a moment of the picture

// The column under `x`, counted back from the newest at the right.
export const columnAt = (x, width, columns) =>
  clamp(Math.floor((width - x) / (width / columns)), 0, columns - 1)

// The lane at `y`, or the nearest where it is between two.
export const laneAt = (lanes, y) => {
  const off = lanes.map(({ top, bottom }) => Math.max(top - y, y - bottom, 0))
  return off.indexOf(Math.min(...off))
}

const levelSaid = (fraction) =>
  fraction > 0 ? `${dbOf(fraction).toFixed(1)} dB` : 'silent'

const takenSaid = (db) => {
  if (Math.abs(db) < 0.05) return 'nothing taken'
  return `${Math.abs(db).toFixed(1)} dB ${db > 0 ? 'taken' : 'given back'}`
}

// A moment in words, a part to a thing: a level as it came and as it
// went on, and what was taken, in dB, where that is known better than
// by the one less the other.
export const momentSaid = ({ came, went, took }) => {
  if (came === null || came === undefined) return ['nothing heard']
  const apart = came > 0 && went > 0 ? dbOf(came) - dbOf(went) : 0
  return [`in ${levelSaid(came)}`, `out ${levelSaid(went)}`,
    takenSaid(took ?? apart)]
}

const HERTZ = 30
const slotsIn = ({ per, columns }) => per * columns

// How long ago in words: to a tenth of a second under a minute, and
// from there in minutes.
export const backSaid = (seconds) => {
  if (seconds < 60) return `${seconds.toFixed(1)} s back`
  const whole = Math.round(seconds)
  return `${Math.floor(whole / 60)} min ${whole % 60} s back`
}

// A picture that stands still, gone closer to by `by` steps, or away
// from where it is less than none: the moment that is `back` columns
// from its right edge stays under the pointer. `end` is how many slots
// back that edge is, `close` which of `CLOSER` it is looked at through,
// or null for as long as was chosen, and `kept` how many slots there
// are. All of it is wider than the widest of these.
export const goCloser = ({ close, end, back }, shape, by, kept) => {
  const from = close ?? (shape.all
    ? CLOSER.length
    : CLOSER.findIndex(({ seconds }) => seconds === shape.seconds))
  const to = clamp(from - by, 0, CLOSER.length - 1)
  if (to === from || (shape.all && by < 0)) return { close, end, back }
  const next = CLOSER[to]
  const ago = end + back * shape.per
  const at = clamp(Math.floor(back / shape.columns * next.columns), 0,
    next.columns - 1)
  const edge = clamp(ago - at * next.per, 0, Math.max(0, kept - slotsIn(next)))
  return {
    close: to,
    end: edge,
    back: clamp(Math.floor((ago - edge) / next.per), 0, next.columns - 1)
  }
}

// The moment `far` columns further back, or on where it is less than
// none. Past the edge the picture goes along with it, as far as there
// is any: all of it has nowhere to go.
export const goAlong = ({ end, back, ...rest }, shape, far, kept) => {
  const want = back + far
  const at = clamp(want, 0, shape.columns - 1)
  if (shape.all) return { ...rest, end, back: at }
  const most = Math.max(0, kept - slotsIn(shape))
  return {
    ...rest, end: clamp(end + (want - at) * shape.per, 0, most), back: at
  }
}

// What the foot says of a picture that is not of both levels.
const DRAWN = {
  In: 'Solid: what comes in. Dashed: its mark.',
  Out: 'Solid: what goes on. Dashed: its mark.',
  Taken: 'Solid: what was taken, from what comes in to what goes on.'
}
export const drawnSaid = (shown, words) => DRAWN[shown] ?? words

// ---- the DOM

export const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// Words on the glass at `x`, or ending there with `right`; how wide
// they came out.
export const wordsAt = (pen, words, x, y, opts = {}) => {
  const { ctx } = pen
  ctx.font = `${opts.weight ?? 400} ${opts.size ?? 12}px ${fontOf()}`
  ctx.fillStyle = opts.color ?? pen.soft
  const width = ctx.measureText(words).width
  ctx.fillText(words, opts.right ? x - width : x, y)
  return width
}

// A line of words across the foot of the glass: smaller within reason
// where it is narrow, never past it. While a moment is read it is that
// which is said there, each of its four parts at a place and a size of
// its own, so that going from one moment to the next moves none of them.
const PARTS = [0, 0.32, 0.53, 0.75, 1]
export const footWords = (pen, said) => {
  const { ctx, height } = pen
  const words = pen.lanes?.some(({ count }) => count)
    ? drawnSaid(pen.shown, said)
    : said
  const width = pen.footRoom ?? pen.width
  const read = pen.reading?.()
  ctx.textBaseline = 'alphabetic'
  if (read) {
    ctx.fillStyle = pen.ink
    ctx.font = `${clamp(width / 32, 9, 11)}px ${fontOf()}`
    read.forEach((part, i) => ctx.fillText(part, PARTS[i] * width,
      height - 2, (PARTS[i + 1] - PARTS[i]) * width - 6))
    return
  }
  ctx.fillStyle = pen.soft
  let size = 11
  ctx.font = `${size}px ${fontOf()}`
  while (size > 9 && ctx.measureText(words).width > width) {
    size -= 0.5
    ctx.font = `${size}px ${fontOf()}`
  }
  ctx.fillText(words, 0, height - 2, width)
}

// A meter's past as the picture's columns: in a `limitPicture` by the
// clock and as long as was chosen, in any other the last few seconds.
const pastOf = (pen, meter) => pen.past?.(meter) ?? pen.trail(meter)
const columnsIn = (pen) => pen.columns ?? TRAIL
// How close it is looked at: a lane is this many times fewer dB tall.
const zoomIn = (pen) => pen.zoom ?? 1

// Where a lane's words stand over it.
const OVER_LANE = 16

// Tells a `limitPicture` that a lane is there to be read: `says(i)` is
// its column `i` in words, oldest first, a part to a thing and three
// at most.
export const laneRead = (pen, name, { top, bottom }, count, says) =>
  pen.lanes?.push({ name, top: top - OVER_LANE, bottom, count, says })

// A level over the last seconds against a mark, in a box: as it came
// in, dim, and as it went on, solid in front of it, with the mark
// dashed. What was taken off is purple while `taking`, and the mark is
// while `marking`. With a `name` it can be read at a moment, `took`
// being what was taken in each column, in dB, where that is known
// better than by the one level less the other.
export const levelLane = (pen, box, opts) => {
  const { came, went, mark, taking, marking, name, took } = opts
  const { ctx } = pen
  if (name) {
    laneRead(pen, name, box, came.length, (i) =>
      momentSaid({ came: came[i], went: went[i], took: took?.[i] }))
  }
  const [top, base] = [box.top, box.bottom]
  const [above, under] = [OVER_DB, UNDER_DB].map((db) => db / zoomIn(pen))
  const y = (db) => {
    const over = Math.min(above, Math.max(-under, db - mark))
    return top + (above - over) / (above + under) * (base - top)
  }
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(base) + 0.5)
  ctx.lineTo(box.right, Math.round(base) + 0.5)
  ctx.stroke()

  const step = (box.right - box.left) / columnsIn(pen)
  const wide = Math.max(1.5, step * 0.66)
  const alone = { In: came, Out: went }[pen.shown]
  came.forEach((c, i) => {
    const x = box.right - (came.length - i) * step
    if (alone) {
      if (!(alone[i] > 0)) return
      ctx.fillStyle = pen.ink
      ctx.fillRect(x, y(dbOf(alone[i])), wide, base - y(dbOf(alone[i])))
      return
    }
    if (!(c > 0)) return
    const into = dbOf(c)
    const out = went[i] > 0 ? dbOf(went[i]) : into
    if (pen.shown === 'Taken') {
      ctx.fillStyle = taking ? pen.accent : pen.ink
      if (into - out > 0.05) {
        ctx.fillRect(x, y(into), wide, Math.max(1, y(out) - y(into)))
      }
      return
    }
    ctx.globalAlpha = 0.45
    ctx.fillStyle = pen.soft
    ctx.fillRect(x, y(into), wide, base - y(into))
    ctx.globalAlpha = 1
    ctx.fillStyle = pen.ink
    ctx.fillRect(x, y(out), wide, base - y(out))
    if (taking && into - out > 0.1) {
      ctx.fillStyle = pen.accent
      ctx.fillRect(x, y(into), wide, y(out) - y(into))
    }
  })

  ctx.strokeStyle = marking ? pen.accent : pen.soft
  ctx.setLineDash([3, 3])
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(y(mark)) + 0.5)
  ctx.lineTo(box.right, Math.round(y(mark)) + 0.5)
  ctx.stroke()
  ctx.setLineDash([])
}

// Whether what a band takes is what a person holding `touched` is after:
// every band's for how far they are ridden, and one's for its own time.
const isTaking = (touched, key) =>
  ['ride', 'together', `pace_${key}`].includes(touched)

// What the purple is while one of those is held, or nothing.
export const takingSaid = (touched) => {
  if (['ride', 'together'].includes(touched)) {
    return 'Purple: what is taken off each band.'
  }
  const own = RIDDEN.find(({ key }) => touched === `pace_${key}`)
  return own ? `Purple: what is taken off ${own.name}.` : null
}

// One ridden band's lane (`kit_dsp::BandRide`): its name, where it
// reaches and how hard it is pushed, where it now sits in the balance,
// and its level against its mark.
export const rideLane = (ui, pen, band, box, playing) => {
  const { key, name, push } = RIDDEN[band]
  const touched = pen.touched
  pen.ctx.textBaseline = 'alphabetic'
  const after = wordsAt(pen, name, box.left, box.top + 12,
    { weight: 500, color: pen.ink })
  const said = bandSaid(band, {
    lowTo: ui.p.low_to.plain,
    middleTo: ui.p.middle_to.plain,
    push: ui.p[push].plain
  })
  wordsAt(pen, said, box.left + after + 8, box.top + 12)
  if (playing) {
    wordsAt(pen, leanSaid(leanOf(ui.m[`lean_${key}`].value)), box.right,
      box.top + 12, {
        right: true, color: touched === 'hold' ? pen.accent : pen.soft
      })
  }
  levelLane(pen, { ...box, top: box.top + OVER_LANE }, {
    name,
    came: playing ? pastOf(pen, ui.m[`${key}_in`]) : [],
    went: playing ? pastOf(pen, ui.m[`${key}_out`]) : [],
    mark: ui.p.output.plain - ui.p[push].plain,
    taking: isTaking(touched, key),
    marking: touched === push || touched === 'output'
  })
}

// What a ceiling took, hanging from its line over the last seconds:
// `taken` is the meter's columns, `span` how many dB the box is tall.
// The most a `limitPicture` has kept is a thin line across it, at its
// foot where it is more than fits. With a `name` it can be read at a
// moment, `came` and `went` being the levels to say with it. Put away in
// Settings the line and the reading stay, and nothing hangs.
export const takenHang = (pen, box, taken, opts) => {
  const { held, span = TAKEN_DB, name, came = [], went = [] } = opts
  const { ctx } = pen
  if (name) {
    laneRead(pen, name, box, taken.length, (i) => momentSaid({
      came: came[i], went: went[i], took: tookOf(taken[i])
    }))
  }
  const deep = (db) =>
    Math.min(1, db * zoomIn(pen) / span) * (box.bottom - box.top - 1)
  ctx.strokeStyle = held ? pen.accent : pen.ink
  ctx.lineWidth = 1.5
  ctx.beginPath()
  ctx.moveTo(box.left, box.top)
  ctx.lineTo(box.right, box.top)
  ctx.stroke()
  if (pen.taken === false) return
  const step = (box.right - box.left) / columnsIn(pen)
  const wide = Math.max(1.5, step * 0.66)
  ctx.fillStyle = pen.ink
  taken.forEach((f, i) => {
    const took = tookOf(f)
    if (!(took > 0.05)) return
    const x = box.right - (taken.length - i) * step
    ctx.fillRect(x, box.top + 1, wide, deep(took))
  })
  if (!(pen.most > 0.05)) return
  const y = Math.round(box.top + 1 + deep(pen.most)) - 0.5
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(box.left, y)
  ctx.lineTo(box.right, y)
  ctx.stroke()
}

// ---- the picture they are drawn in

// Something small to press on the glass. Enter and Space are its own,
// whatever the host does with them, and the foot of the sheet says what
// it is while it is pointed at or has the keyboard.
const pressed = (ui, kind, run, hint) => {
  const el = h(`button.${kind}`, {
    type: 'button',
    onclick: run,
    onkeydown: (event) => {
      if (event.key !== 'Enter' && event.key !== ' ') return
      event.preventDefault()
      event.stopPropagation()
      if (!event.repeat) run()
    }
  })
  ;['pointerenter', 'focus'].forEach((name) =>
    el.addEventListener(name, () => ui.hint(...hint)))
  ;['pointerleave', 'blur'].forEach((name) =>
    el.addEventListener(name, () => ui.hint()))
  return helped(el, ...hint)
}

// How long the picture is, as three words on the glass.
const lengthPick = (ui) => {
  const options = LENGTHS.map((length) => {
    const el = pressed(ui, 'kit-limit-length', () => ui.past.pick(length),
      length === ALL_PAST
        ? ['Length', 'All there has been since the editor opened and up to ' +
          'two minutes before, closer together each time it fills. Where ' +
          'the sound stopped is one gap.']
        : ['Length', 'How long the picture is, from its left edge to now. ' +
          'Point at it and turn the wheel to go closer or further. It ' +
          'changes nothing in the sound, and is kept for every editor ' +
          'that has it.'])
    el.textContent = length
    return el
  })
  const show = () => options.forEach((el, i) =>
    el.setAttribute('aria-pressed', LENGTHS[i] === ui.past.now()))
  window.addEventListener('kit-past', show)
  show()
  return h('div.kit-limit-lengths', {
    role: 'group', 'aria-label': 'How the picture is looked at'
  }, options)
}

// How close it is looked at, as one word that goes on to the next.
const zoomPick = (ui, changed) => {
  const { all, now, pick } = ui.zoom
  const el = pressed(ui, 'kit-limit-zoom', () =>
    pick(all[(all.indexOf(now()) + 1) % all.length]),
  ['Zoom', 'How close the levels are looked at: at 2x a lane is half as ' +
    'many dB tall, at 4x a quarter. It changes nothing in the sound, and ' +
    'is kept for every editor that has it.'])
  const show = () => {
    el.textContent = now()
    el.setAttribute('aria-label', `Zoom, ${now()}`)
    changed()
  }
  window.addEventListener('kit-choices', show)
  el.addEventListener('click', show)
  el.textContent = now()
  el.setAttribute('aria-label', `Zoom, ${now()}`)
  return el
}

// The most that was taken since the editor opened or since it was last
// pressed, as words that start it again. It stands where the lane it
// belongs to puts it.
const mostKept = (ui, taken, changed) => {
  let most = 0
  let after = ''
  const said = (db) => `${db.toFixed(1)} dB ${after}`
  const el = pressed(ui, 'kit-limit-most', () => {
    most = 0
    show()
    changed()
  }, ['The most taken', 'The most that was taken at any moment since the ' +
    'editor opened. Press it to start again.'])
  const show = () => {
    el.textContent = said(most)
    el.setAttribute('aria-label',
      `The most taken: ${most.toFixed(1)} dB. Start again`)
  }
  ui.store.on(({ peaks }, prev) => {
    if (peaks === prev.peaks || !prev.ready) return
    const took = taken((meter) => peaks[meter.index] ?? 0)
    if (!(took > most)) return
    most = took
    show()
  })
  show()
  el.hidden = true
  return {
    el,
    now: () => most,
    // At `x`, on the line of words at `y`; how wide it may ever be, so
    // what stands after it never moves.
    at: (pen, x, y, words) => {
      if (words !== after) {
        after = words
        show()
      }
      el.hidden = false
      el.style.left = `${x}px`
      el.style.top = `${y - 12}px`
      pen.ctx.font = `400 12px ${fontOf()}`
      return pen.ctx.measureText(said(20)).width
    }
  }
}

// The moment being read, marked down every lane and over none of the
// words above them. What is under the line is cleared either side of
// it, so it shows on a column as well.
const momentLine = (pen, lanes, back) => {
  const step = pen.width / pen.columns
  const x = pen.width - (back + 1) * step + Math.max(1.5, step * 0.66) / 2
  const at = clamp(Math.round(x), 1, pen.width - 2)
  pen.ctx.fillStyle = pen.ink
  lanes.forEach(({ top, bottom }) => {
    const [from, tall] = [top + OVER_LANE, bottom - top - OVER_LANE]
    pen.ctx.clearRect(at - 1, from, 3, tall)
    pen.ctx.fillRect(at, from, 1, tall)
  })
}

// A limiter's picture. `draw(pen)` draws it as in `picture`, and its
// pen has more. `pen.past(meter)` is that meter over the length that
// was chosen or gone closer to, as `pen.columns` columns with the newest last, each the
// highest in it, or the least with `{ least: true }`; in place of a
// meter it takes `(at) => number`, worked out for each slot from
// `at(meter)`. `pen.zoom` is how many times closer the levels are to be
// drawn, as the lanes here are. `pen.most` is the most that was taken, in dB, by
// `opts.taken(at)`, and `pen.mostAt(x, y, words)` puts it on the glass
// with `words` after it and gives back how much room it wants. Lanes
// that are given a `name` are read by pointing: the picture stands
// still for as long as it is pointed at, and `footWords`, which is
// called last, says the moment. While it stands the wheel goes closer
// to that moment, down to a second, or further from it, up to two
// minutes, and with Shift along. The arrow keys and plus and minus do
// the same from the keyboard. `pen.shown` is which of the levels are
// drawn, as was chosen in Settings, and `pen.taken` and `pen.loud`
// whether what hangs from the ceiling is, and the loudness of a picture
// that has it (`opts.loud`), whose room the rest takes when it is away.
export const limitPicture = (ui, draw, opts) => {
  // The moment being read: the past as it stood when it was first
  // pointed at, how many columns back, and which lane, by where the
  // pointer is or by its number. Null while nothing is read.
  let read = null
  let lanes = []
  ui.shown.used = true
  ui.shown.hasLoud = Boolean(opts.loud)
  ui.past.scored((levels) => opts.taken((meter) => levels[meter.index] ?? 0))
  const most = mostKept(ui, opts.taken, () => pic.refresh())
  const lengths = lengthPick(ui)
  lengths.prepend(zoomPick(ui, () => pic.refresh()))

  const laneNow = () => read.lane ?? laneAt(lanes, read.y)
  // What it is looked at through: as long as was chosen, all there is,
  // or what was gone closer to while it stands.
  const shapeNow = () => {
    if (read && read.close !== null) return CLOSER[read.close]
    if (ui.past.now() !== ALL_PAST) return pastShape(ui.past.now())
    const { per } = read?.whole ?? ui.past.whole()
    return { all: true, per, columns: WHOLE, seconds: per * WHOLE / HERTZ }
  }
  const keptNow = () => (read?.past ?? ui.past.all()).slots.length
  const agoOf = ({ per }) => (read.end + read.back * per) / HERTZ
  const momentNow = (shape) => {
    // With nothing drawn there is no moment to read.
    if (!read || !lanes.some(({ count }) => count)) return null
    const { name, count, says } = lanes[laneNow()]
    const i = count - 1 - read.back
    return [`${name}, ${backSaid(agoOf(shape))}`,
      ...(i < 0 ? ['nothing heard'] : says(i))]
  }

  const paint = (pen) => {
    const shape = shapeNow()
    const past = pastTo(read?.past ?? ui.past.all(), read?.end ?? 0)
    const whole = read?.whole ?? ui.past.whole()
    lanes = []
    let placed = false
    let said = null
    draw({
      ...pen,
      columns: shape.columns,
      zoom: parseFloat(ui.zoom.now()),
      shown: ui.shown.now(),
      taken: ui.shown.taken(),
      loud: ui.shown.loud(),
      lanes,
      most: most.now(),
      footRoom: pen.width - lengths.offsetWidth - 14,
      past: (what, { least = false } = {}) => {
        const alone = typeof what !== 'function'
        const of = (slot) => {
          const at = (meter) => slot[meter.index] ?? 0
          return alone ? at(what) : what(at)
        }
        const pick = least ? Math.min : Math.max
        return shape.all
          ? wholeOf(whole, of, pick, alone)
          : columnsOf(past, shape, of, pick)
      },
      mostAt: (x, y, words = 'at most') => {
        placed = true
        return most.at(pen, x, y, words)
      },
      reading: () => {
        said = momentNow(shape)
        return said
      }
    })
    if (!placed) most.el.hidden = true
    if (said) {
      momentLine({ ...pen, columns: shape.columns }, lanes, read.back)
    }
    moment.setAttribute('aria-valuemax',
      ((read?.end ?? 0) / HERTZ + shape.seconds).toFixed(1))
    moment.setAttribute('aria-valuenow',
      said ? agoOf(shape).toFixed(1) : 0)
    moment.setAttribute('aria-valuetext', said?.join(', ') ?? 'now')
  }

  const pic = picture(ui, paint, opts)
  const reads = (next) => {
    read = {
      past: ui.past.all(),
      whole: ui.past.whole(),
      close: null,
      end: 0,
      ...read,
      lane: undefined,
      y: undefined,
      ...next
    }
    pic.refresh()
  }
  const letGo = () => {
    if (!read) return
    read = null
    pic.refresh()
  }

  // From the keyboard: left and right through the moments, up and down
  // through the lanes. It lies over the picture and lets the pointer
  // through, since a button or a slider inside a picture is not read.
  const moment = h('div.kit-limit-moment', {
    role: 'slider',
    tabindex: 0,
    'aria-label': 'A moment of the picture, in seconds back from its end',
    'aria-valuemin': 0
  })
  helped(moment, 'A moment', 'Point at the picture to read it there. The ' +
    'arrow keys go through the moments and the lanes, and the wheel goes ' +
    'closer.')
  moment.addEventListener('keydown', (event) => {
    const shape = shapeNow()
    const { columns } = shape
    const far = event.shiftKey ? 10 : 1
    const across = {
      ArrowLeft: (at) => goAlong(at, shape, far, keptNow()),
      ArrowRight: (at) => goAlong(at, shape, -far, keptNow()),
      Home: (at) => ({ ...at, back: columns - 1 }),
      End: (at) => ({ ...at, back: 0 })
    }[event.key]
    const closer = { '+': 1, '=': 1, '-': -1, _: -1 }[event.key]
    const down = { ArrowUp: -1, ArrowDown: 1 }[event.key]
    // Escape goes back to now, and only that: the next one hands the
    // keyboard to the host.
    if (event.key === 'Escape' && read) letGo()
    else if (across || down || closer) {
      const lane = read ? laneNow() + (down ?? 0) : 0
      const start = { back: event.key === 'Home' ? columns - 1 : 0 }
      const { close, end, back } = read ?? { close: null, end: 0 }
      const at = { close, end, back }
      const moved = across && read ? across(at) : read ? {} : start
      reads({
        ...moved,
        ...(closer
          ? goCloser({ ...at, back: back ?? 0 }, shape, closer, keptNow())
          : {}),
        lane: clamp(lane, 0, Math.max(0, lanes.length - 1))
      })
    } else return
    event.preventDefault()
    event.stopPropagation()
  })
  moment.addEventListener('focus', () => ui.hint('A moment of the picture',
    'Left and right go through it, Shift by ten, up and down from lane to ' +
    'lane, plus and minus closer and further. Escape goes back to now.'))
  moment.addEventListener('blur', () => { ui.hint(); letGo() })

  const el = h('div.kit-limit', {}, pic, moment, most.el, lengths)
  el.addEventListener('pointermove', (event) => {
    // Dragging the picture moves a setting, which is watched as it
    // plays, and what is pressed on the glass is not a moment of it.
    if (event.buttons || event.target.closest('button')) return letGo()
    const box = pic.getBoundingClientRect()
    if (!box.width || !box.height) return
    reads({
      back: columnAt(event.clientX - box.left, box.width, shapeNow().columns),
      y: (event.clientY - box.top) / box.height * pic.clientHeight
    })
  })
  // Closer to the moment that is pointed at or further from it, and
  // with Shift, or a wheel that goes across, along.
  el.addEventListener('wheel', (event) => {
    if (event.buttons || event.target.closest('button')) return
    event.preventDefault()
    if (!read) return
    const { close, end, back, y, lane } = read
    const along = event.shiftKey ||
      Math.abs(event.deltaX) > Math.abs(event.deltaY)
    const by = Math.sign(event.deltaY || event.deltaX)
    if (!by) return
    const shape = shapeNow()
    if (!along) {
      const at = goCloser({ close, end, back }, shape, -by, keptNow())
      return reads({ y, lane, ...at })
    }
    if (shape.all) return
    const most = Math.max(0, keptNow() - slotsIn(shape))
    const far = by * slotsIn(shape) / 10
    reads({ y, lane, end: clamp(end + far, 0, most) })
  }, { passive: false })
  el.addEventListener('pointerdown', letGo)
  el.addEventListener('pointerleave', letGo)
  window.addEventListener('kit-past', () => { letGo(); pic.refresh() })
  return el
}

// How the ceiling is held, in words that end at `x`: playing, and the
// file, in yellow where it is not what is heard. How wide it came out.
export const waySaidAt = (ui, pen, before, x, y, tone) => {
  const way = heldNow(ui.p)
  const news = !way.follows && way.file !== way.playing
  const last = wordsAt(pen, `file ${DEPTHS[way.file]}`, x, y,
    { right: true, color: news ? NEWS : tone })
  return last + wordsAt(pen, `${before}playing ${DEPTHS[way.playing]}, `,
    x - last, y, { right: true, color: tone })
}

// A line of four notches for one of the two ways, from the kit's
// choice, with its name over it and its cost and its lever under it.
const wayOf = (ui, name, handle, which, costs) => {
  const p = ui.p
  const [full, short] = [h('span.kit-way-full'), h('span.kit-way-short')]
  const cost = h('p.kit-way-cost', {}, full, short)
  const levers = {
    ahead: h('div.kit-way-lever', {}, control(p.ahead, { ui })),
    tones: h('div.kit-way-lever', {}, control(p.tones, { ui }))
  }
  const under = h('div.kit-way-under')
  const el = h('div.kit-way', {},
    h('span.kit-way-name', {}, name), choice(handle, { ui }), cost, under)
  const show = () => {
    const way = heldNow(p)
    const said = costSaid(way, costs)
    ;[full.textContent, short.textContent] = said[which]
    cost.toggleAttribute('data-news', which === 'file' && said.news)
    el.toggleAttribute('data-follows', which === 'file' && way.follows)
    const lever = levers[leversOf(way)[which]]
    if (under.firstChild !== (lever ?? null)) {
      under.replaceChildren(...(lever ? [lever] : []))
    }
  }
  ;[p.playing, p.follow, p.file].forEach((each) => each.on(show))
  show()
  return el
}

// The file's line shows what a file will be: what is played while it
// follows. Choosing on it gives the file a way of its own.
const fileShown = (p) => {
  const shown = Object.create(p.file, {
    value: {
      get: () => (p.follow.plain > 0.5 ? p.playing.value : p.file.value)
    }
  })
  return Object.assign(shown, {
    on: (heard) => [p.file, p.playing, p.follow]
      .forEach((each) => each.on(heard)),
    set: (value) => {
      if (p.follow.plain > 0.5) p.follow.set(0)
      p.file.set(value)
    }
  })
}

// The link between the two lines: on, the file is made as heard.
const linkOf = (ui) => {
  const el = toggle(ui.p.follow, { ui })
  el.classList.add('kit-way-link')
  el.querySelector('.kit-switch-thumb')?.replaceWith(
    h('svg', { viewBox: '0 0 34 34', 'aria-hidden': 'true' },
      h('path', {
        d: 'M11 17h12M9 12a5 5 0 0 0 0 10M25 12a5 5 0 0 1 0 10'
      })))
  return el
}

// The two lines and the link between them, for a plugin with the kit's
// four settings of how a ceiling is held: Playing, the link and
// Rendering, in that order. `costs` is as `costSaid` has it.
export const heldWays = (ui, costs) => [
  wayOf(ui, 'Playing', ui.p.playing, 'playing', costs),
  linkOf(ui),
  wayOf(ui, 'Rendering', fileShown(ui.p), 'file', costs)
]

// ---- the broad settings, learned (`kit::aim`)

// The marks by name: how many dB the peaks may stand over the loudest
// three seconds, as `kit::aim::AIMS` has them.
export const AIMS = [
  ['Open', 12, 'As wide as it came in: next to nothing is held'],
  ['Gentle', 10, 'Only the highest peaks are held'],
  ['Even', 8, 'Loud enough beside most records, with its hits whole'],
  ['Loud', 6.5, 'Dense and forward: the hits give a little'],
  ['Slammed', 5, 'As loud as club and rock masters go: the hits give a lot']
]
// It needs this much of a song, in seconds (`kit::aim::LEAST_S`).
const LEARN_LEAST_S = 4

// Where a record leaves Aim, which goes only so far either way.
const markSaid = (open, { lo, hi }) => {
  const db = `${open.toFixed(1)} dB over its loudest three seconds`
  if (open > hi) return `Its peaks stand ${db}, more open than Aim goes.`
  if (open < lo) return `Its peaks stand ${db}, denser than Aim goes.`
  return `Its peaks stand ${db}, and that is the mark now.`
}

// The name of the mark at `db`, or the two it is between.
export const aimNamed = (db) => {
  const at = AIMS.findIndex(([, aim]) => db >= aim)
  if (at === 0) return 'Open'
  if (at < 0) return 'past Slammed'
  return AIMS[at][1] === db
    ? AIMS[at][0]
    : `between ${AIMS[at - 1][0]} and ${AIMS[at][0]}`
}

// What the ways it took are worth, against Input moved alone.
const worthSaid = (less, fronts) => {
  const worth = [
    less > 0 && `${less}% less damage`,
    fronts >= 0.1 && `${fronts.toFixed(1)} dB more of each hit's front`
  ].filter(Boolean)
  return worth.length ? `${worth.join(' and ')} than as it opens.` : ''
}

// What the side says of itself, in words: what it is at, and then what
// it did and why.
export const learnSaid = (state, ceiling, aim, span = { lo: 4, hi: 14 }) => {
  const lufs = (db) => `${db.toFixed(1)} LUFS`
  const about = `${aimNamed(aim)}: ${lufs(ceiling - aim)} at its loudest.`
  const says = {
    nothing: () => `${about} Press Learn and play the loudest part of ` +
      'the song.',
    failed: () => `${state.why}.`,
    mark: () => `${markSaid(state.open, span)} ${about} Put your own song ` +
      'back and press Learn.',
    listening: () => state.secs < LEARN_LEAST_S
      ? `Listening. Play the loudest part of the ${
        state.mark ? 'record' : 'song'}.`
      : state.mark
        ? `Listening to the record, ${Math.floor(state.secs)} s. Press Use it ` +
          'when its loudest part has played.'
        : `Listening, ${Math.floor(state.secs)} s. The loudest yet is ` +
        `${lufs(state.loud)} as it comes in. Press Set it when the loudest ` +
        'part has played.',
    working: () => 'Playing the loudest stretch through it, one way of ' +
      'setting it after another. Some seconds.',
    found: () => {
      const short = state.loud < state.asked - 0.15
      const less = state.plain > 0.05
        ? Math.round(100 * (1 - state.harm / state.plain))
        : 0
      return [
        short
          ? `Stopped at ${lufs(state.loud)}, ${(state.asked - state.loud)
            .toFixed(1)} short: louder does more damage than this mark allows.`
          : `Set for ${lufs(state.loud)} at its loudest.`,
        ...state.says.map((words) => `${words}.`),
        state.says.length
          ? worthSaid(less, state.fronts)
          : 'The settings it opens with did the least damage, so only ' +
            'Input has moved.'
      ].filter(Boolean).join(' ')
    }
  }
  return says[state.is]()
}

// The mark, its names to press, the one button that learns, and what is
// said of it: three to stand on a sheet of their own. What was found is
// put as one step to undo, and from then on only a hand moves it.
export const learner = (ui) => {
  const { aim, output } = ui.p
  let state = { is: 'nothing' }
  // The mark put, as one step to undo.
  const aims = (db) => {
    ui.session.rest()
    const before = aim.value
    const after = normOf(aim.row, clamp(db, aim.row.lo, aim.row.hi))
    if (before === after) return
    ui.session.put(aim.index, after)
    ui.session.record({ batch: [{ index: aim.index, before, after }] })
  }
  const names = AIMS.map(([name, db, about]) => helped(h('button.kit-option', {
    type: 'button',
    onclick: () => aims(db)
  }, name), name, `${about}. The peaks stand ${db} dB over the loudest ` +
    'three seconds'))
  const go = h('button.kit-option.kit-learn-go', {
    type: 'button',
    onclick: () => tellSide({
      learn: state.is === 'listening'
        ? 'enough'
        : state.is === 'working' ? 'stop' : 'start'
    })
  })
  helped(go, 'Learn', 'Listens while the song plays and sets how hard it is ' +
    'pushed and how it is held, once, for the mark. It plays what it heard ' +
    'through itself each way it might be set, all as loud, and takes the one ' +
    'that did the least damage. Undo puts it all back')
  const from = helped(h('button.kit-option', {
    type: 'button', onclick: () => tellSide({ learn: 'mark' })
  }, 'From a record'), 'From a record', 'Takes the mark from a record you ' +
    'like: play it through here, and Aim is set to how far its peaks stand ' +
    'over its loudest three seconds. How loud you play it makes no odds')
  const quit = helped(h('button.kit-option', {
    type: 'button', onclick: () => tellSide({ learn: 'stop' })
  }, 'Stop'), 'Stop', 'Stops listening, and leaves every setting as it is')
  const said = h('p.kit-learn-said', { 'aria-live': 'polite' })
  const show = () => {
    names.forEach((el, i) => el.setAttribute('aria-pressed',
      String(Math.abs(aim.plain - AIMS[i][1]) < 0.01)))
    const { is } = state
    go.textContent = is === 'listening'
      ? state.mark ? 'Use it' : 'Set it'
      : is === 'working' ? 'Stop' : is === 'found' ? 'Learn again' : 'Learn'
    go.disabled = is === 'listening' && state.secs < LEARN_LEAST_S
    go.setAttribute('aria-pressed', String(is === 'listening'))
    quit.hidden = is !== 'listening'
    from.hidden = ['listening', 'working'].includes(is)
    said.textContent = learnSaid(state, output.plain, aim.plain, aim.row)
  }
  onSide((told) => {
    if (!told?.learn) return
    state = told.learn
    if (state.is === 'mark') aims(state.open)
    if (state.is === 'found') {
      const values = [...ui.store.get().values]
      state.sets.forEach(([index, norm]) => { values[index] = norm })
      ui.session.apply(values)
    }
    show()
  })
  aim.on(show)
  output.on(show)
  show()
  tellSide({ learn: 'how' })
  return [
    control(aim, { ui }),
    h('div.kit-learn', {},
      h('div.kit-learn-row', {},
        h('div.kit-options', { role: 'group', 'aria-label': 'Aim' }, names),
        go, from, quit),
      said)
  ]
}
