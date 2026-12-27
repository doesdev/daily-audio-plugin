// The pictures of Kit Introspect. One way of drawing in all of them:
// what comes out, and what is done, is solid ink; what went in, and
// what is only held to compare with, is dashed or dim.

import {
  FROM_HZ, TO_HZ, acrossOf, alike, allHarmonics, clamp, dbSaid, hzAt, hzSaid,
  msSaid, nth, pointAt, reachOf, shareSaid, steps, summedDb
} from './read.js'
import { pitchTicks, ticks } from './zoom.js'

export const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

export const text = (pen, words, x, y, opts = {}) => {
  const { ctx } = pen
  ctx.font = `${opts.weight ?? 400} ${opts.size ?? 11}px ${fontOf()}`
  ctx.fillStyle = opts.ink ?? pen.soft
  ctx.textAlign = opts.align ?? 'left'
  ctx.fillText(words, x, y)
  ctx.textAlign = 'left'
}

export const rule = (pen, [x0, y0], [x1, y1], ink = pen.line) => {
  const { ctx } = pen
  ctx.strokeStyle = ink
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(x0, y0)
  ctx.lineTo(x1, y1)
  ctx.stroke()
}

// A line through `points`, broken where one is null.
export const line = (pen, points, opts = {}) => {
  const { ctx } = pen
  ctx.save()
  ctx.strokeStyle = opts.ink ?? pen.ink
  ctx.lineWidth = opts.wide ?? 2
  ctx.lineJoin = 'round'
  ctx.setLineDash(opts.dash ?? [])
  ctx.beginPath()
  points.reduce((on, point) => {
    if (!point) return false
    ctx[on ? 'lineTo' : 'moveTo'](...point)
    return true
  }, false)
  ctx.stroke()
  ctx.restore()
}

export const within = (pen, { left, top, right, bottom }, draw) => {
  pen.ctx.save()
  pen.ctx.beginPath()
  pen.ctx.rect(left, top, right - left, bottom - top)
  pen.ctx.clip()
  draw()
  pen.ctx.restore()
}

// `box` is all of a picture and `box.frame` what is seen of it
// (`zoom.js`): lines run from edge to edge of the frame, and only what
// is in it is written beside it.
const seenOf = ({ left, right, top, bottom, frame }) => ({
  across: [(frame.left - left) / (right - left),
    (frame.right - left) / (right - left)],
  up: [(bottom - frame.bottom) / (bottom - top),
    (bottom - frame.top) / (bottom - top)]
})

// Where a pitch may lie past the ends of what is drawn.
const hzFar = (across) => FROM_HZ * (TO_HZ / FROM_HZ) ** across

export const pitches = (pen, box, labels = true) => {
  const [from, to] = seenOf(box).across.map(hzFar)
  const { frame } = box
  const all = box.closerAcross
    ? pitchTicks(from, to)
    : pitchTicks(30, 15000)
  all.forEach((hz) => {
    const x = box.left + acrossOf(hz) * (box.right - box.left)
    if (x < frame.left - 0.5 || x > frame.right + 0.5) return
    rule(pen, [x, frame.top], [x, frame.bottom])
    if (labels) {
      const words = hz >= 1000
        ? `${+(hz / 1000).toFixed(3)} kHz`
        : `${+hz.toFixed(1)} Hz`
      text(pen, words,
        clamp(x, frame.left + 14, frame.right - 14), frame.bottom + 15,
        { align: 'center' })
    }
  })
}

// Levels up the side: `ends` are what the foot and the head of the
// whole picture stand for, and `marks` what is written while all of it
// is seen.
export const levels = (pen, box, ends, marks, said, strong = null) => {
  const { frame } = box
  const at = (share) => ends[0] + share * (ends[1] - ends[0])
  const [lo, hi] = seenOf(box).up.map(at)
  const y = (v) => box.bottom -
    (v - ends[0]) / (ends[1] - ends[0]) * (box.bottom - box.top)
  ;(box.closerUp ? ticks(lo, hi) : marks).forEach((v) => {
    rule(pen, [frame.left, y(v)], [frame.right, y(v)],
      v === strong ? pen.soft : pen.line)
    text(pen, said(v, hi - lo), frame.left - 6,
      clamp(y(v) + 4, frame.top + 9, frame.bottom), { align: 'right' })
  })
  return y
}

