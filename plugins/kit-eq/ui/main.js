// Kit EQ's editor: the kit's equaliser and nothing round it. The
// glass is the curve over the sound, with a dot for each band; the
// sheet is the chosen band's numbers. All of it is the kit's
// `equaliser`, built from the boards in design/canvas/eq.

import {
  mount, glass, header, stage, column, readouts, meter, sheet, foot,
  equaliser
} from './kit/kit.js'

// A band of a preset: its settings by name, for band `n` from 1.
const band = (n, settings) => Object.fromEntries(
  Object.entries({ on: 'On', ...settings })
    .map(([field, value]) => [`eq${n}_${field}`, value]))

const PRESETS = [
  {
    name: 'A low cut and some air',
    values: {
      ...band(1, { shape: 'Low cut', hz: 80, slope: '24 dB/oct' }),
      ...band(2, { shape: 'High shelf', hz: 9000, gain: 3 })
    }
  },
  {
    name: 'Less mud, more presence',
    values: {
      ...band(1, { hz: 280, gain: -3, q: 1.2 }),
      ...band(2, { hz: 3200, gain: 2.5, q: 0.9 })
    }
  },
  {
    name: 'The sides have no bass',
    values: band(1, {
      shape: 'Low cut', hz: 160, slope: '12 dB/oct', place: 'Side'
    })
  },
  {
    name: 'Tames a harsh top when it is loud',
    values: band(1, {
      hz: 4500, q: 2, follows: 'On', threshold: -32, range: -6
    })
  },
  {
    name: 'A tilt toward the top',
    values: band(1, { shape: 'Tilt', hz: 1000, gain: 2 })
  },
  {
    name: 'Telephone',
    values: {
      ...band(1, { shape: 'Low cut', hz: 400, slope: '36 dB/oct' }),
      ...band(2, { shape: 'High cut', hz: 3200, slope: '36 dB/oct' }),
      ...band(3, { hz: 1500, gain: 5, q: 1.5 })
    }
  }
]

mount((ui) => {
  const eq = equaliser(ui, { key: true })
  return [
    glass(
      header(ui, { note: 'The kit\'s equaliser, alone', extra: eq.phase }),
      stage(
        column(
          readouts(
            meter(ui.m.input, { title: 'In' }),
            meter(ui.m.level, { title: 'Out' }))),
        eq.picture)),
    sheet(eq.row, eq.values, foot(ui, eq.foot))
  ]
}, { presets: PRESETS })
