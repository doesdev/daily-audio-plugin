// Seating Plan's editor. The glass shows what only this plugin has:
// the field from left to right with each note it hears standing in
// its seat, its overtones stacked over it up a scale of pitch, and
// its name at its foot. The middle, which is what mono hears, is
// marked, and so is how far Spread lets the end seats go. With no
// sound playing, a chord of four is drawn seated as the settings ask.

import {
  mount, h, glass, header, stage, column, listen, readouts, meter, picture,
  sheet, groups, value, control, menu, foot
} from './kit/kit.js'
import {
  MOST_SEATS, exampleSeats, heardSeats, nameOf, pitchFraction
} from './plan.js'

// What each held setting turns purple: the seats, or the reach.
const SEATED = ['spread', 'order', 'seats', 'glide', 'fit', 'mix']
// What is marked up the side, in Hz.
const MARKS = [[100, '100'], [300, '300'], [1000, '1k'], [3000, '3k']]
// The most overtones drawn over a note.
const OVERTONES = 8

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const settingsOf = (ui) => ({
  spread: ui.p.spread.plain / 100,
  order: ui.p.order.plain,
  seats: ui.p.seats.plain
})

// The seats to draw: what the plugin says while there is sound, or
// the made-up chord's.
const seatsOf = (ui, pen) => {
  const meters = Array.from({ length: MOST_SEATS }, (_, i) => ({
    place: ui.m[`place_${i + 1}`].value,
    pitch: ui.m[`pitch_${i + 1}`].value,
    size: ui.m[`size_${i + 1}`].value
  }))
  const heard = heardSeats(meters)
  const live = heard.length > 0
  return { live, seats: live ? heard : exampleSeats(settingsOf(ui)) }
}

const said = (live, count) => {
  if (!live) return 'With no sound: a chord of four, seated as set'
  return count === 1
    ? 'One note, in the middle'
    : `${count} notes, each in its seat`
}

const draw = (ui) => (pen) => {
  const { ctx, width, height, touched } = pen
  const font = fontOf()
  const { live, seats } = seatsOf(ui, pen)
  const [left, right, top, floor] = [34, width - 10, 30, height - 40]
  const middle = (left + right) / 2
  const far = (right - left) / 2 - 22
  const inkOf = (keys, rest) => (keys.includes(touched) ? pen.accent : rest)
  const y = (hz) => floor - pitchFraction(hz) * (floor - top)
  ctx.textBaseline = 'middle'

  // The middle, which is what mono hears and nothing here touches.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1
  ctx.setLineDash([2, 5])
  ctx.beginPath()
  ctx.moveTo(middle, top - 8)
  ctx.lineTo(middle, floor + 6)
  ctx.stroke()
  ctx.setLineDash([])

  // How far Spread lets the end seats go: a short line at each end
  // along the floor.
  const reach = settingsOf(ui).spread * far
  ctx.strokeStyle = inkOf(['spread'], pen.line)
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(middle - reach, floor + 10)
  ctx.lineTo(middle + reach, floor + 10)
  ctx.stroke()
  ;[-1, 1].forEach((side) => {
    const x = Math.round(middle + side * reach) + 0.5
    ctx.beginPath()
    ctx.moveTo(x, floor + 6)
    ctx.lineTo(x, floor + 14)
    ctx.stroke()
  })

  // Pitch, up the side.
  ctx.font = `11px ${font}`
  ctx.textAlign = 'left'
  ctx.fillStyle = pen.soft
  MARKS.forEach(([hz, mark]) => ctx.fillText(mark, 0, y(hz)))

  // Each note: its overtones as short lines over it, shorter as they
  // go up, joined by a hairline, and its name at its foot. A note
  // left without a seat stands in the middle in the softer tone, its
  // name beside it, under those that are seated.
  const ink = inkOf(SEATED, pen.ink)
  const loudest = Math.max(...seats.map((s) => s.size), 0.01)
  const standing = seats.filter((s) => !s.seated)
  const seated = seats.filter((s) => s.seated)
  ;[...standing, ...seated].forEach(({ hz, across, size, seated }) => {
    const x = middle + across * far
    const weight = 0.45 + 0.55 * (size / loudest)
    const tones = Array.from({ length: OVERTONES }, (_, k) => hz * (k + 1))
      .filter((at) => pitchFraction(at) < 1)
    const highest = tones[tones.length - 1]
    const colour = seated ? ink : pen.soft
    ctx.globalAlpha = seated ? weight : 1
    ctx.strokeStyle = colour
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(Math.round(x) + 0.5, y(hz))
    ctx.lineTo(Math.round(x) + 0.5, y(highest))
    ctx.stroke()
    tones.forEach((at, k) => {
      const half = (16 / Math.sqrt(k + 1)) * (0.6 + 0.4 * weight)
      ctx.lineWidth = k === 0 ? 3 : 2
      ctx.beginPath()
      ctx.moveTo(x - half, y(at))
      ctx.lineTo(x + half, y(at))
      ctx.stroke()
    })
    const name = nameOf(hz)
    ctx.font = `12px ${font}`
    ctx.fillStyle = colour
    if (seated) {
      // The name stands clear of the middle's line behind it.
      const wide = ctx.measureText(name).width + 6
      ctx.clearRect(x - wide / 2, y(hz) + 6, wide, 16)
      ctx.textAlign = 'center'
      ctx.fillText(name, x, y(hz) + 14)
    } else {
      ctx.textAlign = 'left'
      ctx.fillText(name, x + 18, y(hz))
    }
    ctx.globalAlpha = 1
  })

  // Which side is which, and what is drawn.
  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'left'
  ctx.fillText('Left', left, height - 4)
  ctx.textAlign = 'right'
  ctx.fillText('Right', right, height - 4)
  ctx.textAlign = 'left'
  ctx.fillText(said(live, seats.length), 0, 12)
}

