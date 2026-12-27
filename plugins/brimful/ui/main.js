// Brimful's editor. The glass shows what only this limiter does: the
// sound in three bands, each as it came in, dim, and as it went on,
// solid, over the last 4, 10 or 30 seconds, with the mark its gain
// rides it towards dashed across it; where each band now sits in the
// balance against where it came in, in words beside it; and under them
// what the ceiling took, with a thin line at the most it has taken, and
// that in words. Under the ceiling, how loud what goes out is: now as a
// thin line and over three seconds as a solid one, across the same
// length, with the target dashed, and in words the integrated loudness
// against the target, its range and the true peak. Taking hold of Ride
// turns what it takes off purple; a push or the ceiling turns the marks
// purple; Hold turns the words on the balance purple; the target turns
// its line and its words purple, and dither the ceiling's words. The
// ceiling's words also say how it is held, playing and in a file,
// whatever tab is open: the file's in yellow where it is not what is
// heard.

import {
  mount, glass, header, stage, levelled, meter, sheet, groups, choice,
  control, menu, foot
} from './kit/kit.js'
import {
  DEPTHS, RIDDEN, fontOf, footWords, heldNow, heldWays, laneRead, limitPicture,
  rideLane, takenHang, tookOf, waySaidAt, wordsAt
} from './kit/limit.js'

// What each way past Light costs to play, as so many times Light, at
// 48 kHz (`docs/performance.md`).
const COSTS = [3, 5, 13]
// What the loudness readings are sent across, as src/lib.rs sends
// them: loudness in LUFS, its range in loudness units, true peak in dB.
const LOUDNESS_SPAN = [-70, 5]
const RANGE_SPAN = [0, 30]
const PEAK_SPAN = [-60, 6]
// The loudness lane runs from this far under the target to this far
// over it, in loudness units: a master is mostly over its target.
const UNDER_LU = 4
const OVER_LU = 8

// A share of a span back as its reading; nought is nothing at all.
export const readingOf = (share, [from, to]) =>
  share > 0 ? from + share * (to - from) : null

// A target as it is set: whole, or to the half.
const aim = (target) =>
  Number.isInteger(target) ? `${target}` : target.toFixed(1)

// The integrated loudness against the target, in words.
export const against = (integrated, target) => {
  const off = integrated - target
  if (Math.abs(off) < 0.05) return `on ${aim(target)}`
  return `${Math.abs(off).toFixed(1)} ${off > 0 ? 'over' : 'under'} ` +
    aim(target)
}

// The loudness lane's words on the right, longest first: a reader
// takes the longest that fits.
export const loudSaid = ({ integrated, range, peak }, target) => {
  if (integrated === null) return ['Nothing counted yet']
  const said = `${integrated.toFixed(1)} integrated, ` +
    `${against(integrated, target)}, range ${(range ?? 0).toFixed(1)} LU`
  return peak === null
    ? [said, `${integrated.toFixed(1)} integrated`]
    : [`${said}, true peak ${peak.toFixed(1)}`, said,
        `${integrated.toFixed(1)} integrated`]
}

// The words on the ceiling before how it is held, longest first: what
// it takes now, where it is, what it holds by and the word length. The
// first that leaves room is the one said, and room is counted as if it
// always took something, so they do not change as it does.
export const ceilingSaid = ({ now, db, truePeak, bits }) => {
  const taking = now === null ? '' : `${now.toFixed(1)} dB off now; `
  const at = `${db.toFixed(1)} dB`
  const by = `${at}, ${truePeak ? 'true peak' : 'by the sample'}`
  return [
    ...(bits ? [`${taking}${by}, dithered to ${bits}`] : []),
    ...(bits ? [`${taking}${by}, ${bits}`] : []),
    `${taking}${by}`, `${taking}${at}`, at
  ].map((words) => `${words}; `)
}

