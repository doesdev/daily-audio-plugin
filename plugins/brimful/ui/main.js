// Brimful's editor. The glass shows what only this limiter does: the
// sound in three bands, each as it came in, dim, and as it went on,
// solid, over the last four seconds, with the mark its gain rides it
// towards dashed across it; where each band now sits in the balance
// against where it came in, in words beside it; and under them what
// the ceiling took. Under the ceiling, how loud what goes out is: now
// as a thin line and over three seconds as a solid one, across the same
// four seconds, with the target dashed, and in words the integrated
// loudness against the target, its range and the true peak. Taking
// hold of Ride turns what it takes off purple; a push or the ceiling
// turns the marks purple; Hold turns the words on the balance purple;
// the target turns its line and its words purple, and dither the
// ceiling's words. The ceiling's words also say how it is held, playing
// and in a file, whatever tab is open: the file's in yellow where it
// is not what is heard.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, groups,
  choice, control, menu, toggle, foot, h, TRAIL
} from './kit/kit.js'
import { DEPTHS, heldOf, costSaid, leversOf } from './held.js'

// The lowest a meter's fraction stands for, in dB (kit::level).
const FLOOR_DB = -60
// How far either way a lean is told (`LEAN_DB` in src/lib.rs).
const LEAN_DB = 12
// A lane runs from this far over its mark to this far under it.
const OVER_DB = 9
const UNDER_DB = 15
// The ceiling's strip shows this much taken at its foot.
const TAKEN_DB = 6
// What the loudness readings are sent across, as src/lib.rs sends
// them: loudness in LUFS, its range in loudness units, true peak in dB.
const LOUDNESS_SPAN = [-70, 5]
const RANGE_SPAN = [0, 30]
const PEAK_SPAN = [-60, 6]
// The loudness lane runs from this far under the target to this far
// over it, in loudness units: a master is mostly over its target.
const UNDER_LU = 4
const OVER_LU = 8

const BANDS = [
  { key: 'low', name: 'Low', push: 'push_low' },
  { key: 'middle', name: 'Middle', push: 'push_middle' },
  { key: 'top', name: 'Top', push: 'push_top' }
]

// News on the glass, which is dark in both themes.
const NEWS = '#F2C94B'

const heldNow = (p) =>
  heldOf(p.playing.plain, p.follow.plain > 0.5, p.file.plain)

const dbOf = (fraction) => FLOOR_DB + fraction * -FLOOR_DB
const leanOf = (fraction) => fraction * 2 * LEAN_DB - LEAN_DB

// A share of a span back as its reading; nought is nothing at all.
export const readingOf = (share, [from, to]) =>
  share > 0 ? from + share * (to - from) : null

// A target as it is set: whole, or to the half.
const aim = (target) =>
  Number.isInteger(target) ? `${target}` : target.toFixed(1)

// The integrated loudness against the target, in words.
export const against = (integrated, target) => {
  const off = integrated - target
  if (Math.abs(off) < 0.05) return `on ${aim(target)}`
  return `${Math.abs(off).toFixed(1)} ${off > 0 ? 'over' : 'under'} ` +
    aim(target)
}

// The loudness lane's words on the right, longest first: a reader
// takes the longest that fits.
export const loudSaid = ({ integrated, range, peak }, target) => {
  if (integrated === null) return ['Nothing counted yet']
  const said = `${integrated.toFixed(1)} integrated, ` +
    `${against(integrated, target)}, range ${(range ?? 0).toFixed(1)} LU`
  return peak === null
    ? [said, `${integrated.toFixed(1)} integrated`]
    : [`${said}, true peak ${peak.toFixed(1)}`, said,
        `${integrated.toFixed(1)} integrated`]
}

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const hertz = (hz) => hz >= 1000
  ? `${(hz / 1000).toFixed(hz % 1000 ? 1 : 0)} kHz`
  : `${Math.round(hz)} Hz`

const pushed = (db) => db === 0
  ? 'not pushed'
  : `${db > 0 ? 'pushed' : 'pulled'} ${Math.abs(db).toFixed(1)} dB`

// What a band reads as on its left: where it reaches, and its push.
const readsOf = (ui, band) => {
  const p = (key) => ui.p[key].plain
  const where = [
    `to ${hertz(p('low_to'))}`,
    `to ${hertz(p('middle_to'))}`,
    `from ${hertz(p('middle_to'))}`
  ][band]
  return `${where}, ${pushed(p(BANDS[band].push))}`
}

