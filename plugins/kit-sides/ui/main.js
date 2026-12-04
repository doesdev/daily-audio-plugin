// Kit Sides' editor. The glass shows what the sound is made of: a bar
// for its middle and a bar for its sides, each soft as far as that
// half came in and solid as far as it is going out, so the picture
// says what Listen and Balance are doing. Under them, the last four
// seconds: the middle in columns going up, the sides in columns going
// down. A sound in the middle has nothing below the line; a wide one
// has as much below as above.

import {
  mount, glass, header, stage, column, listen, readouts, meter, picture,
  sheet, values, value, foot, TRAIL
} from './kit/kit.js'

// The levels are drawn down to this.
const FLOOR = -60

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// A meter's 0 to 1 as dB, the way the kit's meters run: -60 to 0.
export const dbOf = (fraction) => FLOOR * (1 - fraction)

const said = (fraction) => fraction <= 0
  ? 'silent'
  : `${Math.round(dbOf(fraction))} dB`

// How much of each half is let through, as the kit's balance has it:
// one side of centre turns the other half down, squared so the first
// half of the travel is gentle.
export const lets = (balance, heard) => {
  const down = (by) => (1 - Math.max(0, by)) ** 2
  return {
    mid: heard === 2 ? 0 : down(balance),
    side: heard === 1 ? 0 : down(-balance)
  }
}

// How long a bar is for a level let through by `gain`: the level's
// own length less what the gain takes off, on the same dB scale.
export const lengthOf = (fraction, gain) => gain <= 0
  ? 0
  : Math.max(0, fraction + 20 * Math.log10(gain) / -FLOOR)

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const [left, right] = [44, width - 12]
  const font = fontOf()
  const through = lets(ui.p.balance.plain / 100, ui.p.listen.plain)
  const held = ['balance', 'listen'].includes(pen.touched)
  const span = right - left

  // Now: a bar for each half. Soft is how loud it came in; solid is
  // how much of that is going out.
  const bar = (name, handle, gain, y) => {
    const tall = 14
    ctx.fillStyle = pen.line
    ctx.fillRect(left, y, span, tall)
    ctx.fillStyle = pen.soft
    ctx.fillRect(left, y, span * handle.value, tall)
    ctx.fillStyle = held ? pen.accent : pen.ink
    ctx.fillRect(left, y, span * lengthOf(handle.value, gain), tall)
    ctx.fillStyle = pen.ink
    ctx.font = `500 13px ${font}`
    ctx.fillText(`${name} ${said(handle.value)}`, left, y - 7)
    if (gain < 1) {
      const out = gain <= 0
        ? 'not heard'
        : `${Math.round(20 * Math.log10(gain))} dB going out`
      ctx.fillStyle = held ? pen.accent : pen.soft
      ctx.font = `12px ${font}`
      ctx.fillText(out, right - ctx.measureText(out).width, y - 7)
    }
  }
  bar('Middle', ui.m.mid, through.mid, 24)
  bar('Sides', ui.m.side, through.side, 70)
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
  const columns = (handle, way, share) => {
    const trail = pen.trail(handle)
    const levels = trail.length ? trail : [handle.value]
    ctx.fillStyle = share >= 1 ? pen.ink : pen.soft
    ctx.globalAlpha = share <= 0 ? 0.35 : 1
    levels.forEach((level, i) => {
      if (level <= 0) return
      const at = right - (levels.length - i) * wide
      const h = Math.max(1, level * tall)
      ctx.fillRect(at + 1, way < 0 ? mid - h : mid + 1, Math.max(1, wide - 2),
        h)
    })
    ctx.globalAlpha = 1
  }
  columns(ui.m.mid, -1, through.mid)
  columns(ui.m.side, 1, through.side)
  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ctx.fillText('Mid', 4, mid - 6)
  ctx.fillText('Side', 4, mid + 16)
  ctx.fillText('4 s ago', left, height - 4)
  const now = 'Now'
  ctx.fillText(now, right - ctx.measureText(now).width, height - 4)
}

const PRESETS = [
  { name: 'Bass in the middle', values: { sides_from: 120 } },
  { name: 'A little narrower', values: { balance: -30 } },
  { name: 'A little wider', values: { balance: 30, sides_from: 100 } },
  { name: 'Mono', values: { balance: -100 } }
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
