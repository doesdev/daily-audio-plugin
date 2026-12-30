// Party Line's editor. The glass shows what only this plugin has: one
// wire with everything on it. Along the foot is the module itself,
// transformer, first amplifier, the point where three coils hang, last
// amplifier, each filling as the sound fills it. Over it is what comes
// of the three meeting there, and dotted, what they would have come to
// had they simply added: the gap between is what this circuit does.

import {
  mount, h, glass, header, stage, levelled, meter, picture, sheet, values,
  value, choice, toggle, foot, normOf, COIL_BELL, coilHardAt
} from './kit/kit.js'
import {
  MOST, acrossOf, addedDb, alone, amplifiersSay, hzAt, leansMost, nearest,
  nearestPitch, pitchOf, togetherDb
} from './strip.js'

const BANDS = ['low', 'mid', 'top']
// How many dB the picture shows either side of nothing.
const SPAN = 20
// How tall the module is at the picture's foot, the line of words over
// the curve, and how far in from either end its amplifiers reach.
const UNDER = 104
const OVER = 24
const [FIRST, LAST] = [84, 40]

const clamp = (x, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, x))
const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const bandsOf = (ui) => BANDS.map((key, n) => ({
  n,
  at: Math.round(ui.p[`${key}_hz`].plain),
  gain: ui.p[`${key}_gain`].plain
}))
const turned = ({ gain }) => Math.abs(gain) >= 0.05

const frameOf = (width, height) =>
  ({ left: 0, right: width, top: OVER, bottom: height - UNDER })
const spotOf = (band, { left, right, top, bottom }) => [
  left + acrossOf(pitchOf(band.n, band.at)) * (right - left),
  (top + bottom) / 2 - band.gain / SPAN * (bottom - top) / 2
]

