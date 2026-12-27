// Cleave's editor. The glass is the note's harmonics laid along a
// line, the left side above it and the right side below, mirrored. On
// each side a comb: what that side gives a tone at each pitch, tuned
// to the note now, its teeth on one side's harmonics and its gaps on
// the other's, against a dashed line for the sound as it came. On the
// combs stand the note's harmonics as they come out of each side, in
// columns: read from the sound while it plays, and a model note's
// while it does not. The evens' side is the valve's, the other side
// the iron's and the note's own.

import {
  mount, glass, header, stage, column, listen, levelled, meter, picture,
  sheet, values, value, choice, foot, follows, h
} from './kit/kit.js'
import { amplitudeAt, dbOf, hzOf, modelLevel, sidesAt } from './cleave.js'

// What each held setting turns purple.
const CUTS = ['split', 'evens', 'glide']
const VALVES = ['valve', 'gain_in']
const IRONS = ['iron_drive', 'iron_size', 'iron_material', 'iron_source',
  'iron_grip', 'iron_top', 'iron_ring']

// The scale of each half, in dB: a column this far under the loudest
// harmonic is not drawn, and the comb's top is twice the sound.
const FLOOR_DB = -42
const TOP_DB = 6
// The harmonics drawn, at most and at least.
const MOST = 12
const LEAST = 6
const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#',
  'B']

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// A pitch as a note's name and octave, as a person would say it.
const noteName = (hz) => {
  const n = Math.round(12 * Math.log2(hz / 440)) + 57
  return `${NAMES[((n % 12) + 12) % 12]}${Math.floor(n / 12)}`
}

// How loud each harmonic is on each side, in dB under the loudest of
// them, the first to `count`: read from the sound while it plays and
// the note is sure, or worked out for the model note otherwise.
const levelsOf = (ui, pen, hz, count, split, parted, evensLeft) => {
  const signal = pen.signal
  if (signal?.output?.length > 200 && ui.m.parted.value > 0.05) {
    const side = signal.side ?? []
    const left = signal.output.map((m, i) => m + (side[i] ?? 0))
    const right = signal.output.map((m, i) => m - (side[i] ?? 0))
    const read = (samples) => Array.from({ length: count }, (_, k) =>
      amplitudeAt(samples, signal.rate, hz * (k + 1)))
    return { live: true, sides: [read(left), read(right)] }
  }
  const sides = [0, 1].map((s) => Array.from({ length: count }, (_, k) =>
    modelLevel(k + 1) * sidesAt(k + 1, split, parted, evensLeft)[s]))
  return { live: false, sides }
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const touched = pen.touched
  const [left, right] = [44, width - 18]
  const [top, bottom] = [34, height - 30]
  const middle = Math.round((top + bottom) / 2) + 0.5
  const reach = (bottom - top) / 2 - 10
  const count = Math.max(LEAST,
    Math.min(MOST, Math.floor((right - left) / 46)))

  const split = ui.p.split.plain / 100
  const evensLeft = ui.p.evens.plain === 0
  const sure = ui.m.note.value > 0
  // With no note now, the combs are drawn dashed as they would stand
  // on one, at A3, and the columns as they are: alike on both sides,
  // since nothing is cut.
  const parted = ui.m.parted.value
  const combs = sure ? parted : 1
  const hz = sure ? hzOf(ui.m.note.value) : 220
  const { live, sides } = levelsOf(ui, pen, hz, count, split, parted,
    evensLeft)
  const loudest = Math.max(1e-9, ...sides.flat())

  // Along the line, harmonic `r` (a ratio, one the note itself) sits
  // here; above or below it, a dB stands this far out.
  const x = (r) => left + (right - left) * r / (count + 0.5)
  const out = (db) => reach * (db - FLOOR_DB) / (TOP_DB - FLOOR_DB)
  const y = (s, db) => middle + (s === 0 ? -1 : 1) * out(db)

  // The sound as it came, on each side: a dashed line at 0 dB, and
  // the line between the two halves.
  ctx.lineWidth = 1
  ctx.strokeStyle = pen.line
  ctx.beginPath()
  ctx.moveTo(left, middle)
  ctx.lineTo(right, middle)
  ctx.stroke()
  ctx.setLineDash([3, 4])
  ctx.strokeStyle = pen.soft
  ;[0, 1].forEach((s) => {
    const line = Math.round(y(s, 0)) + 0.5
    ctx.beginPath()
    ctx.moveTo(left, line)
    ctx.lineTo(right, line)
    ctx.stroke()
  })
  ctx.setLineDash([])

  // The combs: what each side gives a tone at each pitch, from the
  // lowest drawn to the highest.
  const cutting = CUTS.includes(touched)
  ctx.lineCap = 'round'
  ctx.lineJoin = 'round'
  ;[0, 1].forEach((s) => {
    ctx.strokeStyle = cutting ? pen.accent : pen.ink
    ctx.lineWidth = cutting ? 2 : 1.5
    if (!sure) ctx.setLineDash([2, 4])
    ctx.beginPath()
    const steps = Math.ceil(right - left)
    for (let i = 0; i <= steps; i++) {
      const r = 0.5 + count * i / steps
      const gain = sidesAt(r, split, combs, evensLeft)[s]
      const py = y(s, dbOf(gain, FLOOR_DB))
      i ? ctx.lineTo(x(r), py) : ctx.moveTo(x(r), py)
    }
    ctx.stroke()
    ctx.setLineDash([])
  })

  // The harmonics as they come out of each side, in columns with
  // gaps. The evens' side is the valve's and the other the iron's, so
  // a held valve setting turns the even columns purple and an iron one
  // the odd.
  const half = Math.min(7, (x(1) - x(0)) * 0.16)
  sides.forEach((levels, s) => {
    levels.forEach((level, k) => {
      const db = dbOf(level / loudest, FLOOR_DB - 1)
      if (db <= FLOOR_DB) return
      const even = (k + 1) % 2 === 0
      const byValve = VALVES.includes(touched) ||
        Boolean(touched?.startsWith('tube_'))
      const valves = even ? byValve : IRONS.includes(touched)
      ctx.fillStyle = valves ? pen.accent : pen.ink
      const tip = y(s, db)
      const [from, to] = s === 0 ? [tip, middle - 10] : [middle + 10, tip]
      if (to - from < 1) return
      ctx.fillRect(Math.round(x(k + 1) - half), Math.round(from),
        Math.round(half * 2), Math.round(to - from))
    })
  })

  // Which harmonic, along the line: the even ones in ink, the odd and
  // the note itself soft, so the two kinds read apart at a glance.
  ctx.font = `500 12px ${font}`
  for (let k = 1; k <= count; k++) {
    const n = `${k}`
    ctx.fillStyle = k % 2 ? pen.soft : pen.ink
    const wide = ctx.measureText(n).width
    ctx.clearRect(x(k) - wide / 2 - 3, middle - 8, wide + 6, 16)
    ctx.fillText(n, x(k) - wide / 2, middle + 4)
  }

  // Which side is which, at the left of each half, and the note at
  // the top. A narrow glass gets the shorter words, never words over
  // words.
  const evensSide = evensLeft ? 0 : 1
  const said = (s) => s === evensSide
    ? ['Evens, through the valve', 'Evens']
    : ['The note and its odds, through iron', 'Odds']
  const names = ['Left', 'Right']
  ctx.font = `500 13px ${font}`
  const noteSaid = sure
    ? `${noteName(hz)}  ${Math.round(hz)} Hz`
    : 'No note: left in the middle'
  const noteWide = ctx.measureText(noteSaid).width
  ;[0, 1].forEach((s) => {
    const at = s === 0 ? 18 : height - 10
    const room = right - left - (s === 0 ? noteWide + 24 : 0)
    ctx.font = `500 13px ${font}`
    ctx.fillStyle = pen.ink
    ctx.fillText(names[s], left, at)
    const nameWide = ctx.measureText(names[s]).width + 10
    ctx.font = `12px ${font}`
    ctx.fillStyle = pen.soft
    const words = [...said(s), ''].find((w) =>
      ctx.measureText(w).width <= room - nameWide)
    ctx.fillText(words, left + nameWide, at)
  })
  ctx.font = `500 13px ${font}`
  ctx.fillStyle = sure ? pen.ink : pen.soft
  ctx.fillText(noteSaid, right - noteWide, 18)
  if (!live) {
    ctx.font = `12px ${font}`
    ctx.fillStyle = pen.soft
    const model = ['A model note', '']
      .find((w) => ctx.measureText(w).width <= (right - left) / 3)
    ctx.fillText(model, right - ctx.measureText(model).width, height - 10)
  }
}

