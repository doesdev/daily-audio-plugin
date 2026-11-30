// Lodestone's page works out what a hit leaves, how the memory is
// written over, how it fades and how the meter reads it, to draw them.
// Each is held to the same numbers as the sound (tests/sound.rs):
// change one and change the other.

import test from 'mvt'
import {
  STORY, leanOf, leftBy, scarFraction, story, wipedAfter, written
} from './core.js'

const near = (a, b, by = 1e-5) => Math.abs(a - b) < by

test('a harder hit writes over and a softer one only takes away',
  (assert) => {
    const cases = [
      [0, 0.5, 0.5],
      [0.5, 0.8, 0.8],
      [0.5, -0.8, -0.8],
      [0.8, 0.3, 0.8],
      [-0.8, -0.3, -0.8],
      [0.8, -0.4, 0.2],
      [-0.6, 0.3, -0.15],
      [0.4, 0, 0.4]
    ]
    cases.forEach(([was, hit, want]) => {
      const got = written(was, hit)
      assert.true(near(got, want, 1e-6), `${was} ${hit}: ${got}`)
    })
  })

test('what a hit leaves and how the meter reads it', (assert) => {
  const left = [
    [0, 1, 0],
    [1, 1, 0.761_594],
    [-1, 1, -0.761_594],
    [3, 0.5, 0.497_527],
    [0.2, 0.7, 0.138_158]
  ]
  left.forEach(([reach, memory, want]) => {
    const got = leftBy(reach, memory)
    assert.true(near(got, want), `${reach} ${memory}: ${got}`)
  })
  const read = [[0, 0.5], [1, 1], [-1, 0], [0.4, 0.7], [-2, 0]]
  read.forEach(([lean, fraction]) => {
    assert.true(near(scarFraction(lean), fraction, 1e-6), `${lean}`)
  })
  ;[0, 0.25, 0.5, 0.9, 1].forEach((fraction) => {
    const back = scarFraction(leanOf(fraction))
    assert.true(near(back, fraction, 1e-6), `${fraction}`)
  })
})

test('the memory fades as the sound has it', (assert) => {
  const cases = [
    [0.8, 1, 0, 0, 60, 0.786_778],
    [0.8, 1, 0, 0, 1, 0.294_304],
    [0.5, 0.5, 1, 0.1, 60, 0.067_106],
    [-0.6, 0.25, 0.5, 0.3, 8, -0.274_700],
    [0.9, 2, 0.25, 0, 8, 0.700_920]
  ]
  cases.forEach(([kept, seconds, wipe, body, hold, want]) => {
    const got = wipedAfter(kept, seconds, wipe, body, hold)
    assert.true(near(got, want), `${kept} ${seconds}: ${got}`)
  })
})

test('the story is struck, wiped as it rings and held through the rest',
  (assert) => {
    const told = story({ memory: 0.7, wipe: 0.25, hold: 8 })
    const at = (t) => told.reduce((best, step) =>
      Math.abs(step.t - t) < Math.abs(best.t - t) ? step : best)
    assert.is(at(0.1).kept, 0)
    assert.true(at(0.35).kept > 0.6, `${at(0.35).kept}`)
    // Rings, so it falls faster than through the rest after.
    const ringing = at(0.35).kept - at(1.0).kept
    const resting = at(2.0).kept - at(2.65).kept
    const [before, after] = [at(STORY.rest - 0.1), at(STORY.rest + 0.1)]
    assert.true(ringing > resting * 2, `${ringing} ${resting}`)
    // The softer hit the other way takes some back.
    assert.true(after.kept < before.kept, `${after.kept}`)
    assert.true(after.kept > 0, `${after.kept}`)
    // No memory, nothing told.
    const none = story({ memory: 0, wipe: 0.25, hold: 8 })
    assert.true(none.every((step) => step.kept === 0))
  })
