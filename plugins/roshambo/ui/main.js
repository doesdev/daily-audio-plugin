// Roshambo's editor. The glass shows what only this instrument has:
// the hands of the ring in the order they beat each other, each as
// large as it is loud, and the point they pull between them with the
// path it took over the last few seconds. Turns that run into each
// other cut the corners; one at a time, the point rests in each. Beside
// it the same seconds are laid out, a row a hand, so the turns are seen
// to pass down the rows.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, groups,
  control, choice, value, foot, TRAIL
} from './kit/kit.js'
import {
  REST, handsAt, leaderOf, nameOf, pathsOf, placesOf, said, standingOf
} from './ring.js'

const SHOWN = 12
// Which settings shape which part: holding one turns that part purple.
const ORDER = ['order', 'rests']
const PATH = ['turn', 'sync', 'overlap']
const HANDS = ['weight', 'losers', 'strike', 'release']
const INNER = ['overtones', 'inner', 'tone']

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const range = (n) => Array.from({ length: n }, (_, i) => i)

const dot = (ctx, x, y, r) => {
  ctx.beginPath()
  ctx.arc(x, y, r, 0, Math.PI * 2)
}

// The way round: a faint side of the ring from who leads to who takes
// it, and outside it, where the path never covers it, a small head.
const drawWay = (ctx, from, to, room, out, inks) => {
  const [dx, dy] = [to.x - from.x, to.y - from.y]
  const long = Math.hypot(dx, dy)
  if (long < room * 2 + 12) return
  const [ux, uy] = [dx / long, dy / long]
  ctx.strokeStyle = inks[0]
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(from.x + ux * room, from.y + uy * room)
  ctx.lineTo(to.x - ux * room, to.y - uy * room)
  ctx.stroke()
  const mx = from.x + dx / 2 + ux * 3 + uy * out
  const my = from.y + dy / 2 + uy * 3 - ux * out
  ctx.strokeStyle = inks[1]
  ctx.lineWidth = 1.75
  ctx.beginPath()
  ctx.moveTo(mx - ux * 6 - uy * 5, my - uy * 6 + ux * 5)
  ctx.lineTo(mx, my)
  ctx.lineTo(mx - ux * 6 + uy * 5, my - uy * 6 - ux * 5)
  ctx.stroke()
}

