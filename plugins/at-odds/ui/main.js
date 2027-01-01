// At Odds' editor. The glass shows what only this plugin has: the
// field from left to right with pitch up the side, each partial the
// plugin hears standing where it has been put, and each pair that
// rubs tied by a cord that shakes as fast as the two beat, pulled
// across the middle as far as they have been put apart. What rubs
// with nothing stands on the middle, which is what mono hears. With
// no sound playing, a cluster at A4 is drawn parted as the settings
// ask.

import {
  mount, h, glass, header, stage, column, listen, readouts, meter, picture,
  sheet, groups, value, control, menu, foot
} from './kit/kit.js'
import {
  MOST_SHOWN, examplePartials, heardPartials, pitchFraction, spacedRub
} from './odds.js'

// What each held setting turns purple: the partials that are out and
// their cords.
const PARTING = ['apart', 'pair_from', 'pair_to', 'part_rise', 'part_fall',
  'mix']
// What may be marked up the side, in Hz.
const MARKS = [[50, '50'], [100, '100'], [200, '200'], [300, '300'],
  [500, '500'], [1000, '1k'], [2000, '2k'], [3000, '3k'], [5000, '5k']]
// The least span of pitch drawn, in octaves, and how far past the
// lowest and highest partials it reaches.
const LEAST_OCTAVES = 2.5
const MARGIN_OCTAVES = 0.35

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const settingsOf = (ui) => ({
  apart: ui.p.apart.plain / 100,
  from: ui.p.pair_from.plain / 100,
  to: ui.p.pair_to.plain / 100
})

// The partials to draw: what the plugin says while there is sound, or
// the made-up cluster's.
const partialsOf = (ui) => {
  const meters = Array.from({ length: MOST_SHOWN }, (_, i) => ({
    place: ui.m[`place_${i + 1}`].value,
    pitch: ui.m[`pitch_${i + 1}`].value,
    size: ui.m[`size_${i + 1}`].value,
    with: ui.m[`with_${i + 1}`].value
  }))
  const heard = heardPartials(meters)
  const live = heard.length > 0
  return { live, partials: live ? heard : examplePartials(settingsOf(ui)) }
}

// Each pair once, whichever of the two names the other.
const pairsOf = (partials) => {
  const seen = new Set()
  return partials.flatMap((p, i) => {
    if (p.partner === null) return []
    const [a, b] = [Math.min(i, p.partner), Math.max(i, p.partner)]
    if (seen.has(`${a} ${b}`)) return []
    seen.add(`${a} ${b}`)
    return [[partials[a], partials[b]]]
  })
}

const said = (live, pairs, moved) => {
  if (!live) return 'With no sound: a cluster at A4, parted as set'
  if (pairs === 0) return 'Nothing rubs: every partial in the middle'
  const share = Math.round(moved * 100)
  const many = pairs === 1 ? 'One pair at odds' : `${pairs} pairs at odds`
  return `${many}, ${share}% of the middle on the sides`
}

// A cord from one partial to another that shakes `cycles` times along
// its length, `shake` pixels either way, still at its two ends.
const cord = (ctx, [x1, y1], [x2, y2], cycles, shake) => {
  const long = Math.hypot(x2 - x1, y2 - y1)
  if (long < 1) return
  const [nx, ny] = [-(y2 - y1) / long, (x2 - x1) / long]
  const steps = Math.max(12, Math.round(long / 2))
  ctx.beginPath()
  for (let s = 0; s <= steps; s++) {
    const t = s / steps
    const off = shake * Math.sin(Math.PI * t) *
      Math.sin(2 * Math.PI * cycles * t)
    const x = x1 + (x2 - x1) * t + nx * off
    const y = y1 + (y2 - y1) * t + ny * off
    if (s === 0) ctx.moveTo(x, y)
    else ctx.lineTo(x, y)
  }
  ctx.stroke()
}

