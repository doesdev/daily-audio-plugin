// Grit Iron's editor. The glass shows the core's loop as a staircase.
// On the left, the curve the core bends on, dashed, and either side of
// it the loop Pinning makes: the walls stand still until the flux has
// pulled them that far, so going up the core follows the curve set
// one way and coming down the curve set the other. Over it, the sound's
// own flux walked along the loop, flat where the walls are pinned and
// stepping where they break free: each step is a click. On the right,
// the last few seconds: how loud the sound came in, dashed, and the
// grit it made, in columns.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values, value,
  foot, flag, h, ironCurve, follows
} from './kit/kit.js'
import { DRAWN, clicksPerTravel, fluxOf, walk } from './loop.js'

// Holding one of these turns the staircase purple: each shapes it.
const STAIRS = ['pinning', 'grain', 'crackle']
// And these the core's curve.
const CORE = ['iron_drive', 'iron_material']

// How far along the core's own scale the loop is drawn, across and
// up.
const SPAN = 1.6
const TALL = 1.2

// How many points of the sound are walked: enough for a step to read
// as a step, few enough to draw at once.
const POINTS = 240

const gain = (db) => Math.pow(10, db / 20)
// A meter's fraction as the linear peak it stands for.
const peakOf = (fraction) => (fraction <= 0 ? 0 : gain(fraction * 60 - 60))

const fontOf = () =>
  getComputedStyle(document.body).fontFamily || 'sans-serif'

const along = (from, to, n = 120) => Array.from({ length: n + 1 },
  (_, i) => from + (to - from) * i / n)

// The flux to walk: the sound itself while audio runs, or with none,
// one and a half swings of a 50 Hz note as loud as the input meter
// says, so a picture at rest still shows what these settings do.
const fluxNow = (ui, pen, push) => {
  const size = ui.p.iron_size.plain
  const signal = pen.signal
  if (signal && signal.input && signal.input.length) {
    const every = Math.max(1, Math.floor(signal.input.length / POINTS))
    const picked = signal.input.filter((_, i) => i % every === 0)
    return fluxOf(picked, signal.rate / every, size, push)
  }
  const level = Math.max(0.05, peakOf(ui.m.input.value))
  const reach = level * size / 50 * push
  return along(0, 1.5, POINTS).map((t) => reach * Math.cos(2 * Math.PI * t))
}

