// Drip Feed's editor. The glass shows what only this instrument has:
// the faucet's whole tree, every time between drops it settles into at
// each Unrest from none to all, worked out by the same sums the sound
// follows (faucet.js). One line stands where Unrest is now; beside it,
// the drops of that pattern laid on the Rate, each as big as it falls,
// and the drop of the key struck last swelling at the tap. With a sound
// for the drops to be made of, it stands beside the tap: every mode
// that rings, or where in it each drop of the pattern is cut from.
// Dragging across sets Unrest.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, groups,
  control, value, foot, choice
} from './kit/kit.js'
import { modePlace, soundOf, soundPick } from './kit/sound.js'
import { pattern, period, placeOf, reachOf, tree } from './faucet.js'

// The tree's columns, and the drops read at each: worked out once,
// since nothing on the sheet moves it.
const COLUMNS = 121
const READ = 24
// How many drops are laid on the Rate beside it.
const LAID = 12
// The tallest gap drawn, as a share of the Rate.
const TALLEST = 2.4
// Which settings shape which part: holding one turns that part purple.
const TIMING = ['unrest', 'touch', 'rate']
const MAKING = ['voice', 'ring']
// What the drops are made of.
const WATER = 0
const RUNG = 1

const NAMES = {
  1: 'Steady: every drop on the Rate',
  2: 'In pairs: long and short',
  3: 'In threes: long, short, short',
  4: 'In fours',
  5: 'In fives',
  6: 'In sixes',
  7: 'In sevens',
  8: 'In eights'
}

const fontOf = () =>
  window.getComputedStyle(document.body).fontFamily || 'sans-serif'

const memo = (make) => {
  const kept = new Map()
  return (key) => {
    if (!kept.has(key)) kept.set(key, make(key))
    return kept.get(key)
  }
}

const theTree = memo(() => tree(COLUMNS, READ))
const patternAt = memo((unrest) => pattern(unrest, READ))

// Unrest as the table has it, to a fortieth, so that a key starts
// where the picture says.
const pointOf = (unrest) => Math.round(unrest * 40) / 40

const drawTree = (pen, box, unrest, font) => {
  const { ctx } = pen
  const x = (u) => box.left + (box.right - box.left) * u
  const y = (g) => box.bottom - (box.bottom - box.top) * Math.min(1, g / TALLEST)
  // The Rate itself, dashed: a gap of one.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1
  ctx.setLineDash([4, 5])
  ctx.beginPath()
  ctx.moveTo(box.left, Math.round(y(1)) + 0.5)
  ctx.lineTo(box.right, Math.round(y(1)) + 0.5)
  ctx.stroke()
  ctx.setLineDash([])
  ctx.fillStyle = pen.ink
  theTree().forEach((c) => c.gaps.forEach((g) => {
    ctx.fillRect(Math.round(x(c.unrest)), Math.round(y(g)), 1.5, 1.5)
  }))
  ctx.font = `500 12px ${font}`
  ctx.fillStyle = pen.soft
  ctx.textAlign = 'right'
  ctx.fillText('1 Rate', box.left - 8, y(1) + 4)
  ctx.fillText('2', box.left - 8, y(2) + 4)
  ctx.textAlign = 'left'
  ctx.fillText('steady', box.left, box.bottom + 18)
  ctx.textAlign = 'right'
  ctx.fillText('all unrest', box.right, box.bottom + 18)
  ctx.textAlign = 'left'
  // Where Unrest is now, and the gaps it falls into, larger.
  const touched = TIMING.includes(pen.touched)
  const now = Math.round(x(unrest)) + 0.5
  ctx.strokeStyle = touched ? pen.accent : pen.soft
  ctx.lineWidth = touched ? 2 : 1
  ctx.beginPath()
  ctx.moveTo(now, box.top)
  ctx.lineTo(now, box.bottom)
  ctx.stroke()
  ctx.fillStyle = touched ? pen.accent : pen.ink
  patternAt(pointOf(unrest)).gaps.forEach((g) => {
    ctx.beginPath()
    ctx.arc(now, y(g), 3.5, 0, Math.PI * 2)
    ctx.fill()
  })
}

