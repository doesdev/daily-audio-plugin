// Tickler's page draws the tank's tuning by the sound's own sum
// (`kit_dsp::tank_q`), held to it by the same numbers in
// tests/sound.rs: change one and change the other.

import test from 'mvt'
import {
  FROM, TO, acrossOf, buildsOf, hzAt, passes, said, saidShort, tankQ
} from './tickler.js'

const near = (a, b, by) => Math.abs(a - b) < by

test('the tank is tuned as sharply as the sound has it', (assert) => {
  const cases = [[15, 220, 2], [40, 440, 8.0045], [100, 1000, 45.479]]
  cases.forEach(([ring, hz, q]) => assert.true(near(tankQ(ring, hz), q, 1e-3)))
})

test('the tank passes all at its pitch and less either side', (assert) => {
  assert.true(near(passes(220, 4, 220), 1, 1e-9))
  assert.true(passes(220, 4, 440) < 0.2)
  assert.true(near(passes(220, 4, 110), passes(220, 4, 440), 1e-9))
  assert.true(passes(220, 20, 240) < passes(220, 4, 240))
})

test('a pitch goes across the picture and comes back', (assert) => {
  assert.is(acrossOf(FROM), 0)
  assert.is(acrossOf(TO), 1)
  assert.true(near(hzAt(acrossOf(220)), 220, 1e-6))
})

test('pulses are counted by how often they build again', (assert) => {
  // Four seconds at 30 readings a second, building every 6.
  const pulsing = Array.from({ length: 120 }, (_, i) => (i % 6 < 3 ? 1 : 0))
  assert.true(near(buildsOf(pulsing), 5, 0.3))
  const held = Array.from({ length: 120 }, () => 0.8)
  assert.is(buildsOf(held), 0)
  assert.is(buildsOf([]), 0)
  // Quiet ones among loud ones are as many.
  const mixed = pulsing.map((v, i) => v * (i < 60 ? 0.06 : 0.9))
  assert.true(near(buildsOf(mixed), 5, 0.3))
  assert.is(buildsOf(pulsing.map((v) => v * 0.01)), 0)
})

test('the words say the pace, and short when there is no room', (assert) => {
  assert.is(said(5), 'building 5.0 times a second')
  assert.is(said(12.4), 'building 12 times a second')
  assert.is(saidShort(0), 'not pulsing')
  assert.true(said(0).startsWith('not pulsing'))
  assert.is(said(8, true), 'building 8.0 times a second, in time')
  assert.is(said(0, true), 'not pulsing: too little at its pitch')
})