// As many places as a scale so wide needs.
const dbMark = (db, wide) => dbSaid(db, wide > 6.1 ? 0 : wide > 0.6 ? 1 : 2)

export const xs = (box, count) => (k) =>
  box.left + k / (count - 1) * (box.right - box.left)

// Which of the lines the pointer is at, and where: a hair down the
// picture, and the reading in words beside it.
export const hair = (pen, box, at, says) => {
  const { frame } = box
  if (!at || at.x < frame.left || at.x > frame.right) return
  rule(pen, [at.x, frame.top], [at.x, frame.bottom], pen.soft)
  const up = (box.bottom - at.y) / (box.bottom - box.top)
  const words = says((at.x - box.left) / (box.right - box.left), up)
  if (words) beside(pen, frame, at, words)
}

// Words by the pointer, on the glass and so over whatever is drawn.
export const beside = (pen, frame, at, words) => {
  pen.ctx.font = `500 12px ${fontOf()}`
  const wide = pen.ctx.measureText(words).width
  const x = at.x + 10 + wide > frame.right ? at.x - 10 - wide : at.x + 10
  pen.ctx.fillStyle = pen.glass
  pen.ctx.globalAlpha = 0.85
  pen.ctx.fillRect(x - 4, frame.top + 2, wide + 8, 17)
  pen.ctx.globalAlpha = 1
  text(pen, words, x, frame.top + 14, { ink: pen.ink, size: 12, weight: 500 })
}

// ---- tone

const FAN_INK = [0.28, 0.42, 0.58, 0.78, 1]

// How sure a reading must be to be drawn as one.
const SURE = 0.55

const under = (pen, box, { way, music, test }) => {
  const mid = (box.top + box.bottom) / 2
  const { frame } = box
  if (way === 'added') {
    const added = music
      ? steps(music[0].added.map((db, k) =>
        Math.max(db, music[1].added[k])), 60)
      : test && steps(allHarmonics(test.swept[0].harmonics), 60)
    text(pen, music ? 'Added' : 'Harmonics', 0, box.top + 10)
    if (!added) return
    const wide = (box.right - box.left) / added.length
    pen.ctx.fillStyle = pen.soft
    within(pen, frame, () => added.forEach((db, k) => {
      const tall = clamp((db + 100) / 100, 0, 1) * (box.bottom - box.top)
      pen.ctx.fillRect(box.left + k * wide + 1, box.bottom - tall,
        Math.max(1, wide - 2), tall)
    }))
    return
  }
  const late = way === 'delay'
  text(pen, late ? 'Delay' : 'Phase', 0, box.top + 10)
  rule(pen, [frame.left, mid], [frame.right, mid])
  const heard = () => music.map((half) => half.phase.map((deg, k) =>
    half.sure[k] > SURE ? deg : null))
  const swept = () => (test?.swept ?? []).map((side) =>
    late ? side.delay_ms : side.phase)
  const lines = music ? (late ? [] : heard()) : swept()
  if (!lines.length) {
    if (late) text(pen, 'Read by tests', frame.left + 8, mid - 6)
    return
  }
  const most = late
    ? Math.max(0.1, ...lines.flat().map((ms) => Math.abs(ms)))
    : 180
  text(pen, late ? msSaid(most) : '180', frame.left - 6, box.top + 10,
    { align: 'right' })
  within(pen, frame, () => lines.forEach((of, side) => {
    const x = xs(box, of.length)
    line(pen, of.map((y, k) => y === null
      ? null
      : [x(k), mid - y / most * (box.bottom - box.top) / 2]),
    { wide: side ? 1 : 1.5, ink: side ? pen.soft : pen.ink })
  }))
}

