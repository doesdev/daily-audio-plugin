// Bifilar's editor. The glass shows what only this plugin has: the
// middle's band as a whole line and the sides' as a line of two
// strokes, each as it is set and as the core they share has it now,
// and the core under them as one bar in two parts: filled for what
// the middle put in, outlined for what the sides did. The two are
// told apart by shape and by a word at each dot, never by colour.

import {
  mount, glass, header, stage, column, listen, levelled, meter, picture,
  sheet, groups, value, control, menu, foot, normOf, coilBandDb, coilHardAt
} from './kit/kit.js'
import {
  BELL, acrossOf, bandWith, dotDb, hardsWith, hzAt, nearest, parts, said,
  saidShort, spanOf
} from './bifilar.js'

const bandDb = bandWith(coilBandDb)
const hardsOf = hardsWith(coilHardAt)

// The two bands: the start of each one's keys, what it is called, and
// the word at its dot.
export const BANDS = [['mid', 'Middle', 'middle'], ['side', 'Sides', 'sides']]
// What fills the core: holding one turns the picture purple, since
// the picture is then what is being touched.
const CORE = ['coil_share', 'coil_drive', 'coil_size', 'coil_iron', 'gain_in']
// How tall the core's bar is, and the room under the curve it takes.
const BAR = 14
const UNDER = 46

const clamp = (x, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, x))
const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// One band as it is set, from the page's settings.
const bandOf = (ui, key) => ({
  shape: ui.p[`${key}_shape`].plain,
  hz: ui.p[`${key}_hz`].plain,
  gain: ui.p[`${key}_gain`].plain,
  q: ui.p[`${key}_q`].plain,
  on: ui.p[`${key}_on`].value > 0.5
})

