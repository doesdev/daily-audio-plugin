// Rounds' editor. The glass shows what only this plugin has: the
// course, as ringers write it, turned on its side. Each column is one
// time round, its places from the first at the top to the last at the
// foot, and a line is drawn for each place's sound as it was played,
// through every row, so the way it hunts and dodges is seen whole.
// The row now sounding is in ink, numbered, with a ring on the stroke
// being heard; the way back to rounds is marked; and the rows to come
// shrink as the sound that goes in now will fall by them.

import {
  mount, h, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, choice, menu, flag, foot
} from './kit/kit.js'
import {
  LONGEST_COURSE, MOST_BELLS, course, placesOf, row, said, shown
} from './ring.js'

// The longest stroke the plugin tells of, in ms, as src/lib.rs.
const LONGEST_STROKE_MS = 1500

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const LINES = ['method', 'bells']
const TIMES = ['stroke', 'stroke_ms']
const FALLS = ['fall', 'freeze']
const EDGES = ['edges']

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// What the plugin last said of where the ringing is.
const whereOf = (ui, length, bells) => ({
  now: Math.round(ui.m.row_now.value * LONGEST_COURSE) % length,
  place: Math.min(bells - 1, Math.round(ui.m.place_now.value * MOST_BELLS))
})

const strokeOf = (ui) =>
  Math.round(ui.m.stroke_now.value * LONGEST_STROKE_MS) ||
  Math.round(ui.p.stroke_ms.plain)

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const method = Math.round(ui.p.method.plain)
  const bells = Math.round(ui.p.bells.plain)
  const length = course(method, bells)
  const { now, place } = whereOf(ui, length, bells)
  const frozen = ui.p.freeze.plain > 0.5
  const fall = frozen ? 1 : 10 ** (ui.p.fall.plain / 20)
  const inkOf = (keys, rest) =>
    keys.includes(pen.touched) ? pen.accent : rest
  const font = fontOf()
  ctx.lineJoin = ctx.lineCap = 'round'

  // In words: where in the course, and how long a stroke is.
  ctx.font = `13px ${font}`
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'left'
  ctx.fillStyle = inkOf(LINES, pen.ink)
  ctx.fillText(said(method, bells, now), 0, 14)
  ctx.textAlign = 'right'
  ctx.fillStyle = inkOf(TIMES, pen.soft)
  const ms = strokeOf(ui)
  ctx.fillText(`A stroke is ${ms} ms, a row ${ms * bells} ms`, width, 14)

  const [left, right, top, foot] = [46, width - 10, 40, height - 30]
  const fits = Math.max(2, Math.floor((right - left) / 22) + 1)
  const rows = shown(length, now, fits)
  const gap = (right - left) / Math.max(1, rows.length - 1)
  const x = (k) => left + k * gap
  const pitch = (foot - top) / Math.max(1, bells - 1)
  const y = (at) => top + at * pitch

  // The places, counted down the side, and a faint rule for each.
  ctx.font = `11px ${font}`
  ctx.textBaseline = 'middle'
  ctx.textAlign = 'left'
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  Array.from({ length: bells }).forEach((_, at) => {
    ctx.fillStyle = pen.soft
    ctx.fillText(String(at + 1), 0, y(at))
    ctx.beginPath()
    ctx.moveTo(left - 10, y(at))
    ctx.lineTo(right, y(at))
    ctx.stroke()
  })

  // Rounds, wherever the course comes back to it, dashed.
  // A window that starts before rounds reads the end of the course
  // before it, as the ringing did.
  const each = rows.map((r) => ({
    r,
    at: placesOf(row(method, bells, ((r % length) + length) % length))
  }))
  ctx.setLineDash([3, 4])
  ctx.strokeStyle = inkOf(LINES, pen.soft)
  each.forEach(({ r }, k) => {
    if (r % length !== 0) return
    ctx.beginPath()
    ctx.moveTo(x(k), top - 12)
    ctx.lineTo(x(k), foot + 12)
    ctx.stroke()
  })
  ctx.setLineDash([])

  // A line for each sound as it was played, through every row. The
  // first and the last stroke as played are drawn heavier, so one
  // that hunts and one that dodges can each be followed.
  const line = (bell) => {
    ctx.beginPath()
    each.forEach(({ at }, k) =>
      k ? ctx.lineTo(x(k), y(at[bell])) : ctx.moveTo(x(k), y(at[bell])))
    ctx.stroke()
  }
  Array.from({ length: bells }).forEach((_, bell) => {
    const heavy = bell === 0 || bell === bells - 1
    ctx.lineWidth = heavy ? 2 : 1
    ctx.strokeStyle = inkOf(LINES, heavy ? pen.ink : pen.soft)
    line(bell)
  })

  // Each stroke of every row, a dot. The rows to come shrink as what
  // is played now will fall by them; frozen, they do not.
  const nowAt = each.findIndex(({ r }) => r === now)
  each.forEach(({ at }, k) => {
    // Rows gone by are small: what is played now is not in them.
    const ahead = k - nowAt
    const size = ahead < 0 ? 1.5 : 1.5 + 2.5 * fall ** ahead
    at.forEach((place) => {
      ctx.beginPath()
      ctx.arc(x(k), y(place), size, 0, Math.PI * 2)
      ctx.fillStyle = k < nowAt ? pen.soft : inkOf(FALLS, pen.ink)
      ctx.fill()
    })
  })

  // The row now: its sounds numbered as they were played, the stroke
  // being heard ringed, and the edge between strokes shown by how
  // far the ring spreads.
  if (nowAt >= 0) {
    const cx = x(nowAt)
    // As large as the places leave room for, so no two numbers touch.
    const r = Math.min(9, pitch / 2 - 0.5)
    ctx.textAlign = 'center'
    ctx.font = `${Math.min(12, Math.round(pitch - 1))}px ${font}`
    each[nowAt].at.forEach((at, bell) => {
      ctx.clearRect(cx - r, y(at) - r, r * 2, r * 2)
      ctx.fillStyle = inkOf(LINES, pen.ink)
      ctx.fillText(String(bell + 1), cx, y(at) + 1)
    })
    const edge = (2 + 6 * ui.p.edges.value) * Math.min(1, pitch / 24)
    ctx.lineWidth = 1.5
    ctx.strokeStyle = inkOf(EDGES, pen.ink)
    ctx.beginPath()
    ctx.arc(cx, y(place), r + edge / 2, 0, Math.PI * 2)
    ctx.stroke()
    // What comes in goes into this row: dashed, as every input is.
    ctx.setLineDash([2, 4])
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(cx, top - 16)
    ctx.lineTo(cx, top - r - 2)
    ctx.moveTo(cx, foot + r + 2)
    ctx.lineTo(cx, foot + 16)
    ctx.stroke()
    ctx.setLineDash([])
  }

  // The rows counted along the foot.
  ctx.font = `11px ${font}`
  ctx.textAlign = 'center'
  ctx.textBaseline = 'alphabetic'
  const every = Math.max(1, Math.ceil(28 / gap))
  each.forEach(({ r }, k) => {
    if (r % every !== 0 && r !== now) return
    ctx.fillStyle = r === now ? pen.ink : pen.soft
    const counted = ((r % length) + length) % length
    ctx.fillText(String(counted), x(k), height - 2)
  })
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'Eight bells hunting',
    tags: ['Long'],
    values: { method: 'Plain hunt', bells: 8, stroke: '1/8', fall: -2 }
  },
  {
    name: 'Bob minor',
    tags: ['Short'],
    values: { method: 'Plain bob', bells: 6, stroke: '1/8', fall: -1 }
  },
  {
    name: 'A beat on four',
    tags: ['Short', 'Rhythm'],
    values: {
      method: 'Plain bob', bells: 4, stroke: '1/8', fall: -4, edges: 2, mix: 60
    }
  },
  {
    name: 'A bar that turns over',
    tags: ['Long'],
    values: {
      method: 'Plain hunt', bells: 8, stroke: '1/8', fall: -1, edges: 2
    }
  },
  {
    name: 'Held, to compare',
    tags: ['Still'],
    values: { method: 'Held', bells: 8, stroke: '1/8', fall: -2 }
  }
]

