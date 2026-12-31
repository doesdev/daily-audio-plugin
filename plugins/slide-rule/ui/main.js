// Slide Rule's editor. The two slides stand at either edge of the
// glass, where they are also its scale: a notch is where its curve
// ends. Behind the curve in use is every other one the two can make,
// as the sheet that came with such a unit had it. Along the foot is
// what is doing it, twice over for each slide: the part in the sound's
// way and its answer in the way to ground, each coil as the loop its
// core is going round.

import {
  mount, h, glass, header, stage, levelled, meter, picture, sheet, values,
  value, choice, foot, normOf
} from './kit/kit.js'
import {
  CUTS, LIFTS, NOTCHES, acrossOf, curveOf, fullSays, hardOf, hzAt, loopOf,
  partsOf
} from './wires.js'

// How many dB the picture shows over nothing and under it.
const [ABOVE, BELOW] = [15, 21]
// How wide a slide's room at either edge is, how tall the parts are at
// the foot and how much is kept over the curves.
const EDGE = 52
const UNDER = 112
const OVER = 8
const SLIDES = ['low', 'high']
const COILS = ['full_low', 'full_high', 'full_foot']

const clamp = (x, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, x))
const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const slidesOf = (ui) => ({
  low: ui.p.low.plain,
  lowAt: Math.round(ui.p.low_at.plain),
  high: ui.p.high.plain,
  highAt: Math.round(ui.p.high_at.plain),
  core: Math.round(ui.p.wound.plain)
})

const frameOf = (width, height) =>
  ({ left: EDGE, right: width - EDGE, top: OVER, bottom: height - UNDER })
const yOf = ({ top, bottom }) => (db) =>
  top + (ABOVE - db) / (ABOVE + BELOW) * (bottom - top)

// Every curve either slide can make at the pitch it is switched to.
// They only change with the switches, so they are worked out once.
const pitchesOf = (count) =>
  Array.from({ length: count + 1 }, (_, i) => hzAt(i / count))
