// The page's own sums, with the same numbers as tests/sound.rs where
// the sound does them too.

import test from 'mvt'
import {
  BRIGHT, DOWN, EVEN, LENGTH, LOUD, OWN, PITCH, PLAYED, TURN, UP,
  laidOut, linedUp, measured, modelled, noteName, phraseOf, said, slots
} from './order.js'

const near = (a, b, by = 1e-9) => Math.abs(a - b) <= by

test('the line is by height and ties stay as played', (assert) => {
  const cases = [
    [[0.5, 0.2, 0.9, 0.4], false, [1, 3, 0, 2]],
    [[0.5, 0.2, 0.9, 0.4], true, [2, 0, 3, 1]],
    [[0.3, 0.3, 0.1], false, [2, 0, 1]],
    [[0.3, 0.3, 0.1], true, [0, 1, 2]]
  ]
  cases.forEach(([heights, down, want]) =>
    assert.deepEqual(linedUp(heights, down), want))
})

test('the places last as the rhythm says', (assert) => {
  const [gaps, longs] = [[0.2, 0.5, 0.3], [0.1, 0.4, 0.3]]
  const line = linedUp([0.5, 0.2, 0.9], false)
  const cases = [
    [PLAYED, [0.2, 0.5, 0.3]],
    [EVEN, [1 / 3, 1 / 3, 1 / 3]],
    [OWN, [0.4, 0.1, 0.3]]
  ]
  cases.forEach(([rhythm, want]) => {
    const got = slots(rhythm, gaps, longs, line)
    assert.true(got.every((v, i) => near(v, want[i])))
  })
})

test('a phrase is laid out as it is answered', (assert) => {
  const phrase = {
    heights: [0.5, 0.2, 0.9],
    gaps: [0.2, 0.5, 0.3],
    longs: [0.1, 0.4, 0.3],
    turned: true
  }
  const asked = { direction: UP, rhythm: PLAYED, keep: 1, fan: 0.5 }
  const { played, answered } = laidOut(phrase, asked)
  assert.deepEqual(played.map((n) => n.at), [0, 0.2, 0.7])
  assert.deepEqual(answered.map((n) => n.note), [1, 0, 2])
  assert.deepEqual(answered.map((n) => n.at), [0, 0.2, 0.7])
  // No note is longer than its place, nor than it was.
  assert.deepEqual(answered.map((n) => n.long), [0.2, 0.1, 0.3])
  assert.deepEqual(answered.map((n) => n.lean), [-0.5, 0, 0.5])
  assert.deepEqual(played.map((n) => Math.round(n.up * 100)), [43, 0, 100])

  const turned = laidOut(phrase, { ...asked, direction: TURN }).answered
  assert.deepEqual(turned.map((n) => n.note), [2, 0, 1])
  // Called from the top, the highest still stands where it stood.
  assert.deepEqual(turned.map((n) => n.lean), [0.5, 0, -0.5])
})

test('the meters are read as a phrase', (assert) => {
  const meters = {
    count: 2 / 8, turned: 0, sounding: 2 / 9, h1: 0.4, h2: 0.3, g1: 0.6,
    g2: 0.4, l1: 0.5, l2: 0.4
  }
  const phrase = phraseOf((key) => meters[key])
  assert.deepEqual(phrase, {
    heights: [0.4, 0.3],
    gaps: [0.6, 0.4],
    longs: [0.5, 0.4],
    turned: false,
    sounding: 1
  })
  assert.is(phraseOf(() => 0), null)
})

test('a note says what it measures', (assert) => {
  const at = (hz) => Math.log(hz / 20) / Math.log(1000)
  const cases = [
    [PITCH, at(440), 'A4'], [PITCH, at(7000), '7.0 kHz'],
    [BRIGHT, at(440), '440 Hz'], [LOUD, 0.8, '-12 dB'],
    [LENGTH, Math.log(25) / Math.log(800), '250 ms'], [LENGTH, 1, '8.0 s']
  ]
  cases.forEach(([order, height, want]) =>
    assert.is(measured(order, height), want))
  assert.is(noteName(261.6), 'C4')
  assert.is(noteName(82.4), 'E2')
})

test('the order is said in words', (assert) => {
  assert.is(said(PITCH, UP), 'Lowest to highest')
  assert.is(said(LOUD, DOWN), 'Loudest to softest')
  assert.is(said(LENGTH, TURN), 'Shortest to longest, then back')
})

test('the phrase shown at rest has the notes asked for', (assert) => {
  [2, 4, 8].forEach((n) => {
    const { heights, gaps, longs } = modelled(PITCH, n)
    assert.is(heights.length, n)
    assert.true(near(gaps.reduce((a, b) => a + b, 0), 1))
    assert.true(longs.every((l, i) => l > 0 && l <= gaps[i]))
  })
  assert.is(measured(PITCH, modelled(PITCH, 4).heights[0]), 'E4')
})
