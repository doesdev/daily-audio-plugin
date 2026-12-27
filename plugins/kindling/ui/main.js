// Kindling's editor. The glass shows what only this instrument has:
// every key's heat over the last few seconds, against the line where
// its valve can hold a note up and the line its heater brings it to.
// A key is drawn heavy where it is over the line and its note carries
// itself, and thin where it is only warming up to it or cooling away
// from it, so a cold key is seen climbing to the line before it
// sounds, a chord on a sagging supply seen climbing slower, and a key
// let go seen sinking under it.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, foot, TRAIL
} from './kit/kit.js'
import { SHOWN_HEAT, heatOf, nameOf, said, saidShort, stretchesOf } from
  './heat.js'

// What moves the keys' heat: holding one turns the keys purple. What
// moves the edge turns the edge; the heater turns its own line.
const HEAT = ['warm', 'cool', 'supply', 'touch']
const EDGE = ['regen', 'tube_bias', 'tube_grid', 'tube_stage']
const VOICES = 8
// Room at the right for each key's name, under the keys for the words,
// and at the left for the lines' names.
const NAMES = 64
const UNDER = 30
const LABELS = 58
// How far apart two names must be to stand on lines of their own.
const ROW = 15

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const range = (n) => Array.from({ length: n }, (_, i) => i)

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const [left, right, top, bottom] = [LABELS, width - NAMES, 14, height - UNDER]
  const y = (heat) => bottom -
    Math.max(0, Math.min(SHOWN_HEAT, heat)) / SHOWN_HEAT * (bottom - top)
  const trailOf = (prefix) =>
    range(VOICES).map((v) => pen.trail(ui.m[`${prefix}${v + 1}`]))
  const keys = trailOf('key')
  const notes = stretchesOf(keys, trailOf('heat'))
  const readings = Math.max(1, ...keys.map((trail) => trail.length))
  const step = (right - left) / Math.max(1, TRAIL - 1)
  const x = (at) => right - (readings - 1 - at) * step
  // Nought until the sound has said where its valve holds.
  const edge = ui.m.edge.value > 0 ? heatOf(ui.m.edge.value) : null
  const heater = ui.p.heater.plain / 100
  const font = fontOf()
  const keysInk = HEAT.includes(pen.touched) ? pen.accent : pen.ink
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // Cold at the foot, the heater's line, and the edge the valve holds
  // a note up over, each named at the left.
  ctx.font = `11px ${font}`
  const lines = [
    [0, 'cold', pen.line, [], pen.soft],
    [heater, 'heater', pen.touched === 'heater' ? pen.accent : pen.line,
      [3, 5], pen.touched === 'heater' ? pen.accent : pen.soft],
    [edge, 'holds', EDGE.includes(pen.touched) ? pen.accent : pen.soft,
      [], EDGE.includes(pen.touched) ? pen.accent : pen.soft]
  ]
  lines.forEach(([heat, text, stroke, dash, words]) => {
    if (heat === null || !(heat < SHOWN_HEAT)) return
    const at = Math.round(y(heat)) + 0.5
    ctx.strokeStyle = stroke
    ctx.lineWidth = 1
    ctx.setLineDash(dash)
    ctx.beginPath()
    ctx.moveTo(left, at)
    ctx.lineTo(right, at)
    ctx.stroke()
    ctx.setLineDash([])
    ctx.fillStyle = words
    ctx.fillText(text, 0, at + 4)
  })

  // Each key: its heat thin all the way, and heavy where it is over
  // the edge and its note holds itself up.
  notes.forEach(({ points }) => {
    ctx.strokeStyle = keysInk
    ctx.globalAlpha = 0.5
    ctx.lineWidth = 1.25
    ctx.beginPath()
    points.forEach((p, n) => n
      ? ctx.lineTo(x(p.at), y(p.heat))
      : ctx.moveTo(x(p.at), y(p.heat)))
    ctx.stroke()
    ctx.globalAlpha = 1
    ctx.lineWidth = 3
    points.forEach((p, n) => {
      const before = points[n - 1]
      if (!before || edge === null || before.heat < edge || p.heat < edge) {
        return
      }
      ctx.beginPath()
      ctx.moveTo(x(before.at), y(before.heat))
      ctx.lineTo(x(p.at), y(p.heat))
      ctx.stroke()
    })
  })

  // The keys sounding now, each marked where its heat stands, and
  // named there; names that would sit on each other share a line.
  const now = notes
    .filter(({ points }) => points[points.length - 1].at === readings - 1)
    .map(({ key, points }) => {
      const heat = points[points.length - 1].heat
      return { key, heat, at: y(heat) }
    })
    .sort((a, b) => a.at - b.at)
  now.forEach(({ at, heat }) => {
    ctx.fillStyle = keysInk
    ctx.strokeStyle = keysInk
    ctx.lineWidth = 1.5
    ctx.beginPath()
    ctx.arc(right, at, 3.5, 0, Math.PI * 2)
    return edge !== null && heat >= edge ? ctx.fill() : ctx.stroke()
  })
  ctx.font = `500 12px ${font}`
  const rows = now.reduce((rows, note) => {
    const last = rows[rows.length - 1]
    return last && note.at - last[0].at < ROW
      ? [...rows.slice(0, -1), [...last, note]]
      : [...rows, [note]]
  }, [])
  rows.forEach((row) => {
    const names = row.map((note) => nameOf(note.key))
    const text = names.length > 2
      ? `${names[0]} +${names.length - 1}`
      : names.join(' ')
    const at = row.reduce((sum, note) => sum + note.at, 0) / row.length
    ctx.fillStyle = pen.soft
    ctx.fillText(text, right + 10, Math.min(bottom, Math.max(top + 8, at + 4)))
  })
  if (!notes.length) {
    ctx.fillStyle = pen.soft
    ctx.font = `13px ${font}`
    ctx.fillText('Play: each key\'s heat is drawn here as it warms and cools',
      left + 4, (y(0) + y(Math.min(heater, SHOWN_HEAT))) / 2 + 4)
  }
  if (edge === null) return

  // Under the keys, in words: the newest key and where the valve holds.
  const newest = notes.reduce((most, note) =>
    !most || note.points[0].at > most.points[0].at ? note : most, null)
  ctx.font = `500 12px ${font}`
  const whole = said(edge, newest)
  const text = ctx.measureText(whole).width <= width ? whole : saidShort(edge)
  const told = [...HEAT, ...EDGE, 'heater'].includes(pen.touched)
  ctx.fillStyle = told ? pen.accent : pen.soft
  ctx.fillText(text, width - ctx.measureText(text).width, height - 8)
}

