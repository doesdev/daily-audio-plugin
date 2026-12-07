// Bifilar's page works out what its two bands do, to draw them. The
// sums are held to the sound's own figures (kit/dsp/src/inductor.rs):
// change one and change the other.

import test from 'mvt'
import {
  BELL, HIGH_SHELF, acrossOf, bandWith, dotDb, hardWith, hardsWith, hzAt,
  nearest, parts, said, saidShort, spanOf
} from './bifilar.js'
// The kit's page, from where it is kept: a plugin's page is given it
// beside its own files only when it is packed.
import {
  coilBandDb, coilHardAt as hardAt
} from '../../../kit/ui/kit.js'

const bandDb = bandWith(coilBandDb)
const hardsOf = hardsWith(hardAt)
const near = (a, b, by) => Math.abs(a - b) < by
const mid = { shape: BELL, hz: 300, gain: -4, q: 1.2, on: true }
const side = { shape: HIGH_SHELF, hz: 6000, gain: 6, q: 0.8, on: true }

test('a band that is off is not drawn doing anything', (assert) => {
  assert.true(near(bandDb(mid, 300), -4, 1e-9))
  assert.is(bandDb({ ...mid, on: false, gain: 18 }, 300), 0)
})

test('on one core each half finds it as hard as both have made it', (assert) => {
  const [m, s] = hardsOf([0.5, 0.1], 1)

  assert.true(near(m, s, 1e-12))
  assert.is(m, hardWith(hardAt)(0.6))
  // A loud middle has moved the sides' band, though the sides are
  // quiet.
  assert.true(hardsOf([0.5, 0], 1)[1] > 1.5)
})

test('with none of the core shared each half is on its own', (assert) => {
  const [m, s] = hardsOf([0.5, 0], 0)

  assert.true(m > 1.5)
  assert.is(s, 1)
  // Half shared, the other feels half of it.
  assert.is(hardsOf([0.5, 0], 0.5)[1], hardWith(hardAt)(0.25))
})

test('the core\'s bar is the middle\'s part and then the sides\'', (assert) => {
  assert.deepEqual(parts(0.5, 0.1), [0.5, 0.1])
  assert.deepEqual(parts(0, 0), [0, 0])
  // Together they are never more than the bar.
  const [m, s] = parts(0.9, 0.6)
  assert.true(near(m + s, 1, 1e-12))
  assert.true(near(m / s, 1.5, 1e-12))
})

test('it says how full the core is and which half filled it', (assert) => {
  assert.is(said(0, 0, true),
    'The core: nearly empty. Both bands are as they are set')
  assert.is(said(0.5, 0.1, true), 'The core: 60% full, most of it the middle')
  assert.is(said(0.1, 0.4, true), 'The core: 50% full, most of it the sides')
  assert.is(said(0.5, 0.4, false), 'Both bands are off')
  assert.is(saidShort(0.5, 0.1, true), '60% full, mostly the middle')
  assert.is(saidShort(0, 0, true), 'The core: nearly empty')
})

test('a dot stands at its band\'s gain, half way for a shelf, and on the line when off', (assert) => {
  assert.is(dotDb(mid), -4)
  assert.is(dotDb(side), 3)
  assert.is(dotDb({ ...side, on: false }), 0)
})

test('the picture takes the least scale that holds the tallest band on', (assert) => {
  assert.is(spanOf([mid, side]), 9)
  assert.is(spanOf([{ ...mid, gain: 18 }, side]), 20)
  assert.is(spanOf([{ ...mid, gain: 18, on: false }, side]), 9)
})

test('a pitch has a place across the picture, and the nearest dot is found', (assert) => {
  assert.is(acrossOf(20), 0)
  assert.true(near(hzAt(acrossOf(6000)), 6000, 1e-6))
  assert.is(nearest([[100, 50], [300, 80]], [305, 84]), 1)
  assert.is(nearest([[100, 50], [300, 80]], [200, 60]), -1)
})