const frameOf = (width, height) =>
  ({ left: 0, right: width, top: 8, bottom: height - UNDER })

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const { left, right, top, bottom } = frameOf(width, height)
  const x = (hz) => left + acrossOf(hz) * (right - left)
  const bands = BANDS.map(([key]) => bandOf(ui, key))
  const SPAN = spanOf(bands)
  const y = (db) => (top + bottom) / 2 -
    clamp(db / SPAN, -1.1, 1.1) * (bottom - top) / 2
  const any = bands.some((band) => band.on)
  // What each half alone has put in the core. A band that is off
  // puts in nothing.
  const fills = [ui.m.full_mid, ui.m.full_side]
    .map((m, n) => (bands[n].on ? clamp(m.value) : 0))
  const hards = hardsOf(fills, ui.p.coil_share.plain / 100)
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
  ctx.moveTo(left, Math.round(y(0)) + 0.5)
  ctx.lineTo(right, Math.round(y(0)) + 0.5)
  ctx.stroke()
  ctx.font = `11px ${font}`
  ctx.fillStyle = pen.soft
  ;[[100, '100 Hz'], [1000, '1 kHz']].forEach(([hz, text]) =>
    ctx.fillText(text, x(hz) + 4, bottom - 4))
  ctx.textAlign = 'right'
  ctx.fillText('10 kHz', x(10000) - 4, bottom - 4)
  ctx.textAlign = 'left'

  bands.forEach((band, n) => {
    if (!band.on) return
    // As it is set, dotted, once the core has moved it.
    if (hards[n] > 1.02) {
      ctx.strokeStyle = pen.soft
      ctx.lineWidth = 1.5
      ctx.setLineDash([2, 6])
      trace((hz) => bandDb(band, hz))
      ctx.stroke()
      ctx.setLineDash([])
    }
    // As the core has it now: the middle's a whole line, the sides'
    // a line of two strokes, made by cutting the heart out of a
    // thick one.
    trace((hz) => bandDb(band, hz, hards[n]))
    ctx.strokeStyle = ink
    ctx.lineWidth = n ? 5 : 2.25
    ctx.stroke()
    if (!n) return
    ctx.globalCompositeOperation = 'destination-out'
    ctx.lineWidth = 1.75
    ctx.stroke()
    ctx.globalCompositeOperation = 'source-over'
  })

  // Each band's dot, where it is set, with its word: the middle's
  // filled, the sides' a ring with a point in it, and off a plain
  // ring on the line of nothing.
  BANDS.forEach(([key, , word], n) => {
    const held = pen.touched?.startsWith(`${key}_`)
    const [px, py] = [x(bands[n].hz), y(dotDb(bands[n]))]
    const mark = held ? pen.accent : pen.ink
    const round = (r) => {
      ctx.beginPath()
      ctx.arc(px, py, r, 0, Math.PI * 2)
    }
    ctx.globalCompositeOperation = 'destination-out'
    round(9.5)
    ctx.fill()
    ctx.globalCompositeOperation = 'source-over'
    ctx.fillStyle = mark
    ctx.strokeStyle = bands[n].on ? mark : pen.soft
    if (!bands[n].on) {
      ctx.lineWidth = 1.5
      round(5.5)
      ctx.stroke()
    } else if (n) {
      ctx.lineWidth = 2.25
      round(6)
      ctx.stroke()
      round(2)
      ctx.fill()
    } else {
      round(held ? 7 : 6)
      ctx.fill()
    }
    ctx.font = `11px ${font}`
    ctx.fillStyle = held ? pen.accent : pen.soft
    ctx.textAlign = 'center'
    ctx.fillText(word, clamp(px, left + 20, right - 20),
      py - 14 < top + 10 ? py + 22 : py - 14)
    ctx.textAlign = 'left'
  })

  // The core: one bar in two parts, filled for what the middle put
  // in and outlined for what the sides did.
  const all = right - left
  const barTop = height - BAR - 2
  const [mid, side] = parts(fills[0], fills[1])
  ctx.fillStyle = pen.line
  ctx.beginPath()
  ctx.roundRect(left, barTop, all, BAR, BAR / 2)
  ctx.fill()
  if (mid > 0.01) {
    ctx.fillStyle = ink
    ctx.beginPath()
    ctx.roundRect(left, barTop, Math.max(BAR, mid * all), BAR, BAR / 2)
    ctx.fill()
  }
  if (side > 0.01) {
    const from = left + (mid > 0.01 ? Math.max(BAR, mid * all) + 3 : 0)
    ctx.strokeStyle = ink
    ctx.lineWidth = 2
    ctx.beginPath()
    ctx.roundRect(from + 1, barTop + 1,
      Math.max(BAR, side * all) - 2, BAR - 2, BAR / 2 - 1)
    ctx.stroke()
  }
  ctx.font = `500 12px ${font}`
  const whole = said(fills[0], fills[1], any)
  const text = ctx.measureText(whole).width <= all
    ? whole
    : saidShort(fills[0], fills[1], any)
  ctx.fillStyle = CORE.includes(pen.touched) ? pen.accent : pen.soft
  ctx.fillText(text, right - ctx.measureText(text).width, barTop - 8)
}

// The picture as two controls: press a dot and it goes where the
// pointer goes, across for its pitch and up for its gain. Shift is a
// tenth of the speed. A double-click puts its gain back to nothing.
const dragged = (ui) => (el) => {
  const where = (event) => {
    const box = el.getBoundingClientRect()
    const scale = el.clientWidth / box.width
    return [(event.clientX - box.left) * scale, (event.clientY - box.top) * scale]
  }
  const under = (event) => {
    const frame = frameOf(el.clientWidth, el.clientHeight)
    const SPAN = spanOf(BANDS.map(([key]) => bandOf(ui, key)))
    const spots = BANDS.map(([key]) => {
      const band = bandOf(ui, key)
      return [
        frame.left + acrossOf(band.hz) * (frame.right - frame.left),
        (frame.top + frame.bottom) / 2 -
          dotDb(band) / SPAN * (frame.bottom - frame.top) / 2
      ]
    })
    return nearest(spots, where(event))
  }
  let held = null
  el.dataset.drag = 'true'
  el.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    const n = under(event)
    if (n < 0) return
    const key = BANDS[n][0]
    const [hz, gain] = [ui.p[`${key}_hz`], ui.p[`${key}_gain`]]
    const band = bandOf(ui, key)
    const [px, py] = where(event)
    // The scale it was pressed at holds for the whole drag.
    const span = spanOf(BANDS.map(([k]) => bandOf(ui, k)))
    held = { hz, gain, band, px, py, span }
    el.setPointerCapture(event.pointerId)
    hz.begin()
    gain.begin()
    ui.touch(hz.row.key)
  })
  el.addEventListener('pointermove', (event) => {
    if (!held) return
    const frame = frameOf(el.clientWidth, el.clientHeight)
    const [px, py] = where(event)
    const by = event.shiftKey ? 0.1 : 1
    const across = acrossOf(held.band.hz) +
      (px - held.px) / (frame.right - frame.left) * by
    // A shelf's dot is half way up its gain, so it moves twice as far.
    const steep = held.band.shape === BELL ? 1 : 2
    const db = held.band.gain + (held.py - py) /
      ((frame.bottom - frame.top) / 2) * held.span * by * steep
    held.hz.move(normOf(held.hz.row, hzAt(across)))
    held.gain.move(normOf(held.gain.row, clamp(db, -18, 18)))
  })
  const stop = () => {
    if (!held) return
    held.hz.end()
    held.gain.end()
    held = null
    ui.touch(null)
  }
  el.addEventListener('pointerup', stop)
  el.addEventListener('pointercancel', stop)
  el.addEventListener('dblclick', (event) => {
    const n = under(event)
    if (n < 0) return
    const gain = ui.p[`${BANDS[n][0]}_gain`]
    gain.set(normOf(gain.row, 0))
  })
  return el
}