// The drops of the pattern laid on the Rate: a dashed tick at every
// Rate, a solid stroke for each drop, as tall as it is big.
const drawLaid = (pen, box, unrest, font) => {
  const { ctx } = pen
  const { gaps, sizes } = patternAt(pointOf(unrest))
  const span = gaps.slice(0, LAID).reduce((a, g) => a + g, 0)
  const beats = Math.ceil(span)
  const x = (t) => box.left + (box.right - box.left) * t / beats
  const line = Math.round(box.bottom) + 0.5
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1
  ctx.setLineDash([3, 4])
  for (let b = 0; b <= beats; b++) {
    ctx.beginPath()
    ctx.moveTo(Math.round(x(b)) + 0.5, box.top)
    ctx.lineTo(Math.round(x(b)) + 0.5, line)
    ctx.stroke()
  }
  ctx.setLineDash([])
  ctx.beginPath()
  ctx.moveTo(box.left, line)
  ctx.lineTo(box.right, line)
  ctx.stroke()
  const tint = TIMING.includes(pen.touched) ? pen.accent : pen.ink
  ctx.strokeStyle = tint
  ctx.lineWidth = 3
  ctx.lineCap = 'round'
  const tall = box.bottom - box.top
  gaps.slice(0, LAID).reduce((t, g, i) => {
    const at = Math.round(x(t)) + 0.5
    ctx.beginPath()
    ctx.moveTo(at, line)
    ctx.lineTo(at, line - tall * Math.min(1, 0.35 * sizes[i]))
    ctx.stroke()
    return t + g
  }, 0)
  ctx.lineCap = 'butt'
  ctx.font = `500 12px ${font}`
  ctx.fillStyle = pen.soft
  ctx.fillText(`${LAID} drops on ${beats} of the Rate`, box.left,
    box.bottom + 18)
}

// The tap, and the drop of the key struck last hanging from it, lower
// and fuller as it swells, filled in as one falls.
const drawTap = (pen, box, swell, drip) => {
  const { ctx } = pen
  const mid = (box.left + box.right) / 2
  const top = box.top + 1
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 2
  ctx.beginPath()
  ctx.moveTo(mid - 18, box.top + 0.5)
  ctx.lineTo(mid + 18, box.top + 0.5)
  ctx.stroke()
  const r = 5 + 9 * swell
  const reach = Math.min(box.bottom - top - 2 * r, 70)
  const cy = top + r + reach * (0.15 + 0.85 * swell)
  ctx.beginPath()
  ctx.moveTo(mid - 3, top)
  ctx.bezierCurveTo(mid - 3, cy - r, mid - r, cy - r * 0.8, mid - r, cy)
  ctx.arc(mid, cy, r, Math.PI, 0, true)
  ctx.bezierCurveTo(mid + r, cy - r * 0.8, mid + 3, cy - r, mid + 3, top)
  ctx.closePath()
  ctx.globalAlpha = 0.2 + 0.8 * drip
  ctx.fillStyle = pen.ink
  ctx.fill()
  ctx.globalAlpha = 1
  ctx.strokeStyle = pen.ink
  ctx.lineWidth = 1.5
  ctx.stroke()
}

// Every mode the drops ring with: across by pitch, as tall as it is
// loud and as solid as it is long.
const drawModes = (pen, box, card) => {
  const { ctx } = pen
  const loudest = Math.max(...card.modes.map(([, gain]) => gain))
  const floor = Math.round(box.bottom) + 0.5
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(box.left, floor)
  ctx.lineTo(box.right, floor)
  ctx.stroke()
  ctx.strokeStyle = MAKING.includes(pen.touched) ? pen.accent : pen.ink
  ctx.lineWidth = 2
  card.modes.forEach((mode) => {
    const { x, y } = modePlace(mode, card.root, loudest)
    const at = Math.round(box.left + 1 + x * (box.right - box.left - 2))
    ctx.globalAlpha = Math.min(1, 0.35 + 0.65 * mode[2])
    ctx.beginPath()
    ctx.moveTo(at, floor)
    ctx.lineTo(at, floor - 4 - y * (box.bottom - box.top - 4))
    ctx.stroke()
  })
  ctx.globalAlpha = 1
}

