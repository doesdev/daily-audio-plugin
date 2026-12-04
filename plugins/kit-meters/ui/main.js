// Kit Meters' editor. The glass is the meter: three bars, for how
// loud the sound is right now (momentary), over the last three
// seconds (short term) and since the count began (integrated), each
// with its figure in LUFS, and a line down all three at the Target.
// Under them, how far the loudness has moved (the range) and how
// high the wave has reached (the true peak).

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, values, value,
  toggle, foot
} from './kit/kit.js'

// What the plugin's meters run between: the same numbers as in
// src/lib.rs.
const [QUIETEST, LOUDEST] = [-70, 5]
const WIDEST = 30
const [LOWEST, HIGHEST] = [-60, 6]
// What the bars are drawn between.
const [FROM, TO] = [-50, 0]
// A true peak over this is going to clip somewhere down the line.
const TOO_HIGH = -1

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// A meter's share back as the reading it was sent for; nought is
// nothing at all.
export const reading = (share, from, to) =>
  share <= 0 ? null : from + share * (to - from)

export const said = (value, unit, places = 1) =>
  value === null ? 'Nothing yet' : `${value.toFixed(places)} ${unit}`

// How far off the target a reading is, in words.
export const against = (value, target) => {
  if (value === null) return ''
  const off = value - target
  if (Math.abs(off) < 0.5) return 'on target'
  return `${Math.abs(off).toFixed(1)} ${off > 0 ? 'over' : 'under'}`
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const [left, right] = [12, width - 12]
  const span = right - left
  const across = (lufs) =>
    left + span * Math.max(0, Math.min(1, (lufs - FROM) / (TO - FROM)))
  const target = ui.p.target.plain
  const held = pen.touched === 'target'
  const rows = [
    ['Momentary', ui.m.momentary, 0],
    ['Short term', ui.m.short, 1],
    ['Integrated', ui.m.integrated, 2]
  ]
  const top = 26
  const gap = Math.min(58, (height - top - 54) / 3)

  rows.forEach(([name, handle, row]) => {
    const y = top + row * gap
    const value = reading(handle.value, QUIETEST, LOUDEST)
    const strong = row === 2
    ctx.fillStyle = pen.line
    ctx.fillRect(left, y, span, 14)
    if (value !== null) {
      ctx.fillStyle = strong ? pen.ink : pen.soft
      ctx.fillRect(left, y, across(value) - left, 14)
    }
    ctx.fillStyle = pen.ink
    ctx.font = `500 13px ${font}`
    ctx.fillText(name, left, y - 7)
    const words = said(value, 'LUFS')
    ctx.font = `${strong ? 600 : 500} ${strong ? 15 : 13}px ${font}`
    ctx.fillText(words, right - ctx.measureText(words).width, y - 7)
    if (strong && value !== null) {
      const off = against(value, target)
      ctx.fillStyle = held ? pen.accent : pen.soft
      ctx.font = `12px ${font}`
      ctx.fillText(off, left + ctx.measureText(name).width + 60, y - 7)
    }
  })

  // The target, down all three.
  const x = Math.round(across(target)) + 0.5
  const foot = top + 2 * gap + 14
  ctx.strokeStyle = held ? pen.accent : pen.ink
  ctx.lineWidth = held ? 2 : 1.5
  ctx.setLineDash([3, 4])
  ctx.beginPath()
  ctx.moveTo(x, top - 4)
  ctx.lineTo(x, foot + 4)
  ctx.stroke()
  ctx.setLineDash([])
  ctx.fillStyle = held ? pen.accent : pen.soft
  ctx.font = `12px ${font}`
  const aim = `Target ${target}`
  const fits = x + 6 + ctx.measureText(aim).width < right
  ctx.fillText(aim, fits ? x + 6 : x - 6 - ctx.measureText(aim).width,
    foot + 18)
  ctx.fillStyle = pen.soft
  ctx.fillText(`${FROM}`, left, foot + 18)

  // The range and the true peak.
  const range = reading(ui.m.range.value, 0, WIDEST)
  const peak = reading(ui.m.true_peak.value, LOWEST, HIGHEST)
  const base = height - 6
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  ctx.fillText(`Range ${said(range, 'LU')}`, left, base)
  const high = peak !== null && peak > TOO_HIGH
  const told = `True peak ${said(peak, 'dB')}${high ? ', too high' : ''}`
  ctx.fillText(told, right - ctx.measureText(told).width, base)
}

const PRESETS = [
  { name: 'Streaming, -14', values: { target: -14 } },
  { name: 'Broadcast in Europe, -23', values: { target: -23 } },
  { name: 'Broadcast in America, -24', values: { target: -24 } },
  { name: 'Podcast, -16', values: { target: -16 } }
]

mount((ui) => [
  glass(
    header(ui, { note: 'The kit\'s loudness meter, alone' }),
    stage(
      readouts(
        meter(ui.m.input, { title: 'Peak' })),
      picture(ui, draw(ui), {
        label: 'How loud the sound is, in LUFS: now, over three seconds ' +
          'and since the count began, with a dashed line at the ' +
          'Target, and under them the loudness range and the true ' +
          'peak. Drag across for Target',
        drag: { x: ui.p.target }
      }))),
  sheet(
    values(
      value(ui.p.target, { ui })),
    foot(ui, toggle(ui.p.restart, { ui })))
], { presets: PRESETS })
