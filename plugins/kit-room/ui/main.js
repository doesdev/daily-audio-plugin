// Kit Room's editor. The glass shows the room's one shape: how long
// each pitch rings. Pitch runs along the bottom and seconds up the
// side; the line is the time the room takes to fall 60 dB there, and
// under it the sound in the room is drawn as it is, each pitch as tall
// as the seconds it has left to ring. Each dot is a time at a pitch: dragged up and
// down for how long, across for where, and the wheel over one is how
// far it reaches. There are five to begin with, a double-click on the
// line adds one, up to ten, and a right-click gives one a shape or takes
// it away. The sheet has the same as numbers, a tab for each kind, with the way out always beside them. While there is a
// predelay the room stands off the ground by as much, with the gap
// empty under it, and the gap can be dragged too. Either side of the
// room stands the kit's equaliser: one for what goes in and one for
// what comes out.
// Opened, it takes the glass and the sheet until it is put away. While
// Place is the tab that is open the glass is the room seen from above:
// its walls, the sound, where it is heard, and the way each wall sends
// the one to the other. The sound and the walls are there to drag.

import {
  mount, glass, h, header, stage, column, readouts, meter, picture, sheet,
  values, value, menu, toggle, foot, eitherSide, groups, normOf, picker,
  tellSide, onSide, popup, nudged,
  plainOf
} from './kit/kit.js'
import {
  packed, readSound, soundField, takesSounds
} from './kit/sound-file.js'
import { heardAt, toneBands, toneTarget } from './kit/tone.js'
import {
  BANDS, LONGEST, echoedFor, nearSaid, placeOf, settingsFor
} from './capture.js'
import {
  APART, AUTO, BELL, CLOSE, ECHO_DB, ECHO_MS, FIVE, POINTS, TIMES, acrossOf,
  backTo, bouncesOf, echoFrame, echoTall, floorOf, frameOf, gapBy, heldAt,
  inUse, leftOf, letClose, liftOf, offBy, pitchAt, pitchSaid, placed, planOf, roomFor, secondsAt, sizeFrom, spotAt,
  takenAt, topOf, trued, widthOf, withOne, without
} from './room.js'

// The times with a line across the picture, in seconds.
const LINES = [0.5, 2, 5, 10, 30]
// How many columns the dying sound is drawn in.
const COLUMNS = 120

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const clamp = (x, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, x))

// What a list is set to, by its place there and by its name.
const chosenAt = ({ row, value }) =>
  Math.round(value * (row.choices.length - 1))
const chosenOf = ({ row, value }) =>
  row.choices[Math.round(value * (row.choices.length - 1))]

// Every point as it is set, in Hz, seconds and octaves, and those in use
// where the room has them.
const pointsOf = (ui) => POINTS.map(([time, pitch, wide, on, stands]) => ({
  secs: ui.p[time].plain,
  hz: ui.p[pitch].plain,
  wide: ui.p[wide].plain,
  on: ui.p[on].plain === 1,
  stands: chosenAt(ui.p[stands])
}))
// How near two of them may stand.
const isClose = (ui) => ui.p.close.plain === 1
const apartOf = (ui) => isClose(ui) ? CLOSE : APART
const usedOf = (ui) => placed(inUse(pointsOf(ui)), apartOf(ui))

// Settings in their own terms, by key, as one step to undo.
const wear = (ui, plain, more = []) => {
  const values = [...ui.store.get().values]
  Object.entries(plain).forEach(([key, to]) => {
    const { index, row } = ui.p[key]
    values[index] = normOf(row, to)
  })
  ui.session.apply(values, more)
}

// A time stands as high as its setting is along its range, so a dot
// dragged is a setting moved by as much.
const heightOf = (ui) => {
  const { lo, hi, skew } = ui.p[TIMES[0]].row
  return (secs) => Math.pow(clamp((secs - lo) / (hi - lo)), 1 / skew)
}

// Where each dot is drawn.
const spotsOf = (ui, { left, right, top, bottom }) => {
  const tall = heightOf(ui)
  return usedOf(ui).map(({ hz, secs }) => [
    left + acrossOf(hz) * (right - left),
    bottom - tall(secs) * (bottom - top)
  ])
}

// The seconds the room takes to die away at a pitch, for points as it has
// them. The room's side is asked, with the settings as they are here,
// each time they move or anything else the line goes by does, and `changed` is called when it has answered.
const ownLine = (ui, changed) => {
  const asked = new Map()
  let [last, count, off] = ['', 0, null]
  onSide((said) => {
    const seconds = asked.get(said?.line?.of)
    if (!seconds) return
    // Answers come in the order they were asked for.
    ;[...asked.keys()].filter((of) => of <= said.line.of)
      .forEach((of) => asked.delete(of))
    off = offBy(seconds, said.line.secs)
    changed()
  })
  return (points) => {
    const seconds = secondsAt(points)
    const now = JSON.stringify([ui.p.size.value, ui.p.style.value,
      points.map(({ hz, secs, wide, stands }) => [hz, secs, wide, stands])])
    if (now !== last) {
      last = now
      asked.set(++count, seconds)
      tellSide({ line: count, settings: ui.store.get().values })
    }
    return off ? trued(seconds, off) : seconds
  }
}