// What the ceiling took, hanging from its line.
const strip = (ui, pen, box, playing) => {
  const held = pen.touched === 'output'
  const setting = ['dither', 'dither_shape', 'playing', 'follow', 'file',
    'tones'].includes(pen.touched)
  const truePeak = ui.p.true_peak.plain > 0.5
  const bits = ui.p.dither.plain > 0
    ? ui.p.dither.row.choices[ui.p.dither.plain]
    : null
  const name = wordsAt(pen, 'Ceiling', box.left, box.top + 12,
    { weight: 500, color: pen.ink })
  const used = name + 8 + (playing
    ? pen.mostAt(box.left + name + 8, box.top + 12, 'off at most')
    : 0)
  const now = playing ? tookOf(ui.m.taken.value) : 0
  const saidOf = (taking) => ceilingSaid({
    now: taking, db: ui.p.output.plain, truePeak, bits
  })
  const way = heldNow(ui.p)
  const after = `playing ${DEPTHS[way.playing]}, file ${DEPTHS[way.file]}`
  pen.ctx.font = `400 12px ${fontOf()}`
  const room = box.right - box.left - used - 16
  const long = saidOf(playing ? 10 : null)
  const fits = long.findIndex((words) =>
    pen.ctx.measureText(words + after).width <= room)
  const said = saidOf(now > 0.05 ? now : null).at(fits)
  waySaidAt(ui, pen, said, box.right, box.top + 12,
    held || setting ? pen.accent : pen.soft)
  takenHang(pen, { ...box, top: box.top + 17 },
    playing ? pen.past(ui.m.taken, { least: true }) : [], {
      name: 'Ceiling',
      came: pen.past(ui.m.input),
      went: pen.past(ui.m.level),
      held
    })
}

// How loud what goes out is: now, thin, and over three seconds,
// solid, across the same length as the bands, with the target
// dashed; in words, the short term on the left and the integrated
// against the target, the range and the true peak on the right.
const loudLane = (ui, pen, box) => {
  const { ctx } = pen
  const aiming = pen.touched === 'target'
  const target = ui.p.target.plain
  const m = ui.m
  const now = {
    short: readingOf(m.short_term.value, LOUDNESS_SPAN),
    integrated: readingOf(m.integrated.value, LOUDNESS_SPAN),
    range: readingOf(m.range.value, RANGE_SPAN),
    peak: readingOf(m.highest.value, PEAK_SPAN)
  }
  ctx.textBaseline = 'alphabetic'
  const after = wordsAt(pen, 'Loudness', box.left, box.top + 12,
    { weight: 500, color: pen.ink })
  const left = now.short === null
    ? 'nothing now'
    : `${now.short.toFixed(1)} short term`
  const used = after + 8 + wordsAt(pen, left, box.left + after + 8,
    box.top + 12)
  ctx.font = `400 12px ${fontOf()}`
  const room = box.right - box.left - used - 16
  const right = loudSaid(now, target)
    .find((words) => ctx.measureText(words).width <= room)
  if (right) {
    wordsAt(pen, right, box.right, box.top + 12,
      { right: true, color: aiming ? pen.accent : pen.soft })
  }

  const top = box.top + 18
  const base = box.bottom
  const y = (lufs) => {
    const over = Math.min(OVER_LU, Math.max(-UNDER_LU, lufs - target))
    return top + (OVER_LU - over) / (OVER_LU + UNDER_LU) * (base - top)
  }
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(base) + 0.5)
  ctx.lineTo(box.right, Math.round(base) + 0.5)
  ctx.stroke()

  // A past as a line, broken where there was nothing.
  const step = (box.right - box.left) / pen.columns
  const line = (past, color, width) => {
    ctx.strokeStyle = color
    ctx.lineWidth = width
    ctx.lineJoin = 'round'
    ctx.beginPath()
    let drawing = false
    past.forEach((share, i) => {
      const lufs = readingOf(share, LOUDNESS_SPAN)
      if (lufs === null) {
        drawing = false
        return
      }
      const x = box.right - (past.length - i - 0.5) * step
      if (drawing) ctx.lineTo(x, y(lufs))
      else ctx.moveTo(x, y(lufs))
      drawing = true
    })
    ctx.stroke()
  }
  const [momentary, short] = [pen.past(m.momentary), pen.past(m.short_term)]
  line(momentary, pen.soft, 1)
  line(short, pen.ink, 2)
  const said = (share, what) => {
    const lufs = readingOf(share, LOUDNESS_SPAN)
    return lufs === null ? `no ${what}` : `${lufs.toFixed(1)} ${what}`
  }
  laneRead(pen, 'Loudness', { top, bottom: base }, momentary.length, (i) =>
    [said(momentary[i], 'then'), said(short[i], 'short term')])

  // The target, dashed.
  ctx.strokeStyle = aiming ? pen.accent : pen.soft
  ctx.lineWidth = aiming ? 2 : 1
  ctx.setLineDash([3, 3])
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(y(target)) + 0.5)
  ctx.lineTo(box.right, Math.round(y(target)) + 0.5)
  ctx.stroke()
  ctx.setLineDash([])
  ctx.lineWidth = 1
}