// Where a band sits in the balance against where it came in, in words.
const leanSaid = (db) => {
  const size = Math.abs(db)
  if (size < 0.05) return 'in its place'
  return `${size.toFixed(1)} dB ${db < 0 ? 'lower' : 'higher'} in the balance`
}

const text = (pen, words, x, y, opts = {}) => {
  const { ctx } = pen
  ctx.font = `${opts.weight ?? 400} 12px ${fontOf()}`
  ctx.fillStyle = opts.color ?? pen.soft
  const width = ctx.measureText(words).width
  ctx.fillText(words, opts.right ? x - width : x, y)
  return width
}

const lane = (ui, pen, band, box, playing) => {
  const { ctx } = pen
  const touched = pen.touched
  const { key, name, push } = BANDS[band]
  const leaning = touched === 'hold'
  const marking = touched === push || touched === 'output'
  const riding = touched === 'ride'
  ctx.textBaseline = 'alphabetic'
  const after = text(pen, name, box.left, box.top + 12,
    { weight: 500, color: pen.ink })
  text(pen, readsOf(ui, band), box.left + after + 8, box.top + 12)
  const lean = leanOf(ui.m[`lean_${key}`].value)
  if (playing) {
    text(pen, leanSaid(lean), box.right, box.top + 12,
      { right: true, color: leaning ? pen.accent : pen.soft })
  }

  const top = box.top + 16
  const base = box.bottom
  const mark = ui.p.output.plain - ui.p[push].plain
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

  if (playing) {
    const came = pen.trail(ui.m[`${key}_in`])
    const went = pen.trail(ui.m[`${key}_out`])
    const step = (box.right - box.left) / TRAIL
    const wide = Math.max(1.5, step * 0.66)
    came.forEach((c, i) => {
      if (!(c > 0)) return
      const x = box.right - (came.length - i) * step
      const into = dbOf(c)
      const out = went[i] > 0 ? dbOf(went[i]) : into
      // As it came: dim, behind.
      ctx.globalAlpha = 0.45
      ctx.fillStyle = pen.soft
      ctx.fillRect(x, y(into), wide, base - y(into))
      ctx.globalAlpha = 1
      // As it went on: solid, in front.
      ctx.fillStyle = pen.ink
      ctx.fillRect(x, y(out), wide, base - y(out))
      // What Ride takes, while it is held.
      if (riding && into - out > 0.1) {
        ctx.fillStyle = pen.accent
        ctx.fillRect(x, y(into), wide, y(out) - y(into))
      }
    })
  }

  // The mark, dashed.
  ctx.strokeStyle = marking ? pen.accent : pen.soft
  ctx.setLineDash([3, 3])
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(y(mark)) + 0.5)
  ctx.lineTo(box.right, Math.round(y(mark)) + 0.5)
  ctx.stroke()
  ctx.setLineDash([])
}

// What the ceiling took, hanging from its line.
const strip = (ui, pen, box, playing) => {
  const { ctx } = pen
  const held = pen.touched === 'output'
  const dithering = ['dither', 'dither_shape'].includes(pen.touched)
  const truePeak = ui.p.true_peak.plain > 0.5
  const bits = ui.p.dither.plain > 0
    ? `, dithered to ${ui.p.dither.row.choices[ui.p.dither.plain]}`
    : ''
  text(pen, 'Ceiling', box.left, box.top + 12, { weight: 500, color: pen.ink })
  const trail = pen.trail(ui.m.taken)
  const now = playing && trail.length ? -dbOf(trail[trail.length - 1]) : 0
  const ceiling = `${ui.p.output.plain.toFixed(1)} dB, ` +
    (truePeak ? 'true peak' : 'by the sample') + bits
  const way = heldNow(ui.p)
  const said = (playing && now > 0.05
    ? `${now.toFixed(1)} dB off now; ${ceiling}`
    : ceiling) + `; playing ${DEPTHS[way.playing]}, `
  // The file's last, in yellow where it is not what is heard.
  const setting = ['playing', 'follow', 'file', 'tones']
    .includes(pen.touched)
  const tone = held || dithering || setting ? pen.accent : pen.soft
  const news = !way.follows && way.file !== way.playing
  const last = text(pen, `file ${DEPTHS[way.file]}`, box.right, box.top + 12,
    { right: true, color: news ? NEWS : tone })
  text(pen, said, box.right - last, box.top + 12,
    { right: true, color: tone })
  const line = box.top + 17
  ctx.strokeStyle = held ? pen.accent : pen.ink
  ctx.lineWidth = 1.5
  ctx.beginPath()
  ctx.moveTo(box.left, line)
  ctx.lineTo(box.right, line)
  ctx.stroke()
  if (!playing) return
  const step = (box.right - box.left) / TRAIL
  const wide = Math.max(1.5, step * 0.66)
  ctx.fillStyle = pen.ink
  trail.forEach((f, i) => {
    const took = -dbOf(f)
    if (!(took > 0.05)) return
    const x = box.right - (trail.length - i) * step
    const tall = Math.min(1, took / TAKEN_DB) * (box.bottom - line - 1)
    ctx.fillRect(x, line + 1, wide, tall)
  })
}

