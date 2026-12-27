// Wound Bells' editor. The glass shows what only this instrument has:
// every note that rings, over the last few seconds, as a line at how
// far it stands off its key, heavier the louder it rings. A hard note
// starts high and settles onto its key; a loud note lifts every other
// line with it, since all of them are on one core, and they come down
// together. Under them, the core as one bar.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, foot, TRAIL, COIL_BELL
} from './kit/kit.js'
import { soundOf, soundOr, soundPick } from './kit/sound.js'
import {
  FLATTEST, SHARPEST, heightOf, nameOf, said, saidShort, stretchesOf
} from './wound.js'

// What fills the core: holding one turns the notes purple, since how
// they bend is then what is being touched.
const CORE = ['coil_drive', 'coil_size', 'coil_iron', 'coil_share']
const VOICES = 8
// Room at the right for each note's name, under the notes for the
// core's bar and its words, and the bar's own height.
const NAMES = 74
const UNDER = 46
const BAR = 14
// The bends marked across the glass, in cents, and what each is.
const MARKS = [[0, 'on its key'], [100, '+1 semitone'], [1200, '+1 octave']]

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const range = (n) => Array.from({ length: n }, (_, i) => i)

// How far apart two names must be to stand on lines of their own.
const ROW = 15

// The notes ringing now in groups whose names would sit on each
// other, top of the glass first.
const groupedOf = (notes, y, row) => notes
  .slice()
  .sort((a, b) => y(a.cents) - y(b.cents))
  .reduce((groups, note) => {
    const last = groups[groups.length - 1]
    return last && y(note.cents) - y(last[0].cents) < row
      ? [...groups.slice(0, -1), [...last, note]]
      : [...groups, [note]]
  }, [])

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const [left, right, top, bottom] = [0, width - NAMES, 24, height - UNDER]
  const y = (cents) => bottom - heightOf(cents) * (bottom - top)
  const trailOf = (prefix) =>
    range(VOICES).map((v) => pen.trail(ui.m[`${prefix}${v + 1}`]))
  const keys = trailOf('key')
  const stretches = stretchesOf(keys, trailOf('bend'), trailOf('ring'))
  const readings = Math.max(1, ...keys.map((trail) => trail.length))
  const step = (right - left) / Math.max(1, TRAIL - 1)
  const x = (at) => right - (readings - 1 - at) * step
  const ink = CORE.includes(pen.touched) ? pen.accent : pen.ink
  const font = fontOf()
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // The bends marked, the key itself dashed.
  ctx.font = `11px ${font}`
  MARKS.forEach(([cents, text]) => {
    const at = Math.round(y(cents)) + 0.5
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 1
    ctx.setLineDash(cents === 0 ? [3, 5] : [])
    ctx.beginPath()
    ctx.moveTo(left, at)
    ctx.lineTo(right, at)
    ctx.stroke()
    ctx.setLineDash([])
    ctx.fillStyle = pen.soft
    ctx.fillText(text, left + 4, at - 5)
  })

  // Each note where it has rung, heavier the louder.
  stretches.forEach(({ points }) => {
    ctx.strokeStyle = ink
    points.slice(1).forEach((point, n) => {
      const was = points[n]
      ctx.globalAlpha = 0.3 + 0.7 * point.ring
      ctx.lineWidth = 1 + 2.5 * point.ring
      ctx.beginPath()
      ctx.moveTo(x(was.at), y(was.cents))
      ctx.lineTo(x(point.at), y(point.cents))
      ctx.stroke()
    })
    ctx.globalAlpha = 1
  })

  // The notes ringing now, each named where it stands.
  const now = stretches
    .filter(({ points }) => points[points.length - 1].at === readings - 1)
    .map(({ key, points }) => ({ key, ...points[points.length - 1] }))
  ctx.font = `500 12px ${font}`
  now.forEach((note) => {
    ctx.fillStyle = ink
    ctx.beginPath()
    ctx.arc(right, y(note.cents), 2 + 2.5 * note.ring, 0, Math.PI * 2)
    ctx.fill()
  })
  // Names that would sit on each other are said on one line, the
  // sharpest first, as many as fit.
  const fits = (names) => ctx.measureText(names).width <= NAMES - 12
  groupedOf(now, y, ROW).forEach((group) => {
    const names = group.map((note) => nameOf(note.key))
    const text = names.reduceRight((said, _, n) => {
      if (said) return said
      const shown = names.slice(0, n + 1).join(' ')
      const more = names.length - n - 1
      const whole = more ? `${shown} +${more}` : shown
      return fits(whole) || n === 0 ? whole : null
    }, null)
    const at = group.reduce((sum, note) => sum + y(note.cents), 0) /
      group.length
    ctx.fillStyle = pen.soft
    ctx.fillText(text, right + 10, Math.min(bottom - 2, Math.max(top + 10,
      at + 4)))
  })
  if (!now.length && !stretches.length) {
    ctx.fillStyle = pen.soft
    ctx.font = `13px ${font}`
    ctx.fillText('Play: each note is drawn here, bending as the core fills',
      left + 4, (top + y(100)) / 2)
  }

  // The core, as one bar, and what it has done in words.
  const full = Math.min(1, Math.max(0, ui.m.core.value))
  const barTop = height - BAR - 2
  ctx.fillStyle = pen.line
  ctx.beginPath()
  ctx.roundRect(left, barTop, width, BAR, BAR / 2)
  ctx.fill()
  if (full > 0.02) {
    ctx.fillStyle = ink
    ctx.beginPath()
    ctx.roundRect(left, barTop, Math.max(BAR, width * full), BAR, BAR / 2)
    ctx.fill()
  }
  const furthest = now.reduce((most, note) =>
    !most || Math.abs(note.cents) > Math.abs(most.cents) ? note : most, null)
  ctx.font = `500 12px ${font}`
  const whole = said(full, furthest)
  const text = ctx.measureText(whole).width <= width
    ? whole
    : saidShort(full)
  ctx.fillStyle = CORE.includes(pen.touched) ? pen.accent : pen.soft
  ctx.fillText(text, width - ctx.measureText(text).width, barTop - 8)
}

