// Kindling's page reads its meters as the sound writes them
// (src/lib.rs, `SHOWN_HEAT` and the key meters, and the meters test in
// tests/sound.rs): change one and change the other.

import test from 'mvt'
import {
  KEYS, SHOWN_HEAT, heatOf, keyOf, nameOf, said, saidShort, stretchesOf
} from './heat.js'

test('a heat meter reads as the sound writes it', (assert) => {
  assert.is(SHOWN_HEAT, 1.4)
  assert.is(heatOf(0), 0)
  assert.true(Math.abs(heatOf(1 / 1.4) - 1) < 1e-9)
  assert.true(Math.abs(heatOf(1) - 1.4) < 1e-9)
})

test('a key meter is a key over 128, nought a silent voice', (assert) => {
  assert.is(KEYS, 128)
  assert.is(keyOf(57 / 128), 57)
  assert.is(keyOf(0), null)
})

test('keys are named with middle C as C4', (assert) => {
  assert.is(nameOf(60), 'C4')
  assert.is(nameOf(57), 'A3')
  assert.is(nameOf(61), 'C#4')
})

test('a new key or a silence starts a new stretch', (assert) => {
  const a3 = 57 / 128
  const e4 = 64 / 128
  const keys = [[a3, a3, 0, e4, e4]]
  const heats = [[0.1, 0.2, 0, 0.5, 0.6].map((h) => h / 1.4)]
  const runs = stretchesOf(keys, heats)
  assert.is(runs.length, 2)
  assert.is(runs[0].key, 57)
  assert.is(runs[0].points.length, 2)
  assert.true(Math.abs(runs[0].points[1].heat - 0.2) < 1e-9)
  assert.is(runs[1].key, 64)
  assert.is(runs[1].points[0].at, 3)
})

test('it says how warm the newest key is and where it holds', (assert) => {
  const key = (heats) =>
    ({ key: 57, points: heats.map((heat, at) => ({ at, heat })) })
  assert.is(said(0.36, key([0.2, 0.42])),
    'A3 warming, 42% hot; the valve holds a note over 36%')
  assert.is(said(0.36, key([0.8, 0.7])),
    'A3 cooling, 70% hot; the valve holds a note over 36%')
  assert.is(said(0.36, key([1, 1])),
    'A3 at its heat, 100% hot; the valve holds a note over 36%')
  assert.is(said(0.36, null), 'The valve holds a note over 36%')
  assert.is(said(1.4, null), 'The valve never holds a note')
  assert.is(saidShort(0.36), 'Holds over 36%')
})
