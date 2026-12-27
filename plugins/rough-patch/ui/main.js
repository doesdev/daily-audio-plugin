// Rough Patch's editor. The glass shows what only this plugin hears:
// the partials sounding now along a line of pitch, each a soft tick as
// tall as it is loud, and an arch in ink over every pair that rubs,
// as tall as that pair makes the sound rough. A semitone is a tangle
// of tall arches; a fifth a few low ones; a lone note none. Beside
// them, the reading on its scale, with From and To where the push
// starts and ends, and in words how hard the valve is pushed for it.
// With no sound yet, a semitone of an organ is drawn, softly.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values,
  value, foot, follows, h, tellSide, onSide
} from './kit/kit.js'
import { RESTING, RUB_TOP, amplitudes, pairs, pushAt } from './rub.js'

// What each held setting turns purple.
const READS = ['rise', 'fall']
const HEARS = ['key_from', 'key_to']
const PUSHES = ['smooth', 'rough', 'gain_in', 'tube_stage', 'tube_bias',
  'tube_grid']

// The line of pitch, in Hz, and how far under the loudest a partial
// is still drawn, in dB.
const [LOW_HZ, HIGH_HZ] = [40, 6000]
const FLOOR_DB = -40
// A pair rubbing this much of the reading, in percent, reaches the
// top of the glass; one under one percent is not drawn.
const [TALLEST, LEAST] = [40, 1]
// The narrowest an arch bulges, in pixels: a semitone is a hair wide
// on a line of six octaves, so its arch swells out past its feet.
const NARROWEST = 22
// How often the page asks the plugin's side for the partials, in ms.
const ASKS = 90

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const signed = (db) => `${db > 0.05 ? '+' : ''}${db.toFixed(1)} dB`

// Each line of words is the first of `choices` that fits `room`.
const fit = (ctx, room, choices) =>
  choices.find((said) => ctx.measureText(said).width <= room) ?? ''

