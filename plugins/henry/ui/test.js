// Henry's page works out where its peaks are, to draw them. The sums
// are held to the sound's own figures (kit/dsp/src/inductor.rs):
// change one and change the other.

import test from 'mvt'
import {
  AGO, FROM, TO, acrossOf, before, hardWith, hzAt, peaksOf, peaksWith,
  placeOf, said, saidShort
} from './henry.js'
// The kit's page, from where it is kept: a plugin's page is given it
// beside its own files only when it is packed.
import {
  coilBandDb as bandDb, coilHardAt as hardAt
} from '../../../kit/ui/kit.js'

const peaksDb = peaksWith(bandDb)
const hardOf = hardWith(hardAt)
const near = (a, b, by) => Math.abs(a - b) < by
const set = { rest: 450, peak: 14, upper: 8, q: 5 }

test('there are two peaks an octave apart, or one with the upper at nothing', (assert) => {
  assert.deepEqual(peaksOf(set).map((band) => band.hz), [450, 900])
  assert.deepEqual(peaksOf(set).map((band) => band.gain), [14, 8])
  assert.is(peaksOf({ ...set, upper: 0 }).length, 1)
})

test('at rest each peak is as tall as it is set, where it is set', (assert) => {
  // Each stands a little on the other's skirt, as the sound's do.
  assert.true(near(peaksDb(set, 450), 14, 0.5))
  assert.true(near(peaksDb(set, 900), 8, 0.8))
  assert.true(peaksDb(set, 640) < 4)
  assert.true(near(peaksDb({ ...set, upper: 0 }, 450), 14, 1e-9))
})

test('a fuller core moves both peaks up by the same and never down', (assert) => {
  const fulls = [0, 0.2, 0.5, 1]
  const places = fulls.map((full) => placeOf(450, hardOf(full)))

  assert.is(places[0], 450)
  places.slice(1).forEach((at, n) => assert.true(at > places[n]))
  // The upper stays an octave over the lower wherever they are.
  fulls.forEach((full) => assert.true(near(
    placeOf(900, hardOf(full)) / placeOf(450, hardOf(full)), 2, 1e-12)))
  // And each is as tall where it has gone to as it was at rest.
  const hard = hardOf(0.6)
  const alone = { ...set, upper: 0 }
  assert.true(near(peaksDb(alone, placeOf(450, hard), hard), 14, 1e-6))
})

test('a full core leaves a peak about an octave and a third up', (assert) => {
  const octaves = Math.log2(placeOf(450, hardAt(1)) / 450)

  assert.true(near(octaves, 1.37, 0.01))
})

test('the meter is the fullest the core has been: the picture takes half', (assert) => {
  assert.is(hardOf(0), 1)
  assert.is(hardOf(1), hardAt(0.5))
  assert.is(hardOf(7), hardAt(0.5))
})

test('where they have been is the moments back that it has, unlike now', (assert) => {
  const rising = Array.from({ length: 40 }, (_, i) => i / 40)
  const now = rising[rising.length - 1]

  assert.deepEqual(before(rising, now), AGO.map((back) => rising[39 - back]))
  assert.deepEqual(before([0.5, 0.5, 0.5], 0.5), [])
  assert.deepEqual(before(Array(40).fill(0.5), 0.5), [])
  assert.deepEqual(before([], 0.3), [])
})

test('a pitch has a place across the picture, and back', (assert) => {
  assert.is(acrossOf(FROM), 0)
  assert.true(near(acrossOf(TO), 1, 1e-12))
  assert.is(acrossOf(20), 0)
  assert.true(near(hzAt(acrossOf(900)), 900, 1e-6))
})

test('it says how full the core is and where the peaks are', (assert) => {
  assert.is(said(0, [450, 900]),
    'The core: nearly empty. The peaks are where they rest')
  assert.is(said(0.7, [884, 1768]),
    'The core: 70% full. The peaks are at 880 and 1770 Hz')
  assert.is(said(0, [450]),
    'The core: nearly empty. The peak is where it rests')
  assert.is(said(0.5, [702]), 'The core: 50% full. The peak is at 700 Hz')
})

test('with no room it says the same in fewer words', (assert) => {
  assert.is(saidShort(0, [450, 900]), 'The core: nearly empty')
  assert.is(saidShort(0.7, [884, 1768]), '70% full: 880 and 1770 Hz')
})
