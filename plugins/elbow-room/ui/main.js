// Elbow Room's editor. The glass shows the stereo field seen from
// above over the last seconds: the middle across it, and each moment
// of the sound standing on it as far out towards the left and the
// right as it was put, soft where the notes agreed and solid where
// they rubbed and it opened. At the head, the partials sounding now,
// each at its pitch and as far out as the sound stands, and every pair
// that rubs joined at the elbow. Under it all, how rough the sound has
// read, with From and To, so why it opened is seen beside where it
// went. With no sound yet, a made-up phrase is drawn: a lone note, a
// cluster, a fifth and a semitone, read with the settings as they are.

import {
  mount, h, glass, header, stage, column, listen, readouts, meter,
  picture, sheet, groups, value, menu, follows, foot, tellSide, onSide,
  sidesBy, sidesSpread
} from './kit/kit.js'
import {
  PHRASE, RUB_TOP, amplitudes, chordOf, modelled, pairs, roughSaid
} from './room.js'

// What each part of the picture is shaped by: holding one of these
// turns that part purple.
const WIDTH = ['smooth_width', 'rough_width', 'spread', 'sides_by',
  'sides_further']
const READING = ['from', 'to', 'rise', 'fall']

// The widest line of pitch at the head, in Hz, the least it spans,
// in octaves, and how far under the loudest a partial is still drawn,
// in dB. The line is drawn from a little under the lowest partial to
// a little over the highest, so close ones stand apart.
const [LOW_HZ, HIGH_HZ, LEAST_OCTAVES] = [60, 6000, 2]
const FLOOR_DB = -40
// A pair is joined at the head where it makes this much of the
// reading, in percent.
const JOINED = 4
// The narrowest an elbow is, in pixels: a semitone is a few pixels
// wide on the line of pitch, so its bracket reaches out past its feet.
const NARROWEST = 10
// How often the page asks the plugin's side for the partials, in ms.
const ASKS = 90

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// The settings the phrase is read with.
const settingsOf = (ui) => ({
  smooth: ui.p.smooth_width.plain,
  rough: ui.p.rough_width.plain,
  from: ui.p.from.plain,
  to: ui.p.to.plain,
  rise: ui.p.rise.plain,
  fall: ui.p.fall.plain
})

// What to draw: the meters' last seconds and the partials the side
// last told while sound plays, or the made-up phrase.
const history = (ui, pen, told) => {
  const widths = pen.trail(ui.m.width)
  const rubs = pen.trail(ui.m.rub)
  if (pen.signal && told && widths.length > 8) {
    return {
      live: true,
      moments: widths.map((width, i) =>
        ({ width, rub: (rubs[i] ?? 0) * RUB_TOP })),
      partials: told.partials
    }
  }
  return {
    live: false,
    moments: modelled(settingsOf(ui)),
    partials: chordOf(PHRASE.at(-1))
  }
}

