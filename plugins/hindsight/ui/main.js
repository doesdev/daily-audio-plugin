// Hindsight's editor. The glass shows what only this plugin can: each
// bus as it was sent, beside the same bus as the master chain left it
// in the mix, over the last four seconds. A lane a bus. The bus as
// sent is a dim column; what goes out is solid in front of it, so the
// dim that shows is what the chain took. Taking hold of Back turns
// what it gives again purple; Edge lifts the tops of the hits on
// stalks. Each lane says in words what the bus reads as, whether it is
// in time, and what the chain does to it.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, choice, foot, h, senderPick, TRAIL
} from './kit/kit.js'
import { dbOf, givenDb, saidOf, shown } from './seen.js'

// How many dB a lane shows, down from the loudest the bus has been
// in the last four seconds, rounded up to a step of 3 dB. A chain
// takes a few dB off a bus, and on the whole of a meter's 60 dB that
// would be a hair; drawn from the bus's own top it is plain to see.
const SHOWS_DB = 24

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const most = (trail) => trail.reduce((a, b) => Math.max(a, b), 0)

// A lane's moments, from the meters while something plays and from
// what is shown while nothing does. Each is in dB: `sent` as the bus
// went in, `found` as the chain left it, `out` as it goes out, and
// whether a hit starts there.
const momentsOf = (ui, pen, key, playing) => {
  const n = key + 1
  const p = (name) => ui.p[`${name}_${n}`].plain
  if (!playing) {
    return shown(key, TRAIL).map((m) => ({
      ...m,
      out: givenDb(m.sent, m.found, p('back') / 100, p('level'))
    }))
  }
  const trail = (name) => pen.trail(ui.m[`${name}_${n}`])
  const [sent, found, out, struck] =
    ['sent', 'found', 'given', 'struck'].map(trail)
  return found.map((f, i) => ({
    sent: sent[i] > 0 ? dbOf(sent[i]) : null,
    found: f > 0 ? dbOf(f) : null,
    out: out[i] > 0 ? dbOf(out[i]) : null,
    // A hit starts where its strikes come to within 3 dB of the whole
    // of the bus and have risen since the moment before.
    struck: struck[i] > 0 && f > 0 &&
      dbOf(struck[i]) > dbOf(f) - 3 &&
      (i === 0 || struck[i] > struck[i - 1] + 3 / 60)
  }))
}

const lane = (ui, pen, key, box, playing) => {
  const { ctx } = pen
  const n = key + 1
  const font = fontOf()
  const meters = (name) => ui.m[`${name}_${n}`]
  const said = saidOf(key, {
    playing,
    sent: most(pen.trail(meters('key'))),
    there: meters('there').value,
    reads: meters('reads').value,
    lag: meters('lag').value,
    more: meters('more').value,
    beside: {
      sent: most(pen.trail(ui.m[`key_${2 - key}`])),
      reads: ui.m[`reads_${2 - key}`].value
    }
  })
  const touched = pen.touched
  const mine = (names) => names.some((name) => touched === `${name}_${n}`)

  // Its name, what it reads as, and on the right what the chain does.
  ctx.textBaseline = 'alphabetic'
  ctx.font = `500 12px ${font}`
  ctx.fillStyle = pen.ink
  ctx.fillText(said.name, box.left, box.top + 12)
  const after = box.left + ctx.measureText(said.name).width + 8
  ctx.font = `12px ${font}`
  ctx.fillStyle = pen.soft
  ctx.fillText(said.reads, after, box.top + 12)
  // What the chain does on the right, or under the rest where the two
  // would run into each other.
  let top = box.top + 22
  if (said.note) {
    const width = ctx.measureText(said.note).width
    const fits = after + ctx.measureText(said.reads).width + 16 <
      box.right - width
    if (fits) {
      ctx.fillText(said.note, box.right - width, box.top + 12)
    } else {
      ctx.fillText(said.note, after, box.top + 27)
      top += 15
    }
  }

  const base = box.bottom
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(base) + 0.5)
  ctx.lineTo(box.right, Math.round(base) + 0.5)
  ctx.stroke()
  if (said.empty) {
    ctx.font = `13px ${font}`
    ctx.fillStyle = pen.soft
    const width = ctx.measureText(said.empty).width
    ctx.fillText(said.empty, (box.left + box.right - width) / 2,
      (top + base) / 2 + 4)
    return
  }

  const moments = momentsOf(ui, pen, key, playing)
  const edge = ui.p[`edge_${n}`].plain
  // Room over the loudest column for Edge's stalks.
  const room = edge > 0 ? 7 + edge * 1.4 : 4
  const step = (box.right - box.left) / TRAIL
  const wide = Math.max(1.5, step * 0.66)
  const loudest = moments.reduce((most, m) =>
    Math.max(most, m.sent ?? -Infinity, m.out ?? -Infinity), -Infinity)
  const ceiling = Number.isFinite(loudest) ? Math.ceil(loudest / 3) * 3 : 0
  const floor = ceiling - SHOWS_DB
  const y = (db) => base - (Math.min(ceiling, Math.max(floor, db)) - floor) /
    SHOWS_DB * (base - top - room)
  const x = (i) => box.right - (moments.length - i) * step
  const giving = mine(['back'])
  const leveling = mine(['level'])
  const edging = mine(['edge', 'above'])

  moments.forEach((m, i) => {
    if (m.found === null || m.found < floor) return
    const at = x(i)
    // As sent: dim, behind.
    if (m.sent !== null) {
      ctx.globalAlpha = 0.45
      ctx.fillStyle = pen.soft
      ctx.fillRect(at, y(m.sent), wide, base - y(m.sent))
      ctx.globalAlpha = 1
    }
    // What goes out: solid, in front.
    const out = m.out ?? m.found
    ctx.fillStyle = leveling ? pen.accent : pen.ink
    ctx.fillRect(at, y(out), wide, base - y(out))
    // What Back gave again, over where the bus was found.
    if (giving && out > m.found) {
      ctx.fillStyle = pen.accent
      ctx.fillRect(at, y(out), wide, y(m.found) - y(out))
    }
    // The tops of the hits, lifted by Edge.
    if (edge > 0 && m.struck) {
      const from = Math.min(y(out), m.sent === null ? base : y(m.sent)) - 2
      const to = from - 3 - edge * 1.4
      ctx.strokeStyle = edging ? pen.accent : pen.ink
      ctx.fillStyle = ctx.strokeStyle
      ctx.lineWidth = 1.5
      ctx.beginPath()
      ctx.moveTo(at + wide / 2, from)
      ctx.lineTo(at + wide / 2, to)
      ctx.stroke()
      ctx.beginPath()
      ctx.arc(at + wide / 2, to, 2.6, 0, Math.PI * 2)
      ctx.fill()
    }
  })
}

