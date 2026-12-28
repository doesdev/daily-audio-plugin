// Sore Spot's editor. The glass shows what only this plugin hears: the
// three bands laid along a line of pitch, the partials sounding now
// standing in them as soft ticks, and a bow in ink over every pair that
// rubs, as tall as it makes its own band rough. Behind each band its
// push rises as a block, so a band whose notes rub stands tall and one
// whose notes agree lies low, and over each band, in words, how rough
// it reads and how hard its valve is pushed. With no sound yet, a bass
// a whole tone off its root under a clean fifth is drawn, softly.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values,
  value, foot, follows, h, tellSide, onSide
} from './kit/kit.js'
import {
  PUSH_CEILING, PUSH_FLOOR, RESTING, RUB_TOP, amplitudes, pairs, pushOf
} from './spot.js'

// What each held setting turns purple.
const PUSHES = ['smooth', 'rough', 'from', 'to', 'rise', 'fall', 'gain_in',
  'tube_stage', 'tube_bias', 'tube_grid']
const HEARS = ['key_from', 'key_to']
const SPLITS = ['low_split', 'high_split']
const BANDS = ['Low', 'Middle', 'Top']
const KEYS = ['low', 'mid', 'high']

// The line of pitch, in Hz, and how far under the loudest a partial
// is still drawn, in dB. The top band runs to the top of hearing, but
// nothing over 6 kHz is read: past it is the hiss of cymbals and
// breath.
const [LOW_HZ, HIGH_HZ] = [30, 16000]
const READ_HZ = 6000
const FLOOR_DB = -40
// A pair making this much of its band's reading, in percent, reaches
// the top of the room for bows; one under one percent is not drawn.
const [TALLEST, LEAST] = [40, 1]
// The narrowest a bow bulges, in pixels: a semitone is a hair wide on
// a line of seven octaves, so its bow swells out past its feet.
const NARROWEST = 18
// How often the page asks the plugin's side for the partials, in ms.
const ASKS = 90

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const signed = (db) => {
  const tenths = Math.round(db * 10) / 10
  return `${tenths > 0 ? '+' : ''}${(tenths || 0).toFixed(1)} dB`
}

// Each line of words is the first of `choices` that fits `room`.
const fit = (ctx, room, choices) =>
  choices.find((said) => ctx.measureText(said).width <= room) ?? ''

