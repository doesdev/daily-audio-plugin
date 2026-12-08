// Second Wind's page works out when a hit comes again by the rule the
// sound plays it by, held to it by the same numbers in tests/sound.rs
// (`the_hit_comes_again_each_time_the_ring_has_fallen_as_far_as_depth`):
// change one and change the other.

import test from 'mvt'
import {
  AGAIN, HEARD, dbOf, fallingAt, heard, modelled, paceOf, saidOf
} from './wind.js'

const near = (a, b, by) => Math.abs(a - b) < by

test('the hit comes again each time the ring has fallen depth', (assert) => {
  assert.true(near(paceOf(6, 20), 0.3, 1e-9))
  assert.true(near(paceOf(12, 20), 0.6, 1e-9))
  assert.is(paceOf(6, 0), Infinity)
})

test('the shown ring brings its hit back at that pace', (assert) => {
  const n = 400
  const moments = modelled({
    depth: 6, repeats: 3, fromDb: -6, dbPerSecond: 20, hitAt: 0.25, n
  })
  const at = (kind) => moments
    .map((m, i) => (m.event === kind ? i * 4 / n : null))
    .filter((t) => t !== null)
  assert.is(at(HEARD).length, 1)
  const again = at(AGAIN)
  assert.is(again.length, 3)
  again.forEach((t, k) => assert.true(near(t, 0.25 + 0.3 * (k + 1), 0.011)))
})

test('the shown ring steps down depth at each hit again', (assert) => {
  const moments = modelled({
    depth: 6, repeats: 2, fromDb: -6, dbPerSecond: 20, hitAt: 0.25, n: 400
  })
  const lines = [...new Set(moments.map((m) => m.next))]
  assert.deepEqual(lines, [null, -12, -18])
})

test('a ring that does not fall shows nothing coming again', (assert) => {
  const moments = modelled({
    depth: 6, repeats: 3, fromDb: -6, dbPerSecond: 0, hitAt: 0.25
  })
  assert.is(moments.filter((m) => m.event === AGAIN).length, 0)
  assert.is(saidOf(6, 0), 'The ring is not falling: nothing comes again')
})

test('the meters are read as the glass draws them', (assert) => {
  assert.is(dbOf(0), null)
  assert.is(dbOf(1), 0)
  assert.true(near(dbOf(0.5), -30, 1e-9))
  const moments = heard([0, 0.9, 0.8], [0, 0.7, 0.7], [0, 1, 0])
  assert.deepEqual(moments.map((m) => m.event), [0, 1, 0])
})

test('how fast the ring falls is read from its last moments', (assert) => {
  // 30 moments a second: 0.5 dB a moment is 15 dB a second.
  const moments = Array.from({ length: 120 }, (_, i) => ({
    ring: i < 10 ? null : -6 - (i - 10) * 0.5,
    next: null,
    event: i === 10 ? HEARD : 0
  }))
  assert.true(near(fallingAt(moments), 15, 1e-6))
  assert.is(saidOf(9, 15), 'Falling 15 dB a second: again every 600 ms')
})

test('a fall is read from the last stretch long enough to read', (assert) => {
  // A long fall of 15 dB a second, then a hit too near the end.
  const moments = Array.from({ length: 120 }, (_, i) => ({
    ring: i < 10 ? null : -6 - (i - 10) * 0.5,
    next: null,
    event: i === 10 || i === 117 ? HEARD : 0
  }))
  assert.true(near(fallingAt(moments), 15, 1e-6))
  const none = moments.map((m) => ({ ...m, ring: null }))
  assert.is(fallingAt(none), null)
})