const draw = (ui, capture, chosen, lineOf) => (pen) => {
  const { ctx, width, height } = pen
  const wait = ui.p.predelay
  const { left, right, top, bottom, ground } =
    frameOf(width, height, wait.value)
  const points = usedOf(ui)
  const tall = heightOf(ui)
  const x = (share) => left + share * (right - left)
  const y = (share) => bottom - share * (bottom - top)
  const seconds = lineOf(points)
  const line = (share) => tall(seconds(pitchAt(share)))
  const frozen = ui.p.freeze.plain === 1
  const font = fontOf()
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // The seconds, as lines across.
  ctx.font = `11px ${font}`
  ctx.lineWidth = 1
  LINES.forEach((secs) => {
    const at = Math.round(y(tall(secs))) + 0.5
    ctx.strokeStyle = pen.line
    ctx.beginPath()
    ctx.moveTo(left, at)
    ctx.lineTo(right, at)
    ctx.stroke()
    ctx.fillStyle = pen.soft
    const said = `${secs} s`
    ctx.fillText(said, left - 8 - ctx.measureText(said).width, at + 4)
  })

  // The sound in the room, each pitch as tall as the seconds it has
  // left: up to the line while it is fed, and sinking from there as it
  // dies. Behind it all the line has room for, faintly. Until the host
  // has sent the sound, that is lit by how loud all of it is.
  // Frozen it does not fade, since nothing in it is dying.
  const sound = pen.signal?.around?.post?.before
  const lit = sound ? 0.14 : 0.14 + 0.6 * clamp(ui.m.tail.value)
  // Whole pixels, so no two columns lie over one another and show
  // as a stripe.
  const edge = (i) => Math.round(left + i * (right - left) / COLUMNS)
  // An old box has no top: nothing is drawn where there is no sound.
  const ends = acrossOf(topOf(chosenOf(ui.p.style)))
  Array.from({ length: COLUMNS }, (_, i) => i).forEach((i) => {
    if ((i + 0.5) / COLUMNS > ends) return
    const upTo = y(line((i + 0.5) / COLUMNS))
    const fade = ctx.createLinearGradient(0, bottom, 0, upTo)
    fade.addColorStop(0, pen.ink)
    fade.addColorStop(1, frozen ? pen.ink : 'transparent')
    ctx.globalAlpha = lit
    ctx.fillStyle = fade
    ctx.fillRect(edge(i), upTo, edge(i + 1) - edge(i), bottom - upTo)
  })
  if (sound) {
    const left = leftOf(sound, seconds)
    const of = (i) => left.slice(Math.floor(i * left.length / COLUMNS),
      Math.ceil((i + 1) * left.length / COLUMNS))
    ctx.globalAlpha = 0.6
    Array.from({ length: COLUMNS }, (_, i) => i).forEach((i) => {
      const upTo = y(tall(Math.max(...of(i))))
      if (upTo >= bottom) return
      // Half as bright at its top as at its foot.
      const fade = ctx.createLinearGradient(0, bottom, 0, 2 * upTo - bottom)
      fade.addColorStop(0, pen.ink)
      fade.addColorStop(1, 'transparent')
      ctx.fillStyle = frozen ? pen.ink : fade
      ctx.fillRect(edge(i), upTo, edge(i + 1) - edge(i), bottom - upTo)
    })
  }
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

  // The room it was set from, where one was let go of here: dotted, with
  // a gap where its own noise hid how long it rang.
  const { now, words } = capture
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 3
  ctx.setLineDash([0.1, 6])
  ctx.beginPath()
  now?.rung.reduce((drawn, [hz, secs]) => {
    if (secs === null) return false
    ;(drawn ? ctx.lineTo : ctx.moveTo).call(ctx, x(acrossOf(hz)),
      y(tall(secs)))
    return true
  }, false)
  ctx.stroke()
  ctx.setLineDash([])
  const about = words()
  if (about) {
    ctx.font = `11px ${font}`
    ctx.fillStyle = pen.soft
    ctx.fillText(about, left + 6, top + 14)
  }

  // The line itself: where each pitch has fallen 60 dB.
  const along = (from, to) => {
    ctx.beginPath()
    Array.from({ length: 241 }, (_, i) => from + (to - from) * i / 240)
      .forEach((share, i) =>
        (i ? ctx.lineTo : ctx.moveTo).call(ctx, x(share), y(line(share))))
    ctx.stroke()
  }
  if (ends < 1) {
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 1
    along(ends, 1)
  }
  ctx.strokeStyle = pen.ink
  ctx.lineWidth = 2
  ctx.setLineDash(frozen ? [2, 6] : [])
  along(0, ends)
  ctx.setLineDash([])

  // The times, each a dot at its pitch, and the pitch under it
  // where the one before has left room to say it. A held one is said
  // whatever is in its way.
  const placeOf = ({ hz }) => {
    ctx.font = `500 11px ${font}`
    const said = pitchSaid(hz)
    const wide = ctx.measureText(said).width
    const at = clamp(x(acrossOf(hz)) - wide / 2, left, right - wide)
    return { said, at, end: at + wide }
  }
  const heldOne = points
    .findIndex(({ place }) => POINTS[place].includes(pen.touched))
  const places = points.map(placeOf)
  const clear = (i, j) => i === j || places[i].end + 6 < places[j].at ||
    places[j].end + 6 < places[i].at
  const spoken = [heldOne, ...points.keys()].reduce((done, i) =>
    i < 0 || done.includes(i) || !done.every((j) => clear(i, j))
      ? done
      : [...done, i], [])
  points.forEach((point, i) => {
    const { hz, secs, stands, place } = point
    const held = i === heldOne
    const [px, py] = [x(acrossOf(hz)), y(tall(secs))]
    if (held) {
      ctx.strokeStyle = pen.accent
      ctx.lineWidth = 1
      ctx.beginPath()
      ctx.moveTo(Math.round(px) + 0.5, py)
      ctx.lineTo(Math.round(px) + 0.5, bottom)
      ctx.stroke()
    }
    // How far one that stands off the line reaches: a bar through it, with
    // an end to it where the shape has an edge there.
    const wide = widthOf(point)
    if (wide > AUTO) {
      const reach = 2 ** (wide / 2)
      const ends = [hz / reach, hz * reach]
        .map((at) => clamp(x(acrossOf(at)), left, right))
      ctx.strokeStyle = held ? pen.accent : pen.soft
      ctx.lineWidth = 2
      ctx.beginPath()
      ctx.moveTo(ends[0], py)
      ctx.lineTo(ends[1], py)
      if (stands !== BELL) {
        ends.forEach((at) => {
          ctx.moveTo(at, py - 5)
          ctx.lineTo(at, py + 5)
        })
      }
      ctx.stroke()
    }
    ctx.fillStyle = held ? pen.accent : pen.ink
    ctx.beginPath()
    ctx.arc(px, py, held ? 5.5 : 4.5, 0, Math.PI * 2)
    ctx.fill()
    // The one the keys move, while they are on the picture.
    if (chosen.shown && place === chosen.place) {
      ctx.strokeStyle = held ? pen.accent : pen.ink
      ctx.lineWidth = 1.5
      ctx.beginPath()
      ctx.arc(px, py, 9, 0, Math.PI * 2)
      ctx.stroke()
    }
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

// Metres in the air a sound goes in a thousandth of a second.
const METRES_A_MS = 0.343
// How long a scale is drawn, in metres: the longest that is not long.
const SCALES = [20, 10, 5, 2, 1]

// With no walls it is the plan of a plain room that says how far off
// the sound is, and its walls are not drawn.
const planNow = (ui) => {
  const shape = chosenOf(ui.p.shape)
  return {
    walled: shape !== 'None',
    ...planOf(shape === 'None' ? 'Box' : shape,
      ui.p.size.plain / 100, ui.p.distance.plain / 100)
  }
}

const metres = (x) => x < 10 ? x.toFixed(1) : String(Math.round(x))

// The recording's own first echoes, in the place of our walls: a line
// for each thousandth of a second, as high as it is loud, and brighter
// with what is coming in.
const drawEchoes = (ui, heard) => (pen) => {
  const { ctx, width, height } = pen
  const { left, right, top, ground } = echoFrame(width, height)
  const font = fontOf()
  const held = pen.touched === 'walls'
  const step = (right - left) / ECHO_MS
  ctx.font = `11px ${font}`
  ctx.lineWidth = 1
  ;[0, 50, 100, 150, 200].forEach((ms) => {
    const x = Math.round(left + ms * step) + 0.5
    ctx.strokeStyle = pen.line
    ctx.beginPath()
    ctx.moveTo(x, top)
    ctx.lineTo(x, ground)
    ctx.stroke()
    ctx.fillStyle = pen.soft
    const said = ms === 200 ? '200 ms' : String(ms)
    const wide = ctx.measureText(said).width
    ctx.fillText(said, ms === 200 ? right - wide : x - (ms ? wide / 2 : 0),
      ground + 16)
  })
  ctx.fillStyle = held ? pen.accent : pen.ink
  ctx.globalAlpha = 0.6 + 0.4 * clamp(ui.m.input.value)
  heard.forEach((under, ms) => {
    const tall = echoTall(under + ui.p.walls.plain) * (ground - top)
    ctx.fillRect(left + ms * step + 0.5, ground - tall,
      Math.max(1, step - 1), tall)
  })
  ctx.globalAlpha = 1
  ctx.fillStyle = held ? pen.accent : pen.soft
  ctx.font = `500 11px ${font}`
  ctx.fillText(`The recording's own first ${heard.length} ms, and then our room`,
    left, height - 8)
}

const drawPlace = (ui, capture) => (pen) => {
  if (capture.echoes) return drawEchoes(ui, capture.echoes)(pen)
  const { ctx, width, height } = pen
  const plan = planNow(ui)
  const { corners, from, to, long, walled } = plan
  const floor = floorOf(width, height, plan)
  const font = fontOf()
  const held = (key) => pen.touched === key
  const lineTo = (points, shut) => {
    ctx.beginPath()
    points.map(floor.at).forEach(([x, y], i) =>
      (i ? ctx.lineTo : ctx.moveTo).call(ctx, x, y))
    if (shut) ctx.closePath()
  }
  const write = (said, x, y, colour, right) => {
    ctx.fillStyle = colour
    ctx.fillText(said, right ? x - ctx.measureText(said).width : x, y)
  }
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // The way by each wall, brighter the louder it comes: one that goes
  // twice as far is half as loud. They light with what is coming in.
  const direct = Math.hypot(from[0] - to[0], from[1] - to[1])
  const bounces = walled ? bouncesOf(plan) : []
  const loud = 10 ** (ui.p.walls.plain / 20) *
    (0.45 + 0.55 * clamp(ui.m.input.value))
  bounces.forEach(({ from: one, hit, way }) => {
    ctx.globalAlpha = clamp(loud * direct / way, 0.08, 1)
    ctx.strokeStyle = held('walls') ? pen.accent : pen.ink
    ctx.lineWidth = 1
    lineTo([one, hit, to])
    ctx.stroke()
  })
  ctx.globalAlpha = 1

  // The straight way from each side of the sound.
  const both = [from, [-from[0], from[1]]]
  ctx.strokeStyle = held('distance') ? pen.accent : pen.soft
  ctx.lineWidth = held('distance') ? 2 : 1
  ctx.setLineDash([2, 4])
  both.forEach((one) => {
    lineTo([one, to])
    ctx.stroke()
  })
  ctx.setLineDash([])

  if (walled) {
    ctx.strokeStyle = held('size') ? pen.accent : pen.ink
    ctx.lineWidth = 2
    lineTo(corners, true)
    ctx.stroke()
  }

  // The sound is two dots, and who hears it a ring.
  both.map(floor.at).forEach(([x, y]) => {
    ctx.fillStyle = held('distance') ? pen.accent : pen.ink
    ctx.beginPath()
    ctx.arc(x, y, held('distance') ? 5.5 : 4.5, 0, Math.PI * 2)
    ctx.fill()
  })
  const [hx, hy] = floor.at(to)
  ctx.strokeStyle = pen.ink
  ctx.lineWidth = 2
  ctx.beginPath()
  ctx.arc(hx, hy, 5, 0, Math.PI * 2)
  ctx.stroke()
  ctx.font = `11px ${font}`
  // Under the ring where there is room for it, with nothing drawn behind
  // it, and else under the wall.
  const wide = 2 * Math.max(...corners.map(([x]) => x))
  const side = wide / 2 * floor.scale
  const said = ctx.measureText('You').width
  const under = hy + (side > 40 ? 20 : side + 14)
  ctx.clearRect(hx - said / 2 - 2, under - 10, said + 4, 13)
  write('You', hx - said / 2, under, pen.soft)

  // What there is to say of it, along the foot.
  const foot = height - 8
  const first = Math.min(...bounces.map(({ way }) => way)) - direct
  const later = metres(first / METRES_A_MS)
  ctx.font = `500 11px ${font}`
  write(walled
    ? `${metres(long)} by ${metres(wide)} m, first wall after ${later} ms`
    : 'No walls. Choose a Shape to have some',
  floor.left, foot, held('size') ? pen.accent : pen.soft)
  const scale = SCALES.find((many) => many * floor.scale < 90) ?? 1
  const end = floor.right
  const start = end - scale * floor.scale
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(start, foot - 8)
  ctx.lineTo(start, foot - 4)
  ctx.lineTo(end, foot - 4)
  ctx.lineTo(end, foot - 8)
  ctx.stroke()
  ctx.font = `11px ${font}`
  write(`${scale} m`, start - 6, foot, pen.soft, true)
}

// The plan as a control: the sound is dragged nearer and further, and
// anywhere else the walls out and in. The wheel is how loud they are,
// and a double-click puts what is under it back to its default.
const placeDragged = (ui, capture, isOpen) => (el) => {
  const where = (event) => {
    const box = el.getBoundingClientRect()
    const scale = box.width / el.offsetWidth || 1
    const plan = planNow(ui)
    const at = [(event.clientX - box.left) / scale,
      (event.clientY - box.top) / scale]
    const floor = floorOf(box.width / scale, box.height / scale, plan)
    if (capture.echoes) {
      const { top, ground } = echoFrame(box.width / scale, box.height / scale)
      return { at, tall: ground - top, key: 'walls' }
    }
    return { at, plan, floor, key: takenAt(floor, plan, ...at) }
  }
  let held = null
  el.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || !isOpen()) return
    held = { ...where(event) }
    held.handle = ui.p[held.key]
    held.plain = held.handle.plain
    held.handle.begin()
    el.setPointerCapture(event.pointerId)
    ui.touch(held.key)
  })
  el.addEventListener('pointermove', (event) => {
    if (!held) return
    const { at } = where(event)
    const { handle, plain, plan, floor, tall } = held
    if (tall) {
      const to = plain + ECHO_DB * (held.at[1] - at[1]) / tall
      const { row } = handle
      return handle.move(normOf(row, clamp(to, row.lo, row.hi)))
    }
    // The whole of the way it can go is so much of the room's length.
    const plainNow = held.key === 'distance'
      ? plain - 100 * (at[0] - held.at[0]) / (0.54 * plan.long * floor.scale)
      : 100 * sizeFrom(floor, plain / 100, held.at, at)
    handle.move(normOf(handle.row, clamp(plainNow, handle.row.lo,
      handle.row.hi)))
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
    if (!isOpen()) return
    const handle = ui.p[where(event).key]
    handle.set(handle.row.default)
  })
  el.addEventListener('wheel', (event) => {
    if (!isOpen()) return
    event.preventDefault()
    const more = event.deltaY || event.deltaX
    ui.p.walls.turn(clamp(ui.p.walls.value - Math.sign(more) * 0.02))
  }, { passive: false })
  return el
}

