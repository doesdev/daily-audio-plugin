// The pictures of what the tests alone can tell: the shape a wave is
// bent into, what a low note does to a high one, how bent each pitch is
// at each level, and all that comes out for each pitch that goes in.

import {
  beside, hair, levels, line, pitches, rule, text, within, xs
} from './draw.js'
import {
  FROM_HZ, TO_HZ, acrossOf, clamp, dbSaid, heightSaid, hzAt, hzSaid, nearestOf,
  nth, stepOf, summedDb
} from './read.js'
import { ticks } from './zoom.js'

// Loud is ink and soft is glass, in as many steps as an eye can tell
// apart: each from so many dB up.
const INKS = [0.14, 0.3, 0.5, 0.74, 1]
const BENT = [-80, -65, -50, -35, -20]
const OUT = [-90, -70, -50, -35, -20]

// What each step is, down the right of the picture.
const key = (pen, frame, from, more = []) => {
  const x = frame.right + 12
  const inks = from.map((db, i) => [`${db} dB`, pen.ink, INKS[i]])
  ;[...inks.toReversed(), ...more].forEach(([words, ink, alpha], i) => {
    const y = frame.top + i * 20
    pen.ctx.globalAlpha = alpha
    pen.ctx.fillStyle = ink
    pen.ctx.fillRect(x, y, 11, 11)
    pen.ctx.globalAlpha = 1
    text(pen, words, x + 17, y + 10)
  })
}

const waits = (pen, frame, words) => text(pen, words,
  (frame.left + frame.right) / 2, (frame.top + frame.bottom) / 2,
  { align: 'center', ink: pen.soft, size: 13 })
// For what only a copy that nobody hears is asked.
const waitsFor = (pen, frame, silent) => waits(pen, frame,
  silent ? 'Reading it' : 'Only tests that nobody hears read it')

// ---- the shape of a wave

