// Of Two Minds' editor. The glass shows what only this plugin has:
// two crowds of echoes, a dial a side, each voice a mark at where in
// the beat it claps, the beat at the top, early to the left of it and
// late to the right, and a hand from the middle as long as that crowd
// agrees. Under them how agreed each side has been, the left up and
// the right down, and dashed beyond now where the rule takes them from
// where they stand.

import {
  mount, h, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, menu, foot
} from './kit/kit.js'
import { MOST_A_SIDE, agreed, ahead, fromPlaces, said } from './minds.js'

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const AHEAD = ['pull', 'across', 'lag']
const MARKS = ['voices', 'spread']
const SIDES = ['width']
const BEATS = ['beat', 'sync']

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const ruleOf = ({ pull, across, lag }) => ({
  pull: pull.plain / 100,
  across: across.plain / 100,
  lag: lag.plain
})

const SIDE_KEYS = ['l', 'r']
const placesOf = (ui) => SIDE_KEYS.flatMap((side) =>
  [...Array(MOST_A_SIDE).keys()].map((v) => ui.m[`${side}${v + 1}`].value))

// How many beats ahead are drawn.
const BEATS_AHEAD = 24

// Which voices clap together (within a few degrees), and how far out
// each stands in its bunch.
const stacked = (side) => side.map((x, v) => ({
  x,
  out: side.slice(0, v).filter((y) =>
    Math.abs(Math.atan2(Math.sin(x - y), Math.cos(x - y))) < 0.08).length
}))

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const inkOf = (keys, rest) =>
    keys.includes(pen.touched) ? pen.accent : rest
  const voices = Math.round(ui.p.voices.plain)
  const at = fromPlaces(placesOf(ui), voices)
  const now = agreed(at)
  ctx.lineJoin = ctx.lineCap = 'round'

  // In words: which side agrees.
  ctx.font = `13px ${font}`
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'left'
  ctx.fillStyle = inkOf(AHEAD, pen.ink)
  ctx.fillText(said(now), 0, 14)

  // The two dials.
  const top = 30
  const strip = Math.max(top + 120, height * 0.66)
  const radius = Math.max(20, Math.min((strip - top - 34) / 2, width * 0.15))
  const middle = top + radius + 6
  const apart = 0.22 + 0.06 * ui.p.width.plain / 100
  const centres = [width * (0.5 - apart), width * (0.5 + apart)]
  const names = ['Left', 'Right']
  at.forEach((side, k) => {
    const cx = centres[k]
    ctx.strokeStyle = inkOf(SIDES, pen.line)
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.arc(cx, middle, radius, 0, Math.PI * 2)
    ctx.stroke()
    // The beat, at the top.
    ctx.strokeStyle = inkOf(BEATS, pen.soft)
    ctx.beginPath()
    ctx.moveTo(cx, middle - radius - 6)
    ctx.lineTo(cx, middle - radius + 6)
    ctx.stroke()
    // The hand: towards where the crowd is, as long as it agrees.
    const [c, s] = side.reduce(([c, s], x) =>
      [c + Math.cos(x) / side.length, s + Math.sin(x) / side.length], [0, 0])
    const turn = Math.atan2(s, c)
    const long = Math.hypot(c, s) * (radius - 10)
    ctx.strokeStyle = inkOf(AHEAD, pen.soft)
    ctx.lineWidth = 2
    ctx.beginPath()
    ctx.moveTo(cx, middle)
    ctx.lineTo(cx + Math.sin(turn) * long, middle - Math.cos(turn) * long)
    ctx.stroke()
    // Each voice where it claps; voices that clap together stand one
    // inside another, so a bunch shows how many are in it.
    ctx.fillStyle = inkOf(MARKS, pen.ink)
    stacked(side).forEach(({ x, out }) => {
      const r = radius - out * 9
      ctx.beginPath()
      ctx.arc(cx + Math.sin(x) * r, middle - Math.cos(x) * r,
        4.5, 0, Math.PI * 2)
      ctx.fill()
    })
    ctx.font = `11px ${font}`
    ctx.textBaseline = 'middle'
    ctx.fillStyle = inkOf(BEATS, pen.soft)
    ctx.textAlign = 'right'
    ctx.fillText('early', cx - radius * 0.78 - 8, middle - radius * 0.78)
    ctx.textAlign = 'left'
    ctx.fillText('late', cx + radius * 0.78 + 8, middle - radius * 0.78)
    ctx.textAlign = 'center'
    ctx.textBaseline = 'top'
    ctx.fillStyle = pen.soft
    ctx.fillText(`${names[k]}, ${Math.round(now[k] * 100)}% agreed`,
      cx, middle + radius + 8)
  })

  // How agreed each side has been, and where it is going.
  const low = height - 4
  const line = (strip + 14 + low) / 2
  const reach = (low - strip - 14) / 2 - 2
  const [left, right] = [46, width - 4]
  const here = left + (right - left) * 0.3
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, line)
  ctx.lineTo(right, line)
  ctx.moveTo(here, strip + 12)
  ctx.lineTo(here, low)
  ctx.stroke()
  ctx.fillStyle = pen.soft
  ctx.textAlign = 'left'
  ctx.fillText('Left', 0, line - reach / 2)
  ctx.fillText('Right', 0, line + reach / 2)
  ctx.textBaseline = 'alphabetic'
  ctx.fillText('Before', left, strip + 8)
  ctx.textAlign = 'right'
  ctx.fillStyle = inkOf(AHEAD, pen.soft)
  ctx.fillText(`The next ${BEATS_AHEAD} beats`, right, strip + 8)

  const trace = (xs, ys) => {
    ctx.beginPath()
    xs.forEach((x, i) => (i ? ctx.lineTo(x, ys[i]) : ctx.moveTo(x, ys[i])))
    ctx.stroke()
  }
  const y = (k, a) => line + (k ? 1 : -1) * a * reach
  const pasts = [pen.trail(ui.m.left), pen.trail(ui.m.right)]
  ctx.lineWidth = 1.5
  ctx.strokeStyle = pen.ink
  pasts.forEach((past, k) => {
    const shown = past.length ? past : [now[k]]
    const xs = shown.map((_, i) =>
      left + (here - left) * (shown.length > 1 ? i / (shown.length - 1) : 1))
    trace(xs, shown.map((a) => y(k, a)))
  })
  const coming = [now, ...ahead(at, ruleOf(ui.p), BEATS_AHEAD)]
  ctx.setLineDash([4, 4])
  ctx.strokeStyle = inkOf(AHEAD, pen.soft)
  ;[0, 1].forEach((k) => {
    const xs = coming.map((_, i) => here + (right - here) * i / BEATS_AHEAD)
    trace(xs, coming.map((a) => y(k, a[k])))
  })
  ctx.setLineDash([])
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'Two minds',
    tags: ['Drums', 'Wide'],
    values: { across: 60, lag: 88, pull: 100, voices: 6 }
  },
  {
    name: 'Of one mind',
    tags: ['Rhythm'],
    values: { across: 100, lag: 80, pull: 100 }
  },
  {
    name: 'Breathing',
    tags: ['Slow', 'Wide'],
    values: { across: 75, lag: 88, voices: 6, repeats: 6, fall: -1.5 }
  },
  {
    name: 'Three a side',
    tags: ['Rhythm', 'Gentle'],
    values: { voices: 3, across: 60, lag: 87, spread: 35 }
  },
  {
    name: 'Quick and scattered',
    tags: ['Quick'],
    values: { beat: 150, repeats: 8, spread: 30, fall: -3, tone: 6000 }
  },
  {
    name: 'Far apart',
    tags: ['Slow', 'Wide'],
    values: { spread: 100, beat: 600, repeats: 3, first: -6 }
  }
]

// The note under the name.
const note = () => h('span', {}, 'Two crowds of echoes, one a side')

mount((ui) => [
  glass(
    header(ui, { note: note() }),
    stage(
      readouts(
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'A dial for each side\'s crowd of echoes, each voice a ' +
          'mark where in the beat it claps and a hand as long as the ' +
          'crowd agrees; under them how agreed each side has been, the ' +
          'left up and the right down, and dashed where they are going. ' +
          'Drag across for Across, up for Lag',
        drag: { x: ui.p.across, y: ui.p.lag }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Crowds',
        handles: [ui.p.voices, ui.p.pull, ui.p.across, ui.p.lag]
      },
      {
        name: 'Beat',
        handles: [ui.p.sync, ui.p.beat, ui.p.repeats, ui.p.spread]
      },
      {
        name: 'Sound',
        handles: [ui.p.fall, ui.p.tone, ui.p.width]
      },
      {
        name: 'Level',
        handles: [ui.p.first, ui.p.mix, ui.p.output]
      }
    ], {
      render: (handle) => handle === ui.p.sync
        ? menu(handle, { ui })
        : value(handle, {
          ui, bipolar: handle === ui.p.output
        })
    }),
    foot(ui))
], { presets: PRESETS })
