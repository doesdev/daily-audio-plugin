// Lodestone's editor. The glass shows the core and its memory. On the
// left, the core's curve: dashed as it is with nothing kept, solid as
// it leans now, by what the last hit left, with the stretch a full
// note at the core's size swings over drawn heavy. On the right, the
// memory over time: in the soft line, what these settings would keep
// through a hard hit, a note that rings and dies, a rest and a softer
// hit the other way, over the sound of that story; in ink, what the
// core has really kept over the last few seconds, up to now.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values, value,
  foot, h, ironCurve, follows
} from './kit/kit.js'
import { MOST_SCAR, STORY, leanOf, story } from './core.js'

// Holding one of these turns the story purple: each shapes it.
const MEMORY = ['memory', 'wipe', 'hold', 'sense']
// And these the core's curve.
const CORE = ['iron_drive', 'iron_material', 'memory']

// How far along the core's own scale the left panel shows, across and
// up: a curve leaning all the way reaches nearly two either way.
const SPAN = 2.5
const TALL = 1.9

const fontOf = () =>
  getComputedStyle(document.body).fontFamily || 'sans-serif'

// Text made to fit `room`: drawn smaller down to 10 pixels, and cut
// short past that, so it never runs out of its box.
const fitted = (ctx, text, font, room) => {
  const wide = (size, said) => {
    ctx.font = `${size}px ${font}`
    return ctx.measureText(said).width
  }
  const size = [12, 11, 10].find((s) => wide(s, text) <= room) ?? 10
  const cut = (said) => said.length < 2 || wide(size, said) <= room
    ? said
    : cut(said.slice(0, -2) + '\u2026')
  return [[cut(text), size]]
}

const along = (from, to, n = 80) => Array.from({ length: n + 1 },
  (_, i) => from + (to - from) * i / n)