export const shape = (pen, { test, held, note, at }) => {
  const all = test?.shapes ?? []
  const one = all[note]
  const side = Math.min(pen.height - 28, pen.width * 0.5)
  const frame = { left: 52, right: 52 + side, top: 6, bottom: 6 + side }
  const beyond = {
    left: frame.right + 46,
    right: pen.width - 6,
    top: 6,
    bottom: frame.bottom
  }
  if (!one) return waits(pen, { ...frame, right: pen.width }, 'Reading it')
  const { amp } = one
  const out = one.out.map((share) => share * amp)
  const sine = (i, count) => amp * Math.sin(i / count * 2 * Math.PI)
  const tall = Math.max(amp, ...out.map(Math.abs)) * 1.04
  const wide = amp * 1.04
  const box = pen.look(frame, 'shape', 'shape up')
  const put = (v, most, from, to) =>
    (from + to) / 2 + v / most * (to - from) / 2
  const x = (v) => put(v, wide, box.left, box.right)
  const y = (v) => put(v, tall, box.bottom, box.top)
  const seen = (most, from, to, lo, hi) => [lo, hi]
    .map((at) => ((at - from) / (to - from) * 2 - 1) * most)
  ticks(...seen(tall, box.bottom, box.top, frame.bottom, frame.top), 7)
    .forEach((v) => {
      rule(pen, [frame.left, y(v)], [frame.right, y(v)],
        v ? pen.line : pen.soft)
      text(pen, `${v}`, frame.left - 6,
        clamp(y(v) + 4, frame.top + 9, frame.bottom), { align: 'right' })
    })
  ticks(...seen(wide, box.left, box.right, frame.left, frame.right), 7)
    .forEach((v) => {
      rule(pen, [x(v), frame.top], [x(v), frame.bottom],
        v ? pen.line : pen.soft)
      text(pen, `${v}`, clamp(x(v), frame.left + 10, frame.right - 10),
        frame.bottom + 15, { align: 'center' })
    })
  text(pen, 'Out', frame.left + 8, frame.top + 14)
  text(pen, 'In', frame.right - 8, frame.bottom - 8, { align: 'right' })
  const around = (values, count) => [...values, values[0]].map((v, i) =>
    [x(sine(i, count)), y(v)])
  within(pen, frame, () => {
    // Nothing done to it is this line.
    line(pen, [[x(-tall), y(-tall)], [x(tall), y(tall)]],
      { ink: pen.soft, wide: 1 })
    const kept = held?.test?.shapes?.[note]
    if (kept) {
      line(pen, around(kept.out.map((share) => share * amp), kept.out.length),
        { ink: pen.soft, dash: [5, 5], wide: 1.5 })
    }
    line(pen, around(out, out.length), { wide: 2.25 })
  })

  // And the same turn of it as time goes by.
  const turn = pen.look({ ...beyond, bottom: frame.bottom - 26 },
    'turn', 'turn up')
  const t = xs(turn, out.length + 1)
  const v = (of) => put(of, tall, turn.bottom, turn.top)
  within(pen, turn.frame, () => {
    rule(pen, [beyond.left, v(0)], [beyond.right, v(0)])
    line(pen, [...out, 0].map((_, i) => [t(i), v(sine(i, out.length))]),
      { ink: pen.soft, dash: [4, 4], wide: 1.25 })
    line(pen, [...out, out[0]].map((of, i) => [t(i), v(of)]), { wide: 1.75 })
  })
  const turned = Math.abs(one.turned) > 90
    ? one.turned - 180 * Math.sign(one.turned)
    : one.turned
  const said = [
    'One turn of it, in dashed, out solid',
    [Math.abs(one.turned) > 90 ? 'Upside down.' : '',
      Math.abs(turned) >= 1
        ? `The note is turned ${Math.round(turned)} degrees, taken out here.`
        : ''].filter(Boolean).join(' ')
  ]
  said.forEach((words, i) =>
    text(pen, words, beyond.left, frame.bottom - 5 + i * 18))
  hair(pen, box, at, (across) => {
    const went = (across * 2 - 1) * wide
    if (Math.abs(went) > amp) return ''
    const i = nearestOf(out.map((_, i) => sine(i, out.length)), went)
    return `${heightSaid(went)} in, ${heightSaid(out[i])} out`
  })
}

// ---- two notes

const [DOWN, SIDES] = [-100, 10]