const FAN = pitchesOf(72)
const fans = new Map()
const fanOf = (key, at) => {
  const name = `${key} ${at}`
  if (!fans.has(name)) {
    fans.set(name, NOTCHES.filter((db) => db !== 0).map((db) => curveOf(
      { low: 0, high: 0, [key]: db, [`${key}At`]: at }, FAN)))
  }
  return fans.get(name)
}
const FINE = pitchesOf(150)

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const frame = frameOf(width, height)
  const { left, right, bottom } = frame
  const y = yOf(frame)
  const slides = slidesOf(ui)
  const full = COILS.map((key) => ui.m[key].value)
  const touched = pen.touched ?? ''
  const heldBy = (key) => touched === key || touched === `${key}_at`
  const font = fontOf()
  const line = (spots) => {
    ctx.beginPath()
    spots.forEach(([px, py], i) =>
      (i ? ctx.lineTo : ctx.moveTo).call(ctx, px, py))
    ctx.stroke()
  }
  const curve = (dbs) => line(dbs.map((db, i) =>
    [left + i / (dbs.length - 1) * (right - left), y(db)]))
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // Everything the two slides can do.
  ctx.save()
  ctx.beginPath()
  ctx.rect(left, 0, right - left, bottom - 14)
  ctx.clip()
  ctx.lineWidth = 1
  ctx.strokeStyle = pen.line
  SLIDES.forEach((key) => fanOf(key, slides[`${key}At`]).forEach(curve))
  ctx.strokeStyle = pen.soft
  ctx.setLineDash([2, 6])
  curve([0, 0])

  // What they do, as the cores are filled now, and dotted what it would
  // be with nothing in them, where that is another curve.
  const hard = full.map((f) => hardOf(slides.core, f))
  const now = curveOf(slides, FINE, hard)
  const rest = curveOf(slides, FINE)
  if (now.some((db, i) => Math.abs(db - rest[i]) > 0.3)) {
    ctx.lineWidth = 1.5
    curve(rest)
  }
  ctx.setLineDash([])
  ctx.strokeStyle = pen.ink
  ctx.lineWidth = 2
  curve(now)
  ctx.restore()

  // Three pitches, along the foot of the curves.
  ctx.font = `11px ${font}`
  ctx.fillStyle = pen.soft
  ;[[100, '100 Hz'], [1000, '1 kHz'], [10000, '10 kHz']].forEach(([hz, said]) =>
    ctx.fillText(said, left + acrossOf(hz) * (right - left) -
      ctx.measureText(said).width / 2, bottom - 2))

  // The slides: a slot with its notches, and a cap across it.
  SLIDES.forEach((key, side) => {
    const at = side ? width - 13 : 13
    const inward = side ? -1 : 1
    const held = heldBy(key)
    const db = slides[key]
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 3
    line([[at, y(LIFTS)], [at, y(-CUTS)]])
    ctx.lineWidth = 1
    ctx.strokeStyle = pen.soft
    NOTCHES.forEach((notch) => {
      const from = at + inward * 9
      const py = Math.round(y(notch)) + 0.5
      line([[from, py], [from + inward * (notch === 0 ? 8 : 4), py]])
    })
    ctx.fillStyle = pen.soft
    ctx.font = `11px ${font}`
    ;[LIFTS, -CUTS].forEach((notch) => {
      const said = notch > 0 ? `+${notch}` : `${notch}`.replace('-', '\u2212')
      const px = at + inward * 17
      ctx.fillText(said, side ? px - ctx.measureText(said).width : px,
        y(notch) + 4)
    })
    ctx.fillStyle = held ? pen.accent : pen.ink
    ctx.beginPath()
    ctx.roundRect(at - 11, y(db) - 5, 22, 10, 3)
    ctx.fill()
  })

  // ---- what is doing it
  const parts = partsOf(slides)
  const topAt = height - UNDER + 30
  const tall = 52
  const half = width / 2
  parts.forEach((pair, side) => pair.forEach((part, answer) => {
    const from = side * half + answer * half / 2
    const wide = half / 2 - 10
    const key = SLIDES[side]
    const held = heldBy(key) || touched === 'wound'
    const lit = held ? pen.accent : pen.ink
    ctx.fillStyle = pen.soft
    ctx.font = `500 11px ${font}`
    ctx.fillText(answer ? 'Its answer' : side ? 'High' : 'Low', from,
      topAt - 9)
    const middle = topAt + tall / 2
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 1
    if (!part) {
      line([[from, middle], [from + wide, middle]])
      return
    }
    const size = Math.min(tall, wide / 2)
    let across = from
    if (part.full !== undefined) {
      // Its loop, drawn as large as its room however small the swing,
      // since its shape is what is news: how fat, and how bent. How
      // full it is stands beside it.
      const f = full[part.full]
      line([[across, middle], [across + size, middle]])
      line([[across + size / 2, topAt], [across + size / 2, topAt + tall]])
      const round = loopOf(slides.core, Math.max(f, 0.002))
      const most = Math.max(...round.map(([took]) => took))
      const flux = Math.max(...round.map(([, at]) => at))
      ctx.strokeStyle = f < 0.005 ? pen.soft : lit
      ctx.lineWidth = 1.5
      line([...round, round[0]].map(([took, at]) => [
        across + size / 2 + took / most * (size / 2 - 2),
        middle - at / flux * (tall / 2 - 2)]))
      const bar = across + size + 8
      ctx.fillStyle = pen.line
      ctx.fillRect(bar, topAt, 4, tall)
      ctx.fillStyle = f >= 0.995 ? pen.hot : lit
      const high = clamp(f) * tall
      ctx.fillRect(bar, topAt + tall - high, 4, high)
      across = bar + 14
    }
    if (part.cap) {
      ctx.strokeStyle = held ? pen.accent : pen.soft
      ctx.lineWidth = 1.5
      const mid = across + 12
      line([[across, middle], [mid - 3, middle]])
      line([[mid + 3, middle], [mid + 15, middle]])
      line([[mid - 3, middle - 10], [mid - 3, middle + 10]])
      line([[mid + 3, middle - 10], [mid + 3, middle + 10]])
    }
    ctx.fillStyle = pen.soft
    ctx.font = `11px ${font}`
    ctx.fillText(part.full === undefined
      ? 'Capacitor'
      : `Coil ${fullSays(full[part.full])}`, from, height - 12)
  }))
}