// How loud what goes out is: now, thin, and over three seconds,
// solid, across the same four seconds as the bands, with the target
// dashed; in words, the short term on the left and the integrated
// against the target, the range and the true peak on the right.
const loudLane = (ui, pen, box) => {
  const { ctx } = pen
  const aiming = pen.touched === 'target'
  const target = ui.p.target.plain
  const m = ui.m
  const now = {
    short: readingOf(m.short_term.value, LOUDNESS_SPAN),
    integrated: readingOf(m.integrated.value, LOUDNESS_SPAN),
    range: readingOf(m.range.value, RANGE_SPAN),
    peak: readingOf(m.highest.value, PEAK_SPAN)
  }
  ctx.textBaseline = 'alphabetic'
  const after = text(pen, 'Loudness', box.left, box.top + 12,
    { weight: 500, color: pen.ink })
  const left = now.short === null
    ? 'nothing now'
    : `${now.short.toFixed(1)} short term`
  const used = after + 8 + text(pen, left, box.left + after + 8,
    box.top + 12)
  ctx.font = `400 12px ${fontOf()}`
  const room = box.right - box.left - used - 16
  const right = loudSaid(now, target)
    .find((words) => ctx.measureText(words).width <= room)
  if (right) {
    text(pen, right, box.right, box.top + 12,
      { right: true, color: aiming ? pen.accent : pen.soft })
  }

  const top = box.top + 18
  const base = box.bottom
  const y = (lufs) => {
    const over = Math.min(OVER_LU, Math.max(-UNDER_LU, lufs - target))
    return top + (OVER_LU - over) / (OVER_LU + UNDER_LU) * (base - top)
  }
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(base) + 0.5)
  ctx.lineTo(box.right, Math.round(base) + 0.5)
  ctx.stroke()

  // A trail as a line, broken where there was nothing.
  const step = (box.right - box.left) / TRAIL
  const line = (trail, color, width) => {
    ctx.strokeStyle = color
    ctx.lineWidth = width
    ctx.lineJoin = 'round'
    ctx.beginPath()
    let drawing = false
    trail.forEach((share, i) => {
      const lufs = readingOf(share, LOUDNESS_SPAN)
      if (lufs === null) {
        drawing = false
        return
      }
      const x = box.right - (trail.length - i - 0.5) * step
      if (drawing) ctx.lineTo(x, y(lufs))
      else ctx.moveTo(x, y(lufs))
      drawing = true
    })
    ctx.stroke()
  }
  line(pen.trail(m.momentary), pen.soft, 1)
  line(pen.trail(m.short_term), pen.ink, 2)

  // The target, dashed.
  ctx.strokeStyle = aiming ? pen.accent : pen.soft
  ctx.lineWidth = aiming ? 2 : 1
  ctx.setLineDash([3, 3])
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(y(target)) + 0.5)
  ctx.lineTo(box.right, Math.round(y(target)) + 0.5)
  ctx.stroke()
  ctx.setLineDash([])
  ctx.lineWidth = 1
}

const draw = (ui) => (pen) => {
  const { width, height } = pen
  const playing = pen.trail(ui.m.input).some((f) => f > 0)
  const below = 16
  const stripTall = 34
  const loudTall = 58
  const gap = 6
  const tall = (height - below - stripTall - loudTall - 4 * gap) / 3
  BANDS.forEach((_, band) => {
    const top = band * (tall + gap)
    lane(ui, pen, band, { left: 0, right: width, top, bottom: top + tall },
      playing)
  })
  const stripTop = 3 * (tall + gap)
  strip(ui, pen, {
    left: 0, right: width, top: stripTop, bottom: stripTop + stripTall
  }, playing)
  const loudTop = stripTop + stripTall + gap
  loudLane(ui, pen, {
    left: 0, right: width, top: loudTop, bottom: loudTop + loudTall
  })
  const { ctx } = pen
  ctx.fillStyle = pen.soft
  ctx.textBaseline = 'alphabetic'
  const foot = playing
    ? (pen.touched === 'ride'
        ? 'Purple: what Ride takes off each band.'
        : 'Dim: each band as it comes in. Solid: as it goes on. ' +
          'Dashed: its mark, or the target.')
    : 'Play something: each band, the ceiling and the loudness are drawn ' +
      'here.'
  // Smaller within reason where the glass is narrow, never past it.
  let size = 11
  ctx.font = `${size}px ${fontOf()}`
  while (size > 9 && ctx.measureText(foot).width > width) {
    size -= 0.5
    ctx.font = `${size}px ${fontOf()}`
  }
  ctx.fillText(foot, 0, height - 2, width)
}

