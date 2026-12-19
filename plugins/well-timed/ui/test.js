// Well Timed's page works out the beating as the sound does
// (src/tuning.rs, and the tests of the same numbers in tests/sound.rs):
// change one and change the other.

import test from 'mvt'
import {
  meetingOf, movedOf, nameOf, oftenOf, rowsOf, said, swell, temperedCount
} from './meeting.js'

const near = (a, b, by = 1e-9) => Math.abs(a - b) < by

test('keys meet where the sound has them meet', (assert) => {
  const cases = [
    [0, [1, 1]], [1, [16, 15]], [3, [6, 5]], [4, [5, 4]], [7, [3, 2]],
    [12, [2, 1]], [15, [12, 5]], [16, [5, 2]], [19, [3, 1]], [24, [4, 1]],
    [28, [5, 1]]
  ]
  cases.forEach(([semis, at]) => assert.deepEqual(meetingOf(semis), at))
})

test('a third on C3 beats 10.4 times in four beats at 120', (assert) => {
  assert.true(near(temperedCount(52, 48, 120), 10.38, 0.02))
  assert.true(near(temperedCount(55, 48, 120), -0.89, 0.01))
  assert.true(near(temperedCount(52, 48, 60), 20.76, 0.04))
})

test('a swell is loudest on its beats and gone between them', (assert) => {
  assert.true(near(swell(8, 0), 1))
  assert.true(near(swell(8, 1 / 8), 1))
  assert.true(near(swell(8, 1 / 16), 0))
  assert.true(near(swell(-8, 1 / 8), 1))
  assert.true(near(swell(4, 1 / 8, 0.5), 1))
})

test('the rows are the meters that have a key', (assert) => {
  const meters = {
    key1: 55 / 127, low1: 48 / 127, count1: 8 / 256, moved1: 0.5 + 3 / 100
  }
  const [row, ...rest] = rowsOf((key) => meters[key] ?? 0)
  assert.is(rest.length, 0)
  assert.is(row.key, 55)
  assert.is(row.low, 48)
  assert.is(row.count, 8)
  assert.true(near(row.moved, 3))
})

test('a row says how often and how far in plain words', (assert) => {
  assert.is(nameOf(60), 'C4')
  assert.is(oftenOf(8), '1/8')
  assert.is(oftenOf(12), '1/8T')
  assert.is(oftenOf(9), '9 in 4 beats')
  assert.is(movedOf(-13.69), '-13.7 ct')
  assert.is(movedOf(2), '+2.0 ct')
  assert.is(movedOf(-0.01), '0.0 ct')
})

test('it says how far the furthest note was moved', (assert) => {
  const row = (key, low, count, moved) => ({ key, low, count, moved })
  assert.is(said([]), 'Hold two keys or more')
  assert.is(said([row(60, 60, 0, 0)]), 'C4 alone has nothing to beat against')
  assert.is(said([row(60, 60, 8, 12)]), 'C4 against its own second string')
  assert.is(said([row(64, 60, 8, -13.72), row(67, 60, 8, 4)]),
    'No note moved more than 13.7 cents')
})
