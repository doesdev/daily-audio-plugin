// Shiver's editor. The glass shows the valve's grid and its ring. On
// the left, the grid itself: the fine wire wound between its two
// rods, dashed where it rests and solid where it is now, each
// half-turn bent as far as the wire is ringing. On the right, the
// ring over four seconds: dashed, how fast the wire alone would fall
// silent; soft, how fast it falls with the loop closed at these
// settings, flat along the top when the loop holds it up; and in
// columns, how far the wire has really moved, up to now.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values, value,
  foot, h, TRAIL, follows
} from './kit/kit.js'
import { fallen, loopGain, said } from './grid.js'

// Holding one of these turns what it shapes purple.
const WIRE = ['shake', 'pitch', 'ring', 'sway', 'ping', 'spread']
const RING = ['shake', 'ring', 'ping']

// The ring is drawn over the meters' four seconds, down to -60 dB.
const SECONDS = TRAIL / 30
const FLOOR = -60

// Half-turns of wire drawn between the rods.
const TURNS = 11

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// Text made to fit `room`: drawn smaller down to 10 pixels, and cut
// short past that, so it never runs out of its box.
const fitted = (ctx, text, font, room) => {
  const wide = (size, words) => {
    ctx.font = `${size}px ${font}`
    return ctx.measureText(words).width
  }
  const size = [12, 11, 10].find((s) => wide(s, text) <= room) ?? 10
  const cut = (words) => words.length < 2 || wide(size, words) <= room
    ? words
    : cut(words.slice(0, -2) + '…')
  ctx.font = `${size}px ${font}`
  return cut(text)
}

const settings = (ui) => ({
  ring: ui.p.ring.plain,
  gain: loopGain(ui.p.shake.plain / 100, ui.p.ping.plain / 100)
})

// The grid: two rods, and the wire wound from one to the other and
// back, each half-turn a leaf that bows in its middle as the wire
// rings, neighbours the opposite way.
const drawGrid = (ui, pen, box) => {
  const { ctx } = pen
  const { left, top, wide, tall } = box
  const rodL = left + wide * 0.16
  const rodR = left + wide * 0.84
  const step = tall / (TURNS + 1)
  const moved = ui.m.wire.value
  // A leaf bows at most a little less than the gap between turns.
  const most = step * 0.9
  const spread = ui.p.spread.plain / 100
  const leaf = (k, bow) => {
    const y0 = top + step * (k + 0.5)
    const y1 = y0 + step
    const n = 24
    ctx.beginPath()
    Array.from({ length: n + 1 }, (_, i) => i / n).forEach((s, i) => {
      const x = rodL + (rodR - rodL) * s
      // The leaf runs from one rod to the other a turn lower, and
      // bows most at its middle, as a wire held at both ends does.
      const y = y0 + (y1 - y0) * s + bow * Math.sin(Math.PI * s)
      i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)
    })
    ctx.stroke()
  }

  // The rods.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 3
  ctx.beginPath()
  ;[rodL, rodR].forEach((x) => {
    ctx.moveTo(Math.round(x) + 0.5, top)
    ctx.lineTo(Math.round(x) + 0.5, top + tall)
  })
  ctx.stroke()

  // At rest, dashed.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 5])
  Array.from({ length: TURNS }, (_, k) => leaf(k, 0))
  ctx.setLineDash([])

  // Now: each leaf bent as far as the wire has moved, neighbours the
  // other way, and with Spread the lower half (the right side's
  // valve) a little out of step with the upper.
  const held = WIRE.includes(pen.touched)
  ctx.strokeStyle = held ? pen.accent : pen.ink
  ctx.lineWidth = 2
  Array.from({ length: TURNS }, (_, k) => {
    const way = k % 2 ? -1 : 1
    const lower = k >= TURNS / 2 ? 1 - 0.6 * spread : 1
    return leaf(k, way * moved * most * lower)
  })

  const font = fontOf()
  const words = `Wire ${Math.round(moved * 100)}%`
  ctx.fillStyle = held ? pen.accent : pen.ink
  ctx.font = `500 13px ${font}`
  ctx.fillText(words, left + (wide - ctx.measureText(words).width) / 2,
    top + tall + 18)
}

