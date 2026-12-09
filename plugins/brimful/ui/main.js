// Brimful's editor. The glass shows what only this limiter does: the
// sound in three bands, each as it came in, dim, and as it went on,
// solid, over the last four seconds, with the mark its gain rides it
// towards dashed across it; where each band now sits in the balance
// against where it came in, in words beside it; and under them what
// the ceiling took. Taking hold of Ride turns what it takes off purple;
// a push or the ceiling turns the marks purple; Hold turns the words
// on the balance purple.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, groups,
  choice, foot, TRAIL
} from './kit/kit.js'

// The lowest a meter's fraction stands for, in dB (kit::level).
const FLOOR_DB = -60
// How far either way a lean is told (`LEAN_DB` in src/lib.rs).
const LEAN_DB = 12
// A lane runs from this far over its mark to this far under it.
const OVER_DB = 9
const UNDER_DB = 15
// The ceiling's strip shows this much taken at its foot.
const TAKEN_DB = 6

const BANDS = [
  { key: 'low', name: 'Low', push: 'push_low' },
  { key: 'middle', name: 'Middle', push: 'push_middle' },
  { key: 'top', name: 'Top', push: 'push_top' }
]

const dbOf = (fraction) => FLOOR_DB + fraction * -FLOOR_DB
const leanOf = (fraction) => fraction * 2 * LEAN_DB - LEAN_DB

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
  const truePeak = ui.p.true_peak.plain > 0.5
  text(pen, 'Ceiling', box.left, box.top + 12, { weight: 500, color: pen.ink })
  const trail = pen.trail(ui.m.taken)
  const now = playing && trail.length ? -dbOf(trail[trail.length - 1]) : 0
  const ceiling = `${ui.p.output.plain.toFixed(1)} dB, ` +
    (truePeak ? 'true peak' : 'by the sample')
  const said = playing && now > 0.05
    ? `${now.toFixed(1)} dB off now; ${ceiling}`
    : ceiling
  text(pen, said, box.right, box.top + 12,
    { right: true, color: held ? pen.accent : pen.soft })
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

const draw = (ui) => (pen) => {
  const { width, height } = pen
  const playing = pen.trail(ui.m.input).some((f) => f > 0)
  const below = 16
  const stripTall = 34
  const gap = 6
  const tall = (height - below - stripTall - 3 * gap) / 3
  BANDS.forEach((_, band) => {
    const top = band * (tall + gap)
    lane(ui, pen, band, { left: 0, right: width, top, bottom: top + tall },
      playing)
  })
  const stripTop = 3 * (tall + gap)
  strip(ui, pen, {
    left: 0, right: width, top: stripTop, bottom: stripTop + stripTall
  }, playing)
  const { ctx } = pen
  ctx.fillStyle = pen.soft
  ctx.textBaseline = 'alphabetic'
  const foot = playing
    ? (pen.touched === 'ride'
        ? 'Purple: what Ride takes off each band.'
        : 'Dim: each band as it comes in. Solid: as it goes on. ' +
          'Dashed: its mark.')
    : 'Play something: each band and the ceiling are drawn here.'
  // Smaller within reason where the glass is narrow, never past it.
  let size = 11
  ctx.font = `${size}px ${fontOf()}`
  while (size > 9 && ctx.measureText(foot).width > width) {
    size -= 0.5
    ctx.font = `${size}px ${fontOf()}`
  }
  ctx.fillText(foot, 0, height - 2, width)
}

const PRESETS = [
  {
    name: 'Kraftur\'s bands, ridden',
    values: {}
  },
  {
    name: 'Ridden gently',
    values: { rise: 1, ride: 75 }
  },
  {
    name: 'Ridden hard, nothing round',
    values: { ride: 90, round: 0 }
  },
  {
    name: 'The balance held',
    values: { hold: 100 }
  },
  {
    name: 'Half the lean',
    values: { hold: 50 }
  },
  {
    name: 'A plain ceiling',
    values: { ride: 0, round: 100 }
  },
  {
    name: 'The low end kept down',
    values: { push_low: 6, fall: 200 }
  }
]

mount((ui) => {
  const p = ui.p
  const [tabs, body] = groups(ui, [
    { name: 'Ride', handles: [p.ride, p.round, p.rise, p.fall] },
    {
      name: 'Bands',
      handles: [p.push_low, p.push_middle, p.push_top, p.low_to, p.middle_to,
        p.hold]
    },
    { name: 'Ceiling', handles: [p.output, p.ahead, p.true_peak] }
  ])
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
            'sits in the balance; and under them what the ceiling took'
        }))),
    sheet(tabs, body, foot(ui, choice(p.hear, { ui })))
  ]
}, { presets: PRESETS })
