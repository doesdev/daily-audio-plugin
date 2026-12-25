// The parts of a limiter's page that more than one plugin is made of:
// how a ceiling is held and what that costs, in words and as two lines
// of notches; three bands ridden down, a lane each; and what a ceiling
// took. A plugin asks for them by name, as it does for kit.js.

import { control, choice, toggle, h, TRAIL } from './kit.js'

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
// where it is narrow, never past it.
export const footWords = (pen, words) => {
  const { ctx, width, height } = pen
  ctx.fillStyle = pen.soft
  ctx.textBaseline = 'alphabetic'
  let size = 11
  ctx.font = `${size}px ${fontOf()}`
  while (size > 9 && ctx.measureText(words).width > width) {
    size -= 0.5
    ctx.font = `${size}px ${fontOf()}`
  }
  ctx.fillText(words, 0, height - 2, width)
}

// A level over the last four seconds against a mark, in a box: as it
// came in, dim, and as it went on, solid in front of it, with the mark
// dashed. What was taken off is purple while `taking`, and the mark is
// while `marking`.
export const levelLane = (pen, box, { came, went, mark, taking, marking }) => {
  const { ctx } = pen
  const [top, base] = [box.top, box.bottom]
  const y = (db) => {
    const over = Math.min(OVER_DB, Math.max(-UNDER_DB, db - mark))
    return top + (OVER_DB - over) / (OVER_DB + UNDER_DB) * (base - top)
  }
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(base) + 0.5)
  ctx.lineTo(box.right, Math.round(base) + 0.5)
  ctx.stroke()

  const step = (box.right - box.left) / TRAIL
  const wide = Math.max(1.5, step * 0.66)
  came.forEach((c, i) => {
    if (!(c > 0)) return
    const x = box.right - (came.length - i) * step
    const into = dbOf(c)
    const out = went[i] > 0 ? dbOf(went[i]) : into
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
  levelLane(pen, { ...box, top: box.top + 16 }, {
    came: playing ? pen.trail(ui.m[`${key}_in`]) : [],
    went: playing ? pen.trail(ui.m[`${key}_out`]) : [],
    mark: ui.p.output.plain - ui.p[push].plain,
    taking: touched === 'ride',
    marking: touched === push || touched === 'output'
  })
}

// What a ceiling took, hanging from its line over the last four
// seconds: `taken` is the meter's readings, `span` how many dB the box
// is tall.
export const takenHang = (pen, box, taken, { held, span = TAKEN_DB }) => {
  const { ctx } = pen
  ctx.strokeStyle = held ? pen.accent : pen.ink
  ctx.lineWidth = 1.5
  ctx.beginPath()
  ctx.moveTo(box.left, box.top)
  ctx.lineTo(box.right, box.top)
  ctx.stroke()
  const step = (box.right - box.left) / TRAIL
  const wide = Math.max(1.5, step * 0.66)
  ctx.fillStyle = pen.ink
  taken.forEach((f, i) => {
    const took = -dbOf(f)
    if (!(took > 0.05)) return
    const x = box.right - (taken.length - i) * step
    const tall = Math.min(1, took / span) * (box.bottom - box.top - 1)
    ctx.fillRect(x, box.top + 1, wide, tall)
  })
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
