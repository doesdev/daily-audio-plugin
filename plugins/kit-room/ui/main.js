// Kit Room's editor. The glass shows the room's one shape: how long
// each pitch rings. Pitch runs along the bottom and seconds up the
// side; the line is the time the room takes to fall 60 dB there, and
// under it the sound is drawn dying away, brightest where it has
// only just been made. The five dots are the five times, and each
// can be dragged where it stands. Either side of the room stands the
// kit's equaliser: one for what goes in and one for what comes out.
// Opened, it takes the glass and the sheet until it is put away.

import {
  mount, glass, header, stage, column, readouts, meter, picture, sheet,
  values, value, toggle, foot, equaliser, h
} from './kit/kit.js'

// The five times, lowest pitch first, and the pitch each is set at.
export const TIMES = [
  ['decay_63', 63], ['decay_250', 250], ['decay_1k', 1000],
  ['decay_4k', 4000], ['decay_16k', 16000]
]
// The pitches the picture runs between.
const HZ = [20, 20000]
// The times with a line across the picture, in seconds.
const LINES = [0.5, 2, 5, 10, 30]
// How many columns the dying sound is drawn in.
const COLUMNS = 120

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const clamp = (x, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, x))

// Where a pitch stands across the picture, 0 to 1.
export const acrossOf = (hz) =>
  Math.log(hz / HZ[0]) / Math.log(HZ[1] / HZ[0])

// The room's time at any place across, for the five as they are set:
// each time at its own pitch, the outer two held to the edges, and
// between two an eased run from one to the other, on the scale the
// picture is drawn in. The room's own run between two is close to
// this and not exactly it.
export const timeAt = (heights) => (share) => {
  const at = TIMES.map(([, hz]) => acrossOf(hz))
  const next = at.findIndex((x) => x > share)
  if (next === 0) return heights[0]
  if (next < 0) return heights[heights.length - 1]
  const along = (share - at[next - 1]) / (at[next] - at[next - 1])
  const eased = (1 - Math.cos(Math.PI * along)) / 2
  return heights[next - 1] + (heights[next] - heights[next - 1]) * eased
}

// Which of the five is nearest a place across.
export const nearest = (share) => TIMES
  .map(([, hz], i) => [Math.abs(acrossOf(hz) - share), i])
  .reduce((a, b) => (b[0] < a[0] ? b : a))[1]