const draw = (ui, latest) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const touched = pen.touched
  const told = latest()
  const resting = !told
  const partials = told ? told.partials : RESTING
  const found = amplitudes(partials)
  const rubbing = pairs(found).filter(({ rough }) => rough >= LEAST)

  const gauge = Math.max(46, Math.min(70, width * 0.09))
  const [left, right] = [8, width - gauge - 34]
  const [top, base] = [40, height - 34]
  const ticks = Math.max(18, (base - top) * 0.3)
  const x = (hz) => left + (right - left) *
    Math.log(hz / LOW_HZ) / Math.log(HIGH_HZ / LOW_HZ)

  // The line of pitch, and its octaves of a hundred.
  ctx.lineWidth = 1
  ctx.strokeStyle = pen.line
  ctx.beginPath()
  ctx.moveTo(left, Math.round(base) + 0.5)
  ctx.lineTo(right, Math.round(base) + 0.5)
  ctx.stroke()
  ctx.font = `12px ${font}`
  ctx.fillStyle = pen.soft
  ;[[50, '50'], [100, '100'], [200, '200'], [500, '500'], [1000, '1k'],
    [2000, '2k'], [5000, '5k Hz']].forEach(([hz, said]) => {
    const at = Math.round(x(hz)) + 0.5
    ctx.strokeStyle = pen.line
    ctx.beginPath()
    ctx.moveTo(at, base)
    ctx.lineTo(at, base + 5)
    ctx.stroke()
    const wide = ctx.measureText(said).width
    ctx.fillText(said, Math.min(right - wide, at - wide / 2), base + 19)
  })

  // The partials: a soft tick each, up from the line, as tall as it is
  // loud against the loudest.
  const loudest = partials.reduce((m, [, db]) => Math.max(m, db), -200)
  ctx.fillStyle = pen.soft
  partials.forEach(([hz, db]) => {
    if (hz < LOW_HZ || hz > HIGH_HZ) return
    const share = Math.max(0, 1 + (db - loudest) / -FLOOR_DB)
    const tall = Math.max(2, ticks * share)
    ctx.fillRect(Math.round(x(hz)) - 1, base - tall, 2, tall)
  })

  // The arches: one over each pair that rubs, as tall as its share of
  // the reading, the lightest first so the roughest lie on top.
  const room = base - ticks - top - 6
  const arching = HEARS.includes(touched)
  rubbing
    .slice()
    .sort((a, b) => a.rough - b.rough)
    .forEach(({ low, high, rough }) => {
      if (high > HIGH_HZ) return
      const [from, to] = [x(low), x(high)]
      const lift = room * Math.min(1, rough / TALLEST)
      const foot = base - ticks * 0.5
      ctx.strokeStyle = resting ? pen.soft : (arching ? pen.accent : pen.ink)
      ctx.lineWidth = rough >= TALLEST / 4 ? 2 : 1.25
      const swell = Math.max(0, (NARROWEST - (to - from)) / 2)
      ctx.beginPath()
      ctx.moveTo(from, foot)
      ctx.bezierCurveTo(from - swell, foot - lift * 1.33, to + swell,
        foot - lift * 1.33, to, foot)
      ctx.stroke()
    })

  // The reading on its scale: the column filled to now, From and To
  // across it.
  const [gLeft, gRight] = [width - gauge - 8, width - 8]
  const y = (rub) => base - (base - top) * Math.min(1, rub / RUB_TOP)
  ctx.font = `12px ${font}`
  ;[0, 100, 200, 300].forEach((rub) => {
    const line = Math.round(y(rub)) + 0.5
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(gLeft, line)
    ctx.lineTo(gRight, line)
    ctx.stroke()
    ctx.fillStyle = pen.soft
    const said = rub ? `${rub}` : '0%'
    ctx.fillText(said, gLeft - 6 - ctx.measureText(said).width, line + 4)
  })
  const rub = ui.m.rub.value * RUB_TOP
  const column = Math.max(6, gauge * 0.36)
  const middle = (gLeft + gRight) / 2
  ctx.fillStyle = READS.includes(touched) ? pen.accent : pen.ink
  if (rub > 0.5) {
    ctx.fillRect(Math.round(middle - column / 2), y(rub), Math.round(column),
      base - y(rub))
  }
  const mark = (key, at) => {
    const on = touched === key
    ctx.strokeStyle = on ? pen.accent : pen.ink
    ctx.lineWidth = on ? 2 : 1.5
    ctx.setLineDash(key === 'from' ? [3, 3] : [])
    const line = Math.round(y(at)) + 0.5
    ctx.beginPath()
    ctx.moveTo(gLeft, line)
    ctx.lineTo(gRight, line)
    ctx.stroke()
    ctx.setLineDash([])
  }
  mark('from', ui.p.from.plain)
  mark('to', ui.p.to.plain)

  // In words: how rough, and what that does to the valve.
  const push = pushAt(ui.p.smooth.plain, ui.p.rough.plain, ui.p.from.plain,
    ui.p.to.plain, rub)
  ctx.font = `500 13px ${font}`
  ctx.fillStyle = PUSHES.includes(touched) ? pen.accent : pen.ink
  const saying = resting
    ? fit(ctx, right - left, ['No sound yet: a semitone, as it would read',
      'No sound yet: a semitone', 'No sound yet'])
    : fit(ctx, right - left, [
      `Rough ${Math.round(rub)}%, pushed ${signed(push)}`,
      `${Math.round(rub)}%, ${signed(push)}`])
  ctx.fillText(saying, left, 16)
  const used = ctx.measureText(saying).width + 24
  ctx.font = `12px ${font}`
  ctx.fillStyle = pen.soft
  const key = fit(ctx, right - left - used,
    ['Arches: where the partials rub', 'Arches: rubbing', ''])
  ctx.fillText(key, right - ctx.measureText(key).width, 16)
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'Sour notes bite',
    tags: ['Keys', 'Strong'],
    values: { smooth: 0, rough: 15, from: 25, to: 125 }
  },
  {
    name: 'Sweet chords bloom',
    tags: ['Keys', 'Gentle'],
    values: { smooth: 15, rough: -6, from: 25, to: 125, tube_stage: 'Triode' }
  },
  {
    name: 'A gentle edge on the rub',
    tags: ['Gentle'],
    values: { smooth: 0, rough: 6, from: 40, to: 160, rise: 120, fall: 600 }
  },
  {
    name: 'Two voices out of tune',
    tags: ['Strong'],
    values: { smooth: 0, rough: 18, from: 15, to: 80, rise: 20, fall: 200 }
  },
  {
    name: 'The pad drives the guitar',
    tags: ['Guitar', 'Pads'],
    values: { key: 1, smooth: 3, rough: 20, from: 30, to: 150 }
  }
]

// The note under the name says whose harmony is read.
const reading = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'It grits up where the sidechain\'s notes rub'
      : 'A valve that grits up where the notes rub'
  }
  ui.p.key.on(show)
  show()
  return note
}

// The partials as the plugin's side last told them. The page asks, so
// nothing piles up for an editor that is shut.
const listening = () => {
  let told = null
  onSide((said) => { if (said?.partials) told = said })
  window.setInterval(() => tellSide({ partials: true }), ASKS)
  return () => told
}

mount((ui) => [
  glass(
    header(ui, { note: reading(ui) }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui, listening()), {
        label: 'The partials sounding now along a line of pitch, and an ' +
          'arch over each pair that rubs, as tall as that pair is rough. ' +
          'Beside them, how rough the sound reads, with From and To. ' +
          'Drag up for Rough, across for To',
        drag: { x: ui.p.to, y: ui.p.rough }
      }))),
  sheet(
    values(
      value(ui.p.smooth, { ui }),
      value(ui.p.rough, { ui }),
      value(ui.p.from, { ui }),
      value(ui.p.to, { ui }),
      value(ui.p.rise, { ui }),
      value(ui.p.fall, { ui }),
      value(ui.p.mix, { ui })),
    foot(ui, follows(ui)))
], { presets: PRESETS })