export const pair = (pen, { test, held, at }) => {
  const two = test?.pair
  const frame = {
    left: 52, right: pen.width - 6, top: 6, bottom: pen.height * 0.62
  }
  if (!two) return waits(pen, { ...frame, bottom: pen.height }, 'Reading it')
  const box = pen.look(frame, 'pair', 'pair up')
  const y = levels(pen, box, [DOWN, 4], [-80, -60, -40, -20, 0],
    (db) => `${+db.toFixed(1)} dB`)
  const wide = (box.right - box.left) / (2 * SIDES + 1)
  const from = (n) => box.left + (n + SIDES) * wide
  const levelOf = (sides, n) => n
    ? sides[n < 0 ? n + SIDES : n + SIDES - 1]
    : 0
  const all = Array.from({ length: 2 * SIDES + 1 }, (_, i) => i - SIDES)
  within(pen, frame, () => all.forEach((n) => {
    const top = Math.min(y(DOWN), y(levelOf(two.sides, n)))
    // What was played is dim: what was not is what there is to see.
    pen.ctx.fillStyle = n ? pen.ink : pen.soft
    pen.ctx.fillRect(from(n) + wide * 0.2, top, wide * 0.6, y(DOWN) - top)
    const kept = held?.test?.pair
    if (!kept || !n) return
    const was = y(levelOf(kept.sides, n))
    line(pen, [[from(n) + 2, was], [from(n) + wide - 2, was]],
      { ink: pen.soft, dash: [4, 4], wide: 1.5 })
  }))
  const step = Math.round(two.low_hz)
  all.forEach((n) => {
    const x = from(n) + wide / 2
    const every = box.closerAcross ? 1 : 2
    if (n % every || x < frame.left + 8 || x > frame.right - 8) return
    text(pen, n
      ? `${n > 0 ? '+' : ''}${n * step}`
      : hzSaid(two.high_hz), x, frame.bottom + 15,
    { align: 'center', ink: n ? pen.soft : pen.ink })
  })
  const moved = test.pair_db
  text(pen, moved > -90
    ? `The pitches it is moved to are ${Math.round(-moved)} dB under it`
    : 'The high note is left as it was', frame.left + 10, frame.top + 18,
  { ink: pen.ink, size: 14, weight: 500 })

  // And all of what comes out of the two.
  const low = pen.look({
    ...frame, top: frame.bottom + 40, bottom: pen.height - 20
  }, 'pitch', null)
  pitches(pen, low)
  text(pen, 'All of it', low.frame.left - 6, low.frame.top + 10,
    { align: 'right' })
  const each = (low.right - low.left) / two.heard.length
  within(pen, low.frame, () => {
    pen.ctx.fillStyle = pen.ink
    two.heard.forEach((db, k) => {
      const high = clamp((db - DOWN) / -DOWN, 0, 1) * (low.bottom - low.top)
      if (high > 0) {
        pen.ctx.fillRect(low.left + k * each, low.bottom - high,
          Math.max(1, each - 0.75), high)
      }
    })
  })
  if (at && at.y > low.frame.top - 10) {
    hair(pen, low, at, (across) => {
      const k = Math.round(clamp(across, 0, 1) * (two.heard.length - 1))
      return `${hzSaid(hzAt(across))}: ${dbSaid(two.heard[k], 0)}`
    })
    return
  }
  hair(pen, box, at, (across) => {
    const n = Math.floor(across * (2 * SIDES + 1)) - SIDES
    if (n < -SIDES || n > SIDES) return ''
    return n
      ? `${hzSaid(two.high_hz)} ${n > 0 ? '+' : '-'} ` +
        `${Math.abs(n * step)} Hz: ` +
        dbSaid(levelOf(two.sides, n), 0)
      : 'The high note, as it was played'
  })
}

// ---- every pitch at every level

// A block of a picture that is all blocks, with a gap round it.
const block = (pen, [x0, x1], [y0, y1], step, ink) => {
  if (step < 0) return
  pen.ctx.globalAlpha = INKS[step]
  pen.ctx.fillStyle = ink
  pen.ctx.fillRect(x0 + 0.5, y0 + 0.5, Math.max(1, x1 - x0 - 1),
    Math.max(1, y1 - y0 - 1))
  pen.ctx.globalAlpha = 1
}

export const map = (pen, { deep, only, silent, at }) => {
  const rows = deep?.map ?? []
  const frame = {
    left: 62, right: pen.width - 84, top: 6, bottom: pen.height - 22
  }
  if (!rows.length) {
    waitsFor(pen, frame, silent)
    return
  }
  const box = pen.look(frame, 'pitch', 'map')
  const [low, by, count] = [-60, 6, 11]
  const tall = (box.bottom - box.top) / count
  const levelAt = (db) => box.bottom - (db - low) / by * tall
  const ofRow = ({ harmonics }) => only === null
    ? harmonics[0].map((_, k) => summedDb(harmonics.map((h) => h[k])))
    : harmonics[only]
  const read = rows.map((row) => ({ db: row.level_db, line: ofRow(row) }))
  within(pen, frame, () => read.forEach(({ db, line: across }) => {
    const wide = (box.right - box.left) / across.length
    across.forEach((v, k) => block(pen,
      [box.left + k * wide, box.left + (k + 1) * wide],
      [levelAt(db) - tall, levelAt(db)], stepOf(v, BENT), pen.ink))
  }))
  pitches(pen, box)
  read.forEach(({ db }) => {
    const y = levelAt(db) - tall / 2 + 4
    if (y < frame.top + 6 || y > frame.bottom) return
    text(pen, `${db} dB in`, frame.left - 6, y, { align: 'right' })
  })
  key(pen, frame, BENT)
  if (!at || at.x < frame.left || at.x > frame.right) return
  const k = Math.floor((at.x - box.left) / (box.right - box.left) *
    read[0].line.length)
  const on = low + by * Math.floor((box.bottom - at.y) / tall)
  const row = read.find(({ db }) => db === on)
  const db = row?.line[k]
  if (db === undefined) return
  const hz = hzAt((k + 0.5) / row.line.length)
  beside(pen, frame, at, `${hzSaid(hz)} at ${on} dB: ${
    db > -110 ? dbSaid(db, 0) : 'nothing added'}`)
}

