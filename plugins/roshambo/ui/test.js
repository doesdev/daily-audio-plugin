// Roshambo's page reads its meters as the sound writes them
// (src/lib.rs, `REST_HAND` and `show`, and the test of the meters in
// tests/sound.rs): change one and change the other.

import test from 'mvt'
import {
  REST, handOf, handsAt, middleOf, nameOf, pathsOf, placesOf, said,
  standingOf
} from './ring.js'

const A3 = 57 / 129
const E4 = 64 / 129
const near = (a, b) => Math.abs(a - b) < 1e-9

test('a hand meter is a key over 129, all of it a rest', (assert) => {
  assert.is(REST, 129)
  assert.is(handOf(0), null)
  assert.is(handOf(A3), 57)
  assert.is(handOf(1), REST)
})

test('hands are named with middle C as C4, and silence as rest', (assert) => {
  assert.is(nameOf(60), 'C4')
  assert.is(nameOf(57), 'A3')
  assert.is(nameOf(61), 'C#4')
  assert.is(nameOf(REST), 'rest')
})

test('the hands of a reading stop at the first empty one', (assert) => {
  const hands = handsAt([[A3], [E4], [0], [0.3]], [[0.2], [0.9], [0], [1]], 0)
  assert.deepEqual(hands, [{ hand: 57, stands: 0.2 }, { hand: 64, stands: 0.9 }])
})

test('the ring begins at the top and goes round to the right', (assert) => {
  const [a, b, c] = placesOf(3)
  assert.true(near(a.x, 0) && near(a.y, -1))
  assert.true(b.x > 0.8 && near(b.y, 0.5))
  assert.true(c.x < -0.8 && near(c.y, 0.5))
  assert.deepEqual(placesOf(1), [{ x: 0, y: 0 }])
  const [left, right] = placesOf(2)
  assert.true(near(left.x, -1) && near(left.y, 0) && near(right.x, 1))
})

test('the point stands at the one who leads alone', (assert) => {
  const at = middleOf([0, 1, 0].map((stands) => ({ stands })))
  assert.true(near(at.x, placesOf(3)[1].x) && near(at.y, 0.5))
  const even = middleOf([0.3, 0.3, 0.3].map((stands) => ({ stands })))
  assert.true(near(even.x, 0) && near(even.y, 0))
  assert.is(middleOf([]), null)
  assert.is(middleOf([{ stands: 0 }, { stands: 0 }]), null)
})

test('a path breaks where the hands in the ring change', (assert) => {
  const hands = [[A3, A3, A3, A3], [0, E4, E4, 0]]
  const stands = [[1, 1, 0.5, 1], [0, 0, 0.5, 0]]
  const paths = pathsOf(hands, stands)
  assert.deepEqual(paths.map((p) => p.map(({ at }) => at)), [[0], [1, 2], [3]])
  assert.true(near(paths[1][1].x, 0))
})

test('how one hand stood is followed wherever it was told', (assert) => {
  const hands = [[A3, A3], [0, E4]]
  const stands = [[0.4, 0.5], [0, 0.6]]
  assert.deepEqual(standingOf(hands, stands, 64), [0, 0.6])
  assert.deepEqual(standingOf(hands, stands, 57), [0.4, 0.5])
  assert.deepEqual(standingOf([[1], [1]], [[0.2], [0.7]], REST, 1), [0.7])
})

test('it says who leads and who is next', (assert) => {
  const ring = (...stands) =>
    stands.map((s, i) => ({ hand: [57, 61, 64][i], stands: s }))
  assert.is(said(ring(0.9, 0.1, 0)), 'A3 leads, C#4 is next')
  assert.is(said(ring(0.1, 0.1, 0.9)), 'E4 leads, A3 is next')
  assert.is(said([{ hand: 57, stands: 1 }]), 'A3 alone, with nobody to lose to')
  assert.is(said([{ hand: 57, stands: 0.1 }, { hand: REST, stands: 0.8 }]),
    'A rest leads, A3 is next')
  assert.is(said([]), 'Hold three keys or more')
})
