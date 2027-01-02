// Kit Sides' editor. The glass shows what the sound is made of: a bar
// for its middle and a bar for its sides, each soft as far as that
// half came in and solid as far as it is going out, so the picture
// says what every setting is doing. Under them, the last four seconds
// of both, soft and solid the same way: the middle in columns going
// up, the sides in columns going down. A sound in the middle has
// nothing below the line; a wide one has as much below as above.

import {
  mount, glass, header, stage, column, listen, readouts, meter, picture,
  sheet, values, value, foot, TRAIL
} from './kit/kit.js'
import { changed, heldBy, outSaid, said } from './halves.js'

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const [left, right] = [44, width - 12]
  const font = fontOf()
  const {
    balance, listen, sides_from: from, sides_taken: taken,
    sides_makeup: makeup, output, bypass
  } = ui.p
  const moved = changed({
    balance: balance.plain,
    listen: listen.plain,
    sides_from: from.plain,
    sides_taken: taken.plain,
    sides_makeup: makeup.plain,
    output: output.plain,
    bypass: bypass.plain
  })
  const held = heldBy(pen.touched)
  const span = right - left

  // Now: a bar for each half. Soft is how loud it came in; solid is
  // how loud it is going out.
  const bar = (name, half, came, goes, y) => {
    const tall = 14
    ctx.fillStyle = pen.line
    ctx.fillRect(left, y, span, tall)
    ctx.fillStyle = pen.soft
    ctx.fillRect(left, y, span * Math.min(came, 1), tall)
    ctx.fillStyle = held[half] ? pen.accent : pen.ink
    ctx.fillRect(left, y, span * Math.min(goes, 1), tall)
    // Turned up, the solid bar covers the soft one: a notch says where
    // the soft one ends.
    if (came > 0 && span * (Math.min(goes, 1) - came) > 3) {
      ctx.fillStyle = pen.line
      ctx.fillRect(left + span * came - 1, y, 2, tall)
    }
    ctx.fillStyle = pen.ink
    ctx.font = `500 13px ${font}`
    ctx.fillText(`${name} ${said(came)}`, left, y - 7)
    if (moved[half]) {
      const out = outSaid(came, goes)
      ctx.fillStyle = held[half] ? pen.accent : pen.soft
      ctx.font = `12px ${font}`
      ctx.fillText(out, right - ctx.measureText(out).width, y - 7)
    }
  }
  bar('Middle', 'mid', ui.m.mid.peak, ui.m.mid_out.peak, 24)
  bar('Sides', 'side', ui.m.side.peak, ui.m.side_out.peak, 70)
  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ctx.fillText('-60', left, 100)
  const full = '0 dB'
  ctx.fillText(full, right - ctx.measureText(full).width, 100)

  // Before now: each half over four seconds, the middle in columns
  // going up and the sides in columns going down.
  const [top, bottom] = [118, height - 20]
  const mid = (top + bottom) / 2
  const tall = (bottom - top) / 2
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, Math.round(mid) + 0.5)
  ctx.lineTo(right, Math.round(mid) + 0.5)
  ctx.stroke()
  const wide = span / TRAIL
  const columns = (handle, way, colour) => {
    const trail = pen.trail(handle)
    const levels = trail.length ? trail : [handle.value]
    ctx.fillStyle = colour
    levels.forEach((level, i) => {
      if (level <= 0) return
      const at = right - (levels.length - i) * wide
      const h = Math.max(1, level * tall)
      ctx.fillRect(at + 1, way < 0 ? mid - h : mid + 1, Math.max(1, wide - 2),
        h)
    })
  }
  columns(ui.m.mid, -1, pen.soft)
  columns(ui.m.mid_out, -1, pen.ink)
  columns(ui.m.side, 1, pen.soft)
  columns(ui.m.side_out, 1, pen.ink)
  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ctx.fillText('Mid', 4, mid - 6)
  ctx.fillText('Side', 4, mid + 16)
  ctx.fillText('4 s ago', left, height - 4)
  const now = 'Now'
  ctx.fillText(now, right - ctx.measureText(now).width, height - 4)
}

const PRESETS = [
  {
    name: 'Bass in the middle',
    tags: ['Bass'],
    values: { sides_from: 120 }
  },
  {
    name: 'A little narrower',
    tags: ['Narrow'],
    values: { balance: -30 }
  },
  {
    name: 'A little wider',
    tags: ['Wide'],
    values: { balance: 30, sides_from: 100 }
  },
  {
    name: 'Mono',
    tags: ['Narrow'],
    values: { balance: -100 }
  }
]

mount((ui) => [
  glass(
    header(ui, { note: 'The kit\'s middle and sides, alone' }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        readouts(
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' }))),
      picture(ui, draw(ui), {
        label: 'What the sound is made of: a bar for its middle and one ' +
          'for its sides, soft as far as each came in and solid as far ' +
          'as it goes out, and under them the last four seconds, the ' +
          'middle up and the sides down. Drag across for Balance',
        drag: { x: ui.p.balance }
      }))),
  sheet(
    values(
      value(ui.p.balance, { ui, bipolar: true }),
      value(ui.p.sides_from, { ui }),
      value(ui.p.output, { ui, bipolar: true })),
    foot(ui))
], { presets: PRESETS })
