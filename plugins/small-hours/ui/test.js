// Small Hours' page works out what its contour is, to draw it. The
// sums are held to the sound's own figures (kit/dsp/src/inductor.rs):
// change one and change the other.

import test from 'mvt'
import {
  RING, acrossOf, contourWith, hardWith, hzAt, keepOf, keptDb, liftsOf,
  said, saidShort, spanOf
} from './hours.js'
// The kit's page, from where it is kept: a plugin's page is given it
// beside its own files only when it is packed.
import {
  COIL_FLOOR, coilBandDb, coilHardAt as hardAt
} from '../../../kit/ui/kit.js'

const contourDb = contourWith(coilBandDb)
const hardOf = hardWith(hardAt)
const near = (a, b, by) => Math.abs(a - b) < by
const set = { bass: 8, under: 100, top: 5, over: 8000 }

test('the two lifts are shelves, the bass under and the top over', (assert) => {
  const [bass, top] = liftsOf(set)

  assert.deepEqual([bass.hz, bass.gain, bass.q], [100, 8, RING])
  assert.deepEqual([top.hz, top.gain, top.q], [8000, 5, RING])
  assert.true(bass.shape !== top.shape)
})

test('played quietly the contour is all there, and the middle left alone', (assert) => {
  assert.true(near(contourDb(set, 25), 8, 0.4))
  assert.true(near(contourDb(set, 19000), 5, 0.6))
  assert.true(Math.abs(contourDb(set, 900)) < 0.4)
})

test('a lift kept in part is the sound and that part of what was added', (assert) => {
  assert.is(keptDb(8, 1), 8)
  assert.true(near(keptDb(8, 0), 0, 1e-12))
  // 8 dB is 1.51 added; 0.15 of that is 1.8 dB.
  assert.true(near(keptDb(8, 0.15), 1.77, 0.02))
  assert.is(keptDb(0, 0.5), 0)
})

test('a fuller core passes less, and a full one no less than its floor', (assert) => {
  const fulls = [0, 0.25, 0.5, 1]
  const lifts = fulls.map((full) => contourDb(set, 25, hardOf(full)))

  lifts.slice(1).forEach((db, n) => assert.true(db < lifts[n]))
  assert.is(keepOf(1), 1)
  assert.true(near(keepOf(hardAt(1)), COIL_FLOOR, 1e-9))
  // The least the picture draws: what a core quite full still passes.
  assert.true(near(contourDb(set, 25, hardAt(1)), 1.77, 0.15))
})

test('the top goes with the bass, being on the same core', (assert) => {
  const hard = hardOf(0.8)

  assert.true(contourDb(set, 19000, hard) < contourDb(set, 19000) - 1.5)
})

test('the picture takes the least scale that holds the taller lift', (assert) => {
  assert.is(spanOf({ bass: 5, top: 3 }), 6)
  assert.is(spanOf(set), 9)
  assert.is(spanOf({ bass: 12, top: 5 }), 13)
})

test('it says how full the core is and what the bass lift has come to', (assert) => {
  assert.is(said(0, 8, 8), 'The core: nearly empty. The contour is all there')
  assert.is(said(0.75, 3.31, 8),
    'The core: 75% full. The bass lift is at 3.3 of 8.0 dB')
  assert.is(saidShort(0, 8, 8), 'The contour is all there')
  assert.is(saidShort(0.75, 3.31, 8), 'Bass lift 3.3 of 8.0 dB')
})

test('a pitch has a place across the picture, and back', (assert) => {
  assert.is(acrossOf(20), 0)
  assert.true(near(hzAt(acrossOf(100)), 100, 1e-6))
})