const draw = (ui, latest) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const touched = pen.touched
  const inkOf = (keys, rest) => keys.includes(touched) ? pen.accent : rest
  const { live, moments, partials } = history(ui, pen, latest())
  const now = moments.at(-1) ?? { rub: 0, width: 0 }
  const [smooth, rough] = [ui.p.smooth_width.plain / 100,
    ui.p.rough_width.plain / 100]
  const [from, to] = [ui.p.from.plain, ui.p.to.plain]

  // The past to the left, the head to the right.
  const left = 50
  const head = Math.round(width * 0.58)
  const [headLeft, headRight] = [head + 22, width - 6]
  // The field: the upper part of the glass, the middle across it.
  const [fieldTop, fieldFoot] = [30, Math.round(height * 0.64)]
  const middle = Math.round((fieldTop + fieldFoot) / 2) + 0.5
  const half = (fieldFoot - fieldTop) / 2
  // The reading's lane under it.
  const [laneTop, laneFoot] = [fieldFoot + 18, height - 8]
  const y = (rub) => laneFoot - Math.min(1, Math.max(0, rub / RUB_TOP)) *
    (laneFoot - laneTop)

  // In words: how rough it reads, and how wide that puts it.
  ctx.font = `13px ${font}`
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'left'
  ctx.fillStyle = inkOf(READING, pen.ink)
  ctx.fillText(roughSaid(now.rub, from, to) +
    (live ? '' : ', in a made-up phrase'), 0, 14)
  ctx.textAlign = 'right'
  ctx.fillStyle = inkOf(WIDTH, pen.soft)
  ctx.fillText(`${Math.round(now.width * 100)}% wide`, headRight, 14)

  // The field's edges, named, and the middle, which is what mono hears
  // and which nothing here moves.
  ctx.font = `11px ${font}`
  ctx.textAlign = 'left'
  ctx.fillStyle = pen.soft
  ctx.fillText('Left', 0, fieldTop + 8)
  ctx.fillText('Middle', 0, middle + 4)
  ctx.fillText('Right', 0, fieldFoot)
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(left, middle)
  ctx.lineTo(headRight, middle)
  ctx.stroke()

  // How wide Smooth and Rough are, dashed either side of the middle.
  const guide = (amount, ink) => {
    if (amount <= 0) return
    ctx.strokeStyle = ink
    ctx.setLineDash([3, 4])
    ;[-1, 1].forEach((side) => {
      const at = Math.round(middle + side * amount * half) + 0.5
      ctx.beginPath()
      ctx.moveTo(left, at)
      ctx.lineTo(head, at)
      ctx.stroke()
    })
    ctx.setLineDash([])
  }
  guide(smooth, inkOf(['smooth_width'], pen.line))
  guide(rough, inkOf(['rough_width'], pen.line))

  // Each moment as wide as it was put: soft at the narrower of Smooth
  // and Rough, solid where the harmony opened it. Columns with gaps.
  const count = Math.max(1, moments.length)
  const step = (head - left) / count
  const wide = Math.max(1, step * 0.6)
  const x = (k) => left + k * step
  const opened = Math.min(smooth, rough) + 0.02
  moments.forEach(({ width: put }, k) => {
    const reach = Math.max(1, put * half)
    ctx.fillStyle = put > opened ? inkOf(WIDTH, pen.ink) : pen.soft
    ctx.fillRect(x(k), middle - reach, wide, reach * 2)
  })

  // The head: the partials sounding now along a line of pitch, each a
  // stroke about the middle as far out as the sound stands, shorter as
  // it is quieter; every pair that rubs joined at the elbow, its two
  // tops met by a line over them.
  const found = amplitudes(partials)
  const loudest = Math.max(1e-9, ...found.map(([, a]) => a))
  const shown = found.filter(([hz, a]) => hz >= LOW_HZ && hz <= HIGH_HZ &&
    20 * Math.log10(a / loudest) > FLOOR_DB)
  const [low, high] = spanOf(shown.map(([hz]) => hz))
  const px = (hz) => headLeft + (headRight - headLeft) *
    Math.log(hz / low) / Math.log(high / low)
  const reachOf = (a) => {
    const db = 20 * Math.log10(a / loudest)
    const share = Math.max(0, 1 + db / -FLOOR_DB)
    return Math.max(3, share * Math.max(now.width, 0.04) * half)
  }
  ctx.strokeStyle = pen.line
  ctx.beginPath()
  ctx.moveTo(headLeft - 10, fieldTop)
  ctx.lineTo(headLeft - 10, fieldFoot)
  ctx.stroke()
  ctx.lineWidth = 2
  ctx.strokeStyle = inkOf(WIDTH, pen.soft)
  shown.forEach(([hz, a]) => {
    const reach = reachOf(a)
    ctx.beginPath()
    ctx.moveTo(Math.round(px(hz)) + 0.5, middle - reach)
    ctx.lineTo(Math.round(px(hz)) + 0.5, middle + reach)
    ctx.stroke()
  })
  ctx.lineWidth = 1.5
  ctx.strokeStyle = inkOf(READING, pen.ink)
  pairs(shown).filter(({ rough: share }) => share >= JOINED)
    .forEach(({ one, other }) => {
      const [[f1, a1], [f2, a2]] = [shown[one], shown[other]]
        .sort(([a], [b]) => a - b)
      const lift = Math.max(reachOf(a1), reachOf(a2)) + 8
      const mid = (px(f1) + px(f2)) / 2
      const reach = Math.max(NARROWEST, px(f2) - px(f1)) / 2
      ;[-1, 1].forEach((side) => {
        const at = (a) => middle + side * (reachOf(a) + 2)
        const peak = middle + side * lift
        ctx.beginPath()
        ctx.moveTo(mid - reach, at(a1))
        ctx.lineTo(mid - reach, peak)
        ctx.lineTo(mid + reach, peak)
        ctx.lineTo(mid + reach, at(a2))
        ctx.stroke()
      })
    })
  ctx.lineWidth = 1
  ctx.fillStyle = pen.soft
  ctx.textAlign = 'left'
  ctx.fillText('Now', headLeft, fieldFoot + 12)

  // The reading's lane: how rough each moment read, with From and To
  // dashed across it.
  ctx.fillStyle = pen.soft
  ctx.fillText('Rough', 0, (laneTop + laneFoot) / 2 + 4)
  const level = (rub, key, name) => {
    const at = Math.round(y(rub)) + 0.5
    ctx.strokeStyle = inkOf([key], pen.line)
    ctx.setLineDash([3, 4])
    ctx.beginPath()
    ctx.moveTo(left, at)
    ctx.lineTo(head, at)
    ctx.stroke()
    ctx.setLineDash([])
    ctx.fillStyle = inkOf([key], pen.soft)
    ctx.textAlign = 'left'
    ctx.fillText(name, head + 4, at + 4)
  }
  level(from, 'from', 'From')
  level(to, 'to', 'To')
  ctx.strokeStyle = inkOf(READING, pen.ink)
  ctx.lineWidth = 1.5
  ctx.beginPath()
  moments.forEach(({ rub }, k) => {
    const at = [x(k) + wide / 2, y(rub)]
    k ? ctx.lineTo(...at) : ctx.moveTo(...at)
  })
  ctx.stroke()
  ctx.lineWidth = 1
}

