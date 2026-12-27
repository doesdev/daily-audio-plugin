// Where Kit Room's picture puts things: the room between its foot and
// its top, the gap under it while it waits, what a press takes hold of,
// how near two dots may stand, and the line, held to what the room does.

import { readFileSync } from 'node:fs'
import test from 'mvt'
import {
  APART, POINTS, SHAPES, acrossOf, bouncesOf, floorOf, frameOf, heldAt,
  nearest, pitchAt, pitchSaid, placed, planOf, roomFor, secondsAt, sizeFrom,
  takenAt, topOf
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

const PLANS = readFileSync(
  new URL('../tests/plans.txt', import.meta.url), 'utf8')
  .split('\n').filter((row) => row && !row.startsWith('#'))
  .map((row) => {
    const [asked, does] = row.split('|').map((part) => part.trim().split(' '))
    const [shape, size, distance] = asked
    return {
      asked: [shape, Number(size), Number(distance)],
      at: does.map((one) => one.split(':').map(Number))
    }
  })
const near = (a, b, by) => a.every((x, i) => Math.abs(x - b[i]) < by)

test('the plan drawn is the one the room has', (assert) => {
  assert.is(PLANS.length, 20)
  PLANS.forEach(({ asked, at }) => {
    const { from, to, corners } = planOf(...asked)
    const mine = [from, to, ...corners]
    assert.is(mine.length, at.length)
    mine.forEach((one, i) =>
      assert.true(near(one, at[i], 0.002), `${asked} ${i}: ${one} ${at[i]}`))
  })
  assert.deepEqual(SHAPES, ['Box', 'Long', 'Fan', 'Round', 'Passage'])
})

test('a wall sends the sound on at the angle it came', (assert) => {
  PLANS.forEach(({ asked }) => {
    const plan = planOf(...asked)
    const bounces = bouncesOf(plan)
    assert.true(bounces.length >= 4, `${asked}: ${bounces.length}`)
    bounces.forEach(({ from, hit, wall: [a, b], way }) => {
      const long = Math.hypot(b[0] - a[0], b[1] - a[1])
      const along = [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
      const slant = ([x, y]) => {
        const [dx, dy] = [x - hit[0], y - hit[1]]
        return (dx * along[0] + dy * along[1]) / Math.hypot(dx, dy)
      }
      assert.true(Math.abs(slant(from) + slant(plan.to)) < 1e-6)
      const there = Math.hypot(hit[0] - from[0], hit[1] - from[1]) +
        Math.hypot(hit[0] - plan.to[0], hit[1] - plan.to[1])
      assert.true(Math.abs(there - way) < 1e-6)
    })
  })
})

test('any plan is inside the picture, and larger the larger it is', (assert) => {
  SHAPES.forEach((shape) => {
    const wides = [0.25, 0.5, 1, 2].map((size) => {
      const plan = planOf(shape, size, 0.5)
      const floor = floorOf(WIDE, HIGH, plan)
      const at = plan.corners.map(floor.at)
      at.forEach(([x, y]) => {
        assert.true(x >= floor.left - 0.01 && x <= floor.right + 0.01)
        assert.true(y >= floor.top - 0.01 && y <= floor.bottom + 0.01)
      })
      return Math.max(...at.map(([x]) => x)) - Math.min(...at.map(([x]) => x))
    })
    assert.true(wides.every((wide, i) => !i || wide > 1.3 * wides[i - 1]))
  })
})

test('a wall dragged makes a room of the size it is dragged to', (assert) => {
  SHAPES.forEach((shape) => [[0.5, 1], [1, 0.4], [1.2, 2]].forEach(
    ([first, then]) => {
      const wall = (size) => {
        const plan = planOf(shape, size, 0.5)
        return floorOf(WIDE, HIGH, plan).at([0, plan.long])
      }
      const floor = floorOf(WIDE, HIGH, planOf(shape, first, 0.5))
      const size = sizeFrom(floor, first, wall(first), wall(then))
      assert.true(Math.abs(size - then) < 1e-6, `${shape}: ${size} for ${then}`)
    }))
})

test('a press takes the sound where it stands and a wall where one is', (assert) => {
  SHAPES.forEach((shape) => {
    const plan = planOf(shape, 1, 0.7)
    const floor = floorOf(WIDE, HIGH, plan)
    const take = (place) => takenAt(floor, plan, ...floor.at(place))

    assert.is(take(plan.from), 'distance')
    assert.is(take([-plan.from[0], plan.from[1]]), 'distance')
    assert.is(take([0, plan.long]), 'size')
    assert.is(take([0, 0]), 'size')
  })
})

test('what a style leaves out is known by its name', (assert) => {
  assert.deepEqual(['Clean', 'Plate', 'Seventies', 'Eighties'].map(topOf),
    [20000, 20000, 10000, 15000])
})
