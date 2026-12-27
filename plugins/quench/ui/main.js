// Quench's editor. The glass shows the loop a note runs: across, how
// deep the valve's grid is charged; up, how loud the tank swings. A
// note held steady settles to a point; one that quenches goes round:
// it builds, the grid charges past the edge where the valve can no
// longer keep it going, it dies to the hiss, the charge leaks back
// over the edge, and it builds again. Under it, the swing over time.
// The path is worked out from the settings by the same law the sound
// follows (ui/foreseen.js); the notes being played move over it.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, values,
  value, choice, foot, column, listen, groups, tubeCurve
} from './kit/kit.js'
import { foreseen, settles, EVERY_MS, SECONDS } from './foreseen.js'

// As src/lib.rs has them: how deep a charge and how loud a swing the
// picture and the meters go to.
const SHOWN_CHARGE = 3
const SHOWN_SWING = 1.5

// The quietest swing drawn, in dB under a swing of one: just under
// the hiss a quenched note falls to.
const FLOOR_DB = -80
const TOP_DB = 6

// What moves the path, and what moves the edge: holding one turns it
// purple.
const PATH = ['regen', 'leak', 'charge', 'ring', 'tube_stage', 'tube_bias',
  'tube_grid']
const EDGE = ['regen', 'tube_stage', 'tube_bias', 'tube_grid']

// How many of the meters' last readings are shown as dots.
const RECENT = 24

// How long the path takes to come round before it is drawn as
// settled, in seconds.
const SETTLING = 1

const db = (x) => (x > 0 ? 20 * Math.log10(x) : -Infinity)

// The settings as the law takes them: Touch is left out, as for a key
// it does not reach.
const shapeOf = (p) => ({
  regen: p.regen.plain / 100,
  leakMs: p.leak.plain,
  chargeMs: p.charge.plain,
  ringMs: p.ring.plain,
  bias: p.tube_bias.plain / 100,
  grid: p.tube_grid.plain / 100,
  stage: p.tube_stage.plain
})

// The path is worth keeping until a setting it hangs on moves: a
// meter moving redraws the glass far more often than that.
const remembered = () => {
  let key = ''
  let kept = null
  return (shape) => {
    const now = JSON.stringify(shape)
    if (now !== key) {
      const points = foreseen(shape, 0.05, tubeCurve)
      kept = { points, settled: settles(points) }
      key = now
    }
    return kept
  }
}

// The charge past which the valve, resting there, gives a small swing
// less than it takes: the edge. Found by halving, since the gain only
// falls as the charge deepens.
const edgeOf = ({ regen, bias, grid, stage }) => {
  const gain = (charge) => {
    const at = bias - charge
    return regen * (tubeCurve(at + 1e-3, grid, stage) -
      tubeCurve(at - 1e-3, grid, stage)) / 2e-3
  }
  if (gain(0) <= 1) return 0
  if (gain(SHOWN_CHARGE * 2) > 1) return null
  const halve = (lo, hi, n) => {
    if (n === 0) return (lo + hi) / 2
    const mid = (lo + hi) / 2
    return gain(mid) > 1 ? halve(mid, hi, n - 1) : halve(lo, mid, n - 1)
  }
  return halve(0, SHOWN_CHARGE * 2, 30)
}

const said = ([rate]) => {
  if (rate === 0) return 'holds steady'
  return `quenches ${rate.toFixed(1)} times a second`
}