// The picture as its two slides: press on either half and that slide
// goes with the pointer, stopping at each notch as the real one does.
// Shift lets it stand between them, at a tenth of the speed. A
// double-click puts it back in the middle.
const dragged = (ui) => (el) => {
  const where = (event) => {
    const box = el.getBoundingClientRect()
    const scale = el.clientWidth / box.width
    return [(event.clientX - box.left) * scale, (event.clientY - box.top) * scale]
  }
  const handleAt = ([px]) => ui.p[SLIDES[px < el.clientWidth / 2 ? 0 : 1]]
  let held = null
  el.dataset.drag = 'true'
  el.addEventListener('pointerdown', (event) => {
    const at = where(event)
    if (event.button !== 0 || at[1] > el.clientHeight - UNDER) return
    const handle = handleAt(at)
    held = { handle, db: handle.plain, y: at[1] }
    el.setPointerCapture(event.pointerId)
    handle.begin()
    ui.touch(handle.row.key)
  })
  el.addEventListener('pointermove', (event) => {
    if (!held) return
    const { top, bottom } = frameOf(el.clientWidth, el.clientHeight)
    const y = where(event)[1]
    const by = (held.y - y) / (bottom - top) * (ABOVE + BELOW)
    held.y = y
    held.db = clamp(held.db + by * (event.shiftKey ? 0.1 : 1), -CUTS, LIFTS)
    const db = event.shiftKey ? held.db : Math.round(held.db / 2) * 2
    held.handle.move(normOf(held.handle.row, db))
  })
  const stop = () => {
    if (!held) return
    held.handle.end()
    held = null
    ui.touch(null)
  }
  el.addEventListener('pointerup', stop)
  el.addEventListener('pointercancel', stop)
  el.addEventListener('dblclick', (event) => {
    const handle = handleAt(where(event))
    handle.set(normOf(handle.row, 0))
  })
  return el
}

const PRESETS = [
  {
    name: 'Fuller',
    tags: ['Clean'],
    values: { low: 4, low_at: '100 Hz' }
  },
  {
    name: 'Both ends up',
    tags: ['Master'],
    values: { low: 4, low_at: '40 Hz', high: 4, high_at: '15 kHz' }
  },
  {
    name: 'Voice over the band',
    tags: ['Voice'],
    values: { low: -4, high: 6, high_at: '3 kHz' }
  },
  {
    name: 'Air, and the rumble out',
    tags: ['Voice'],
    values: { low: -6, high: 6, high_at: '15 kHz' }
  },
  {
    name: 'Kick on nickel',
    tags: ['Drums'],
    values: {
      low: 10,
      low_at: '40 Hz',
      high: 6,
      high_at: '3 kHz',
      wound: 'Nickel',
      gain_in: 8,
      output: -8
    }
  },
  {
    name: 'Bass on steel',
    tags: ['Bass'],
    values: {
      low: 8,
      low_at: '100 Hz',
      high: -4,
      wound: 'Steel',
      gain_in: 9,
      output: -9
    }
  },
  {
    name: 'Old line',
    tags: ['Strong'],
    values: {
      low: -12,
      high: -10,
      wound: 'Steel',
      gain_in: 12,
      output: -8
    }
  },
  {
    name: 'High coils to their end',
    tags: ['Strong'],
    values: {
      low: 0,
      high: 12,
      high_at: '3 kHz',
      wound: 'Nickel',
      gain_in: 21,
      output: -21
    }
  }
]

// A slide on the sheet: its number over the pitches it is switched
// between, said short so that they stand side by side.
const slide = (ui, key) => {
  const pitches = choice(ui.p[`${key}_at`], { ui })
  pitches.querySelectorAll('button').forEach((button) => {
    button.setAttribute('aria-label', button.textContent)
    button.textContent = button.textContent.replace(/ (k?)Hz/, '$1')
  })
  return h(`div.slide-side.slide-${key}`, {},
    value(ui.p[key], { ui, bipolar: true }), pitches)
}

const slideRule = (ui) => [
  glass(
    header(ui, { note: 'Every move made twice' }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      dragged(ui)(picture(ui, draw(ui), {
        label: 'The two slides at either edge, and between them the curve ' +
          'they make over every other they could. Under it the parts that ' +
          'make it: for each slide one in the sound\'s way and its answer ' +
          'to ground, each coil as the loop its core goes round and how ' +
          'full it is. Drag up or down on either half to move that slide'
      })))),
  sheet(
    values(
      slide(ui, 'low'),
      slide(ui, 'high'),
      value(ui.p.mix, { ui })),
    foot(ui, choice(ui.p.wound, { ui })))
]

mount((ui) => slideRule(ui), { presets: PRESETS })
