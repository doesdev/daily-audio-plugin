// Drip Feed's page works the faucet out as the sound does
// (src/faucet.rs, and the test of the same numbers in tests/sound.rs):
// change one and change the other.

import test from 'mvt'
import {
  flow, intervals, pattern, period, placeOf, reachOf, tree
} from './faucet.js'

const near = (a, b, by = 1e-6) => Math.abs(a - b) < by

test('the drops fall when the sound has them fall', (assert) => {
  const cases = [
    [0.25, [1.548, 0.910, 0.942]],
    [0.6, [0.872, 2.589, 0.872]]
  ]
  cases.forEach(([unrest, want]) => {
    const got = intervals(unrest, 3)
    want.forEach((w, i) => assert.true(near(got[i], w), `${unrest}: ${got}`))
  })
})

test('less water is more unrest', (assert) => {
  assert.true(flow(0) > flow(0.5) && flow(0.5) > flow(1))
})

test('each pattern comes round as often as the sound\'s does', (assert) => {
  const cases = [[0, 1], [0.25, 3], [0.6, 2], [0.4, null]]
  cases.forEach(([unrest, want]) => {
    assert.is(period(pattern(unrest, 24).gaps), want, `${unrest}`)
  })
})

test('the tree has a column for each unrest, gaps about one', (assert) => {
  const t = tree(5, 8)
  assert.is(t.length, 5)
  assert.is(t[4].unrest, 1)
  t.forEach((c) => {
    const mean = c.gaps.reduce((a, g) => a + g, 0) / c.gaps.length
    assert.true(near(mean, 1, 1e-9))
  })
})

test('a slice is taken from where the sound takes it', (assert) => {
  // The same numbers are in tests/sound.rs.
  const places = [[0.2, 0], [0.4, 0], [1, 0.342857], [3, 0.8]]
  places.forEach(([size, want]) =>
    assert.true(near(placeOf(size, 0.8), want, 1e-3), `${size}`))
  const shapes = [
    [[1, 1, 1, 1, 1], 0.8], [[1, 0.5, 0.2, 0.1, 0], 0.4], [[1, 0, 0, 0, 0], 0]
  ]
  shapes.forEach(([shape, want]) =>
    assert.true(near(reachOf(shape), want), `${shape}`))
})