export const tone = (pen, seen) => {
  const { live, test, held, music, way, at, names, says, was } = seen
  const frame = {
    left: 52, right: pen.width - 6, top: 6, bottom: pen.height * 0.7
  }
  const box = pen.look(frame, 'pitch', 'tone')
  const curves = music ? live?.curves : null
  const swept = music ? null : test?.swept
  const fan = music ? null : test?.fan
  const halves = curves ?? swept
  const shown = halves
    ? halves.map((half) => half.gain.map((db, k) =>
      half.sure && half.sure[k] < SURE ? null : db))
    : []
  const other = held && (music ? held.gain : held.test?.swept?.[0].gain)
  const reach = reachOf([
    ...shown.flat().filter((db) => db !== null && db > -60),
    ...(other ?? []).filter((db) => db > -60),
    ...(fan?.lines ?? []).flatMap((one) => one.gain).filter((db) => db > -60)
  ], was.reach)
  was.reach = reach
  pitches(pen, box)
  const y = levels(pen, box, [-reach, reach],
    [-1, -0.5, 0, 0.5, 1].map((part) => part * reach), dbMark, 0)
  const same = shown.length === 2 && alike(
    ...shown.map((half) => half.map((db) => db ?? 0)))
  within(pen, frame, () => {
    if (other) {
      const x = xs(box, other.length)
      line(pen, other.map((db, k) => [x(k), y(db)]),
        { ink: pen.soft, dash: [5, 5], wide: 1.5 })
    }
    if (fan?.lines.length) {
      fan.lines.forEach((one, i) => {
        const x = xs(box, one.gain.length)
        pen.ctx.globalAlpha = FAN_INK[i] ?? 1
        line(pen, one.gain.map((db, k) => [x(k), y(db)]), { wide: 1.5 })
        pen.ctx.globalAlpha = 1
      })
      return
    }
    // What cannot be told for sure is dots, where a line would claim it.
    curves?.slice(0, same ? 1 : 2).forEach((half) => {
      const x = xs(box, half.gain.length)
      pen.ctx.fillStyle = pen.soft
      half.gain.forEach((db, k) => {
        if (k % 4 || half.sure[k] >= SURE || half.sure[k] < 0.1) return
        pen.ctx.fillRect(x(k) - 1, y(db) - 1, 2, 2)
      })
    })
    shown.slice(0, same ? 1 : 2).toReversed().forEach((half, i, all) => {
      const second = all.length === 2 && i === 0
      const x = xs(box, half.length)
      line(pen, half.map((db, k) => db === null ? null : [x(k), y(db)]),
        { wide: second ? 1.25 : 2.25, ink: second ? pen.soft : pen.ink })
    })
  })
  // Which line is which, under the pitches and clear of every line.
  const told = fan?.lines.length
    ? fan.lines.map((one, i) =>
      [says(fan.row, one.at), pen.ink, FAN_INK[i] ?? 1])
    : shown.length === 2 && !same
      ? [[names[0], pen.ink, 1], [names[1], pen.soft, 1]]
      : []
  told.forEach(([words, ink, alpha], i) => {
    pen.ctx.globalAlpha = alpha
    const x = frame.left + i * 116
    pen.ctx.fillStyle = ink
    pen.ctx.fillRect(x, frame.bottom + 31, 12, 2)
    text(pen, words, x + 18, frame.bottom + 36, { ink })
    pen.ctx.globalAlpha = 1
  })
  const low = pen.look({
    left: frame.left,
    right: frame.right,
    top: frame.bottom + (told.length ? 44 : 24),
    bottom: pen.height - 2
  }, 'pitch', null)
  under(pen, low, { way, music: curves, test: swept && test })
  const all = { ...frame, bottom: low.bottom }
  hair(pen, { ...box, frame: all }, at, (across) => {
    if (!halves) return hzSaid(hzAt(across))
    const k = pointAt(across)
    const [a, b] = halves
    const sure = a.sure ? `, ${Math.round(a.sure[k] * 100)}% sure` : ''
    const both = Math.abs(a.gain[k] - b.gain[k]) > 0.3
      ? `${dbSaid(a.gain[k])} and ${dbSaid(b.gain[k])}`
      : dbSaid(a.gain[k])
    return `${hzSaid(hzAt(across))}: ${both}${sure}`
  })
}

// ---- level

const QUIET = -60