const draw = (ui, foresee) => (pen) => {
  const { ctx, width, height } = pen
  const shape = shapeOf(ui.p)
  const { points, settled } = foresee(shape)
  const edge = edgeOf(shape)
  const touched = pen.touched

  // The loop above, the swing over time in a strip beneath.
  const strip = Math.min(56, height * 0.18)
  const [left, right, top] = [44, width - 14, 30]
  const bottom = height - strip - 58
  const x = (charge) => left + (right - left) *
    Math.min(1, Math.max(0, charge / SHOWN_CHARGE))
  const yOf = (lo, hi) => (swing) => {
    const d = Math.max(FLOOR_DB, Math.min(TOP_DB, db(swing)))
    return hi - (hi - lo) * (d - FLOOR_DB) / (TOP_DB - FLOOR_DB)
  }
  const y = yOf(top, bottom)
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'
  ctx.font = '13px "Bricolage Grotesque", sans-serif'
  ctx.textBaseline = 'alphabetic'

  // The axes: nought charge up the left, the hiss along the foot.
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left + 0.5, top)
  ctx.lineTo(left + 0.5, bottom + 0.5)
  ctx.lineTo(right, bottom + 0.5)
  ctx.stroke()
  ctx.fillStyle = pen.soft
  ctx.textAlign = 'right'
  ;[0, -20, -40, -60].forEach((d) => {
    const at = Math.round(y(10 ** (d / 20)))
    ctx.fillRect(left - 4, at, 4, 1)
    ctx.fillText(`${d}`, left - 8, at + 4)
  })
  ctx.textAlign = 'left'
  ctx.fillText('swing, dB', 4, top - 10)

  // The edge: past it, resting there, the valve cannot keep a note.
  if (edge !== null) {
    const at = Math.round(x(edge)) + 0.5
    ctx.strokeStyle = EDGE.includes(touched) ? pen.accent : pen.soft
    ctx.setLineDash([2, 4])
    ctx.beginPath()
    ctx.moveTo(at, top)
    ctx.lineTo(at, bottom)
    ctx.stroke()
    ctx.setLineDash([])
    ctx.fillStyle = EDGE.includes(touched) ? pen.accent : pen.soft
    ctx.textAlign = 'center'
    ctx.fillText('the edge', at, bottom + 19)
  }
  // What runs across, under its far end, unless the edge is there.
  const title = 'charge on the grid'
  const edgeAt = edge === null ? -Infinity : x(edge)
  const clear = right - ctx.measureText(title).width - 12 >
    edgeAt + ctx.measureText('the edge').width / 2
  if (clear) {
    ctx.fillStyle = pen.soft
    ctx.textAlign = 'right'
    ctx.fillText(title, right, bottom + 19)
  }

  // The path: how it gets there dashed and soft, where it settles in
  // ink, purple while something that shapes it is held.
  const held = PATH.includes(touched)
  const live = pen.trail(ui.m.swing).some((v) => v > 0)
  const from = Math.round(SETTLING * 1e3 / EVERY_MS)
  const line = (part) => {
    ctx.beginPath()
    part.forEach(([a, b], i) => {
      const px = x(b)
      const py = y(a)
      if (i) ctx.lineTo(px, py)
      else ctx.moveTo(px, py)
    })
    ctx.stroke()
  }
  ctx.strokeStyle = held ? pen.accent : pen.soft
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 5])
  line(points.slice(0, from + 1))
  ctx.setLineDash([])
  ctx.strokeStyle = held ? pen.accent : (live ? pen.soft : pen.ink)
  ctx.lineWidth = 2.5
  line(points.slice(from))
  // Where it ends: a steady note's point.
  const [endA, endB] = points[points.length - 1]
  ctx.fillStyle = held ? pen.accent : (live ? pen.soft : pen.ink)
  ctx.beginPath()
  ctx.arc(x(endB), y(endA), 4.5, 0, Math.PI * 2)
  ctx.fill()

  // What the notes being played are doing: the loudest one's charge
  // and swing at each of the last readings, small and soft, and now,
  // large and in ink.
  const charges = pen.trail(ui.m.charged)
  const swings = pen.trail(ui.m.swing)
  const played = swings.map((s, i) =>
    [s * SHOWN_SWING, (charges[i] ?? 0) * SHOWN_CHARGE])
    .slice(-RECENT)
    .filter(([s]) => s > 0)
  played.forEach(([a, b], i) => {
    const now = i === played.length - 1
    ctx.fillStyle = now ? pen.ink : pen.soft
    ctx.beginPath()
    ctx.arc(x(b), y(a), now ? 5.5 : 2.5, 0, Math.PI * 2)
    ctx.fill()
  })

  // What it comes to, said.
  ctx.fillStyle = held ? pen.accent : pen.ink
  ctx.textAlign = 'right'
  ctx.fillText(said(settled), right, top - 10)

  // The strip: the swing over the seconds after a key is struck,
  // a column every few pixels, the settled part in ink.
  const lo = height - strip - 4
  const hi = height - 4
  const ys = yOf(lo, hi)
  const gap = 4
  const span = right - left
  for (let px = left; px <= right - 2; px += gap) {
    const t = (px - left) / span
    const i = Math.min(points.length - 1, Math.round(t * (points.length - 1)))
    const tip = ys(points[i][0])
    ctx.fillStyle = held ? pen.accent : (i >= from ? pen.ink : pen.soft)
    if (tip < hi - 1) ctx.fillRect(px, tip, 2, hi - tip)
  }
  ctx.fillStyle = pen.soft
  ctx.textAlign = 'left'
  ctx.fillText(`the swing, the first ${SECONDS} s`, left, lo - 6)
}

const PRESETS = [
  {
    name: 'Quench',
    tags: ['Gentle'],
    values: { regen: 340, leak: 150, charge: 2, ring: 15, touch: 50 }
  },
  {
    name: 'Motorboat',
    tags: ['Strong', 'Slow'],
    values: { regen: 400, leak: 70, charge: 1, ring: 15, touch: 30 }
  },
  {
    name: 'Held steady',
    tags: ['Clean'],
    values: { regen: 180, leak: 5, charge: 2, ring: 40, touch: 0 }
  },
  {
    name: 'Walking sides',
    tags: ['Wide'],
    values: { tie: 0, spread: 100, leak: 250, release: 1 }
  },
  {
    name: 'Slow triode',
    tags: ['Slow'],
    values: { tube_stage: 'Triode', leak: 700, ring: 60, touch: 100 }
  }
]

mount((ui) => {
  const foresee = remembered()
  return [
    glass(
      header(ui, { note: 'Valve oscillators that quench themselves' }),
      stage(
        column(
          listen(ui.p.listen, { ui }),
          readouts(
            meter(ui.m.mid, { title: 'Mid' }),
            meter(ui.m.side, { title: 'Side' }))),
        picture(ui, draw(ui, foresee), {
          label: 'The loop a note runs: across, how deep the grid is ' +
            'charged; up, how loud the tank swings. A steady note ' +
            'settles to a point, a quenching one goes round. Under it, ' +
            'the swing over three seconds. Drag across for Leak, up for ' +
            'Regeneration',
          drag: { x: ui.p.leak, y: ui.p.regen }
        }))),
    sheet(
      groups(ui, [
        {
          name: 'Quench',
          handles: [ui.p.regen, ui.p.leak, ui.p.charge, ui.p.ring]
        },
        {
          name: 'Playing',
          handles: [ui.p.touch, ui.p.release, ui.p.output]
        },
        {
          name: 'Sides',
          handles: [ui.p.spread, ui.p.tie, ui.p.balance]
        }
      ], {
        render: (handle) => [ui.p.balance, ui.p.output].includes(handle)
          ? value(handle, { ui, bipolar: true })
          : value(handle, { ui })
      }),
      foot(ui, choice(ui.p.tube_stage, { ui })))
  ]
}, { presets: PRESETS })
