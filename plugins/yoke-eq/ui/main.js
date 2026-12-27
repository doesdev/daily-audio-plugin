// Yoke's editor. The glass shows what only this plugin has: three
// bands as they are set, and as the core they share has them now,
// with the core itself under them as one bar that each band fills.
// A loud low note fills it, and every band moves up and widens
// together. Each band's dot can be dragged where it stands.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, groups,
  value, control, menu, foot, normOf, coilBandDb, coilHardAt
} from './kit/kit.js'
import {
  LOW_SHELF, HIGH_SHELF, acrossOf, hardWith, hzAt, nearest, stackWith
} from './yoke.js'

const stackDb = stackWith(coilBandDb)
const hardOf = hardWith(coilHardAt)

// The three bands: the start of each one's keys, and what it is
// called.
export const BANDS = [['low', 'Low'], ['mid', 'Middle'], ['top', 'Top']]
const CORE = ['coil_drive', 'coil_share', 'coil_size', 'coil_iron']
// How many dB the picture shows either side of nothing.
const SPAN = 20
// How tall the core's bar is, with the room under the curve it takes.
const BAR = 16
const UNDER = 44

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

// A band that is off is not there: drawn, it does nothing.
const heard = (band) => (band.on ? band : { ...band, gain: 0 })

// Where a band's dot stands, in dB: at its gain, or for a shelf half
// way up it, which is where a shelf is at its own pitch.
const dotDb = (band) => {
  if (!band.on) return 0
  return band.shape === LOW_SHELF || band.shape === HIGH_SHELF
    ? band.gain / 2
    : band.gain
}

