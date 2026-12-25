// The pictures of Kit Introspect. One way of drawing in all of them:
// what comes out, and what is done, is solid ink; what went in, and
// what is only held to compare with, is dashed or dim.

import {
  TO_HZ, acrossOf, alike, allHarmonics, clamp, dbSaid, hzAt, hzSaid,
  msSaid, nth, pointAt, reachOf, shareSaid, steps, summedDb
} from './read.js'

export const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const PITCHES = [50, 100, 200, 500, 1000, 2000, 5000, 10000]

const text = (pen, words, x, y, opts = {}) => {
  const { ctx } = pen
  ctx.font = `${opts.weight ?? 400} ${opts.size ?? 11}px ${fontOf()}`
  ctx.fillStyle = opts.ink ?? pen.soft
  ctx.textAlign = opts.align ?? 'left'
  ctx.fillText(words, x, y)
  ctx.textAlign = 'left'
}

const rule = (pen, [x0, y0], [x1, y1], ink = pen.line) => {
  const { ctx } = pen
  ctx.strokeStyle = ink
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(x0, y0)
  ctx.lineTo(x1, y1)
  ctx.stroke()
}

// A line through `points`, broken where one is null.
const line = (pen, points, opts = {}) => {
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

const within = (pen, { left, top, right, bottom }, draw) => {
  pen.ctx.save()
  pen.ctx.beginPath()
  pen.ctx.rect(left, top, right - left, bottom - top)
  pen.ctx.clip()
  draw()
  pen.ctx.restore()
}

const pitches = (pen, box, labels = true) => PITCHES.forEach((hz) => {
  const x = box.left + acrossOf(hz) * (box.right - box.left)
  rule(pen, [x, box.top], [x, box.bottom])
  if (labels) {
    text(pen, hz >= 1000 ? `${hz / 1000} kHz` : `${hz} Hz`, x, box.bottom + 15,
      { align: 'center' })
  }
})

const xs = (box, count) => (k) =>
  box.left + k / (count - 1) * (box.right - box.left)

// Which of the lines the pointer is at, and where: a hair down the
// picture, and the reading in words beside it.
const hair = (pen, box, at, says) => {
  if (!at || at.x < box.left || at.x > box.right) return
  rule(pen, [at.x, box.top], [at.x, box.bottom], pen.soft)
  const words = says((at.x - box.left) / (box.right - box.left))
  if (!words) return
  pen.ctx.font = `500 12px ${fontOf()}`
  const wide = pen.ctx.measureText(words).width
  const x = at.x + 10 + wide > box.right ? at.x - 10 - wide : at.x + 10
  text(pen, words, x, box.top + 14, { ink: pen.ink, size: 12, weight: 500 })
}

// ---- tone

const FAN_INK = [0.28, 0.42, 0.58, 0.78, 1]

// How sure a reading must be to be drawn as one.
const SURE = 0.55

const under = (pen, box, { way, music, test }) => {
  const mid = (box.top + box.bottom) / 2
  if (way === 'added') {
    const added = music
      ? steps(music[0].added.map((db, k) =>
        Math.max(db, music[1].added[k])), 60)
      : test && steps(allHarmonics(test.swept[0].harmonics), 60)
    text(pen, music ? 'Added' : 'Harmonics', 0, box.top + 10)
    if (!added) return
    const wide = (box.right - box.left) / added.length
    pen.ctx.fillStyle = pen.soft
    added.forEach((db, k) => {
      const tall = clamp((db + 100) / 100, 0, 1) * (box.bottom - box.top)
      pen.ctx.fillRect(box.left + k * wide + 1, box.bottom - tall,
        Math.max(1, wide - 2), tall)
    })
    return
  }
  const late = way === 'delay'
  text(pen, late ? 'Delay' : 'Phase', 0, box.top + 10)
  rule(pen, [box.left, mid], [box.right, mid])
  const heard = () => music.map((half) => half.phase.map((deg, k) =>
    half.sure[k] > SURE ? deg : null))
  const swept = () => (test?.swept ?? []).map((side) =>
    late ? side.delay_ms : side.phase)
  const lines = music ? (late ? [] : heard()) : swept()
  if (!lines.length) {
    if (late) text(pen, 'Read by tests', box.left + 8, mid - 6)
    return
  }
  const most = late
    ? Math.max(0.1, ...lines.flat().map((ms) => Math.abs(ms)))
    : 180
  text(pen, late ? msSaid(most) : '180', box.left - 6, box.top + 10,
    { align: 'right' })
  within(pen, box, () => lines.forEach((of, side) => {
    const x = xs(box, of.length)
    line(pen, of.map((y, k) => y === null
      ? null
      : [x(k), mid - y / most * (box.bottom - box.top) / 2]),
    { wide: side ? 1 : 1.5, ink: side ? pen.soft : pen.ink })
  }))
}

export const tone = (pen, seen) => {
  const { live, test, held, music, way, at, names, says, was } = seen
  const box = {
    left: 52, right: pen.width - 6, top: 6, bottom: pen.height * 0.7
  }
  const low = {
    left: box.left,
    right: box.right,
    top: box.bottom + 24,
    bottom: pen.height - 2
  }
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
  const y = (db) =>
    (box.top + box.bottom) / 2 - db / reach * (box.bottom - box.top) / 2
  pitches(pen, box)
  ;[-1, -0.5, 0, 0.5, 1].forEach((part) => {
    const db = part * reach
    rule(pen, [box.left, y(db)], [box.right, y(db)],
      part ? pen.line : pen.soft)
    text(pen, dbSaid(db, reach > 3 ? 0 : 1), box.left - 6,
      clamp(y(db) + 4, box.top + 9, box.bottom), { align: 'right' })
  })
  const same = shown.length === 2 && alike(
    ...shown.map((half) => half.map((db) => db ?? 0)))
  within(pen, box, () => {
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
  if (told.length) low.top += 20
  told.forEach(([words, ink, alpha], i) => {
    pen.ctx.globalAlpha = alpha
    const x = box.left + i * 116
    pen.ctx.fillStyle = ink
    pen.ctx.fillRect(x, box.bottom + 31, 12, 2)
    text(pen, words, x + 18, box.bottom + 36, { ink })
    pen.ctx.globalAlpha = 1
  })
  under(pen, low, { way, music: curves, test: swept && test })
  hair(pen, { ...box, bottom: low.bottom }, at, (across) => {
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
  const box = { left: 40, right: 40 + side, top: 6, bottom: 6 + side }
  const put = (db, from, to) => from + (db - QUIET) / -QUIET * (to - from)
  const x = (db) => put(db, box.left, box.right)
  const y = (db) => put(db, box.bottom, box.top)
  ;[-60, -48, -36, -24, -12, 0].forEach((db) => {
    rule(pen, [x(db), box.top], [x(db), box.bottom])
    rule(pen, [box.left, y(db)], [box.right, y(db)])
    text(pen, `${db}`, box.left - 6, clamp(y(db) + 4, box.top + 9, box.bottom),
      { align: 'right' })
    if (db > QUIET) {
      text(pen, `${db}`, x(db), box.bottom + 15, { align: 'center' })
    }
  })
  text(pen, 'In, dB', box.left, box.bottom + 15)
  rule(pen, [box.left, box.bottom], [box.right, box.top], pen.soft)
  within(pen, box, () => {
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

  const right = {
    left: box.right + 62, right: pen.width - 6, top: 6, bottom: box.bottom
  }
  const burst = !music && test?.burst
  const gains = burst
    ? burst.gain
    : (live?.levels ?? []).map(([i, o]) => i > QUIET ? o - i : null)
  const told = gains.filter((db) => db !== null)
  const mid = told.length
    ? Math.round((Math.max(...told) + Math.min(...told)) / 2)
    : 0
  const reach = reachOf(told.map((db) => db - mid))
  const g = (db) => (right.top + right.bottom) / 2 -
    (db - mid) / reach * (right.bottom - right.top) / 2
  ;[-1, -0.5, 0, 0.5, 1].forEach((part) => {
    const db = mid + part * reach
    rule(pen, [right.left, g(db)], [right.right, g(db)])
    text(pen, dbSaid(db, reach > 3 ? 0 : 1), right.left - 6,
      clamp(g(db) + 4, right.top + 9, right.bottom), { align: 'right' })
  })
  if (burst) {
    // It is louder from a tenth of a second on, for a second.
    const t = (ms) => right.left +
      ms / gains.length * (right.right - right.left)
    ;[100, 1100].forEach((ms) =>
      rule(pen, [t(ms), right.top], [t(ms), right.bottom], pen.soft))
    text(pen, 'Louder', t(100) + 5, right.bottom - 6)
    text(pen, 'Quiet again', t(1100) + 5, right.bottom - 6)
  }
  within(pen, right, () => {
    const across = xs(right, burst ? gains.length : 600)
    const from = burst ? 0 : 600 - gains.length
    line(pen, gains.map((db, k) =>
      db === null ? null : [across(from + k), g(db)]), { wide: 1.75 })
  })
  const foot = right.bottom + 15
  if (burst) {
    const { moved_db: moved, attack_ms: attack, release_ms: release } = burst
    const words = attack === null
      ? 'The gain holds still'
      : `Moves ${dbSaid(moved)}, in ${msSaid(attack)}, back in ` +
        `${release === null ? 'more than it was given' : msSaid(release)}`
    text(pen, words, right.left, foot, { ink: pen.ink, size: 12, weight: 500 })
  } else text(pen, 'Gain, the last six seconds', right.left, foot)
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

export const dirt = (pen, { test, held, at }) => {
  const box = {
    left: 78, right: pen.width - 74, top: 6, bottom: pen.height - 22
  }
  const lanes = 7
  const tall = (box.bottom - box.top) / lanes
  const harmonics = test?.swept?.[0].harmonics ?? []
  const kept = held?.test?.swept?.[0].harmonics
  pitches(pen, box)
  Array(lanes).fill(0).forEach((_, i) => {
    const bottom = box.top + (i + 1) * tall - 3
    const up = (db) =>
      clamp((db - LOWEST) / (HIGHEST - LOWEST), 0, 1) * (tall - 8)
    rule(pen, [box.left, bottom], [box.right, bottom])
    const last = i === lanes - 1
    text(pen, last ? 'Folded back' : nth(i), box.left - 10, bottom - 3,
      { align: 'right', ink: pen.ink, size: 12 })
    if (last) {
      const tones = test?.tones ?? []
      tones.forEach((one) => {
        const x = box.left + acrossOf(one.hz) * (box.right - box.left)
        const high = up(one.folded_db)
        pen.ctx.fillStyle = one.folded_heard_db > -50 ? pen.hot : pen.ink
        pen.ctx.fillRect(x - 4, bottom - high, 8, high)
      })
      const most = Math.max(...tones.map((one) => one.folded_db))
      if (tones.length) worst(pen, box, bottom, most)
      return
    }
    // A harmonic past the top of the sound is not there to be read.
    const there = (line) => line.map((db, k) =>
      hzAt(k / (line.length - 1)) * (i + 2) > TO_HZ ? -Infinity : db)
    if (!harmonics[i]) return
    const own = steps(there(harmonics[i]), 80)
    const wide = (box.right - box.left) / own.length
    pen.ctx.fillStyle = pen.ink
    own.forEach((db, k) => {
      const high = up(db)
      if (high > 0) {
        pen.ctx.fillRect(box.left + k * wide + 1, bottom - high,
          Math.max(1, wide - 2), high)
      }
    })
    if (kept?.[i]) {
      const x = xs(box, kept[i].length)
      line(pen, there(kept[i]).map((db, k) =>
        Number.isFinite(db) ? [x(k), bottom - up(db)] : null),
      { ink: pen.soft, dash: [4, 4], wide: 1.25 })
    }
    worst(pen, box, bottom, Math.max(...own))
  })
  hair(pen, box, at, (across) => {
    const k = pointAt(across)
    const whole = summedDb(harmonics.map((h) => h[k]))
    return harmonics.length
      ? `${hzSaid(hzAt(across))}: ${whole.toFixed(0)} dB in all`
      : hzSaid(hzAt(across))
  })
}

const worst = (pen, box, y, db) => text(pen,
  db > LOWEST ? `${db.toFixed(0)} dB` : 'None', box.right + 8, y - 3,
  { ink: db > LOWEST ? pen.ink : pen.soft, size: 12 })

// ---- wave

export const wave = (pen, { live, at }) => {
  const [before, after] = live?.wave ?? [[], []]
  const side = Math.min(pen.height - 22, pen.width * 0.34)
  const box = {
    left: 6, right: pen.width - side - 40, top: 6, bottom: pen.height * 0.68
  }
  const low = { ...box, top: box.bottom + 20, bottom: pen.height - 22 }
  const most = Math.max(1e-4, ...before.map(Math.abs), ...after.map(Math.abs))
  const mid = (of) => (of.top + of.bottom) / 2
  const y = (x) => mid(box) - x / most * (box.bottom - box.top) / 2
  rule(pen, [box.left, mid(box)], [box.right, mid(box)])
  rule(pen, [low.left, mid(low)], [low.right, mid(low)])
  text(pen, 'What was changed', low.left, low.top + 2)
  const across = xs(box, Math.max(2, before.length))
  within(pen, box, () => {
    line(pen, before.map((v, i) => [across(i), y(v)]),
      { ink: pen.soft, dash: [4, 4], wide: 1.25 })
    line(pen, after.map((v, i) => [across(i), y(v)]), { wide: 1.75 })
  })
  within(pen, low, () => line(pen, after.map((v, i) =>
    [across(i),
      mid(low) - (v - before[i]) / most * (low.bottom - low.top) / 2]),
  { wide: 1.25 }))
  text(pen, 'In dashed, out solid', box.left, pen.height - 5)

  // The one against the other: a straight line is only louder or
  // softer, a bent one is a drive, and one that opens is a filter.
  const square = {
    left: pen.width - side - 6, right: pen.width - 6, top: 6, bottom: 6 + side
  }
  const q = (v, from, to) => (from + to) / 2 + v / most * (to - from) / 2
  rule(pen, [square.left, mid(square)], [square.right, mid(square)])
  rule(pen, [(square.left + square.right) / 2, square.top],
    [(square.left + square.right) / 2, square.bottom])
  within(pen, square, () => line(pen, before.map((v, i) =>
    [q(v, square.left, square.right), q(after[i], square.bottom, square.top)]),
  { wide: 1.25 }))
  text(pen, 'Out against in', square.left, square.bottom + 15)
  hair(pen, box, at, (share) => {
    const i = Math.round(share * (before.length - 1))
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