const pitchSaid = (hz) => (hz < 1000
  ? `${Math.round(hz / 10) * 10} Hz`
  : `${(hz / 1000).toFixed(1)} kHz`)

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const frame = frameOf(width, height)
  const { left, right, top, bottom } = frame
  const y = (db) => (top + bottom) / 2 -
    clamp(db / SPAN, -1, 1) * (bottom - top) / 2
  const bands = bandsOf(ui)
  const full = BANDS.map((key) => ui.m[`full_${key}`].value)
  const hard = full.map((f) => coilHardAt(0.5 * f))
  const touched = pen.touched ?? ''
  const font = fontOf()
  const across = Array.from(
    { length: Math.ceil((right - left) / 3) + 1 }, (_, i) => left + i * 3)
  const hzOf = (px) => hzAt((px - left) / (right - left))
  const trace = (spots) => spots.forEach(([px, py], i) =>
    (i ? ctx.lineTo : ctx.moveTo).call(ctx, px, py))
  const line = (spots) => {
    ctx.beginPath()
    trace(spots)
    ctx.stroke()
  }
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // Nothing, as a line across, and three pitches.
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  line([[left, Math.round(y(0)) + 0.5], [right, Math.round(y(0)) + 0.5]])
  ctx.font = `11px ${font}`
  ctx.fillStyle = pen.soft
  ;[[100, '100 Hz'], [1000, '1 kHz'], [10000, '10 kHz']].forEach(([hz, said]) =>
    ctx.fillText(said, Math.min(left + acrossOf(hz) * (right - left) + 4,
      right - ctx.measureText(said).width), bottom - 2))

  // What they would come to added, dotted, and the gap from there to
  // what they do.
  const does = across.map((px) => [px, y(togetherDb(bands, hzOf(px), hard))])
  const worst = leansMost(bands)
  if (worst) {
    const added = across.map((px) => [px, y(addedDb(bands, hzOf(px)))])
    ctx.beginPath()
    trace([...added, ...[...does].reverse()])
    ctx.closePath()
    ctx.fillStyle = pen.line
    ctx.fill()
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 1.5
    ctx.setLineDash([2, 6])
    line(added)
    ctx.setLineDash([])
    const [by, way] = [Math.round(Math.abs(worst.by)),
      worst.by > 0 ? 'under' : 'over']
    ctx.font = `500 12px ${font}`
    ctx.fillStyle = pen.soft
    ctx.fillText(`Sharing the line, ${by} dB ${way} their sum at ` +
      pitchSaid(worst.hz), left, 12)
  }
  ctx.strokeStyle = pen.ink
  ctx.lineWidth = 2
  line(does)

  // ---- the module
  const wire = height - UNDER + 34
  const tall = 22
  const mic = ui.p.source.plain > 0.5
  // A shape filled from its foot, or its left, as far as it is full.
  const filled = (path, box, share, { lit = pen.ink, sideways } = {}) => {
    const [bx, by, wide, high] = box
    const part = clamp(share)
    ctx.fillStyle = pen.line
    ctx.beginPath()
    path()
    ctx.fill()
    ctx.save()
    ctx.beginPath()
    path()
    ctx.clip()
    ctx.fillStyle = lit
    if (sideways) ctx.fillRect(bx, by, wide * part, high)
    else ctx.fillRect(bx, by + high * (1 - part), wide, high * part)
    ctx.restore()
  }
  const amplifier = (at, key, held) => {
    const share = ui.m[key].value
    const lit = held ? pen.accent : share >= 0.98 ? pen.hot : pen.ink
    filled(() => {
      ctx.moveTo(at, wire - 15)
      ctx.lineTo(at + 27, wire)
      ctx.lineTo(at, wire + 15)
      ctx.closePath()
    }, [at, wire - 15, 27, 30], share, { lit, sideways: true })
  }
  const coilAt = bands.map((band) =>
    clamp(spotOf(band, frame)[0], FIRST + 14, width - LAST - 18))

  // The wire, broken where a part stands in it.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1.5
  const start = mic ? 27 : 0
  if (start) line([[0, wire], [3, wire]])
  line([[start, wire], [46, wire]])
  line([[75, wire], [width - LAST + 5, wire]])
  line([[width - 6, wire], [width, wire]])

  // The transformer: two windings with the core between them, there
  // only on the mic side.
  if (mic) {
    const held = touched.startsWith('iron_')
    ctx.strokeStyle = held ? pen.accent : pen.soft
    ;[[8, -1], [22, 1]].forEach(([at, side]) => {
      ctx.beginPath()
      ;[-9, -3, 3, 9].forEach((dy) => ctx.arc(
        at, wire + dy, 3, -Math.PI / 2, Math.PI / 2, side > 0))
      ctx.stroke()
    })
    filled(() => ctx.rect(13, wire - 13, 4, 26), [13, wire - 13, 4, 26],
      ui.m.fill.value, { lit: held ? pen.accent : pen.ink })
  }
  const pushed = ['gain_in', 'pad', 'source'].includes(touched)
  amplifier(48, 'amp_in', pushed)
  amplifier(width - LAST + 7, 'amp_out', false)

  // Three coils off the one point, each under its own pitch, with its
  // core beside it. One not turned is not on the line.
  bands.forEach((band, n) => {
    const at = coilAt[n]
    const held = touched.startsWith(`${BANDS[n]}_`) || touched === 'coil_drive'
    const on = turned(band)
    const from = wire + (on ? 0 : 7)
    ctx.globalAlpha = on ? 1 : 0.45
    ctx.strokeStyle = held ? pen.accent : pen.soft
    ctx.lineWidth = 1.5
    ctx.beginPath()
    ctx.moveTo(at, from)
    ctx.lineTo(at, wire + 13)
    ;[0, 1, 2, 3].forEach((i) =>
      ctx.arc(at, wire + 16 + i * 6, 3, -Math.PI / 2, Math.PI / 2, true))
    ctx.stroke()
    filled(() => ctx.rect(at + 4, wire + 14, 5, tall),
      [at + 4, wire + 14, 5, tall], full[n],
      { lit: held ? pen.accent : pen.ink })
    if (on) {
      ctx.fillStyle = held ? pen.accent : pen.soft
      ctx.beginPath()
      ctx.arc(at, wire, 2.5, 0, Math.PI * 2)
      ctx.fill()
    }
    ctx.globalAlpha = 1

    // Its dot, where it is asked to be, and a thread down to it.
    const [px, py] = spotOf(band, frame)
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 1
    ctx.setLineDash([2, 4])
    line([[px, Math.max(py, y(0)) + 8], [px, bottom + 2], [at, wire - 6]])
    ctx.setLineDash([])
    ctx.beginPath()
    ctx.arc(px, py, held ? 7 : 5.5, 0, Math.PI * 2)
    if (!on) {
      ctx.strokeStyle = held ? pen.accent : pen.soft
      ctx.lineWidth = 1.5
      ctx.stroke()
      return
    }
    ctx.fillStyle = held ? pen.accent : pen.ink
    ctx.fill()
  })

  // What each part is, under it, and how the amplifiers stand.
  const most = Math.max(...full)
  const coils = most < 0.03
    ? 'coils nearly empty'
    : `fullest coil ${Math.round(most * 100)}%`
  const said = amplifiersSay(ui.m.amp_in.value, ui.m.amp_out.value)
  ctx.font = `500 12px ${font}`
  ctx.fillStyle = said.endsWith('run out') ? pen.hot : pen.soft
  const foot = height - 6
  ctx.fillText(said, 0, foot)
  ctx.fillStyle = pen.soft
  ctx.fillText(coils[0].toUpperCase() + coils.slice(1),
    right - ctx.measureText(coils).width - 2, foot)
}

