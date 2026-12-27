// Henry's editor. The glass shows what only this plugin has: two
// peaks an octave apart, dotted where they rest and solid where the
// core has them now, with where they have just been behind them,
// fainter; the stretch each can cover, from at rest to core full;
// and the core under them as one bar. Nothing moves them but the
// note.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values,
  value, control, foot, coilBandDb, coilHardAt
} from './kit/kit.js'
import {
  acrossOf, before, hardWith, hzAt, peaksOf, peaksWith, placeOf, said,
  saidShort
} from './henry.js'

const peaksDb = peaksWith(coilBandDb)
const hardOf = hardWith(coilHardAt)

// What fills the core: holding one turns the picture purple, since
// the picture is then what is being touched.
const CORE = ['coil_drive', 'coil_size', 'coil_iron', 'gain_in']
// How many dB the picture shows over nothing, and how far down the
// glass nothing is.
const SPAN = 18
const ZERO = 0.76
// How tall the core's bar is, with the room under the curve it takes.
const BAR = 14
const UNDER = 46
// How strongly each moment before now is drawn, oldest first.
const FAINT = [0.12, 0.2, 0.3]

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// The peaks as they are set, from the page's settings.
const setOf = (ui) => ({
  rest: ui.p.rest.plain,
  peak: ui.p.peak.plain,
  upper: ui.p.upper.plain,
  q: ui.p.q.plain
})

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const [left, right, top, bottom] = [0, width, 8, height - UNDER]
  const zero = top + (bottom - top) * ZERO
  const x = (hz) => left + acrossOf(hz) * (right - left)
  const y = (db) => zero - db * (zero - top) / SPAN
  const set = setOf(ui)
  const rests = peaksOf(set).map((band) => band.hz)
  const full = Math.min(1, Math.max(0, ui.m.core.value))
  const hard = hardOf(full)
  const moved = hard > 1.02
  const ink = CORE.includes(pen.touched) ? pen.accent : pen.ink
  const font = fontOf()
  const line = (fn) => {
    ctx.beginPath()
    Array.from({ length: Math.ceil((right - left) / 2) + 1 }, (_, i) => i * 2)
      .forEach((px, i) => (i ? ctx.lineTo : ctx.moveTo)
        .call(ctx, left + px, y(fn(hzAt(px / (right - left))))))
    ctx.stroke()
  }
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // Nothing, as a line across, and three pitches.
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, Math.round(zero) + 0.5)
  ctx.lineTo(right, Math.round(zero) + 0.5)
  ctx.stroke()
  ctx.font = `11px ${font}`
  ctx.fillStyle = pen.soft
  ;[[100, '100 Hz'], [1000, '1 kHz']].forEach(([hz, text]) =>
    ctx.fillText(text, x(hz) + 4, bottom - 4))
  ctx.textAlign = 'right'
  ctx.fillText('4 kHz', x(4000) - 4, bottom - 4)
  ctx.textAlign = 'left'

  // How far each peak can go: from where it rests to where a full
  // core leaves it.
  ctx.fillStyle = pen.line
  rests.forEach((rest) => {
    const [from, to] = [x(rest), x(placeOf(rest, coilHardAt(1)))]
    ctx.beginPath()
    ctx.roundRect(from, zero - 3, Math.max(6, to - from), 6, 3)
    ctx.fill()
  })
  ctx.fillStyle = pen.soft
  ctx.textAlign = 'center'
  ctx.fillText('at rest', Math.max(20, x(rests[0])), zero + 20)
  ctx.fillText('core full', x(placeOf(rests[0], coilHardAt(1))), zero + 20)
  ctx.textAlign = 'left'

  // Where they have just been, fainter the longer ago, and where
  // they rest, dotted, once the core has moved them.
  ctx.strokeStyle = ink
  ctx.lineWidth = 1.5
  const past = before(pen.trail(ui.m.core), full)
  past.forEach((was, n) => {
    ctx.globalAlpha = FAINT[FAINT.length - past.length + n]
    line((hz) => peaksDb(set, hz, hardOf(was)))
  })
  ctx.globalAlpha = 1
  if (moved) {
    ctx.strokeStyle = pen.soft
    ctx.setLineDash([2, 6])
    line((hz) => peaksDb(set, hz))
    ctx.setLineDash([])
  }

  // The peaks as the core has them now, and a dot for each on the
  // stretch it covers.
  ctx.strokeStyle = ink
  ctx.lineWidth = 2.25
  line((hz) => peaksDb(set, hz, hard))
  const places = rests.map((rest) => placeOf(rest, hard))
  places.forEach((at, n) => {
    // A ring of the glass itself round the dot: cut out, not painted.
    ctx.globalCompositeOperation = 'destination-out'
    ctx.beginPath()
    ctx.arc(x(at), zero, n ? 7.5 : 9, 0, Math.PI * 2)
    ctx.fill()
    ctx.globalCompositeOperation = 'source-over'
    ctx.fillStyle = ink
    ctx.beginPath()
    ctx.arc(x(at), zero, n ? 4.5 : 6, 0, Math.PI * 2)
    ctx.fill()
  })

  // The core, as one bar, and what it has done in words.
  const barTop = height - BAR - 2
  ctx.fillStyle = pen.line
  ctx.beginPath()
  ctx.roundRect(left, barTop, right - left, BAR, BAR / 2)
  ctx.fill()
  if (full > 0.02) {
    ctx.fillStyle = ink
    ctx.beginPath()
    ctx.roundRect(left, barTop, Math.max(BAR, (right - left) * full), BAR,
      BAR / 2)
    ctx.fill()
  }
  ctx.font = `500 12px ${font}`
  const whole = said(full, places)
  const text = ctx.measureText(whole).width <= right - left
    ? whole
    : saidShort(full, places)
  ctx.fillStyle = CORE.includes(pen.touched) ? pen.accent : pen.soft
  ctx.fillText(text, right - ctx.measureText(text).width, barTop - 8)
}

