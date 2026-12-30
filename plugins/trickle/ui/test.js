// Trickle's page works out each opening as the sound does
// (src/tap.rs, and the test of the same numbers in tests/sound.rs):
// change one and change the other.

import test from 'mvt'
import { fallen, heightOf, holdS, pattern } from './drops.js'

const near = (a, b, by = 1e-6) => Math.abs(a - b) < by

test('a drop opens the gate as far as the sound has it', (assert) => {
  const cases = [
    [0.25, 0.5, 0.5],
    [3, 1, 2],
    [0.1, 1, 0.25],
    [2, 0, 1]
  ]
  cases.forEach(([size, weight, want]) => {
    const got = heightOf(size, weight)
    assert.true(near(got, want), `${size} at ${weight}: ${got}`)
  })
})

test('and holds it open as long', (assert) => {
  const cases = [[60, 0.5, 0.03], [485, 5, 1.94], [60, 0.1, 0.015]]
  cases.forEach(([open, size, want]) => {
    const got = holdS(open, size)
    assert.true(near(got, want, 1e-9), `${open} ms, ${size}: ${got}`)
  })
})

test('a drop is found where the count moves on', (assert) => {
  const drops = fallen({
    counts: [0, 0, 1 / 64, 1 / 64, 2 / 64],
    sizes: [0, 0, 0.25, 0, 0.5],
    since: [0, 0, 0, 0, 1 / 240],
    gaps: [0, 0, 0, 0, 0.0625]
  })
  assert.is(drops.length, 2)
  assert.is(drops[0].at, 2)
  assert.true(near(drops[1].at, 3.5))
  assert.true(near(drops[1].size, 2))
  assert.true(near(drops[1].gap, 0.25))
})

test('the gaps are named by how many kinds there are', (assert) => {
  assert.is(pattern([1, 1, 1, 1]), 'Falling evenly')
  assert.is(pattern([1.5, 0.5, 1.5, 0.5]), 'Long and short')
  assert.is(pattern([1.55, 0.91, 0.94, 1.55, 0.91, 0.94]),
    'Long, short, short')
  assert.is(pattern([1, 1.3, 0.6, 0.9, 1.2]), 'Never the same twice')
  assert.is(pattern([1, 1]), 'Waiting for drops')
})