// ---- all that comes out

export const scan = (pen, { deep, silent, at }) => {
  const notes = deep?.scan ?? []
  const frame = {
    left: 62, right: pen.width - 102, top: 6, bottom: pen.height - 22
  }
  if (!notes.length) {
    waitsFor(pen, frame, silent)
    return
  }
  const box = pen.look(frame, 'pitch', 'scan')
  const x = (hz) => box.left + acrossOf(hz) * (box.right - box.left)
  const y = (hz) => box.bottom - acrossOf(hz) * (box.bottom - box.top)
  const rows = notes[0].out.length
  const tall = (box.bottom - box.top) / rows
  const ends = notes.map(({ hz }, i) => [
    i ? x(Math.sqrt(hz * notes[i - 1].hz)) : x(hz) - 4,
    i < notes.length - 1 ? x(Math.sqrt(hz * notes[i + 1].hz)) : x(hz) + 4
  ])
  within(pen, frame, () => notes.forEach((note, i) => {
    const folds = new Map(note.folded)
    note.out.forEach((db, row) => {
      // A fold beside the note itself is hidden by it.
      const fold = folds.get(row) ?? -200
      const hot = fold > OUT[1] && fold > db - 3
      block(pen, ends[i],
        [box.bottom - (row + 1) * tall, box.bottom - row * tall],
        stepOf(db, OUT), hot ? pen.hot : pen.ink)
    })
  }))
  pitches(pen, box)
  const seen = [frame.bottom, frame.top].map((at) =>
    FROM_HZ * (TO_HZ / FROM_HZ) ** ((box.bottom - at) / (box.bottom - box.top)))
  const marks = box.closerUp && seen[1] / seen[0] < 3
    ? ticks(...seen, 6)
    : [50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000]
  marks.forEach((hz) => {
    if (y(hz) > frame.bottom - 4 || y(hz) < frame.top - 1) return
    rule(pen, [frame.left, y(hz)], [frame.right, y(hz)])
    text(pen, hz >= 1000 ? `${+(hz / 1000).toFixed(2)} kHz` : `${hz} Hz`,
      frame.left - 6, Math.max(y(hz) + 4, frame.top + 9), { align: 'right' })
  })
  text(pen, 'Comes out', frame.left + 8, frame.top + 14)
  text(pen, 'Goes in', frame.right - 8, frame.bottom - 8, { align: 'right' })
  key(pen, frame, OUT, [['Folded', pen.hot, 1]])
  if (!at || at.x < frame.left || at.x > frame.right) return
  const note = notes[nearestOf(notes.map(({ hz }) => x(hz)), at.x)]
  const row = Math.floor((box.bottom - at.y) / tall)
  const db = note.out[row]
  if (db === undefined) return
  const folded = note.folded.some(([where]) => where === row)
  const out = FROM_HZ * (TO_HZ / FROM_HZ) ** ((row + 0.5) / rows)
  const times = Math.round(out / note.hz)
  const near = Math.abs(out / note.hz / Math.max(1, times) - 1) < 0.04
  const what = folded
    ? ', folded back'
    : near && times > 1 && times < 8 && db > OUT[0]
      ? `, its ${nth(times - 2)}`
      : ''
  beside(pen, frame, at, `${hzSaid(note.hz)} in, ${hzSaid(out)} out: ${
    db > -120 ? dbSaid(db, 0) : 'nothing'}${what}`)
}
