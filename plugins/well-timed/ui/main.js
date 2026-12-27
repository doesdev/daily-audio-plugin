// Well Timed's editor. The glass shows what only this instrument has:
// four beats of the song with a row for each interval held, its swells
// drawn as they will be heard, the left side over the line and the
// right side under it. Behind each, in dashes, is how the two keys
// would have beaten in equal temperament, which falls on no beat but
// the first.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, groups,
  control, choice, menu, value, foot
} from './kit/kit.js'
import {
  MOST, meetingOf, movedOf, nameOf, oftenOf, rowsOf, said, swell,
  temperedCount
} from './meeting.js'

const NO_TEMPO = 120
// Which settings shape which part: holding one turns that part purple.
const SWELLS = ['beats', 'above', 'against', 'lands', 'meet']
const PLACES = ['beats', 'above', 'against', 'reach']
// Closer together than this, in pixels, swells are a blur and not
// shapes.
const BLUR = 5

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const range = (n) => Array.from({ length: n }, (_, i) => i)

// One side of a row's swells as a line from left to right, `way` up
// the glass or down it.
const along = (box, y, tall, way, loud) => {
  const steps = Math.ceil((box.right - box.left) / 1.5)
  return range(steps + 1).map((i) => ({
    x: box.left + (box.right - box.left) * i / steps,
    y: y + way * Math.max(0.6, tall * loud(i / steps))
  }))
}

const trace = (ctx, points) => points.forEach(({ x, y }, i) =>
  i ? ctx.lineTo(x, y) : ctx.moveTo(x, y))

const fillSide = (ctx, box, y, points) => {
  ctx.beginPath()
  ctx.moveTo(box.left, y)
  points.forEach((at) => ctx.lineTo(at.x, at.y))
  ctx.lineTo(box.right, y)
  ctx.closePath()
  ctx.fill()
}

const drawGrid = (pen, box, font) => {
  const { ctx } = pen
  range(17).forEach((i) => {
    const x = Math.round(box.left + (box.right - box.left) * i / 16) + 0.5
    const beat = i % 4 === 0
    ctx.strokeStyle = pen.line
    ctx.globalAlpha = beat ? 1 : 0.35
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(x, box.top)
    ctx.lineTo(x, box.bottom)
    ctx.stroke()
    ctx.globalAlpha = 1
    if (!beat || i === 16) return
    ctx.font = `500 12px ${font}`
    ctx.fillStyle = pen.soft
    ctx.textAlign = 'center'
    ctx.fillText(String(i / 4 + 1), x, box.bottom + 16)
  })
  ctx.textAlign = 'left'
}