const drawRing = (pen, box, hands, paths, readings, inner, font) => {
  const { ctx } = pen
  const tint = (keys, rest) => keys.includes(pen.touched) ? pen.accent : rest
  const n = hands.length
  const most = Math.min(20, Math.max(7, box.r * (n > 6 ? 0.14 : 0.2)))
  const at = ({ x, y }) => ({ x: box.x + x * box.r, y: box.y + y * box.r })
  const places = placesOf(n).map(at)

  if (n > 2) {
    places.forEach((from, i) =>
      drawWay(ctx, from, places[(i + 1) % n], most + 5, 11,
        [tint(ORDER, pen.line), tint(ORDER, pen.soft)]))
  }
  if (n === 2) {
    ctx.strokeStyle = tint(ORDER, pen.line)
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(places[0].x + most + 5, places[0].y)
    ctx.lineTo(places[1].x - most - 5, places[1].y)
    ctx.stroke()
  }

  // The path, fainter the longer ago, and the point where it is now.
  // Only the hands there now have places to draw it between.
  const path = n > 1 ? paths[paths.length - 1] ?? [] : []
  ctx.strokeStyle = tint(PATH, pen.ink)
  ctx.lineWidth = 2
  path.slice(1).forEach((point, i) => {
    const [a, b] = [at(path[i]), at(point)]
    const age = (readings - 1 - point.at) / TRAIL
    ctx.globalAlpha = Math.max(0.06, 0.95 * (1 - age) ** 2)
    ctx.beginPath()
    ctx.moveTo(a.x, a.y)
    ctx.lineTo(b.x, b.y)
    ctx.stroke()
  })
  ctx.globalAlpha = 1

  const lead = n ? leaderOf(hands) : -1
  hands.forEach(({ hand, stands }, i) => {
    const { x, y } = places[i]
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 1.25
    ctx.setLineDash(hand === REST ? [3, 3] : [])
    dot(ctx, x, y, most)
    ctx.stroke()
    ctx.setLineDash([])
    ctx.fillStyle = tint(HANDS, hand === REST ? pen.soft : pen.ink)
    dot(ctx, x, y, most * Math.sqrt(Math.min(1, stands)))
    ctx.fill()
    // Inside the one that leads its overtones play too: three arcs
    // round it, each as heavy as it stands.
    if (i === lead && hand !== REST) {
      inner.forEach((part, k) => {
        const from = -Math.PI / 2 + k * 2 * Math.PI / 3 + 0.16
        ctx.strokeStyle = tint(INNER, pen.ink)
        ctx.lineWidth = 0.75 + 4 * Math.sqrt(Math.min(1, part))
        ctx.beginPath()
        ctx.arc(x, y, most + 5, from, from + 2 * Math.PI / 3 - 0.32)
        ctx.stroke()
      })
    }
    const out = n === 1 ? { x: 0, y: 1 } : placesOf(n)[i]
    ctx.font = `${i === lead ? 600 : 500} 12px ${font}`
    ctx.fillStyle = i === lead ? pen.ink : pen.soft
    ctx.textAlign = 'center'
    ctx.fillText(nameOf(hand), x + out.x * (most + 22),
      y + out.y * (most + 18) + 4)
  })
  ctx.textAlign = 'left'

  const now = path[path.length - 1]
  if (now && now.at === readings - 1) {
    const { x, y } = at(now)
    // Cut out of whatever it is over, so it is seen on a full hand.
    ctx.globalCompositeOperation = 'destination-out'
    dot(ctx, x, y, 7)
    ctx.fill()
    ctx.globalCompositeOperation = 'source-over'
    ctx.fillStyle = tint(PATH, pen.ink)
    dot(ctx, x, y, 4)
    ctx.fill()
  }
}

// The last seconds laid out: a row a hand, as thick as it stood.
const drawRows = (pen, box, hands, trails, font) => {
  const { ctx } = pen
  const tall = Math.min(34, (box.bottom - box.top) / hands.length)
  const top = (box.top + box.bottom - tall * hands.length) / 2
  const step = (box.right - box.left) / (TRAIL - 1)
  const lead = leaderOf(hands)
  hands.forEach(({ hand }, i) => {
    const y = top + tall * (i + 0.5)
    const nth = hands.slice(0, i).filter((h) => h.hand === hand).length
    const stood = standingOf(trails.hands, trails.stands, hand, nth)
    const x = (at) => box.right - (stood.length - 1 - at) * step
    const half = (s) => Math.max(0.5, tall * 0.4 * Math.min(1, s))
    ctx.fillStyle = PATH.includes(pen.touched)
      ? pen.accent
      : hand === REST ? pen.soft : pen.ink
    ctx.beginPath()
    stood.forEach((s, at) => at
      ? ctx.lineTo(x(at), y - half(s))
      : ctx.moveTo(x(at), y - half(s)))
    range(stood.length).reverse()
      .forEach((at) => ctx.lineTo(x(at), y + half(stood[at])))
    ctx.closePath()
    ctx.globalAlpha = hand === REST ? 0.4 : 0.85
    ctx.fill()
    ctx.globalAlpha = 1
    ctx.font = `${i === lead ? 600 : 500} 12px ${font}`
    ctx.fillStyle = i === lead ? pen.ink : pen.soft
    ctx.fillText(nameOf(hand), box.right + 10, y + 4)
  })
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const trailOf = (prefix) =>
    range(SHOWN).map((i) => pen.trail(ui.m[`${prefix}${i + 1}`]))
  const trails = { hands: trailOf('hand'), stands: trailOf('stands') }
  const readings = Math.max(0, ...trails.hands.map((t) => t.length))
  const hands = readings
    ? handsAt(trails.hands, trails.stands, readings - 1)
    : []
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // Room round the ring for a hand, its overtones and its name.
  const under = 26
  const over = 46
  const r = Math.max(26, Math.min((height - 2 * over) / 2, width * 0.2))
  const ring = { x: r + 70, y: height / 2, r }
  const rows = {
    left: ring.x + r + 78, right: width - 46, top: 10, bottom: height - under
  }

  if (hands.length) {
    const inner = range(3).map((k) => ui.m[`overtone${k + 1}`].value)
    drawRing(pen, ring, hands, pathsOf(trails.hands, trails.stands),
      readings, inner, font)
    if (rows.right - rows.left > 80) {
      drawRows(pen, rows, hands, trails, font)
    }
  } else {
    // Nobody yet: the ring as three keys would stand in it.
    const places = placesOf(3)
      .map(({ x, y }) => ({ x: ring.x + x * r, y: ring.y + y * r }))
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 1.25
    places.forEach((from, i) => {
      drawWay(ctx, from, places[(i + 1) % 3], 24, 11, [pen.line, pen.soft])
      ctx.strokeStyle = pen.line
      dot(ctx, from.x, from.y, 18)
      ctx.stroke()
    })
    ctx.font = `13px ${font}`
    ctx.fillStyle = pen.soft
    ctx.fillText('Each note held can be beaten only by the next in the ring,',
      rows.left, ring.y - 6)
    ctx.fillText('so none can win and the chord plays itself.',
      rows.left, ring.y + 13)
  }

  ctx.font = `500 12px ${font}`
  ctx.fillStyle = pen.soft
  const words = said(hands)
  ctx.fillText(words, width - ctx.measureText(words).width, height - 8)
}

