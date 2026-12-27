// Stillglow's editor. The glass shows the harmonics the valve gives
// a note, the second to the ninth, as a ladder of columns: filled to
// where they stand now, with a dashed mark where Moving would put
// each and a solid one where Held would. A pentode run straight gives
// the odd ones alone; as a note holds still and the valve leans, the
// even ones climb in between. Along the foot of the glass, how still
// the pitch has been over the last four seconds, in columns. With no
// sound playing, the same is drawn for a phrase made up to show these
// settings: a run, then a held note with vibrato, then a rest.

import {
  mount, glass, header, stage, levelled, meter, picture, sheet, values,
  value, choice, foot, follows, h, stillness, tubeCurve
} from './kit/kit.js'
import { PHRASE_SECS, ladder, leanAt, modelPhrase, pushAt } from './glow.js'

// What each held setting turns purple.
const MOVES = ['moving']
const HOLDS = ['held', 'lean']
const STILLS = ['settle', 'let_go', 'steady', 'rests']
const SHAPES = ['gain_in', 'tube_stage', 'tube_bias', 'tube_grid']

// The ladder's floor: a harmonic this far under its note is not drawn.
const FLOOR_DB = -72
// The meters' floor, as kit::level has it.
const METER_FLOOR_DB = -60
// The level a tone is drawn at with no sound playing.
const RESTING_LEVEL = 0.25

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// The stillness over what is drawn: the meter's last seconds while
// sound plays, or the made-up phrase.
const history = (ui, pen) => {
  const stills = pen.trail(ui.m.still)
  if (pen.signal && stills.length > 8) {
    return { live: true, stills, now: ui.m.still.value }
  }
  const phrase = modelPhrase({
    settle: ui.p.settle.plain,
    letGo: ui.p.let_go.plain,
    steady: ui.p.steady.plain,
    rests: ui.p.rests.plain
  }, stillness)
  const held = phrase.find((p) => p.t >= 3.4)
  return { live: false, stills: phrase.map((p) => p.still), now: held.still }
}

