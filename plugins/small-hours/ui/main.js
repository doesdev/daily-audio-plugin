// Small Hours' editor. The glass shows what only this plugin has: the
// contour as it is set, dotted, which is how it is played quietly;
// the contour as the core has it now, solid, with the room under it
// filled; and a faint line for the least it can be, what a full core
// still passes. Under it the core as one bar, and the bass lift now
// against what it was set to.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values,
  value, control, foot, coilBandDb, coilHardAt
} from './kit/kit.js'
import {
  acrossOf, contourWith, hardWith, hzAt, liftsOf, said, saidShort, spanOf
} from './hours.js'

const contourDb = contourWith(coilBandDb)
const hardOf = hardWith(coilHardAt)

// What fills the core: holding one turns the picture purple, since
// the picture is then what is being touched.
const CORE = ['coil_drive', 'coil_size', 'coil_iron', 'gain_in']
// How far down the glass nothing is.
const ZERO = 0.8
// How tall the core's bar is, with the room under the curve it takes.
const BAR = 14
const UNDER = 46

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// The contour as it is set, from the page's settings.
const setOf = (ui) => ({
  bass: ui.p.bass.plain,
  under: ui.p.under.plain,
  top: ui.p.top.plain,
  over: ui.p.over.plain
})

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const [left, right, top, bottom] = [0, width, 8, height - UNDER]
  const zero = top + (bottom - top) * ZERO
  const set = setOf(ui)
  const span = spanOf(set)
  const x = (hz) => left + acrossOf(hz) * (right - left)
  const y = (db) => zero - db * (zero - top - 14) / span
  const full = Math.min(1, Math.max(0, ui.m.core.value))
  const hard = hardOf(full)
  const moved = hard > 1.02
  const ink = CORE.includes(pen.touched) ? pen.accent : pen.ink
  const font = fontOf()
  const trace = (fn) => {
    ctx.beginPath()
    Array.from({ length: Math.ceil((right - left) / 3) + 1 }, (_, i) => i * 3)
      .forEach((px, i) => (i ? ctx.lineTo : ctx.moveTo)
        .call(ctx, left + px, y(fn(hzAt(px / (right - left))))))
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
  ctx.fillText('10 kHz', x(10000) - 4, bottom - 4)
  ctx.textAlign = 'left'

  // The least it can be: what a full core still passes.
  const least = coilHardAt(1)
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1.5
  trace((hz) => contourDb(set, hz, least))
  ctx.stroke()

  // As it is set, which is how it is played quietly: dotted once the
  // core has taken some of it.
  if (moved) {
    ctx.strokeStyle = pen.soft
    ctx.setLineDash([2, 6])
    trace((hz) => contourDb(set, hz))
    ctx.stroke()
    ctx.setLineDash([])
  }

  // As the core has it now, with the room under it filled.
  trace((hz) => contourDb(set, hz, hard))
  ctx.lineTo(right, zero)
  ctx.lineTo(left, zero)
  ctx.closePath()
  ctx.globalAlpha = 0.12
  ctx.fillStyle = ink
  ctx.fill()
  ctx.globalAlpha = 1
  ctx.strokeStyle = ink
  ctx.lineWidth = 2.25
  trace((hz) => contourDb(set, hz, hard))
  ctx.stroke()

  // A word at each end of what it can be, where there is a bass lift
  // to hang them on.
  if (set.bass > 1) {
    ctx.fillStyle = pen.soft
    ctx.fillText('played quietly', left + 2, y(contourDb(set, 20)) - 8)
    ctx.fillText('core full', left + 2, y(contourDb(set, 20, least)) + 14)
  }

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
  // The bass lift well under its corner, now and as it is set.
  const low = liftsOf(set)[0].hz / 4
  const [now, was] = [contourDb(set, low, hard), contourDb(set, low)]
  ctx.font = `500 12px ${font}`
  const whole = said(full, now, was)
  const text = ctx.measureText(whole).width <= right - left
    ? whole
    : saidShort(full, now, was)
  ctx.fillStyle = CORE.includes(pen.touched) ? pen.accent : pen.soft
  ctx.fillText(text, right - ctx.measureText(text).width, barTop - 8)
}

const PRESETS = [
  {
    name: 'For playing quietly',
    tags: ['Mix'],
    values: { bass: 8, top: 5, coil_drive: 70 }
  },
  {
    name: 'A little, that goes early',
    tags: ['Mix', 'Gentle'],
    values: { bass: 5, top: 3, coil_drive: 90 }
  },
  {
    name: 'Bass only',
    tags: ['Bass'],
    values: { top: 0, bass: 9, under: 120 }
  },
  {
    name: 'On steel, easing gently',
    tags: ['Mix', 'Slow'],
    values: { coil_iron: 100, coil_drive: 60 }
  },
  {
    name: 'Two plain shelves',
    tags: ['Mix', 'Clean'],
    values: { coil_drive: 0 }
  }
]

mount((ui) => {
  // The coil's window draws one band: the bass lift.
  ui.coilBand = () => liftsOf(setOf(ui))[0]
  return [
    glass(
      header(ui, { note: 'A loudness contour that steps back by itself' }),
      stage(
        levelled(ui,
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' })),
        picture(ui, draw(ui), {
          label: 'A lift of the bass and of the top: dotted as it is ' +
            'set, which is how it is played quietly, and solid as the ' +
            'core has it now. The faint line is the least it can be. ' +
            'Under it the core as one bar. Drag across for where the ' +
            'bass is lifted under and up for how far',
          drag: { x: ui.p.under, y: ui.p.bass }
        }))),
    sheet(
      values(
        value(ui.p.bass, { ui }),
        control(ui.p.under, { ui }),
        value(ui.p.top, { ui }),
        control(ui.p.over, { ui }),
        value(ui.p.coil_drive, { ui }),
        value(ui.p.mix, { ui })),
      foot(ui))
  ]
}, { presets: PRESETS })