const draw = (ui, latest) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const touched = pen.touched
  const told = latest()
  const resting = !told
  const partials = told ? told.partials : RESTING
  const borders = [ui.p.low_split.plain, ui.p.high_split.plain]
  const rubbing = pairs(amplitudes(partials), borders)
    .filter(({ rough }) => rough >= LEAST)

  // In a short glass the words take one line and not two.
  const short = height < 220
  const [left, right] = [8, width - 8]
  const [top, base] = [short ? 30 : 58, height - 34]
  const ticks = Math.max(16, (base - top) * 0.26)
  const x = (hz) => left + (right - left) *
    Math.log(Math.max(LOW_HZ, hz) / LOW_HZ) / Math.log(HIGH_HZ / LOW_HZ)
  const edges = [left, x(borders[0]), x(borders[1]), right]

  // Each band's push, as a block behind it: from the floor of the
  // scale at the line to the ceiling at the top.
  const pushing = PUSHES.includes(touched)
  KEYS.forEach((key, b) => {
    const push = resting
      ? (b === 0 ? ui.p.rough.plain : ui.p.smooth.plain)
      : pushOf(ui.m[`push_${key}`].value)
    const share = (push - PUSH_FLOOR) / (PUSH_CEILING - PUSH_FLOOR)
    const tall = (base - top) * Math.max(0, Math.min(1, share))
    const [from, to] = [edges[b] + 3, edges[b + 1] - 3]
    if (to - from < 2) return
    ctx.fillStyle = pen.line
    ctx.fillRect(Math.round(from), Math.round(base - tall),
      Math.round(to - from), Math.round(tall))
    if (pushing) {
      ctx.strokeStyle = pen.accent
      ctx.lineWidth = 1.5
      ctx.beginPath()
      ctx.moveTo(from, base - tall)
      ctx.lineTo(to, base - tall)
      ctx.stroke()
    }
  })

  // The line of pitch, and some of its pitches.
  ctx.lineWidth = 1
  ctx.strokeStyle = pen.soft
  ctx.beginPath()
  ctx.moveTo(left, Math.round(base) + 0.5)
  ctx.lineTo(right, Math.round(base) + 0.5)
  ctx.stroke()
  ctx.font = `12px ${font}`
  ctx.fillStyle = pen.soft
  ;[[50, '50'], [100, '100'], [200, '200'], [500, '500'], [1000, '1k'],
    [2000, '2k'], [5000, '5k'], [10000, '10k Hz']].forEach(([hz, said]) => {
    const at = Math.round(x(hz)) + 0.5
    ctx.strokeStyle = pen.soft
    ctx.beginPath()
    ctx.moveTo(at, base)
    ctx.lineTo(at, base + 5)
    ctx.stroke()
    const wide = ctx.measureText(said).width
    ctx.fillText(said, Math.min(right - wide, at - wide / 2), base + 19)
  })

  // The borders, dashed from the line to the top.
  SPLITS.forEach((key, k) => {
    const on = touched === key
    const at = Math.round(edges[k + 1]) + 0.5
    ctx.strokeStyle = on ? pen.accent : pen.soft
    ctx.lineWidth = on ? 2 : 1
    ctx.setLineDash([4, 4])
    ctx.beginPath()
    ctx.moveTo(at, top - 20)
    ctx.lineTo(at, base)
    ctx.stroke()
    ctx.setLineDash([])
  })

  // The partials: a soft tick each, up from the line, as tall as it is
  // loud against the loudest.
  const loudest = partials.reduce((m, [, db]) => Math.max(m, db), -200)
  ctx.fillStyle = pen.soft
  partials.forEach(([hz, db]) => {
    if (hz < LOW_HZ || hz > READ_HZ) return
    const share = Math.max(0, 1 + (db - loudest) / -FLOOR_DB)
    const tall = Math.max(2, ticks * share)
    ctx.fillRect(Math.round(x(hz)) - 1, base - tall, 2, tall)
  })

  // The bows: one over each pair that rubs, as tall as its share of
  // its band's reading, the lightest first so the roughest lie on top.
  const room = base - ticks - top - 6
  const hearing = HEARS.includes(touched)
  rubbing
    .slice()
    .sort((a, b) => a.rough - b.rough)
    .forEach(({ low, high, rough }) => {
      if (high > READ_HZ) return
      const [from, to] = [x(low), x(high)]
      const lift = room * Math.min(1, rough / TALLEST)
      const feet = base - ticks * 0.5
      ctx.strokeStyle = resting ? pen.soft : (hearing ? pen.accent : pen.ink)
      ctx.lineWidth = rough >= TALLEST / 4 ? 2 : 1.25
      const swell = Math.max(0, (NARROWEST - (to - from)) / 2)
      ctx.beginPath()
      ctx.moveTo(from, feet)
      ctx.bezierCurveTo(from - swell, feet - lift * 1.33, to + swell,
        feet - lift * 1.33, to, feet)
      ctx.stroke()
    })

  // Over each band, how rough it reads and how hard it is pushed.
  KEYS.forEach((key, b) => {
    const room = edges[b + 1] - edges[b] - 10
    if (room < 24) return
    const rub = Math.round(ui.m[`rub_${key}`].value * RUB_TOP)
    const push = pushOf(ui.m[`push_${key}`].value)
    ctx.font = `500 13px ${font}`
    ctx.fillStyle = pushing ? pen.accent : pen.ink
    const name = fit(ctx, room, [BANDS[b], BANDS[b][0]])
    ctx.fillText(name, edges[b] + 5, 18)
    const named = short ? ctx.measureText(name).width + 8 : 0
    ctx.font = `12px ${font}`
    ctx.fillStyle = pen.soft
    const said = resting
      ? fit(ctx, room - named, ['No sound yet', ''])
      : fit(ctx, room - named, [`Rough ${rub}%, ${signed(push)}`,
        `${rub}%, ${signed(push)}`, signed(push), ''])
    ctx.fillText(said, edges[b] + 5 + named, short ? 18 : 36)
  })
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'Only where it rubs',
    tags: ['Mix', 'Strong'],
    values: { smooth: 0, rough: 15, from: 25, to: 125 }
  },
  {
    name: 'A bass that bites on a clash',
    tags: ['Bass', 'Strong'],
    values: { smooth: 0, rough: 18, from: 20, to: 100, low_split: 300 }
  },
  {
    name: 'Sweet bands bloom',
    tags: ['Keys', 'Gentle'],
    values: { smooth: 12, rough: -6, from: 25, to: 125, tube_stage: 'Triode' }
  },
  {
    name: 'A gentle edge where voices rub',
    tags: ['Voice', 'Gentle'],
    values: { smooth: 0, rough: 6, from: 40, to: 160, rise: 120, fall: 600 }
  },
  {
    name: 'The pad says where the guitar bites',
    tags: ['Guitar', 'Pads'],
    values: { key: 1, smooth: 3, rough: 20, from: 30, to: 150 }
  }
]

// The note under the name says whose harmony is read.
const reading = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'Each band grits where the sidechain\'s notes rub there'
      : 'A valve a band, pushed where its own notes rub'
  }
  ui.p.key.on(show)
  show()
  return note
}

// The partials as the plugin's side last told them. The page asks, so
// nothing piles up for an editor that is shut.
const listening = () => {
  let told = null
  onSide((said) => { if (said?.partials) told = said })
  window.setInterval(() => tellSide({ partials: true }), ASKS)
  return () => told
}

mount((ui) => [
  glass(
    header(ui, { note: reading(ui) }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui, listening()), {
        label: 'The three bands along a line of pitch, the partials ' +
          'sounding now in them, and a bow over each pair that rubs, as ' +
          'tall as it makes its band rough. Behind each band its push ' +
          'rises. Drag up for Rough, across for To',
        drag: { x: ui.p.to, y: ui.p.rough }
      }))),
  sheet(
    values(
      value(ui.p.smooth, { ui }),
      value(ui.p.rough, { ui }),
      value(ui.p.from, { ui }),
      value(ui.p.to, { ui }),
      value(ui.p.low_split, { ui }),
      value(ui.p.high_split, { ui }),
      value(ui.p.rise, { ui }),
      value(ui.p.fall, { ui }),
      value(ui.p.mix, { ui })),
    foot(ui, follows(ui)))
], { presets: PRESETS, density: 'regular' })