const PRESETS = [
  {
    name: 'Switched on',
    tags: ['Slow'],
    values: {}
  },
  {
    name: 'Slow to warm, starved',
    tags: ['Slow', 'Strong'],
    values: { warm: 2, heater: 85, plate: 100 }
  },
  {
    name: 'One supply for all',
    tags: ['Mix'],
    values: { supply: 100, warm: 1, touch: 100 }
  },
  {
    name: 'Lingers as it cools',
    tags: ['Slow'],
    values: { cool: 8, regen: 240, warm: 0.3 }
  },
  {
    name: 'Run hot',
    tags: ['Strong'],
    values: { heater: 125, regen: 260, warm: 0.2, plate: 40 }
  },
  {
    name: 'Never quite warm',
    tags: ['Gentle'],
    values: { heater: 72, plate: 90, touch: 80 }
  }
]

mount((ui) => [
  glass(
    header(ui, { note: 'Every key switches on a valve' }),
    stage(
      readouts(meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'Every key\'s heat over the last few seconds, from cold ' +
          `at the foot to ${Math.round(SHOWN_HEAT * 100)}% of its working ` +
          'heat at the top, against the line its heater brings it to ' +
          'and the line its valve holds a note up over: heavy where ' +
          'the note holds, thin while it warms or cools'
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Heat',
        handles: [ui.p.heater, ui.p.warm, ui.p.cool, ui.p.supply]
      },
      {
        name: 'Valve',
        handles: [ui.p.regen, ui.p.ring, ui.p.plate]
      },
      {
        name: 'Keys',
        handles: [ui.p.touch, ui.p.output]
      }
    ], {
      render: (handle) => handle === ui.p.output
        ? value(handle, { ui, bipolar: true })
        : value(handle, { ui })
    }),
    foot(ui))
], { presets: PRESETS })
