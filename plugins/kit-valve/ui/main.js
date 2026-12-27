// Kit Valve's editor. The glass shows the valve's curve, as the kit
// has it: what goes in along the bottom, what comes out up the side.
// Dashed is a plain wire, which gives back what it is given. The
// curve is the valve; the dot is where it rests, and the heavy
// stretch is how far along it the sound is swinging now.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values, value,
  choice, foot, tubeCurve
} from './kit/kit.js'

// How far along the curve the picture reaches either way: the same
// as the plugin's swing meter is a share of.
const SPAN = 4
// How far up and down the picture reaches.
const TALL = 2
// Holding one of these turns the curve purple.
const SHAPES = ['tube_stage', 'tube_bias', 'tube_grid', 'tube_feedback']
// And one of these the stretch the sound swings over.
const SWINGS = ['gain_in', 'tube_bias', 'tube_bloom', 'tube_sag']

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// The valve as it is set: what comes out for what goes in, with what
// its resting point alone would give taken off, as the valve does.
export const curveOf = (stage, bias, grid) => {
  const rest = tubeCurve(bias, grid, stage)
  return (x) => tubeCurve(x + bias, grid, stage) - rest
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const [left, right, top, bottom] = [34, width - 12, 12, height - 26]
  const mid = (top + bottom) / 2
  const across = (x) => (left + right) / 2 + x / SPAN * (right - left) / 2
  const up = (y) => mid - Math.max(-TALL, Math.min(TALL, y)) / TALL *
    (bottom - top) / 2
  const bias = ui.p.tube_bias.plain / 100
  const curve = curveOf(
    ui.p.tube_stage.plain, bias, ui.p.tube_grid.plain / 100
  )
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

  // The axes, through where the valve rests.
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, Math.round(mid) + 0.5)
  ctx.lineTo(right, Math.round(mid) + 0.5)
  ctx.moveTo(Math.round(across(0)) + 0.5, top)
  ctx.lineTo(Math.round(across(0)) + 0.5, bottom)
  ctx.stroke()

  // A plain wire: out is in.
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

  // How far the sound swings along it now, and where it rests.
  const swing = Math.max(0.02, ui.m.swing.value) * SPAN
  const swinging = SWINGS.includes(pen.touched) || shaping
  ctx.strokeStyle = swinging ? pen.accent : pen.ink
  ctx.lineWidth = 4
  path(along(-swing, swing), curve)
  ctx.fillStyle = swinging ? pen.accent : pen.ink
  ctx.beginPath()
  ctx.arc(across(0), up(0), 4.5, 0, Math.PI * 2)
  ctx.fill()

  const font = fontOf()
  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ctx.fillText('Out', 4, top + 10)
  const into = 'In'
  ctx.fillText(into, right - ctx.measureText(into).width, height - 8)
  // How much of the way to the picture's edge the sound reaches.
  ctx.fillStyle = swinging ? pen.accent : pen.ink
  ctx.font = `500 13px ${font}`
  ctx.fillText(`Swing ${Math.round(ui.m.swing.value * 100)}%`, left,
    height - 8)
}

const PRESETS = [
  {
    name: 'A little warm',
    tags: ['Gentle'],
    values: {
      tube_stage: 'Triode', tube_bias: 25, tube_grid: 30, tube_bloom: 10
    }
  },
  {
    name: 'Open pentode',
    tags: ['Strong'],
    values: { tube_stage: 'Pentode', tube_bias: 0, tube_grid: 15, gain_in: 6 }
  },
  {
    name: 'Starved',
    tags: ['Strong'],
    values: {
      tube_stage: 'Triode', tube_bias: -60, tube_grid: 70, tube_sag: 40
    }
  },
  {
    name: 'Held straight',
    tags: ['Clean'],
    values: { tube_stage: 'Strapped', tube_feedback: 60, gain_in: 9 }
  },
  {
    name: 'Pushed and blooming',
    tags: ['Strong', 'Slow'],
    values: {
      tube_stage: 'Pentode',
      tube_grid: 30,
      tube_bloom: 50,
      tube_sag: 30,
      gain_in: 12
    }
  }
]

mount((ui) => [
  glass(
    header(ui, { note: 'The kit\'s valve, alone' }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The valve\'s curve: what goes in along the bottom and ' +
          'what comes out up the side, dashed for a plain wire. The dot ' +
          'is where the valve rests and the heavy stretch is how far ' +
          'the sound swings along it now. Drag across for Input, up ' +
          'for Bias',
        drag: { x: ui.p.gain_in, y: ui.p.tube_bias }
      }))),
  sheet(
    values(
      value(ui.p.tube_bias, { ui, bipolar: true }),
      value(ui.p.tube_grid, { ui }),
      value(ui.p.tube_bloom, { ui }),
      value(ui.p.tube_feedback, { ui }),
      value(ui.p.tube_sag, { ui }),
      value(ui.p.tube_glow, { ui }),
      value(ui.p.mix, { ui })),
    foot(ui, choice(ui.p.tube_stage, { ui })))
], { presets: PRESETS })
