// Kit Meters' editor. The glass is the meter: three bars, for how
// loud the sound is right now (momentary), over the last three
// seconds (short term) and since the count began (integrated), each
// with its figure in LUFS, and a line down all three at the Target.
// The first two have a mark at the highest they have been. Under
// them, how far the loudness has moved (the range), how far the peak
// stands over it (PLR) and how high the wave has reached (the true
// peak).

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, values, value,
  toggle, foot
} from './kit/kit.js'
import { against, highestSaid, reading, said } from './told.js'

// What the plugin's meters run between: the same numbers as in
// src/lib.rs.
const [QUIETEST, LOUDEST] = [-70, 5]
const WIDEST = 30
const [LOWEST, HIGHEST] = [-60, 6]
const [LEAST, MOST] = [-10, 50]
// What the bars are drawn between.
const [FROM, TO] = [-50, 0]
// A true peak over this is going to clip somewhere down the line.
const TOO_HIGH = -1

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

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
    ['Momentary', ui.m.momentary, 0, ui.m.top_momentary],
    ['Short term', ui.m.short, 1, ui.m.top_short],
    ['Integrated', ui.m.integrated, 2]
  ]
  // What is said beside each name begins at one place in all three.
  ctx.font = `500 13px ${font}`
  const beside = left + 24 +
    Math.max(...rows.map(([name]) => ctx.measureText(name).width))
  const first = 26
  const gap = Math.min(58, (height - first - 54) / 3)

  rows.forEach(([name, handle, row, top]) => {
    const y = first + row * gap
    const value = reading(handle.value, QUIETEST, LOUDEST)
    const strong = row === 2
    ctx.fillStyle = pen.line
    ctx.fillRect(left, y, span, 14)
    if (value !== null) {
      ctx.fillStyle = strong ? pen.ink : pen.soft
      ctx.fillRect(left, y, across(value) - left, 14)
    }
    const highest = top ? reading(top.value, QUIETEST, LOUDEST) : null
    if (highest !== null) {
      ctx.fillStyle = pen.ink
      ctx.fillRect(Math.max(left, across(highest) - 2), y, 2, 14)
    }
    ctx.fillStyle = pen.ink
    ctx.font = `500 13px ${font}`
    ctx.fillText(name, left, y - 7)
    const words = said(value, 'LUFS')
    ctx.font = `${strong ? 600 : 500} ${strong ? 15 : 13}px ${font}`
    ctx.fillText(words, right - ctx.measureText(words).width, y - 7)
    ctx.fillStyle = strong && held ? pen.accent : pen.soft
    ctx.font = `12px ${font}`
    ctx.fillText(strong ? against(value, target) : highestSaid(highest),
      beside, y - 7)
  })

  // The target, down all three.
  const x = Math.round(across(target)) + 0.5
  const foot = first + 2 * gap + 14
  ctx.strokeStyle = held ? pen.accent : pen.ink
  ctx.lineWidth = held ? 2 : 1.5
  ctx.setLineDash([3, 4])
  ctx.beginPath()
  ctx.moveTo(x, first - 4)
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

  // The range, how far the peak stands over the loudness, and the
  // true peak.
  const range = reading(ui.m.range.value, 0, WIDEST)
  const peak = reading(ui.m.true_peak.value, LOWEST, HIGHEST)
  const over = reading(ui.m.plr.value, LEAST, MOST)
  const base = height - 6
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  ctx.fillText(`Range ${said(range, 'LU')}`, left, base)
  // From one place, so a longer figure moves nothing.
  ctx.fillText(`PLR ${said(over, 'LU')}`, left + span * 0.36, base)
  const high = peak !== null && peak > TOO_HIGH
  const told = `True peak ${said(peak, 'dB')}${high ? ', too high' : ''}`
  ctx.fillText(told, right - ctx.measureText(told).width, base)
}

const PRESETS = [
  {
    name: 'Streaming, -14',
    tags: ['Music'],
    values: { target: -14 }
  },
  {
    name: 'Broadcast in Europe, -23',
    tags: ['Broadcast'],
    values: { target: -23 }
  },
  {
    name: 'Broadcast in America, -24',
    tags: ['Broadcast'],
    values: { target: -24 }
  },
  {
    name: 'Podcast, -16',
    tags: ['Speech'],
    values: { target: -16 }
  }
]

mount((ui) => [
  glass(
    header(ui, { note: 'The kit\'s loudness meter, alone' }),
    stage(
      readouts(
        // What goes out is what came in, and it is of what goes out
        // that clipped samples are counted.
        meter(ui.m.level, { title: 'Peak' })),
      picture(ui, draw(ui), {
        label: 'How loud the sound is, in LUFS: now, over three seconds ' +
          'and since the count began, with a dashed line at the ' +
          'Target and a mark at the highest of the first two, and under ' +
          'them the loudness range, the true peak and how far it is over ' +
          'the loudness. Drag across for Target',
        drag: { x: ui.p.target }
      }))),
  sheet(
    values(
      value(ui.p.target, { ui })),
    foot(ui, toggle(ui.p.restart, { ui })))
], { presets: PRESETS })