const PRESETS = [
  {
    name: 'A voice parted: octave one side, hollow the other',
    tags: ['Voice', 'Strong'],
    values: { split: 100, valve: 6, glide: 20, iron_drive: 35, mix: 100 }
  },
  {
    name: 'Bass: iron under the note, glass above it',
    tags: ['Bass', 'Strong'],
    values: {
      split: 80,
      valve: 9,
      glide: 10,
      iron_drive: 70,
      iron_size: 45,
      sides_from: 0
    }
  },
  {
    name: 'Lead pushed hard',
    tags: ['Lead', 'Strong'],
    values: {
      split: 100,
      valve: 18,
      tube_stage: 'Triode',
      iron_drive: 90,
      iron_material: 60
    }
  },
  {
    name: 'A pad parted by the melody',
    tags: ['Pads'],
    values: { key: 1, split: 100, glide: 60, valve: 3, iron_drive: 25 }
  },
  {
    name: 'A light touch',
    tags: ['Mix', 'Gentle'],
    values: { split: 35, valve: 0, iron_drive: 15, mix: 60 }
  }
]

// The note under the name says whose notes do the cutting.
const cutting = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'Cut by the notes on the sidechain'
      : 'A note cut in two by its own harmonics'
  }
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: cutting(ui) }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        levelled(ui,
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' }))),
      picture(ui, draw(ui), {
        label: 'The note\'s harmonics along a line, the left side above ' +
          'and the right below: on each a comb tuned to the note, and ' +
          'the harmonics as they come out of that side. Drag across ' +
          'for Split, up for Valve',
        drag: { x: ui.p.split, y: ui.p.valve }
      }))),
  sheet(
    values(
      value(ui.p.split, { ui }),
      value(ui.p.valve, { ui }),
      value(ui.p.glide, { ui }),
      value(ui.p.mix, { ui }),
      value(ui.p.balance, { ui, bipolar: true })),
    foot(ui, choice(ui.p.evens, { ui }), follows(ui)))
], { presets: PRESETS })
