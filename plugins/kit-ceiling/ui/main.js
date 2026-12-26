// Kit Ceiling's editor. The glass shows the peaks about the ceiling
// over the last four seconds: as they came to it, dim, and as they went
// on, solid, with the ceiling dashed across them. Under it, what was
// taken off, hanging from a line of its own at a larger scale, and in
// words the highest true peak since play started and how the ceiling
// is held, playing and in a file, the file's in yellow where it is not
// what is heard.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values,
  control, choice, foot
} from './kit/kit.js'
import {
  dbOf, footWords, heldWays, levelLane, takenHang, waySaidAt, wordsAt
} from './kit/limit.js'

// What each way past Light costs to play, as so many times Light, at
// 48 kHz (`docs/performance.md`).
const COSTS = [4, 9, 26]
// What the true peak is sent across, in dB (`kit::level::PEAK_SPAN`).
const [LEAST, MOST] = [-60, 6]
// How much taken the line under the peaks shows at its foot, in dB.
const TAKEN_DB = 9

const draw = (ui) => (pen) => {
  const { width, height, touched } = pen
  const playing = pen.trail(ui.m.input).some((f) => f > 0)
  const came = playing ? pen.trail(ui.m.came) : []
  const went = playing ? pen.trail(ui.m.went) : []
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
    came,
    went,
    mark: ceiling,
    taking: touched === 'gain_in',
    marking: touched === 'output'
  })

  // How much lower each moment went on than it came.
  const taken = came.map((c, i) =>
    1 - (c > 0 && went[i] > 0 ? Math.max(0, dbOf(c) - dbOf(went[i])) : 0) / 60)
  const now = taken.length ? -dbOf(taken[taken.length - 1]) : 0
  const line = base + 12
  const after = wordsAt(pen, 'Taken', 0, line + 12,
    { weight: 500, color: pen.ink })
  if (playing) {
    wordsAt(pen, now > 0.05 ? `${now.toFixed(1)} dB now` : 'nothing now',
      after + 8, line + 12,
      { color: touched === 'release' ? pen.accent : pen.soft })
  }
  const highest = ui.m.highest.value
  if (highest > 0) {
    const db = LEAST + highest * (MOST - LEAST)
    wordsAt(pen, `${db.toFixed(1)} dB true peak at the highest`, width,
      line + 12, { right: true })
  }
  takenHang(pen, {
    left: 0, right: width, top: line + 18, bottom: line + takenTall
  }, taken, { held: touched === 'release', span: TAKEN_DB })
  footWords(pen, playing
    ? 'Dim: the peaks as they come to the ceiling. Solid: as they go on. ' +
      'Dashed: the ceiling.'
    : 'Play something: its peaks and what the ceiling takes are drawn here.')
}

const PRESETS = [
  { name: 'A master, a decibel down', values: { output: -1 } },
  {
    name: 'The least change, and all of its work in the file',
    values: { output: -1, playing: 'Fair', follow: false, file: 'Pristine' }
  },
  {
    name: 'As good as it gets, played too',
    values: { output: -1, playing: 'Pristine' }
  },
  {
    name: 'Clean under a long bass',
    values: { output: -1, release: 150 }
  },
  {
    name: 'A safety on a bus',
    values: { output: -0.3, true_peak: false, ahead: 1 }
  }
]

mount((ui) => {
  const p = ui.p
  return [
    glass(
      header(ui, { note: 'The kit\'s ceiling, alone' }),
      stage(
        levelled(ui,
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' })),
        picture(ui, draw(ui), {
          label: 'The peaks over the last four seconds, as they came to ' +
            'the ceiling, dim, and as they went on, solid, with the ' +
            'ceiling dashed; under them what was taken off, and the ' +
            'highest true peak. Drag up or down for Ceiling',
          drag: { y: p.output }
        }))),
    sheet(
      values(
        ...heldWays(ui, COSTS),
        control(p.output, { ui }),
        control(p.release, { ui }),
        control(p.true_peak, { ui })),
      foot(ui, choice(p.hear, { ui })))
  ]
}, { presets: PRESETS })