// The ring over four seconds, on a dB scale.
const drawRing = (ui, pen, box) => {
  const { ctx } = pen
  const { right, top, bottom } = box
  const left = box.left + 40
  const floor = bottom - 22
  const x = (t) => left + (right - left) * t / SECONDS
  const y = (db) => top + (floor - top) * Math.min(1, db / FLOOR)
  const font = fontOf()
  const { ring, gain } = settings(ui)

  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ;[1, 2, 3].forEach((s) => {
    ctx.moveTo(Math.round(x(s)) + 0.5, top)
    ctx.lineTo(Math.round(x(s)) + 0.5, floor)
  })
  ;[0, -20, -40, -60].forEach((db) => {
    ctx.moveTo(left, Math.round(y(db)) + 0.5)
    ctx.lineTo(right, Math.round(y(db)) + 0.5)
  })
  ctx.stroke()

  // How far the wire has moved over the last four seconds, in
  // columns with gaps, up to now at the right.
  const trail = pen.trail(ui.m.wire)
  const moved = trail.length ? trail : [ui.m.wire.value]
  const wide = (right - left) / TRAIL
  ctx.fillStyle = pen.ink
  moved.forEach((travel, i) => {
    const db = travel > 0 ? 20 * Math.log10(travel) : FLOOR
    if (db <= FLOOR) return
    const at = right - (moved.length - i) * wide
    ctx.fillRect(at + 1, y(db), Math.max(1, wide - 2), floor - y(db))
  })

  // How a hit's ring falls: the wire alone dashed, the loop closed
  // solid.
  const fall = (lasts, from) => {
    ctx.beginPath()
    const t = Math.min(SECONDS, lasts * (-FLOOR) / 60)
    ctx.moveTo(x(0), y(from))
    ctx.lineTo(x(t), y(from + fallen(lasts, 0, t)))
    ctx.stroke()
  }
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 5])
  fall(ring, 0)
  ctx.setLineDash([])
  const held = RING.includes(pen.touched)
  ctx.strokeStyle = held ? pen.accent : pen.soft
  ctx.lineWidth = held ? 3 : 2.5
  if (gain >= 1) {
    ctx.beginPath()
    ctx.moveTo(x(0), y(0))
    ctx.lineTo(x(SECONDS), y(0))
    ctx.stroke()
  } else {
    fall(ring / (1 - gain), 0)
  }

  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ctx.fillText('0 dB', box.left, y(0) + 4)
  ctx.fillText('-60', box.left, y(FLOOR) + 4)
  ctx.fillStyle = held ? pen.accent : pen.ink
  const told = fitted(ctx, said(ring, gain), font, right - left - 4)
  ctx.fillText(told, left + 4, top - 6)
  // Now is named under where the columns end; a second mark that
  // would run into it is left out.
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  const now = 'Now'
  const nowAt = right - ctx.measureText(now).width
  ctx.fillText(now, nowAt, bottom - 4)
  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ;[1, 2, 3].forEach((s) => {
    const words = `${s} s`
    const wide = ctx.measureText(words).width
    if (x(s) + wide / 2 > nowAt - 8) return
    ctx.fillText(words, x(s) - wide / 2, bottom - 4)
  })
}

const draw = (ui) => (pen) => {
  const { width, height } = pen
  pen.ctx.lineJoin = 'round'
  pen.ctx.lineCap = 'round'
  const wide = Math.min((height - 44) * 1.15, width * 0.34)
  drawGrid(ui, pen, { left: 10, top: 12, wide, tall: height - 44 })
  drawRing(ui, pen, {
    left: wide + 34, right: width - 12, top: 26, bottom: height - 4
  })
}

const PRESETS = [
  {
    name: 'Shaken on the backbeat',
    tags: ['Drums', 'Rhythm'],
    values: { shake: 50, pitch: 2800, ring: 0.4, sway: 50, ping: 40 }
  },
  {
    name: 'A loose wire',
    tags: ['Gentle'],
    values: { sway: 100, shake: 70, ring: 1.2, ping: 20 }
  },
  {
    name: 'Low and wide',
    tags: ['Bass', 'Wide'],
    values: { pitch: 900, spread: 100, sway: 80 }
  },
  {
    name: 'On the edge',
    tags: ['Strong'],
    values: { shake: 70, ping: 55, ring: 0.6 }
  },
  {
    name: 'Howl',
    tags: ['Strong'],
    values: { shake: 100, ping: 70, sway: 30 }
  }
]

// The note under the name says what shakes the wire.
const shaking = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'The sidechain shakes the grid wire'
      : 'Its own loudspeaker shakes the grid wire'
  }
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: shaking(ui) }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The valve\'s grid wire, dashed at rest and solid as far ' +
          'as it is ringing now, and its ring over four seconds: dashed ' +
          'for the wire alone, solid with the loop closed, and in ' +
          'columns how far it has moved. Drag across for Ring, up for ' +
          'Shake',
        drag: { x: ui.p.ring, y: ui.p.shake }
      }))),
  sheet(
    values(
      value(ui.p.shake, { ui }),
      value(ui.p.pitch, { ui }),
      value(ui.p.ring, { ui }),
      value(ui.p.sway, { ui }),
      value(ui.p.ping, { ui }),
      value(ui.p.spread, { ui }),
      value(ui.p.mix, { ui })),
    foot(ui, follows(ui)))
], { presets: PRESETS })
