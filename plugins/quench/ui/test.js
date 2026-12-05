// Quench's page works out a note's path itself, to draw it. These hold
// it to the same numbers as the sound's own `foreseen`
// (tests/sound.rs): change one and change the other.

import test from 'mvt'
import { foreseen, followsIn, settles, EVERY_MS } from './foreseen.js'
import { tubeCurve } from '../../../kit/ui/kit.js'

const SHAPE = {
  regen: 3.4,
  leakMs: 150,
  chargeMs: 2,
  ringMs: 15,
  bias: 0,
  grid: 0,
  stage: 2
}

test('foreseen gives the numbers the sound is held to', (assert) => {
  const points = foreseen(SHAPE, 0.05, tubeCurve)
  const cases = [
    [10, 1.082052, 1.445700],
    [100, 0.000200, 1.269331],
    [500, 0.218663, 1.986254]
  ]

  cases.forEach(([ms, swing, charge]) => {
    const [a, b] = points[ms / EVERY_MS]
    assert.true(Math.abs(a - swing) < 1e-4 && Math.abs(b - charge) < 1e-4,
      `${ms} ms: ${a} ${b}`)
  })
  const [rate, falls] = settles(points)
  assert.is(rate, 6.5)
  assert.true(falls < 1e-3, `${falls}`)
})

test('a short leak holds steady, a long one quenches', (assert) => {
  const [steady, held] = settles(
    foreseen({ ...SHAPE, leakMs: 4 }, 0.05, tubeCurve))
  const [quenching] = settles(foreseen(SHAPE, 0.05, tubeCurve))

  assert.is(steady, 0)
  assert.true(held > 0.9, `${held}`)
  assert.true(quenching > 2, `${quenching}`)
})

test('a loosely tuned tank follows in the least it is tuned to',
  (assert) => {
    assert.true(Math.abs(followsIn(15) - 2 / (Math.PI * 220)) < 1e-12)
    assert.true(followsIn(300) > followsIn(15))
  })
