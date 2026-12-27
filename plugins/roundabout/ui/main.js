// Roundabout's editor. The glass shows what only this plugin has: the
// sound cut into its parts, low at the foot and high at the top, each
// a dot going round a ring of its own. Left and right are where it is
// heard; in front (lower, larger) is loud and behind is quiet; and the
// line it trails is where it has just been. A fast beat spins, a slow
// one drifts, and a part with no beat stands on the middle line. With
// no sound playing, the same is drawn for a chord made up to show
// these settings, a little out of tune all the way up.

import {
  mount, h, glass, header, stage, column, listen, readouts, meter, picture,
  sheet, groups, value, control, choice, foot, follows
} from './kit/kit.js'
import { PARTS, centreOf, heardRing, heightOf, rings } from './ring.js'

// What each held setting turns purple: the rings, how they are cut,
// or the edges of what moves.
const ROUND = ['swing', 'swell', 'loudest', 'way', 'reach', 'slowest',
  'fastest', 'hold', 'mix', 'parts']

// How many readings of the meters a path is: a second.
const PATH = 30
// What is marked up the side, in Hz.
const MARKS = [[100, '100'], [300, '300'], [1000, '1k'], [3000, '3k'],
  [10000, '10k']]

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const settingsOf = (ui) => ({
  parts: ui.p.parts.plain,
  swing: ui.p.swing.plain / 100,
  loudest: ui.p.loudest.plain / 100,
  other: ui.p.way.plain === 0,
  slowest: ui.p.slowest.plain,
  fastest: ui.p.fastest.plain,
  reach: ui.p.reach.plain,
  from: ui.p.move_from.plain,
  to: ui.p.move_to.plain
})

// The paths to draw: what the plugin says of each part while there is
// sound, or the made-up chord's.
const pathsOf = (ui, pen) => {
  const heard = pen.signal && Array.from(
    { length: PARTS[ui.p.parts.plain] }, (_, i) => heardRing(
      pen.trail(ui.m[`place_${i + 1}`]).slice(-PATH),
      pen.trail(ui.m[`stand_${i + 1}`]).slice(-PATH)))
  const live = Boolean(heard?.some((path) => path.length > 1))
  return { live, paths: live ? heard : rings(settingsOf(ui)) }
}

const draw = (ui) => (pen) => {
  const { ctx, width, height, touched } = pen
  const font = fontOf()
  const { live, paths } = pathsOf(ui, pen)
  const [left, right, top, floor] = [34, width - 8, 26, height - 24]
  const middle = (left + right) / 2
  const far = (right - left) / 2 - 8
  const inkOf = (keys, rest) => (keys.includes(touched) ? pen.accent : rest)
  ctx.textBaseline = 'middle'

  // The middle, which is what mono hears and nothing here touches.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1
  ctx.setLineDash([2, 5])
  ctx.beginPath()
  ctx.moveTo(middle, top - 6)
  ctx.lineTo(middle, floor + 4)
  ctx.stroke()
  ctx.setLineDash([])

  // Pitch, up the side.
  const y = (share) => floor - share * (floor - top)
  ctx.font = `11px ${font}`
  ctx.textAlign = 'left'
  MARKS.forEach(([hz, said]) => {
    ctx.fillStyle = pen.soft
    ctx.fillText(said, 0, y(heightOf(hz)))
  })
  // Moves from and Moves to, where either is in the way.
  const edges = [['move_from', heightOf(ui.p.move_from.plain)],
    ['move_to', heightOf(ui.p.move_to.plain)]]
  edges.filter(([key, at]) => touched === key || (at > 0.04 && at < 1))
    .forEach(([key, at]) => {
      const line = Math.round(y(at)) + 0.5
      ctx.strokeStyle = inkOf([key], pen.line)
      ctx.beginPath()
      ctx.moveTo(left, line)
      ctx.lineTo(right, line)
      ctx.stroke()
    })

  // A ring a part, from the top down, so that what is in front is
  // drawn over what is behind.
  const count = paths.length
  const room = (floor - top) / count
  const deep = Math.min(26, Math.max(11, room * 0.62))
  const ink = inkOf(ROUND, pen.ink)
  const at = (i) => ([across, front]) => [
    middle + across * far,
    y(heightOf(centreOf(i, count))) + front * deep / 2
  ]
  paths.map((path, i) => [path, i]).reverse().forEach(([path, i]) => {
    if (!path.length) return
    const points = path.map(at(i))
    ctx.strokeStyle = ink
    points.slice(1).forEach((to, k) => {
      const from = points[k]
      const front = (path[k][1] + 1) / 2
      ctx.globalAlpha = ((k + 1) / points.length) ** 1.5 * 0.75
      ctx.lineWidth = 0.75 + 1.5 * front
      ctx.beginPath()
      ctx.moveTo(...from)
      ctx.lineTo(...to)
      ctx.stroke()
    })
    ctx.globalAlpha = 1
    const [px, py] = points[points.length - 1]
    const front = (path[path.length - 1][1] + 1) / 2
    ctx.fillStyle = ink
    ctx.beginPath()
    ctx.arc(px, py, 2 + 3 * front, 0, Math.PI * 2)
    ctx.fill()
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
  ctx.fillText(live
    ? 'Each part of the sound, the last second'
    : 'With no sound: a chord a little out of tune', 0, 12)
}

const PRESETS = [
  {
    name: 'A detuned pad goes round',
    tags: ['Pads'],
    values: { swing: 80, swell: 0, slowest: 0.25, fastest: 8, reach: 5 }
  },
  {
    name: 'The throb becomes movement',
    tags: ['Slow'],
    values: { swing: 100, swell: -100, reach: 3 }
  },
  {
    name: 'Twelve strings, top only',
    tags: ['Guitar', 'Bright'],
    values: { swing: 100, move_from: 500, hold: 120, reach: 4 }
  },
  {
    name: 'Six slow parts, one way',
    tags: ['Slow'],
    values: {
      swing: 100, parts: '6', way: 'All one way', slowest: 0.1, fastest: 4
    }
  },
  {
    name: 'Hits thrown left and right',
    tags: ['Drums'],
    values: { swing: 100, hold: 0, reach: 8, fastest: 15 }
  },
  {
    name: 'Another track turns it',
    tags: ['Follows'],
    values: { key: 1, swing: 100, parts: '12' }
  }
]

// The note under the name says whose beats it goes round by.
const turnedBy = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'It goes round by the sidechain\'s beats'
      : 'It goes round by its own beats'
  }
  ui.p.key.on(show)
  show()
  return note
}

const FROM_REST = (ui) => [ui.p.swell, ui.p.loudest, ui.p.output,
  ui.p.balance]

mount((ui) => [
  glass(
    header(ui, { note: turnedBy(ui) }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        readouts(
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' }))),
      picture(ui, draw(ui), {
        label: 'Each part of the sound, low at the foot and high at the ' +
          'top, as a dot going round its own ring: left and right where ' +
          'it is heard, in front when it is loud and behind when it is ' +
          'quiet. Drag across for Loudest at, up for Swing',
        drag: { x: ui.p.loudest, y: ui.p.swing }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Movement',
        handles: [ui.p.swing, ui.p.swell, ui.p.loudest, ui.p.mix]
      },
      {
        name: 'Beats',
        handles: [ui.p.slowest, ui.p.fastest, ui.p.reach, ui.p.hold]
      },
      {
        name: 'Parts',
        handles: [ui.p.move_from, ui.p.move_to, ui.p.parts]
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
    foot(ui, choice(ui.p.way, { ui }), follows(ui)))
], { presets: PRESETS })
