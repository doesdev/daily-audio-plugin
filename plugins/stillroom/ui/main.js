// Stillroom's editor. The glass shows the last four seconds: the note
// being played, dashed, as a line that climbs and falls with its
// pitch, and behind it the room it was given, in columns as tall as
// the room was long. A run keeps the columns low at Moving; a note
// that holds grows them toward Held over Settle, and the next note
// cuts them back over Let go. Round a held note, the band Steady
// allows it to waver in. With no sound playing, the same is drawn for
// a phrase made up to show these settings: a run, then a held note
// with vibrato, then a rest.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, groups,
  value, control, choice, foot, follows, h, stillness, eitherSide
} from './kit/kit.js'
import {
  PHRASE_SECS, hzOfNote, modelPhrase, roomFraction
} from './still.js'

// What each held setting turns purple.
const ROOM = ['moving', 'held', 'settle', 'let_go', 'rests']
const BAND = ['steady']

const fontOf = () =>
  getComputedStyle(document.body).fontFamily || 'sans-serif'

const seconds = (s) => (s < 10 ? s.toFixed(2) : s.toFixed(1)) + ' s'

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
// made-up phrase. Each point is `{ hz, decay, still, middle }` along the
// time drawn, `hz` null where there is no note.
const history = (ui, pen) => {
  const notes = pen.trail(ui.m.note)
  const rooms = pen.trail(ui.m.room)
  const stills = pen.trail(ui.m.still)
  if (pen.signal && notes.length > 8) {
    const longest = Math.log(60 / 0.2)
    return {
      live: true,
      points: notes.map((f, i) => ({
        hz: f > 0 ? hzOfNote(f) : null,
        decay: 0.2 * Math.exp((rooms[i] ?? 0) * longest),
        still: stills[i] ?? 0,
        middle: null
      }))
    }
  }
  return {
    live: false,
    points: modelPhrase(settingsOf(ui), stillness).map((p) => ({
      hz: p.hz,
      decay: p.decay,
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
  const [left, right] = [16, width - 112]
  const [top, floor] = [30, height - 26]
  const { live, points } = history(ui, pen)
  const n = points.length
  const x = (i) => left + (right - left) * i / Math.max(1, n - 1)
  // The room's length, up the whole height on the Room meter's scale.
  const roomY = (s) => floor - (floor - top) * roomFraction(s)
  const touched = pen.touched

  // Moving and Held, as two rules across with their values beside,
  // the two labels kept apart when the rules are close.
  const [moving, held] = [ui.p.moving.plain, ui.p.held.plain]
  const [yMoving, yHeld] = [roomY(moving), roomY(held)]
  const apart = 36
  const gap = Math.abs(yMoving - yHeld)
  const spread = gap < apart ? (apart - gap) / 2 : 0
  const upper = yHeld <= yMoving ? 'held' : 'moving'
  const rule = (key, s, name, y) => {
    const on = touched === key
    const line = Math.round(y) + 0.5
    ctx.strokeStyle = on ? pen.accent : pen.line
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(left, line)
    ctx.lineTo(right, line)
    ctx.stroke()
    const label = y + (key === upper ? -spread : spread)
    ctx.fillStyle = on ? pen.accent : pen.soft
    ctx.font = `12px ${font}`
    ctx.fillText(name, right + 12, label - 3)
    ctx.fillStyle = on ? pen.accent : pen.ink
    ctx.font = `500 13px ${font}`
    ctx.fillText(seconds(s), right + 12, label + 13)
  }
  rule('moving', moving, 'Moving', yMoving)
  rule('held', held, 'Held', yHeld)

  // The room, in columns with gaps: as tall as it was long.
  const shaping = ROOM.includes(touched)
  ctx.fillStyle = shaping ? pen.accent : pen.ink
  const columns = Math.max(1, Math.floor((right - left) / 6))
  for (let c = 0; c < columns; c++) {
    const p = points[Math.floor(c / columns * n)]
    const y = roomY(p.decay)
    const px = Math.round(left + (right - left) * c / columns)
    ctx.fillRect(px, y, 3, floor - y)
  }

  // The note, over the columns, in the upper part of the glass: its
  // pitch on a scale that fits what is drawn, an octave at least.
  const heard = points.filter((p) => p.hz)
  if (heard.length) {
    const cents = (hz) => 1200 * Math.log2(hz / 440)
    const all = heard.map((p) => cents(p.hz))
    const [lo, hi] = [Math.min(...all), Math.max(...all)]
    const span = Math.max(1200, hi - lo + 400)
    const middle = (lo + hi) / 2
    const noteTop = top + 6
    const noteBottom = top + (floor - top) * 0.55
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

  // The room now, top left, and what is drawn, at the foot.
  const now = points[n - 1]
  ctx.fillStyle = pen.ink
  ctx.font = `500 13px ${font}`
  ctx.fillText(`Room ${seconds(now.decay)}`, left, 16)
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
    name: 'Voice: runs dry, long notes bloom',
    tags: ['Voice'],
    values: {
      mix: 30, moving: 0.6, held: 6, settle: 600, let_go: 150, steady: 70
    }
  },
  {
    name: 'Lead line halo',
    tags: ['Lead'],
    values: {
      mix: 35, moving: 0.4, held: 12, settle: 400, let_go: 80, steady: 40,
      dark: 50
    }
  },
  {
    name: 'Held notes hang in the air',
    tags: ['Slow'],
    values: {
      mix: 40, moving: 1, held: 60, settle: 1500, let_go: 300, steady: 60
    }
  },
  {
    name: 'Send: rests bloom too',
    tags: ['Send'],
    values: { mix: 100, moving: 1.2, held: 20, settle: 2000, rests: 'Held' }
  },
  {
    name: 'A pad follows the singer',
    tags: ['Pads', 'Follows'],
    values: { key: 1, mix: 40, moving: 0.8, held: 25, settle: 500 }
  }
]

// The note under the name says whose notes are listened to.
const listening = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.plain
      ? 'The room listens to the sidechain\'s notes'
      : 'The room grows while the note holds still'
  }
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => {
  const room = picture(ui, draw(ui), {
    label: 'The last four seconds: the note played, dashed, and ' +
      'behind it the room it was given, in columns as tall as the ' +
      'room was long, between Moving and Held. ' +
      'Drag across for Settle, up for Held',
    drag: { x: ui.p.settle, y: ui.p.held }
  })
  const own = groups(ui, [
    {
      name: 'Stillness',
      handles: [ui.p.moving, ui.p.held, ui.p.settle, ui.p.let_go,
        ui.p.steady, ui.p.mix]
    },
    {
      name: 'Room',
      handles: [ui.p.size, ui.p.dark, ui.p.wander, ui.p.predelay,
        ui.p.output]
    }
  ], {
    render: (handle) => handle === ui.p.output
      ? value(handle, { ui, bipolar: true })
      : control(handle, { ui })
  })
  const rests = choice(ui.p.rests, { ui })
  const followed = follows(ui)
  // The kit's two equalisers, either side of the room: one open takes
  // the room's picture and settings' place.
  const eqs = eitherSide(ui, {
    around: 'the room', own: [room, own, rests, followed]
  })
  return [
    glass(
      header(ui, { note: listening(ui) }),
      eqs.bar,
      stage(
        readouts(
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' })),
        room,
        eqs.pictures)),
    sheet(eqs.rows, own, eqs.values,
      foot(ui, rests, followed, eqs.foots, eqs.done))
  ]
}, { presets: PRESETS })
