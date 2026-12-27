// Tickler's editor. The glass shows what only this plugin has: what
// the tank hears and what it does about it. Above, the track's
// spectrum, dashed, with the tank's tuning drawn into it as a peak as
// narrow as Ring makes it. Below, the last four seconds on one line
// of time: the tank's pulses as columns, and over them, dashed, how
// much of the track was at its pitch, so the pulses can be seen to
// close up when the track plays the note.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, groups,
  value, menu, foot, choice, spectrum
} from './kit/kit.js'
import {
  acrossOf, buildsOf, hzAt, passes, said, saidShort, tankQ
} from './tickler.js'

// What tunes the tank, and what sets its pace: holding one turns that
// part of the picture purple.
const TUNING = ['tuned', 'ring']
const PACE = [
  'regen', 'leak', 'charge', 'quench', 'rounds', 'spread', 'tie', 'gain_in'
]
// The spectrum's floor and top, in dB.
const LOW_DB = -84
const HIGH_DB = -6
// How much of the glass the spectrum takes, the room for words between,
// and the gap between two columns of pulses.
const SPLIT = 0.5
const WORDS = 26
const GAP = 2

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const tuned = ui.p.tuned.plain
  const q = tankQ(ui.p.ring.plain, tuned)
  const tuneInk = TUNING.includes(pen.touched) ? pen.accent : pen.ink
  const paceInk = PACE.includes(pen.touched) ? pen.accent : pen.ink
  const [left, right, top] = [0, width, 10]
  const split = Math.round(top + (height - top) * SPLIT)
  const x = (hz) => left + acrossOf(hz) * (right - left)
  const yDb = (db) => split - 16 -
    clamp((db - LOW_DB) / (HIGH_DB - LOW_DB), 0, 1) * (split - 16 - top)
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // The floor of the spectrum and three pitches on it.
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, Math.round(yDb(LOW_DB)) + 0.5)
  ctx.lineTo(right, Math.round(yDb(LOW_DB)) + 0.5)
  ctx.stroke()
  // Its pitch under the peak, and two more where they leave it room.
  ctx.font = `500 12px ${font}`
  const name = `${Math.round(tuned)} Hz`
  const nameWidth = ctx.measureText(name).width
  const nameAt = clamp(x(tuned) - nameWidth / 2, left, right - nameWidth)
  ctx.fillStyle = tuneInk
  ctx.fillText(name, nameAt, split - 2)
  ctx.font = `11px ${font}`
  ctx.fillStyle = pen.soft
  ;[[100, '100 Hz'], [1000, '1 kHz']].forEach(([hz, text]) => {
    const at = x(hz) + 4
    const width = ctx.measureText(text).width
    const clear = at > nameAt + nameWidth + 8 || at + width < nameAt - 8
    if (clear) ctx.fillText(text, at, split - 2)
  })

  // The track, dashed: what goes in.
  const input = pen.signal?.input
  if (input?.length) {
    const bands = spectrum(input)
    const rate = pen.signal.rate
    const size = bands.length * 2
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 1.25
    ctx.setLineDash([2, 5])
    ctx.beginPath()
    Array.from({ length: Math.ceil(right - left) / 3 + 1 }, (_, i) => i * 3)
      .forEach((px, i) => {
        const k = Math.round(hzAt(px / (right - left)) * size / rate)
        const db = bands[clamp(k, 1, bands.length - 1)]
        ;(i ? ctx.lineTo : ctx.moveTo).call(ctx, left + px, yDb(db))
      })
    ctx.stroke()
    ctx.setLineDash([])
  }

  // The tank's tuning: a peak as narrow as it is tuned, its top at
  // its pitch, drawn as what the tank lets in.
  const peakTop = top + 6
  const peakBase = yDb(LOW_DB)
  ctx.strokeStyle = tuneInk
  ctx.lineWidth = 2.25
  ctx.beginPath()
  Array.from({ length: Math.ceil((right - left) / 2) + 1 }, (_, i) => i * 2)
    .forEach((px, i) => {
      const db = 20 * Math.log10(passes(tuned, q, hzAt(px / (right - left))))
      const y = peakBase - clamp(1 + db / 48, 0, 1) * (peakBase - peakTop)
      ;(i ? ctx.lineTo : ctx.moveTo).call(ctx, left + px, y)
    })
  ctx.stroke()
  ctx.fillStyle = tuneInk
  ctx.beginPath()
  ctx.arc(x(tuned), peakTop, 5, 0, Math.PI * 2)
  ctx.fill()

  // The last four seconds: the tank's pulses as columns, with a gap
  // between each, and over them, dashed, the track at its pitch.
  const swings = pen.trail(ui.m.swing)
  const heard = pen.trail(ui.m.heard)
  const [lower, floor] = [split + WORDS, height - 2]
  const n = Math.max(1, swings.length)
  const step = (right - left) / 120
  const from = right - n * step
  ctx.fillStyle = pen.line
  ctx.fillRect(left, floor - 1, right - left, 1)
  ctx.fillStyle = paceInk
  swings.forEach((v, i) => {
    const tall = clamp(v, 0, 1) * (floor - lower)
    if (tall < 0.5) return
    ctx.beginPath()
    ctx.roundRect(from + i * step, floor - tall, Math.max(1, step - GAP),
      tall, 1.5)
    ctx.fill()
  })
  if (heard.length > 1) {
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 1.5
    ctx.setLineDash([2, 5])
    ctx.beginPath()
    const hn = heard.length
    heard.forEach((v, i) => {
      const y = floor - clamp(v, 0, 1) * (floor - lower)
      ;(i ? ctx.lineTo : ctx.moveTo).call(ctx,
        right - (hn - i) * step + step / 2, y)
    })
    ctx.stroke()
    ctx.setLineDash([])
  }

  // What it comes to, in words, between the two.
  const builds = buildsOf(swings)
  ctx.font = `500 12px ${font}`
  const whole = said(builds, ui.p.quench.plain > 0)
  const text = ctx.measureText(whole).width <= (right - left) / 2
    ? whole
    : saidShort(builds)
  ctx.fillStyle = PACE.includes(pen.touched) ? pen.accent : pen.soft
  ctx.fillText(text, left, split + 16)
  ctx.font = `11px ${font}`
  ctx.fillStyle = pen.soft
  const key = 'dashed: the track at its pitch'
  ctx.fillText(key, right - ctx.measureText(key).width, split + 16)
}

