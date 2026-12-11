// Inrush's page reads its meters as the sound writes them (src/lib.rs,
// `SPAN` and `KEYS`, and the meters test in tests/sound.rs): change
// one and change the other.

import test from 'mvt'
import {
  FULL, KEYS, SPAN, keyOf, nameOf, offsetOf, pastFull, said, saidShort,
  stretchesOf, swingOf
} from './flux.js'

test('an offset meter reads as the sound writes it', (assert) => {
  assert.is(SPAN, 2.5)
  assert.is(offsetOf(0.5), 0)
  assert.is(offsetOf(1), 2.5)
  assert.is(offsetOf(0), -2.5)
  assert.true(Math.abs(offsetOf(0.6) - 0.5) < 1e-9)
})

test('a swing meter reads as the sound writes it', (assert) => {
  assert.is(swingOf(0), 0)
  assert.true(Math.abs(swingOf(0.24) - 0.6) < 1e-9)
  assert.is(swingOf(0.4), 1)
})

test('a key meter is a key over 128, nought a silent voice', (assert) => {
  assert.is(KEYS, 128)
  assert.is(keyOf(45 / 128), 45)
  assert.is(keyOf(0), null)
})

test('keys are named with middle C as C4', (assert) => {
  assert.is(nameOf(60), 'C4')
  assert.is(nameOf(45), 'A2')
  assert.is(nameOf(21), 'A0')
  assert.is(nameOf(37), 'C#2')
})

test('a swing past full is told by how far past it reaches', (assert) => {
  assert.is(FULL, 1)
  assert.is(pastFull({ offset: 0, swing: 0.6 }), 0)
  assert.true(Math.abs(pastFull({ offset: 0.6, swing: 0.6 }) - 0.2) < 1e-9)
  assert.true(Math.abs(pastFull({ offset: -0.9, swing: 0.3 }) - 0.2) < 1e-9)
})

test('a new key or a silence starts a new stretch', (assert) => {
  const a2 = 45 / 128
  const e3 = 52 / 128
  const keys = [[a2, a2, 0, e3, e3]]
  const offsets = [[0.62, 0.56, 0.5, 0.6, 0.55]]
  const swings = [[0.24, 0.24, 0, 0.2, 0.2]]
  const runs = stretchesOf(keys, offsets, swings)
  assert.is(runs.length, 2)
  assert.is(runs[0].key, 45)
  assert.is(runs[0].points.length, 2)
  assert.true(Math.abs(runs[0].points[0].offset - 0.6) < 1e-9)
  assert.true(Math.abs(runs[0].points[0].swing - 0.6) < 1e-9)
  assert.is(runs[1].key, 52)
  assert.is(runs[1].points[0].at, 3)
})

test('it says how full the fullest core is and how the newest started',
  (assert) => {
    const newest = (offset, swing) =>
      ({ key: 45, points: [{ at: 0, offset, swing }] })
    assert.is(said(0.92, newest(0.6, 0.6)),
      'Fullest core 92%, A2 started 1.0 swings off centre')
    assert.is(said(0.5, newest(0.01, 0.6)),
      'Fullest core 50%, A2 started centred')
    assert.is(said(0, null), 'Fullest core 0%')
    assert.is(saidShort(0.5), '50% full')
  })
