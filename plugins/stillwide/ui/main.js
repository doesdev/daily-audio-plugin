// Stillwide's editor. The glass shows the last four seconds: the note
// being played, dashed, as a line that climbs and falls with its
// pitch, and under it the width it was given, as columns that open
// above and below a centre line, as far as the sides were opened. A
// run keeps them shut near Moving; a note that holds opens them
// toward Held over Settle, and the next note closes them over Let go.
// Round a held note, the band Steady allows it to waver in. With no
// sound playing, the same is drawn for a phrase made up to show these
// settings: a run, then a held note with vibrato, then a rest.

import {
  mount, glass, header, stage, column, listen, readouts, meter, picture,
  sheet, groups, value, menu, control, foot, follows, stands, h, stillness,
  sidesBy, sidesSpread
} from './kit/kit.js'
import { PHRASE_SECS, WIDEST, hzOfNote, modelPhrase } from './wide.js'

// What each held setting turns purple.
const FAN = ['moving', 'held', 'settle', 'let_go', 'rests', 'spread',
  'sides_by', 'sides_further']
const BAND = ['steady']

const fontOf = () =>
  getComputedStyle(document.body).fontFamily || 'sans-serif'

const percent = (x) => `${Math.round(x)}%`

// The settings the phrase is worked out with.
const settingsOf = (ui) => ({
  moving: ui.p.moving.plain,
  held: ui.p.held.plain,
  settle: ui.p.settle.plain,
  letGo: ui.p.let_go.plain,
  steady: ui.p.steady.plain,
  rests: ui.p.rests.plain
})

// What to draw: the meters' last seconds while sound plays, or the
// made-up phrase. Each point is `{ hz, width, still, middle }` along
// the time drawn, `hz` null where there is no note and `width` in
// percent.
const history = (ui, pen) => {
  const notes = pen.trail(ui.m.note)
  const widths = pen.trail(ui.m.width)
  const stills = pen.trail(ui.m.still)
  if (pen.signal && notes.length > 8) {
    return {
      live: true,
      points: notes.map((f, i) => ({
        hz: f > 0 ? hzOfNote(f) : null,
        width: (widths[i] ?? 0) * WIDEST,
        still: stills[i] ?? 0,
        middle: null
      }))
    }
  }
  return {
    live: false,
    points: modelPhrase(settingsOf(ui), stillness).map((p) => ({
      hz: p.hz,
      width: p.width,
      still: p.still,
      middle: p.middle === null ? null : 440 * Math.pow(2, p.middle / 1200)
    }))
  }
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'
  const font = fontOf()
  const [left, right] = [16, width - 104]
  const [top, floor] = [30, height - 26]
  const { live, points } = history(ui, pen)
  const n = points.length
  const x = (i) => left + (right - left) * i / Math.max(1, n - 1)
  const touched = pen.touched

  // The fan: the lower two thirds of the glass, about a centre line,
  // opened as far either way as the sides were made.
  const fanTop = top + (floor - top) * 0.34
  const centre = (fanTop + floor) / 2
  const reach = (floor - fanTop) / 2 - 2
  const open = (w) => reach * Math.max(0, Math.min(w, WIDEST)) / WIDEST

  // Moving and Held, each as a pair of rules either side of the
  // centre, with their values beside the upper one, the two labels
  // kept apart when the rules are close.
  const [moving, held] = [ui.p.moving.plain, ui.p.held.plain]
  const apart = 34
  const gap = Math.abs(open(moving) - open(held))
  const nudge = gap < apart ? (apart - gap) / 2 : 0
  const wider = held >= moving ? 'held' : 'moving'
  const rule = (key, w, name) => {
    const on = touched === key
    ctx.strokeStyle = on ? pen.accent : pen.line
    ctx.lineWidth = 1
    ;[-1, 1].forEach((way) => {
      const line = Math.round(centre + way * open(w)) + 0.5
      ctx.beginPath()
      ctx.moveTo(left, line)
      ctx.lineTo(right, line)
      ctx.stroke()
    })
    const label = centre - open(w) + (key === wider ? -nudge : nudge)
    ctx.fillStyle = on ? pen.accent : pen.soft
    ctx.font = `12px ${font}`
    ctx.fillText(name, right + 12, label - 3)
    ctx.fillStyle = on ? pen.accent : pen.ink
    ctx.font = `500 13px ${font}`
    ctx.fillText(percent(w), right + 12, label + 13)
  }
  rule('moving', moving, 'Moving')
  rule('held', held, 'Held')

  // The centre itself: what mono hears, which nothing here touches.
  ctx.strokeStyle = pen.soft
  ctx.setLineDash([2, 4])
  ctx.beginPath()
  ctx.moveTo(left, Math.round(centre) + 0.5)
  ctx.lineTo(right, Math.round(centre) + 0.5)
  ctx.stroke()
  ctx.setLineDash([])

  // The width, in columns with gaps, opened above and below; none
  // where it is shut, so the centre shows through.
  ctx.fillStyle = FAN.includes(touched) ? pen.accent : pen.ink
  const columns = Math.max(1, Math.floor((right - left) / 6))
  for (let c = 0; c < columns; c++) {
    const p = points[Math.floor(c / columns * n)]
    const half = open(p.width)
    if (half < 2) continue
    const px = Math.round(left + (right - left) * c / columns)
    ctx.fillRect(px, centre - half, 3, half - 1)
    ctx.fillRect(px, centre + 1, 3, half - 1)
  }

  // The note, over the fan, in the upper part of the glass: its pitch
  // on a scale that fits what is drawn, an octave at least.
  const heard = points.filter((p) => p.hz)
  if (heard.length) {
    const cents = (hz) => 1200 * Math.log2(hz / 440)
    const all = heard.map((p) => cents(p.hz))
    const [lo, hi] = [Math.min(...all), Math.max(...all)]
    const span = Math.max(1200, hi - lo + 400)
    const middle = (lo + hi) / 2
    const noteTop = top + 6
    const noteBottom = fanTop - 10
    const noteY = (hz) => noteBottom -
      (noteBottom - noteTop) * ((cents(hz) - middle) / span + 0.5)

    // Round a held note, the band Steady lets it waver in.
    const steady = ui.p.steady.plain
    const banding = BAND.includes(touched)
    ctx.strokeStyle = banding ? pen.accent : pen.soft
    ctx.lineWidth = banding ? 1.5 : 1
    ;[-1, 1].forEach((way) => {
      ctx.beginPath()
      let drawing = false
      points.forEach((p, i) => {
        const at = p.middle ?? (live ? p.hz : null)
        // Only once the note has held half way to Held.
        if (!at || !p.hz || p.still < 0.5) {
          drawing = false
          return
        }
        const y = noteY(at * Math.pow(2, way * steady / 1200))
        if (drawing) ctx.lineTo(x(i), y)
        else ctx.moveTo(x(i), y)
        drawing = true
      })
      ctx.stroke()
    })

    // The note itself, dashed: what went in.
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 2
    ctx.setLineDash([2, 4])
    ctx.beginPath()
    let drawing = false
    points.forEach((p, i) => {
      if (!p.hz) {
        drawing = false
        return
      }
      const y = noteY(p.hz)
      if (drawing) ctx.lineTo(x(i), y)
      else ctx.moveTo(x(i), y)
      drawing = true
    })
    ctx.stroke()
    ctx.setLineDash([])
  }

  // The width now, top left, and what is drawn, at the foot.
  const now = points[n - 1]
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  ctx.fillText(`Width ${percent(now.width)}`, left, 16)
  ctx.font = `12px ${font}`
  ctx.fillStyle = pen.soft
  const said = live
    ? 'The last four seconds'
    : `A run, a held note and a rest: ${PHRASE_SECS} seconds`
  ctx.fillText(said, left, height - 8)
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  const end = live ? 'Now' : 'End'
  ctx.fillText(end, right - ctx.measureText(end).width, height - 8)
}