// The picture as three controls: press a dot and it goes where the
// pointer goes, across to the nearest of its four pitches and up for
// its gain. Shift is a tenth of the speed. A double-click puts its
// gain back to nothing.
const dragged = (ui) => (el) => {
  const where = (event) => {
    const box = el.getBoundingClientRect()
    const scale = el.clientWidth / box.width
    return [(event.clientX - box.left) * scale, (event.clientY - box.top) * scale]
  }
  const frame = () => frameOf(el.clientWidth, el.clientHeight)
  const under = (event) =>
    nearest(bandsOf(ui).map((band) => spotOf(band, frame())), where(event))
  let held = null
  el.dataset.drag = 'true'
  el.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    const n = under(event)
    if (n < 0) return
    const [hz, gain] = [ui.p[`${BANDS[n]}_hz`], ui.p[`${BANDS[n]}_gain`]]
    held = { n, hz, gain, band: bandsOf(ui)[n], from: where(event) }
    el.setPointerCapture(event.pointerId)
    hz.begin()
    gain.begin()
    ui.touch(gain.row.key)
  })
  el.addEventListener('pointermove', (event) => {
    if (!held) return
    const { left, right, top, bottom } = frame()
    const [px, py] = where(event)
    const by = event.shiftKey ? 0.1 : 1
    const across = acrossOf(pitchOf(held.n, held.band.at)) +
      (px - held.from[0]) / (right - left) * by
    const db = held.band.gain +
      (held.from[1] - py) / ((bottom - top) / 2) * SPAN * by
    held.hz.move(normOf(held.hz.row, nearestPitch(held.n, hzAt(across))))
    held.gain.move(normOf(held.gain.row, clamp(db, -MOST, MOST)))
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
    const gain = ui.p[`${BANDS[n]}_gain`]
    gain.set(normOf(gain.row, 0))
  })
  return el
}

const PRESETS = [
  {
    name: 'Flat, for the module alone',
    tags: ['Clean'],
    values: { low_gain: 0, mid_gain: 0, top_gain: 0 }
  },
  {
    name: 'Kick with its box out',
    tags: ['Drums'],
    values: {
      low_gain: 7,
      low_hz: '60 Hz',
      mid_gain: -8,
      mid_hz: '500 Hz',
      top_gain: 4,
      top_hz: '3 kHz'
    }
  },
  {
    name: 'Snare forward',
    tags: ['Drums'],
    values: {
      low_gain: 3,
      low_hz: '240 Hz',
      mid_gain: -4,
      mid_hz: '800 Hz',
      top_gain: 7,
      top_hz: '5 kHz',
      gain_in: 6,
      output: -4
    }
  },
  {
    name: 'Voice, close and open',
    tags: ['Voice'],
    values: {
      low_gain: -4,
      low_hz: '240 Hz',
      mid_gain: 3,
      mid_hz: '2 kHz',
      top_gain: 6,
      top_hz: '10 kHz',
      source: 'Mic'
    }
  },
  {
    name: 'Bass that fills its coil',
    tags: ['Bass'],
    values: {
      low_gain: 9,
      low_hz: '60 Hz',
      mid_gain: 4,
      mid_hz: '800 Hz',
      top_gain: 0,
      coil_drive: 70
    }
  },
  {
    name: 'Two leaning on each other',
    tags: ['Bright'],
    values: {
      low_gain: 0,
      mid_gain: 12,
      mid_hz: '2 kHz',
      top_gain: 12,
      top_hz: '3 kHz'
    }
  },
  {
    name: 'Mic side, pushed',
    tags: ['Strong'],
    values: {
      source: 'Mic',
      gain_in: 14,
      output: -10,
      iron_drive: 60,
      low_gain: 4,
      mid_gain: 0,
      top_gain: 3
    }
  },
  {
    name: 'Padded, amplifiers only',
    tags: ['Strong'],
    values: {
      source: 'Mic',
      pad: 'On',
      gain_in: 24,
      low_gain: 5,
      mid_gain: 0,
      top_gain: 5
    }
  }
]

// A band on the sheet: its gain over its four pitches, which are said
// short, so that the four stand side by side.
const band = (ui, key, title) => {
  const pitches = choice(ui.p[`${key}_hz`], { ui })
  pitches.querySelectorAll('button').forEach((button) => {
    button.setAttribute('aria-label', button.textContent)
    button.textContent = button.textContent.replace(/ (k?)Hz/, '$1')
  })
  return h('div.party-band', {},
    value(ui.p[`${key}_gain`], { ui, title, bipolar: true }), pitches)
}

const partyLine = (ui) => [
  glass(
    header(ui, { note: 'Three bands on one line' }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      dragged(ui)(picture(ui, draw(ui), {
        label: 'What the three bands do together, and dotted what they ' +
          'would come to if they simply added. Under it the module on ' +
          'one wire: its transformer, first amplifier, the three coils ' +
          'and last amplifier, each filled as far as the sound fills ' +
          'it. Drag a dot across for its band\'s pitch and up for its gain'
      })))),
  sheet(
    values(
      band(ui, 'low', 'Low'),
      band(ui, 'mid', 'Middle'),
      band(ui, 'top', 'Top'),
      value(ui.p.mix, { ui })),
    foot(ui, choice(ui.p.source, { ui }), toggle(ui.p.pad, { ui })))
]

mount((ui) => {
  // The coil's window draws one band: the one turned the furthest.
  ui.coilBand = () => ({
    shape: COIL_BELL,
    ...alone(bandsOf(ui).reduce((a, b) =>
      (Math.abs(b.gain) > Math.abs(a.gain) ? b : a)))
  })
  return partyLine(ui)
}, { presets: PRESETS })