// Init, the kit's own first preset, is the plugin as it opens: nothing
// pushed and the ceiling at full scale. These start from a loud mix
// instead: the low end pushed most, as most of its peaks are there,
// and the ceiling a decibel down.
const LOUD = { push_low: 4.1, push_middle: -0.5, push_top: 2.2, output: -1 }

const PRESETS = [
  {
    name: 'A loud mix, ridden',
    values: { ...LOUD }
  },
  {
    name: 'Ridden gently',
    values: { ...LOUD, rise: 1, ride: 75 }
  },
  {
    name: 'Ridden hard, nothing round',
    values: { ...LOUD, ride: 90, round: 0 }
  },
  {
    name: 'The balance held',
    values: { ...LOUD, hold: 100 }
  },
  {
    name: 'Half the lean',
    values: { ...LOUD, hold: 50 }
  },
  {
    name: 'A plain ceiling',
    values: { output: -1, ride: 0, round: 100 }
  },
  {
    name: 'The low end kept down',
    values: { ...LOUD, push_low: 6, fall: 200 }
  }
]

// A line of four notches for one of the two ways, from the kit's
// choice, with its name over it and its cost and its lever under it.
const wayOf = (ui, name, handle, which) => {
  const p = ui.p
  const [full, short] = [h('span.brim-full'), h('span.brim-short')]
  const cost = h('p.brim-cost', {}, full, short)
  const levers = {
    ahead: h('div.brim-lever', {}, control(p.ahead, { ui })),
    tones: h('div.brim-lever', {}, control(p.tones, { ui }))
  }
  const under = h('div.brim-under')
  const el = h('div.brim-way', {},
    h('span.brim-name', {}, name), choice(handle, { ui }), cost, under)
  const show = () => {
    const way = heldNow(p)
    const said = costSaid(way)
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
  el.classList.add('brim-link')
  el.querySelector('.kit-switch-thumb')?.replaceWith(
    h('svg', { viewBox: '0 0 34 34', 'aria-hidden': 'true' },
      h('path', {
        d: 'M11 17h12M9 12a5 5 0 0 0 0 10M25 12a5 5 0 0 1 0 10'
      })))
  return el
}

mount((ui) => {
  const p = ui.p
  const ways = new Map([
    [p.playing, () => wayOf(ui, 'Playing', p.playing, 'playing')],
    [p.follow, () => linkOf(ui)],
    [p.file, () => wayOf(ui, 'Rendering', fileShown(p), 'file')]
  ])
  const [tabs, body] = groups(ui, [
    { name: 'Ride', handles: [p.ride, p.round, p.rise, p.fall, p.mix] },
    {
      name: 'Bands',
      handles: [p.push_low, p.push_middle, p.push_top, p.low_to, p.middle_to,
        p.hold]
    },
    {
      name: 'Ceiling',
      handles: [p.playing, p.follow, p.file, p.output, p.true_peak]
    },
    { name: 'Finish', handles: [p.target, p.dither, p.dither_shape, p.restart] }
  ], {
    // Shape is a menu, as Dither is beside it, though it has only three.
    render: (handle) => ways.get(handle)?.() ?? (handle === p.dither_shape
      ? menu(handle, { ui })
      : control(handle, { ui }))
  })
  return [
    glass(
      header(ui, { note: 'Three bands ridden into a ceiling that holds' }),
      stage(
        levelled(ui,
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' })),
        picture(ui, draw(ui), {
          label: 'The sound in three bands over the last four seconds: ' +
            'each as it came in, dim, and as it went on, solid, with the ' +
            'mark its gain rides it towards, dashed, and where it now ' +
            'sits in the balance; under them what the ceiling took; and ' +
            'under that how loud it is, against the target. Drag up or ' +
            'down for Target',
          drag: { y: p.target }
        }))),
    sheet(tabs, body, foot(ui, choice(p.hear, { ui })))
  ]
}, { presets: PRESETS })
