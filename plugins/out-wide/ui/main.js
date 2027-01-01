// Out Wide's editor. The glass shows what only this plugin has: one
// time round the part, from left to right, seen from above. Each
// moment of the round stands on the centre line, the middle, as far
// out towards the left and the right as it was put: the groove as it
// always goes is a thin line down the middle, and what strayed opens
// out across, then closes back. Under it, how loud each place usually
// is, dashed, and how loud it was this time, so it is seen why a
// moment opened.

import {
  mount, h, glass, header, stage, column, listen, readouts, meter,
  picture, sheet, groups, value, menu, follows, foot, tellSide, onSide,
  sidesBy, sidesSpread
} from './kit/kit.js'
import { COLUMNS, columnsOf, modelled, said, wideSaid } from './wide.js'

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const HABIT = ['memory', 'slack', 'round']
const OPENED = ['margin', 'fills', 'strays', 'close', 'spread', 'sides_by',
  'sides_further']

// The level lane's top and bottom, in dB.
const [TOP, FOOT] = [0, -48]
// How often the page asks the plugin's side for the round, in ms.
const ASKS = 90

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// The settings the page's own bar is worked out with.
const settingsOf = (ui) => ({
  usual: ui.p.usual.plain,
  strays: ui.p.strays.plain,
  margin: ui.p.margin.plain,
  close: ui.p.close.plain
})

const draw = (ui, latest) => (pen) => {
  const { ctx, width, height } = pen
  const told = latest()
  const place = ui.m.place.value
  const cells = told ? columnsOf(told, place) : modelled(settingsOf(ui))
  const touched = pen.touched
  const inkOf = (keys, rest) => keys.includes(touched) ? pen.accent : rest
  const font = fontOf()
  const usual = ui.p.usual.plain / 100
  const beats = told?.beats || 4

  const [left, right] = [44, width - 4]
  const step = (right - left) / COLUMNS
  const wide = Math.max(1, step * 0.62)
  const x = (k) => left + k * step
  // The field: the upper part of the glass, the middle across it.
  const [fieldTop, fieldFoot] = [30, Math.round(height * 0.66)]
  const middle = Math.round((fieldTop + fieldFoot) / 2) + 0.5
  const half = (fieldFoot - fieldTop) / 2
  // The level lane under it.
  const [laneTop, laneFoot] = [fieldFoot + 14, height - 22]
  const y = (db) => laneTop + (TOP - Math.min(TOP, Math.max(FOOT, db))) /
    (TOP - FOOT) * (laneFoot - laneTop)

  // In words: what it knows, and how wide it is now.
  ctx.font = `13px ${font}`
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'left'
  ctx.fillStyle = inkOf(HABIT, pen.ink)
  ctx.fillText(said(told), 0, 14)
  ctx.textAlign = 'right'
  ctx.fillStyle = pen.soft
  if (told && !told.stopped) {
    ctx.fillText(wideSaid(ui.m.width.value, ui.p.usual.plain), right, 14)
  }

  // The field's edges, named, and the middle.
  ctx.font = `11px ${font}`
  ctx.textAlign = 'left'
  ctx.fillStyle = pen.soft
  ctx.fillText('Left', 0, fieldTop + 8)
  ctx.fillText('Middle', 0, middle + 4)
  ctx.fillText('Right', 0, fieldFoot)
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, middle)
  ctx.lineTo(right, middle)
  ctx.stroke()

  // How wide Usual and Strays are, dashed either side of the middle.
  const guide = (amount, ink) => {
    if (amount <= 0) return
    ctx.strokeStyle = ink
    ctx.setLineDash([3, 4])
    ;[-1, 1].forEach((side) => {
      const at = Math.round(middle + side * amount * half) + 0.5
      ctx.beginPath()
      ctx.moveTo(left, at)
      ctx.lineTo(right, at)
      ctx.stroke()
    })
    ctx.setLineDash([])
  }
  guide(usual, inkOf(['usual'], pen.line))
  guide(ui.p.strays.plain / 100, inkOf(['strays'], pen.line))

  // A line a beat, through both, with its number at the foot.
  const each = Math.max(1, Math.ceil(beats / 16))
  Array.from({ length: beats }, (_, k) => k).forEach((k) => {
    const at = Math.round(left + k / beats * (right - left)) - 0.5
    ctx.strokeStyle = inkOf(['round'], pen.line)
    ctx.beginPath()
    ctx.moveTo(at, fieldTop)
    ctx.lineTo(at, laneFoot)
    ctx.stroke()
    if (k % each) return
    ctx.fillStyle = inkOf(['round'], pen.soft)
    ctx.fillText(`${k + 1}`, at + 3, height - 4)
  })

  // Each moment as wide as it was put: soft where it went as usual,
  // solid where it strayed and opened.
  cells.forEach(({ now, wide: put }, k) => {
    if (now <= FOOT + 1) return
    const opened = put > usual + 0.02
    const reach = Math.max(1.5, put * half)
    ctx.fillStyle = opened ? inkOf(OPENED, pen.ink) : pen.soft
    ctx.fillRect(x(k), middle - reach, wide, reach * 2)
  })

  // How loud: this time as dim columns, what is usual dashed over
  // them; with Margin held, how far past it a moment must go.
  cells.forEach(({ now, wide: put }, k) => {
    if (now <= FOOT + 1) return
    ctx.fillStyle = put > usual + 0.02 ? pen.soft : pen.line
    ctx.fillRect(x(k), y(now), wide, laneFoot - y(now))
  })
  const habit = (lift, ink) => {
    ctx.strokeStyle = ink
    ctx.lineWidth = 1.5
    ctx.setLineDash([3, 3])
    ctx.beginPath()
    let drawing = false
    cells.forEach(({ usual: was }, k) => {
      if (was === null || was <= FOOT) {
        drawing = false
        return
      }
      const at = [x(k) + step / 2, y(was + lift)]
      drawing ? ctx.lineTo(...at) : ctx.moveTo(...at)
      drawing = true
    })
    ctx.stroke()
    ctx.setLineDash([])
    ctx.lineWidth = 1
  }
  habit(0, inkOf(HABIT, pen.soft))
  if (touched === 'margin') habit(ui.p.margin.plain, pen.accent)

  // Where the song stands.
  if (told && !told.stopped) {
    const at = left + place * (right - left)
    ctx.fillStyle = pen.ink
    ctx.fillRect(at - 0.75, fieldTop, 1.5, laneFoot - fieldTop)
  }
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'Fills out wide',
    tags: ['Drums'],
    values: { margin: 6, fills: 100, usual: 0, strays: 80 }
  },
  {
    name: 'Fills wide, hits tight',
    tags: ['Drums', 'Wide'],
    values: { strays: 100, close: 400, spread: 12, sides_by: 'Pitch' }
  },
  {
    name: 'Accents only',
    tags: ['Drums', 'Gentle'],
    values: { margin: 3, fills: 0, strays: 60, close: 200 }
  },
  {
    name: 'Wide groove, wider fills',
    tags: ['Drums', 'Wide'],
    values: { usual: 30, strays: 100, close: 600 }
  },
  {
    name: 'Bloom and hang',
    tags: ['Slow', 'Wide'],
    values: { strays: 100, close: 1800, spread: 24 }
  },
  {
    name: 'Bass push',
    tags: ['Bass'],
    values: { margin: 3, strays: 60, memory: 6, sides_from: 150 }
  },
  {
    name: 'Two-bar phrase',
    tags: ['Rhythm'],
    values: { round: '2 bars', margin: 6, strays: 90, close: 400 }
  },
  {
    name: 'Fills in a small room',
    tags: ['Drums', 'Wide'],
    values: { strays: 100, close: 400, spread: 7, sides_further: 'Room' }
  }
]