// The level the ladder is worked out at: the peak going in, pushed by
// Input, or a tone at a quarter of full scale while nothing plays.
const levelOf = (ui, live) => {
  const gainIn = Math.pow(10, ui.p.gain_in.plain / 20)
  const peak = live
    ? Math.pow(10, METER_FLOOR_DB * (1 - ui.m.input.value) / 20)
    : RESTING_LEVEL
  return Math.max(peak, 0.01) * gainIn
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const touched = pen.touched
  const [left, right] = [44, width - 16]
  const [top, floor] = [30, height - 26]
  const strip = Math.max(20, (floor - top) * 0.16)
  const ladderFloor = floor - strip - 24
  const { live, stills, now } = history(ui, pen)

  // The valve as set, and what Moving, Held and now make of a tone.
  const stage = ui.p.tube_stage.plain
  const bias = ui.p.tube_bias.plain / 100
  const grid = ui.p.tube_grid.plain / 100
  const level = levelOf(ui, live)
  const [moving, held, lean] =
    [ui.p.moving.plain, ui.p.held.plain, ui.p.lean.plain]
  const at = (still) => ladder(tubeCurve, level, pushAt(moving, held, still),
    bias, leanAt(lean, still), grid, stage)
  const rungs = { moving: at(0), held: at(1), now: at(now) }

  const y = (db) => {
    const share = Math.min(1, Math.max(0, (db - FLOOR_DB) / -FLOOR_DB))
    return ladderFloor - (ladderFloor - top) * share
  }

  // The scale: every 24 dB, a hairline and its number.
  ctx.lineWidth = 1
  ctx.font = `12px ${font}`
  ;[0, -24, -48, -72].forEach((db) => {
    const line = Math.round(y(db)) + 0.5
    ctx.strokeStyle = pen.line
    ctx.beginPath()
    ctx.moveTo(left, line)
    ctx.lineTo(right, line)
    ctx.stroke()
    ctx.fillStyle = pen.soft
    const said = `${db}`
    ctx.fillText(said, left - 8 - ctx.measureText(said).width, line + 4)
  })

  // The ladder: a slot for each harmonic, the column filled to now,
  // a dashed mark for Moving and a solid one for Held.
  const slot = (right - left) / rungs.now.length
  rungs.now.forEach((db, k) => {
    const centre = left + slot * (k + 0.5)
    const half = Math.min(18, slot * 0.22)
    const shaping = SHAPES.includes(touched)
    ctx.fillStyle = shaping ? pen.accent : pen.ink
    const tip = y(db)
    if (tip < ladderFloor - 1) {
      ctx.fillRect(Math.round(centre - half), tip, Math.round(half * 2),
        ladderFloor - tip)
    }
    const mark = (dbAt, keys, dashed) => {
      const on = keys.includes(touched)
      ctx.strokeStyle = on ? pen.accent : (dashed ? pen.soft : pen.ink)
      ctx.lineWidth = on ? 2 : 1.5
      ctx.setLineDash(dashed ? [3, 3] : [])
      const line = Math.round(y(dbAt)) + 0.5
      ctx.beginPath()
      ctx.moveTo(centre - half - 7, line)
      ctx.lineTo(centre + half + 7, line)
      ctx.stroke()
      ctx.setLineDash([])
    }
    mark(rungs.moving[k], MOVES, true)
    mark(rungs.held[k], HOLDS, false)
    // Which harmonic, under it: the even ones in ink, as they are
    // what a held note brings.
    const n = `${k + 2}`
    ctx.fillStyle = (k + 2) % 2 ? pen.soft : pen.ink
    ctx.font = `500 13px ${font}`
    ctx.fillText(n, centre - ctx.measureText(n).width / 2, ladderFloor + 15)
  })

  // The strip: how still the pitch has been, in columns with gaps.
  const stripTop = floor - strip
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, Math.round(floor) + 0.5)
  ctx.lineTo(right, Math.round(floor) + 0.5)
  ctx.stroke()
  const stilling = STILLS.includes(touched)
  ctx.fillStyle = stilling ? pen.accent : pen.soft
  const columns = Math.max(1, Math.floor((right - left) / 6))
  for (let c = 0; c < columns; c++) {
    const still = stills[Math.floor(c / columns * stills.length)] ?? 0
    const tall = (floor - stripTop - 2) * Math.min(1, Math.max(0, still))
    if (tall < 1) continue
    ctx.fillRect(Math.round(left + (right - left) * c / columns),
      floor - tall, 3, tall)
  }

  // What is shown, top left, and what the strip is, at the foot. A
  // narrow glass gets the shorter words, never words over words.
  ctx.font = `500 13px ${font}`
  ctx.fillStyle = pen.ink
  const glow = `Glow ${Math.round(now * 100)}%`
  ctx.fillText(glow, left, 16)
  const room = right - left - ctx.measureText(glow).width - 16
  ctx.font = `12px ${font}`
  ctx.fillStyle = pen.soft
  const key = ['Dashed: moving   Solid: held   Filled: now',
    'Dashed: moving   Solid: held', '']
    .find((said) => ctx.measureText(said).width <= room)
  ctx.fillText(key, right - ctx.measureText(key).width, 16)
  ctx.font = `500 13px ${font}`
  const end = live ? 'Now' : 'End'
  const endWide = ctx.measureText(end).width
  ctx.font = `12px ${font}`
  const said = [
    live
      ? 'How still, the last four seconds'
      : `How still: a run, a held note and a rest, ${PHRASE_SECS} seconds`,
    live ? 'How still' : 'A run, a held note and a rest',
    'How still',
    ''
  ].find((words) => ctx.measureText(words).width <= right - left - endWide - 16)
  ctx.fillText(said, left, height - 8)
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  ctx.fillText(end, right - endWide, height - 8)
}

const PRESETS = [
  {
    name: 'Lead line: runs clear, long notes bloom',
    tags: ['Lead'],
    values: { moving: 0, held: 12, lean: 50, settle: 600, let_go: 120 }
  },
  {
    name: 'Vocal: a warm swell on held vowels',
    tags: ['Voice'],
    values: {
      moving: 3,
      held: 9,
      lean: 35,
      settle: 900,
      let_go: 200,
      steady: 80,
      tube_stage: 'Triode',
      tube_bloom: 25,
      mix: 70
    }
  },
  {
    name: 'Held notes burn',
    tags: ['Strong'],
    values: {
      moving: 6,
      held: 22,
      lean: 80,
      settle: 400,
      let_go: 60,
      tube_stage: 'Triode',
      tube_grid: 40
    }
  },
  {
    name: 'A guitar glows with the singer',
    tags: ['Guitar', 'Follows'],
    values: { key: 1, moving: 0, held: 15, lean: 60, settle: 500 }
  }
]

// The note under the name says whose notes are listened to.
const listening = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'It glows on the sidechain\'s held notes'
      : 'A valve that blooms while the note holds still'
  }
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: listening(ui) }),
    stage(
      levelled(ui,
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'The harmonics the valve gives a note, the second to ' +
          'the ninth: each column filled to where it stands now, ' +
          'dashed where Moving puts it and solid where Held does. ' +
          'Along the foot, how still the pitch has been. Drag across ' +
          'for Lean, up for Held',
        drag: { x: ui.p.lean, y: ui.p.held }
      }))),
  sheet(
    values(
      value(ui.p.moving, { ui }),
      value(ui.p.held, { ui }),
      value(ui.p.lean, { ui }),
      value(ui.p.settle, { ui }),
      value(ui.p.let_go, { ui }),
      value(ui.p.steady, { ui }),
      value(ui.p.mix, { ui })),
    foot(ui, choice(ui.p.rests, { ui }), follows(ui)))
], { presets: PRESETS })