const PRESETS = [
  {
    name: 'A pad opens out',
    tags: ['Pads', 'Wide'],
    values: { spread: 80, order: 'Low to high', glide: 400 }
  },
  {
    name: 'Bass in the middle, the rest either side',
    tags: ['Bass', 'Wide'],
    values: { spread: 100, order: 'From the middle', glide: 300 }
  },
  {
    name: 'A choir across the stage',
    tags: ['Voice', 'Wide'],
    values: { spread: 90, seats: 8, glide: 800, fit: 40 }
  },
  {
    name: 'Piano, stretched overtones',
    tags: ['Keys', 'Wide'],
    values: { spread: 70, glide: 150, fit: 60 }
  },
  {
    name: 'Slow walk on every change',
    tags: ['Slow'],
    values: { spread: 100, order: 'High to low', glide: 1500 }
  }
]

const FROM_REST = (ui) => [ui.p.output, ui.p.balance]

// The note under the name says what it seats.
const seatsNote = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = `Up to ${ui.p.seats.plain} notes seated, ` +
      ui.p.order.text.toLowerCase()
  }
  ui.p.seats.on(show)
  ui.p.order.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: seatsNote(ui) }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        readouts(
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' }))),
      picture(ui, draw(ui), {
        label: 'The field from left to right, each note heard standing ' +
          'in its seat with its overtones stacked over it up a scale of ' +
          'pitch. Drag across for Spread',
        drag: { x: ui.p.spread }
      }))),
  sheet(
    groups(ui, [
      {
        name: 'Seats',
        handles: [ui.p.spread, ui.p.seats, ui.p.glide, ui.p.mix]
      },
      {
        name: 'Notes',
        handles: [ui.p.fit, ui.p.frame]
      },
      {
        name: 'Output',
        handles: [ui.p.balance, ui.p.sides_from, ui.p.output]
      }
    ], {
      render: (handle) => {
        if (handle === ui.p.frame) return menu(handle, { ui })
        return FROM_REST(ui).includes(handle)
          ? value(handle, { ui, bipolar: true })
          : control(handle, { ui })
      }
    }),
    foot(ui, control(ui.p.order, { ui })))
], { presets: PRESETS })
