// Ballast's editor. The glass shows what only this plugin has: three
// bands as they are set and as the core they share has them now, the
// key along the top as its last few seconds, and the core under them
// as one bar in two parts: what the key put in, and what the sound
// itself did. Each band's dot can be dragged where it stands, and a
// band that is off is a ring on the line of nothing.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, groups,
  value, control, menu, foot, follows, normOf, coilBandDb, coilHardAt
} from './kit/kit.js'
import {
  BELL, LATELY, acrossOf, dotDb, hardWith, hzAt, nearest, parts, said,
  saidShort, spanOf, stackWith
} from './ballast.js'

const stackDb = stackWith(coilBandDb)
const hardOf = hardWith(coilHardAt)

// The three bands: the start of each one's keys, and what it is
// called.
export const BANDS = [['low', 'Low'], ['mid', 'Middle'], ['top', 'Top']]
// What fills the core: holding one turns the picture purple, since
// the picture is then what is being touched.
const CORE = ['coil_key', 'coil_drive', 'coil_size', 'coil_iron', 'gain_in']
// The room the key's strip takes along the top, how tall the core's
// bar is, and the room under the curve it takes.
const OVER = 40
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
  ({ left: 0, right: width, top: OVER, bottom: height - UNDER })

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const { left, right, top, bottom } = frameOf(width, height)
  const x = (hz) => left + acrossOf(hz) * (right - left)
  const bands = BANDS.map(([key]) => bandOf(ui, key))
  const SPAN = spanOf(bands)
  const y = (db) => (top + bottom) / 2 -
    clamp(db / SPAN, -1.1, 1.1) * (bottom - top) / 2
  const any = bands.some((band) => band.on)
  const full = any ? clamp(ui.m.core.value) : 0
  const hard = hardOf(full)
  const moved = hard > 1.02
  const ink = CORE.includes(pen.touched) ? pen.accent : pen.ink
  const font = fontOf()
  const line = (fn) => {
    ctx.beginPath()
    Array.from({ length: Math.ceil((right - left) / 3) + 1 }, (_, i) => i * 3)
      .forEach((px, i) => (i ? ctx.lineTo : ctx.moveTo)
        .call(ctx, left + px, y(fn(hzAt(px / (right - left))))))
    ctx.stroke()
  }
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // The key, lately: its last readings along the top, the newest at
  // the right and the strongest.
  const lately = pen.trail(ui.m.key_level).slice(-LATELY)
  if (lately.some((level) => level > 0.05)) {
    const wide = (right - left) / LATELY
    ctx.fillStyle = ink
    lately.forEach((level, n) => {
      const at = right - (lately.length - n) * wide
      ctx.globalAlpha = 0.25 + 0.5 * (n + 1) / lately.length
      ctx.beginPath()
      ctx.roundRect(at + 1.5, 4, Math.max(1, wide - 3),
        Math.max(1, level * 22), 1.5)
      ctx.fill()
    })
    ctx.globalAlpha = 1
    ctx.font = `11px ${font}`
    ctx.fillStyle = pen.soft
    ctx.fillText('the key, lately', left, OVER - 2)
  }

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

  // The bands as they are set, dotted, once the core has moved them.
  if (moved) {
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 1.5
    ctx.setLineDash([2, 6])
    line((hz) => stackDb(bands, hz))
    ctx.setLineDash([])
  }
  // The bands as the core has them now.
  ctx.strokeStyle = ink
  ctx.lineWidth = 2.25
  line((hz) => stackDb(bands, hz, hard))

  // Each band's dot, where it is set: off, a ring on the line of
  // nothing.
  BANDS.forEach(([key], n) => {
    const held = pen.touched?.startsWith(`${key}_`)
    const [px, py] = [x(bands[n].hz), y(dotDb(bands[n]))]
    ctx.globalCompositeOperation = 'destination-out'
    ctx.beginPath()
    ctx.arc(px, py, 9, 0, Math.PI * 2)
    ctx.fill()
    ctx.globalCompositeOperation = 'source-over'
    ctx.beginPath()
    ctx.arc(px, py, held ? 7 : 5.5, 0, Math.PI * 2)
    if (!bands[n].on) {
      ctx.strokeStyle = held ? pen.accent : pen.soft
      ctx.lineWidth = 1.5
      ctx.stroke()
      return
    }
    ctx.fillStyle = held ? pen.accent : pen.ink
    ctx.fill()
  })

  // The core: one bar in two parts, what the key put in and, fainter,
  // what the sound itself did.
  const all = right - left
  const barTop = height - BAR - 2
  const byKey = clamp(ui.m.by_key.value)
  const [key, own] = parts(full, byKey)
  ctx.fillStyle = pen.line
  ctx.beginPath()
  ctx.roundRect(left, barTop, all, BAR, BAR / 2)
  ctx.fill()
  ctx.save()
  ctx.beginPath()
  ctx.roundRect(left, barTop, all, BAR, BAR / 2)
  ctx.clip()
  ctx.fillStyle = ink
  if (key > 0.01) ctx.fillRect(left, barTop, key * all, BAR)
  ctx.globalAlpha = 0.4
  if (own > 0.01) {
    ctx.fillRect(left + key * all + (key > 0.01 ? 2 : 0), barTop,
      own * all, BAR)
  }
  ctx.restore()
  ctx.globalAlpha = 1
  ctx.font = `500 12px ${font}`
  const whole = said(full, byKey, any)
  const text = ctx.measureText(whole).width <= all
    ? whole
    : saidShort(full, byKey, any)
  ctx.fillStyle = CORE.includes(pen.touched) ? pen.accent : pen.soft
  ctx.fillText(text, right - ctx.measureText(text).width, barTop - 8)
}

