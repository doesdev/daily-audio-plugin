// Slow Clap's editor. The glass shows what only this plugin has: a
// crowd falling into step. Every voice is a thread from clap to clap,
// early claps above the beat's line and late ones under it, so a
// clatter is a spray of threads and agreement is all of them drawn
// into one, or into as many as there are camps. Under it the same
// claps stand where they are heard in time, left up and right down,
// each as tall as it is loud: a scatter of short strokes that closes
// into one tall one a beat.

import {
  mount, h, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, choice, menu, foot
} from './kit/kit.js'
import {
  SLOWEST_MS, crowd, heard, levelAgo, massed, said
} from './crowd.js'

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const THREADS = ['pull', 'pace', 'lead', 'camps']
const STARTS = ['scatter']
const CLAPS = ['voices']
const STROKES = ['first', 'fall', 'tone', 'width', 'gather']
const BEATS = ['beat', 'sync', 'repeats']

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const ruleOf = ({
  voices, repeats, scatter, pull, pace, lead, camps
}) => ({
  voices: Math.round(voices.plain),
  rounds: Math.round(repeats.plain),
  scatter: scatter.plain / 100,
  pull: pull.plain / 100,
  pace: pace.plain / 100,
  lead: lead.plain / 100,
  camps: camps.plain + 1
})

// The beat in ms: what the plugin last said, or before it has said
// anything the one set by hand.
const beatOf = (ui) =>
  ui.m.beat_now.value * SLOWEST_MS || ui.p.beat.plain

// What the page has seen of the sound coming in, for as long as a
// clap can still repeat it.
const KEEPS_MS = 30000
const watched = (seen, at, level) => [
  ...seen.filter((s) => s.at > at - KEEPS_MS), { at, level }
]

