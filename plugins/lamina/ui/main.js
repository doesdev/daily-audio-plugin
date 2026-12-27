// Lamina's editor. The glass shows the iron's butterfly: how far the
// core stretches against how full the flux has it, the curve every
// book on magnetostriction draws, a valley that flattens at both ends
// as the core fills. The curve is dashed; over it, the sound's own
// flux walked along it, so a person sees how far up the walls each
// swing climbs, which is how loud the iron sings. On the right, the
// stack of plates the stretch moves: they spread as it stretches, and
// the loose one in the middle is drawn inside the gap Loose opens,
// against its neighbour when it is striking.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values, value,
  foot, flag, h, ironCurve, follows
} from './kit/kit.js'
import { fluxOf, gap, said, strainWith } from './iron.js'

const strain = strainWith(ironCurve)

// Holding one of these turns the walk purple: each sets how far up
// the butterfly the sound climbs.
const WALK = ['sing', 'iron_drive']
// And these the butterfly itself.
const CURVE = ['iron_drive', 'iron_material']
// And these the stack.
const STACK = ['loose', 'stack', 'stack_decay', 'sing']

// How far the butterfly is drawn either way, on the core's driven
// scale, where it is full at one: the same shape at any Drive, which
// sets how far along it the sound swings.
const SPAN = 2.4

// How many points of the sound are walked.
const POINTS = 240

// How many plates the stack is drawn with; the middle one is loose.
const PLATES = 9

const gain = (db) => Math.pow(10, db / 20)
// A meter's fraction as the linear peak it stands for.
const peakOf = (fraction) => (fraction <= 0 ? 0 : gain(fraction * 60 - 60))

const fontOf = () =>
  getComputedStyle(document.body).fontFamily || 'sans-serif'

const along = (from, to, n = 160) => Array.from({ length: n + 1 },
  (_, i) => from + (to - from) * i / n)

// The flux to walk: the sound itself while audio runs, or with none,
// one swing of a 50 Hz note as loud as the input meter says, so a
// picture at rest still shows what these settings do.
const fluxNow = (ui, pen, push) => {
  const size = ui.p.iron_size.plain
  const signal = pen.signal
  if (signal && signal.input && signal.input.length) {
    const every = Math.max(1, Math.floor(signal.input.length / POINTS))
    const picked = signal.input.filter((_, i) => i % every === 0)
    return fluxOf(picked, signal.rate / every, size).map((u) => u * push)
  }
  const level = Math.max(0.05, peakOf(ui.m.input.value))
  const reach = level * size / 50 * push
  return along(0, 1, POINTS).map((t) => reach * Math.cos(2 * Math.PI * t))
}

const drawButterfly = (ui, pen, box) => {
  const { ctx } = pen
  const { left, right, top, bottom } = box
  const push = Math.max(1, ui.p.iron_drive.plain / 100 * 4)
  const iron = ui.p.iron_material.plain / 100
  const cx = (left + right) / 2
  const floor = bottom - 26
  const across = (u) => cx + u / SPAN * (right - left) / 2
  const up = (s) => floor - s * (floor - top - 10)
  const trace = (points) => {
    ctx.beginPath()
    points.forEach(([x, y], i) => (i ? ctx.lineTo : ctx.moveTo)
      .call(ctx, across(x), up(y)))
    ctx.stroke()
  }

  // The axes: no stretch along the floor, the empty core up the middle,
  // and a full stretch along the top.
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(across(-SPAN), Math.round(floor) + 0.5)
  ctx.lineTo(across(SPAN), Math.round(floor) + 0.5)
  ctx.moveTo(across(-SPAN), Math.round(up(1)) + 0.5)
  ctx.lineTo(across(SPAN), Math.round(up(1)) + 0.5)
  ctx.moveTo(Math.round(cx) + 0.5, up(1))
  ctx.lineTo(Math.round(cx) + 0.5, floor)
  ctx.stroke()

  // The butterfly, dashed.
  ctx.strokeStyle = CURVE.includes(pen.touched) ? pen.accent : pen.soft
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 5])
  trace(along(-SPAN, SPAN).map((u) => [u, strain(u, 1, iron)]))
  ctx.setLineDash([])

  // The sound's own flux walked along it.
  const points = fluxNow(ui, pen, push)
    .filter((u) => Math.abs(u) <= SPAN)
    .map((u) => [u, strain(u, 1, iron)])
  const ink = WALK.includes(pen.touched) ? pen.accent : pen.ink
  if (points.length > 1) {
    ctx.strokeStyle = ink
    ctx.lineWidth = 2.5
    trace(points)
    const [lx, ly] = points[points.length - 1]
    ctx.fillStyle = ink
    ctx.beginPath()
    ctx.arc(across(lx), up(ly), 4.5, 0, Math.PI * 2)
    ctx.fill()
  }

  // How high the walk climbs, under it.
  const most = points.reduce((m, [, s]) => Math.max(m, s), 0)
  const words = `Stretched ${Math.round(most * 100)}% of full`
  const font = fontOf()
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  ctx.fillText(words, cx - ctx.measureText(words).width / 2, bottom - 4)
  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ctx.fillText('Full stretch', across(-SPAN), up(1) - 6)
}