const drawRow = (pen, box, row, y, tall, at, font) => {
  const { ctx } = pen
  const { key, low, count, moved, tempered } = row
  const tint = (keys, rest) => keys.includes(pen.touched) ? pen.accent : rest
  const twin = key === low
  const solid = twin && pen.touched === 'twin'
    ? pen.accent
    : tint(SWELLS, pen.ink)
  const wide = box.right - box.left

  // Solid: the left side over the line, the right under it.
  const sides = [
    { way: -1, late: at.lands, ink: solid },
    {
      way: 1,
      late: at.lands + at.apart,
      ink: pen.touched === 'apart' ? pen.accent : solid
    }
  ]
  sides.forEach(({ way, late, ink }) => {
    ctx.fillStyle = ink
    if (count && wide / count < BLUR) {
      ctx.globalAlpha = 0.4
      ctx.fillRect(box.left, way < 0 ? y - tall : y, wide, tall)
    } else {
      ctx.globalAlpha = count ? 0.82 : 0.3
      const loud = count ? (t) => swell(count, t, late) : () => 0
      fillSide(ctx, box, y, along(box, y, tall, way, loud))
    }
    ctx.globalAlpha = 1
  })

  // Dashed: as it was played, from the same first beat.
  if (tempered && wide / Math.abs(tempered) > 2 * BLUR) {
    // Light over the glass and cut out where it crosses the swells, so
    // it is seen on both.
    ctx.globalCompositeOperation = 'xor'
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 1.75
    ctx.setLineDash([5, 4])
    ctx.beginPath()
    trace(ctx, along(box, y, tall + 3, -1, (t) => swell(tempered, t)))
    ctx.stroke()
    ctx.globalCompositeOperation = 'source-over'
    ctx.setLineDash([])
  }

  // How loud it is now, beside its name.
  const now = count ? swell(count, at.place, at.lands) : 0
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1.25
  ctx.beginPath()
  ctx.arc(12, y, 8, 0, Math.PI * 2)
  ctx.stroke()
  ctx.fillStyle = solid
  ctx.beginPath()
  ctx.arc(12, y, 8 * Math.sqrt(now), 0, Math.PI * 2)
  ctx.fill()

  ctx.font = `600 13px ${font}`
  ctx.fillStyle = pen.ink
  ctx.fillText(nameOf(key), 30, y - 3)
  ctx.font = `500 12px ${font}`
  ctx.fillStyle = pen.soft
  ctx.fillText(twin
    ? 'two strings'
    : `on ${nameOf(low)}, ${meetingOf(key - low).join(' to ')}`, 30, y + 12)
  if (!count) return
  ctx.font = `600 13px ${font}`
  ctx.fillStyle = tint(['beats', 'above', 'reach'], pen.ink)
  ctx.fillText(oftenOf(count), box.right + 14, y - 3)
  ctx.font = `500 12px ${font}`
  ctx.fillStyle = tint(PLACES, pen.soft)
  ctx.fillText(movedOf(moved), box.right + 14, y + 12)
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const rows = rowsOf((key) => ui.m[key].value)
  const tempo = ui.m.tempo.value * MOST.tempo || NO_TEMPO
  const at = {
    place: ui.m.place.value,
    lands: ui.p.lands.plain / 100,
    apart: ui.p.apart.plain / 200
  }
  ctx.lineJoin = 'round'
  const box = { left: 138, right: width - 112, top: 8, bottom: height - 46 }
  drawGrid(pen, box, font)

  // The highest at the top, as on a staff. With nobody playing, a
  // chord stands there in dashes alone, as it is tuned everywhere.
  const shown = rows.length
    ? [...rows].reverse().map((row) => ({
        ...row,
        tempered: row.key === row.low
          ? 0
          : temperedCount(row.key, row.low, tempo)
      }))
    : []
  const n = Math.max(1, shown.length || 3)
  const room = Math.min(96, (box.bottom - box.top) / n)
  const top = (box.top + box.bottom - room * n) / 2
  const tall = Math.max(3, room * 0.5 - 8)
  shown.forEach((row, i) =>
    drawRow(pen, box, row, Math.round(top + room * (i + 0.5)), tall, at,
      font))
  if (!shown.length) {
    [67, 64, 60].forEach((key, i) => {
      const y = top + room * (i + 0.5)
      const count = key === 60 ? 0 : temperedCount(key, 60, NO_TEMPO)
      ctx.strokeStyle = pen.soft
      ctx.lineWidth = 1.25
      ctx.setLineDash([4, 4])
      ctx.beginPath()
      trace(ctx, along(box, y + tall / 2, tall, -1, (t) =>
        count ? swell(count, t) : 0))
      ctx.stroke()
      ctx.setLineDash([])
      ctx.font = `600 13px ${font}`
      ctx.fillStyle = pen.soft
      ctx.fillText(nameOf(key), 30, y + 5)
    })
  } else {
    const x = box.left + (box.right - box.left) * at.place
    ctx.strokeStyle = pen.ink
    ctx.lineWidth = 1.5
    ctx.beginPath()
    ctx.moveTo(x, box.top - 4)
    ctx.lineTo(x, box.bottom + 4)
    ctx.stroke()
  }

  ctx.font = `500 12px ${font}`
  ctx.fillStyle = pen.soft
  const words = said(rows)
  ctx.fillText(words, width - ctx.measureText(words).width - 2, height - 8)
  const dashed = shown.some((row) => row.tempered)
    ? '; dashed, in equal temperament'
    : ''
  ctx.fillText(shown.length
    ? `Four beats at ${Math.round(tempo)} BPM${dashed}`
    : 'A chord in equal temperament beats at a pace of its own',
  2, height - 8)
}

const PRESETS = [
  {
    name: 'Eighths in the chord',
    tags: ['Rhythm', 'Keys'],
    values: {}
  },
  {
    name: 'Hardly moved',
    tags: ['Gentle'],
    values: { beats: 'Nearest', meet: 75, tone: 40, attack: 400, release: 2400 }
  },
  {
    name: 'Left, right, left',
    tags: ['Wide', 'Rhythm'],
    values: { apart: 100, meet: 90, beats: '1/4', tone: 35 }
  },
  {
    name: 'Off the beat',
    tags: ['Rhythm'],
    values: { lands: 50, beats: '1/4', meet: 100, apart: 0, tone: 55 }
  },
  {
    name: 'Each twice as fast',
    tags: ['Quick'],
    values: { beats: '1/2', above: 'Double', reach: 30, meet: 85 }
  },
  {
    name: 'Triplets from note to note',
    tags: ['Rhythm'],
    values: {
      beats: '1/8T', against: 'The note below', reach: 35, meet: 80
    }
  },
  {
    name: 'One key is enough',
    tags: ['Quick'],
    values: { twin: 100, beats: '1/8', reach: 50, tone: 62, apart: 50 }
  },
  {
    name: 'Slow drone',
    tags: ['Slow'],
    values: {
      beats: '1/1',
      twin: 60,
      attack: 2600,
      release: 6000,
      tone: 55,
      apart: 100,
      meet: 70
    }
  }
]

mount((ui) => [
  glass(
    header(ui, { note: 'Chords that beat in time' }),
    stage(
      readouts(meter(ui.m.level, { title: 'Out' })),
      picture(ui, draw(ui), {
        label: 'Four beats of the song with a row for each interval held: ' +
          'its swells, the left side over the line and the right side ' +
          'under it, and dashed behind them how the two keys would have ' +
          'beaten as they were played'
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Beating',
        handles: [ui.p.beats, ui.p.above, ui.p.reach, ui.p.lands]
      },
      {
        name: 'Sound',
        handles: [ui.p.meet, ui.p.twin, ui.p.tone, ui.p.apart]
      },
      {
        name: 'Level',
        handles: [ui.p.attack, ui.p.release, ui.p.output]
      }
    ], {
      render: (handle) => {
        if (handle === ui.p.above) return menu(handle, { ui })
        return [ui.p.output, ui.p.lands].includes(handle)
          ? value(handle, { ui, bipolar: true })
          : control(handle, { ui })
      }
    }),
    foot(ui, choice(ui.p.against, { ui })))
], { presets: PRESETS })