const draw = (ui) => {
  let seen = []
  return (pen) => {
    const { ctx, width, height } = pen
    const now = window.performance.now()
    seen = watched(seen, now, ui.m.input.value)
    const beatMs = beatOf(ui)
    const rule = ruleOf(ui.p)
    const rounds = crowd(rule)
    const claps = heard(rounds, {
      beatMs,
      first: ui.p.first.plain,
      fall: ui.p.fall.plain,
      width: ui.p.width.plain / 100,
      gather: ui.p.gather.plain / 100
    })
    const inkOf = (keys, rest) =>
      keys.includes(pen.touched) ? pen.accent : rest
    const font = fontOf()
    ctx.lineJoin = ctx.lineCap = 'round'

    const [left, right, top] = [78, width - 8, 34]
    const tall = (height - top) * 0.62
    const line = top + tall / 2
    const strokes = height - (height - top - tall - 26) / 2
    const reach = (height - top - tall - 26) / 2 - 1
    const long = Math.max(rule.rounds + 0.5, ...claps.map(({ at }) => at))
    const x = (beats) => left + beats / long * (right - left)
    // A crowd that has drifted past half a beat is drawn smaller.
    const most = Math.max(0.5,
      ...rounds.flatMap(({ off }) => off.map(Math.abs)))
    const y = (off) => line + off / most * (tall / 2 - 6)

    // In words: how it ends, and how long a beat is.
    ctx.font = `13px ${font}`
    ctx.textBaseline = 'alphabetic'
    ctx.textAlign = 'left'
    ctx.fillStyle = inkOf([...THREADS, ...STARTS], pen.ink)
    ctx.fillText(said(rounds, rule.camps), 0, 14)
    ctx.textAlign = 'right'
    ctx.fillStyle = inkOf(BEATS, pen.soft)
    ctx.fillText(`A beat is ${Math.round(beatMs)} ms`, right, 14)

    // The beat, dashed, as whatever came in is; and what lies either
    // side of it.
    ctx.strokeStyle = inkOf(BEATS, pen.line)
    ctx.lineWidth = 1
    rounds.forEach((_, k) => {
      ctx.beginPath()
      ctx.moveTo(x(k + 1), top)
      ctx.lineTo(x(k + 1), height)
      ctx.stroke()
    })
    ctx.strokeStyle = pen.soft
    ctx.setLineDash([2, 5])
    ctx.beginPath()
    ctx.moveTo(x(0), line)
    ctx.lineTo(right, line)
    ctx.stroke()
    ctx.setLineDash([])
    ctx.font = `11px ${font}`
    ctx.textBaseline = 'middle'
    ctx.textAlign = 'left'
    ctx.fillStyle = pen.soft
    ctx.fillText('Early', 0, top + 8)
    ctx.fillText('On the beat', 0, line)
    ctx.fillText('Late', 0, top + tall - 8)
    ctx.fillText('Left', 0, strokes - reach + 6)
    ctx.fillText('Right', 0, strokes + reach - 6)

    // A thread a voice, from the sound that set it off through each
    // of its claps.
    const lit = (beats) => levelAgo(seen, now, beats * beatMs)
    const points = (voice) => [[x(0), line],
      ...rounds.map(({ off }, k) => [x(k + 1), y(off[voice])])]
    const voices = rounds[0].off.map((_, voice) => points(voice))
    ctx.lineWidth = 1.25
    ctx.strokeStyle = inkOf(THREADS, pen.soft)
    voices.forEach(([from, ...rest]) => {
      ctx.beginPath()
      ctx.moveTo(...from)
      rest.reduce((a, b) => {
        const half = (a[0] + b[0]) / 2
        ctx.bezierCurveTo(half, a[1], half, b[1], ...b)
        return b
      }, from)
      ctx.stroke()
    })
    voices.forEach(([, ...each], v) => each.forEach(([px, py], k) => {
      ctx.beginPath()
      ctx.arc(px, py, 3 + 3 * lit(k + 1 + rounds[k].off[v]), 0, Math.PI * 2)
      ctx.fillStyle = inkOf(k ? CLAPS : [...CLAPS, ...STARTS], pen.ink)
      ctx.fill()
    }))
    // You: where it all starts.
    ctx.beginPath()
    ctx.arc(x(0), line, 5, 0, Math.PI * 2)
    ctx.lineWidth = 1.5
    ctx.strokeStyle = pen.ink
    ctx.setLineDash([3, 3])
    ctx.stroke()
    ctx.setLineDash([])

    // The rounds, counted.
    ctx.textAlign = 'center'
    ctx.fillStyle = inkOf(BEATS, pen.soft)
    const count = top + tall + 13
    rounds.forEach((_, k) => {
      const wide = ctx.measureText(String(k + 1)).width + 8
      ctx.clearRect(x(k + 1) - wide / 2, count - 8, wide, 16)
      ctx.fillText(String(k + 1), x(k + 1), count)
    })

    // The claps as they are heard.
    ctx.strokeStyle = pen.line
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(x(0), strokes)
    ctx.lineTo(right, strokes)
    ctx.stroke()
    const step = 3 / (x(1) - x(0))
    const stroke = (at, up, down, color) => {
      ctx.strokeStyle = color
      ctx.lineWidth = 2
      ctx.beginPath()
      ctx.moveTo(x(at), strokes - Math.min(1, up) * reach)
      ctx.lineTo(x(at), strokes + Math.min(1, down) * reach)
      ctx.stroke()
    }
    ctx.setLineDash([2, 4])
    stroke(0, 1, 1, pen.soft)
    ctx.setLineDash([])
    massed(claps, step).forEach((clap) =>
      stroke(clap.at, clap.left, clap.right, inkOf(STROKES, pen.ink)))
  }
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'Slow clap',
    tags: ['Drums', 'Slow'],
    values: { voices: 8, scatter: 70, pull: 60, pace: 2, gather: 60 }
  },
  {
    name: 'Settles into threes',
    tags: ['Rhythm'],
    values: {
      camps: 'Threes',
      voices: 12,
      scatter: 100,
      pull: 100,
      pace: 0,
      repeats: 12,
      beat: 450
    }
  },
  {
    name: 'Comes undone',
    tags: ['Slow'],
    values: {
      scatter: 5, pull: -40, pace: 4, lead: 0, beat: 250, repeats: 10
    }
  },
  {
    name: 'Quick flurry',
    tags: ['Quick'],
    values: {
      beat: 120, scatter: 90, pull: 80, repeats: 6, fall: -3, width: 100
    }
  },
  {
    name: 'Never quite agrees',
    tags: ['Slow'],
    values: { pull: 20, pace: 6, scatter: 60, gather: 0, fall: -2.5 }
  },
  {
    name: 'Rolling fours, in time',
    tags: ['Drums', 'Rhythm'],
    values: {
      sync: '1/4',
      camps: 'Fours',
      voices: 12,
      scatter: 100,
      pull: 100,
      pace: 0.5,
      lead: 40,
      first: -8
    }
  }
]

// The note under the name says which way the crowd is going.
const going = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.pull.plain < 0
      ? 'A crowd of echoes, coming undone'
      : 'A crowd of echoes, falling into step'
  }
  ui.p.pull.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: going(ui) }),
    stage(
      readouts(
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'A thread for each voice from clap to clap, early ones ' +
          'above the line of the beat and late ones under it, drawing ' +
          'together as they fall into step; under them the claps as ' +
          'they are heard, left up and right down. Drag across for ' +
          'Scatter, up for Pull',
        drag: { x: ui.p.scatter, y: ui.p.pull }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Crowd',
        handles: [ui.p.voices, ui.p.scatter, ui.p.pace, ui.p.pull]
      },
      {
        name: 'Beat',
        handles: [ui.p.sync, ui.p.beat, ui.p.repeats, ui.p.lead]
      },
      {
        name: 'Sound',
        handles: [ui.p.fall, ui.p.tone, ui.p.width, ui.p.gather]
      },
      {
        name: 'Level',
        handles: [ui.p.first, ui.p.mix, ui.p.output]
      }
    ], {
      render: (handle) => handle === ui.p.sync
        ? menu(handle, { ui })
        : value(handle, {
          ui, bipolar: handle === ui.p.output
        })
    }),
    foot(ui, choice(ui.p.camps, { ui })))
], { presets: PRESETS })
