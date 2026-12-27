// Kit Room's editor. The glass shows the room's one shape: how long
// each pitch rings. Pitch runs along the bottom and seconds up the
// side; the line is the time the room takes to fall 60 dB there, and
// under it the sound is drawn dying away, brightest where it has
// only just been made. The five dots are the five times: dragged up
// and down for how long, across for where, and the wheel over one is
// how far it reaches. The sheet has the same as numbers, a tab for
// each kind, with the way out always beside them. While there is a predelay the room
// stands off the ground by as much, with the gap empty under it, and
// the gap can be dragged too. Either side of the room stands the
// kit's equaliser: one for what goes in and one for what comes out.
// Opened, it takes the glass and the sheet until it is put away.

import {
  mount, glass, h, header, stage, column, readouts, meter, picture, sheet,
  values, value, toggle, foot, eitherSide, groups, normOf
} from './kit/kit.js'
import {
  POINTS, TIMES, acrossOf, frameOf, heldAt, liftOf, pitchAt, pitchSaid,
  placed, roomFor, secondsAt
} from './room.js'

// The times with a line across the picture, in seconds.
const LINES = [0.5, 2, 5, 10, 30]
// How many columns the dying sound is drawn in.
const COLUMNS = 120

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const clamp = (x, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, x))

// The five as they are set, in Hz, seconds and octaves.
const pointsOf = (ui) => POINTS.map(([time, pitch, wide]) => ({
  secs: ui.p[time].plain, hz: ui.p[pitch].plain, wide: ui.p[wide].plain
}))

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const wait = ui.p.predelay
  const { left, right, top, bottom, ground } =
    frameOf(width, height, wait.value)
  const points = placed(pointsOf(ui))
  // A time stands as high as its setting is along its range, so a
  // dot dragged is a setting moved by as much.
  const row = ui.p[TIMES[0]].row
  const heightOf = (secs) =>
    Math.pow(clamp((secs - row.lo) / (row.hi - row.lo)), 1 / row.skew)
  const x = (share) => left + share * (right - left)
  const y = (share) => bottom - share * (bottom - top)
  const seconds = secondsAt(points)
  const line = (share) => heightOf(seconds(pitchAt(share)))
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

  // The five times, each a dot at its pitch, and the pitch under it
  // where the one before has left room to say it. A held one is said
  // whatever is in its way.
  const placeOf = ({ hz }) => {
    ctx.font = `500 11px ${font}`
    const said = pitchSaid(hz)
    const wide = ctx.measureText(said).width
    const at = clamp(x(acrossOf(hz)) - wide / 2, left, right - wide)
    return { said, at, end: at + wide }
  }
  const heldOne = POINTS.findIndex((keys) => keys.includes(pen.touched))
  const places = points.map(placeOf)
  const clear = (i, j) => i === j || places[i].end + 6 < places[j].at ||
    places[j].end + 6 < places[i].at
  const spoken = [heldOne, 0, 1, 2, 3, 4].reduce((done, i) =>
    i < 0 || done.includes(i) || !done.every((j) => clear(i, j))
      ? done
      : [...done, i], [])
  points.forEach(({ hz, secs, wide }, i) => {
    const held = i === heldOne
    const [px, py] = [x(acrossOf(hz)), y(heightOf(secs))]
    if (held) {
      ctx.strokeStyle = pen.accent
      ctx.lineWidth = 1
      ctx.beginPath()
      ctx.moveTo(Math.round(px) + 0.5, py)
      ctx.lineTo(Math.round(px) + 0.5, bottom)
      ctx.stroke()
    }
    // How far one with a width of its own reaches: a bar through it.
    if (wide > ui.p[POINTS[i][2]].row.lo) {
      const reach = 2 ** (wide / 2)
      ctx.strokeStyle = held ? pen.accent : pen.soft
      ctx.lineWidth = 2
      ctx.beginPath()
      ctx.moveTo(clamp(x(acrossOf(hz / reach)), left, right), py)
      ctx.lineTo(clamp(x(acrossOf(hz * reach)), left, right), py)
      ctx.stroke()
    }
    ctx.fillStyle = held ? pen.accent : pen.ink
    ctx.beginPath()
    ctx.arc(px, py, held ? 5.5 : 4.5, 0, Math.PI * 2)
    ctx.fill()
    if (!spoken.includes(i)) return
    ctx.fillStyle = held ? pen.accent : pen.soft
    ctx.font = `${held ? '500 ' : ''}11px ${font}`
    ctx.fillText(places[i].said, places[i].at, height - 8)
  })

  if (frozen) {
    ctx.fillStyle = pen.ink
    ctx.font = `500 13px ${font}`
    const said = 'Frozen'
    ctx.fillText(said, right - ctx.measureText(said).width, top + 12)
  }
}