// The note under the name says what is ringing.
const ringing = (ui) => {
  const note = h('span')
  const show = () => {
    const bells = Math.round(ui.p.bells.plain)
    const names = ['', '', '', '', 'Minimus', 'Doubles', 'Minor', 'Triples',
      'Major']
    const method = ui.p.method.row.choices[Math.round(ui.p.method.plain)]
    note.textContent = method === 'Held'
      ? `An echo of ${bells}, held`
      : `${method} ${names[bells]}`
  }
  ui.p.method.on(show)
  ui.p.bells.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: ringing(ui) }),
    stage(
      readouts(
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The course on its side: a column for each time round, ' +
          'the places from top to foot, and a line for each sound as ' +
          'it was played through every row; the row now numbered, ' +
          'the stroke being heard ringed. Drag across for Bells, up ' +
          'for Fall',
        drag: { x: ui.p.bells, y: ui.p.fall }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Ringing',
        handles: [ui.p.bells, ui.p.stroke, ui.p.stroke_ms, ui.p.fall]
      },
      {
        name: 'Level',
        handles: [ui.p.edges, ui.p.mix, ui.p.output]
      }
    ], {
      render: (handle) => handle === ui.p.stroke
        ? menu(handle, { ui })
        : value(handle, { ui, bipolar: handle === ui.p.output })
    }),
    foot(ui, choice(ui.p.method, { ui }), flag(ui.p.freeze, { ui })))
], { presets: PRESETS })
