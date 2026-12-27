// Off Script's editor. The glass shows what only this plugin has: one
// time round the part, from left to right, with the level usual at
// each place dashed over it and the level this time as dim columns,
// which pass dry. A column that went far enough past its habit to be
// sent is solid, and each of its echoes stands where it will land and
// as loud, round the bar, so what is answered is seen against what
// is not, and why.

import {
  mount, h, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, menu, follows, foot, tellSide, onSide
} from './kit/kit.js'
import {
  COLUMNS, columnsOf, echoColumns, echoesOf, modelled, said,
  sentSaid, sentShare
} from './script.js'

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const HABIT = ['memory', 'slack', 'round']
const SENT = ['margin', 'fills']
const ECHOES = ['time', 'feedback', 'tone']

// The picture's top and bottom, in dB.
const [TOP, FOOT] = [0, -48]
// How often the page asks the plugin's side for the round, in ms.
const ASKS = 90

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const draw = (ui, latest) => (pen) => {
  const { ctx, width, height } = pen
  const told = latest()
  const place = ui.m.place.value
  const cells = told ? columnsOf(told, place) : modelled()
  const inkOf = (keys, rest) => keys.includes(pen.touched) ? pen.accent : rest
  const font = fontOf()
  const margin = ui.p.margin.plain
  const beats = told?.beats || 4
  const runs = echoesOf(cells, {
    margin,
    feedback: ui.p.feedback.plain,
    columns: echoColumns(ui.p.time.plain, beats)
  })

  const [left, right, top, bottom] = [44, width - 4, 40, height - 22]
  const step = (right - left) / COLUMNS
  const wide = Math.max(1, step * 0.68)
  const x = (k) => left + k * step
  const y = (db) => top +
    (TOP - Math.min(TOP, Math.max(FOOT, db))) / (TOP - FOOT) * (bottom - top)

  // In words: what it knows, and what it is doing now.
  ctx.font = `13px ${font}`
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'left'
  ctx.fillStyle = inkOf(HABIT, pen.ink)
  ctx.fillText(said(told), 0, 14)
  ctx.textAlign = 'right'
  ctx.fillStyle = pen.soft
  if (told && !told.stopped) {
    ctx.fillText(sentSaid(ui.m.sent.value), right, 14)
  }

  // Levels across, and a line a beat.
  ctx.font = `11px ${font}`
  ctx.lineWidth = 1
  ;[0, -12, -24, -36].forEach((db) => {
    ctx.textAlign = 'left'
    ctx.fillStyle = pen.soft
    ctx.fillText(db ? `${db}` : '0 dB', 0, y(db) + 4)
    ctx.strokeStyle = pen.line
    ctx.beginPath()
    ctx.moveTo(left, Math.round(y(db)) + 0.5)
    ctx.lineTo(right, Math.round(y(db)) + 0.5)
    ctx.stroke()
  })
  const each = Math.max(1, Math.ceil(beats / 16))
  Array.from({ length: beats }, (_, k) => k).forEach((k) => {
    const at = left + k / beats * (right - left)
    ctx.strokeStyle = inkOf(['round'], pen.line)
    ctx.beginPath()
    ctx.moveTo(Math.round(at) - 0.5, top - 8)
    ctx.lineTo(Math.round(at) - 0.5, bottom)
    ctx.stroke()
    if (k % each) return
    ctx.fillStyle = inkOf(['round'], pen.soft)
    ctx.fillText(`${k + 1}`, at + 2, height - 4)
  })

  // This time round: dim where it passed dry, solid where it was sent.
  cells.forEach(({ now, over, reached }, k) => {
    if (now <= FOOT + 1) return
    const sent = sentShare(over, margin) >= 0.05
    ctx.fillStyle = sent
      ? inkOf(SENT, reached ? pen.ink : pen.soft)
      : pen.line
    ctx.fillRect(x(k), y(now), wide, bottom - y(now))
  })

  // What is usual, dashed; with Margin held, how far past it a moment
  // must go to be sent.
  const habit = (lift, ink) => {
    ctx.strokeStyle = ink
    ctx.setLineDash([3, 3])
    ctx.beginPath()
    let drawing = false
    cells.forEach(({ usual }, k) => {
      if (usual === null) {
        drawing = false
        return
      }
      const at = [x(k) + step / 2, y(usual + lift)]
      drawing ? ctx.lineTo(...at) : ctx.moveTo(...at)
      drawing = true
    })
    ctx.stroke()
    ctx.setLineDash([])
  }
  ctx.lineWidth = 1.5
  habit(0, inkOf(HABIT, pen.soft))
  if (pen.touched === 'margin') habit(margin, pen.accent)

  // Each echo where it lands, thinner than what it echoes and parted
  // from the floor, so an echo is never taken for a hit.
  const thin = Math.max(1, wide * 0.45)
  runs.forEach(({ echoes }) => echoes.forEach(({ at, level }) => {
    if (level <= FOOT) return
    ctx.fillStyle = inkOf(ECHOES, pen.ink)
    const from = x(at) + (wide - thin) / 2
    ctx.fillRect(from, y(level), thin, Math.max(1, bottom - 3 - y(level)))
  }))

  // Where the song stands.
  if (told && !told.stopped) {
    const at = left + place * (right - left)
    ctx.fillStyle = pen.ink
    ctx.fillRect(at - 0.75, top - 8, 1.5, bottom - top + 8)
  }
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'Answer the fills',
    tags: ['Drums'],
    values: { margin: 6, fills: 100 }
  },
  {
    name: 'Accents only',
    tags: ['Drums', 'Gentle'],
    values: { margin: 3, fills: 0, time: '1/8', feedback: 30 }
  },
  {
    name: 'Long throw',
    tags: ['Slow'],
    values: { margin: 8, time: '1/4', feedback: 70, tone: 3500 }
  },
  {
    name: 'Bass push',
    tags: ['Bass'],
    values: { margin: 3, time: '1/8D', feedback: 50, memory: 6 }
  },
  {
    name: 'Two-bar phrase',
    tags: ['Rhythm'],
    values: { round: '2 bars', margin: 6, time: '1/4D', feedback: 55 }
  },
  {
    name: 'Short slap',
    tags: ['Quick'],
    values: { margin: 4, time: '1/16', feedback: 15, tone: 10000 }
  }
]

