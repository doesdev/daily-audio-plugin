// Grit Iron's page works out where the walls stand and how many
// clicks their travel makes, to draw the staircase. Each is held to
// the same numbers as the sound (tests/sound.rs): change one and
// change the other.

import test from 'mvt'
import {
  COARSEST, FINEST, clicksPerTravel, fluxOf, pinned, walk
} from './loop.js'

const near = (a, b, by = 1e-9) => Math.abs(a - b) < by

test('the walls wait until the flux has pulled them past pinning',
  (assert) => {
    const cases = [
      [0, 0.2, 0.3, 0],
      [0, 0.5, 0.3, 0.2],
      [0.2, -0.5, 0.3, -0.2],
      [0.4, 0.6, 0.3, 0.4],
      [0.4, 1, 0, 1],
      [-0.7, -0.75, 0.1, -0.7]
    ]
    cases.forEach(([wall, flux, pinning, want]) => {
      const got = pinned(wall, flux, pinning)
      assert.true(near(got, want, 1e-12), `${wall} ${flux}: ${got}`)
    })
  })

test('grain runs from many fine clicks to a few coarse ones', (assert) => {
  const cases = [
    [0, FINEST],
    [1, COARSEST],
    [0.5, Math.sqrt(FINEST * COARSEST)],
    [-1, FINEST],
    [2, COARSEST]
  ]
  cases.forEach(([grain, want]) => {
    const got = clicksPerTravel(grain)
    assert.true(Math.abs(got - want) / want < 1e-5, `${grain}: ${got}`)
  })
})

const swing = (reach, n = 400) => Array.from({ length: n },
  (_, i) => reach * Math.cos(2 * Math.PI * i / n))

test('a swing inside pinning never steps', (assert) => {
  const points = walk(swing(0.25), 0.3, 20)
  assert.true(points.every((p) => !p.jumps))
  assert.true(points.every((p) => p.wall === points[0].wall))
})

test('a wider swing steps, more for a finer grain', (assert) => {
  const count = (steps) => walk(swing(1), 0.3, steps)
    .filter((p) => p.jumps).length
  assert.true(count(3) > 0, `${count(3)}`)
  assert.true(count(100) > count(3) * 5, `${count(100)} ${count(3)}`)
})

test('just after the flux turns the walls hold', (assert) => {
  // The swing starts at its top, turning: the walls stand until the
  // flux has come back twice the pinning.
  const points = walk(swing(1), 0.3, 50)
  const first = points.findIndex((p) => p.jumps)
  assert.true(points[first].flux < 1 - 0.6 + 1e-9, `${points[first].flux}`)
})

test('the flux of a sine stands round nought', (assert) => {
  const rate = 48000
  const tone = Array.from({ length: 960 },
    (_, i) => 0.5 * Math.sin(2 * Math.PI * 50 * i / rate))
  const flux = fluxOf(tone, rate, 60, 1)
  const top = Math.max(...flux)
  const bottom = Math.min(...flux)
  assert.true(near(top, -bottom, 1e-9), `${top} ${bottom}`)
  // A full level note at the core's size swings it one either way,
  // so half as loud at 50 Hz swings it 0.6.
  assert.true(Math.abs(top - 0.6) < 0.01, `${top}`)
})