const PRESETS = [
  {
    name: 'Tickled by the A',
    tags: ['Keys'],
    values: { tuned: 110, regen: 500, leak: 150, charge: 2, ring: 15 }
  },
  {
    name: 'Slow swell',
    tags: ['Slow'],
    values: { regen: 400, leak: 400, ring: 40, mix: 40 }
  },
  {
    name: 'Motorboat',
    tags: ['Strong'],
    values: { regen: 600, leak: 60, charge: 1, ring: 10 }
  },
  {
    name: 'Rings with it, never alone',
    tags: ['Keys', 'Gentle'],
    values: { regen: 80, ring: 120, mix: 35 }
  },
  {
    name: 'Walking sides',
    tags: ['Wide'],
    values: { tie: 0, spread: 100, leak: 250 }
  },
  {
    name: 'Eighths, when it is played',
    tags: ['Rhythm', 'Keys'],
    values: { quench: '1/8', regen: 150, leak: 10, tuned: 110, mix: 60 }
  },
  {
    name: 'Sixteenths across the sides',
    tags: ['Rhythm', 'Wide'],
    values: { quench: '1/16', regen: 250, leak: 10, tie: 0, spread: 100 }
  }
]

mount((ui) => [
  glass(
    header(ui, { note: 'A valve the track tickles into pulsing' }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'Above, the track\'s spectrum, dashed, and the tank\'s ' +
          'tuning as a peak. Below, the last four seconds: the tank\'s ' +
          'pulses as columns and, dashed, how much of the track was at ' +
          'its pitch. Drag across for the pitch it is tuned to, up for ' +
          'Regeneration',
        drag: { x: ui.p.tuned, y: ui.p.regen }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Tank',
        handles: [ui.p.tuned, ui.p.regen, ui.p.ring, ui.p.mix]
      },
      {
        name: 'Grid',
        handles: [ui.p.leak, ui.p.charge, ui.p.quench, ui.p.rounds]
      },
      { name: 'Sides', handles: [ui.p.spread, ui.p.tie] }
    ], {
      render: (handle) => (handle.row.kind === 'list'
        ? menu(handle, { ui })
        : value(handle, { ui }))
    }),
    foot(ui, choice(ui.p.tube_stage, { ui })))
], { presets: PRESETS })