export const level = (pen, { live, test, held, music, at }) => {
  const high = pen.height - 22
  const side = Math.min(high - 6, pen.width * 0.44)
  const frame = { left: 40, right: 40 + side, top: 6, bottom: 6 + side }
  const box = pen.look(frame, 'level in', 'level out')
  const marks = [-60, -48, -36, -24, -12, 0]
  const mark = (db) => `${+db.toFixed(1)}`
  const y = levels(pen, box, [QUIET, 0], marks, mark)
  const x = (db) => box.left + (db - QUIET) / -QUIET * (box.right - box.left)
  const ends = seenOf(box).across.map((share) => QUIET * (1 - share))
  ;(box.closerAcross ? ticks(...ends) : marks).forEach((db, i) => {
    rule(pen, [x(db), frame.top], [x(db), frame.bottom])
    if (i || box.closerAcross) {
      text(pen, mark(db), clamp(x(db), frame.left + 8, frame.right - 8),
        frame.bottom + 15, { align: 'center' })
    }
  })
  if (!box.closerAcross) text(pen, 'In, dB', frame.left, frame.bottom + 15)
  within(pen, frame, () => {
    rule(pen, [box.left, box.bottom], [box.right, box.top], pen.soft)
    const points = live?.levels ?? []
    pen.ctx.fillStyle = pen.soft
    points.forEach(([i, o], k) => {
      if (!(i > QUIET)) return
      pen.ctx.globalAlpha = 0.15 + 0.6 * k / points.length
      pen.ctx.fillRect(x(i) - 1.5, y(o) - 1.5, 3, 3)
    })
    pen.ctx.globalAlpha = 1
    const kept = held?.test?.steps
    if (kept) {
      line(pen, kept.map(([i, o]) => [x(i), y(o)]),
        { ink: pen.soft, dash: [5, 5], wide: 1.5 })
    }
    line(pen, (test?.steps ?? []).map(([i, o]) => [x(i), y(o)]))
  })

  const beyond = {
    left: frame.right + 62, right: pen.width - 6, top: 6, bottom: frame.bottom
  }
  const right = pen.look(beyond, 'gain along', 'gain')
  const burst = !music && test?.burst
  const gains = burst
    ? burst.gain
    : (live?.levels ?? []).map(([i, o]) => i > QUIET ? o - i : null)
  const told = gains.filter((db) => db !== null)
  const mid = told.length
    ? Math.round((Math.max(...told) + Math.min(...told)) / 2)
    : 0
  const reach = reachOf(told.map((db) => db - mid))
  const g = levels(pen, right, [mid - reach, mid + reach],
    [-1, -0.5, 0, 0.5, 1].map((part) => mid + part * reach), dbMark)
  if (burst) {
    // It is louder from a tenth of a second on, for a second.
    const t = (ms) => right.left +
      ms / gains.length * (right.right - right.left)
    within(pen, beyond, () => [[100, 'Louder'], [1100, 'Quiet again']]
      .forEach(([ms, words]) => {
        rule(pen, [t(ms), beyond.top], [t(ms), beyond.bottom], pen.soft)
        text(pen, words, t(ms) + 5, beyond.bottom - 6)
      }))
  }
  const count = burst || live?.mine ? gains.length : 600
  within(pen, beyond, () => {
    const across = xs(right, Math.max(2, count))
    const from = count - gains.length
    line(pen, gains.map((db, k) =>
      db === null ? null : [across(from + k), g(db)]), { wide: 1.75 })
  })
  const foot = beyond.bottom + 15
  if (burst) {
    const { moved_db: moved, attack_ms: attack, release_ms: release } = burst
    const words = attack === null
      ? 'The gain holds still'
      : `Moves ${dbSaid(moved)}, in ${msSaid(attack)}, back in ` +
        `${release === null ? 'more than it was given' : msSaid(release)}`
    text(pen, words, beyond.left, foot, { ink: pen.ink, size: 12, weight: 500 })
  } else {
    const words = live?.mine
      ? 'Gain, from end to end'
      : 'Gain, the last six seconds'
    text(pen, words, beyond.left, foot)
  }
  hair(pen, box, at, (across) => {
    const db = QUIET * (1 - across)
    const near = (test?.steps ?? []).toSorted((a, b) =>
      Math.abs(a[0] - db) - Math.abs(b[0] - db))[0]
    return near
      ? `${near[0].toFixed(0)} in, ${near[1].toFixed(1)} out`
      : `${db.toFixed(0)} in`
  })
}

