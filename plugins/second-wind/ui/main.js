// Second Wind's editor. The glass shows what only this plugin has: the
// ring of the sound falling, over the last four seconds, and the hits
// coming again as it falls. The ring is dashed, since it is what was
// heard. The line it is falling toward, Depth under where it last
// stood, steps down each time a hit comes again; the hits heard are
// dim marks and the hits played again solid columns. Above it, in
// words, how fast the ring is falling and so how often the hit comes.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, foot
} from './kit/kit.js'
import {
  AGAIN, FLOOR_DB, HEARD, fallingAt, heard, modelled, saidOf
} from './wind.js'

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const STEPS = ['depth']
const HITS = ['repeats', 'first', 'fall', 'length', 'tone', 'spread']
const HEARS = ['sense']
// Lines across the glass, in dB.
const MARKS = [-12, -36]
// The ring the glass shows while nothing is playing: struck at -6 dB
// and falling 15 dB a second.
const SHOWN = { fromDb: -6, dbPerSecond: 15, hitAt: 0.35 }

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const depth = ui.p.depth.plain
  const repeats = Math.round(ui.p.repeats.plain)
  const live = heard(pen.trail(ui.m.ring), pen.trail(ui.m.next),
    pen.trail(ui.m.event))
  const playing = live.some((m) => m.ring !== null || m.event > 0)
  const moments = playing
    ? live
    : modelled({ depth, repeats, ...SHOWN })
  const falling = playing ? fallingAt(moments) : SHOWN.dbPerSecond
  const [left, right, top, bottom] = [46, width, 34, height - 8]
  const y = (db) => bottom - (db - FLOOR_DB) / -FLOOR_DB * (bottom - top)
  const step = (right - left) / Math.max(1, moments.length)
  const x = (i) => right - (moments.length - i) * step + step / 2
  const inkOf = (keys, rest) => keys.includes(pen.touched) ? pen.accent : rest
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // Lines across, with their levels in the margin beside them.
  ctx.font = `11px ${font}`
  ctx.lineWidth = 1
  ctx.textBaseline = 'middle'
  MARKS.forEach((db) => {
    ctx.strokeStyle = pen.line
    ctx.beginPath()
    ctx.moveTo(left, Math.round(y(db)) + 0.5)
    ctx.lineTo(right, Math.round(y(db)) + 0.5)
    ctx.stroke()
    ctx.fillStyle = pen.soft
    ctx.fillText(`${db} dB`, 0, y(db))
  })
  ctx.textBaseline = 'alphabetic'

  // The hits heard: dim marks the height of the glass.
  ctx.strokeStyle = inkOf(HEARS, pen.soft)
  ctx.lineWidth = 1
  ctx.setLineDash([2, 4])
  moments.forEach((m, i) => {
    if (m.event !== HEARD) return
    ctx.beginPath()
    ctx.moveTo(x(i), top)
    ctx.lineTo(x(i), bottom)
    ctx.stroke()
  })

  // The ring, dashed: what was heard.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1.75
  ctx.setLineDash([3, 5])
  ctx.beginPath()
  moments.forEach((m, i) => {
    if (m.ring === null) return
    const before = moments[i - 1]?.ring
    ;(before === null || before === undefined ? ctx.moveTo : ctx.lineTo)
      .call(ctx, x(i), y(m.ring))
  })
  ctx.stroke()
  ctx.setLineDash([])

  // The line the ring is falling toward, a step down each time the
  // hit comes again.
  ctx.strokeStyle = inkOf(STEPS, pen.ink)
  ctx.lineWidth = 2
  moments.forEach((m, i) => {
    if (m.next === null) return
    const at = y(m.next)
    ctx.beginPath()
    ctx.moveTo(x(i) - step / 2, at)
    ctx.lineTo(x(i) + step / 2, at)
    ctx.stroke()
  })

  // The hits played again: a column from where the ring stood.
  ctx.fillStyle = inkOf(HITS, pen.ink)
  moments.forEach((m, i) => {
    if (m.event !== AGAIN) return
    const from = y(m.ring ?? FLOOR_DB)
    const tall = Math.min(22, from - top)
    ctx.fillRect(x(i) - 1.5, from - tall, 3, tall)
    ctx.beginPath()
    ctx.arc(x(i), from - tall, 3.5, 0, Math.PI * 2)
    ctx.fill()
  })

  // In words: how fast the ring falls and how often the hit comes.
  ctx.font = `500 13px ${font}`
  ctx.fillStyle = inkOf(STEPS, pen.ink)
  const said = saidOf(depth, falling)
  ctx.fillText(playing ? said : `${said} (a ring shown)`, 0, 16)
  ctx.font = `11px ${font}`
  ctx.fillStyle = pen.soft
  const key = 'dashed: the ring'
  ctx.fillText(key, right - ctx.measureText(key).width - 2, 16)
}

const PRESETS = [
  {
    name: 'Ghosts on the beat',
    tags: ['Drums', 'Rhythm'],
    values: { depth: 9, repeats: 2, first: -6, fall: -6, mix: 100 }
  },
  {
    name: 'Picked again',
    tags: ['Guitar'],
    values: { depth: 6, repeats: 6, first: -4, fall: -2, length: 60 }
  },
  {
    name: 'Piano, struck once more',
    tags: ['Keys'],
    values: { depth: 18, repeats: 1, first: -8, length: 120, tone: 6000 }
  },
  {
    name: 'Wide picks, darker',
    tags: ['Guitar', 'Wide'],
    values: { depth: 8, repeats: 8, spread: 100, tone: 3000, fall: -1.5 }
  },
  {
    name: 'Long hits, half in',
    tags: ['Drums'],
    values: { depth: 12, repeats: 3, length: 180, mix: 50 }
  }
]

mount((ui) => [
  glass(
    header(ui, { note: 'The hit again, each time the ring falls' }),
    stage(
      readouts(
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The last four seconds: the ring of the sound, dashed, ' +
          'the line it is falling toward, the hits heard as dim marks ' +
          'and the hits played again as columns. Drag up and down for ' +
          'Depth',
        drag: { y: ui.p.depth }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Again',
        handles: [ui.p.depth, ui.p.repeats, ui.p.first, ui.p.fall]
      },
      {
        name: 'Hit',
        handles: [ui.p.length, ui.p.tone, ui.p.spread, ui.p.sense]
      },
      { name: 'Out', handles: [ui.p.mix, ui.p.output] }
    ], {
      render: (handle) => value(handle, { ui })
    }),
    foot(ui))
], { presets: PRESETS })
