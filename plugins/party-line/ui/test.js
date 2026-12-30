// Party Line's page works the circuit out to draw it. The sums are held
// to the sound's own figures (kit/dsp/src/arms.rs), which were worked
// out apart from both: change one and change the other.

import test from 'mvt'
import {
  COILS, acrossOf, addedDb, alone, amplifiersSay, hzAt, leansMost, nearest,
  nearestPitch, ohmsOf, pitchOf, togetherDb
} from './strip.js'
// The kit's page, from where it is kept: a plugin's page is given it
// beside its own files only when it is packed.
import { COIL_BELL, coilBandDb } from '../../../kit/ui/kit.js'

const near = (a, b, by) => Math.abs(a - b) < by
const band = (n, at, gain) => ({ n, at, gain })

test('the picture is the circuit the sound goes through', (assert) => {
  const cases = [
    [[band(0, 1, 16)], [[20, 5.1589], [63.246, 15.9543], [2000, 0.0722]]],
    [[band(0, 1, -16)], [[35.566, -1.2588], [63.246, -14.4409]]],
    [[band(1, 3, 6)], [[632.456, 1.5915], [3556.559, 3.9441]]],
    [[band(2, 3, 12)], [[6324.555, 3.2813], [20000, 2.0344]]],
    [[band(0, 1, 12), band(1, 2, -9), band(2, 1, 9)],
      [[20, 5.3999], [1124.683, -7.7813], [3556.559, 7.457]]],
    [[band(1, 3, 12), band(2, 0, 12)],
      [[1124.683, 8.3947], [2000, 13.1815], [11246.826, 4.2311]]]
  ]

  cases.forEach(([bands, points]) => points.forEach(([hz, db]) => assert.true(
    near(togetherDb(bands, hz), db, 0.001), `${togetherDb(bands, hz)} at ${hz}`
  )))
})

test('a band alone is the gain it is turned to at its own pitch', (assert) => {
  COILS.forEach((_, n) => [0, 1, 2, 3].forEach((at) =>
    [16, 3, -5, -16].forEach((gain) => assert.true(
      near(togetherDb([band(n, at, gain)], pitchOf(n, at)), gain, 1e-9)))))
  assert.is(ohmsOf(0), null)
  assert.true(near(togetherDb([band(0, 0, 0)], 30), 0, 1e-9))
})

test('alone, a band is what the coil\'s window draws of it', (assert) => {
  [band(0, 1, 12), band(1, 2, 3), band(2, 3, -8)].forEach((one) =>
    [30, 200, 1500, 9000].forEach((hz) => assert.true(near(
      coilBandDb({ shape: COIL_BELL, ...alone(one) }, hz),
      togetherDb([one], hz), 1e-6))))
})

test('side by side two lifts come to far less than they would added', (assert) => {
  const both = [band(1, 3, 12), band(2, 0, 12)]
  assert.true(near(togetherDb(both, 2450), 11.5, 0.1))
  assert.true(addedDb(both, 2450) > 20)
  const { hz, by } = leansMost(both)
  assert.true(by > 8 && hz > 1800 && hz < 3400)
  assert.is(leansMost([band(1, 3, 12)]), null)
})

test('a fuller coil rings higher', (assert) => {
  const one = [band(0, 1, 12)]
  const at = pitchOf(0, 1)
  assert.true(togetherDb(one, at * 1.5, [2.25, 1, 1]) >
    togetherDb(one, at, [2.25, 1, 1]))
})

test('a dot lands on the nearest of its four pitches', (assert) => {
  const cases = [[0, 25, 0], [0, 80, 1], [0, 90, 2], [1, 20000, 3], [2, 20, 0]]
  cases.forEach(([n, hz, at]) => assert.is(nearestPitch(n, hz), at))
  assert.true(near(hzAt(acrossOf(440)), 440, 1e-9))
  assert.is(nearest([[10, 10], [40, 10]], [36, 12]), 1)
  assert.is(nearest([[10, 10]], [90, 90]), -1)
})

test('what is left in the amplifiers is said in words', (assert) => {
  const cases = [
    [0, 0, 'Both amplifiers at rest'],
    [0.1, 0.5, '6 dB left in the last amplifier'],
    [0.25, 0.1, '12 dB left in the first amplifier'],
    [0.3, 1, 'The last amplifier has run out'],
    [1, 0.3, 'The first amplifier has run out'],
    [1, 1, 'Both amplifiers have run out']
  ]
  cases.forEach(([first, last, said]) =>
    assert.is(amplifiersSay(first, last), said))
})
