// Inrush's editor. The glass shows what only this instrument has:
// every note's flux over the last few seconds, as the centre it swings
// about and how far it swings, against the lines where the core is
// full. A key switched on at the worst moment starts with its swing
// hanging past full, and is seen to drift back to the middle as its
// note settles; the part past full is what growls. Under the notes,
// the fullest core as one bar.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, flag, foot, TRAIL
} from './kit/kit.js'
import { soundOf, soundPick } from './kit/sound.js'
import { FULL, SPAN, nameOf, pastFull, said, saidShort, stretchesOf } from
  './flux.js'

// What sets the flux: holding one turns the notes purple, since where
// they swing is then what is being touched.
const FLUX = ['fill', 'inrush', 'settle', 'memory', 'touch', 'release']
const VOICES = 8
// Room at the right for each note's name, under the notes for the
// core's bar and its words, and the bar's own height.
const NAMES = 72
const UNDER = 46
const BAR = 14
// How far the glass reaches either way, on the core's own scale.
const REACH = 1.8
// Room at the left for the lines' names.
const LABELS = 56
// How far apart two names must be to stand on lines of their own.
const ROW = 15
// A key switched on nearer the peak than this hardly strikes a sound:
// one let go of here brings Inrush up to where it is heard.
const STRIKES = 50
const WORST = 90

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const range = (n) => Array.from({ length: n }, (_, i) => i)

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const [left, right, top, bottom] = [LABELS, width - NAMES, 18, height - UNDER]
  const middle = (top + bottom) / 2
  const y = (flux) => middle - Math.max(-REACH, Math.min(REACH, flux)) /
    REACH * (bottom - top) / 2
  const trailOf = (prefix) =>
    range(VOICES).map((v) => pen.trail(ui.m[`${prefix}${v + 1}`]))
  const keys = trailOf('key')
  const notes = stretchesOf(keys, trailOf('offset'), trailOf('swing'))
  const readings = Math.max(1, ...keys.map((trail) => trail.length))
  const step = (right - left) / Math.max(1, TRAIL - 1)
  const x = (at) => right - (readings - 1 - at) * step
  const touched = FLUX.includes(pen.touched)
  const ink = touched ? pen.accent : pen.ink
  const font = fontOf()
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // Where the core is full, either way, and the middle dashed.
  ctx.font = `11px ${font}`
  ;[[FULL, 'full'], [0, 'middle'], [-FULL, 'full']].forEach(([flux, text]) => {
    const at = Math.round(y(flux)) + 0.5
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 1
    ctx.setLineDash(flux === 0 ? [3, 5] : [])
    ctx.beginPath()
    ctx.moveTo(left, at)
    ctx.lineTo(right, at)
    ctx.stroke()
    ctx.setLineDash([])
    ctx.fillStyle = pen.soft
    ctx.fillText(text, 0, at + 4)
  })

  const line = (points, flux) => {
    ctx.beginPath()
    points.forEach((point, n) => {
      const [px, py] = [x(point.at), y(flux(point))]
      return n ? ctx.lineTo(px, py) : ctx.moveTo(px, py)
    })
    ctx.stroke()
  }

  // Each note: the edges of its swing thin, its centre heavy, and its
  // swing past full drawn as a column at each reading, with a gap.
  notes.forEach(({ points }) => {
    ctx.strokeStyle = ink
    ctx.globalAlpha = 0.45
    ctx.lineWidth = 1
    line(points, (p) => p.offset + p.swing)
    line(points, (p) => p.offset - p.swing)
    ctx.globalAlpha = 1
    ctx.fillStyle = ink
    const wide = Math.max(1, step - 1)
    points.forEach((p) => {
      if (pastFull(p) <= 0) return
      const edge = p.offset > 0 ? p.offset + p.swing : p.offset - p.swing
      const from = y(Math.sign(edge) * FULL)
      const to = y(edge)
      ctx.globalAlpha = 0.55
      ctx.fillRect(x(p.at) - wide / 2, Math.min(from, to), wide,
        Math.abs(to - from))
    })
    ctx.globalAlpha = 1
    ctx.lineWidth = 2.5
    line(points, (p) => p.offset)
  })

  // The notes sounding now, each marked where its centre stands, and
  // named there; names that would sit on each other share a line.
  const now = notes
    .filter(({ points }) => points[points.length - 1].at === readings - 1)
    .map(({ key, points }) => ({ key, at: y(points[points.length - 1].offset) }))
    .sort((a, b) => a.at - b.at)
  ctx.font = `500 12px ${font}`
  now.forEach(({ at }) => {
    ctx.fillStyle = ink
    ctx.beginPath()
    ctx.arc(right, at, 3.5, 0, Math.PI * 2)
    ctx.fill()
  })
  const rows = now.reduce((rows, note) => {
    const last = rows[rows.length - 1]
    return last && note.at - last[0].at < ROW
      ? [...rows.slice(0, -1), [...last, note]]
      : [...rows, [note]]
  }, [])
  rows.forEach((row) => {
    const names = row.map((note) => nameOf(note.key))
    const text = names.length > 2
      ? `${names[0]} +${names.length - 1}`
      : names.join(' ')
    const at = row.reduce((sum, note) => sum + note.at, 0) / row.length
    ctx.fillStyle = pen.soft
    ctx.fillText(text, right + 10, Math.min(bottom, Math.max(top + 8, at + 4)))
  })
  if (!notes.length) {
    ctx.fillStyle = pen.soft
    ctx.font = `13px ${font}`
    ctx.fillText('Play: each note\'s flux is drawn here, from where it ' +
      'was switched on back to the middle', left + 4, (y(FULL) + y(0)) / 2)
  }

  // The fullest core, as one bar, and how the newest note started.
  const full = Math.min(1, Math.max(0, ui.m.core.value))
  const barTop = height - BAR - 2
  ctx.fillStyle = pen.line
  ctx.beginPath()
  ctx.roundRect(0, barTop, width, BAR, BAR / 2)
  ctx.fill()
  if (full > 0.02) {
    ctx.fillStyle = ink
    ctx.beginPath()
    ctx.roundRect(0, barTop, Math.max(BAR, width * full), BAR, BAR / 2)
    ctx.fill()
  }
  const newest = notes.reduce((most, note) =>
    !most || note.points[0].at > most.points[0].at ? note : most, null)
  ctx.font = `500 12px ${font}`
  const whole = said(full, newest)
  const text = ctx.measureText(whole).width <= width ? whole : saidShort(full)
  ctx.fillStyle = touched ? pen.accent : pen.soft
  ctx.fillText(text, width - ctx.measureText(text).width, barTop - 8)
}