// The picture as controls. Press near a dot and it is taken hold of:
// up and down is its time and across its pitch, which goes no nearer
// its neighbours than the room can part them. The first few pixels say
// which way is meant, so a time is set without its pitch going astray;
// go on the other way and that is taken up too. The wheel over a dot is
// how far it reaches. Press under the room and it is the predelay,
// which goes from where it was. A double-click on a dot, or under the
// room, puts what is there back, and anywhere else adds a dot; a
// right-click has the same in words, with the shape of a dot and taking it
// away. The keys do
// all of it too: the arrows move the dot that is ringed, with Ctrl go to
// the next one, Enter adds one and Delete takes it away.
const dragged = (ui, chosen, isOpen) => (el) => {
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
    const at = heldAt(frame, usedOf(ui), x, y)
    return at === 'predelay' ? at : usedOf(ui)[at]?.place
  }
  const on = (event) => {
    const { frame, x, y } = where(event)
    const spot = spotAt(spotsOf(ui, frame), [x, y])
    return {
      place: usedOf(ui)[spot]?.place ?? null,
      hz: pitchAt(clamp((x - frame.left) / (frame.right - frame.left))),
      below: y > frame.bottom
    }
  }
  const choose = (place) => {
    chosen.place = place
    tell()
  }
  const indexOf = (place) => usedOf(ui).findIndex((one) => one.place === place)
  // A place with a setting locked is not one to put a new dot in.
  const isFree = (place) => !POINTS[place]
    .some((key) => ui.session.isLocked(ui.p[key].index))
  const add = (hz) => hz && withOne(pointsOf(ui), hz, apartOf(ui), isFree)
  const put = (one) => {
    if (!one) return
    wear(ui, one.plain)
    choose(one.place)
  }
  const away = (place) => {
    const at = indexOf(place)
    const plain = without(pointsOf(ui), place, apartOf(ui))
    if (!plain) return
    wear(ui, plain)
    const left = usedOf(ui)
    choose(left[Math.min(at, left.length - 1)].place)
  }
  const back = (place) => wear(ui, backTo(pointsOf(ui), place, apartOf(ui),
    (key) => plainOf(ui.p[key].row, ui.p[key].row.default)))
  // Two dots close together, or a third of an octave apart as they were.
  const closeness = () => ['Dots may stand close',
    isClose(ui) ? 'chosen' : 'blank', '',
    () => wear(ui, letClose(pointsOf(ui), !isClose(ui)))]
  // The shapes one can be, the one it is marked.
  const shapesFor = (place) => {
    const handle = ui.p[POINTS[place][4]]
    const { choices } = handle.row
    return choices.map((name, i) =>
      [name, i === chosenAt(handle) ? 'chosen' : 'blank', '',
        () => handle.set(i / (choices.length - 1))])
  }
  // What is said of the dot the keys are on, for one who hears the page.
  const tell = () => {
    if (!isOpen()) return
    const all = usedOf(ui)
    const at = Math.max(0, indexOf(chosen.place))
    const one = all[at]
    el.setAttribute('aria-description', one
      ? `Dot ${at + 1} of ${all.length}: ${pitchSaid(one.hz)}, ` +
        ui.p[POINTS[one.place][0]].text + ['', ', a notch', ', a shelf'][one.stands]
      : 'No dots')
    el.refresh()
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
      const [lo, hi] = roomFor(usedOf(ui), indexOf(held.at), apartOf(ui))
      pitch.move(normOf(pitch.row, clamp(pitchAt(share), lo, hi)))
    }
  }
  el.dataset.drag = 'true'
  el.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || !isOpen()) return
    const at = under(event)
    if (at === undefined) return
    const { x, y } = where(event)
    const main = at === 'predelay' ? ui.p.predelay : ui.p[TIMES[at]]
    const hz = at === 'predelay' ? 0 : usedOf(ui)[indexOf(at)].hz
    if (at !== 'predelay') choose(at)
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
    if (!isOpen()) return
    const { place, hz, below } = on(event)
    if (place !== null) return back(place)
    if (below) return ui.p.predelay.set(ui.p.predelay.row.default)
    put(add(hz))
  })
  el.addEventListener('contextmenu', (event) => {
    if (!isOpen()) return
    const { place, hz, below } = on(event)
    if (place === null && below) return
    event.preventDefault()
    const one = place === null && add(hz)
    const items = place === null
      ? [one && ['Add a dot here', 'plus', '', () => put(one)], closeness()]
      : [
          ...shapesFor(place),
          ['Put it back', 'undo', '', () => back(place)],
          without(pointsOf(ui), place, apartOf(ui)) &&
            ['Take it away', 'bin', '', () => away(place)],
          closeness()
        ]
    if (place !== null) choose(place)
    popup(items, [event.clientX, event.clientY])
  })
  el.addEventListener('wheel', (event) => {
    if (!isOpen()) return
    const at = under(event)
    if (at === undefined || at === 'predelay') return
    event.preventDefault()
    const wide = ui.p[POINTS[at][2]]
    const more = event.deltaY || event.deltaX
    wide.turn(clamp(wide.value - Math.sign(more) * 0.04))
  }, { passive: false })
  el.addEventListener('pointerenter', () => isOpen() &&
    ui.hint?.('How long each pitch rings', 'Drag a dot to move it. ' +
      'Double-click to add one. Right-click one for its shape, or to ' +
      'take it away.'))
  el.addEventListener('pointerleave', () => ui.hint?.())
  const KEYS = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1 }
  el.addEventListener('keydown', (event) => {
    if (event.target !== el || !isOpen()) return
    const all = usedOf(ui)
    const at = Math.max(0, indexOf(chosen.place))
    const by = KEYS[event.key]
    const does = {
      Enter: () => put(add(gapBy(all, at, apartOf(ui)))),
      Delete: () => away(all[at]?.place),
      Backspace: () => away(all[at]?.place)
    }[event.key]
    if (!does && !by) return
    event.preventDefault()
    chosen.shown = true
    if (does) return all.length || event.key === 'Enter' ? does() : undefined
    if (!all.length) return
    const next = all[Math.max(0, Math.min(all.length - 1, at + by))]
    if (event.ctrlKey || event.metaKey) return choose(next.place)
    choose(all[at].place)
    const [time, pitch] = POINTS[all[at].place].map((key) => ui.p[key])
    const upright = event.key === 'ArrowUp' || event.key === 'ArrowDown'
    const handle = upright ? time : pitch
    const to = nudged(handle.row, handle.value, by, event.shiftKey)
    const [lo, hi] = roomFor(all, at, apartOf(ui))
      .map((hz) => normOf(pitch.row, hz))
    ui.touch(handle.row.key)
    handle.press(upright ? to : clamp(to, lo, hi))
    tell()
  })
  el.addEventListener('keyup', () => { if (!held && isOpen()) ui.touch(null) })
  // The ring is for the keys, and a press of the pointer is not one.
  el.addEventListener('focus', () => {
    chosen.shown = el.matches(':focus-visible')
    tell()
  })
  el.addEventListener('blur', () => {
    chosen.shown = false
    ui.touch(null)
    tell()
  })
  return el
}

