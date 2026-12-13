// Cleave's page works out what each side gives a harmonic, to draw
// it. Each sum is held to the same numbers as the sound
// (tests/sound.rs): change one and change the other.

import test from 'mvt'
import {
  amplitudeAt, hzOf, modelLevel, noteFraction, sidesAt
} from './cleave.js'

const near = (a, b, by) => Math.abs(a - b) < by

test('a harmonic is all on its own side and between them the sides ' +
  'are combs', (assert) => {
  const cases = [
    // ratio, split, parted, evens left, left, right
    [2, 1, 1, true, 2, 0],
    [4, 1, 1, true, 2, 0],
    [1, 1, 1, true, 0, 2],
    [3, 1, 1, false, 2, 0],
    [2, 1, 1, false, 0, 2],
    [2, 0, 1, true, 1, 1],
    [3, 1, 0, true, 1, 1],
    [2, 0.5, 1, true, 1.5, 0.5],
    [1.5, 1, 1, true, Math.SQRT2, Math.SQRT2]
  ]
  cases.forEach(([ratio, split, parted, left, l, r]) => {
    const [a, b] = sidesAt(ratio, split, parted, left)
    assert.true(near(a, l, 1e-5) && near(b, r, 1e-5),
      `at ${ratio}: ${a}, ${b}`)
  })
})

test('the note meter is evenly in octaves, and read back', (assert) => {
  assert.is(noteFraction(82.4), 0)
  assert.is(noteFraction(1200), 1)
  const octave = noteFraction(164.8) - noteFraction(82.4)
  assert.true(near(noteFraction(440) - noteFraction(220), octave, 1e-6))
  ;[100, 261.6, 880].forEach((hz) => {
    assert.true(near(hzOf(noteFraction(hz)), hz, 1e-6), `${hz} Hz`)
  })
})

test('a harmonic is read apart from its neighbours', (assert) => {
  const rate = 48000
  const samples = Array.from({ length: 1000 }, (_, i) =>
    0.5 * Math.sin(2 * Math.PI * 400 * i / rate) +
    0.1 * Math.sin(2 * Math.PI * 800 * i / rate))
  assert.true(near(amplitudeAt(samples, rate, 400), 0.5, 0.02))
  assert.true(near(amplitudeAt(samples, rate, 800), 0.1, 0.02))
  assert.true(amplitudeAt(samples, rate, 1200) < 0.01)
  assert.is(modelLevel(1), 1)
})