// ---- distortion

const [LOWEST, HIGHEST] = [-110, -20]
// Against the sound itself a power stands far higher than a harmonic.
const POWERS_FROM_TO = [-80, 0]

// `powers` draws each power of the wave in place of each harmonic.
export const dirt = (pen, { test, held, at }, powers = false) => {
  const frame = {
    left: 78, right: pen.width - 74, top: 6, bottom: pen.height - 22
  }
  const box = pen.look(frame, 'pitch', null)
  const lanes = powers ? 6 : 7
  const [lowest, highest] = powers ? POWERS_FROM_TO : [LOWEST, HIGHEST]
  const tall = (box.bottom - box.top) / lanes
  const linesOf = (of) => (powers ? of?.powers : of?.swept?.[0].harmonics) ?? []
  const lines = linesOf(test)
  const kept = linesOf(held?.test)
  pitches(pen, box)
  Array(lanes).fill(0).forEach((_, i) => {
    const bottom = box.top + (i + 1) * tall - 3
    const up = (db) =>
      clamp((db - lowest) / (highest - lowest), 0, 1) * (tall - 8)
    rule(pen, [frame.left, bottom], [frame.right, bottom])
    const last = !powers && i === lanes - 1
    text(pen, last ? 'Folded back' : powers ? POWERS[i] : nth(i),
      frame.left - 10, bottom - 3, { align: 'right', ink: pen.ink, size: 12 })
    if (last) {
      const tones = test?.tones ?? []
      within(pen, frame, () => tones.forEach((one) => {
        const x = box.left + acrossOf(one.hz) * (box.right - box.left)
        const high = up(one.folded_db)
        pen.ctx.fillStyle = one.folded_heard_db > -50 ? pen.hot : pen.ink
        pen.ctx.fillRect(x - 4, bottom - high, 8, high)
      }))
      const most = Math.max(...tones.map((one) => one.folded_db))
      if (tones.length) worst(pen, frame, bottom, most)
      return
    }
    // A harmonic past the top of the sound is not there to be read. A
    // power is drawn at the pitch that comes out.
    const there = (line) => powers
      ? line
      : line.map((db, k) =>
        hzAt(k / (line.length - 1)) * (i + 2) > TO_HZ ? -Infinity : db)
    if (!lines[i]) return
    const own = steps(there(lines[i]), box.closerAcross ? 240 : 80)
    const wide = (box.right - box.left) / own.length
    pen.ctx.fillStyle = pen.ink
    within(pen, frame, () => {
      own.forEach((db, k) => {
        const high = up(db)
        if (high > 0) {
          pen.ctx.fillRect(box.left + k * wide + 1, bottom - high,
            Math.max(1, wide - 2), high)
        }
      })
      if (!kept[i]) return
      const x = xs(box, kept[i].length)
      line(pen, there(kept[i]).map((db, k) =>
        Number.isFinite(db) ? [x(k), bottom - up(db)] : null),
      { ink: pen.soft, dash: [4, 4], wide: 1.25 })
    })
    worst(pen, frame, bottom, Math.max(...own))
  })
  hair(pen, box, at, (across) => {
    const k = pointAt(across)
    const whole = summedDb(lines.map((h) => h[k]))
    return lines.length
      ? `${hzSaid(hzAt(across))}: ${whole.toFixed(0)} dB in all`
      : hzSaid(hzAt(across))
  })
}
export const powers = (pen, seen) => dirt(pen, seen, true)

const POWERS = ['Squared', 'Cubed', 'To the 4th', 'To the 5th', 'To the 6th',
  'To the 7th']

const worst = (pen, box, y, db) => text(pen,
  db > LOWEST ? `${db.toFixed(0)} dB` : 'None', box.right + 8, y - 3,
  { ink: db > LOWEST ? pen.ink : pen.soft, size: 12 })

// ---- wave