// The line of pitch the head is drawn on: from half an octave under
// the lowest partial to half an octave over the highest, and at least
// LEAST_OCTAVES wide about their middle.
const spanOf = (pitches) => {
  if (!pitches.length) return [LOW_HZ, HIGH_HZ]
  const [low, high] = [Math.min(...pitches) / Math.SQRT2,
    Math.max(...pitches) * Math.SQRT2]
  const short = LEAST_OCTAVES - Math.log2(high / low)
  if (short <= 0) return [low, high]
  const by = Math.pow(2, short / 2)
  return [low / by, high * by]
}

// What it ships with: a use each.
const PRESETS = [
  {
    name: 'Sour chords wide',
    tags: ['Keys', 'Wide'],
    values: { smooth_width: 0, rough_width: 80, from: 25, to: 125 }
  },
  {
    name: 'Sweet chords wide',
    tags: ['Keys', 'Wide'],
    values: { smooth_width: 70, rough_width: 10, from: 25, to: 110 }
  },
  {
    name: 'Pad that breathes',
    tags: ['Pads', 'Slow'],
    values: { smooth_width: 20, rough_width: 100, rise: 400, fall: 2500,
      spread: 18 }
  },
  {
    name: 'Voices out of tune',
    tags: ['Voice', 'Gentle'],
    values: { smooth_width: 0, rough_width: 50, from: 15, to: 80, rise: 30,
      fall: 300 }
  },
  {
    name: 'Steered by the pad',
    tags: ['Guitar', 'Wide'],
    values: { key: 'On', smooth_width: 10, rough_width: 90, fall: 800 }
  },
  {
    name: 'Clashes bloom',
    tags: ['Keys', 'Quick'],
    values: { smooth_width: 0, rough_width: 100, from: 40, to: 90,
      rise: 15, fall: 1200, sides_by: 'Pitch' }
  },
  {
    name: 'Clashes step into a room',
    tags: ['Keys', 'Wide'],
    values: {
      smooth_width: 0, rough_width: 100, spread: 9, sides_further: 'Room'
    }
  }
]

// The note under the name says whose harmony it hears.
const whose = (ui) => {
  const note = h('span')
  const show = () => {
    note.textContent = ui.p.key.value > 0.5
      ? 'Wide where the sidechain\'s notes rub'
      : 'Wide where the notes rub'
  }
  ui.p.key.on(show)
  show()
  return note
}

// The partials as the plugin's side last told them. The page asks, so
// that nothing piles up for an editor that is shut.
const listening = () => {
  let told = null
  onSide((said) => { if (said?.partials) told = said })
  window.setInterval(() => tellSide({ partials: true }), ASKS)
  return () => told
}

const settings = (ui) => {
  const made = sidesBy(ui)
  return sheet(
    groups(ui, [
      {
        name: 'Width',
        handles: [ui.p.smooth_width, ui.p.rough_width, ui.p.spread,
          made]
      },
      {
        name: 'Reading',
        handles: [ui.p.from, ui.p.to, ui.p.rise, ui.p.fall]
      },
      {
        name: 'Output',
        handles: [ui.p.mix, ui.p.balance, ui.p.sides_from, ui.p.output]
      }
    ], {
      render: (handle) => {
        if (handle === made) return menu(handle, { ui })
        if (handle === ui.p.spread) {
          return sidesSpread(ui, value(handle, { ui }))
        }
        const bipolar = [ui.p.output, ui.p.balance].includes(handle)
        return value(handle, { ui, bipolar })
      }
    }),
    foot(ui, follows(ui)))
}

mount((ui) => [
  glass(
    header(ui, { note: whose(ui) }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        readouts(
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' }))),
      picture(ui, draw(ui, listening()), {
        label: 'The stereo field seen from above over the last seconds: ' +
          'each moment as far out from the middle as it was put, soft ' +
          'where the notes agreed and solid where they rubbed; at the ' +
          'head the partials sounding now, every pair that rubs joined; ' +
          'under it how rough the sound read, with From and To. Drag ' +
          'up for Rough, across for Fall',
        drag: { x: ui.p.fall, y: ui.p.rough_width }
      }))),
  settings(ui)
], { presets: PRESETS })
