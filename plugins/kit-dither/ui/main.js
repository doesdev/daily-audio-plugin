// Kit Dither's editor. The glass shows the two things a dither is
// about. At the top, the words: how many bits what comes in uses and
// how many go out, a cell to a bit, so a file that is not what was
// asked for, or a sound that was cut down before it got here, is seen.
// Under them, the hiss against what the ear can hear: what can just be
// heard, dim, the hiss as it would be flat, dashed, and the hiss as it
// is shaped, solid, with a loud room's level taken for full scale.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, values,
  menu, choice, foot
} from './kit/kit.js'
import { fontOf, wordsAt } from './kit/limit.js'
import {
  PLAYED_AT, SHAPES, already, bitsOf, bitsSaid, hearingDb, hissDb, nearSaid,
  nearest, tapsFor
} from './hiss.js'

// `kit::dither_bits`: the word length of each choice.
const LENGTHS = [null, 24, 22, 20, 18, 16]
// Cells in a row of bits: the longest word a file has.
const CELLS = 24
// What the picture of the hiss runs across, in Hz, and up, in dB as
// heard in the room.
const [FROM, TO] = [100, 20000]
const [LOW, HIGH] = [-104, 45]
// News on the glass, which is dark in both themes.
const NEWS = '#F2C94B'

// The shape's filter is worked out once for each rate it is asked at.
const worked = new Map()
const tapsAt = (rate, shape) => {
  const key = `${rate} ${shape}`
  if (!worked.has(key)) worked.set(key, tapsFor(rate, shape))
  return worked.get(key)
}

// One word: a cell a bit, those it uses filled.
const cells = (pen, name, bits, y, { left, right, news }) => {
  const { ctx } = pen
  wordsAt(pen, name, 0, y + 11, { weight: 500, color: pen.ink })
  const wide = (right - left) / CELLS
  Array.from({ length: CELLS }).forEach((_, i) => {
    ctx.fillStyle = i < bits ? pen.ink : pen.line
    ctx.fillRect(left + i * wide, y, wide - 3, 14)
  })
  wordsAt(pen, bitsSaid(bits), right + 12, y + 11,
    { color: news ? NEWS : pen.soft })
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const bits = LENGTHS[Math.round(ui.p.dither.plain)]
  const shape = Math.round(ui.p.dither_shape.plain)
  const rate = pen.signal?.rate || 48000
  const came = bitsOf(ui.m.bits_in.value)
  const twice = already(came, bits)
  const row = { left: 34, right: width - 104 }
  ctx.textBaseline = 'alphabetic'
  cells(pen, 'In', came, 2, { ...row, news: twice })
  cells(pen, 'Out', bitsOf(ui.m.bits_out.value), 24, row)
  if (twice) {
    wordsAt(pen, `Cut to ${came} bits before it got here. Dither once, ` +
      'last of all', row.left, 54, { color: NEWS })
  }

  // The hiss against what can be heard.
  const [top, base] = [84, height - 18]
  const x = (hz) => width * Math.log(hz / FROM) / Math.log(TO / FROM)
  const y = (db) => {
    return base - (db - LOW) / (HIGH - LOW) * (base - top)
  }
  const pitches = Array.from({ length: 160 }, (_, i) =>
    FROM * (TO / FROM) ** (i / 159)).filter((hz) => hz < rate / 2)
  // What is off the top or the foot of the picture is not drawn.
  const line = (of, color, wide, dash = []) => {
    ctx.strokeStyle = color
    ctx.lineWidth = wide
    ctx.lineJoin = 'round'
    ctx.setLineDash(dash)
    ctx.beginPath()
    let drawing = false
    pitches.forEach((hz) => {
      const db = of(hz)
      const shown = db >= LOW && db <= HIGH
      if (shown && drawing) ctx.lineTo(x(hz), y(db))
      else if (shown) ctx.moveTo(x(hz), y(db))
      drawing = shown
    })
    ctx.stroke()
    ctx.setLineDash([])
  }
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ;[100, 1000, 10000].forEach((hz) => {
    ctx.beginPath()
    ctx.moveTo(Math.round(x(hz)) + 0.5, top)
    ctx.lineTo(Math.round(x(hz)) + 0.5, base)
    ctx.stroke()
    wordsAt(pen, hz < 1000 ? `${hz} Hz` : `${hz / 1000} kHz`, x(hz) + 5,
      height - 4, { size: 11 })
  })
  ctx.beginPath()
  ctx.moveTo(0, Math.round(base) + 0.5)
  ctx.lineTo(width, Math.round(base) + 0.5)
  ctx.stroke()

  line(hearingDb, pen.soft, 3)
  const named = 220
  wordsAt(pen, 'What can just be heard', x(named), y(hearingDb(named)) - 8,
    { size: 11 })
  const heardAt = (taps) => (hz) => hissDb(bits, taps, rate, hz) + PLAYED_AT
  const title = bits === null
    ? 'Nothing is rounded and nothing is put on'
    : `${bits} bits, ${SHAPES[shape].toLowerCase()} hiss`
  const after = wordsAt(pen, title, 0, 74, { weight: 500, color: pen.ink })
  if (bits === null) return
  const taps = tapsAt(rate, shape)
  if (shape > 0) line(heardAt([]), pen.soft, 1, [3, 3])
  line(heardAt(taps), pen.ink, 2)
  wordsAt(pen, 'The hiss', x(named), y(heardAt(taps)(named)) + 15,
    { size: 11, color: pen.ink })
  const said = nearSaid(nearest(bits, taps, rate))
  ctx.font = `400 12px ${fontOf()}`
  if (ctx.measureText(said).width <= width - after - 20) {
    wordsAt(pen, said, width, 74, { right: true })
  }
  wordsAt(pen, `Full scale played at ${PLAYED_AT} dB`, x(10000) - 8,
    height - 4, { size: 11, right: true })
}

const PRESETS = [
  {
    name: 'A 24 bit file',
    tags: ['Master'],
    values: { dither: '24 bits' }
  },
  {
    name: 'A 16 bit file',
    tags: ['Master'],
    values: { dither: '16 bits' }
  },
  {
    name: 'A 16 bit file, to be worked on again',
    tags: ['Working'],
    values: { dither: '16 bits', dither_shape: 'Flat' }
  },
  {
    name: 'Hear what 16 bits adds',
    tags: ['Listening'],
    values: { dither: '16 bits', hear: 'Hiss' }
  }
]

mount((ui) => [
  glass(
    header(ui, { note: 'The kit\'s dither, alone' }),
    stage(
      readouts(
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'How many bits come in and how many go out, a cell to a ' +
          'bit; and under them the hiss the dither puts on at each pitch, ' +
          'solid, against what the ear can just hear, dim, and against ' +
          'the same hiss left flat, dashed'
      }))),
  sheet(
    values(
      menu(ui.p.dither, { ui }),
      menu(ui.p.dither_shape, { ui })),
    foot(ui, choice(ui.p.hear, { ui })))
], { presets: PRESETS })
