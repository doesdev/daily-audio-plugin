// Ballast's page works out what its bands do, to draw them. The sums
// are held to the sound's own figures (kit/dsp/src/inductor.rs):
// change one and change the other.

import test from 'mvt'
import {
  BELL, HIGH_SHELF, LOW_SHELF, acrossOf, dotDb, hardWith, hzAt, nearest,
  parts, said, saidShort, spanOf, stackWith
} from './ballast.js'
// The kit's page, from where it is kept: a plugin's page is given it
// beside its own files only when it is packed.
import {
  coilBandDb as bandDb, coilHardAt as hardAt
} from '../../../kit/ui/kit.js'

const stackDb = stackWith(bandDb)
const hardOf = hardWith(hardAt)
const near = (a, b, by) => Math.abs(a - b) < by
const bell = { shape: BELL, hz: 2500, gain: 6, q: 1.5, on: true }
const low = { shape: LOW_SHELF, hz: 120, gain: 5, q: 0.8, on: true }
const top = { shape: HIGH_SHELF, hz: 8000, gain: 5, q: 0.8, on: true }

test('a band that is off is not in the curve, whatever it is set to', (assert) => {
  const off = { ...bell, on: false, gain: 18 }

  assert.is(stackDb([off], 2500), 0)
  assert.is(stackDb([low, off, top], 2500), stackDb([low, top], 2500))
  assert.true(near(stackDb([bell], 2500), 6, 1e-9))
})

test('on one core every band moves up by the same as it fills', (assert) => {
  const hard = hardOf(0.6)

  assert.true(hard > 1)
  // The bell's ring is at the root of how hard the core is, times
  // its pitch, and as tall there as it was.
  assert.true(near(stackDb([bell], 2500 * Math.sqrt(hard), hard), 6, 1e-6))
  assert.true(stackDb([bell], 2500, hard) < 5)
  assert.is(hardOf(0), 1)
  assert.is(hardOf(3), hardAt(0.5))
})

test('a dot stands at its band\'s gain, half way for a shelf, and on the line when off', (assert) => {
  assert.is(dotDb(bell), 6)
  assert.is(dotDb(low), 2.5)
  assert.is(dotDb(top), 2.5)
  assert.is(dotDb({ ...bell, on: false }), 0)
})

test('the core\'s bar is the key\'s part and then the sound\'s own', (assert) => {
  assert.deepEqual(parts(0.6, 0.5), [0.5, 0.6 - 0.5])
  // The key cannot have put in more than is there.
  assert.deepEqual(parts(0.4, 0.9), [0.4, 0])
  assert.deepEqual(parts(0, 0), [0, 0])
  assert.deepEqual(parts(2, 0.25), [0.25, 0.75])
})

test('it says how full the core is and whose doing that is', (assert) => {
  assert.is(said(0, 0, true),
    'The core: nearly empty. The bands are as they are set')
  assert.is(said(0.62, 0.56, true), 'The core: 62% full, most of it the key')
  assert.is(said(0.5, 0.1, true),
    'The core: 50% full, most of it the sound itself')
  assert.is(said(0.5, 0.4, false), 'Every band is off')
  assert.is(saidShort(0.62, 0.56, true), '62% full, mostly the key')
  assert.is(saidShort(0.5, 0.1, true), '50% full, mostly the sound')
  assert.is(saidShort(0, 0, true), 'The core: nearly empty')
})

test('a pitch has a place across the picture, and back', (assert) => {
  assert.is(acrossOf(20), 0)
  assert.true(near(acrossOf(20000), 1, 1e-12))
  assert.true(near(hzAt(acrossOf(2500)), 2500, 1e-6))
})

test('the dot nearest the pointer is found, within reach', (assert) => {
  const spots = [[100, 50], [300, 80], [500, 40]]

  assert.is(nearest(spots, [305, 84]), 1)
  assert.is(nearest(spots, [200, 60]), -1)
})

test('the picture takes the least scale that holds the tallest band on', (assert) => {
  assert.is(spanOf([bell, low, top]), 9)
  assert.is(spanOf([{ ...bell, gain: -10 }]), 14)
  assert.is(spanOf([{ ...bell, gain: 18 }]), 20)
  assert.is(spanOf([{ ...bell, gain: 18, on: false }, low]), 9)
  assert.is(spanOf([]), 9)
})