const PRESETS = [
  {
    name: 'Lead vocal: long notes open out',
    tags: ['Voice'],
    values: {
      moving: 0, held: 60, settle: 600, let_go: 150, steady: 70, spread: 9
    }
  },
  {
    name: 'Solo line: tight runs, wide holds',
    tags: ['Lead'],
    values: {
      moving: 10, held: 85, settle: 350, let_go: 60, steady: 40, spread: 6
    }
  },
  {
    name: 'Slow bloom, smeared wide',
    tags: ['Slow'],
    values: {
      moving: 0, held: 100, settle: 2500, let_go: 400, spread: 28,
      sides_from: 150
    }
  },
  {
    name: 'Always a little wide, more when held',
    tags: ['Gentle'],
    values: { moving: 30, held: 80, settle: 800, rests: 'Held' }
  },
  {
    name: 'A pad opens with the singer',
    tags: ['Pads', 'Follows'],
    values: { key: 1, moving: 5, held: 90, settle: 500, spread: 18 }
  },
  {
    name: 'Picked strings, wide and tight',
    tags: ['Guitar', 'Wide'],
    values: {
      moving: 20, held: 90, settle: 300, spread: 12, sides_by: 'Pitch'
    }
  },
  {
    name: 'Held notes wide, no colour',
    tags: ['Voice', 'Wide'],
    values: { moving: 0, held: 90, settle: 500, sides_further: 'Turn' }
  }
]

// The note under the name says whose notes are listened to.
const listening = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'It opens on the sidechain\'s held notes'
      : 'It opens out while the note holds still'
  }
  ui.p.key.on(show)
  show()
  return note
}

const settings = (ui) => {
  const made = sidesBy(ui)
  return sheet(
    groups(ui, [
      {
        name: 'Stillness',
        handles: [ui.p.moving, ui.p.held, ui.p.settle, ui.p.let_go,
          ui.p.steady, ui.p.mix]
      },
      {
        name: 'Width',
        handles: [ui.p.spread, made, ui.p.balance,
          ui.p.sides_from, ui.p.output]
      }
    ], {
      render: (handle) => {
        if (handle === made) return menu(handle, { ui })
        if (handle === ui.p.spread) {
          return sidesSpread(ui, value(handle, { ui }))
        }
        return [ui.p.output, ui.p.balance].includes(handle)
          ? value(handle, { ui, bipolar: true })
          : control(handle, { ui })
      }
    }),
    foot(ui, ...stands(ui), follows(ui)))
}

mount((ui) => [
  glass(
    header(ui, { note: listening(ui) }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        readouts(
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' }))),
      picture(ui, draw(ui), {
        label: 'The last four seconds: the note played, dashed, and ' +
          'under it the width it was given, columns opened above and ' +
          'below the centre as far as the sides were made, between ' +
          'Moving and Held. Drag across for Settle, up for Held',
        drag: { x: ui.p.settle, y: ui.p.held }
      }))),
  settings(ui)
], { presets: PRESETS })
