// Kit Meters' editor. The glass is the meter: three bars, for how
// loud the sound is right now (momentary), over the last three
// seconds (short term) and since the count began (integrated), each
// with its figure in LUFS, and a line down all three at the Target.
// The first two have a mark at the highest they have been. Under
// them, how far the loudness has moved (the range), how far the peak
// stands over it (PLR) and how high the wave has reached (the true
// peak). Between the two is the whole of the song so far: how the
// loudness went from where the count began, with the Target across it,
// and at its right how often each loudness was heard.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, values, value,
  toggle, foot, tellSide, onSide
} from './kit/kit.js'
import {
  NOTHING, against, clocked, have, highestSaid, reading, said, spreadIn, taken,
  wentAt
} from './told.js'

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
// What the song is drawn between, and how wide its spread is.
const [SONG_FROM, SONG_TO] = [-40, 0]
const SPREAD_WIDE = 64
// How often the page asks how the loudness went, in milliseconds. It
// asks and is not told, so nothing piles up for an editor that is shut.
const ASKS = 100

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// The whole of the song, from `top` to `foot`.
const drawSong = (pen, { went, point, target, held }, box) => {
  const { ctx } = pen
  const { left, right, top, foot, font } = box
  const end = right - SPREAD_WIDE - 12
  const y = (lufs) => foot - (foot - top) *
    Math.max(0, Math.min(1, (lufs - SONG_FROM) / (SONG_TO - SONG_FROM)))
  ctx.fillStyle = pen.line
  ctx.fillRect(left, foot, end - left, 1)
  ctx.fillRect(end + 12, foot, SPREAD_WIDE, 1)
  const { each, seconds, stretches } = went
  const x = (i) =>
    left + (end - left) * Math.min(1, i * each / 10 / Math.max(seconds, 0.1))
  // The loudest moments behind, and how high the short term went in
  // front of them, up from the foot, so it is a body and not a
  // thread. What is over the Target is the brightest. Each is one shape,
  // so no seams show between the stretches.
  const body = (of, colour, floor = SONG_FROM) => {
    ctx.fillStyle = colour
    ctx.beginPath()
    ctx.moveTo(left, y(floor))
    stretches.forEach((stretch, i) => {
      const at = y(Math.max(floor, of(stretch) ?? floor))
      ctx.lineTo(x(i), at)
      ctx.lineTo(x(i + 1), at)
    })
    ctx.lineTo(x(stretches.length), y(floor))
    ctx.fill()
  }
  body(([, , moment]) => moment, pen.line)
  body(([, high]) => high, pen.soft)
  body(([, high]) => high, pen.ink, Math.max(SONG_FROM, target))
  spreadIn(went, SONG_FROM, SONG_TO).forEach(({ lufs, share }) => {
    ctx.fillStyle = lufs >= target ? pen.ink : pen.soft
    ctx.fillRect(end + 12, y(lufs + 1), Math.max(1, share * SPREAD_WIDE),
      Math.max(1, y(lufs) - y(lufs + 1) - 0.5))
  })

  ctx.strokeStyle = held ? pen.accent : pen.ink
  ctx.lineWidth = held ? 2 : 1.5
  ctx.setLineDash([3, 4])
  ctx.beginPath()
  ctx.moveTo(left, Math.round(y(target)) + 0.5)
  ctx.lineTo(right, Math.round(y(target)) + 0.5)
  ctx.stroke()
  ctx.setLineDash([])

  // Where the pointer is: when that was and how loud.
  const under = point && point.y >= top - 18 && point.y <= foot + 18 &&
    point.x >= left && point.x <= end && stretches.length
    ? (point.x - left) / (end - left)
    : null
  ctx.font = `12px ${font}`
  ctx.fillStyle = pen.soft
  ctx.fillText(stretches.length ? '0:00' : 'The song so far', left, foot + 15)
  const long = clocked(seconds)
  if (stretches.length) {
    ctx.fillText(long, end - ctx.measureText(long).width, foot + 15)
    ctx.fillText('How often', end + 12, foot + 15)
  }
  if (under === null) return
  ctx.fillStyle = pen.ink
  ctx.fillRect(Math.round(point.x), top, 1, foot - top)
  const words = wentAt(went, under)
  const wide = ctx.measureText(words).width
  const start = left + ctx.measureText('0:00').width + 12
  const last = end - ctx.measureText(long).width - 12 - wide
  if (last < start) return
  ctx.fillText(words, Math.max(start, Math.min(last, point.x - wide / 2)),
    foot + 15)
}

const draw = (ui, song) => (pen) => {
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
  const first = 22
  const thick = 8
  const gap = Math.max(34, Math.min(44, (height - first) / 7))

  rows.forEach(([name, handle, row, top]) => {
    const y = first + row * gap
    const value = reading(handle.value, QUIETEST, LOUDEST)
    const strong = row === 2
    ctx.fillStyle = pen.line
    ctx.fillRect(left, y, span, thick)
    if (value !== null) {
      ctx.fillStyle = strong ? pen.ink : pen.soft
      ctx.fillRect(left, y, across(value) - left, thick)
    }
    const highest = top ? reading(top.value, QUIETEST, LOUDEST) : null
    if (highest !== null) {
      ctx.fillStyle = pen.ink
      ctx.fillRect(Math.max(left, across(highest) - 2), y, 2, thick)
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
  const foot = first + 2 * gap + thick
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
    foot + 16)
  ctx.fillStyle = pen.soft
  ctx.fillText(`${FROM}`, left, foot + 16)
  drawSong(pen, { ...song(), target, held },
    { left, right, top: foot + 28, foot: height - 44, font })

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

// How the loudness went as the page has it, and where the pointer is
// over it.
const listening = () => {
  let went = NOTHING
  let point = null
  onSide((said) => { if (said?.stretches) went = taken(went, said) })
  const ask = () => tellSide({ have: have(went) })
  ask()
  window.setInterval(ask, ASKS)
  return {
    song: () => ({ went, point }),
    over: (el) => {
      el.addEventListener('pointermove', (event) => {
        const box = el.getBoundingClientRect()
        const scale = el.offsetWidth / box.width
        point = {
          x: (event.clientX - box.left) * scale,
          y: (event.clientY - box.top) * scale
        }
        el.refresh()
      })
      el.addEventListener('pointerleave', () => {
        point = null
        el.refresh()
      })
      return el
    }
  }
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

const pictured = (ui) => {
  const { song, over } = listening()
  return over(picture(ui, draw(ui, song), {
    label: 'How loud the sound is, in LUFS: now, over three seconds ' +
      'and since the count began, with a dashed line at the ' +
      'Target and a mark at the highest of the first two. Under them ' +
      'how the loudness went over the whole song so far and how often ' +
      'each loudness was heard, then the loudness range, the true peak ' +
      'and how far it is over the loudness. Drag across for Target',
    drag: { x: ui.p.target }
  }))
}

mount((ui) => [
  glass(
    header(ui, { note: 'The kit\'s loudness meter, alone' }),
    stage(
      readouts(
        // What goes out is what came in, and it is of what goes out
        // that clipped samples are counted.
        meter(ui.m.level, { title: 'Peak' })),
      pictured(ui))),
  sheet(
    values(
      value(ui.p.target, { ui })),
    foot(ui, toggle(ui.p.restart, { ui })))
], { presets: PRESETS })
