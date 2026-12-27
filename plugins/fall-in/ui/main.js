// Fall In's editor. The glass shows what only this instrument has: the
// ladder of a note's harmonics, each rung dashed, and every overtone
// of the body struck drawn as it is pulled from where the body puts it
// onto its rung, by the same rule the sound follows (ladder.js). One
// too far off for the pull never lands and is left beating beside its
// rung. The overtones of the last note struck are dots where they are
// now. Dragging across sets Settle, up sets Pull.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, choice, flag, foot, column, listen
} from './kit/kit.js'
import { soundOf, soundPick } from './kit/sound.js'
import { isNote, overtones, path, settleFor } from './ladder.js'

const BODIES = ['bar', 'bowl', 'drumhead', 'wire']
// Rungs above this are not drawn: the overtones there are high and
// short, and the gaps between the low rungs are what is worth seeing.
const MOST_RUNG = 9.6
// No more lanes than this, so that each is tall enough to read.
const MOST_LANES = 8
// How long Since runs to, as src/lib.rs has it.
const MOST_SINCE = 20
// What a strike is taken to be when none has been played yet.
const PLAYED = 100 / 127
// Which settings shape which part: holding one turns that part purple.
const PATHS = ['pull', 'settle', 'hold']
const STRUCK = ['body', 'own']

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// How far apart the seconds are marked under a picture `s` long.
const stepOf = (s) => s <= 2 ? 0.5 : s <= 6 ? 1 : s <= 14 ? 2 : 5

// A whole number of marks that holds `s`.
const roundUp = (s) => Math.ceil(s / stepOf(s)) * stepOf(s)

const said = (s) => s < 10 ? `${s.toFixed(1)} s` : `${Math.round(s)} s`

// The sound a key strikes, or null while it strikes the body.
const struckOf = (ui, sound) => ui.p.own.value > 0.5 ? sound.card() : null

const settingsOf = (ui, sound) => {
  const touch = ui.m.touch.value
  const velocity = touch > 0 ? touch : PLAYED
  const settle = settleFor(ui.p.settle.plain / 1000, ui.p.hold.plain / 100,
    velocity)
  return {
    body: Math.round(ui.p.body.plain),
    own: struckOf(ui, sound)?.modes,
    pull: ui.p.pull.plain / 200,
    settle
  }
}

// One lane: its rung dashed through the middle, the pull's reach about
// it while Pull is held, and its harmonic's number beside it.
const drawLane = (pen, box, lane, font, reach) => {
  const { ctx } = pen
  const mid = Math.round(lane.y(0)) + 0.5
  if (reach) {
    ctx.fillStyle = pen.accent
    ctx.globalAlpha = 0.2
    ctx.fillRect(box.left, lane.y(reach), box.right - box.left,
      lane.y(-reach) - lane.y(reach))
    ctx.globalAlpha = 1
  }
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1
  ctx.setLineDash([4, 5])
  ctx.beginPath()
  ctx.moveTo(box.left, mid)
  ctx.lineTo(box.right, mid)
  ctx.stroke()
  ctx.setLineDash([])
  ctx.font = `600 13px ${font}`
  ctx.fillStyle = pen.ink
  ctx.textAlign = 'right'
  ctx.fillText(`${lane.one.rung}`, box.left - 12, mid + 5)
  ctx.textAlign = 'left'
}

const drawTime = (pen, box, x, seconds, font) => {
  const { ctx } = pen
  const step = stepOf(seconds)
  ctx.font = `500 12px ${font}`
  ctx.fillStyle = pen.soft
  ctx.textAlign = 'center'
  for (let t = 0; t <= seconds + 1e-9; t += step) {
    ctx.fillText(t === 0 ? 'struck' : `${t} s`, x(t), box.bottom + 18)
  }
  ctx.textAlign = 'left'
}

// How the overtone ends: when it lands, or how far off it stays.
const endOf = (one, seconds) => {
  if (one.caught === null) return 'never caught'
  return one.caught <= seconds ? `in at ${said(one.caught)}` : ''
}

