// Kit Send's editor. The glass shows the one thing this plugin does:
// the track by pitch, how much of it goes, and the plugins it goes to.
// On the sheet, what it is called there, how loud it is sent, and how
// much of each band.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, value,
  foot, h, linkNames, sendParts, spectrum
} from './kit/kit.js'
import {
  STEPS, named, seats, sentDb, stepHz, stepsOf, tallOf
} from './flow.js'
import { chainTask } from './chain.js'

// How much of the glass's width the sound by pitch has.
const SOUND = 0.6

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

// Words in lines no wider than `room`.
const lined = (ctx, words, room) => words.split(' ').reduce((lines, word) => {
  const last = lines[lines.length - 1]
  const longer = last ? `${last} ${word}` : word
  return !last || ctx.measureText(longer).width <= room
    ? [...lines.slice(0, -1), longer]
    : [...lines, word]
}, [])

// `text` cut to `room`, with dots where it was.
const cut = (ctx, text, room) => {
  if (ctx.measureText(text).width <= room) return text
  const short = text.slice(0, -1)
  return short && ctx.measureText(`${short}...`).width > room
    ? cut(ctx, short, room)
    : `${short.trimEnd()}...`
}

const draw = (ui, { share, said }) => (pen) => {
  const { ctx, width, height } = pen
  const [top, bottom] = [8, height - 22]
  const right = Math.round(width * SOUND)
  const wide = right / STEPS
  const level = ui.p.send_level.plain
  const going = ui.p.send.value > 0.5 && ui.p.bypass.value <= 0.5
  const held = /^send_/.test(pen.touched ?? '')
  const font = fontOf()

  // The track by pitch, and over it what of that is sent.
  const came = pen.signal?.input?.length
    ? stepsOf(spectrum(pen.signal.input), pen.signal.rate)
    : Array(STEPS).fill(-Infinity)
  const bar = (k, db, ink) => {
    const tall = tallOf(db) * (bottom - top)
    ctx.fillStyle = ink
    ctx.fillRect(k * wide + 1, bottom - tall, Math.max(1, wide - 2), tall)
  }
  const sent = came.map((db, k) =>
    going ? sentDb(db, share(stepHz(k)), level) : -Infinity)
  came.forEach((db, k) => bar(k, db, pen.line))
  sent.forEach((db, k) => bar(k, db, held ? pen.accent : pen.ink))
  ctx.fillStyle = pen.line
  ctx.fillRect(0, bottom, right, 1)
  ctx.fillStyle = pen.soft
  ctx.font = `11px ${font}`
  ;[[100, '100 Hz'], [1000, '1 kHz'], [10000, '10 kHz']].forEach(([hz, text]) =>
    ctx.fillText(text, Math.log(hz / 20) / Math.log(1000) * right -
      ctx.measureText(text).width / 2, height - 6))

  // To whoever takes it: a line to each, lit while there is sound in
  // it. With nobody, the words for that.
  const names = going
    ? named(linkNames(ui.store.get().sends?.takers ?? [])
      .map(({ label }) => label))
    : []
  const into = right + (width - right) * 0.34
  const mid = (top + bottom) / 2
  if (!names.length) {
    ctx.font = `13px ${font}`
    ctx.fillStyle = pen.soft
    const lines = lined(ctx, said.textContent, width - right - 40)
    lines.forEach((line, i) =>
      ctx.fillText(line, right + 36, mid + (i - (lines.length - 1) / 2) * 18 + 4))
    return
  }
  const loud = Math.max(...sent.map(tallOf))
  ctx.lineCap = 'round'
  ctx.lineWidth = 1.5
  ctx.font = `500 13px ${font}`
  seats(names.length).forEach((at, i) => {
    const y = top + at * (bottom - top)
    ctx.strokeStyle = loud > 0 ? pen.ink : pen.soft
    ctx.globalAlpha = loud > 0 ? 0.4 + 0.6 * loud : 0.6
    ctx.beginPath()
    ctx.moveTo(right + 10, mid)
    ctx.bezierCurveTo((right + into) / 2, mid, (right + into) / 2, y, into, y)
    ctx.stroke()
    ctx.globalAlpha = 1
    ctx.fillStyle = pen.ink
    ctx.beginPath()
    ctx.arc(into, y, 3.5, 0, Math.PI * 2)
    ctx.fill()
    ctx.fillText(cut(ctx, names[i], width - into - 14), into + 12, y + 4.5)
  })
}

// Each a part of a track another plugin is likely to be worked by.
const only = (borders, mixes) => ({
  send_bands: mixes.length,
  ...Object.fromEntries([
    ...borders.map((hz, k) => [`send_border_${k + 1}`, hz]),
    ...mixes.map((mix, k) => [`send_mix_${k + 1}`, mix])
  ])
})
const PRESETS = [
  {
    name: 'All of it',
    tags: ['Whole'],
    values: { send_bands: 1, send_mix: 100 }
  },
  {
    name: 'Only the lows',
    tags: ['Bass'],
    values: only([150], [100, 0])
  },
  {
    name: 'Without the lows',
    tags: ['Voice'],
    values: only([120], [0, 100])
  },
  {
    name: 'The middle, where a voice is',
    tags: ['Voice'],
    values: only([300, 4000], [0, 100, 0])
  },
  {
    name: 'Only the top',
    tags: ['Bright'],
    values: only([5000], [0, 100])
  }
]

mount((ui) => {
  const parts = sendParts(ui)
  return [
    glass(
      header(ui, { note: parts.said }),
      stage(
        readouts(meter(ui.m.input, { title: 'In' })),
        picture(ui, draw(ui, parts), {
          label: 'The track by pitch, what of it is sent drawn solid over ' +
            'it, and a line to each plugin that takes it'
        }))),
    sheet(
      h('div.kit-send-sheet', {},
        h('div.kit-send-side', {},
          parts.name,
          h('div.kit-values', { style: '--count: 1' },
            value(ui.p.send_level, { ui }))),
        h('div.kit-send-mix', {},
          h('div.kit-send-head', {},
            h('span.kit-title', {}, 'Send mix'), parts.cost, parts.one),
          parts.strip)),
      foot(ui, parts.on, chainTask()))
  ]
}, { presets: PRESETS })