const drawCore = (ui, pen, box) => {
  const { ctx } = pen
  const { left, size, mid } = box
  const iron = ui.p.iron_material.plain / 100
  const lean = leanOf(ui.m.scar.value)
  const cx = left + size / 2
  const across = (u) => cx + u / SPAN * size / 2
  const up = (y) => mid - y / TALL * size / 2
  // The curve on its own scale, a push of one, so its shape is the
  // same at any Drive; leaning, it is bent round where it leans.
  const shape = (u) => ironCurve(u, 1, iron)
  const leaning = (u) => shape(u + lean) - shape(lean)
  const trace = (curve, us) => {
    ctx.beginPath()
    us.forEach((u, i) => (i ? ctx.lineTo : ctx.moveTo)
      .call(ctx, across(u), up(curve(u))))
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

  // With nothing kept, dashed.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 5])
  trace(shape, along(-SPAN, SPAN, 120))
  ctx.setLineDash([])

  // As it leans now, and heavy over the stretch a full note at the
  // core's size swings it across at this Drive.
  const held = CORE.includes(pen.touched)
  const ink = held ? pen.accent : pen.ink
  ctx.strokeStyle = ink
  ctx.lineWidth = 2
  trace(leaning, along(-SPAN, SPAN, 120))
  const reach = Math.min(SPAN, ui.p.iron_drive.plain / 100 * 4)
  if (reach > 0.02) {
    ctx.lineWidth = 4.5
    trace(leaning, along(-reach, reach))
  }
  ctx.fillStyle = ink
  ctx.beginPath()
  ctx.arc(across(0), up(0), 4.5, 0, Math.PI * 2)
  ctx.fill()

  // Which way it leans, and how far, under it.
  const amount = Math.round(Math.abs(lean) / MOST_SCAR * 100)
  const way = amount < 1 ? 'Even' : lean > 0 ? 'Leans up' : 'Leans down'
  const said = amount < 1 ? way : `${way} ${amount}%`
  ctx.font = `500 13px ${fontOf()}`
  ctx.fillText(said, cx - ctx.measureText(said).width / 2,
    Math.min(box.bottom, up(-TALL) + 20))
}

const drawMemory = (ui, pen, box) => {
  const { ctx } = pen
  const { right, top, bottom } = box
  // The plot starts after a margin for which way is up.
  const left = box.left + 46
  const font = fontOf()
  // The sound of the story along the foot, and the memory above it.
  const floor = bottom - 30
  const mid = top + (floor - top) / 2
  const reachY = (floor - top) / 2 - 6
  const x = (t) => left + (right - left) * t / STORY.seconds
  const y = (kept) => mid - kept / MOST_SCAR * reachY
  const told = story({
    memory: ui.p.memory.plain / 100,
    wipe: ui.p.wipe.plain / 100,
    hold: ui.p.hold.plain
  })

  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ;[1, 2, 3].forEach((s) => {
    ctx.moveTo(Math.round(x(s)) + 0.5, top)
    ctx.lineTo(Math.round(x(s)) + 0.5, floor)
  })
  ctx.moveTo(left, Math.round(y(MOST_SCAR)) + 0.5)
  ctx.lineTo(right, Math.round(y(MOST_SCAR)) + 0.5)
  ctx.moveTo(left, Math.round(y(-MOST_SCAR)) + 0.5)
  ctx.lineTo(right, Math.round(y(-MOST_SCAR)) + 0.5)
  ctx.stroke()
  ctx.setLineDash([2, 4])
  ctx.beginPath()
  ctx.moveTo(left, Math.round(mid) + 0.5)
  ctx.lineTo(right, Math.round(mid) + 0.5)
  ctx.stroke()
  ctx.setLineDash([])

  // The story's sound, in columns with gaps: the two hits tall and
  // the ring as it dies.
  ctx.fillStyle = pen.soft
  const band = 22
  const column = (t, level) => {
    const tall = Math.max(1.5, band * Math.min(1, level))
    ctx.fillRect(Math.round(x(t)), bottom - tall, 2, tall)
  }
  told.filter((step, i) => i % 3 === 0 && step.sound > 0.004)
    .forEach((step) => column(step.t, step.sound / 0.35 * 0.7))
  column(STORY.hit, 1)
  column(STORY.rest, 0.4)

  // What these settings would keep through it.
  const held = MEMORY.includes(pen.touched)
  ctx.strokeStyle = held ? pen.accent : pen.soft
  ctx.lineWidth = held ? 2.5 : 2
  ctx.beginPath()
  told.forEach((step, i) => (i ? ctx.lineTo : ctx.moveTo)
    .call(ctx, x(step.t), y(step.kept)))
  ctx.stroke()

  // What the core has kept over the last few seconds, up to now at
  // the right.
  const trail = pen.trail(ui.m.scar)
  const kept = trail.length ? trail : [ui.m.scar.value]
  const span = Math.max(1, kept.length - 1)
  const from = kept.length > 1 ? left : right - 40
  ctx.strokeStyle = pen.ink
  ctx.lineWidth = 2.5
  ctx.beginPath()
  kept.forEach((fraction, i) => {
    const px = kept.length > 1 ? from + (right - from) * i / span : from
    const py = y(leanOf(fraction))
    i ? ctx.lineTo(px, py) : ctx.moveTo(px, py)
  })
  if (kept.length === 1) ctx.lineTo(right, y(leanOf(kept[0])))
  ctx.stroke()
  const nowY = y(leanOf(kept[kept.length - 1]))
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.setLineDash([1, 3])
  ctx.beginPath()
  ctx.moveTo(Math.round(right) + 0.5, nowY + 6)
  ctx.lineTo(Math.round(right) + 0.5, bottom - 20)
  ctx.stroke()
  ctx.setLineDash([])
  ctx.fillStyle = pen.ink
  ctx.beginPath()
  ctx.arc(right, nowY, 4, 0, Math.PI * 2)
  ctx.fill()

  ctx.font = `12px ${font}`
  ctx.fillStyle = pen.soft
  ctx.fillText('Up', box.left, y(MOST_SCAR) + 4)
  ctx.fillText('Even', box.left, mid + 4)
  ctx.fillText('Down', box.left, y(-MOST_SCAR) + 4)
  fitted(ctx, 'A hit, a ring, a rest, a softer hit back', font,
    right - left - 4)
    .forEach(([text, size]) => {
      ctx.font = `${size}px ${font}`
      ctx.fillText(text, left, top + 2)
    })
  // Now is named in the foot, under where the ink ends.
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  const now = 'Now'
  ctx.fillText(now, right - ctx.measureText(now).width, bottom - 4)
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'
  const size = Math.min(height - 40, width * 0.3)
  const mid = (height - 24) / 2
  drawCore(ui, pen, { left: 14, size, mid, bottom: height - 4 })
  drawMemory(ui, pen, {
    left: 14 + size + 30, right: width - 12, top: 18, bottom: height - 8
  })
}

const PRESETS = [
  {
    name: 'The drum marks the bass',
    tags: ['Drums', 'Bass'],
    values: { memory: 80, sense: 9, wipe: 25, hold: 8, iron_drive: 70 }
  },
  {
    name: 'Kept through the rests',
    tags: ['Slow'],
    values: { memory: 100, wipe: 0, hold: 60, iron_drive: 60 }
  },
  {
    name: 'Wiped as it rings',
    tags: ['Quick'],
    values: { memory: 100, wipe: 90, hold: 4, iron_drive: 70 }
  },
  {
    name: 'Steel remembers',
    tags: ['Strong'],
    values: { memory: 90, wipe: 20, iron_material: 100, iron_drive: 60 }
  }
]

// The note under the name says what writes the memory.
const writing = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'The sidechain\'s hits magnetise the core'
      : 'Each hit magnetises the core the way it swung'
  }
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: writing(ui) }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The core\'s curve, dashed with nothing kept and solid as ' +
          'the last hit has left it leaning, and the memory over time: ' +
          'what these settings keep through a hit, a ring, a rest and a ' +
          'softer hit, and what the core has kept up to now. Drag ' +
          'across for Wipe, up for Memory',
        drag: { x: ui.p.wipe, y: ui.p.memory }
      }))),
  sheet(
    values(
      value(ui.p.memory, { ui }),
      value(ui.p.sense, { ui }),
      value(ui.p.wipe, { ui }),
      value(ui.p.hold, { ui }),
      value(ui.p.iron_drive, { ui }),
      value(ui.p.mix, { ui })),
    foot(ui, follows(ui)))
], { presets: PRESETS })