const draw = (ui, sound) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const at = settingsOf(ui, sound)
  // The note itself is its own rung from the start: each lane is one
  // of the others.
  const shown = overtones(at)
    .map((one, k) => ({ ...one, k }))
    .filter((one) => !isNote(one.ratio) && one.ratio <= MOST_RUNG)
    .slice(0, MOST_LANES)
  const seconds = roundUp(Math.max(1, at.settle * 1.25))
  const box = { left: 40, right: width - 104, top: 10, bottom: height - 56 }
  const x = (t) => box.left + (box.right - box.left) * Math.min(1, t / seconds)
  const tall = (box.bottom - box.top) / Math.max(1, shown.length)
  // The highest overtone at the top, as on a staff; within a lane, up
  // is sharp of the rung and down flat, half a note each way.
  const lanes = shown.map((one, i) => {
    const middle = box.top + tall * (shown.length - i - 0.5)
    return { one, y: (off) => middle - off * tall * 0.9 }
  })
  const touched = pen.touched
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  lanes.forEach((lane) =>
    drawLane(pen, box, lane, font, touched === 'pull' ? at.pull : 0))
  drawTime(pen, box, x, seconds, font)

  // Each overtone from where the body puts it onto its rung, or as near
  // as the pull brings it.
  lanes.forEach(({ one, y }) => {
    const tint = PATHS.includes(touched) ? pen.accent : pen.ink
    ctx.strokeStyle = tint
    ctx.lineWidth = 2
    ctx.beginPath()
    path(one, at, seconds, 200).forEach(([t, where], i) => {
      const off = where - one.rung
      return i ? ctx.lineTo(x(t), y(off)) : ctx.moveTo(x(t), y(off))
    })
    ctx.stroke()
    // Where it starts, an open mark: the body's own pitch.
    ctx.strokeStyle = STRUCK.includes(touched) ? pen.accent : pen.soft
    ctx.lineWidth = 1.5
    ctx.beginPath()
    ctx.arc(x(0), y(one.ratio - one.rung), 4, 0, Math.PI * 2)
    ctx.stroke()
    // Where it lands, a tick across its rung.
    if (one.caught !== null && one.caught <= seconds) {
      ctx.strokeStyle = tint
      ctx.beginPath()
      ctx.moveTo(x(one.caught), y(0) - 6)
      ctx.lineTo(x(one.caught), y(0) + 6)
      ctx.stroke()
    }
    ctx.font = `500 12px ${font}`
    ctx.fillStyle = one.caught === null ? pen.ink : pen.soft
    ctx.fillText(endOf(one, seconds), box.right + 12, y(0) + 4)
  })

  // The overtones of the last note struck, where they are now.
  const since = ui.m.since.value * MOST_SINCE
  if (ui.m.touch.value > 0 && since < seconds) {
    const now = Math.round(x(since)) + 0.5
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(now, box.top)
    ctx.lineTo(now, box.bottom)
    ctx.stroke()
    lanes.forEach(({ one, y }) => {
      const loud = ui.m[`loud${one.k + 1}`].value
      if (loud <= 0) return
      ctx.fillStyle = pen.ink
      ctx.beginPath()
      ctx.arc(now, y(ui.m[`off${one.k + 1}`].value - 0.5), 2.5 + 4 * loud,
        0, Math.PI * 2)
      ctx.fill()
    })
  }

  const caught = shown.filter((o) => o.caught !== null).length
  const last = Math.max(...shown.map((o) => o.caught ?? 0))
  ctx.font = `500 12px ${font}`
  ctx.fillStyle = pen.soft
  const what = struckOf(ui, sound)?.name ?? `A ${BODIES[at.body]}`
  ctx.fillText(`${what}: each overtone pulled to the nearest harmonic`, 2,
    height - 10)
  const words = shown.length === 0
    ? 'Only the note itself'
    : caught === shown.length
      ? `All ${caught} in by ${said(last)}`
      : `${caught} of ${shown.length} caught`
  ctx.fillText(words, width - ctx.measureText(words).width - 2,
    height - 10)
}

