// Cone Rider's page works out the cone itself, to draw it. Each is
// held to the same numbers as the sound (tests/sound.rs): change one
// and change the other.

import test from 'mvt'
import { centsAt, qOf, reachAt, travel } from './cone.js'

const near = (assert, got, want, by, what) =>
  assert.true(Math.abs(got - want) < by, `${what}: ${got} for ${want}`)

test('damping sets how much the cone rings', (assert) => {
  const cases = [
    [0, 5], [0.5, 0.5 * Math.sqrt(10)], [0.6, 0.5 * 10 ** 0.4], [1, 0.5]
  ]
  cases.forEach(([damping, want]) =>
    near(assert, qOf(damping), want, 1e-4, `${damping}`))
})

test('the cone is where the sound has it, sample by sample', (assert) => {
  const rate = 48000
  const bass = Array.from({ length: 4800 },
    (_, i) => 0.5 * Math.sin(2 * Math.PI * 50 * i / rate))
  const at = travel(bass, rate, 80, qOf(0.6), 1)
  const cases = [[10, 0.000059], [100, 0.045602], [480, 0.395349],
    [960, -0.388273]]
  cases.forEach(([i, want]) => near(assert, at[i], want, 1e-5, `${i}`))
})

test('each note moves the cone as far as the sound has it', (assert) => {
  // Not the sound's numbers but its formula: tests/sound.rs renders
  // these and finds each within 3%.
  const q = qOf(0.6)
  const cases = [
    [30, 0.3, 1, Math.tanh(0.3 / Math.sqrt((1 - (30 / 80) ** 2) ** 2 +
      (30 / 80 / q) ** 2))],
    [80, 0.3, 1, Math.tanh(0.3 * q)],
    [50, 0.5, 4, Math.tanh(2 / Math.sqrt((1 - (50 / 80) ** 2) ** 2 +
      (50 / 80 / q) ** 2))]
  ]
  cases.forEach(([hz, size, push, want]) =>
    near(assert, reachAt(hz, size, 80, q, push), want, 1e-6, `${hz}`))
  assert.true(reachAt(20, 100, 80, q, 1) <= 1, 'never past its travel')
  assert.true(reachAt(640, 0.2, 80, q, 1) < reachAt(40, 0.2, 80, q, 1) / 20,
    'a high note moves it far less than a low one')
})

test('the bend named is the bend heard', (assert) => {
  const cases = [[50, 16, 1, 236.8], [50, 2, 0.5, 15.8], [100, 2, 1, 62.3]]
  cases.forEach(([hz, throw_, reach, want]) =>
    near(assert, centsAt(hz, throw_, reach), want, 0.5, `${hz} ${throw_}`))
})