const frameOf = (width, height) =>
  ({ left: 0, right: width, top: 8, bottom: height - UNDER })

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const { left, right, top, bottom } = frameOf(width, height)
  const x = (hz) => left + acrossOf(hz) * (right - left)
  const y = (db) => (top + bottom) / 2 -
    clamp(db / SPAN, -1.1, 1.1) * (bottom - top) / 2
  const bands = BANDS.map(([key]) => bandOf(ui, key))
  const full = BANDS.map(([key]) => ui.m[`full_${key}`].value)
  const hard = hardOf(full, ui.p.coil_share.plain / 100)
  const moved = hard.some((h) => h > 1.02)
  const coring = CORE.includes(pen.touched) || pen.touched === 'gain_in'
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

  // Nothing, as a line across, and three pitches.
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, Math.round(y(0)) + 0.5)
  ctx.lineTo(right, Math.round(y(0)) + 0.5)
  ctx.stroke()
  ctx.font = `11px ${font}`
  ctx.fillStyle = pen.soft
  ;[[100, '100 Hz'], [1000, '1 kHz'], [10000, '10 kHz']].forEach(([hz, said]) =>
    ctx.fillText(said, x(hz) + 4, bottom - 4))

  // The bands as they are set, dotted, once the core has moved them.
  if (moved) {
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 1.5
    ctx.setLineDash([2, 6])
    line((hz) => stackDb(bands.map(heard), hz))
    ctx.setLineDash([])
  }
  // The bands as the core has them now.
  ctx.strokeStyle = coring ? pen.accent : pen.ink
  ctx.lineWidth = 2
  line((hz) => stackDb(bands.map(heard), hz, hard))

  // Each band's dot, where it is set, and a thread down to the core.
  const barTop = height - BAR - 6
  BANDS.forEach(([key], n) => {
    const held = pen.touched?.startsWith(`${key}_`)
    const [px, py] = [x(bands[n].hz), y(dotDb(bands[n]))]
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 1
    ctx.setLineDash([2, 4])
    ctx.beginPath()
    ctx.moveTo(Math.round(px) + 0.5, Math.max(py, y(0)) + 8)
    ctx.lineTo(Math.round(px) + 0.5, barTop - 4)
    ctx.stroke()
    ctx.setLineDash([])
    ctx.beginPath()
    ctx.arc(px, py, held ? 7 : 5.5, 0, Math.PI * 2)
    // Off, its dot is a ring on the line of nothing.
    if (!bands[n].on) {
      ctx.strokeStyle = held ? pen.accent : pen.soft
      ctx.lineWidth = 1.5
      ctx.stroke()
      return
    }
    ctx.fillStyle = held ? pen.accent : pen.ink
    ctx.fill()
  })

  // The core: one bar, filled by what each band has put into it, the
  // lowest band's part strongest. Past full it stays full.
  const all = right - left
  ctx.fillStyle = pen.line
  ctx.beginPath()
  ctx.roundRect(left, barTop, all, BAR, BAR / 2)
  ctx.fill()
  ctx.save()
  ctx.beginPath()
  ctx.roundRect(left, barTop, all, BAR, BAR / 2)
  ctx.clip()
  const total = full.reduce((a, b) => a + b, 0)
  const scale = total > 1 ? 1 / total : 1
  full.reduce((from, part, n) => {
    const wide = part * scale * all
    ctx.globalAlpha = [1, 0.55, 0.3][n]
    ctx.fillStyle = coring ? pen.accent : pen.ink
    if (wide > 0.5) ctx.fillRect(from, barTop, Math.max(0, wide - 2), BAR)
    return from + wide
  }, left)
  ctx.restore()
  ctx.globalAlpha = 1
  const most = Math.max(...full)
  const which = BANDS[full.indexOf(most)][1].toLowerCase()
  const said = most < 0.03
    ? 'The core: nearly empty'
    : `The core: ${Math.round(most * 100)}% full, most of it the ${which} band`
  ctx.font = `500 12px ${font}`
  ctx.fillStyle = coring ? pen.accent : pen.soft
  ctx.fillText(said, right - ctx.measureText(said).width, barTop - 8)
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
    held = { hz, gain, band, px, py }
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
    const steep = dotDb(held.band) === held.band.gain ? 1 : 2
    const db = held.band.gain + (held.py - py) /
      ((frame.bottom - frame.top) / 2) * SPAN * by * steep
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
    name: 'A large steel choke',
    tags: ['Strong'],
    values: { coil_drive: 60, coil_size: 60, coil_iron: 90 }
  },
  {
    name: 'A small nickel coil',
    tags: ['Bright'],
    values: { coil_drive: 50, coil_size: 300, coil_iron: 5 }
  },
  {
    name: 'Each on a core of its own',
    tags: ['Clean'],
    values: { coil_drive: 60, coil_share: 0 }
  },
  {
    name: 'The kick ducks the air',
    tags: ['Drums', 'Follows'],
    values: {
      coil_drive: 80,
      coil_share: 100,
      low_gain: 6,
      mid_gain: 0,
      top_shape: 'High shelf',
      top_hz: 8000,
      top_gain: 6
    }
  },
  {
    name: 'Pushed until it sings',
    tags: ['Strong'],
    values: { coil_drive: 90, coil_iron: 60, gain_in: 9, top_q: 5 }
  }
]

const yoke = (ui) => [
  glass(
    header(ui, { note: 'Three bands on one core' }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      dragged(ui)(picture(ui, draw(ui), {
        label: 'The three bands: dotted as they are set, and the line ' +
          'as the core they share has them now. Under them the core as ' +
          'one bar, filled by what each band has put into it. Drag a ' +
          'dot across for its band\'s pitch and up for its gain'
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
        handles: [...CORE.map((key) => ui.p[key]), ui.p.mix, ui.p.output]
      }
    ], {
      start: 3,
      // A gain rests in the middle of its line; a shape is a menu,
      // written as large as the numbers beside it.
      render: (handle) => {
        const is = (...ends) => ends.some((f) => handle.row.key.endsWith(f))
        if (is('gain', 'output')) return value(handle, { ui, bipolar: true })
        return is('shape') ? menu(handle, { ui }) : control(handle, { ui })
      }
    }),
    foot(ui))
]

mount((ui) => {
  // The coil's window draws one band: here the low one, which the
  // core leans on first.
  ui.coilBand = () => bandOf(ui, 'low')
  return yoke(ui)
}, { presets: PRESETS })