// The picture as controls. Press near a dot and it is taken hold of:
// up and down is its time and across its pitch, which goes no nearer
// its neighbours than the room can part them. The first few pixels say
// which way is meant, so a time is set without its pitch going astray;
// go on the other way and that is taken up too. The wheel over a dot is
// how far it reaches. Press under the room and it is the predelay,
// which goes from where it was. A double-click puts what is under it
// back to its default.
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
    return heldAt(frame, placed(pointsOf(ui)), x, y)
  }
  // How far the pointer goes one way before that way is taken up.
  const SLACK = 5
  let held = null
  const take = (handle) => {
    held.taken.push(handle)
    handle.begin()
  }
  const taken = (handle) => held.taken.includes(handle)
  const move = (event) => {
    const { frame, x, y } = where(event)
    if (held.at === 'predelay') {
      const wait = ui.p.predelay
      wait.move(clamp(held.value + (held.y - y) / liftOf(frame)))
      return
    }
    const [time, pitch] = POINTS[held.at].map((key) => ui.p[key])
    if (!taken(time) && Math.abs(y - held.y) > SLACK) take(time)
    if (!taken(pitch) && Math.abs(x - held.x) > SLACK) take(pitch)
    if (taken(time)) {
      time.move(clamp(held.value + (held.y - y) / (frame.bottom - frame.top)))
    }
    if (taken(pitch)) {
      const share = acrossOf(held.hz) +
        (x - held.x) / (frame.right - frame.left)
      const [lo, hi] = roomFor(placed(pointsOf(ui)), held.at)
      pitch.move(normOf(pitch.row, clamp(pitchAt(share), lo, hi)))
    }
  }
  el.dataset.drag = 'true'
  el.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    const at = under(event)
    const { x, y } = where(event)
    const main = at === 'predelay' ? ui.p.predelay : ui.p[TIMES[at]]
    const hz = at === 'predelay' ? 0 : placed(pointsOf(ui))[at].hz
    held = { at, x, y, hz, value: main.value, taken: [] }
    if (at === 'predelay') take(main)
    el.setPointerCapture(event.pointerId)
    ui.touch(main.row.key)
  })
  el.addEventListener('pointermove', (event) => {
    if (held) move(event)
  })
  const stop = () => {
    if (!held) return
    held.taken.forEach((handle) => handle.end())
    held = null
    ui.touch(null)
  }
  el.addEventListener('pointerup', stop)
  el.addEventListener('pointercancel', stop)
  el.addEventListener('dblclick', (event) => {
    const at = under(event)
    const keys = at === 'predelay' ? [at] : POINTS[at]
    keys.map((key) => ui.p[key]).forEach((handle) =>
      handle.set(handle.row.default))
  })
  el.addEventListener('wheel', (event) => {
    const at = under(event)
    if (at === 'predelay') return
    event.preventDefault()
    const wide = ui.p[POINTS[at][2]]
    const more = event.deltaY || event.deltaX
    wide.turn(clamp(wide.value - Math.sign(more) * 0.04))
  }, { passive: false })
  return el
}

const times = (...secs) =>
  Object.fromEntries(TIMES.map((key, i) => [key, secs[i]]))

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
  },
  {
    name: 'A hall behind the voice',
    tags: ['Large', 'Voice'],
    values: {
      size: 110,
      predelay: 30,
      duck: 9,
      duck_back: 350,
      hz_2: 300,
      ...times(1.6, 2, 2.4, 1.8, 0.9)
    }
  },
  {
    name: 'A big room that stops dead',
    tags: ['Drums', 'Effect'],
    values: { size: 130, gate: 260, ...times(1.8, 2.4, 2.6, 2.2, 1.4) }
  },
  {
    name: 'Close, in a small room',
    tags: ['Small'],
    values: { size: 45, distance: 15, ...times(0.5, 0.6, 0.7, 0.6, 0.4) }
  }
]

// A number for one of the five, under the pitch it is at.
const atPitch = (ui, handle, pitch) => {
  const el = value(handle, { ui })
  const title = el.querySelector('.kit-title')
  const show = () => { title.textContent = pitchSaid(pitch.plain) }
  pitch.on(show)
  show()
  return el
}

mount((ui) => {
  const room = dragged(ui)(picture(ui, draw(ui), {
    label: 'How long each pitch rings: pitch along the bottom, ' +
      'seconds up the side, and the line where the room has fallen ' +
      '60 dB. Under it the sound is drawn dying away, brighter the ' +
      'more the room is ringing now. The five dots are the five ' +
      'times: drag one up or down for how long, across for where, and ' +
      'turn the wheel over it for how far it reaches. While there is a ' +
      'predelay the room stands off the ground by as much: drag the ' +
      'gap to change it'
  }))
  const of = (which) => POINTS.map((keys) => ui.p[keys[which]])
  // The pitch a time or a width is at, for its name.
  const pitches = new Map([0, 2].flatMap((which) =>
    of(which).map((handle, i) => [handle, of(1)[i]])))
  const tabs = groups(ui, [
    { name: 'Time', handles: of(0) },
    { name: 'Pitch', handles: of(1) },
    { name: 'Width', handles: of(2) },
    {
      name: 'Space',
      handles: [ui.p.predelay, ui.p.distance, ui.p.size, ui.p.wander]
    },
    { name: 'Ducking', handles: [ui.p.duck, ui.p.duck_back, ui.p.gate] }
  ], {
    render: (handle) => pitches.has(handle)
      ? atPitch(ui, handle, pitches.get(handle))
      : value(handle, { ui })
  })
  const out = values(
    value(ui.p.mix, { ui }),
    value(ui.p.output, { ui, bipolar: true }))
  const own = h('div.room-own', {}, tabs, out)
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