const draw = (ui) => (pen) => {
  const { ctx, width, height, touched } = pen
  const font = fontOf()
  const { live, partials } = partialsOf(ui)
  const [left, right, top, floor] = [34, width - 10, 30, height - 28]
  const middle = (left + right) / 2
  const far = (right - left) / 2 - 24
  const ink = PARTING.includes(touched) ? pen.accent : pen.ink
  // Pitch up the side over as much as the partials take, so those
  // that lie close, which are the ones that rub, stand apart.
  const fractions = partials.map((p) => pitchFraction(p.hz))
  const span = Math.max(LEAST_OCTAVES, (Math.max(...fractions) -
    Math.min(...fractions)) * 7 + 2 * MARGIN_OCTAVES) / 7
  const centre = (Math.max(...fractions) + Math.min(...fractions)) / 2
  const low = centre - span / 2
  const y = (hz) => floor - ((pitchFraction(hz) - low) / span) * (floor - top)
  const at = (p) => [middle + p.across * far, y(p.hz)]
  ctx.textBaseline = 'middle'

  // The middle, which is what mono hears and nothing here touches.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1
  ctx.setLineDash([2, 5])
  ctx.beginPath()
  ctx.moveTo(Math.round(middle) + 0.5, top - 8)
  ctx.lineTo(Math.round(middle) + 0.5, floor + 6)
  ctx.stroke()
  ctx.setLineDash([])

  // Pitch, up the side.
  ctx.font = `11px ${font}`
  ctx.textAlign = 'left'
  ctx.fillStyle = pen.soft
  MARKS.filter(([hz]) => y(hz) > top - 4 && y(hz) < floor + 4)
    .forEach(([hz, mark]) => ctx.fillText(mark, 0, y(hz)))

  // Each pair's cord first, under the partials: it shakes once for
  // every five beats a second the two make, and the harder they rub
  // the wider.
  const pairs = pairsOf(partials)
  ctx.strokeStyle = ink
  ctx.lineWidth = 1
  pairs.forEach(([a, b]) => {
    const beats = Math.abs(a.hz - b.hz)
    const cycles = Math.max(1, Math.min(8, Math.round(beats / 5)))
    cord(ctx, at(a), at(b), cycles, 1 + 3 * spacedRub(a.hz, b.hz))
  })

  // Each partial, as long as it is loud: in the softer tone where it
  // stands on the middle and rubs with nothing.
  const loudest = Math.max(...partials.map((p) => p.size), 0.01)
  partials.forEach((p) => {
    const [x, py] = at(p)
    const calm = p.partner === null && Math.abs(p.across) < 0.03
    const half = 4 + 10 * (p.size / loudest)
    ctx.strokeStyle = calm ? pen.soft : ink
    ctx.lineWidth = 3
    ctx.beginPath()
    ctx.moveTo(x - half, py)
    ctx.lineTo(x + half, py)
    ctx.stroke()
  })

  // Which side is which, and what is drawn.
  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'left'
  ctx.fillText('Left', left, height - 4)
  ctx.textAlign = 'right'
  ctx.fillText('Right', right, height - 4)
  ctx.textAlign = 'left'
  ctx.fillText(said(live, pairs.length, ui.m.moved.value), 0, 12)
}

const PRESETS = [
  {
    name: 'A cluster pulled apart',
    tags: ['Keys', 'Wide'],
    values: { apart: 100, pair_from: 10, pair_to: 45 }
  },
  {
    name: 'Only what is sour',
    tags: ['Mix', 'Gentle'],
    values: { apart: 70, pair_from: 35, pair_to: 80 }
  },
  {
    name: 'Voices out of tune, either side',
    tags: ['Voice', 'Wide'],
    values: { apart: 90, pair_from: 5, pair_to: 40, part_fall: 800 }
  },
  {
    name: 'Guitar chords, quick to part',
    tags: ['Guitar', 'Quick'],
    values: { apart: 80, part_rise: 10, part_fall: 150, frame: '85 ms' }
  },
  {
    name: 'Pads that open slowly',
    tags: ['Pads', 'Slow'],
    values: { apart: 100, part_rise: 600, part_fall: 2500 }
  }
]

const FROM_REST = (ui) => [ui.p.output, ui.p.balance]

// The note under the name says what it does at these settings.
const partsNote = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = `Pairs that rub past ${ui.p.pair_from.plain}% ` +
      `put up to ${ui.p.apart.plain}% apart`
  }
  ui.p.pair_from.on(show)
  ui.p.apart.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: partsNote(ui) }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        readouts(
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' }))),
      picture(ui, draw(ui), {
        label: 'The field from left to right with pitch up the side, ' +
          'each partial where it has been put, and each pair that rubs ' +
          'tied by a cord that shakes as the two beat. Drag across for ' +
          'Apart',
        drag: { x: ui.p.apart }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Partials',
        handles: [ui.p.apart, ui.p.mix]
      },
      {
        name: 'Rub',
        handles: [ui.p.pair_from, ui.p.pair_to, ui.p.part_rise,
          ui.p.part_fall]
      },
      {
        name: 'Output',
        handles: [ui.p.balance, ui.p.sides_from, ui.p.output]
      }
    ], {
      render: (handle) => FROM_REST(ui).includes(handle)
        ? value(handle, { ui, bipolar: true })
        : control(handle, { ui })
    }),
    foot(ui, menu(ui.p.frame, { ui })))
], { presets: PRESETS })