const times = (...secs) =>
  Object.fromEntries(FIVE.map((key, i) => [key, secs[i]]))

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
  },
  {
    name: 'A sheet of steel',
    tags: ['Bright', 'Voice'],
    values: { style: 'Plate', ...times(2.4, 2.4, 2.2, 1.6, 0.8) }
  },
  {
    name: 'A short plate for a snare',
    tags: ['Drums', 'Bright'],
    values: { style: 'Plate', predelay: 12, ...times(0.7, 1, 1.3, 1.2, 0.7) }
  },
  {
    name: 'An old box, dark and grainy',
    tags: ['Dark', 'Drums'],
    values: { style: 'Seventies', size: 85, ...times(2, 2.2, 2.2, 1.3, 0.6) }
  },
  {
    name: 'A wide box that turns slowly',
    tags: ['Large', 'Keys'],
    values: {
      style: 'Eighties',
      size: 130,
      wander: 90,
      predelay: 20,
      ...times(3, 3.4, 3.2, 2.2, 1)
    }
  },
  {
    name: 'A long, tall hall from the middle',
    tags: ['Large'],
    values: {
      shape: 'Long', distance: 55, ...times(2.6, 2.4, 2.2, 1.6, 0.8)
    }
  },
  {
    name: 'A fan with you at the back',
    tags: ['Large', 'Voice'],
    values: { shape: 'Fan', distance: 85, ...times(1.6, 1.6, 1.5, 1.2, 0.7) }
  },
  {
    name: 'Under a round roof',
    tags: ['Effect'],
    values: {
      shape: 'Round', walls: 3, distance: 60, ...times(2.2, 2, 1.8, 1.4, 0.7)
    }
  },
  {
    name: 'Down a passage',
    tags: ['Small', 'Effect'],
    values: {
      shape: 'Passage',
      walls: 4,
      size: 60,
      distance: 70,
      ...times(0.8, 0.9, 1, 0.9, 0.5)
    }
  },
  {
    name: 'Thick, behind a voice',
    tags: ['Voice'],
    values: {
      size: 80,
      thickness: 60,
      predelay: 25,
      duck: 6,
      ...times(1.2, 1.5, 1.8, 1.4, 0.7)
    }
  },
  {
    name: 'A thick plate for a voice',
    tags: ['Voice', 'Bright'],
    values: {
      style: 'Plate', thickness: 45, predelay: 18, ...times(1, 1.6, 2, 1.8, 1)
    }
  },
  {
    name: 'A thick little room for drums',
    tags: ['Drums', 'Small'],
    values: {
      size: 50, thickness: 80, shape: 'Box', ...times(0.5, 0.6, 0.7, 0.6, 0.4)
    }
  },
  {
    name: 'A box that swells after the snare',
    tags: ['Drums', 'Effect'],
    values: {
      style: 'Eighties',
      thickness: 100,
      size: 110,
      gate: 380,
      ...times(1.6, 2.4, 3, 2.6, 1.6)
    }
  },
  {
    name: 'A bass that stays put',
    tags: ['Bass', 'Small'],
    values: {
      size: 45,
      breadth_lows: 0,
      breadth_under: 250,
      ...times(0.25, 0.4, 0.7, 0.7, 0.4)
    }
  },
  {
    name: 'A wide room with its lows in the middle',
    tags: ['Large', 'Keys'],
    values: {
      size: 120,
      breadth_lows: 0,
      breadth_under: 300,
      ...times(1.4, 2, 2.4, 2, 1.1)
    }
  },
  {
    name: 'A still room for a piano',
    tags: ['Keys'],
    values: { size: 115, wander: 0, ...times(2, 2.1, 2, 1.5, 0.7) }
  },
  {
    name: 'A wooden room',
    tags: ['Small', 'Dark'],
    values: {
      shape: 'Box',
      size: 65,
      distance: 50,
      ...times(0.6, 0.8, 0.9, 0.6, 0.3)
    }
  },
  {
    name: 'A tiled room',
    tags: ['Small', 'Bright'],
    values: {
      shape: 'Box',
      size: 35,
      walls: 3,
      distance: 60,
      ...times(0.5, 0.8, 1.3, 1.5, 0.8)
    }
  },
  {
    name: 'A few seats from the stage',
    tags: ['Large'],
    values: {
      shape: 'Fan', distance: 35, size: 110, ...times(2.1, 2, 1.9, 1.5, 0.8)
    }
  },
  {
    name: 'No boom, no hiss',
    tags: ['Voice'],
    values: {
      size: 90, predelay: 20, ...times(0.4, 0.9, 1.9, 1.2, 0.4)
    }
  },
  {
    name: 'A cloud to play under',
    tags: ['Large', 'Effect'],
    values: {
      size: 190,
      wander: 90,
      thickness: 50,
      ...times(4, 8, 12, 9, 3)
    }
  },
  {
    name: 'Air round a voice',
    tags: ['Voice', 'Large'],
    values: {
      size: 140,
      thickness: -60,
      predelay: 30,
      ...times(1.2, 1.6, 2.2, 2.4, 1.4)
    }
  },
  {
    name: 'Loose echoes for a snare',
    tags: ['Drums', 'Effect'],
    values: { size: 90, thickness: -100, ...times(0.7, 0.9, 1.1, 1.1, 0.7) }
  },
  {
    name: 'A hall that opens out',
    tags: ['Large'],
    values: { size: 150, swell: 220, ...times(2.2, 2.1, 1.9, 1.5, 0.8) }
  },
  {
    name: 'Stays, then stops',
    tags: ['Drums', 'Effect'],
    values: { size: 80, swell: 300, ...times(0.3, 0.3, 0.3, 0.3, 0.25) }
  },
  {
    name: 'Eighties, a hall that holds',
    tags: ['Large'],
    values: {
      style: 'Eighties',
      size: 150,
      swell: 400,
      predelay: 24,
      ...times(2.6, 2.5, 2.2, 1.8, 1.2)
    }
  },
  {
    name: 'Seventies, thick and short',
    tags: ['Drums', 'Dark'],
    values: {
      style: 'Seventies',
      thickness: 70,
      size: 60,
      ...times(0.8, 1, 1.1, 0.7, 0.3)
    }
  }
]

