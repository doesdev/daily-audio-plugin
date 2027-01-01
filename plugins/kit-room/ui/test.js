// Where Kit Room's picture puts things: the room between its foot and
// its top, the gap under it while it waits, what a press takes hold of,
// how near two dots may stand, and the line, held to what the room does.

import { readFileSync } from 'node:fs'
import test from 'mvt'
import { keptBrowser } from '../../../scripts/lib/browser.js'
import {
  STEPS, openScene, readScenes, withSite, writeScene
} from '../../../scripts/shots.js'
import { echoedFor, nearSaid, placeOf, settingsFor } from './capture.js'
import {
  APART, CLOSE, POINTS, SHAPES, acrossOf, backTo, bouncesOf, floorOf, frameOf,
  gapBy, heldAt, inUse, leftOf, letClose, nearest, offBy, pitchAt, pitchSaid, placed,
  planOf, roomFor, secondsAt, sizeFrom, spotAt, takenAt, topOf, trued, withOne, without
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

test('a dot goes no nearer its neighbours than it may stand', (assert) => {
  ;[APART, CLOSE].forEach((apart) => {
    const [lo, hi] = roomFor(FIVE, 2, apart)
    const ends = [roomFor(FIVE, 0, apart)[0], roomFor(FIVE, 4, apart)[1]]

    assert.true(Math.abs(lo - 250 * apart) < 0.01)
    assert.true(Math.abs(hi - 4000 / apart) < 0.01)
    assert.deepEqual(ends, [20, 20000])
  })
})

test('dots asked for out of order are drawn where the room puts them', (assert) => {
  ;[APART, CLOSE].forEach((apart) => {
    const at = placed(FIVE.map((point) => ({ ...point, hz: 1000 })), apart)

    assert.is(at[0].hz, 1000)
    assert.true(at.every(({ hz }, i) =>
      !i || Math.abs(hz / at[i - 1].hz / apart - 1) < 0.001))
  })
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

  assert.true(rooms.length >= 19)
  rooms.forEach((row) => {
    const [asked, does] = row.split('|').map(read)
    const line = secondsAt(asked.map(([hz, secs, wide, stands = 0]) =>
      ({ hz, secs, wide, stands })))
    // Two dots octaves apart: the room goes on a little past them the way
    // it was going, where the line is level.
    const near = asked.length < 3 ? 0.12 : 0.1
    does.forEach(([hz, secs]) => {
      const off = line(hz) / secs - 1
      assert.true(Math.abs(off) < near, `${asked} at ${hz}: off by ${off}`)
    })
  })
  assert.is(POINTS.length, 10)
})

test('what the room says of its line is drawn, and carried on to the next', (assert) => {
  const here = secondsAt(FIVE.map((point, i) => ({ ...point, secs: i + 1 })))
  // A room that rings longer than was worked out here, the more so the
  // higher.
  const does = (hz) => here(hz) * (1 + acrossOf(hz))
  const off = offBy(here,
    Array.from({ length: 241 }, (_, i) => does(pitchAt(i / 240))))
  const drawn = trued(here, off)

  ;[20, 63, 300, 1000, 5555, 20000].forEach((hz) =>
    assert.true(Math.abs(drawn(hz) / does(hz) - 1) < 1e-6, `${hz}`))
  // The dots moved and the room not yet heard from: as far out as before.
  const next = secondsAt(FIVE)
  assert.true(Math.abs(trued(next, off)(1000) / next(1000) -
    does(1000) / here(1000)) < 1e-6)
})

// ---- dots added and taken away

// All ten as a room begins: the five in use, and the others not.
const TEN = [
  ...FIVE.map((point) => ({ ...point, on: true })),
  ...[125, 500, 2000, 8000, 32].map((hz) =>
    ({ hz, secs: 1, wide: 0.2, on: false }))
]
// All ten once some settings have been given to them.
const worn = (all, plain) => all.map((point, i) => {
  const [secs, hz, wide, on, stands] = POINTS[i].map((key) => plain[key])
  return {
    secs: secs ?? point.secs,
    hz: hz ?? point.hz,
    wide: wide ?? point.wide,
    stands: stands ?? point.stands,
    on: on === undefined ? point.on : on === 1
  }
})
const lineOf = (all) => secondsAt(placed(inUse(all), APART))
const BENT = TEN.map((point, i) => ({ ...point, secs: [1, 3, 2, 1.5, 0.7][i] ?? 1 }))

test('a dot is met whatever its shape, and a new one is a bell', (assert) => {
  ;[1, 2].forEach((stands) => {
    ;[0.2, 0.5, 3].forEach((wide) => {
      ;[0.15, 0.8, 6].forEach((secs) => {
        const bent = BENT.map((point, i) =>
          i === 2 ? { ...point, secs, wide, stands } : point)
        const off = lineOf(bent)(1000) / secs - 1
        assert.true(Math.abs(off) < 1e-6, `${stands}, ${wide}, ${secs}: ${off}`)
      })
    })
  })
  const was = worn(TEN, { stands_6: 2, wide_6: 3 })
  const { plain } = withOne(was, 400, APART)
  assert.deepEqual([plain.stands_6, plain.wide_6], [0, 0.2])
})

test('the five keep their order, and any others go by pitch', (assert) => {
  const swapped = TEN.map((point, i) => i === 0 ? { ...point, hz: 900 } : point)
  const six = worn(swapped, { on_6: 1 })

  assert.deepEqual(inUse(swapped).map(({ place }) => place), [0, 1, 2, 3, 4])
  assert.deepEqual(inUse(six).map(({ place }) => place), [5, 1, 0, 2, 3, 4])
})

test('a dot added stands on the line, and the line stays as it was', (assert) => {
  const before = lineOf(BENT)

  ;[130, 400, 1700, 9000].forEach((hz) => {
    const { place, plain } = withOne(BENT, hz, APART)
    const after = worn(BENT, plain)
    assert.is(place, 5)
    assert.is(inUse(after).length, 6)
    assert.true(Math.abs(plain.decay_6 / before(hz) - 1) < 1e-9)
    ;[80, 200, 700, 3000, 12000].forEach((at) => {
      const off = lineOf(after)(at) / before(at) - 1
      assert.true(Math.abs(off) < 0.12, `${hz} at ${at}: off by ${off}`)
    })
  })
})

test('a dot goes where there is room for it, and nowhere when there is none', (assert) => {
  const beside = withOne(TEN, 1010, APART).plain.hz_6
  const full = worn(TEN, Object.fromEntries(POINTS.map((keys) => [keys[3], 1])))
  // Two a third of an octave and a little apart, with no room between.
  const tight = worn(TEN, { hz_3: 1000, hz_4: 1400 })

  assert.true(beside >= 1000 * APART && beside < 1000 * APART + 1)
  assert.is(withOne(full, 1000, APART), null)
  assert.is(withOne(tight, 1200, APART), null)
  // Let close, one goes in between those two, or right beside another.
  assert.is(withOne(tight, 1200, CLOSE).plain.hz_6, 1200)
  assert.is(withOne(TEN, 1010, CLOSE).plain.hz_6, 1030)
})

test('a place with a setting locked is passed over', (assert) => {
  assert.is(withOne(TEN, 500, APART, (place) => place !== 5).place, 6)
  assert.is(withOne(TEN, 500, APART, () => false), null)
})

test('of the five, one that was taken away is the last to be used again', (assert) => {
  const four = worn(TEN, without(TEN, 1, APART))
  const nine = worn(four, { on_6: 1, on_7: 1, on_8: 1, on_9: 1, on_10: 1 })

  assert.is(withOne(four, 300, APART).place, 5)
  assert.is(withOne(nine, 250, APART).place, 1)
})

test('taking a dot away moves none of the others, and the last one stays', (assert) => {
  const crossed = worn(TEN, { hz_1: 1000, hz_2: 1000, hz_3: 1000 })
  const was = placed(inUse(crossed), APART)
  const after = placed(
    inUse(worn(crossed, without(crossed, 4, APART))), APART)
  const one = worn(TEN, { on_2: 0, on_3: 0, on_4: 0, on_5: 0 })

  after.forEach(({ hz, place }) => {
    const before = was.find((point) => point.place === place).hz
    assert.true(Math.abs(hz / before - 1) < 1e-6, `${place}: ${hz}`)
  })
  assert.is(without(one, 0, APART), null)
  assert.is(without(TEN, 7, APART), null)
})

test('letting dots stand close moves none of them, and so does keeping them apart', (assert) => {
  const crossed = worn(TEN, { hz_1: 990, hz_2: 1000, hz_3: 1010 })
  const now = placed(inUse(crossed), APART)
  const plain = letClose(crossed, true)
  const after = placed(inUse(worn(crossed, plain)), CLOSE)

  assert.is(plain.close, 1)
  after.forEach(({ hz }, i) =>
    assert.true(Math.abs(hz / now[i].hz - 1) < 1e-6, `${i}: ${hz}`))
  // What was asked for is kept, so that letting them again brings it back.
  assert.deepEqual(letClose(crossed, false), { close: 0 })
})

test('one put back is as a room begins, or on the line it was added to', (assert) => {
  const { plain } = withOne(BENT, 400, APART)
  const raised = worn(BENT, { ...plain, decay_6: 9, wide_6: 2 })

  assert.deepEqual(backTo(TEN, 1, APART, (key) => key),
    { decay_250: 'decay_250', hz_2: 'hz_2', wide_2: 'wide_2', stands_2: 'stands_2' })
  const back = backTo(raised, 5, APART, () => null)
  assert.true(Math.abs(back.decay_6 / plain.decay_6 - 1) < 1e-9)
  assert.deepEqual([back.wide_6, back.hz_6, back.stands_6],
    [0.2, undefined, 0])
})

test('by key the next dot goes beside the one held, where there is room', (assert) => {
  assert.true(Math.abs(gapBy(FIVE, 2, APART) - 2000) < 1)
  assert.true(gapBy(FIVE, 4, APART) > 4000 * APART)
  assert.is(gapBy([], 0, APART) > 20, true)
  // Two with no room between them until dots may stand close.
  const tight = FIVE.map((point, i) => i === 3 ? { ...point, hz: 1400 } : point)
  assert.is(Math.round(gapBy(tight, 2, APART)), 500)
  assert.true(Math.abs(gapBy(tight, 2, CLOSE) - Math.sqrt(1.4e6)) < 1)
})

test('a pointer is on a dot only when it is near it', (assert) => {
  const spots = [[100, 50], [130, 50]]

  assert.is(spotAt(spots, [104, 60]), 0)
  assert.is(spotAt(spots, [118, 50]), 1)
  assert.is(spotAt(spots, [100, 90]), -1)
  assert.is(spotAt([], [0, 0]), -1)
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

test('what is left of a pitch is its time, by how loud it still is', (assert) => {
  const secs = (hz) => hz < 1000 ? 4 : 1
  const at = (db) => leftOf(Array(160).fill(db), secs)
  const cases = [
    [-20, [4, 1]], [-40, [4, 1]], [-70, [2, 0.5]], [-85, [1, 0.25]],
    [-100, [0, 0]], [null, [0, 0]]
  ]

  cases.forEach(([db, want]) => {
    const left = at(db)
    assert.is(left.length, 160)
    assert.true([left[10], left[150]].every((got, i) =>
      Math.abs(got - want[i]) < 1e-9), `${db}: ${left[10]}, ${left[150]}`)
  })
})

test('one pitch ringing alone stands over those round it', (assert) => {
  const levels = Array.from({ length: 160 }, (_, i) => i === 80 ? -45 : null)
  const left = leftOf(levels, () => 2)

  assert.true(left[80] > 1.4, String(left[80]))
  assert.is(left[70], 0)
  assert.is(left[90], 0)
})

test('what a style leaves out is known by its name', (assert) => {
  assert.deepEqual(['Clean', 'Plate', 'Seventies', 'Eighties'].map(topOf),
    [20000, 20000, 10000, 15000])
})

// ---- a recorded room

// What the side says of one (src/side.rs), dull at the top.
const NOW = {
  name: 'Hall',
  size: 80,
  distance: 70,
  predelay: 12,
  style: 0,
  shape: 2,
  walls: 3,
  breadth: [100, 45, 320],
  points: [[80, 2.41], [300, 2.2], [1100, 1.83], [3900, 1.3], [12000, 0.35]],
  late: 0,
  out: 0.024,
  rung: [[31.5, null], [63, 2.5], [250, 2.2], [1000, 1.9], [4000, 1.2],
    [16000, 0.3]],
  loud: [[31.5, -20, -9], [63, -6, -6], [250, 0, 0], [1000, 0, 0],
    [4000, -6, 0], [16000, -24, -6]],
  echoed: {
    size: 90,
    points: [[100, 2.5], [300, 2.2], [1100, 1.8], [3900, 1.3], [12000, 0.4]],
    out: 0.031,
    heard: [-60, -60, -4, 0, -12, -30, -22, -40]
  }
}
// The side with it in the second of its places, and with nothing.
const HELD = {
  busy: null,
  rooms: [null, NOW, null, null],
  at: 1,
  stands: 'after',
  trouble: null
}
const EMPTY = { ...HELD, rooms: [null, null, null, null], at: null, stands: 'before' }

test('a recorded room is every setting that makes this one ring like it',
  (assert) => {
    const rows = [
      { key: 'post1_on', kind: 'list', choices: ['Off', 'On'], default: 0 },
      { key: 'post2_on', kind: 'list', choices: ['Off', 'On'], default: 0 },
      { key: 'post2_hz', kind: 'range', lo: 10, hi: 110, skew: 2, default: 0.5 },
      { key: 'pre1_on', kind: 'list', choices: ['Off', 'On'], default: 0 }
    ]
    const bands = [{ shape: 2, hz: 5000, gain: -6, q: 0.71 }]
    const set = settingsFor(NOW, bands, rows)

    assert.deepEqual([set.post1_on, set.post1_hz, set.post1_gain], [1, 5000, -6])
    assert.deepEqual([set.post2_on, set.post2_hz], [0, 35])
    assert.deepEqual([set.hz_1, set.decay_63, set.wide_1], [80, 2.41, 0.2])
    assert.deepEqual([set.hz_5, set.decay_16k], [12000, 0.35])
    assert.deepEqual([set.size, set.distance, set.predelay, set.swell],
      [80, 70, 12, 0])
    assert.deepEqual([set.style, set.shape, set.walls], [0, 2, 3])
    assert.is(set.echoes, 0)
    // A plate is set as one, and one kept from before that was read is not.
    assert.is(settingsFor({ ...NOW, style: 1 }, bands, rows).style, 1)
    assert.is(settingsFor({ ...NOW, style: undefined }, bands, rows).style, 0)
    assert.is(echoedFor({ ...NOW, style: 1 }, 1).style, 0)
    assert.deepEqual([set.breadth, set.breadth_lows, set.breadth_under],
      [100, 45, 320])
    // One kept from before its width was read is as wide as it was.
    const old = settingsFor({ ...NOW, breadth: undefined }, bands, rows)
    assert.deepEqual([old.breadth, old.breadth_lows], [100, 100])
    // What is let in, the Mix and the rest are the person's own.
    const own = ['pre1_on', 'mix', 'wander', 'duck', 'freeze', 'output']
    assert.deepEqual(own.filter((key) => key in set), [])
    // With no walls, how loud they are is nothing to change.
    assert.false('walls' in settingsFor({ ...NOW, shape: 0 }, [], rows))
  })

test('one that begins with its own echoes has our room follow them',
  (assert) => {
    const set = echoedFor(NOW, 1)
    assert.is(set.echoes, 2)
    assert.deepEqual([set.hz_1, set.decay_63, set.wide_1], [100, 2.5, 0.2])
    assert.deepEqual([set.size, set.distance, set.predelay, set.swell],
      [90, 100, 0, 0])
    assert.deepEqual([set.style, set.shape, set.walls], [0, 0, 0])
    assert.is(set.breadth_lows, 45)
    // Its tone comes with the echoes.
    assert.deepEqual(Object.keys(set).filter((key) => /^p(re|ost)/.test(key))
      .filter((key) => key !== 'predelay'), [])
  })

test('the recording it is matched to is the one it begins with', (assert) => {
  const rooms = [NOW, null, NOW, null]
  ;[
    [2, 0, 2], [2, 1, 0], [null, 3, 2], [2, 2, null], [null, 0, null],
    [1, 0, null]
  ].forEach(([at, echoes, want]) =>
    assert.is(placeOf({ rooms, at }, echoes), want))
})

test('how near it came is said, and when it could not begin in time', (assert) => {
  assert.is(nearSaid(NOW), 'Hall: times 2% off on average')
  assert.is(nearSaid({ ...NOW, out: 0.001 }), 'Hall: times 1% off on average')
  assert.is(nearSaid({ ...NOW, late: 14 }),
    'Hall: times 2% off on average, begins 14 ms later')
  assert.is(nearSaid(NOW, true),
    'Hall: its own first 8 ms, then times 3% off on average')
})

const { withBrowser, close } = keptBrowser()
test.after(close)

const onPage = (fn) => {
  const scene = readScenes('kit-room').find(({ name }) => name === 'editor')
  return withSite('kit-room', [scene], ({ site, dumped }) =>
    withBrowser(async (browser) => {
      const url = writeScene(site, scene.name, dumped.scenes[scene.name])
      const tab = await openScene(browser, url, scene, dumped.size)
      const says = async (capture) => {
        await STEPS.tell(tab, [{ type: 'side', data: { capture } }])
        await STEPS.wait(tab, [90])
      }
      const does = async (verb, ...args) => {
        await STEPS[verb](tab, args)
        await STEPS.wait(tab, [90])
      }
      // The last the host was told of each setting named.
      const { params } = dumped.scenes[scene.name]
      const set = (...keys) => tab.evaluate(`${JSON.stringify(keys.map((key) =>
        params.find((row) => row.key === key).id))}.map((id) => window.posted
          .filter((msg) => msg.type === 'set' && msg.id === id).at(-1)?.value)`)
      const button = () => tab.evaluate(
        "document.querySelector('.room-match').textContent.trim()")
      await fn({ tab, says, does, set, button })
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
      await tab.close()
    }))
}

// Lets a file go on the glass, and waits for what the side is told of it.
const lets = (tab, name, bytes) => tab.evaluate(`(async () => {
  const dataTransfer = new DataTransfer()
  dataTransfer.items.add(new File([${bytes}], ${JSON.stringify(name)},
    { type: ${JSON.stringify(name.endsWith('.wav') ? 'audio/wav' : '')} }))
  const go = (type) => document.querySelector('.kit-glass').dispatchEvent(
    new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer }))
  go('dragenter')
  const over = !document.querySelector('.kit-drop').hidden
  go('drop')
  const taken = () => window.posted
    .filter(({ type, data }) => type === 'side' && data.capture?.take)
    .at(-1)?.data.capture.take ?? null
  for (let i = 0; i < 40 && !taken(); i++) {
    await new Promise((resolve) => setTimeout(resolve, 25))
  }
  const take = taken()
  return {
    over,
    after: !document.querySelector('.kit-drop').hidden,
    take: take && { ...take, data: atob(take.data).length }
  }
})()`)

// A WAV of half a second at 44.1 kHz, a click on the left and one half as
// tall on the right.
const WAV = `(() => {
  const frames = 22050
  const view = new DataView(new ArrayBuffer(44 + frames * 4))
  const word = (at, text) => [...text].forEach((c, i) =>
    view.setUint8(at + i, c.charCodeAt(0)))
  word(0, 'RIFF'); view.setUint32(4, 36 + frames * 4, true)
  word(8, 'WAVEfmt '); view.setUint32(16, 16, true)
  view.setUint16(20, 1, true); view.setUint16(22, 2, true)
  view.setUint32(24, 44100, true); view.setUint32(28, 44100 * 4, true)
  view.setUint16(32, 4, true); view.setUint16(34, 16, true)
  word(36, 'data'); view.setUint32(40, frames * 4, true)
  view.setInt16(44, 20000, true); view.setInt16(46, 10000, true)
  return view.buffer
})()`

test('a recording let go of on the glass is handed over, both its sides',
  async (assert) => {
    await onPage(async ({ tab, button }) => {
      const { over, after, take } = await lets(tab, 'Stone hall.wav', WAV)
      assert.true(over)
      assert.false(after)
      assert.deepEqual([take.name, take.channels], ['Stone hall', 2])
      assert.is(take.data, 24000 * 4)
      assert.is(await button(), 'Listening')
    })
  })

// The setting for the echoes, as the host is told it.
const ECHO = (n) => n / 4

test('what was read sets the room as one step, and undo takes it all back',
  async (assert) => {
    await onPage(async ({ tab, says, does, set, button }) => {
      const keys = ['decay_16k', 'size', 'echoes', 'hz_1', 'post1_on']
      const near = (values, want) => values.every((v, i) =>
        Math.abs(v - want[i]) < 1e-6)
      const laid = () => tab.evaluate(`window.posted
        .filter(({ type, data }) => type === 'side' && data.capture?.lay)
        .at(-1)?.data.capture.lay ?? null`)
      await says({ ...EMPTY, took: false })
      await says({ ...EMPTY, busy: 'Hall', took: false })
      assert.is(await button(), 'Listening')
      await says({ ...HELD, took: true })
      assert.is(await button(), 'Hall')
      const [top, size, echoes, hz, on] = await set(...keys)
      assert.true(near([top], [((0.4 - 0.1) / 29.9) ** (1 / 3)]), `${top}`)
      assert.true(near([size, echoes], [65 / 175, ECHO(2)]))
      assert.true(hz > 0)
      // The equaliser is as it was: nobody touched it.
      assert.is(on, null)

      await does('key', 'z', { ctrl: true })
      const back = await set(...keys)
      assert.true(near(back.slice(1, 3), [75 / 175, 0]), `${back}`)
      assert.is(await laid(), 'before')
      // It is all one step: there is nothing more to undo.
      const count = () => tab.evaluate(`window.posted
        .filter(({ type }) => type === 'set').length`)
      const before = await count()
      await does('key', 'z', { ctrl: true })
      assert.is(await count(), before)
    })
  })

test('settings alone have its walls and tone, and its echoes take them off',
  async (assert) => {
    await onPage(async ({ says, does, set, button }) => {
      const choose = async (text) => {
        await does('click', '.room-match')
        await does('click', { sel: '.kit-pop button', text })
      }
      const keys = ['echoes', 'shape', 'post1_on']
      await says({ ...EMPTY, took: false })
      await says({ ...HELD, took: true })
      await choose('By settings alone')
      assert.deepEqual(await set(...keys), [0, 2 / 5, 1])
      assert.is(await button(), 'Hall')
      await choose('With its own first echoes')
      assert.deepEqual(await set(...keys), [ECHO(2), 0, 0])
      await choose('Let it go')
      assert.deepEqual(await set('echoes'), [0])
    })
  })

test('an editor opened again shows what was read and moves nothing',
  async (assert) => {
    await onPage(async ({ says, set, button }) => {
      await says({ ...HELD, took: false })
      assert.is(await button(), 'Hall')
      assert.deepEqual(await set('size'), [null])
    })
  })

test('its own echoes are drawn, and dragged for how loud they are',
  async (assert) => {
    await onPage(async ({ tab, says, does, set }) => {
      await says({ ...EMPTY, took: false })
      await says({ ...HELD, took: true })
      await does('click', { sel: '[role="tab"]', text: 'Place' })
      await tab.evaluate(`(() => {
        const el = document.querySelector('.kit-picture')
        const box = el.getBoundingClientRect()
        const at = (y) => ({
          clientX: box.left + box.width / 2,
          clientY: box.top + y,
          button: 0,
          pointerId: 1,
          bubbles: true
        })
        el.setPointerCapture = () => {}
        const go = (type, y) => el.dispatchEvent(new PointerEvent(type, at(y)))
        go('pointerdown', 60)
        go('pointermove', 90)
        go('pointerup', 90)
      })()`)
      const [walls, size] = await set('walls', 'size')
      // 0 dB is where they were put, and down is quieter.
      const zero = 24 / 36
      assert.true(walls < zero - 0.02, `${walls}`)
      assert.true(Math.abs(size - 65 / 175) < 1e-6)
    })
  })

// A double press or a right one on the picture, `across` for a pitch and
// `down` from its top in px, or on the spot of a dot where that is null.
const pressed = (tab, type, hz, down) => tab.evaluate(`(() => {
  const el = document.querySelector('.kit-picture')
  const box = el.getBoundingClientRect()
  const { left, right } = window.roomFrame(box.width, box.height)
  el.dispatchEvent(new MouseEvent(${JSON.stringify(type)}, {
    clientX: box.left + left + ${acrossOf(hz)} * (right - left),
    clientY: box.top + ${down},
    bubbles: true,
    cancelable: true
  }))
})()`)
const dots = (tab) => tab.evaluate(
  "document.querySelectorAll('[role=tab]')[0].querySelectorAll('i').length")

test('a double press adds a dot, a right one takes it away, and both undo',
  async (assert) => {
    await onPage(async ({ tab, set, does }) => {
      await tab.evaluate(`import('./room.js').then(({ frameOf }) => {
        window.roomFrame = (wide, high) => frameOf(wide, high, 0)
      })`)
      assert.is(await dots(tab), 5)
      await pressed(tab, 'dblclick', 500, 20)
      await STEPS.wait(tab, [90])
      assert.is(await dots(tab), 6)
      assert.deepEqual(await set('on_6'), [1])

      await pressed(tab, 'contextmenu', 2000, 20)
      await STEPS.wait(tab, [90])
      assert.deepEqual(await tab.evaluate(
        "[...document.querySelectorAll('.kit-pop button')].map((el) => el.textContent.trim())"),
      ['Add a dot here', 'Dots may stand close'])
      await tab.evaluate("document.querySelector('.kit-pop button').click()")
      await STEPS.wait(tab, [90])
      assert.is(await dots(tab), 7)
      await does('key', 'z', { ctrl: true })
      assert.is(await dots(tab), 6)
    })
  })

test('a right press on a dot gives it a shape, which is one step to undo',
  async (assert) => {
    await onPage(async ({ tab, set, does }) => {
      await tab.evaluate(`import('./room.js').then(({ frameOf }) => {
        window.roomFrame = (wide, high) => frameOf(wide, high, 0)
      })`)
      const said = () => tab.evaluate(
        "[...document.querySelectorAll('.kit-pop button')].map((el) => el.textContent.trim())")
      // Down over 1 kHz until the dot there is under the pointer.
      const open = async (down = 20) => {
        await pressed(tab, 'contextmenu', 1000, down)
        if ((await said()).includes('Bell') || down > 400) return
        await does('key', 'Escape')
        return open(down + 10)
      }
      await open()
      assert.deepEqual(await said(),
        ['Bell', 'Notch', 'Shelf', 'Put it back', 'Take it away',
          'Dots may stand close'])
      await tab.evaluate("document.querySelectorAll('.kit-pop button')[2].click()")
      await STEPS.wait(tab, [90])
      assert.deepEqual(await set('stands_3'), [1])
      await STEPS.click(tab, [{ sel: '[role="tab"]', text: 'Shape' }])
      await STEPS.wait(tab, [90])
      assert.deepEqual(await tab.evaluate(
        "[...document.querySelectorAll('[role=tabpanel]:not([hidden]) .kit-chosen')].filter((el) => el.offsetParent).map((el) => el.textContent)"),
      ['Bell', 'Bell', 'Shelf', 'Bell', 'Bell'])
      await does('key', 'z', { ctrl: true })
      assert.deepEqual(await set('stands_3'), [0])
    })
  })

test('a dot is dragged close beside another, unless they are kept apart',
  async (assert) => {
    await onPage(async ({ tab, set, does }) => {
      await tab.evaluate(`import('./room.js').then(({ frameOf }) => {
        window.roomFrame = (wide, high) => frameOf(wide, high, 0)
      })`)
      const keep = async (hz) => {
        await pressed(tab, 'contextmenu', hz, 20)
        await does('click',
          { sel: '.kit-pop button', text: 'Dots may stand close' })
      }
      // The middle dot by key, as far up as it goes: to beside 4 kHz.
      const upTo = async () => {
        await tab.evaluate("document.querySelector('.kit-picture').focus()")
        for (let i = 0; i < 60; i++) await STEPS.key(tab, ['ArrowRight'])
        await STEPS.wait(tab, [60])
        const [norm] = await set('hz_3')
        return 20 + norm ** 3 * 19980
      }
      await keep(100)
      assert.deepEqual(await set('close'), [0])
      const apart = await upTo()
      assert.true(Math.abs(apart - 4000 / APART) < 2, `${apart}`)
      await keep(100)
      assert.deepEqual(await set('close'), [1])
      const near = await upTo()
      assert.true(Math.abs(near - 4000 / CLOSE) < 2, `${near}`)
      // Kept apart again, what is asked of each stays as it was, and an
      // undo is all it takes.
      await keep(100)
      assert.deepEqual(await set('close'), [0])
      assert.is(await upTo(), near)
      await does('key', 'z', { ctrl: true })
      assert.deepEqual(await set('close'), [1])
    })
  })

test('the line is drawn where the room says it is', async (assert) => {
  await onPage(async ({ tab, set, does }) => {
    const asked = () => tab.evaluate(`window.posted
      .filter(({ type, data }) => type === 'side' && data.line)
      .map(({ data }) => data.line)`)
    // How bright the picture is along 10 s, between the dots.
    const lit = () => tab.evaluate(`(() => {
      const el = document.querySelector('.kit-picture canvas') ??
        document.querySelector('canvas.kit-picture')
      const { width, height } = el
      const rows = []
      const data = el.getContext('2d')
        .getImageData(Math.round(width * 0.64), 0, 1, height).data
      for (let y = 0; y < height; y++) rows.push(data[y * 4 + 3] * data[y * 4])
      return rows.indexOf(Math.max(...rows)) / height
    })()`)
    const [first] = await asked()
    assert.is(first, 1)
    const before = await lit()
    const answer = async (of, secs) => {
      await STEPS.tell(tab, [{ type: 'side',
        data: { line: { of, secs: Array(241).fill(secs) } } }])
      await STEPS.wait(tab, [90])
    }
    await answer(1, 20)
    const after = await lit()
    assert.true(after < before - 0.1, `${before} to ${after}`)
    // Nothing the line goes by has moved, so it is not asked again; a
    // time that moves has it asked, and an answer to no question is none.
    assert.deepEqual(await asked(), [1])
    await tab.evaluate("document.querySelector('.kit-picture').focus()")
    await does('key', 'ArrowUp')
    assert.true((await set('decay_1k'))[0] > 0)
    assert.is((await asked()).at(-1), 2)
    await answer(9, 1)
    assert.true(Math.abs(await lit() - after) < 0.05)
  })
})

// The room as it rings, at `db` the whole way across.
const rings = (db) => ({
  type: 'signal',
  rate: 48000,
  input: Array(1024).fill(0),
  output: Array(1024).fill(0),
  around: { post: [Array(160).fill(10 * db), Array(160).fill(10 * db)] }
})

test('the sound in the room is drawn as it is, and sinks as it dies',
  async (assert) => {
    await onPage(async ({ tab }) => {
      // The host is asked for what the room gives, with no equaliser open.
      assert.deepEqual(await tab.evaluate(`window.posted
        .filter((m) => m.type === 'around').map((m) => m.set)`), ['post'])
      // How far up the picture the light goes, a third of the way across
      // from 1 kHz to 4, clear of every dot.
      const lit = () => tab.evaluate(`(() => {
        const canvas = document.querySelector('.kit-picture canvas')
        const { width, height } = canvas
        const x = Math.round(width * 0.66)
        const { data } = canvas.getContext('2d')
          .getImageData(x, 0, 1, height)
        const rows = Array.from({ length: height }, (_, y) =>
          data[4 * y + 3])
        return rows.filter((a) => a > 70 && a < 250).length / height
      })()`)
      const hear = async (db) => {
        await STEPS.tell(tab, Array(12).fill(rings(db)))
        await STEPS.wait(tab, [90])
        return lit()
      }
      const [loud, half, low, gone] = [
        await hear(-40), await hear(-65), await hear(-85), await hear(-110)
      ]
      assert.true(loud > half + 0.03 && half > low + 0.03 && low > gone,
        [loud, half, low, gone].join(' '))
      assert.true(gone < 0.03, String(gone))
    })
  })

test('the keys go from dot to dot, move one, add one and take it away',
  async (assert) => {
    await onPage(async ({ tab, set }) => {
      const press = async (key, opts = {}) => {
        await tab.evaluate(`document.querySelector('.kit-picture')
          .dispatchEvent(new KeyboardEvent('keydown', ${JSON.stringify(
            { key, bubbles: true, cancelable: true, ...opts })}))`)
        await STEPS.wait(tab, [60])
        return tab.evaluate(
          "document.querySelector('.kit-picture').getAttribute('aria-description')")
      }
      await tab.evaluate("document.querySelector('.kit-picture').focus()")

      assert.true((await press('ArrowRight', { ctrlKey: true }))
        .startsWith('Dot 4 of 5: 4 kHz'))
      await press('ArrowUp')
      const [secs] = await set('decay_4k')
      assert.true(secs > 0)
      assert.true((await press('Enter')).startsWith('Dot 5 of 6: 8 kHz'))
      assert.is(await dots(tab), 6)
      assert.true((await press('Delete')).startsWith('Dot 5 of 5: 16 kHz'))
      assert.is(await dots(tab), 5)
    })
  })

test('what is no recording is left to the kit or said in words',
  async (assert) => {
    await onPage(async ({ tab, button }) => {
      const preset = await lets(tab, 'Mine.json', '"{}"')
      assert.is(preset.take, null)
      const broken = await lets(tab, 'Broken.wav', '"not a sound"')
      assert.is(broken.take, null)
      assert.is(await button(), 'Match a room')
    })
  })
