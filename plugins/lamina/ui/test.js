// Lamina's page works out how far the core stretches and how wide a
// gap Loose opens, to draw the iron's butterfly and its stack. Each is
// held to the same numbers as the sound (tests/sound.rs): change one
// and change the other.

import test from 'mvt'
import { fluxOf, gap, said, strainWith } from './iron.js'
// The kit's page, from where it is kept: a plugin's page is given it
// beside its own files only when it is packed.
import { ironCurve } from '../../../kit/ui/kit.js'

const strain = strainWith(ironCurve)
const near = (a, b, by) => Math.abs(a - b) < by

test('the stretch is the square of the magnetisation and has no sign',
  (assert) => {
    const cases = [
      [0, 1, 0, 0],
      [0.5, 1, 1, 0.213552],
      [-0.5, 1, 1, 0.213552],
      [0.3, 1, 0, 0.089637],
      [0.3, 2, 1, 0.288422],
      [5, 4, 1, 1],
      [0.3, 0, 0, 0.089637]
    ]
    cases.forEach(([flux, push, iron, want]) => {
      const got = strain(flux, push, iron)
      assert.true(near(got, want, 1e-5), `${flux} ${push} ${iron}: ${got}`)
    })
  })

test('loose opens a gap from none to a half', (assert) => {
  const cases = [
    [0, null],
    [-1, null],
    [0.5, 0.14],
    [1, 0.5],
    [2, 0.5],
    [0.001, 0.02 + 0.48 * 0.001 * 0.001]
  ]
  cases.forEach(([loose, want]) => {
    const got = gap(loose)
    if (want === null) return assert.is(got, null)
    assert.true(near(got, want, 1e-9), `${loose}: ${got}`)
  })
})

test('the flux of a sine stands round nought', (assert) => {
  const rate = 48000
  const tone = Array.from({ length: 960 },
    (_, i) => 0.5 * Math.sin(2 * Math.PI * 50 * i / rate))
  const flux = fluxOf(tone, rate, 60)
  const top = Math.max(...flux)
  assert.true(near(top, -Math.min(...flux), 1e-9))
  // A full level note at the core's size swings it one either way,
  // so half as loud at 50 Hz swings it 0.6.
  assert.true(near(top, 0.6, 0.01), `${top}`)
})

test('the stack is said in words from loose and the meters', (assert) => {
  assert.is(said(0.3, 0, 0), 'The iron is still')
  assert.is(said(0, 0.5, 0), 'Clamped tight')
  assert.is(said(0.3, 0.5, 1), 'Rattling')
  assert.is(said(0.3, 0.5, 0), 'Loose, not thrown')
})