// A number for one of the points, under the pitch it is at.
const atPitch = (ui, handle, pitch) => {
  const el = handle.row.kind === 'list'
    ? menu(handle, { ui })
    : value(handle, { ui })
  const title = el.querySelector('.kit-title')
  const show = () => { title.textContent = pitchSaid(pitch.plain) }
  pitch.on(show)
  show()
  return el
}

const LABELS = {
  times: 'How long each pitch rings: pitch along the bottom, ' +
    'seconds up the side, and the line where the room has fallen ' +
    '60 dB. Under it is the sound in the room, each pitch as tall as ' +
    'the seconds it has left to ring. Each dot is a time at a pitch: ' +
    'drag one up or down for how long, across for where, and turn the ' +
    'wheel over it for how far it reaches. Double-click to add a dot, ' +
    'and right-click one for its shape, to take it away or for how close ' +
    'two may stand. By key, the ' +
    'arrows move the ringed dot, Ctrl and an arrow goes to the next, ' +
    'Enter adds one and Delete takes it away. While there is a ' +
    'predelay the room stands off the ground by as much: drag the ' +
    'gap to change it',
  place: 'The room from above: its walls, the sound as two dots, you as a ' +
    'ring, and the way each wall sends the one to the other, brighter ' +
    'the louder it comes. Drag the sound nearer or further, drag a wall ' +
    'for the size of the room, and turn the wheel for how loud the ' +
    'walls are. Matched to a recorded room it is that room\'s own first ' +
    'echoes instead, a line for each thousandth of a second, as high as ' +
    'it is loud: drag up or down for how loud they are'
}

