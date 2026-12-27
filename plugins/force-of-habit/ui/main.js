// Force of Habit's editor. The glass shows what only this plugin has:
// one time round the part, from left to right. A cap stands over each
// place at the level usually heard there, and under it a column as
// tall as that place came out this time. Where the two would not have
// met, what was taken off a column is drawn dashed above it and what
// was put on stands on its top, parted from it, so a stray hit is seen
// against the same hit every other time, and an accent as no stray at
// all. Under each hit is how early or late it came.

import {
  mount, h, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, menu, flag, follows, foot, tellSide, onSide
} from './kit/kit.js'
import {
  COLUMNS, SLIP, columnsOf, hitsOf, modelled, movedSaid, said, slipSaid
} from './round.js'

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const CAPS = ['memory', 'slack', 'keep_habit']
const TAKEN = ['tame', 'range', 'new_hits', 'ease']
const PUT = ['lift', 'range', 'ease']
const BEATS = ['round']

// The picture's top and bottom, in dB.
const [TOP, FOOT] = [0, -48]
// How often the page asks the plugin's side for the round, in ms.
const ASKS = 90

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const settingsOf = ({ tame, lift, range, new_hits: newHits }) => ({
  tame: tame.plain / 100,
  lift: lift.plain / 100,
  range: range.plain,
  newHits: newHits.plain / 100
})

const draw = (ui, latest) => (pen) => {
  const { ctx, width, height } = pen
  const told = latest()
  const place = ui.m.place.value
  const kept = ui.p.keep_habit.value > 0.5
  const columns = told
    ? columnsOf(told, place)
    : modelled(settingsOf(ui.p))
  const hits = hitsOf(told, place)
  const inkOf = (keys, rest) => keys.includes(pen.touched) ? pen.accent : rest
  const font = fontOf()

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
  ctx.fillStyle = inkOf(CAPS, pen.ink)
  ctx.fillText(said(told, kept), 0, 14)
  ctx.textAlign = 'right'
  ctx.fillStyle = pen.soft
  if (told && !told.stopped) {
    ctx.fillText(movedSaid((ui.m.moved.value - 0.5) * 48, slipSaid(hits)),
      right, 14)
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
  const beats = told?.beats || 4
  const each = Math.max(1, Math.ceil(beats / 16))
  Array.from({ length: beats }, (_, k) => k).forEach((k) => {
    const at = left + k / beats * (right - left)
    ctx.strokeStyle = inkOf(BEATS, pen.line)
    ctx.beginPath()
    ctx.moveTo(Math.round(at) - 0.5, top - 8)
    ctx.lineTo(Math.round(at) - 0.5, bottom)
    ctx.stroke()
    if (k % each) return
    ctx.fillStyle = inkOf(BEATS, pen.soft)
    ctx.fillText(`${k + 1}`, at + 2, height - 4)
  })

  columns.forEach(({ usual, now, moved, reached }, k) => {
    const ink = reached ? pen.ink : pen.soft
    const out = now + moved
    const own = Math.min(now, out)
    ctx.fillStyle = ink
    if (own > FOOT) ctx.fillRect(x(k), y(own), wide, bottom - y(own))
    if (moved > 0.4 && out > FOOT) {
      // Put on: its own piece on the column's top.
      ctx.fillStyle = inkOf(PUT, ink)
      const from = Math.max(now, FOOT)
      ctx.fillRect(x(k), y(out), wide, Math.max(1, y(from) - y(out) - 2))
    }
    if (moved < -0.4 && now > FOOT) {
      // Taken off: where it would have stood, in dashes.
      ctx.fillStyle = inkOf(TAKEN, ink)
      const rows = Math.max(1, Math.floor((y(out) - y(now) - 1) / 3.5))
      Array.from({ length: rows }, (_, row) => y(now) + row * 3.5)
        .forEach((at) => ctx.fillRect(x(k), at, wide, 1.25))
    }
  })

  // The caps last, over a sliver of the glass so each is seen on a
  // column that reaches past it.
  columns.forEach(({ usual }, k) => {
    if (usual === null || usual <= FOOT) return
    const at = y(usual)
    ctx.clearRect(x(k) - 0.5, at - 3.5, step + 0.5, 5)
    ctx.fillStyle = inkOf(CAPS, pen.soft)
    ctx.fillRect(x(k), at - 2, step, 2)
  })

  // Under each hit, how early or late it came: a line from where it
  // usually lands, to the left or the right, two pixels a millisecond.
  hits.forEach(({ at, late, reached }) => {
    const from = left + at * (right - left)
    ctx.fillStyle = reached ? pen.ink : pen.soft
    ctx.fillRect(from - 0.75, bottom + 3, 1.5, 6)
    if (Math.abs(late) < SLIP) return
    const long = Math.min(30, Math.max(-30, late * 2))
    ctx.fillRect(Math.min(from, from + long), bottom + 5, Math.abs(long), 2)
  })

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
    name: 'Even drummer',
    tags: ['Drums'],
    values: { tame: 100, lift: 70, memory: 4 }
  },
  {
    name: 'Peaks only',
    tags: ['Drums', 'Gentle'],
    values: { tame: 100, lift: 0, range: 8 }
  },
  {
    name: 'Steady bass',
    tags: ['Bass'],
    values: { tame: 80, lift: 80, memory: 8, ease: 12, slack: 12 }
  },
  {
    name: 'Ride the part',
    tags: ['Mix'],
    values: { tame: 70, lift: 70, ease: 120, memory: 8, round: '2 bars' }
  },
  {
    name: 'Fills forward',
    tags: ['Drums'],
    values: { tame: -60, lift: 60, new_hits: 40, range: 5 }
  },
  {
    name: 'Restless',
    tags: ['Slow'],
    values: { tame: -100, lift: -100, range: 9 }
  }
]

// The note under the name says whose habit it is.
const whose = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.value > 0.5
      ? 'Held to the sidechain\'s habit'
      : 'Held to its own habit'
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
        label: 'One time round the part: a cap at the level usual at ' +
          'each place, a column as tall as it came out this time, ' +
          'what was taken off or put on, and how early or late each hit ' +
          'came. Drag up for Tame, across for ' +
          'Lift',
        drag: { x: ui.p.lift, y: ui.p.tame }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Level',
        handles: [ui.p.tame, ui.p.lift, ui.p.range, ui.p.new_hits]
      },
      {
        name: 'Habit',
        handles: [ui.p.round, ui.p.memory, ui.p.slack, ui.p.ease]
      },
      { name: 'Output', handles: [ui.p.mix, ui.p.output] }
    ], {
      render: (handle) => handle === ui.p.round
        ? menu(handle, { ui })
        : value(handle, {
          ui,
          bipolar: [ui.p.tame, ui.p.lift, ui.p.output].includes(handle)
        })
    }),
    foot(ui, flag(ui.p.keep_habit, { ui }), follows(ui)))
], { presets: PRESETS })