// The sound, and where in it each drop of this pattern is cut from: a
// mark under each place, and what of it is heard from there lit.
const drawSlices = (pen, box, card, sizes, ring) => {
  const { ctx } = pen
  const reach = reachOf(card.shape)
  const from = sizes.slice(0, LAID).map((size) => placeOf(size, reach))
  // A drop is half as loud as makes no odds by a third of its Ring.
  const long = ring / 3000 / card.seconds
  const heard = (at) => from.some((f) => at >= f && at <= f + long)
  const step = (box.right - box.left) / card.shape.length
  const foot = 10
  const mid = (box.top + box.bottom - foot) / 2
  const touched = [...TIMING, ...MAKING].includes(pen.touched)
  const tint = touched ? pen.accent : pen.ink
  card.shape.forEach((tall, i) => {
    const lit = heard((i + 0.5) / card.shape.length)
    const half = Math.max(0.5, tall * (mid - box.top))
    ctx.fillStyle = lit ? tint : pen.soft
    ctx.globalAlpha = lit ? 1 : 0.45
    ctx.fillRect(box.left + i * step, mid - half, Math.max(1, step - 0.6),
      2 * half)
  })
  ctx.globalAlpha = 1
  ctx.strokeStyle = tint
  ctx.lineWidth = 1.5
  from.forEach((f) => {
    const at = Math.round(box.left + f * (box.right - box.left)) + 0.5
    ctx.beginPath()
    ctx.moveTo(at, box.bottom - 6)
    ctx.lineTo(at, box.bottom)
    ctx.stroke()
  })
}

// What the drops are made of, beside the tap, and a line saying so.
const drawSound = (pen, box, ui, sound, sizes, font) => {
  const { ctx } = pen
  const rung = ui.p.voice.plain === RUNG
  const card = sound.card()
  const says = (words) => {
    ctx.font = `500 12px ${font}`
    ctx.fillStyle = pen.soft
    ctx.fillText(words, box.left, box.bottom + 18)
  }
  if (!card) {
    return says(sound.busy()
      ? 'Listening to it'
      : 'Water, until you drop a sound')
  }
  if (rung) drawModes(pen, box, card)
  else drawSlices(pen, box, card, sizes, ui.p.ring.plain)
  says(rung ? 'What each drop rings with' : 'Where each drop is cut from')
}

const draw = (ui, sound) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const unrest = ui.p.unrest.plain / 100
  const split = Math.round(width * 0.6)
  const treeBox = { left: 52, right: split - 16, top: 12, bottom: height - 52 }
  const tapBox = {
    left: split + 8, right: width - 8, top: 12, bottom: height * 0.42
  }
  const laidBox = {
    left: split + 8, right: width - 8, top: height * 0.5, bottom: height - 52
  }
  drawTree(pen, treeBox, unrest, font)
  if (ui.p.voice.plain === WATER) {
    drawTap(pen, tapBox, ui.m.swell.value, ui.m.drip.value)
  } else {
    const { sizes } = patternAt(pointOf(unrest))
    drawTap(pen, { ...tapBox, right: tapBox.left + 40 }, ui.m.swell.value,
      ui.m.drip.value)
    drawSound(pen, {
      ...tapBox, left: tapBox.left + 60, bottom: height * 0.42 - 20
    }, ui, sound, sizes, font)
  }
  drawLaid(pen, laidBox, unrest, font)
  const comes = period(patternAt(pointOf(unrest)).gaps)
  const words = comes === null ? 'Never alike twice' : NAMES[comes]
  ctx.font = `500 12px ${font}`
  ctx.fillStyle = pen.soft
  ctx.fillText('Every gap between drops the faucet settles into, ' +
    'by Unrest', 2, height - 10)
  ctx.fillStyle = pen.ink
  ctx.fillText(words, width - ctx.measureText(words).width - 2,
    height - 10)
}

