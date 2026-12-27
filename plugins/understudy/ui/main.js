// Understudy's editor. The glass shows what only this plugin has: one
// time round the part, from left to right, with what is usual at each
// place as a ground and the part this time over it. Where the part
// fell far enough under its ground to be missing, what was played in
// its place is lit, as loud as it played, so a hit left out is seen
// as a gap in the part and its stand-in filling it.

import {
  mount, h, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, menu, follows, foot, tellSide, onSide
} from './kit/kit.js'
import {
  COLUMNS, columnsOf, modelled, said, standingSaid, standsOf, standsSaid
} from './script.js'

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const HABIT = ['memory', 'slack', 'round', 'learn']
const STAND = ['missing', 'stand_in']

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
  const runs = standsOf(cells)
  const inkOf = (keys, rest) => keys.includes(pen.touched) ? pen.accent : rest
  const font = fontOf()
  const beats = told?.beats || 4
  const playing = told && !told.stopped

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
  ctx.fillText(playing && ui.m.standing.value >= 0.05
    ? standingSaid(ui.m.standing.value)
    : standsSaid(runs), right, 14)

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

  // What is usual, as a ground: the part as it goes.
  ctx.fillStyle = pen.line
  cells.forEach(({ usual }, k) => {
    if (usual === null || usual <= FOOT + 1) return
    ctx.fillRect(x(k), y(usual), step + 0.5, bottom - y(usual))
  })
  // Its edge, purple while what shapes it is held.
  ctx.strokeStyle = inkOf(HABIT, pen.soft)
  ctx.lineWidth = 1.5
  ctx.beginPath()
  let drawing = false
  cells.forEach(({ usual }, k) => {
    if (usual === null) {
      drawing = false
      return
    }
    const at = [x(k) + step / 2, y(usual)]
    drawing ? ctx.lineTo(...at) : ctx.moveTo(...at)
    drawing = true
  })
  ctx.stroke()

  // This time round, over the ground, the part as it was played.
  cells.forEach(({ now, reached }, k) => {
    if (now <= FOOT + 1) return
    ctx.fillStyle = reached ? pen.soft : pen.line
    ctx.fillRect(x(k) + (step - wide) / 2, y(now), wide, bottom - y(now))
  })

  // Where it stood in: lit from what was played up to as loud as the
  // stand-in played, so the gap is seen filled.
  cells.forEach(({ now, stood }, k) => {
    if (stood === null || stood <= now) return
    ctx.fillStyle = inkOf(STAND, pen.ink)
    ctx.fillRect(x(k) + (step - wide) / 2, y(stood), wide, y(now) - y(stood))
  })
  ctx.font = `11px ${font}`
  ctx.textAlign = 'center'
  runs.forEach(({ from, until, level }) => {
    ctx.fillStyle = inkOf(STAND, pen.ink)
    ctx.fillText('stood in', x((from + until + 1) / 2), y(level) - 6)
  })

  // With Missing held, how far under it a moment must fall, over
  // everything else.
  if (pen.touched === 'missing') {
    const missing = ui.p.missing.plain
    ctx.strokeStyle = pen.accent
    ctx.setLineDash([3, 3])
    ctx.beginPath()
    let on = false
    cells.forEach(({ usual }, k) => {
      if (usual === null || usual - missing <= FOOT) {
        on = false
        return
      }
      const at = [x(k) + step / 2, y(usual - missing)]
      on ? ctx.lineTo(...at) : ctx.moveTo(...at)
      on = true
    })
    ctx.stroke()
    ctx.setLineDash([])
  }

  // Where the song stands.
  if (playing) {
    const at = left + place * (right - left)
    ctx.fillStyle = pen.ink
    ctx.fillRect(at - 0.75, top - 8, 1.5, bottom - top + 8)
  }
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'A hit left out',
    tags: ['Drums'],
    values: { missing: 10, stand_in: 0 }
  },
  {
    name: 'Ghost notes too',
    tags: ['Drums', 'Gentle'],
    values: { missing: 7, slack: 6 }
  },
  {
    name: 'Loose player',
    tags: ['Drums', 'Mix'],
    values: { missing: 16, slack: 12, memory: 6 }
  },
  {
    name: 'Take ran out',
    tags: ['Rhythm'],
    values: { learn: 'Held', memory: 8 }
  },
  {
    name: 'Two-bar part',
    tags: ['Rhythm', 'Slow'],
    values: { round: '2 bars', memory: 4 }
  }
]

// The note under the name says whose habit it is.
const whose = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.value > 0.5
      ? 'Stands in where the sidechain leaves a hit out'
      : 'Stands in where the part leaves a hit out'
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
          'as a ground, the part this time over it, and each place a ' +
          'hit was left out and stood in for, lit as loud as it ' +
          'played. Drag up for Missing, across for Stand-in',
        drag: { x: ui.p.stand_in, y: ui.p.missing }
      }))),
  sheet(
    groups(ui, [
      { name: 'Stand in', handles: [ui.p.missing, ui.p.stand_in] },
      {
        name: 'Habit',
        handles: [ui.p.round, ui.p.memory, ui.p.slack, ui.p.learn]
      },
      { name: 'Output', handles: [ui.p.mix, ui.p.output] }
    ], {
      render: (handle) => [ui.p.round, ui.p.learn].includes(handle)
        ? menu(handle, { ui })
        : value(handle, { ui, bipolar: handle === ui.p.output })
    }),
    foot(ui, follows(ui)))
], { presets: PRESETS })