// The part of the picture the room is drawn in.
const frameOf = (width, height) =>
  ({ left: 40, right: width - 14, top: 14, bottom: height - 26 })

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const { left, right, top, bottom } = frameOf(width, height)
  const handles = TIMES.map(([key]) => ui.p[key])
  // A time stands as high as its setting is along its range, so a
  // dot dragged is a setting moved by as much.
  const row = handles[0].row
  const heightOf = (secs) =>
    Math.pow(clamp((secs - row.lo) / (row.hi - row.lo)), 1 / row.skew)
  const x = (share) => left + share * (right - left)
  const y = (share) => bottom - share * (bottom - top)
  const line = timeAt(handles.map((handle) => handle.value))
  const frozen = ui.p.freeze.plain === 1
  const font = fontOf()
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // The seconds, as lines across.
  ctx.font = `11px ${font}`
  ctx.lineWidth = 1
  LINES.forEach((secs) => {
    const at = Math.round(y(heightOf(secs))) + 0.5
    ctx.strokeStyle = pen.line
    ctx.beginPath()
    ctx.moveTo(left, at)
    ctx.lineTo(right, at)
    ctx.stroke()
    ctx.fillStyle = pen.soft
    const said = `${secs} s`
    ctx.fillText(said, left - 8 - ctx.measureText(said).width, at + 4)
  })

  // The sound dying away under the line: as bright as the room is
  // ringing now, and fading upward as it would over the seconds.
  // Frozen it does not fade, since nothing in it is dying.
  const lit = 0.14 + 0.6 * clamp(ui.m.tail.value)
  // Whole pixels, so no two columns lie over one another and show
  // as a stripe.
  const edge = (i) => Math.round(left + i * (right - left) / COLUMNS)
  Array.from({ length: COLUMNS }, (_, i) => i).forEach((i) => {
    const upTo = y(line((i + 0.5) / COLUMNS))
    const fade = ctx.createLinearGradient(0, bottom, 0, upTo)
    fade.addColorStop(0, pen.ink)
    fade.addColorStop(1, frozen ? pen.ink : 'transparent')
    ctx.globalAlpha = lit
    ctx.fillStyle = fade
    ctx.fillRect(edge(i), upTo, edge(i + 1) - edge(i), bottom - upTo)
  })
  ctx.globalAlpha = 1

  // The line itself: where each pitch has fallen 60 dB.
  ctx.strokeStyle = pen.ink
  ctx.lineWidth = 2
  ctx.setLineDash(frozen ? [2, 6] : [])
  ctx.beginPath()
  Array.from({ length: 241 }, (_, i) => i / 240).forEach((share, i) =>
    (i ? ctx.lineTo : ctx.moveTo).call(ctx, x(share), y(line(share))))
  ctx.stroke()
  ctx.setLineDash([])

  // The five times, each a dot at its pitch, and the pitch under it.
  TIMES.forEach(([key, hz], i) => {
    const held = pen.touched === key
    const [px, py] = [x(acrossOf(hz)), y(handles[i].value)]
    if (held) {
      ctx.strokeStyle = pen.accent
      ctx.lineWidth = 1
      ctx.beginPath()
      ctx.moveTo(Math.round(px) + 0.5, py)
      ctx.lineTo(Math.round(px) + 0.5, bottom)
      ctx.stroke()
    }
    ctx.fillStyle = held ? pen.accent : pen.ink
    ctx.beginPath()
    ctx.arc(px, py, held ? 5.5 : 4.5, 0, Math.PI * 2)
    ctx.fill()
    ctx.fillStyle = held ? pen.accent : pen.soft
    ctx.font = `${held ? '500 ' : ''}11px ${font}`
    const said = hz < 1000 ? `${hz} Hz` : `${hz / 1000} kHz`
    ctx.fillText(said, px - ctx.measureText(said).width / 2, height - 8)
  })

  if (frozen) {
    ctx.fillStyle = pen.ink
    ctx.font = `500 13px ${font}`
    const said = 'Frozen'
    ctx.fillText(said, right - ctx.measureText(said).width, top + 12)
  }
}

// The picture as five controls: press near a dot and it is taken
// hold of, and goes up and down with the pointer. A double-click
// puts the nearest back to its default.
const dragged = (ui) => (el) => {
  const handles = TIMES.map(([key]) => ui.p[key])
  // Where the pointer is in the room's part of the picture, 0 to 1
  // across and up, whatever the editor is scaled to.
  const where = (event) => {
    const box = el.getBoundingClientRect()
    const frame = frameOf(box.width, box.height)
    return [
      (event.clientX - box.left - frame.left) / (frame.right - frame.left),
      (frame.bottom - (event.clientY - box.top)) / (frame.bottom - frame.top)
    ]
  }
  let held = null
  el.dataset.drag = 'true'
  el.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    const [across, up] = where(event)
    held = handles[nearest(across)]
    el.setPointerCapture(event.pointerId)
    held.begin()
    ui.touch(held.row.key)
    held.move(clamp(up))
  })
  el.addEventListener('pointermove', (event) => {
    if (held) held.move(clamp(where(event)[1]))
  })
  const stop = () => {
    if (!held) return
    held.end()
    held = null
    ui.touch(null)
  }
  el.addEventListener('pointerup', stop)
  el.addEventListener('pointercancel', stop)
  el.addEventListener('dblclick', (event) => {
    const handle = handles[nearest(where(event)[0])]
    handle.set(handle.row.default)
  })
  return el
}

const times = (...secs) =>
  Object.fromEntries(TIMES.map(([key], i) => [key, secs[i]]))