const PRESETS = [
  {
    name: 'A quack on every note',
    tags: ['Bass', 'Lead'],
    values: { coil_drive: 90, q: 7 }
  },
  {
    name: 'Low and slow to open',
    tags: ['Slow'],
    values: { rest: 280, coil_drive: 50, coil_size: 600, q: 4 }
  },
  {
    name: 'One peak, as a pedal has',
    tags: ['Guitar'],
    values: { upper: 0, peak: 16, q: 6 }
  },
  {
    name: 'Two voices, level',
    tags: ['Voice'],
    values: { rest: 380, peak: 12, upper: 12, q: 8 }
  },
  {
    name: 'On steel, soft and early',
    tags: ['Gentle'],
    values: { coil_iron: 100, coil_drive: 80, q: 3.5 }
  }
]

mount((ui) => {
  // The coil's window draws one band: here the lower peak.
  ui.coilBand = () => peaksOf(setOf(ui))[0]
  return [
    glass(
      header(ui, { note: 'A wah the note itself sweeps' }),
      stage(
        levelled(ui,
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' })),
        picture(ui, draw(ui), {
          label: 'Two peaks an octave apart: dotted where they rest, ' +
            'solid where the core has them now, and fainter where they ' +
            'have just been. Under them the core as one bar. Drag ' +
            'across for where they rest and up for how tall',
          drag: { x: ui.p.rest, y: ui.p.peak }
        }))),
    sheet(
      values(
        control(ui.p.rest, { ui }),
        value(ui.p.peak, { ui }),
        value(ui.p.upper, { ui }),
        control(ui.p.q, { ui }),
        value(ui.p.coil_drive, { ui }),
        value(ui.p.mix, { ui })),
      foot(ui))
  ]
}, { presets: PRESETS })