const draw = (ui) => (pen) => {
  const { width, height } = pen
  const playing = pen.past(ui.m.input).some((f) => f > 0)
  const below = 16
  const stripTall = 34
  const loudTall = 58
  const gap = 6
  const tall = (height - below - stripTall - loudTall - 4 * gap) / 3
  RIDDEN.forEach((_, band) => {
    const top = band * (tall + gap)
    rideLane(ui, pen, band, { left: 0, right: width, top, bottom: top + tall },
      playing)
  })
  const stripTop = 3 * (tall + gap)
  strip(ui, pen, {
    left: 0, right: width, top: stripTop, bottom: stripTop + stripTall
  }, playing)
  const loudTop = stripTop + stripTall + gap
  loudLane(ui, pen, {
    left: 0, right: width, top: loudTop, bottom: loudTop + loudTall
  })
  footWords(pen, playing
    ? (pen.touched === 'ride'
        ? 'Purple: what Ride takes off each band.'
        : 'Dim: each band as it comes in. Solid: as it goes on. ' +
          'Dashed: its mark, or the target.')
    : 'Play something: each band, the ceiling and the loudness are drawn ' +
      'here.')
}

// Init, the kit's own first preset, is the plugin as it opens: nothing
// pushed and the ceiling at full scale. These start from a loud mix
// instead: the low end pushed most, as most of its peaks are there,
// and the ceiling a decibel down.
const LOUD = { push_low: 4.1, push_middle: -0.5, push_top: 2.2, output: -1 }

const PRESETS = [
  {
    name: 'A loud mix, ridden',
    values: { ...LOUD }
  },
  {
    name: 'Ridden gently',
    values: { ...LOUD, rise: 1, ride: 75 }
  },
  {
    name: 'Ridden hard, nothing round',
    values: { ...LOUD, ride: 90, round: 0 }
  },
  {
    name: 'The balance held',
    values: { ...LOUD, hold: 100 }
  },
  {
    name: 'Half the lean',
    values: { ...LOUD, hold: 50 }
  },
  {
    name: 'A plain ceiling',
    values: { output: -1, ride: 0, round: 100 }
  },
  {
    name: 'The low end kept down',
    values: { ...LOUD, push_low: 6, fall: 200 }
  }
]

mount((ui) => {
  const p = ui.p
  const held = [p.playing, p.follow, p.file]
  const ways = heldWays(ui, COSTS)
  const [tabs, body] = groups(ui, [
    { name: 'Ride', handles: [p.ride, p.round, p.rise, p.fall, p.mix] },
    {
      name: 'Bands',
      handles: [p.push_low, p.push_middle, p.push_top, p.low_to, p.middle_to,
        p.hold]
    },
    {
      name: 'Ceiling',
      handles: [p.playing, p.follow, p.file, p.output, p.true_peak]
    },
    { name: 'Finish', handles: [p.target, p.dither, p.dither_shape, p.restart] }
  ], {
    // Shape is a menu, as Dither is beside it, though it has only three.
    render: (handle) => ways[held.indexOf(handle)] ?? (handle === p.dither_shape
      ? menu(handle, { ui })
      : control(handle, { ui }))
  })
  return [
    glass(
      header(ui, { note: 'Three bands ridden into a ceiling that holds' }),
      stage(
        levelled(ui,
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' })),
        limitPicture(ui, draw(ui), {
          label: 'The sound in three bands over the last seconds: each ' +
            'as it came in, dim, and as it went on, solid, with the ' +
            'mark its gain rides it towards, dashed, and where it now ' +
            'sits in the balance; under them what the ceiling took and ' +
            'the most of it; and under that how loud it is, against the ' +
            'target. Drag up or down for Target',
          taken: (at) => tookOf(at(ui.m.taken)),
          drag: { y: p.target }
        }))),
    sheet(tabs, body, foot(ui, choice(p.hear, { ui })))
  ]
}, { presets: PRESETS })