const PRESETS = [
  {
    name: 'A bowl falls in',
    tags: ['Slow'],
    values: {}
  },
  {
    name: 'Bar into a tone',
    tags: ['Tuned'],
    values: { body: 'Bar', pull: 100, settle: 3000, decay: 12, damp: 30 }
  },
  {
    name: 'Drumhead finds its note',
    tags: ['Drums', 'Tuned'],
    values: { body: 'Drum', pull: 100, settle: 900, bright: 75, decay: 3 }
  },
  {
    name: 'Half-caught wire',
    tags: ['Strong'],
    values: { body: 'Wire', pull: 45, settle: 2500, stray: 80 }
  },
  {
    name: 'Hard strikes hold out',
    tags: ['Drums'],
    values: { pull: 100, settle: 700, hold: 100, bright: 70 }
  },
  {
    name: 'Wide while it settles',
    tags: ['Wide'],
    values: { pull: 90, settle: 4000, stray: 100, decay: 10 }
  },
  {
    name: 'Never quite in',
    tags: ['Slow'],
    values: { body: 'Bar', pull: 55, settle: 1500, stray: 100 }
  },
  {
    name: 'Quick and in tune',
    tags: ['Quick', 'Tuned'],
    values: { pull: 100, settle: 60, hold: 0, decay: 2.5, damp: 60 }
  },
  {
    name: 'Gong comes to order',
    tags: ['Slow', 'Wide'],
    values: { own: true, pull: 100, settle: 5000, decay: 14, stray: 100 },
    holds: 'Gong',
    brings: 'gong'
  },
  {
    name: 'Glass, a hair out',
    tags: ['Tuned'],
    values: { own: true, pull: 60, settle: 1200, decay: 5, stray: 80 },
    holds: 'Glass',
    brings: 'glass'
  },
  {
    name: 'Blocks that find a note',
    tags: ['Quick', 'Tuned'],
    values: { own: true, pull: 100, settle: 350, decay: 1.6, bright: 75 },
    holds: 'Wood',
    brings: 'wood'
  }
]

// The bodies, and Own beside them: with a sound struck none of the
// bodies is, and pressing one goes back to it.
const strikes = (ui, sound) => {
  const bodies = choice(ui.p.body, { ui })
  const pills = [...bodies.querySelectorAll('.kit-option')]
  const show = () => pills.forEach((pill, i) => pill.setAttribute(
    'aria-pressed', !struckOf(ui, sound) && i === Math.round(ui.p.body.plain)))
  pills.forEach((pill) => pill.addEventListener('click', () => {
    if (ui.p.own.value > 0.5) ui.p.own.set(0)
  }))
  ui.p.body.on(show)
  ui.p.own.on(show)
  sound.on(show)
  show()
  return [bodies, flag(ui.p.own, { ui })]
}

const pictureOf = (ui, sound) => {
  const el = picture(ui, draw(ui, sound), {
    label: 'The harmonics of a note as dashed rungs, and each ' +
      'overtone of what is struck drawn from where it starts onto its ' +
      'rung as the pull grows, or left beating beside it. Dots are the ' +
      'overtones of the last note struck. Drag across for Settle, up ' +
      'for Pull',
    drag: { x: ui.p.settle, y: ui.p.pull }
  })
  sound.on(() => el.refresh())
  return el
}

const page = (ui, sound) => [
  glass(
    header(ui, { note: 'Struck notes that tune themselves' }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        readouts(
          meter(ui.m.mid, { title: 'Mid' }),
          meter(ui.m.side, { title: 'Side' }))),
      pictureOf(ui, sound))),
  sheet(
    groups(ui, [
      {
        name: 'Pull',
        handles: [ui.p.pull, ui.p.settle, ui.p.hold, ui.p.stray]
      },
      {
        name: 'Ring',
        handles: [ui.p.bright, ui.p.decay, ui.p.damp, ui.p.release]
      },
      {
        name: 'Level',
        handles: [ui.p.balance, ui.p.output]
      }
    ], {
      render: (handle) => [ui.p.balance, ui.p.output].includes(handle)
        ? value(handle, { ui, bipolar: true })
        : value(handle, { ui })
    }),
    foot(ui, ...strikes(ui, sound), soundPick(ui, sound)))
]

// A sound let go of is one to strike.
const soundFor = (ui) => soundOf(ui, { takes: () => [[ui.p.own, 1]] })

mount((ui) => page(ui, soundFor(ui)), { presets: PRESETS })