const PRESETS = [
  {
    name: 'Nobody wins',
    tags: ['Keys'],
    values: {}
  },
  {
    name: 'Melting into each other',
    tags: ['Slow'],
    values: {
      turn: 1800, overlap: 100, strike: 15, release: 3000, width: 100, tone: 40
    }
  },
  {
    name: 'Eighths, one at a time',
    tags: ['Rhythm'],
    values: {
      sync: '1/8', overlap: 5, losers: -60, strike: 0, overtones: 0, tone: 62
    }
  },
  {
    name: 'With two rests',
    tags: ['Rhythm'],
    values: {
      turn: 140, overlap: 10, rests: 2, losers: -60, strike: 35, tone: 60
    }
  },
  {
    name: 'The hard key holds on',
    tags: ['Strong'],
    values: { turn: 300, weight: 60, overlap: 25 }
  },
  {
    name: 'One key is enough',
    tags: ['Quick'],
    values: {
      overtones: 100, inner: 480, tone: 72, losers: -18, drift: 9, turn: 900
    }
  },
  {
    name: 'Nearly an organ',
    tags: ['Slow'],
    values: {
      losers: -9, overlap: 100, turn: 700, strike: 10, overtones: 25, inner: 2400
    }
  }
]

mount((ui) => [
  glass(
    header(ui, { note: 'A chord nobody can win' }),
    stage(
      readouts(meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The notes held, round a ring in the order they beat each ' +
          'other, each as large as it is loud, with a point pulled ' +
          'between them and the path it took; beside it the last four ' +
          'seconds, a row a note, as thick as the note stood'
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Turns',
        handles: [ui.p.turn, ui.p.sync, ui.p.overlap, ui.p.rests]
      },
      {
        name: 'Notes',
        handles: [ui.p.weight, ui.p.losers, ui.p.strike, ui.p.release]
      },
      {
        name: 'Overtones',
        handles: [ui.p.overtones, ui.p.inner, ui.p.tone, ui.p.drift]
      },
      {
        name: 'Out',
        handles: [ui.p.width, ui.p.output]
      }
    ], {
      render: (handle) => handle === ui.p.output
        ? value(handle, { ui, bipolar: true })
        : control(handle, { ui })
    }),
    foot(ui, choice(ui.p.order, { ui })))
], { presets: PRESETS })
