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

// ---- a recorded room

// What the side says of one (src/side.rs), dull at the top.
const NOW = {
  name: 'Hall',
  size: 80,
  distance: 70,
  predelay: 12,
  shape: 2,
  walls: 3,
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
    assert.deepEqual([set.size, set.distance, set.predelay], [80, 70, 12])
    assert.deepEqual([set.style, set.shape, set.walls], [0, 2, 3])
    assert.is(set.echoes, 0)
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
    assert.deepEqual([set.size, set.distance, set.predelay], [90, 100, 0])
    assert.deepEqual([set.style, set.shape, set.walls], [0, 0, 0])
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