const PRESETS = [
  { name: 'A hall', values: { size: 100, ...times(2.6, 2.2, 2, 1.6, 0.8) } },
  {
    name: 'A small bright room',
    values: { size: 40, ...times(0.5, 0.6, 0.6, 0.6, 0.5) }
  },
  {
    name: 'A plate, more or less',
    values: { size: 60, wander: 30, ...times(1.2, 1.8, 2.2, 2.2, 1.4) }
  },
  {
    name: 'Long and dark',
    values: { size: 160, ...times(5, 4, 3, 1.2, 0.5) }
  },
  {
    name: 'A stone church',
    values: { size: 200, wander: 70, ...times(7, 6, 5, 3, 1.2) }
  },
  {
    name: 'Only the top rings',
    values: { size: 80, ...times(0.3, 0.4, 1, 3, 4) }
  }
]

// The two equalisers: what each is called, what it is, and its shape
// as a line for its button.
const EQS = [
  ['pre', 'Before the room', 'what goes into the room',
    'M2 16C8 16 9 8 14 8H26'],
  ['post', 'After the room', 'what comes out of it',
    'M2 15C6 15 6 8 11 8S15 11 19 11S22 14 26 14']
]

mount((ui) => {
  const eqs = EQS.map(([set, name, what, line]) => {
    const eq = equaliser(ui, {
      set,
      label: `The equaliser ${name.toLowerCase()}: ${what}. The sound as ` +
        'columns, the curve over it, and a dot for each band. Drag a dot ' +
        'to move its band, double-click the glass to add one there'
    })
    const parts = [eq.picture, eq.row, eq.values, eq.foot]
    const button = h('button.kit-option.room-eq', {
      type: 'button', onclick: () => show(open === set ? null : set)
    }, h('svg.kit-icon.kit-eq-drawn', {
      viewBox: '0 0 28 20', 'aria-hidden': 'true'
    }, h('path', { d: line })), name)
    return { set, what, eq, parts, button }
  })
  let open = null
  const room = dragged(ui)(picture(ui, draw(ui), {
    label: 'How long each pitch rings: pitch along the bottom, ' +
      'seconds up the side, and the line where the room has fallen ' +
      '60 dB. Under it the sound is drawn dying away, brighter the ' +
      'more the room is ringing now. The five dots are the five ' +
      'times: drag one up or down'
  }))
  const own = values(
    ...TIMES.map(([key]) => value(ui.p[key], { ui })),
    value(ui.p.size, { ui }),
    value(ui.p.wander, { ui }),
    value(ui.p.mix, { ui }),
    value(ui.p.output, { ui, bipolar: true }))
  own.classList.add('room-values')
  const freeze = toggle(ui.p.freeze, { ui })
  const done = h('button.kit-option.room-done', {
    type: 'button', onclick: () => show(null)
  }, 'Done')
  const note = h('span.room-eq-note')
  // The room's own face, or one of the equalisers in its place.
  const show = (set) => {
    open = set
    ;[room, own, freeze].forEach((el) => { el.hidden = Boolean(set) })
    done.hidden = !set
    eqs.forEach((one) => {
      one.parts.forEach((el) => { el.hidden = one.set !== set })
      one.button.setAttribute('aria-pressed', String(one.set === set))
    })
    note.textContent = eqs.find((one) => one.set === set)?.what ??
      'what goes into the room, and what comes out of it'
  }
  show(null)
  return [
    glass(
      header(ui, { note: 'The kit\'s reverb, alone' }),
      h('div.room-eq-bar', {},
        h('span.room-eq-title', {}, 'Equaliser'),
        eqs.map((one) => one.button), note),
      stage(
        column(
          readouts(
            meter(ui.m.input, { title: 'In' }),
            meter(ui.m.level, { title: 'Out' }))),
        room,
        eqs.map((one) => one.eq.picture))),
    sheet(
      eqs.map((one) => one.eq.row),
      own,
      eqs.map((one) => one.eq.values),
      foot(ui, freeze, eqs.map((one) => one.eq.foot), done))
  ]
}, { presets: PRESETS })