const drawLoop = (ui, pen, box) => {
  const { ctx } = pen
  const { left, right, top, bottom } = box
  const drive = ui.p.iron_drive.plain / 100
  const iron = ui.p.iron_material.plain / 100
  const push = Math.max(1, drive * 4)
  const pinning = ui.p.pinning.plain
  const cx = (left + right) / 2
  const mid = (top + bottom - 24) / 2
  const across = (u) => cx + u / SPAN * (right - left) / 2
  const up = (y) => mid - y / TALL * (bottom - 24 - top) / 2
  // The curve on the core's own scale, where it fills at one either
  // way: the same shape at any Drive, which sets how far the sound
  // swings along it.
  const shape = (u) => ironCurve(u, 1, iron)
  const trace = (points) => {
    ctx.beginPath()
    points.forEach(([x, y], i) => (i ? ctx.lineTo : ctx.moveTo)
      .call(ctx, across(x), up(y)))
    ctx.stroke()
  }

  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(across(-SPAN), Math.round(mid) + 0.5)
  ctx.lineTo(across(SPAN), Math.round(mid) + 0.5)
  ctx.moveTo(Math.round(cx) + 0.5, up(TALL))
  ctx.lineTo(Math.round(cx) + 0.5, up(-TALL))
  ctx.stroke()

  // The curve, dashed, and the loop Pinning makes round it.
  const touchedCore = CORE.includes(pen.touched)
  ctx.strokeStyle = touchedCore ? pen.accent : pen.soft
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 5])
  trace(along(-SPAN, SPAN).map((u) => [u, shape(u)]))
  ctx.setLineDash([])
  const touchedPin = pen.touched === 'pinning'
  ctx.strokeStyle = touchedPin ? pen.accent : pen.soft
  ctx.lineWidth = touchedPin ? 2 : 1.25
  trace(along(-SPAN, SPAN).map((u) => [u, shape(u - pinning)]))
  trace(along(-SPAN, SPAN).map((u) => [u, shape(u + pinning)]))

  // The sound's flux walked along the loop: flat while the walls are
  // pinned, a step where they break free.
  const steps = clicksPerTravel(ui.p.grain.plain / 100) * DRAWN
  const points = walk(fluxNow(ui, pen, push), pinning, steps)
    .filter((p) => Math.abs(p.flux) <= SPAN)
  const held = STAIRS.includes(pen.touched)
  const ink = held ? pen.accent : pen.ink
  if (points.length > 1) {
    ctx.strokeStyle = ink
    ctx.lineWidth = 2
    ctx.beginPath()
    points.forEach((p, i) => {
      const [x, y] = [across(p.flux), up(shape(p.wall))]
      if (!i) return ctx.moveTo(x, y)
      // A step goes up or down at once, where the flux is now.
      const was = points[i - 1]
      ctx.lineTo(x, up(shape(was.wall)))
      ctx.lineTo(x, y)
    })
    ctx.stroke()
    const last = points[points.length - 1]
    ctx.fillStyle = ink
    ctx.beginPath()
    ctx.arc(across(last.flux), up(shape(last.wall)), 4.5, 0, Math.PI * 2)
    ctx.fill()
  }

  // How many steps that stretch took, under it.
  const taken = points.filter((p) => p.jumps).length
  const said = taken === 1
    ? '1 break in this swing'
    : taken ? `${taken} breaks in this swing` : 'Pinned: no breaks'
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${fontOf()}`
  ctx.fillText(said, cx - ctx.measureText(said).width / 2, bottom - 4)
}

const drawHistory = (ui, pen, box) => {
  const { ctx } = pen
  const { left, right, top, bottom } = box
  const font = fontOf()
  const floor = bottom - 22
  const x = (i, n) => left + (right - left) * i / Math.max(1, n - 1)
  const y = (fraction) => floor - (floor - top - 20) * fraction

  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ;[0, 0.5, 1].forEach((f) => {
    ctx.moveTo(left, Math.round(y(f)) + 0.5)
    ctx.lineTo(right, Math.round(y(f)) + 0.5)
  })
  ctx.stroke()

  // What came in, dashed.
  const came = pen.trail(ui.m.input)
  const cameNow = came.length ? came : [ui.m.input.value, ui.m.input.value]
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 4])
  ctx.beginPath()
  cameNow.forEach((f, i) => (i ? ctx.lineTo : ctx.moveTo)
    .call(ctx, x(i, cameNow.length), y(f)))
  ctx.stroke()
  ctx.setLineDash([])

  // The grit it made, in columns with gaps.
  const grit = pen.trail(ui.m.grit)
  const gritNow = grit.length ? grit : [ui.m.grit.value]
  const held = STAIRS.includes(pen.touched)
  ctx.fillStyle = held ? pen.accent : pen.ink
  const columns = Math.max(1, Math.floor((right - left) / 5))
  Array.from({ length: columns }, (_, c) => c).forEach((c) => {
    const at = Math.floor(c / columns * gritNow.length)
    const f = gritNow.length > 1 ? gritNow[at] : gritNow[0]
    if (f <= 0.01) return
    const px = Math.round(left + (right - left) * c / columns)
    ctx.fillRect(px, y(f), 3, floor - y(f))
  })

  ctx.font = `12px ${font}`
  ctx.fillStyle = pen.soft
  ctx.fillText('The grit lately', left, top + 2)
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  const now = 'Now'
  ctx.fillText(now, right - ctx.measureText(now).width, bottom - 4)
}

const draw = (ui) => (pen) => {
  const { width, height } = pen
  pen.ctx.lineJoin = 'round'
  pen.ctx.lineCap = 'round'
  const split = Math.round(width * 0.64)
  drawLoop(ui, pen, { left: 14, right: split - 14, top: 8, bottom: height - 4 })
  drawHistory(ui, pen, {
    left: split + 20, right: width - 12, top: 18, bottom: height - 8
  })
}

const PRESETS = [
  {
    name: 'Grit on the bass',
    tags: ['Bass'],
    values: { crackle: 50, pinning: 0.3, grain: 40, tone: 3500 }
  },
  {
    name: 'Only the loud swings',
    tags: ['Drums', 'Gentle'],
    values: { crackle: 70, pinning: 0.8, grain: 50, iron_drive: 60 }
  },
  {
    name: 'Few big pops',
    tags: ['Drums', 'Strong'],
    values: { crackle: 45, pinning: 0.2, grain: 100, tone: 1500 }
  },
  {
    name: 'Fine fizz on steel',
    tags: ['Bright', 'Gentle'],
    values: {
      crackle: 55, grain: 0, tone: 7000, iron_material: 100, iron_drive: 70
    }
  },
  {
    name: 'The kick crackles it',
    tags: ['Drums', 'Bass'],
    values: { crackle: 60, pinning: 0.2, key: 1 }
  }
]

// The note under the name says what fills the core.
const filling = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'The sidechain\'s flux makes the core crackle'
      : 'The core crackles as its walls break free'
  }
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: filling(ui) }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The core\'s loop as a staircase: the curve it bends on, ' +
          'the loop Pinning makes round it, and the sound\'s own flux ' +
          'walked along it, stepping where the walls break free; and ' +
          'the last few seconds of what came in and the grit it made. ' +
          'Drag across for Pinning, up for Crackle',
        drag: { x: ui.p.pinning, y: ui.p.crackle }
      }))),
  sheet(
    values(
      value(ui.p.crackle, { ui }),
      value(ui.p.pinning, { ui }),
      value(ui.p.grain, { ui }),
      value(ui.p.tone, { ui }),
      value(ui.p.iron_drive, { ui }),
      value(ui.p.mix, { ui })),
    foot(ui, flag(ui.p.alone, { ui }), follows(ui)))
], { presets: PRESETS })
