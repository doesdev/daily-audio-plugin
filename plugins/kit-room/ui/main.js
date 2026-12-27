// Kit Room's editor. The glass shows the room's one shape: how long
// each pitch rings. Pitch runs along the bottom and seconds up the
// side; the line is the time the room takes to fall 60 dB there, and
// under it the sound is drawn dying away, brightest where it has
// only just been made. The five dots are the five times, and each
// can be dragged where it stands. While there is a predelay the room
// stands off the ground by as much, with the gap empty under it, and
// the gap can be dragged too. Either side of the room stands the
// kit's equaliser: one for what goes in and one for what comes out.
// Opened, it takes the glass and the sheet until it is put away.

import {
  mount, glass, header, stage, column, readouts, meter, picture, sheet,
  values, value, toggle, foot, eitherSide
} from './kit/kit.js'
import {
  TIMES, acrossOf, frameOf, heldAt, liftOf, timeAt
} from './room.js'

// The times with a line across the picture, in seconds.
const LINES = [0.5, 2, 5, 10, 30]
// How many columns the dying sound is drawn in.
const COLUMNS = 120

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const clamp = (x, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, x))

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const wait = ui.p.predelay
  const { left, right, top, bottom, ground } =
    frameOf(width, height, wait.value)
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

  // The gap while the room waits: the sound going in is a dashed line
  // on the ground, and the room begins over it. How long the gap is
  // stands in it where there is room to say it.
  const waiting = pen.touched === 'predelay'
  if (waiting || ground - bottom >= 1) {
    ctx.strokeStyle = waiting ? pen.accent : pen.soft
    ctx.lineWidth = waiting ? 2 : 1
    ctx.setLineDash([2, 4])
    ctx.beginPath()
    ctx.moveTo(left, Math.round(ground) - 0.5)
    ctx.lineTo(right, Math.round(ground) - 0.5)
    ctx.stroke()
    ctx.setLineDash([])
    if (waiting) {
      ctx.beginPath()
      ctx.moveTo(left, bottom)
      ctx.lineTo(right, bottom)
      ctx.stroke()
    }
  }
  if (ground - bottom >= 16) {
    ctx.font = `${waiting ? '500 ' : ''}11px ${font}`
    ctx.fillStyle = waiting ? pen.accent : pen.soft
    ctx.fillText(wait.text, left + 6, (ground + bottom) / 2 + 4)
  }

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

// The picture as six controls. Press near a dot and it is taken hold
// of, and goes to the pointer and up and down with it. Press under the
// room and it is the predelay, which goes from where it was, so that a
// press alone moves nothing. A double-click puts either back to its
// default.
const dragged = (ui) => (el) => {
  // Where the pointer is in the picture, in its own pixels whatever
  // the editor is scaled to, and the room's part of it.
  const where = (event) => {
    const box = el.getBoundingClientRect()
    const scale = box.width / el.offsetWidth || 1
    const [width, height] = [box.width / scale, box.height / scale]
    return {
      x: (event.clientX - box.left) / scale,
      y: (event.clientY - box.top) / scale,
      frame: frameOf(width, height, ui.p.predelay.value)
    }
  }
  const under = (event) => {
    const { frame, x, y } = where(event)
    return ui.p[heldAt(frame, x, y)]
  }
  let held = null
  let from = null
  const move = (event) => {
    const { frame, y } = where(event)
    held.move(clamp(held === ui.p.predelay
      ? from.value + (from.y - y) / liftOf(frame)
      : (frame.bottom - y) / (frame.bottom - frame.top)))
  }
  el.dataset.drag = 'true'
  el.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    held = under(event)
    from = { value: held.value, y: where(event).y }
    el.setPointerCapture(event.pointerId)
    held.begin()
    ui.touch(held.row.key)
    move(event)
  })
  el.addEventListener('pointermove', (event) => {
    if (held) move(event)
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
    const handle = under(event)
    handle.set(handle.row.default)
  })
  return el
}

const times = (...secs) =>
  Object.fromEntries(TIMES.map(([key], i) => [key, secs[i]]))

const PRESETS = [
  {
    name: 'A hall',
    tags: ['Large'],
    values: { size: 100, ...times(2.6, 2.2, 2, 1.6, 0.8) }
  },
  {
    name: 'A small bright room',
    tags: ['Small', 'Bright'],
    values: { size: 40, ...times(0.5, 0.6, 0.6, 0.6, 0.5) }
  },
  {
    name: 'A plate, more or less',
    tags: ['Bright'],
    values: { size: 60, wander: 30, ...times(1.2, 1.8, 2.2, 2.2, 1.4) }
  },
  {
    name: 'Long and dark',
    tags: ['Large', 'Dark'],
    values: { size: 160, predelay: 25, ...times(5, 4, 3, 1.2, 0.5) }
  },
  {
    name: 'A stone church',
    tags: ['Large', 'Dark'],
    values: {
      size: 200, wander: 70, predelay: 45, ...times(7, 6, 5, 3, 1.2)
    }
  },
  {
    name: 'Only the top rings',
    tags: ['Bright', 'Effect'],
    values: { size: 80, ...times(0.3, 0.4, 1, 3, 4) }
  }
]

mount((ui) => {
  const room = dragged(ui)(picture(ui, draw(ui), {
    label: 'How long each pitch rings: pitch along the bottom, ' +
      'seconds up the side, and the line where the room has fallen ' +
      '60 dB. Under it the sound is drawn dying away, brighter the ' +
      'more the room is ringing now. The five dots are the five ' +
      'times: drag one up or down. While there is a predelay the room ' +
      'stands off the ground by as much: drag the gap to change it'
  }))
  const own = values(
    ...TIMES.map(([key]) => value(ui.p[key], { ui })),
    value(ui.p.predelay, { ui }),
    value(ui.p.size, { ui }),
    value(ui.p.wander, { ui }),
    value(ui.p.mix, { ui }),
    value(ui.p.output, { ui, bipolar: true }))
  own.classList.add('room-values')
  const freeze = toggle(ui.p.freeze, { ui })
  // The kit's two equalisers, either side of the room: one open takes
  // the room's picture and settings' place.
  const eqs = eitherSide(ui, { around: 'the room', own: [room, own, freeze] })
  return [
    glass(
      header(ui, { note: 'The kit\'s reverb, alone' }),
      eqs.bar,
      stage(
        column(
          readouts(
            meter(ui.m.input, { title: 'In' }),
            meter(ui.m.level, { title: 'Out' }))),
        room,
        eqs.pictures)),
    sheet(eqs.rows, own, eqs.values, foot(ui, freeze, eqs.foots, eqs.done))
  ]
}, { presets: PRESETS })