const PRESETS = [
  {
    name: 'A voice that opens the sides',
    tags: ['Voice', 'Wide'],
    values: { mid_hz: 300, mid_gain: -4, side_gain: 6, coil_drive: 60 }
  },
  {
    name: 'Bass in the middle, air on the sides',
    tags: ['Bass', 'Wide'],
    values: {
      mid_shape: 'Low shelf',
      mid_hz: 110,
      mid_gain: 4,
      side_hz: 9000,
      side_gain: 5,
      coil_size: 110,
      coil_drive: 75
    }
  },
  {
    name: 'Each on a core of its own',
    tags: ['Mix', 'Gentle'],
    values: { coil_share: 0 }
  },
  {
    name: 'Only the sides, on steel',
    tags: ['Mix', 'Strong'],
    values: { mid_on: 'Off', coil_iron: 100, side_gain: 8 }
  },
  {
    name: 'Sides that tuck in under a loud middle',
    tags: ['Mix', 'Voice'],
    values: {
      side_shape: 'Bell',
      side_hz: 2500,
      side_gain: 7,
      side_q: 1.2,
      mid_gain: 3,
      mid_hz: 250,
      coil_drive: 85
    }
  }
]

const bifilar = (ui) => [
  glass(
    header(ui, { note: 'The middle and the sides on one core' }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        levelled(ui,
          meter(ui.m.mid_level, { title: 'Middle' }),
          meter(ui.m.side_level, { title: 'Sides' }),
          meter(ui.m.level, { title: 'Out' }))),
      dragged(ui)(picture(ui, draw(ui), {
        label: 'Two bands: the whole line is on the middle and the ' +
          'line of two strokes on the sides, each dotted where it is ' +
          'set once the core they share has moved it. Under them the ' +
          'core as one bar, filled for the middle and outlined for ' +
          'the sides. Drag a dot across for its band\'s pitch and up ' +
          'for its gain'
      })))),
  sheet(
    groups(ui, [
      ...BANDS.map(([key, name]) => ({
        name,
        handles: ['on', 'hz', 'gain', 'q', 'shape']
          .map((f) => ui.p[`${key}_${f}`])
      })),
      {
        name: 'Core',
        handles: ['coil_share', 'coil_drive', 'coil_size', 'coil_iron',
          'mix', 'balance'].map((key) => ui.p[key])
      }
    ], {
      // A gain and the balance rest in the middle of their lines; a
      // shape is a menu, written as large as the numbers beside it.
      render: (handle) => {
        const is = (...ends) => ends.some((f) => handle.row.key.endsWith(f))
        if (is('gain', 'balance')) return value(handle, { ui, bipolar: true })
        return is('shape') ? menu(handle, { ui }) : control(handle, { ui })
      }
    }),
    foot(ui))
]

mount((ui) => {
  // The coil's window draws one band: the first that is on.
  ui.coilBand = () => {
    const bands = BANDS.map(([key]) => bandOf(ui, key))
    return bands.find((band) => band.on) ?? bands[0]
  }
  return bifilar(ui)
}, { presets: PRESETS })