const SWEEP = 'An impulse response: a click in a room, or a sweep made into one'

// The bands that give what comes out of our room the tone of theirs.
const bandsFor = ({ loud }) => {
  const [theirs, ours] = [1, 2].map((which) =>
    heardAt(loud.map((row) => [row[0], row[which]])))
  const target = toneTarget(theirs, ours)
  return target ? toneBands(target, { most: BANDS }).bands : []
}

const NOTHING = { rooms: [], at: null, stands: null }

// A recorded room, let go of on the editor or chosen from a dialog: the
// side listens to it, and what it says is set as one step to undo. A
// few are kept, for A and B and an undo to have the one they had.
const captured = (ui, changed) => {
  const state = { ...NOTHING, busy: null, trouble: '' }
  const say = (more) => {
    Object.assign(state, more)
    button.refresh()
    ui.presets.moved()
    changed()
  }
  const own = () => chosenAt(ui.p.echoes) > 0
  const place = () => placeOf(state, chosenAt(ui.p.echoes))
  const now = () => state.rooms[place()] ?? null
  const rows = () => Object.values(ui.p).map(({ row }) => row)
  // The equaliser as the settings alone would have it is ours to put
  // back, and any other is the person's.
  const cleared = () => {
    const alone = settingsFor(now(), bandsFor(now()), rows())
    const after = Object.entries(alone)
      .filter(([key]) => key.startsWith('post'))
    const ours = after.every(([key, plain]) => {
      const { row, value } = ui.p[key]
      return Math.abs(normOf(row, plain) - value) < 1e-4
    })
    return ours
      ? after.filter(([key]) => key.endsWith('_on')).map(([key]) => [key, 0])
      : []
  }
  const lay = (stands) => { if (stands) tellSide({ capture: { lay: stands } }) }
  const kept = { key: 'echoes', now: () => state.stands, put: lay }
  ui.session.also(kept)
  const begun = (at, more) => wear(ui, {
    ...Object.fromEntries(cleared()), ...echoedFor(state.rooms[at], at)
  }, more)
  const alone = () => wear(ui, settingsFor(now(), bandsFor(now()), rows()))
  const take = async (file) => {
    say({ busy: file.name, trouble: '' })
    try {
      const { name, channels } = await readSound(file, LONGEST)
      const two = channels.slice(0, 2)
      tellSide({
        capture: { take: { name, channels: two.length, data: packed(two) } }
      })
    } catch (ex) {
      say({ busy: null, trouble: ex.message })
    }
  }
  const field = soundField(take)
  const button = picker('A recorded room', {
    about: 'Begins this room with the first echoes of one that was ' +
      'recorded, and sets the rest to ring on as it did. Or sets it by ' +
      `its settings alone. ${SWEEP}. Or drop the file on the window`,
    said: () => state.busy
      ? 'Listening'
      : now()?.name ?? 'Match a room',
    items: () => [
      [now() ? 'Another recording' : 'Choose a recording', false, field.open],
      ...(now()
        ? [
            ['With its own first echoes', own(), () => begun(place())],
            ['By settings alone', !own(), alone],
            ['Let it go', false, () => {
              if (own()) ui.p.echoes.set(0)
              tellSide({ capture: { drop: true } })
            }]
          ]
        : [])
    ]
  })
  button.classList.add('room-match')
  ui.p.echoes.on(() => say({}))
  ui.presets.carries(() => own() ? now()?.name ?? '' : '')
  onSide((said) => {
    if (!said?.capture) return
    const { given, took, trouble, ...more } = said.capture
    if (given) return ui.presets.given({ ...given, put: lay })
    const before = state.stands
    say({ ...NOTHING, ...more, trouble: trouble ?? '' })
    if (!took) return
    begun(state.at, [{ before, after: state.stands, put: lay }])
  })
  takesSounds('Let go to match this room to it', take)
  tellSide({ capture: {} })
  return {
    button,
    field: field.el,
    get now () { return now() },
    // The echoes it begins with, where it is a recording's own.
    get echoes () {
      return own() && !chosenAt(ui.p.shape) ? now()?.echoed.heard ?? null : null
    },
    words: () => state.busy
      ? `Listening to ${state.busy}`
      : state.trouble || (now() ? nearSaid(now(), own()) : '')
  }
}