const drawStack = (ui, pen, box) => {
  const { ctx } = pen
  const { left, right, top, bottom } = box
  const font = fontOf()
  const stretch = ui.m.stretch.value
  const struck = ui.m.struck.value
  const loose = ui.p.loose.plain / 100
  const opened = gap(loose)
  const floor = bottom - 26
  const room = floor - top - 18
  // At rest the plates stand a fifth of their room apart less the
  // stretch's share; stretched, they spread to fill it.
  const pitch = room / (PLATES - 1) * (0.62 + 0.38 * stretch)
  const mid = top + 18 + room / 2
  const y = (i) => mid + (i - (PLATES - 1) / 2) * pitch
  const middle = (PLATES - 1) / 2
  const held = STACK.includes(pen.touched)

  // The clamped plates, solid, with their ends held.
  ctx.strokeStyle = pen.ink
  ctx.lineWidth = 3
  ctx.beginPath()
  Array.from({ length: PLATES }, (_, i) => i)
    .filter((i) => !(opened && i === middle))
    .forEach((i) => {
      ctx.moveTo(left, Math.round(y(i)))
      ctx.lineTo(right, Math.round(y(i)))
    })
  ctx.stroke()

  if (opened) {
    // The gap the loose plate may cross, as two ticks either side of
    // where it rests, and the plate itself thrown within it: against
    // a tick while it strikes.
    const reach = Math.min(pitch * 0.9, pitch * 2 * opened)
    const rest = y(middle)
    ctx.strokeStyle = pen.touched === 'loose' ? pen.accent : pen.soft
    ctx.lineWidth = 1.5
    ctx.setLineDash([2, 4])
    ctx.beginPath()
    ;[-1, 1].forEach((way) => {
      ctx.moveTo(left, Math.round(rest + way * reach) + 0.5)
      ctx.lineTo(right, Math.round(rest + way * reach) + 0.5)
    })
    ctx.stroke()
    ctx.setLineDash([])
    const thrown = struck > 0.3 ? reach : reach * Math.min(0.8, stretch)
    ctx.strokeStyle = held ? pen.accent : pen.ink
    ctx.lineWidth = 3
    ctx.beginPath()
    const at = Math.round(rest - thrown)
    // A loose plate sags: it is drawn bowed, held at its ends.
    ctx.moveTo(left + 6, at)
    ctx.quadraticCurveTo((left + right) / 2, at + Math.min(6, reach / 2),
      right - 6, at)
    ctx.stroke()
  }

  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ctx.fillText('The stack', left, top + 2)
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  const words = said(loose, stretch, struck)
  const fit = Math.min(1, (right - left) / ctx.measureText(words).width)
  ctx.font = `500 ${Math.floor(13 * fit)}px ${font}`
  ctx.fillText(words, left, bottom - 4)
}

const draw = (ui) => (pen) => {
  const { width, height } = pen
  pen.ctx.lineJoin = 'round'
  pen.ctx.lineCap = 'round'
  const split = Math.round(width * 0.62)
  drawButterfly(ui, pen, {
    left: 14, right: split - 14, top: 12, bottom: height - 4
  })
  drawStack(ui, pen, {
    left: split + 18, right: width - 16, top: 14, bottom: height - 4
  })
}

const PRESETS = [
  {
    name: 'The iron sings',
    tags: ['Strong'],
    values: { sing: 50, stack: 600, stack_decay: 120, loose: 30 }
  },
  {
    name: 'A clean hum',
    tags: ['Clean'],
    values: { sing: 60, stack: 240, stack_decay: 400, loose: 0 }
  },
  {
    name: 'Loose on the loud notes',
    tags: ['Strong'],
    values: { sing: 55, loose: 80, iron_drive: 80 }
  },
  {
    name: 'Steel, full and ringing',
    tags: ['Strong'],
    values: {
      sing: 50, stack: 1200, stack_decay: 600, iron_material: 100,
      iron_drive: 100
    }
  },
  {
    name: 'The kick plays the iron',
    tags: ['Drums'],
    values: { sing: 60, loose: 40, key: 1 }
  }
]

// The note under the name says what plays the iron.
const playing = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'The sidechain\'s flux makes the iron sing'
      : 'The iron sings at twice the bass'
  }
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: playing(ui) }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The iron\'s butterfly: how far the core stretches ' +
          'against how full it is, with the sound\'s own flux walked ' +
          'along it; and the stack of plates the stretch moves, the ' +
          'loose one drawn inside the gap it may cross. ' +
          'Drag across for Loose, up for Sing',
        drag: { x: ui.p.loose, y: ui.p.sing }
      }))),
  sheet(
    values(
      value(ui.p.sing, { ui }),
      value(ui.p.stack, { ui }),
      value(ui.p.stack_decay, { ui }),
      value(ui.p.loose, { ui }),
      value(ui.p.iron_drive, { ui }),
      value(ui.p.mix, { ui })),
    foot(ui, flag(ui.p.alone, { ui }), follows(ui)))
], { presets: PRESETS })
