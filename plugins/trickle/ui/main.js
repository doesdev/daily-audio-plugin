// Trickle's editor. The glass shows what only this plugin has: the tap
// on the right with its drop hanging as far as the sound has it, and
// running away to the left the last four seconds, how loud the sound
// came in as a dashed line between Quiet and Loud and the water that
// runs as a solid one, following it over Settle, and under it each drop
// as it fell, over the opening of the gate it made, as long and as
// high as that drop had it. Nobody draws the rhythm: here it is seen
// being made.

import {
  mount, h, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, control, follows, foot
} from './kit/kit.js'
import { FURTHEST, fallen, heightOf, holdS, pattern } from './drops.js'

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const WATER = ['quiet', 'loud', 'settle', 'louder']
const GATE = ['open', 'edge', 'weight']
const FLOOR = ['closed']
const TAP = ['rate']

// The readings the page keeps, a thirtieth of a second each.
const SECONDS = 4
const READINGS = 120

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// A drop hanging or falling: round at `y`, drawn out to a point above
// it by `stretch` of its own radius.
const tear = (ctx, x, y, r, stretch) => {
  const tip = y - r * (1.2 + stretch)
  ctx.beginPath()
  ctx.moveTo(x, tip)
  ctx.bezierCurveTo(x + r * 0.35, tip + r * 0.6, x + r, y - r * 0.5, x + r, y)
  ctx.arc(x, y, r, 0, Math.PI)
  ctx.bezierCurveTo(x - r, y - r * 0.5, x - r * 0.35, tip + r * 0.6, x, tip)
  ctx.closePath()
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const { open, weight, closed, quiet, loud, louder } = ui.p
  const inkOf = (keys, rest) => keys.includes(pen.touched) ? pen.accent : rest
  const font = fontOf()
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  const counts = pen.trail(ui.m.drops)
  const heard = pen.trail(ui.m.heard)
  const runs = pen.trail(ui.m.water)
  const drops = fallen({
    counts,
    sizes: pen.trail(ui.m.fell),
    since: pen.trail(ui.m.since),
    gaps: pen.trail(ui.m.gap)
  })
  const live = counts.length > 1

  // The tap on the right, the time running away from it to the left.
  const tapX = width - 34
  const [left, right] = [56, tapX - 30]
  const step = (right - left) / READINGS
  const x = (i) => right - (counts.length - 1 - i) * step
  const top = 50
  const laneGap = 26
  const waterH = (height - top - laneGap) * 0.3
  const gateTop = top + waterH + laneGap
  const gateH = height - gateTop - 4
  const gateFoot = gateTop + gateH

  // In words: the pattern the last drops make, and which way round.
  ctx.font = `13px ${font}`
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'left'
  const gaps = drops.slice(-8).map((d) => d.gap)
  ctx.fillStyle = inkOf(TAP, pen.ink)
  ctx.fillText(live ? pattern(gaps) : 'Nothing heard yet', 0, 14)
  ctx.fillStyle = inkOf(['louder'], pen.soft)
  ctx.fillText(louder.plain === 0
    ? 'Louder runs more water, and drips more evenly'
    : 'Louder runs less water, and drips more wildly', 0, 32)

  // The water that came in, between Quiet and Loud.
  ctx.font = `11px ${font}`
  ctx.fillStyle = inkOf(WATER, pen.soft)
  ctx.fillText(`${Math.round(loud.plain)} dB`, 0, top + 10)
  ctx.fillText(`${Math.round(quiet.plain)} dB`, 0, top + waterH)
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ;[top, top + waterH].forEach((y) => {
    ctx.beginPath()
    ctx.moveTo(left, y + 0.5)
    ctx.lineTo(right, y + 0.5)
    ctx.stroke()
  })
  if (live) {
    ctx.setLineDash([3, 4])
    ctx.lineWidth = 1.5
    ctx.strokeStyle = inkOf(WATER, pen.soft)
    ctx.beginPath()
    heard.forEach((v, i) => {
      const y = top + (1 - v) * waterH
      i ? ctx.lineTo(x(i), y) : ctx.moveTo(x(i), y)
    })
    ctx.stroke()
    ctx.setLineDash([])
    // And the water that runs, which follows it over Settle.
    ctx.lineWidth = 2
    ctx.strokeStyle = inkOf(WATER, pen.ink)
    ctx.beginPath()
    runs.forEach((v, i) => {
      const level = louder.plain === 0 ? v : 1 - v
      const y = top + (1 - level) * waterH
      i ? ctx.lineTo(x(i), y) : ctx.moveTo(x(i), y)
    })
    ctx.stroke()
  }

  // How far the gate stays open between drops.
  const shut = closed.plain <= -60 ? 0 : 10 ** (closed.plain / 20)
  const floorY = gateFoot - shut / FURTHEST * gateH
  ctx.strokeStyle = inkOf(FLOOR, pen.line)
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, floorY - 0.5)
  ctx.lineTo(right, floorY - 0.5)
  ctx.stroke()
  ctx.fillStyle = inkOf(FLOOR, pen.soft)
  ctx.fillText('Gate', 0, gateTop + 10)
  ctx.fillText(shut ? `${closed.plain.toFixed(0)} dB` : 'Shut', 0, gateFoot)

  // Each drop over the opening it made.
  const perSecond = READINGS / SECONDS
  const openOf = (d) => ({
    from: x(d.at),
    long: Math.max(2, holdS(open.plain, d.size) * perSecond * step - 1),
    high: heightOf(d.size, weight.plain / 100) / FURTHEST * gateH
  })
  // The openings first, then each drop that made one just over it, so
  // that a long opening does not hide the drop after it.
  const shown = drops.map((d) => ({ d, o: openOf(d) }))
    .filter(({ o }) => o.from >= left)
  ctx.fillStyle = inkOf(GATE, pen.ink)
  shown.forEach(({ o }) => {
    ctx.fillRect(o.from, gateFoot - o.high, Math.min(o.long, right - o.from),
      o.high)
  })
  ctx.fillStyle = inkOf(TAP, pen.soft)
  shown.forEach(({ d, o }) => {
    const r = 1.5 + 1.6 * Math.sqrt(d.size)
    tear(ctx, o.from + 1, gateFoot - o.high - r - 4, r, 0.5)
    ctx.fill()
  })

  // The tap, and the drop hanging from it as far as it is drawn out.
  ctx.strokeStyle = inkOf(TAP, pen.ink)
  ctx.lineWidth = 2
  ctx.beginPath()
  ctx.moveTo(tapX - 12, top - 4)
  ctx.lineTo(tapX + 12, top - 4)
  ctx.moveTo(tapX - 6, top - 4)
  ctx.lineTo(tapX - 6, top + 10)
  ctx.moveTo(tapX + 6, top - 4)
  ctx.lineTo(tapX + 6, top + 10)
  ctx.stroke()
  const swell = live ? ui.m.swell.value : 0.4
  const r = 6
  const hang = top + 10 + r + swell * (gateFoot - top - 2 * r - 30)
  tear(ctx, tapX, hang, r, 0.8 + swell * 4)
  ctx.fillStyle = inkOf(TAP, pen.ink)
  ctx.fill()
  ctx.font = `11px ${font}`
  ctx.textAlign = 'center'
  ctx.fillStyle = pen.soft
  ctx.fillText('Tap', tapX, height - 2)
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'Steady when it is loud',
    tags: ['Rhythm'],
    values: { louder: 'Steadier', rate: '1/16', open: 65, weight: 50 }
  },
  {
    name: 'Wild when it is loud',
    tags: ['Rhythm', 'Strong'],
    values: { louder: 'Wilder', rate: '1/16', open: 45, weight: 80 }
  },
  {
    name: 'Drums pour, the pad drips',
    tags: ['Pads', 'Rhythm'],
    values: { key: 1, rate: '1/8', open: 120, edge: 8, settle: 1500 }
  },
  {
    name: 'Leaking slowly',
    tags: ['Slow', 'Gentle'],
    values: { rate: '1/4', open: 200, edge: 20, closed: -18, settle: 2000 }
  },
  {
    name: 'Big drops louder',
    tags: ['Drums', 'Strong'],
    values: { rate: '1/16', open: 30, weight: 100, closed: -30 }
  },
  {
    name: 'A light chop',
    tags: ['Mix', 'Gentle'],
    values: { rate: '1/16T', open: 65, closed: -9, mix: 70 }
  }
]

// The note under the name says what the water is.
const waterIs = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'The sidechain fills the tap'
      : 'How loud you play fills the tap'
  }
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: waterIs(ui) }),
    stage(
      readouts(
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The tap and its hanging drop, the water that came in ' +
          'as a dashed line, and each drop as it fell over the ' +
          'opening it made. Drag across for Open, up for Weight',
        drag: { x: ui.p.open, y: ui.p.weight }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Water',
        handles: [ui.p.quiet, ui.p.loud, ui.p.settle, ui.p.louder]
      },
      {
        name: 'Gate',
        handles: [ui.p.open, ui.p.edge, ui.p.closed, ui.p.weight]
      },
      {
        name: 'Level',
        handles: [ui.p.mix, ui.p.output]
      }
    ], {
      render: (handle) => {
        if (handle === ui.p.louder) return control(handle, { ui })
        return value(handle, { ui, bipolar: handle === ui.p.output })
      }
    }),
    foot(ui, control(ui.p.rate, { ui }), follows(ui)))
], { presets: PRESETS })