mount((ui) => {
  const capture = captured(ui, () => room?.refresh())
  // Which of the two the glass shows: the tab that is open says.
  let shown = 'times'
  const isShown = (which) => () => shown === which
  // The dot the keys are on.
  const chosen = { place: 2, shown: false }
  const drawings = {
    times: draw(ui, capture, chosen, ownLine(ui, () => room?.refresh())),
    place: drawPlace(ui, capture)
  }
  const room = placeDragged(ui, capture, isShown('place'))(
    dragged(ui, chosen, isShown('times'))(
      picture(ui, (pen) => drawings[shown](pen), { label: LABELS.times })))
  const of = (which) => POINTS.map((keys) => ui.p[keys[which]])
  // The pitch a time, a width or a shape is at, for its name.
  const pitches = new Map([0, 2, 4].flatMap((which) =>
    of(which).map((handle, i) => [handle, of(1)[i]])))
  // More of a kind than one row has room for: two rows, and smaller.
  const own = h('div.room-own')
  let isKind = true
  const count = () => {
    own.dataset.many = isKind && usedOf(ui).length > FIVE.length
  }
  of(3).forEach((handle) => handle.on(count))
  // Of each kind only those in use, in the order they stand in.
  const kinds = [0, 1, 2, 4].map((which) => of(which))
  const uses = (handles) => kinds.some(([first]) => first === handles[0])
    ? inUse(pointsOf(ui)).map(({ place }) => handles[place])
    : handles
  const tabs = groups(ui, [
    { name: 'Time', handles: of(0) },
    { name: 'Pitch', handles: of(1) },
    { name: 'Width', handles: of(2) },
    { name: 'Shape', handles: of(4) },
    { name: 'Room', handles: [ui.p.style, ui.p.predelay, ui.p.wander, ui.p.thickness] },
    {
      name: 'Place',
      handles: [ui.p.shape, ui.p.walls, ui.p.size, ui.p.distance]
    },
    {
      name: 'Sides',
      handles: [ui.p.breadth, ui.p.breadth_lows, ui.p.breadth_under]
    },
    {
      name: 'Dynamics',
      handles: [ui.p.swell, ui.p.duck, ui.p.duck_back, ui.p.gate]
    }
  ], {
    render: (handle) => {
      if (pitches.has(handle)) return atPitch(ui, handle, pitches.get(handle))
      if (handle.row.kind === 'list') return menu(handle, { ui })
      return value(handle, { ui, bipolar: handle === ui.p.thickness })
    },
    on: [...of(1), ...of(3)],
    uses,
    shown: (name) => {
      shown = name === 'Place' ? 'place' : 'times'
      isKind = ['Time', 'Pitch', 'Width', 'Shape'].includes(name)
      count()
      room.setAttribute('aria-label', LABELS[shown])
      // The dots can be worked by key, and the plan by its numbers.
      room.setAttribute('role', shown === 'times' ? 'application' : 'img')
      room.tabIndex = shown === 'times' ? 0 : -1
      if (shown === 'place') room.removeAttribute('aria-description')
      room.refresh()
    }
  })
  const out = values(
    value(ui.p.mix, { ui }),
    value(ui.p.output, { ui, bipolar: true }))
  own.append(...tabs, out)
  const freeze = toggle(ui.p.freeze, { ui })
  // The kit's two equalisers, either side of the room: one open takes
  // the room's picture and settings' place.
  const eqs = eitherSide(ui, {
    around: 'the room',
    own: [room, own, freeze, capture.button],
    // What the room gives, for its own picture.
    rests: 'post'
  })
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
    sheet(eqs.rows, own, eqs.values, foot(ui, freeze, capture.button, capture.field, eqs.foots, eqs.done))
  ]
}, { presets: PRESETS })