// The picture as three controls: press a dot and it goes where the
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
    name: 'A presence band that makes way',
    tags: ['Voice'],
    values: { mid_hz: 2500, mid_gain: 6, mid_q: 1.5, coil_key: 70 }
  },
  {
    name: 'Low end that steps aside for the kick',
    tags: ['Bass', 'Drums'],
    values: {
      low_on: 'On', mid_on: 'Off', low_gain: 6, low_hz: 110, coil_key: 85
    }
  },
  {
    name: 'All three, pushed',
    tags: ['Mix', 'Strong'],
    values: { low_on: 'On', top_on: 'On', coil_key: 90, coil_drive: 30 }
  },
  {
    name: 'A cut that eases while the key sounds',
    tags: ['Mix', 'Gentle'],
    values: { mid_gain: -8, mid_q: 2.5, coil_key: 80 }
  },
  {
    name: 'On steel, slow to give',
    tags: ['Drums', 'Strong'],
    values: { low_on: 'On', top_on: 'On', coil_iron: 100, coil_key: 80 }
  }
]

const ballast = (ui) => [
  glass(
    header(ui, { note: 'Bands another track moves' }),
    stage(
      levelled(ui,
        meter(ui.m.key_level, { title: 'Key' }),
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      dragged(ui)(picture(ui, draw(ui), {
        label: 'Three bands: dotted as they are set, and the line as ' +
          'the core they share has them now. Along the top the key, ' +
          'lately; under them the core as one bar, what the key put ' +
          'in and what the sound itself did. Drag a dot across for ' +
          'its band\'s pitch and up for its gain'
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
        handles: ['coil_key', 'coil_drive', 'coil_size', 'coil_iron', 'mix']
          .map((key) => ui.p[key])
      }
    ], {
      start: 1,
      // A gain rests in the middle of its line; a shape is a menu,
      // written as large as the numbers beside it.
      render: (handle) => {
        const is = (...ends) => ends.some((f) => handle.row.key.endsWith(f))
        if (is('gain')) return value(handle, { ui, bipolar: true })
        return is('shape') ? menu(handle, { ui }) : control(handle, { ui })
      }
    }),
    foot(ui, follows(ui)))
]

mount((ui) => {
  // The coil's window draws one band: the first that is on.
  ui.coilBand = () => {
    const bands = BANDS.map(([key]) => bandOf(ui, key))
    return bands.find((band) => band.on) ?? bands[1]
  }
  return ballast(ui)
}, { presets: PRESETS })
