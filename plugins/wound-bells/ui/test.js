// Wound Bells' page reads its meters as the sound writes them
// (src/lib.rs, `BEND_SPAN` and `KEYS`, and the meters test in
// tests/sound.rs): change one and change the other.

import test from 'mvt'
import {
  BEND_SPAN, FLATTEST, KEYS, SHARPEST, bendOf, heightOf, keyOf, nameOf,
  said, saidShort, stretchesOf
} from './wound.js'

test('a bend meter reads as the sound writes it', (assert) => {
  assert.is(BEND_SPAN, 1200)
  assert.is(bendOf(0.5), 0)
  assert.is(bendOf(1), 1200)
  assert.is(bendOf(0), -1200)
  assert.is(bendOf(0.625), 300)
})

test('a key meter is a key over 128, nought a silent voice', (assert) => {
  assert.is(KEYS, 128)
  assert.is(keyOf(57 / 128), 57)
  assert.is(keyOf(0), null)
})

test('keys are named with middle C as C4', (assert) => {
  assert.is(nameOf(60), 'C4')
  assert.is(nameOf(57), 'A3')
  assert.is(nameOf(21), 'A0')
  assert.is(nameOf(37), 'C#2')
})

test('the glass reaches from a little flat to an octave up', (assert) => {
  assert.is(heightOf(FLATTEST), 0)
  assert.is(heightOf(SHARPEST), 1)
  assert.is(heightOf(-5000), 0)
  assert.true(heightOf(0) > 0.1 && heightOf(0) < 0.3)
  assert.true(heightOf(10) > heightOf(0))
  assert.true(heightOf(100) - heightOf(0) > heightOf(1200) - heightOf(1100))
})

test('a new key or a silence starts a new stretch', (assert) => {
  const a3 = 57 / 128
  const c4 = 60 / 128
  const keys = [[a3, a3, 0, c4, c4]]
  const bends = [[0.6, 0.55, 0.5, 0.5, 0.52]]
  const rings = [[0.9, 0.8, 0, 0.7, 0.6]]
  const runs = stretchesOf(keys, bends, rings)
  assert.is(runs.length, 2)
  assert.is(runs[0].key, 57)
  assert.is(runs[0].points.length, 2)
  assert.is(Math.round(runs[0].points[0].cents), 240)
  assert.is(runs[1].key, 60)
  assert.is(runs[1].points[0].at, 3)
})

test('it says how full the core is and the note bent most', (assert) => {
  assert.is(said(0.34, { key: 36, cents: 240.4 }),
    'Core 34% full, C2 +240 cents')
  assert.is(said(0, null), 'Core 0% full')
  assert.is(said(0.1, { key: 57, cents: -31 }),
    'Core 10% full, A3 -31 cents')
  assert.is(saidShort(0.5), '50% full')
})