// The note under the name says whose habit it is.
const whose = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.value > 0.5
      ? 'Opens for what strays from the sidechain\'s habit'
      : 'Opens for what strays from its own habit'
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

const settings = (ui) => {
  const made = sidesBy(ui)
  return sheet(
    groups(ui, [
      {
        name: 'Width',
        handles: [ui.p.usual, ui.p.strays, ui.p.margin, ui.p.fills,
          ui.p.close, ui.p.spread, made]
      },
      { name: 'Habit', handles: [ui.p.round, ui.p.memory, ui.p.slack] },
      {
        name: 'Output',
        handles: [ui.p.mix, ui.p.balance, ui.p.sides_from, ui.p.output]
      }
    ], {
      render: (handle) => {
        if ([ui.p.round, made].includes(handle)) {
          return menu(handle, { ui })
        }
        if (handle === ui.p.spread) {
          return sidesSpread(ui, value(handle, { ui }))
        }
        const bipolar = [ui.p.output, ui.p.balance].includes(handle)
        return value(handle, { ui, bipolar })
      }
    }),
    foot(ui, follows(ui)))
}

mount((ui) => [
  glass(
    header(ui, { note: whose(ui) }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        readouts(
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' }))),
      picture(ui, draw(ui, listening()), {
        label: 'One time round the part seen from above: each moment ' +
          'as far out from the middle as it was put, soft where it ' +
          'went as usual and solid where it strayed and opened, over ' +
          'how loud each place usually is, dashed, and was this time. ' +
          'Drag up for Strays, across for Close',
        drag: { x: ui.p.close, y: ui.p.strays }
      }))),
  settings(ui)
], { presets: PRESETS })
