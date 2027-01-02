// Kit Ceiling's editor. The glass shows the peaks about the ceiling
// over a stretch from 4 seconds to all since it was opened: as they came to it, dim, and as
// they went on, solid, with the ceiling dashed across them. Under it,
// what was taken off, hanging from a line of its own at a larger scale
// with a thin line at the most that was taken, and in words that most,
// what is taken now, the highest true peak since play started and how
// the ceiling is held, playing and in a file, the file's in yellow
// where it is not what is heard.

import {
  mount, glass, header, stage, levelled, meter, sheet, groups,
  control, choice, foot
} from './kit/kit.js'
import {
  dbOf, footWords, heldWays, learner, levelLane, limitPicture, takenHang,
  waySaidAt, wordsAt
} from './kit/limit.js'

// What each way past Light costs to play, as so many times Light, at
// 48 kHz (`docs/performance.md`).
const COSTS = [3, 5, 14]
// What the true peak is sent across, in dB (`kit::level::PEAK_SPAN`).
const [LEAST, MOST] = [-60, 6]
// How much taken the line under the peaks shows at its foot, in dB.
const TAKEN_DB = 9

// How much lower a moment went on than it came, in dB.
const tookIn = (ui) => (at) => {
  const [came, went] = [at(ui.m.came), at(ui.m.went)]
  return came > 0 && went > 0 ? Math.max(0, dbOf(came) - dbOf(went)) : 0
}

const draw = (ui) => (pen) => {
  const { width, height, touched } = pen
  const playing = pen.past(ui.m.input).some((f) => f > 0)
  const came = playing ? pen.past(ui.m.came) : []
  const went = playing ? pen.past(ui.m.went) : []
  const took = playing ? pen.past(tookIn(ui)) : []
  const ceiling = ui.p.output.plain
  const between = ui.p.true_peak.plain > 0.5
  pen.ctx.textBaseline = 'alphabetic'

  const [below, takenTall] = [18, 58]
  const base = height - below - takenTall - 12
  const named = wordsAt(pen, 'Ceiling', 0, 12, { weight: 500, color: pen.ink })
  wordsAt(pen, `${ceiling.toFixed(1)} dB, ` +
    (between ? 'true peak' : 'by the sample'), named + 8, 12,
  { color: touched === 'output' ? pen.accent : pen.soft })
  waySaidAt(ui, pen, '', width, 12,
    touched === 'tones' ? pen.accent : pen.soft)
  levelLane(pen, { left: 0, right: width, top: 20, bottom: base }, {
    name: 'Ceiling',
    came,
    went,
    took,
    mark: ceiling,
    taking: touched === 'gain_in',
    marking: touched === 'output'
  })

  const now = tookIn(ui)((meter) => meter.peak)
  const line = base + 12
  const after = wordsAt(pen, 'Taken', 0, line + 12,
    { weight: 500, color: pen.ink })
  if (playing) {
    const kept = pen.mostAt(after + 8, line + 12)
    wordsAt(pen, now > 0.05 ? `${now.toFixed(1)} dB now` : 'nothing now',
      after + kept + 20, line + 12,
      {
        color: ['release', 'auto_release'].includes(touched)
          ? pen.accent
          : pen.soft
      })
  }
  const highest = ui.m.highest.value
  if (highest > 0) {
    const db = LEAST + highest * (MOST - LEAST)
    wordsAt(pen, `${db.toFixed(1)} dB true peak at the highest`, width,
      line + 12, { right: true })
  }
  takenHang(pen, {
    left: 0, right: width, top: line + 18, bottom: line + takenTall
  }, took.map((db) => db === null ? null : 1 - db / 60), {
    name: 'Taken', came, went, held: ['release', 'auto_release'].includes(touched), span: TAKEN_DB
  })
  footWords(pen, playing
    ? 'Dim: the peaks as they come to the ceiling. Solid: as they go on. ' +
      'Dashed: the ceiling.'
    : 'Play something: its peaks and what the ceiling takes are drawn here.')
}

const PRESETS = [
  {
    name: 'A master, a decibel down',
    tags: ['Mix', 'Clean'],
    values: { output: -1 }
  },
  {
    name: 'The least change, and all of its work in the file',
    tags: ['Mix', 'Clean'],
    values: { output: -1, playing: 'Fair', follow: false, file: 'Pristine' }
  },
  {
    name: 'As good as it gets, played too',
    tags: ['Mix', 'Clean'],
    values: { output: -1, playing: 'Pristine' }
  },
  {
    name: 'Clean under a long bass',
    tags: ['Bass', 'Clean'],
    values: { output: -1, release: 150 }
  },
  {
    name: 'A safety on a bus',
    tags: ['Bus'],
    values: { output: -0.3, true_peak: false, ahead: 1 }
  }
]

mount((ui) => {
  const p = ui.p
  const learns = learner(ui)
  const [tabs, body] = groups(ui, [
    { name: 'Learn', handles: [p.aim] },
    { name: 'Ceiling', handles: [p.playing, p.output, p.true_peak] },
    { name: 'Release', handles: [p.release, p.auto_release] },
    { name: 'Gains', handles: [p.gains, p.link_sides, p.link_strikes] }
  ], {
    render: (handle) => handle === p.aim
      ? learns
      : handle === p.playing
        ? heldWays(ui, COSTS)
        : control(handle, { ui }),
    start: 1
  })
  return [
    glass(
      header(ui, { note: 'The kit\'s ceiling, alone' }),
      stage(
        levelled(ui,
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' })),
        limitPicture(ui, draw(ui), {
          label: 'The peaks over the last seconds, as they came to the ' +
            'ceiling, dim, and as they went on, solid, with the ceiling ' +
            'dashed; under them what was taken off, the most of it, and ' +
            'the highest true peak. Drag up or down for Ceiling',
          taken: tookIn(ui),
          drag: { y: p.output }
        }))),
    sheet(
      tabs, body,
      foot(ui, choice(p.hear, { ui })))
  ]
}, { presets: PRESETS })
