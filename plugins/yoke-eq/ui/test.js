// Yoke's page works out what each band does, to draw it. The sums
// are held to the sound's own figures (kit/dsp/src/inductor.rs):
// change one and change the other.

import test from 'mvt'
import {
  BELL, HIGH_SHELF, LOW_SHELF, acrossOf, hardWith, holdWith, hzAt, nearest,
  noteAt, stackWith, stretches
} from './yoke.js'
// The kit's page, from where it is kept: a plugin's page is given it
// beside its own files only when it is packed.
import {
  coilBandDb as bandDb, coilHardAt as hardAt, coilHold
} from '../../../kit/ui/kit.js'

const stackDb = stackWith(bandDb)
const hardOf = hardWith(hardAt)

const near = (a, b, by) => Math.abs(a - b) < by
const bell = { shape: BELL, hz: 1000, gain: 9, q: 2 }

test('at rest a band is the plain one: a bell lifts by its gain at its pitch', (assert) => {
  assert.true(near(bandDb(bell, 1000), 9, 1e-9))
  assert.true(near(bandDb(bell, 20), 0, 0.05))
  assert.true(near(bandDb({ ...bell, gain: -12 }, 1000), -12, 1e-9))
})

test('a shelf lifts one side, leaves the other, and is half way at its pitch', (assert) => {
  const low = { shape: LOW_SHELF, hz: 700, gain: 8, q: 0.707 }
  const high = { ...low, shape: HIGH_SHELF }

  assert.true(near(bandDb(low, 20), 8, 0.1))
  assert.true(near(bandDb(low, 16000), 0, 0.1))
  assert.true(near(bandDb(low, 700), 4, 0.1))
  assert.true(near(bandDb(high, 16000), 8, 0.1))
  assert.true(near(bandDb(high, 30), 0, 0.1))
  assert.true(near(bandDb(high, 700), 4, 0.1))
})

test('a core harder to magnetise moves the ring up and widens it', (assert) => {
  const hard = 4
  // The ring is at the root of how hard the core is, times its pitch,
  // and as tall there as it was.
  assert.true(near(bandDb(bell, 2000, hard), 9, 1e-6))
  assert.true(bandDb(bell, 1000, hard) < 4)
  // Wider: an octave over the ring it has fallen less than it did.
  assert.true(bandDb(bell, 4000, hard) > bandDb(bell, 2000) + 1)
})

test('a core is easy at rest and one over its floor when full', (assert) => {
  assert.is(hardAt(0), 1)
  assert.true(near(hardAt(1), 1 / 0.15, 1e-9))
  assert.is(hardAt(7), hardAt(1))
})

test('on one core every band is as hard as the fullest; apart, each as its own', (assert) => {
  const full = [0.8, 0.1, 0]

  assert.deepEqual(hardOf(full, 0), full.map((f) => hardAt(f / 2)))
  assert.deepEqual(hardOf(full, 1), [0.8, 0.8, 0.8].map((f) => hardAt(f / 2)))
  assert.deepEqual(hardOf([0, 0, 0], 1), [1, 1, 1])
})

test('three bands add up to one curve', (assert) => {
  const bands = [bell, { ...bell, gain: -3 }, { ...bell, gain: 2 }]

  assert.true(near(stackDb(bands, 1000), 8, 1e-9))
})

test('a pitch has a place across the picture, and back', (assert) => {
  assert.is(acrossOf(20), 0)
  assert.true(near(acrossOf(20000), 1, 1e-12))
  assert.true(near(hzAt(acrossOf(3200)), 3200, 1e-6))
})

test('the dot nearest the pointer is found, within reach', (assert) => {
  const spots = [[100, 50], [300, 80], [500, 40]]

  assert.is(nearest(spots, [305, 84]), 1)
  assert.is(nearest(spots, [200, 60]), -1)
})

const holdOf = holdWith(coilHold, bandDb)
const flat = { shape: BELL, hz: 3200, gain: 0, q: 1 }
const low = { shape: LOW_SHELF, hz: 120, gain: 0, q: 1 }
const ring = { shape: BELL, hz: 73.4, gain: 12, q: 4 }
const nickel = { drive: 0.7, size: 100, iron: 0 }

test('a band before it in the row brings both levels down by its lift', (assert) => {
  const alone = holdOf([low, ring, flat], nickel, 0, 98)
  const after = holdOf([{ ...low, gain: 4 }, ring, flat], nickel, 0, 98)
  const lift = bandDb({ ...low, gain: 4 }, 98)

  assert.true(near(alone.catches, -21.4, 0.1))
  assert.true(near(alone.letsGo, -24.7, 0.1))
  assert.true(near(alone.catches - after.catches, lift, 1e-9))
  assert.true(near(alone.letsGo - after.letsGo, lift, 1e-9))
  // One after it changes what is heard and not where it is caught.
  const over = holdOf([low, ring, { ...flat, hz: 98, gain: 6 }], nickel, 0, 98)
  assert.is(over.catches, alone.catches)
  assert.true(near(over.to - alone.to, 6, 1e-9))
})

test('the input is pushed in before any of them', (assert) => {
  const [at, pushed] = [0, 9].map((db) =>
    holdOf([low, ring, flat], nickel, db, 98))

  assert.true(near(at.catches - pushed.catches, 9, 1e-9))
})

test('what would take more than full scale to catch is not held', (assert) => {
  assert.is(holdOf([low, ring, flat], { ...nickel, drive: 0.1 }, 0, 98), null)
  assert.is(holdOf([low, { ...ring, gain: 0 }, flat], nickel, 0, 98), null)
})

test('the held pitches are one stretch from a little over the band up', (assert) => {
  const held = (bands) =>
    stretches((hz) => holdOf(bands, nickel, 0, hz))
  const [stretch, ...more] = held([low, ring, flat])

  assert.is(more.length, 0)
  assert.true(hzAt(stretch[0].across) > ring.hz)
  assert.true(stretch.every(({ from, to }) => to > from))
  assert.deepEqual(held([low, { ...ring, q: 1 }, flat]), [])
})

test('a pitch is taken to the note nearest it', (assert) => {
  assert.true(near(noteAt(100), 97.999, 0.001))
  assert.true(near(noteAt(440), 440, 1e-9))
})
