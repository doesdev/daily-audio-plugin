// Kit Iron's editor. The glass shows the transformer's core, as the
// kit has it: how hard it is pushed along the bottom, how much flux
// it holds up the side. Dashed is a core that never fills, which
// gives back what it is given. The curve is the core; the dot is
// where it rests, and the heavy stretch is how far up it the sound
// is filling it now.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values, value,
  foot, ironCurve
} from './kit/kit.js'

// How far along the curve the picture reaches either way, on the
// core's own scale where it is full at one: the same as the plugin's
// fill meter is a share of.
const SPAN = 3
// How far up and down the picture reaches.
const TALL = 1.3
// Holding one of these turns the curve purple.
const SHAPES = ['iron_material', 'iron_grip']
// And one of these the stretch the sound fills.
const FILLS = ['gain_in', 'iron_drive', 'iron_size', 'iron_source']

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// Where a standing current leaves the core resting, as the kit's
// transformer window has it.
export const leanOf = (drive, grip) =>
  grip * 0.35 / Math.max(1, drive * 4)

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const [left, right, top, bottom] = [34, width - 12, 12, height - 26]
  const mid = (top + bottom) / 2
  const across = (x) => (left + right) / 2 + x / SPAN * (right - left) / 2
  const up = (y) => mid - Math.max(-TALL, Math.min(TALL, y)) / TALL *
    (bottom - top) / 2
  const iron = ui.p.iron_material.plain / 100
  const lean = leanOf(ui.p.iron_drive.plain / 100, ui.p.iron_grip.plain / 100)
  const curve = (u) => ironCurve(u, 1, iron)
  const along = (from, to, n = 160) => Array.from({ length: n + 1 },
    (_, i) => from + (to - from) * i / n)
  const path = (xs, f) => {
    ctx.beginPath()
    xs.forEach((x, i) => (i ? ctx.lineTo : ctx.moveTo)
      .call(ctx, across(x), up(f(x))))
    ctx.stroke()
  }
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // The axes, through an empty core.
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, Math.round(mid) + 0.5)
  ctx.lineTo(right, Math.round(mid) + 0.5)
  ctx.moveTo(Math.round(across(0)) + 0.5, top)
  ctx.lineTo(Math.round(across(0)) + 0.5, bottom)
  ctx.stroke()

  // A core that never fills: flux is push.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 6])
  path(along(-TALL, TALL, 2), (x) => x)
  ctx.setLineDash([])

  // The whole curve.
  const shaping = SHAPES.includes(pen.touched)
  ctx.strokeStyle = shaping ? pen.accent : pen.soft
  ctx.lineWidth = 2
  path(along(-SPAN, SPAN, 240), curve)

  // How far the sound fills it now, round where the core rests.
  const fill = Math.max(0.02, ui.m.fill.value * SPAN)
  const filling = FILLS.includes(pen.touched) || shaping
  ctx.strokeStyle = filling ? pen.accent : pen.ink
  ctx.lineWidth = 4
  path(along(lean - fill, lean + fill), curve)
  ctx.fillStyle = filling ? pen.accent : pen.ink
  ctx.beginPath()
  ctx.arc(across(lean), up(curve(lean)), 4.5, 0, Math.PI * 2)
  ctx.fill()

  const font = fontOf()
  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ctx.fillText('Flux', 4, top + 10)
  const into = 'Push'
  ctx.fillText(into, right - ctx.measureText(into).width, height - 8)
  // How full the core is: 100% is where the curve has bent right over.
  ctx.fillStyle = filling ? pen.accent : pen.ink
  ctx.font = `500 13px ${font}`
  ctx.fillText(`Core ${Math.round(ui.m.fill.value * SPAN * 100)}% full`,
    left, height - 8)
}

const PRESETS = [
  {
    name: 'A little iron',
    tags: ['Gentle'],
    values: { iron_drive: 25, iron_size: 60, iron_material: 25 }
  },
  {
    name: 'Big nickel, pushed',
    tags: ['Strong'],
    values: { iron_drive: 60, iron_size: 40, iron_material: 10, gain_in: 6 }
  },
  {
    name: 'Small steel',
    tags: ['Bright'],
    values: { iron_drive: 50, iron_size: 200, iron_material: 100 }
  },
  {
    name: 'Gapped',
    tags: ['Clean'],
    values: { iron_drive: 40, iron_grip: 60, iron_material: 40 }
  },
  {
    name: 'Old line input',
    tags: ['Voice'],
    values: {
      iron_drive: 30,
      iron_source: 40,
      iron_top: 30,
      iron_ring: 60
    }
  }
]

mount((ui) => [
  glass(
    header(ui, { note: 'The kit\'s transformer, alone' }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The core\'s curve: how hard it is pushed along the ' +
          'bottom and how much flux it holds up the side, dashed for a ' +
          'core that never fills. The dot is where the core rests and ' +
          'the heavy stretch is how far the sound fills it now. Drag ' +
          'across for Drive, up for Iron',
        drag: { x: ui.p.iron_drive, y: ui.p.iron_material }
      }))),
  sheet(
    values(
      value(ui.p.iron_drive, { ui }),
      value(ui.p.iron_size, { ui }),
      value(ui.p.iron_material, { ui }),
      value(ui.p.iron_source, { ui }),
      value(ui.p.iron_grip, { ui }),
      value(ui.p.iron_top, { ui }),
      value(ui.p.iron_ring, { ui }),
      value(ui.p.mix, { ui })),
    foot(ui))
], { presets: PRESETS })
