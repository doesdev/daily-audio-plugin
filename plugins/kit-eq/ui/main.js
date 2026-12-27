// Kit EQ's editor: the kit's equaliser and nothing round it. The
// glass is the curve over the sound, with a dot for each band; the
// sheet is the chosen band's numbers. All of it is the kit's
// `equaliser`, built from the boards in design/canvas/eq. Beside the
// picture is a column for the sound as two halves, since a band can
// work on the middle or the sides: what is heard, how alike the
// sides are, a bar for each half, the levels, and Output and
// Balance. It can be put away.

import {
  mount, glass, header, stage, column, readouts, meter, sheet, foot,
  equaliser, listen, value, h, icon, kept, keep, helped
} from './kit/kit.js'

// A band of a preset: its settings by name, for band `n` from 1.
const band = (n, settings) => Object.fromEntries(
  Object.entries({ on: 'On', ...settings })
    .map(([field, value]) => [`eq${n}_${field}`, value]))

const PRESETS = [
  {
    name: 'A low cut and some air',
    tags: ['Voice', 'Bright'],
    values: {
      ...band(1, { shape: 'Low cut', hz: 80, slope: '24 dB/oct' }),
      ...band(2, { shape: 'High shelf', hz: 9000, gain: 3 })
    }
  },
  {
    name: 'Less mud, more presence',
    tags: ['Mix'],
    values: {
      ...band(1, { hz: 280, gain: -3, q: 1.2 }),
      ...band(2, { hz: 3200, gain: 2.5, q: 0.9 })
    }
  },
  {
    name: 'The sides have no bass',
    tags: ['Wide', 'Mix'],
    values: band(1, {
      shape: 'Low cut', hz: 160, slope: '12 dB/oct', place: 'Side'
    })
  },
  {
    name: 'Tames a harsh top when it is loud',
    tags: ['Bright', 'Follows'],
    values: band(1, {
      hz: 4500, q: 2, follows: 'On', threshold: -32, range: -6
    })
  },
  {
    name: 'A tilt toward the top',
    tags: ['Bright', 'Gentle'],
    values: band(1, { shape: 'Tilt', hz: 1000, gain: 2 })
  },
  {
    name: 'Telephone',
    tags: ['Effect'],
    values: {
      ...band(1, { shape: 'Low cut', hz: 400, slope: '36 dB/oct' }),
      ...band(2, { shape: 'High cut', hz: 3200, slope: '36 dB/oct' }),
      ...band(3, { hz: 1500, gain: 5, q: 1.5 })
    }
  }
]

// A meter's 0 to 1 as it is said: -60 dB to 0, or silent.
export const saysLevel = (fraction) => (fraction <= 0
  ? 'silent'
  : `${Math.round(-60 * (1 - fraction))} dB`)

// One half of the sound as a bar: as long as it is loud going out,
// with a tick where it came in.
const half = (name, came, goes) => {
  const [said, fill, tick] = [h('b'), h('i.eq-half-fill'), h('i.eq-half-came')]
  const el = h('div.eq-half', {
    role: 'img'
  }, h('span.eq-half-name', {}, name, said), h('span.eq-half-bar', {},
    fill, tick))
  const show = () => {
    said.textContent = saysLevel(goes.value)
    fill.style.width = `${goes.value * 100}%`
    tick.style.left = `${came.value * 100}%`
    el.setAttribute('aria-label', `${name}: ${saysLevel(goes.value)} going ` +
      `out, ${saysLevel(came.value)} as it came in`)
  }
  came.on(show)
  goes.on(show)
  show()
  return el
}

// A level as a thin bar standing up, for the column put away.
const thin = (name, handle) => {
  const fill = h('i')
  const el = h('div.eq-thin', {}, h('span.eq-thin-bar', {}, fill),
    h('span.eq-thin-name', {}, name))
  const show = () => { fill.style.height = `${handle.value * 100}%` }
  handle.on(show)
  show()
  return el
}

mount((ui) => {
  const eq = equaliser(ui, { key: true, grow: true })
  // The column beside the picture can be put away: the picture takes
  // its width and the levels stay as two thin bars.
  const fold = helped(h('button.eq-fold', { type: 'button' }), 'The column',
    'Put away, the picture has its width. The levels stay as two thin bars.')
  const side = column(
    h('div.eq-top', {}, fold, eq.gain),
    h('div.eq-shown', {},
      listen(ui.p.listen, { ui }),
      half('Middle', ui.m.mid_in, ui.m.mid),
      half('Sides', ui.m.side_in, ui.m.side),
      readouts(
        meter(ui.m.input, { title: 'In' }),
        meter(ui.m.level, { title: 'Out' })),
      h('div.eq-levers', {},
        value(ui.p.output, { ui, bipolar: true }),
        value(ui.p.balance, { ui, bipolar: true }))),
    h('div.eq-away', {}, thin('In', ui.m.input), thin('Out', ui.m.level)))
  side.classList.add('eq-side')
  const folded = (away) => {
    side.dataset.away = String(away)
    fold.replaceChildren(icon(away ? 'next' : 'prev'))
    fold.setAttribute('aria-label',
      away ? 'Show the column' : 'Put the column away')
    fold.setAttribute('aria-pressed', String(away))
  }
  // Whether it is away is found again the next time the editor opens.
  const KEEP = 'Kit EQ: column'
  fold.addEventListener('click', () => {
    const away = side.dataset.away !== 'true'
    keep(KEEP, away ? 'away' : 'shown')
    folded(away)
  })
  folded(kept(KEEP) === 'away')
  return [
    glass(
      header(ui, { note: 'The kit\'s equaliser, alone', extra: eq.phase }),
      stage(side, eq.picture)),
    sheet(eq.row, eq.values, foot(ui, eq.foot))
  ]
}, { presets: PRESETS })
