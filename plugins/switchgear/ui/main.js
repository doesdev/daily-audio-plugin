// Switchgear's editor. The glass shows the one thing this plugin
// does: the core's lean over time. In the soft line, the shape one
// standard strike draws at these settings, rising as the strike is
// weighed in and relaxing away over Settle. In ink, the lean the core
// has really held over the last Settle, up to now at the right. Both
// are on one scale of time: the window is Settle wide for each.
// Dragging the picture is the two settings that shape it: across for
// Settle, up for Inrush.

/* global getComputedStyle */

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values,
  value, foot, h, follows
} from './kit/kit.js'
import { strike, lately } from './core.js'

// Holding one of these turns the model purple: each shapes it.
const SHAPED = ['inrush', 'settle']

// The top of the picture: one, the furthest the core can lean, which
// is what the Inrush meter reads.
const FULL = 1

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

// A tick step of 1, 2 or 5 times a power of ten, so the window holds
// a few of them and none is crowded. The tenfold is always found, so
// a step is never nothing.
const tickStep = (span) => {
  const base = Math.pow(10, Math.floor(Math.log10(span / 5)))
  return [1, 2, 5, 10].map((multiplier) => multiplier * base)
    .find((step) => span / step <= 6)
}

// A time as its label: milliseconds under a second, seconds over.
const said = (ms) => (ms < 1000 ? `${ms} ms` : `${ms / 1000} s`)

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'
  const settle = ui.p.settle.plain
  const left = 48
  const right = width - 14
  const top = 26
  const bottom = height - 24
  const xOf = (t) => left + (right - left) * t / settle
  const yOf = (reading) => bottom - (bottom - top) * reading
  const font = fontOf()

  // The grid: a line at each tick of time, and at half and full lean.
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  const step = tickStep(settle)
  ctx.beginPath()
  for (let t = step; t < settle; t += step) {
    ctx.moveTo(Math.round(xOf(t)) + 0.5, top)
    ctx.lineTo(Math.round(xOf(t)) + 0.5, bottom)
  }
  ctx.moveTo(left, Math.round(yOf(FULL)) + 0.5)
  ctx.lineTo(right, Math.round(yOf(FULL)) + 0.5)
  ctx.stroke()
  ctx.setLineDash([2, 4])
  ctx.beginPath()
  ctx.moveTo(left, Math.round(yOf(0.5)) + 0.5)
  ctx.lineTo(right, Math.round(yOf(0.5)) + 0.5)
  ctx.stroke()
  ctx.setLineDash([])

  // The shape one strike draws at these settings.
  const held = SHAPED.includes(pen.touched)
  ctx.strokeStyle = held ? pen.accent : pen.soft
  ctx.lineWidth = held ? 2.5 : 2
  ctx.beginPath()
  strike({ inrush: ui.p.inrush.plain, settle }).forEach(
    ([t, reading], i) => (i ? ctx.lineTo : ctx.moveTo)
      .call(ctx, xOf(t), yOf(reading)))
  ctx.stroke()

  // What the core has really held over the last Settle, up to now at
  // the right, a millisecond as wide as the model's.
  const readings = pen.trail(ui.m.lean)
  const shown = lately(
    readings.length ? readings : [ui.m.lean.value], settle)
  ctx.strokeStyle = pen.ink
  ctx.lineWidth = 2.5
  ctx.beginPath()
  shown.forEach(([t, reading], i) => (i ? ctx.lineTo : ctx.moveTo)
    .call(ctx, xOf(t), yOf(reading)))
  ctx.stroke()
  const nowY = yOf(shown[shown.length - 1][1])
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

  // The words: what the soft line is, how far up is, and the times.
  ctx.fillStyle = pen.soft
  ctx.font = `11px ${font}`
  ctx.textAlign = 'right'
  ctx.fillText('Full', left - 6, yOf(FULL) + 4)
  ctx.fillText('Upright', left - 6, bottom + 4)
  ctx.textAlign = 'center'
  for (let t = step; t < settle; t += step) {
    ctx.fillText(said(t), xOf(t), bottom + 16)
  }
  ctx.textAlign = 'start'
  ctx.font = `500 13px ${font}`
  const now = ctx.measureText('Now').width
  fitted(ctx, `One strike, and the lean over the last ${said(settle)}`,
    font, right - left - now - 12)
    .forEach(([text, size]) => {
      ctx.font = `${size}px ${font}`
      ctx.fillText(text, left, 15)
    })
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  ctx.fillText('Now', right - now, 15)
}

// What it ships with: each a way of using the inrush.
const PRESETS = [
  {
    name: 'Weight on every hit',
    tags: ['Drums', 'Strong'],
    values: { inrush: 100, settle: 400, iron_drive: 60 }
  },
  {
    name: 'Gone before the next',
    tags: ['Drums', 'Quick'],
    values: { inrush: 90, settle: 60, iron_drive: 60 }
  },
  {
    name: 'The kick leans the bass',
    tags: ['Bass', 'Drums'],
    values: { inrush: 85, settle: 900, iron_drive: 50 }
  },
  {
    name: 'Only a little of it',
    tags: ['Drums', 'Gentle'],
    values: { inrush: 50, settle: 250, mix: 35 }
  }
]

// The note under the name says what switches the core.
const switching = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'The sidechain\'s hits lean the core'
      : 'Each hit leans the core the way it struck'
  }
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: switching(ui) }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The lean over time. In the soft line, the shape one ' +
          'strike draws at these settings; in ink, the lean the core ' +
          'has really held over the last Settle, up to now at the ' +
          'right, on the same scale of time. Drag across for Settle, ' +
          'up for Inrush',
        drag: { x: ui.p.settle, y: ui.p.inrush }
      }))),
  sheet(
    values(
      value(ui.p.inrush, { ui }),
      value(ui.p.settle, { ui }),
      value(ui.p.sense, { ui }),
      value(ui.p.mix, { ui })),
    foot(ui, follows(ui)))
], { presets: PRESETS })
