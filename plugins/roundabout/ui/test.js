// Roundabout's page draws from sums the sound is made with. Each is
// held to the same numbers as tests/sound.rs has: change one and
// change the other.

import test from 'mvt'
import {
  PARTS, beatOf, carried, centreOf, heardRing, heightOf, inside, place,
  rings
} from './ring.js'

const near = (a, b, by = 5e-4) => Math.abs(a - b) < by

const RESTS = {
  parts: 2,
  swing: 0.8,
  loudest: 0,
  other: true,
  slowest: 0.25,
  fastest: 8,
  reach: 5,
  from: 80,
  to: 20000
}

const widest = (ring) => Math.max(...ring.map(([x]) => Math.abs(x)))

test('where a part stands is the sum the sound uses', (assert) => {
  const cases = [
    [1, 0, 0, 1, -1],
    [1, 0, 0, -1, 1],
    [0.5, 1, 1, 1, 1],
    [0.5, 1, -1, -1, -1],
    [-0.6, 0.8, 0.5, 1, 0.98995],
    [0.6, 0.8, 0.5, 1, 0.14142]
  ]
  cases.forEach(([climbing, standing, loudest, turn, want]) => {
    const got = place(climbing, standing, loudest, turn)
    assert.true(near(got, want), `${climbing} ${standing}: ${got}`)
  })
})

test('how much of a beat is carried is the sum the sound uses', (assert) => {
  [[5, 5, 0.5], [10, 5, 0.94118], [1, 5, 0.0016]].forEach(
    ([deep, reach, want]) =>
      assert.true(near(carried(deep, reach), want), `${deep} dB`))
})

test('the parts are centred where the sound has them', (assert) => {
  [[0, 24, 63], [12, 24, 2046], [23, 24, 14692]].forEach(
    ([index, parts, want]) => {
      const got = centreOf(index, parts)
      assert.true(near(got / want, 1, 0.02), `${index}: ${got}`)
    })
  assert.is(heightOf(40), 0)
  assert.is(heightOf(16000), 1)
})

test('the chord drawn has a ring a part, quicker the higher', (assert) => {
  PARTS.forEach((count, parts) =>
    assert.is(rings({ ...RESTS, parts }).length, count))
  assert.true(beatOf(2000) > beatOf(200) * 9)
})

test('a ring is as wide as Swing, and shut where nothing moves', (assert) => {
  const drawn = rings(RESTS)
  assert.true(near(widest(drawn[8]), 0.8, 0.06), `${widest(drawn[8])}`)
  assert.true(widest(rings({ ...RESTS, from: 1000 })[4]) < 0.01)
  assert.true(inside(500, 80, 400) < 0.01)
})

test('neighbours go round against each other, or all one way', (assert) => {
  const way = (ring) => {
    const [[x], [y]] = [ring[0], ring[1]]
    return Math.sign(y - x)
  }
  // The same moment of the beat in two parts, whichever way each goes.
  const alike = (other) => {
    const drawn = rings({ ...RESTS, other })
    const same = rings({ ...RESTS, other: false })
    return [8, 9].map((i) => way(drawn[i]) * way(same[i]))
  }
  assert.deepEqual(alike(true), [1, -1])
  assert.deepEqual(alike(false), [1, 1])
})

test('a part that has fallen silent has no path', (assert) => {
  assert.deepEqual(heardRing([0.5, 0.5], [0, 0]), [])
  const [[across, front]] = heardRing([0.9], [1])
  assert.true(near(across, 0.8) && near(front, 1))
})