const PRESETS = [
  {
    name: 'Switched on',
    tags: ['Strong'],
    values: {}
  },
  {
    name: 'A long growl',
    tags: ['Slow', 'Strong'],
    values: { inrush: 100, settle: 1500, fill: 55 }
  },
  {
    name: 'Hum, no inrush',
    tags: ['Gentle'],
    values: { inrush: 0, memory: 0 }
  },
  {
    name: 'Full iron, loose plates',
    tags: ['Strong'],
    values: { fill: 100, loose: 70, stack: 1200, stack_decay: 80 }
  },
  {
    name: 'Remembers how it was left',
    tags: ['Slow'],
    values: { inrush: 40, memory: 100, touch: 0, release: 40 }
  },
  {
    name: 'Bright tight stack',
    tags: ['Guitar', 'Bright'],
    values: { stack: 6000, stack_decay: 12, loose: 0, fill: 80 }
  },
  {
    name: 'Gong on the mains',
    tags: ['Slow', 'Strong'],
    values: {
      own: true, inrush: 100, settle: 1200, fill: 50, release: 1200, loose: 10
    },
    holds: 'Gong',
    brings: 'gong'
  },
  {
    name: 'Glasses left humming',
    tags: ['Gentle', 'Bright'],
    values: { own: true, fill: 45, loose: 0, release: 800, ring: 150 },
    holds: 'Glass',
    brings: 'glass'
  },
  {
    name: 'Blocks with a grudge',
    tags: ['Percussion'],
    values: {
      own: true, inrush: 45, memory: 100, touch: 20, release: 60, loose: 0
    },
    holds: 'Wood',
    brings: 'wood'
  },
  {
    name: 'A choir over the substation',
    tags: ['Slow'],
    values: {
      own: true, fill: 70, settle: 900, ring: 300, release: 900, loose: 0
    },
    holds: 'Voice',
    brings: 'voice'
  },
  {
    name: 'Snare with its wires loose',
    tags: ['Percussion', 'Strong'],
    values: {
      own: true, fill: 85, loose: 80, stack: 3500, stack_decay: 40, release: 80
    },
    holds: 'Snare',
    brings: 'snare'
  }
]

const view = (ui, sound) => [
  glass(
    header(ui, { note: 'Every key switches a transformer on' }),
    stage(
      readouts(meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'Every note\'s flux over the last few seconds: the centre ' +
          'it swings about, heavy, and how far it swings, thin, ' +
          `from ${SPAN} under the middle to ${SPAN} over, against the ` +
          'lines where the core is full. What reaches past full is ' +
          'drawn in columns; under the notes the fullest core as a bar'
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Core',
        handles: [ui.p.fill, ui.p.inrush, ui.p.settle, ui.p.memory]
      },
      {
        name: 'Keys',
        handles: [ui.p.touch, ui.p.release, ui.p.output]
      },
      {
        name: 'Plates',
        handles: [ui.p.stack, ui.p.stack_decay, ui.p.loose, ui.p.ring]
      }
    ], {
      render: (handle) => handle === ui.p.output
        ? value(handle, { ui, bipolar: true })
        : value(handle, { ui })
    }),
    foot(ui, flag(ui.p.own, { ui }), soundPick(ui, sound)))
]

// A sound let go of is one to strike, and to be heard struck.
const takes = (ui) => () => [
  [ui.p.own, 1],
  ...ui.p.inrush.plain < STRIKES ? [[ui.p.inrush, WORST]] : []
]

mount((ui) => view(ui, soundOf(ui, { takes: takes(ui) })),
  { presets: PRESETS })