export const wave = (pen, { live, at }) => {
  const [before, after] = live?.wave ?? [[], []]
  const side = Math.min(pen.height - 22, pen.width * 0.34)
  const frame = {
    left: 6, right: pen.width - side - 40, top: 6, bottom: pen.height * 0.68
  }
  const box = pen.look(frame, 'wave along', 'wave')
  const beneath = {
    ...frame, top: frame.bottom + 20, bottom: pen.height - 22
  }
  const low = pen.look(beneath, 'wave along', 'changed')
  const most = Math.max(1e-4, ...before.map(Math.abs), ...after.map(Math.abs))
  const mid = (of) => (of.top + of.bottom) / 2
  const y = (x) => mid(box) - x / most * (box.bottom - box.top) / 2
  within(pen, frame, () =>
    rule(pen, [frame.left, mid(box)], [frame.right, mid(box)]))
  within(pen, beneath, () =>
    rule(pen, [frame.left, mid(low)], [frame.right, mid(low)]))
  text(pen, 'What was changed', beneath.left, beneath.top + 2)
  const across = xs(box, Math.max(2, before.length))
  within(pen, frame, () => {
    line(pen, before.map((v, i) => [across(i), y(v)]),
      { ink: pen.soft, dash: [4, 4], wide: 1.25 })
    line(pen, after.map((v, i) => [across(i), y(v)]), { wide: 1.75 })
  })
  within(pen, beneath, () => line(pen, after.map((v, i) =>
    [across(i),
      mid(low) - (v - before[i]) / most * (low.bottom - low.top) / 2]),
  { wide: 1.25 }))
  text(pen, 'In dashed, out solid', frame.left, pen.height - 5)

  // The one against the other: a straight line is only louder or
  // softer, a bent one is a drive, and one that opens is a filter.
  const edge = {
    left: pen.width - side - 6, right: pen.width - 6, top: 6, bottom: 6 + side
  }
  const square = pen.look(edge, 'against', 'against up')
  const q = (v, from, to) => (from + to) / 2 + v / most * (to - from) / 2
  const middle = (square.left + square.right) / 2
  within(pen, edge, () => {
    rule(pen, [edge.left, mid(square)], [edge.right, mid(square)])
    rule(pen, [middle, edge.top], [middle, edge.bottom])
    line(pen, before.map((v, i) =>
      [q(v, square.left, square.right),
        q(after[i], square.bottom, square.top)]), { wide: 1.25 })
  })
  text(pen, 'Out against in', edge.left, edge.bottom + 15)
  hair(pen, box, at, (share) => {
    const i = clamp(Math.round(share * (before.length - 1)), 0,
      before.length - 1)
    return before.length
      ? `In ${before[i].toFixed(3)}, out ${after[i].toFixed(3)}`
      : ''
  })
}

// ---- cost

export const cost = (pen, { live, test }) => {
  const box = {
    left: 52, right: pen.width - 6, top: 26, bottom: pen.height - 24
  }
  const blocks = test?.blocks ?? []
  const now = live?.cost ?? [0, 0]
  const most = 1.15 *
    Math.max(...blocks.map(([, share]) => share), now[1], 0.002)
  const wide = (box.right - box.left) / 9
  const y = (share) => box.bottom - share / most * (box.bottom - box.top)
  rule(pen, [box.left, box.bottom], [box.right, box.bottom])
  const column = (i, share, words, ink) => {
    pen.ctx.fillStyle = ink
    const x = box.left + i * wide
    pen.ctx.fillRect(x + 8, y(share), wide - 16, box.bottom - y(share))
    text(pen, shareSaid(share), x + wide / 2, y(share) - 7,
      { align: 'center', ink: pen.ink, size: 12, weight: 500 })
    text(pen, words, x + wide / 2, box.bottom + 16, { align: 'center' })
  }
  column(0, now[0], 'Now', pen.ink)
  column(1, now[1], 'Its worst', pen.soft)
  blocks.forEach(([size, share], i) =>
    column(2 + i, share, `${size}`, pen.soft))
  text(pen, blocks.length ? 'A copy of it, by the size of the block' : '',
    box.left + 2 * wide + 8, 14)
}