const PRESETS = [
  {
    name: 'Bars that lean together',
    tags: ['Bass'],
    values: {}
  },
  {
    name: 'Bells pulled by the bass',
    tags: ['Bass', 'Follows'],
    values: { body: 'Bell', coil_drive: 35, ring: 6, mallet: 0.8 }
  },
  {
    name: 'Toms that drop',
    tags: ['Drums'],
    values: {
      body: 'Drum', coil_drive: 45, ring: 0.8, mallet: 3, release: 0.3
    }
  },
  {
    name: 'Each on its own core',
    tags: ['Clean'],
    values: { body: 'Plain', coil_share: 0, coil_drive: 35, ring: 3 }
  },
  {
    name: 'Steel, a dip then a rise',
    tags: ['Strong'],
    values: { coil_iron: 60, coil_drive: 40, ring: 2.5 }
  },
  {
    name: 'Still: no bend at all',
    tags: ['Clean'],
    values: { coil_drive: 0 }
  },
  {
    name: 'Gong that leans on the chord',
    tags: ['Large', 'Follows'],
    values: { own: true, coil_drive: 35, ring: 8, release: 1.2 },
    holds: 'Gong',
    brings: 'gong'
  },
  {
    name: 'Glasses in one hand',
    tags: ['Bright', 'Keys'],
    values: { own: true, coil_drive: 30, ring: 5, mallet: 0.8 },
    holds: 'Glass',
    brings: 'glass'
  },
  {
    name: 'Blocks that yelp',
    tags: ['Drums'],
    values: {
      own: true, coil_drive: 50, ring: 0.9, mallet: 0.6, release: 0.3
    },
    holds: 'Wood',
    brings: 'wood'
  },
  {
    name: 'A choir pulled sharp',
    tags: ['Voice', 'Follows'],
    values: { own: true, coil_drive: 40, ring: 6, mallet: 2, release: 0.8 },
    holds: 'Voice',
    brings: 'voice'
  },
  {
    name: 'Strings over a full core',
    tags: ['Keys'],
    values: { own: true, coil_drive: 35, ring: 4, coil_iron: 30 },
    holds: 'String',
    brings: 'string'
  }
]

// The coil's window draws one key's own coil, A below middle C, with
// the lift it is heard by (src/lib.rs, `LIFT_DB`). A struck coil rings
// far narrower than this, a spike no wider than a line at the window's
// size; it is drawn as wide as a voice so how far it moves up as the
// core fills can be seen, which is what the window is for.
const A3 = 220
const LIFT_DB = 12
const DRAWN_Q = 6
const coilOf = () => () =>
  ({ shape: COIL_BELL, hz: A3, gain: LIFT_DB, q: DRAWN_Q })

const view = (ui, sound) => [
  glass(
    header(ui, { note: 'Struck coils that bend each other' }),
    stage(
      readouts(meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'Every note that rings, over the last few seconds, at how ' +
          `far it stands off its key, from ${FLATTEST} cents to ` +
          `${SHARPEST / 100} semitones sharp, heavier the louder it ` +
          'rings. A loud note lifts them all; under them the core as ' +
          'one bar'
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Strike',
        handles: [ui.p.ring, ui.p.mallet, ui.p.release, ui.p.output]
      },
      {
        name: 'Core',
        handles: [ui.p.coil_drive, ui.p.coil_share]
      }
    ], {
      render: (handle) => handle === ui.p.output
        ? value(handle, { ui, bipolar: true })
        : value(handle, { ui })
    }),
    foot(ui, ...soundOr(ui, sound, ui.p.body, ui.p.own),
      soundPick(ui, sound)))
]

mount((ui) => {
  ui.coilBand = coilOf(ui)
  // A sound let go of is one to strike.
  return view(ui, soundOf(ui, { takes: () => [[ui.p.own, 1]] }))
}, { presets: PRESETS })
