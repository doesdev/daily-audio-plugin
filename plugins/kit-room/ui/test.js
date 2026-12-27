// Where Kit Room's picture puts things: the room between its foot and
// its top, the gap under it while it waits, what a press takes hold of,
// how near two dots may stand, and the line, held to what the room does.

import { readFileSync } from 'node:fs'
import test from 'mvt'
import {
  APART, POINTS, acrossOf, frameOf, heldAt, nearest, pitchAt, pitchSaid,
  placed, roomFor, secondsAt
} from './room.js'

const [WIDE, HIGH] = [500, 220]
const FIVE = [63, 250, 1000, 4000, 16000]
  .map((hz) => ({ hz, secs: 2, wide: 0.2 }))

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

test('a press in the room takes the nearest dot, and under it the predelay', (assert) => {
  const frame = frameOf(WIDE, HIGH, 0.5)
  const x = (hz) => frame.left + acrossOf(hz) * (frame.right - frame.left)

  FIVE.forEach(({ hz }, i) => {
    assert.is(heldAt(frame, FIVE, x(hz), frame.bottom - 20), i)
    assert.is(heldAt(frame, FIVE, x(hz), frame.bottom + 4), 'predelay')
    assert.is(heldAt(frame, FIVE, x(hz), frame.ground + 10), 'predelay')
  })
})

test('the nearest dot is the nearest in octaves', (assert) => {
  assert.is(nearest(FIVE, acrossOf(120)), 0)
  assert.is(nearest(FIVE, acrossOf(130)), 1)
  assert.is(nearest(FIVE, 1), 4)
})

test('a dot goes no nearer its neighbours than a third of an octave', (assert) => {
  const [lo, hi] = roomFor(FIVE, 2)

  assert.true(Math.abs(lo - 250 * APART) < 0.01)
  assert.true(Math.abs(hi - 4000 / APART) < 0.01)
  assert.deepEqual([roomFor(FIVE, 0)[0], roomFor(FIVE, 4)[1]], [20, 20000])
})

test('dots asked for out of order are drawn where the room puts them', (assert) => {
  const at = placed(FIVE.map((point) => ({ ...point, hz: 1000 })))

  assert.is(at[0].hz, 1000)
  assert.true(at.every(({ hz }, i) => !i || hz >= at[i - 1].hz * APART * 0.999))
})

test('a place across is the pitch that stands there', (assert) => {
  FIVE.forEach(({ hz }) =>
    assert.true(Math.abs(pitchAt(acrossOf(hz)) / hz - 1) < 1e-9))
  assert.deepEqual([63, 999.6, 1000, 4520, 16000].map(pitchSaid),
    ['63 Hz', '1000 Hz', '1 kHz', '4.5 kHz', '16 kHz'])
})

test('the line goes through every dot, however wide the others reach', (assert) => {
  const wides = [
    [0.2, 0.2, 0.2, 0.2, 0.2], [0.2, 4, 0.2, 0.2, 0.2],
    [2, 0.2, 3, 0.2, 1], [4, 4, 4, 4, 4], [0.5, 0.2, 0.2, 0.2, 4]
  ]
  const secs = [1.4, 2.6, 1.2, 2.2, 0.9]

  wides.forEach((wide) => {
    const points = FIVE.map(({ hz }, i) =>
      ({ hz, secs: secs[i], wide: wide[i] }))
    const line = secondsAt(points)
    points.forEach(({ hz, secs }) => {
      const off = line(hz) / secs - 1
      assert.true(Math.abs(off) < 1e-6, `${wide} at ${hz}: off by ${off}`)
    })
  })
})

test('the line drawn is the time the room really takes', (assert) => {
  const rooms = readFileSync(
    new URL('../tests/figures.txt', import.meta.url), 'utf8')
    .split('\n').filter((row) => row && !row.startsWith('#'))
  const read = (part) => part.trim().split(' ')
    .map((one) => one.split(':').map(Number))

  assert.true(rooms.length >= 6)
  rooms.forEach((row) => {
    const [asked, does] = row.split('|').map(read)
    const line = secondsAt(asked.map(([hz, secs, wide]) => ({ hz, secs, wide })))
    does.forEach(([hz, secs]) => {
      const off = line(hz) / secs - 1
      assert.true(Math.abs(off) < 0.1, `${asked} at ${hz}: off by ${off}`)
    })
  })
  assert.is(POINTS.length, 5)
})