const PRESETS = [
  {
    name: 'Dotted drip',
    tags: ['Rhythm'],
    values: {}
  },
  {
    name: 'Steady tap',
    tags: ['Rhythm'],
    values: { unrest: 0, rise: 2, give: 20 }
  },
  {
    name: 'Long, short, short',
    tags: ['Rhythm'],
    values: { unrest: 25 }
  },
  {
    name: 'Never alike',
    tags: ['Slow'],
    values: { unrest: 40, ring: 450 }
  },
  {
    name: 'Chord coming apart',
    tags: ['Keys'],
    values: { unrest: 60, apart: 4, ring: 700, width: 100 }
  },
  {
    name: 'Played harder, less still',
    tags: ['Keys', 'Gentle'],
    values: { unrest: 20, touch: 100 }
  },
  {
    name: 'Rain on the roof',
    tags: ['Slow', 'Wide'],
    values: {
      rate: '1/16', unrest: 95, rise: 7, give: 120, splash: 40, ring: 120
    }
  },
  {
    name: 'Glasses under a leak',
    tags: ['Tuned'],
    values: {
      voice: 'Body', unrest: 60, rise: 0, give: 30, splash: 30, ring: 900
    },
    holds: 'Glass',
    brings: 'glass'
  },
  {
    name: 'Slow gong, broken',
    tags: ['Slow', 'Wide'],
    values: {
      voice: 'Body',
      rate: '1/4',
      unrest: 40,
      rise: 0,
      give: 15,
      splash: 20,
      ring: 2000
    },
    holds: 'Gong',
    brings: 'gong'
  },
  {
    name: 'Blocks in threes',
    tags: ['Rhythm'],
    values: {
      voice: 'Body', unrest: 25, rise: 0, give: 90, splash: 60, ring: 90
    },
    holds: 'Wood',
    brings: 'wood'
  },
  {
    name: 'Plucked by water',
    tags: ['Keys', 'Wide'],
    values: {
      voice: 'Body',
      rate: '1/16',
      unrest: 60,
      rise: 0,
      give: 0,
      splash: 40,
      ring: 700,
      width: 90
    },
    holds: 'String',
    brings: 'string'
  },
  {
    name: 'A word in pieces',
    tags: ['Voice', 'Rhythm'],
    values: {
      voice: 'Slices', unrest: 95, rise: 0, give: 40, splash: 0, ring: 420
    },
    holds: 'Voice',
    brings: 'voice'
  },
  {
    name: 'Snare come loose',
    tags: ['Drums', 'Rhythm'],
    values: {
      voice: 'Slices',
      rate: '1/32',
      unrest: 40,
      touch: 80,
      rise: 0,
      give: 60,
      splash: 0,
      ring: 160
    },
    holds: 'Snare',
    brings: 'snare'
  },
  {
    name: 'Glass bells',
    tags: ['Bright'],
    values: { unrest: 10, rise: 0, give: 0, splash: 0, ring: 1600 }
  }
]

// Dropping a sound on water is asking to hear it.
const soundFor = (ui) => soundOf(ui, {
  takes: () => ui.p.voice.plain === WATER ? [[ui.p.voice, RUNG]] : []
})

const pictureOf = (ui, sound) => {
  const el = picture(ui, draw(ui, sound), {
    label: 'Every time between drops the faucet settles into at each ' +
      'Unrest, as dots, with a line where Unrest is now; beside it ' +
      'the drop hanging at the tap, with the sound the drops are made ' +
      'of if there is one, and the drops of this pattern laid on the ' +
      'Rate. Drag across for Unrest',
    drag: { x: ui.p.unrest }
  })
  sound.on(() => el.refresh())
  return el
}

const page = (ui, sound) => [
  glass(
    header(ui, { note: 'Every key a dripping tap' }),
    stage(
      readouts(meter(ui.m.level, { title: 'Out' })),
      pictureOf(ui, sound))),
  sheet(
    groups(ui, [
      {
        name: 'Faucet',
        handles: [ui.p.unrest, ui.p.rate, ui.p.apart, ui.p.touch]
      },
      {
        name: 'Drop',
        handles: [ui.p.ring, ui.p.rise, ui.p.give, ui.p.splash]
      },
      {
        name: 'Level',
        handles: [ui.p.width, ui.p.output]
      }
    ], {
      render: (handle) => handle === ui.p.output
        ? value(handle, { ui, bipolar: true })
        : control(handle, { ui })
    }),
    foot(ui, choice(ui.p.voice, { ui }), soundPick(ui, sound)))
]

mount((ui) => page(ui, soundFor(ui)), { presets: PRESETS })
