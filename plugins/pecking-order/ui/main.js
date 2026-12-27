// Pecking Order's editor. The glass shows what only this plugin has:
// the phrase last played, its notes as dashed bars where they fell and
// as high as they measure, and under it the same notes as they come
// back, solid and in line. A thread joins each note to its place, so
// the crossing of the threads is the sorting itself. Under each note
// coming back, a dot says where it stands from left to right.

import {
  mount, h, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, control, menu, follows, foot
} from './kit/kit.js'
import { laidOut, measured, modelled, phraseOf, said } from './order.js'

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const LINE = ['order', 'direction']
const GATHERS = ['notes', 'wait', 'sense']
const PLACES = [...LINE, 'rhythm', 'keep', 'first', 'fall', 'repeats']
const FIELD = ['fan']

const BAR = 9

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const { order, direction, rhythm, keep, fan, notes, repeats, fall } = ui.p
  const asked = Math.round(notes.plain)
  const live = phraseOf((key) => ui.m[key].value)
  const phrase = live ?? modelled(order.plain, asked)
  const { played, answered } = laidOut(phrase, {
    direction: direction.plain,
    rhythm: rhythm.plain,
    keep: keep.plain / 100,
    fan: fan.plain / 100
  })
  const inkOf = (keys, rest) => keys.includes(pen.touched) ? pen.accent : rest
  const font = fontOf()
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // Two bands, one over the other, with the threads between them.
  const [left, right, top] = [64, width - 4, 40]
  const field = 16
  const tall = (height - top - field) * 0.36
  const under = height - field - tall
  const x = (at) => left + at * (right - left)
  const y = (from, up) => from + 16 + (1 - up) * (tall - 16 - BAR)
  const box = (from, n) => ({
    x: x(n.at) + 1,
    y: y(from, n.up),
    w: Math.max(4, n.long * (right - left) - 3),
    h: BAR
  })
  const middle = (b) => b.x + Math.min(b.w / 2, 24)

  // In words: the order, and how often and how much quieter.
  ctx.font = `13px ${font}`
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'left'
  ctx.fillStyle = inkOf(LINE, pen.ink)
  const line = said(order.plain, direction.plain)
  ctx.fillText(line, 0, 14)
  const times = Math.round(repeats.plain)
  const told = [
    times > 1 ? `${times} times, each ${-fall.plain.toFixed(1)} dB down` : '',
    live ? '' : 'Nothing heard yet: a phrase shown'
  ].filter(Boolean).join('. ')
  ctx.fillStyle = pen.soft
  ctx.fillText(told, 0, 32)

  // The notes heard so far of the phrase to come, out of how many.
  const heard = Math.round(ui.m.gathered.value * 8)
  const dot = (i) => [right - 5 - (asked - 1 - i) * 15, 10]
  Array.from({ length: asked }, (_, i) => i).forEach((i) => {
    ctx.beginPath()
    ctx.arc(...dot(i), 4, 0, Math.PI * 2)
    ctx.fillStyle = ctx.strokeStyle = inkOf(GATHERS,
      i < heard ? pen.ink : pen.soft)
    ctx.lineWidth = 1.25
    i < heard ? ctx.fill() : ctx.stroke()
  })
  ctx.textAlign = 'right'
  ctx.fillStyle = pen.soft
  ctx.fillText('Next phrase', dot(0)[0] - 12, 14)

  // Which band is which.
  ctx.textAlign = 'left'
  ctx.font = `11px ${font}`
  ctx.fillText('Played', 0, top + tall / 2 + 8)
  ctx.fillText('Answered', 0, under + tall / 2 + 8)

  // A thread from each note to its place.
  const playing = phrase.sounding
  answered.forEach((n) => {
    const a = box(top, played[n.note])
    const b = box(under, n)
    const [from, to] = [[middle(a), a.y + BAR + 3], [middle(b), b.y - 15]]
    const bend = (to[1] - from[1]) * 0.45
    ctx.beginPath()
    ctx.moveTo(...from)
    ctx.bezierCurveTo(from[0], from[1] + bend, to[0], to[1] - bend, ...to)
    ctx.lineWidth = n.note === playing ? 2 : 1.25
    ctx.strokeStyle = inkOf(LINE, n.note === playing ? pen.ink : pen.soft)
    ctx.stroke()
  })

  // The notes as they were played, dashed.
  ctx.lineWidth = 1.5
  ctx.setLineDash([3, 4])
  ctx.strokeStyle = pen.soft
  played.forEach((n) => {
    const b = box(top, n)
    ctx.strokeRect(b.x + 0.75, b.y + 0.75, b.w - 1.5, b.h - 1.5)
  })
  ctx.setLineDash([])

  // And as they come back, the one sounding now in full and the rest
  // dim while one is.
  ctx.font = `11px ${font}`
  answered.forEach((n) => {
    const b = box(under, n)
    const rest = playing < 0 || playing === n.note ? pen.ink : pen.soft
    ctx.fillStyle = inkOf(PLACES, rest)
    ctx.fillRect(b.x, b.y, b.w, b.h)
    ctx.fillStyle = rest
    ctx.fillText(measured(order.plain, phrase.heights[n.note]), b.x, b.y - 4)

    // Where across the field it stands.
    const [from, wide, at] = [b.x, 22, height - 5]
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 2
    ctx.beginPath()
    ctx.moveTo(from + 1, at)
    ctx.lineTo(from + wide, at)
    ctx.stroke()
    ctx.fillStyle = inkOf(FIELD, rest)
    ctx.beginPath()
    ctx.arc(from + 1 + (n.lean + 1) / 2 * (wide - 1), at, 3, 0, Math.PI * 2)
    ctx.fill()
  })
  ctx.fillStyle = pen.soft
  ctx.fillText('Across', 0, height - 2)
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'Climbing echo',
    tags: ['Rhythm'],
    values: { order: 'Pitch', notes: 4, first: -3, fan: 50 }
  },
  {
    name: 'There and back',
    tags: ['Rhythm'],
    values: { direction: 'Turn', repeats: 3, fall: -5, fan: 100, keep: 80 }
  },
  {
    name: 'Drums in line',
    tags: ['Drums'],
    values: { notes: 8, keep: 60, first: -6, fan: 30, wait: 800 }
  },
  {
    name: 'Loudest last',
    tags: ['Slow'],
    values: { order: 'Loud', notes: 6, rhythm: 'Even', first: -4, fan: 70 }
  },
  {
    name: 'A pad cut by the beat',
    tags: ['Pads', 'Rhythm'],
    values: {
      key: 1, order: 'Bright', notes: 4, keep: 60, first: 0, fan: 100
    }
  },
  {
    name: 'Every note its own time',
    tags: ['Keys'],
    values: { order: 'Length', rhythm: 'Own', notes: 5, repeats: 2 }
  }
]

// The note under the name says what cuts the notes.
const cutBy = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'The sidechain\'s hits cut the notes'
      : 'Your last notes, back in order'
  }
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: cutBy(ui) }),
    stage(
      readouts(
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The phrase last played, its notes as dashed bars, and ' +
          'under it the same notes as they come back, solid and in ' +
          'order, a thread from each to its place. Drag across for ' +
          'Fan, up for Keep',
        drag: { x: ui.p.fan, y: ui.p.keep }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Order',
        handles: [ui.p.notes, ui.p.wait, ui.p.sense, ui.p.direction]
      },
      {
        name: 'Answer',
        handles: [ui.p.rhythm, ui.p.keep, ui.p.repeats, ui.p.fan]
      },
      {
        name: 'Level',
        handles: [ui.p.first, ui.p.fall, ui.p.mix, ui.p.output]
      }
    ], {
      render: (handle) => {
        if ([ui.p.direction, ui.p.rhythm].includes(handle)) {
          return menu(handle, { ui })
        }
        return value(handle, {
          ui, bipolar: [ui.p.output, ui.p.fan].includes(handle)
        })
      }
    }),
    foot(ui, control(ui.p.order, { ui }), follows(ui)))
], { presets: PRESETS })