// The note under the name says whose habit it is.
const whose = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.value > 0.5
      ? 'Answers what strays from the sidechain\'s habit'
      : 'Answers what strays from its own habit'
  }
  ui.p.key.on(show)
  show()
  return note
}

// The round as the plugin's side last told it. The page asks, so that
// nothing piles up for an editor that is shut.
const listening = () => {
  let told = null
  onSide((said) => { if (said?.columns) told = said })
  window.setInterval(() => tellSide({ round: true }), ASKS)
  return () => told
}

mount((ui) => [
  glass(
    header(ui, { note: whose(ui) }),
    stage(
      readouts(
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui, listening()), {
        label: 'One time round the part: what is usual at each place ' +
          'dashed, the level this time dim where it passed dry and ' +
          'solid where it was sent, and each echo where it lands. ' +
          'Drag up for Margin, across for Repeats',
        drag: { x: ui.p.feedback, y: ui.p.margin }
      }))),
  sheet(
    groups(ui, [
      { name: 'Answer', handles: [ui.p.margin, ui.p.fills] },
      { name: 'Echo', handles: [ui.p.time, ui.p.feedback, ui.p.tone] },
      { name: 'Habit', handles: [ui.p.round, ui.p.memory, ui.p.slack] },
      { name: 'Output', handles: [ui.p.mix, ui.p.output] }
    ], {
      render: (handle) => [ui.p.round, ui.p.time].includes(handle)
        ? menu(handle, { ui })
        : value(handle, { ui, bipolar: handle === ui.p.output })
    }),
    foot(ui, follows(ui)))
], { presets: PRESETS })
