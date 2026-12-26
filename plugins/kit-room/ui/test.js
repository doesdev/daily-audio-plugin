// Where Kit Room's picture puts things: the room between its foot and
// its top, the gap under it while it waits, and what a press takes
// hold of.

import test from 'mvt'
import { TIMES, acrossOf, frameOf, heldAt, nearest } from './room.js'

const [WIDE, HIGH] = [500, 220]

test('with no predelay the room stands on the ground', (assert) => {
  const frame = frameOf(WIDE, HIGH, 0)

  assert.is(frame.bottom, frame.ground)
  assert.is(frame.ground, HIGH - 26)
})

test('the longer the predelay the further the room is off the ground', (assert) => {
  const lifts = [0, 0.25, 0.5, 1].map((wait) => {
    const { bottom, ground } = frameOf(WIDE, HIGH, wait)
    return ground - bottom
  })

  assert.true(lifts.every((lift, i) => !i || lift > lifts[i - 1]))
})

test('at its longest the predelay leaves the room most of the picture', (assert) => {
  const { top, bottom, ground } = frameOf(WIDE, HIGH, 1)

  assert.true(bottom - top > 0.75 * (ground - top))
})

test('nothing but the foot of the room moves with the predelay', (assert) => {
  const { bottom, ...rest } = frameOf(WIDE, HIGH, 0.6)
  const { bottom: still, ...before } = frameOf(WIDE, HIGH, 0)

  assert.deepEqual(rest, before)
  assert.true(bottom < still)
})

test('a press in the room takes the nearest time, and under it the predelay', (assert) => {
  const frame = frameOf(WIDE, HIGH, 0.5)
  const x = (hz) => frame.left + acrossOf(hz) * (frame.right - frame.left)

  TIMES.forEach(([key, hz]) => {
    assert.is(heldAt(frame, x(hz), frame.bottom - 20), key)
    assert.is(heldAt(frame, x(hz), frame.bottom + 4), 'predelay')
    assert.is(heldAt(frame, x(hz), frame.ground + 10), 'predelay')
  })
})

test('the nearest time is the nearest in octaves', (assert) => {
  assert.is(nearest(acrossOf(120)), 0)
  assert.is(nearest(acrossOf(130)), 1)
  assert.is(nearest(1), 4)
})
