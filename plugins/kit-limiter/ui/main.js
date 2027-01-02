// Kit Limiter's editor. The glass shows what the three bands do: each
// as it came in, dim, and as it went on, solid, over the last 4, 10 or
// 30 seconds, with the mark its gain rides it towards dashed across it,
// and in words where it now sits in the balance against where it came
// in. Under them, what the catch took after the bands, with a thin line
// at the most it has taken, and that in words; or with Catch off, how
// far over the ceiling the sound goes on, in yellow, since something
// else has to hold it.

import {
  mount, glass, header, stage, levelled, meter, sheet, groups, choice,
  control, menu, foot
} from './kit/kit.js'
import {
  RIDDEN, footWords, laneRead, learner, limitPicture, rideLane,
  takenHang, takingSaid, tookOf, wordsAt
} from './kit/limit.js'

// The most over the ceiling that is told, in dB (`OVER_DB`).
const OVER_DB = 24
// The strip shows this much over the ceiling at its top.
const SHOWN_DB = 6
// News on the glass, which is dark in both themes.
const NEWS = '#F2C94B'
const HOW = ['nothing catches it here', 'caught by the sample',
  'caught by true peak']

// What goes on over the ceiling, standing on its line.
const overStand = (pen, box, over) => {
  const { ctx } = pen
  const step = (box.right - box.left) / pen.columns
  const wide = Math.max(1.5, step * 0.66)
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1
  ctx.setLineDash([3, 3])
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(box.bottom) + 0.5)
  ctx.lineTo(box.right, Math.round(box.bottom) + 0.5)
  ctx.stroke()
  ctx.setLineDash([])
  ctx.fillStyle = NEWS
  over.forEach((share, i) => {
    const db = share * OVER_DB
    if (!(db > 0.05)) return
    const tall = Math.min(1, db * pen.zoom / SHOWN_DB) *
      (box.bottom - box.top)
    ctx.fillRect(box.right - (over.length - i) * step, box.bottom - tall,
      wide, tall)
  })
}

const strip = (ui, pen, box, playing) => {
  const held = pen.touched === 'output'
  const how = Math.round(ui.p.catch.plain)
  const ceiling = `${ui.p.output.plain.toFixed(1)} dB, ${HOW[how]}`
  const name = wordsAt(pen, 'Ceiling', box.left, box.top + 12,
    { weight: 500, color: pen.ink })
  const words = (said, color) => wordsAt(pen, said, box.right, box.top + 12,
    { right: true, color: held ? pen.accent : color })
  const inside = { ...box, top: box.top + 18 }
  if (how === 0) {
    const over = playing ? pen.past(ui.m.over) : []
    laneRead(pen, 'Ceiling', inside, over.length, (i) => over[i] === null
      ? ['nothing heard']
      : [over[i] * OVER_DB > 0.05
          ? `${(over[i] * OVER_DB).toFixed(1)} dB over`
          : 'not over'])
    const most = Math.max(0, ...over) * OVER_DB
    words(ceiling, pen.soft)
    if (most > 0.05) {
      wordsAt(pen, `${most.toFixed(1)} dB over it at the highest`,
        box.left + name + 8, box.top + 12, { color: NEWS })
    }
    overStand(pen, inside, over)
    return
  }
  if (playing) pen.mostAt(box.left + name + 8, box.top + 12, 'off at most')
  const now = playing ? tookOf(ui.m.taken.value) : 0
  words(now > 0.05 ? `${now.toFixed(1)} dB off now; ${ceiling}` : ceiling,
    pen.soft)
  const taken = playing ? pen.past(ui.m.taken, { least: true }) : []
  takenHang(pen, inside, taken, {
    name: 'Ceiling',
    came: pen.past(ui.m.input),
    went: pen.past(ui.m.level),
    held
  })
}

const draw = (ui) => (pen) => {
  const { width, height } = pen
  const playing = pen.past(ui.m.input).some((f) => f > 0)
  const [below, stripTall, gap] = [16, 42, 8]
  const tall = (height - below - stripTall - 4 * gap) / 3
  RIDDEN.forEach((_, band) => {
    const top = band * (tall + gap)
    rideLane(ui, pen, band, { left: 0, right: width, top, bottom: top + tall },
      playing)
  })
  const top = 3 * (tall + gap)
  strip(ui, pen, { left: 0, right: width, top, bottom: top + stripTall },
    playing)
  footWords(pen, playing
    ? (takingSaid(pen.touched) ??
        ('Dim: each band as it comes in. Solid: as it goes on. ' +
          'Dashed: its mark.'))
    : 'Play something: each band and what is caught are drawn here.')
}

// A loud mix: the low end pushed most, as most of its peaks are there,
// and the ceiling a decibel down.
const LOUD = { push_low: 4.1, push_middle: -0.5, push_top: 2.2, output: -1 }

const PRESETS = [
  {
    name: 'A loud mix, ridden',
    tags: ['Mix', 'Loud'],
    values: { ...LOUD }
  },
  {
    name: 'Ridden gently',
    tags: ['Mix', 'Gentle'],
    values: { ...LOUD, rise: 1 }
  },
  {
    name: 'Ridden hard, nothing round',
    tags: ['Mix', 'Loud'],
    values: { ...LOUD, ride: 90, round: 0 }
  },
  {
    name: 'The balance held',
    tags: ['Mix', 'Loud'],
    values: { ...LOUD, hold: 100 }
  },
  {
    name: 'The bands as one',
    tags: ['Mix', 'Clean'],
    values: { ...LOUD, together: 100 }
  },
  {
    name: 'The low end kept down',
    tags: ['Mix', 'Bass'],
    values: { ...LOUD, push_low: 6, fall: 200 }
  },
  {
    name: 'A drum bus held in',
    tags: ['Drums'],
    values: { ride: 60, rise: 3, fall: 80 }
  },
  {
    name: 'Before another ceiling',
    tags: ['Mix', 'Clean'],
    values: { ...LOUD, catch: 'Off' }
  }
]

mount((ui) => {
  const p = ui.p
  const learns = learner(ui)
  const [tabs, body] = groups(ui, [
    { name: 'Learn', handles: [p.aim] },
    { name: 'Ride', handles: [p.ride, p.round, p.rise, p.fall, p.catch, p.mix] },
    {
      name: 'Bands',
      handles: [p.push_low, p.push_middle, p.push_top, p.low_to, p.middle_to,
        p.hold]
    },
    {
      name: 'Timing',
      handles: [p.pace_low, p.pace_middle, p.pace_top, p.together]
    },
    {
      name: 'Gains',
      handles: [p.gains, p.auto_release, p.link_sides, p.link_strikes]
    }
  ], {
    render: (handle) => handle === p.aim
      ? learns
      : handle === p.catch
        ? menu(handle, { ui })
        : control(handle, { ui }),
    start: 1
  })
  return [
    glass(
      header(ui, { note: 'The kit\'s three ridden bands, alone' }),
      stage(
        levelled(ui,
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' })),
        limitPicture(ui, draw(ui), {
          label: 'The sound in three bands over the last seconds: each ' +
            'as it came in, dim, and as it went on, solid, with the ' +
            'mark its gain rides it towards, dashed, and where it now ' +
            'sits in the balance; under them what the ceiling took and ' +
            'the most of it, or how far over it the sound goes on. Drag ' +
            'up or down for Ride',
          taken: (at) => tookOf(at(ui.m.taken)),
          drag: { y: p.ride }
        }))),
    sheet(tabs, body, foot(ui, choice(p.hear, { ui })))
  ]
}, { presets: PRESETS })