const draw = (ui) => (pen) => {
  const { width, height } = pen
  const playing = most(pen.trail(ui.m.input)) > 0
  const gap = 18
  const below = 16
  const tall = (height - gap - below) / 2
  ;[0, 1].forEach((key) => {
    const top = key * (tall + gap)
    lane(ui, pen, key, { left: 0, right: width, top, bottom: top + tall },
      playing)
  })
  const { ctx } = pen
  ctx.font = `11px ${fontOf()}`
  ctx.fillStyle = pen.soft
  ctx.textBaseline = 'alphabetic'
  ctx.fillText('Dim: as it was sent. Solid: as it goes out.', 0, height - 2)
}

const PRESETS = [
  {
    name: 'The hits as they were sent',
    tags: ['Drums'],
    values: { back_1: 100 }
  },
  {
    name: 'The hits back, the bass filled in',
    tags: ['Drums', 'Bass'],
    values: { back_1: 100, back_2: 100 }
  },
  {
    name: 'Half back, and an edge',
    tags: ['Drums', 'Gentle'],
    values: { back_1: 50, edge_1: 4, above_1: 5 }
  },
  {
    name: 'Snap without the peak',
    tags: ['Drums'],
    values: { edge_1: 6, above_1: 3 }
  },
  {
    name: 'The hits pushed past where they were',
    tags: ['Drums', 'Strong'],
    values: { back_1: 150, edge_1: 3 }
  },
  {
    name: 'The bass a little down, filled in',
    tags: ['Drums', 'Bass'],
    values: { back_2: 100, level_2: -2 }
  }
]

mount((ui) => {
  const keyed = (n) => ['back', 'edge', 'above', 'level']
    .map((name) => ui.p[`${name}_${n}`])
  const [tabs, body] = groups(ui, [
    { name: 'Key 1', handles: keyed(1) },
    { name: 'Key 2', handles: keyed(2) },
    { name: 'Out', handles: [ui.p.mix, ui.p.output] }
  ], {
    render: (handle) => value(handle, { ui })
  })
  // Whose sound a key is and hearing it are the key's own, in the
  // foot, beside the tab they belong to.
  const hears = [1, 2].map((n) => h('div.hindsight-hear', {},
    senderPick(ui, n - 1, { routed: true, title: `Key ${n} from` }),
    choice(ui.p[`hear_${n}`], { ui })))
  const showHear = () => {
    const at = [...tabs.children]
      .findIndex((tab) => tab.getAttribute('aria-selected') === 'true')
    hears.forEach((hear, i) => { hear.hidden = i !== at })
  }
  ;[...tabs.children].forEach((tab) =>
    tab.addEventListener('click', showHear))
  showHear()
  return [
    glass(
      header(ui, {
        note: 'What the chain did to a bus, and some of it back'
      }),
      stage(
        readouts(
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' })),
        picture(ui, draw(ui), {
          label: 'Each bus over the last four seconds: as it was sent, ' +
            'dim, and as it goes out, solid, so what shows of the dim is ' +
            'what the master chain took. Each lane says what the bus ' +
            'reads as, whether it is in time, and what the chain does ' +
            'to it'
        }))),
    sheet(tabs, body, foot(ui, ...hears))
  ]
}, { presets: PRESETS })
