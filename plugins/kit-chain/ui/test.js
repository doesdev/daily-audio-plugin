// What Kit Chain's page makes of a chain and of the sound at its
// joints, and then the page itself, worked in a browser.

import test from 'mvt'
import { keptBrowser } from '../../../scripts/lib/browser.js'
import {
  STEPS, crowded, openScene, readScenes, unhelped, withSite, writeScene
} from '../../../scripts/shots.js'
import {
  EMPTY, MOST, MOST_LANES, added, before, besides, broughtSaid, byOutput,
  changed, channelsOf, followed, gripped, itemOf, joined, laneName, laneSaid,
  letGo, moved, nudged, onChannel, outsApart, parted, placeOf, sendersOf, since,
  splitAfter, stepsOf, taken, wordsOf
} from './chain.js'
import {
  LEAST, STREAMS, alongTo, bars, between, downOf, flowed, laid, louder,
  louderSaid, muchOf, nearest, spanOf, toneOf, topOf, wideFor, wideOf, withOthers
} from './river.js'

const step = (name) => ({
  kind: 'ours', plugin: name, on: true, match: true, trim: 0
})
// What is installed, as the plugin tells the page.
const THERE = [
  { name: 'Elsewhere', formats: ['VST3'] },
  { name: 'Kit EQ', formats: ['CLAP'] },
  { name: 'Shiver', formats: ['CLAP', 'VST3'] }
]
const chainOf = (...names) => names.reduce((chain, name, at) =>
  added(chain, { at }, step(name)), EMPTY)
// A chain in letters: lanes in brackets, one from the next by a bar.
const said = (chain) => chain.steps.map((item) => item.kind === 'split'
  ? `[${item.lanes.map(({ steps }) =>
    steps.map(({ plugin }) => plugin).join('')).join('|')}]`
  : item.plugin).join('')

test('a step goes where it is put, along the road and into a lane', (assert) => {
  const chain = chainOf('a', 'b', 'c')
  const cases = [
    [1, { at: 0 }, 'abc'], [1, { at: 1 }, 'abc'], [1, { at: 2 }, 'bac'],
    [1, { at: 3 }, 'bca'], [3, { at: 0 }, 'cab'], [9, { at: 0 }, 'abc']
  ]
  cases.forEach(([key, place, want]) =>
    assert.is(said(moved(chain, key, place)), want))
  assert.is(said(nudged(chain, 2, 1)), 'acb')
  assert.is(said(nudged(chain, 2, -1)), 'bac')
  assert.is(said(nudged(chain, 3, 1)), 'abc')

  const split = besides(chain, 2)
  const { key } = split.steps[1]
  assert.is(said(split), 'a[b|]c')
  assert.is(said(moved(split, 1, { split: key, lane: 1, at: 0 })), '[b|a]c')
  assert.is(said(moved(split, 2, { at: 3 })), 'a[|]cb')
  assert.is(said(moved(split, key, { split: key, lane: 0, at: 0 })), 'a[b|]c')
  assert.deepEqual(placeOf(split, 2), { split: key, lane: 0, at: 0 })
  assert.is(said(joined(split, key)), 'abc')
  // The one it was made from is as it was.
  assert.is(said(chain), 'abc')
})

test('a number is never given twice', (assert) => {
  const chain = taken(chainOf('a', 'b'), 2)
  const next = added(chain, { at: 0 }, step('c'))
  assert.deepEqual(stepsOf(next).map(({ key }) => key), [3, 1])
})

test('a number an undo went back past is not given again', (assert) => {
  const chain = chainOf('a')
  const later = added(chain, { at: 1 }, step('b'))
  const back = since(chain, later)
  assert.is(said(back), 'a')
  assert.is(added(back, { at: 1 }, step('c')).steps[1].key, 3)
  assert.is(since(later, chain), later)
})

test('a chain says the same however little of it is written', (assert) => {
  const told = chainOf('a', 'b')
  const full = {
    ...told,
    steps: told.steps.map((one) => ({
      ...one,
      trim: 1e-9,
      hears: 0,
      alone: false,
      notes: true,
      mix: { bands: 1, at: [900, 1000], much: [1, 1, 0.5] }
    })),
    last: 9
  }
  assert.is(wordsOf(full), wordsOf(told))
  const others = [
    taken(told, 2), nudged(told, 1, 1), changed(told, 1, { on: false }),
    changed(told, 1, { trim: -0.5 }), besides(told, 1),
    changed(told, 1, { notes: false }), changed(told, 1, { gives: 'too' }),
    changed(told, 1, { mix: { bands: 1, at: [], much: [0.5] } }),
    changed(told, 1, { vst3: 'AB' })
  ]
  others.forEach((one) => assert.not(wordsOf(one), wordsOf(told)))
})

test('how the bands of a mix are told apart is a change where there are bands', (
  assert
) => {
  const told = chainOf('a')
  const words = (bands, now) => wordsOf(changed(told, 1, {
    mix: { bands, at: [1000], much: [1, 1, 0], ...now }
  }))
  assert.not(words(2, { now: true }), words(2))
  assert.is(words(2, { now: false }), words(2))
  assert.is(words(1, { now: true }), words(1))
})

// A chain numbered past `last`, as the side brings one.
const past = (last, ...names) => names.reduce((chain, name, at) =>
  added(chain, { at }, step(name)), { ...EMPTY, last })

test('a channel is put after what is there, as far as there is room', (
  assert
) => {
  const { chain, over } = followed(chainOf('a', 'b'), past(2, 'c', 'd'))
  assert.is(said(chain), 'abcd')
  assert.deepEqual(chain.steps.map(({ key }) => key), [1, 2, 3, 4])
  assert.deepEqual([chain.last, over], [4, []])

  const nearly = chainOf(...Array(MOST - 1).fill('x'))
  const full = followed(nearly, past(MOST, 'c', 'd', 'e'))
  assert.is(stepsOf(full.chain).length, MOST)
  assert.deepEqual(full.over, ['d', 'e'])
  // One that is too wide keeps out what came after it too.
  const more = added(besides(past(MOST, 'c', 'd'), MOST + 1), { at: 2 },
    step('e'))
  more.steps[0].lanes[1].steps.push(step('f'))
  assert.deepEqual(followed(nearly, more).over, ['c', 'f', 'd', 'e'])
})

test('a channel is found by any word, and says when its order is not known', (
  assert
) => {
  const all = [
    { song: 'Slow Water', channel: 'Bass', plugins: ['Kit EQ', 'Shiver'] },
    { song: 'Slow Water', channel: 'Drums', plugins: ['Ballast'] }
  ]
  const found = (typed) => channelsOf(all, typed).map(({ channel }) => channel)
  assert.deepEqual(found(''), ['Bass', 'Drums'])
  assert.deepEqual(found('water shiv'), ['Bass'])
  assert.deepEqual(found('water ballast bass'), [])
  const [bass, drums] = all
  assert.is(onChannel({ ...bass, ordered: true }), 'Kit EQ, then Shiver')
  assert.is(onChannel({ ...bass, ordered: false }),
    'Kit EQ, Shiver. The order is not known')
  assert.is(onChannel({ ...drums, ordered: false }), 'Ballast')
  const told = {
    channel: 'Bass', song: 'Slow Water', not: [], over: [], ordered: true
  }
  assert.is(broughtSaid({ ...told, count: 1 }),
    '1 put in from Bass, Slow Water')
  assert.is(broughtSaid({
    ...told,
    count: 2,
    not: [{ name: 'Gone', why: 'It is not on this computer' }],
    over: ['Kit EQ'],
    ordered: false
  }), '2 put in from Bass, Slow Water. Gone left out: it is not on this ' +
    'computer. No room for Kit EQ. Their order there is not known')
})

test('what held a step that has gone is let go', (assert) => {
  const grip = { hand: 0, step: 2, id: 5, from: 0, to: 1 }
  const chain = { ...gripped(chainOf('a', 'b'), grip), solo: 2 }
  assert.is(gripped(chain, grip).hands.length, 1)
  assert.deepEqual(letGo(chain, 0).hands, [])
  const left = taken(chain, 2)
  assert.deepEqual([left.solo, left.hands], [null, []])
  assert.is(taken(chain, 1).solo, 2)
})

test('a split parts another way with everything still in it', (assert) => {
  const split = besides(chainOf('a', 'b'), 1)
  const { key } = split.steps[0]
  const wide = parted(split, key, 'pitch', 4)
  assert.is(said(wide), '[a|||]b')
  assert.is(itemOf(wide, key).at.length, 3)
  const full = moved(wide, 2, { split: key, lane: 3, at: 0 })
  assert.is(said(full), '[a|||b]')
  assert.is(said(parted(full, key, 'sides', 4)), '[a|b]')
})

test('a split has up to eight lanes, each with a name of its own', (
  assert
) => {
  assert.is(MOST_LANES, 8)
  const split = besides(chainOf('a', 'b'), 1)
  const { key } = split.steps[0]
  const pitches = [
    'Lows, Highs',
    'Lows, Mids, Highs',
    'Lows, Low mids, High mids, Highs',
    'Lows, Low mids, Mids, High mids, Highs',
    'Deep lows, Lows, Low mids, High mids, Highs, Top',
    'Deep lows, Lows, Low mids, Mids, High mids, Highs, Top',
    'Deep lows, Lows, Low mids, Mids, High mids, Low highs, Highs, Top'
  ]
  for (let count = 2; count <= MOST_LANES; count += 1) {
    for (const how of ['alike', 'pitch', 'outputs']) {
      const item = itemOf(parted(split, key, how, count), key)
      assert.is(item.lanes.length, count)
      const names = item.lanes.map((_, lane) => laneName(item, lane))
      assert.is(new Set(names).size, count, `${names}`)
      assert.true(names.every(Boolean), `${names}`)
      if (how !== 'pitch') continue
      assert.is(names.join(', '), pitches[count - 2])
      assert.is(item.at.length, count - 1)
      assert.deepEqual(item.at, [...item.at].sort((a, b) => a - b))
    }
  }
  // What was in those that go is in the last that stays.
  const wide = parted(split, key, 'alike', 8)
  const full = moved(wide, 2, { split: key, lane: 7, at: 0 })
  assert.is(said(full), '[a|||||||b]')
  assert.is(said(parted(full, key, 'alike', 3)), '[a||b]')
})

const lanesOf = ({ outs }) => outs?.map(({ lane }) => lane ?? 0)

test('each output of an instrument is given a lane, as far as they go', (
  assert
) => {
  const chain = chainOf('drums', 'b')
  const names = (count) => ({
    1: Array.from({ length: count }, (_, i) => `Out ${i + 1}`)
  })
  for (const [count, lanes, goes] of [
    [2, 2, [0, 1]],
    [3, 3, [0, 1, 2]],
    [8, 8, [0, 1, 2, 3, 4, 5, 6, 7]],
    [10, 8, [0, 1, 2, 3, 4, 5, 6, 7, 0, 0]]
  ]) {
    const next = outsApart(chain, 1, names(count))
    assert.is(said(next), `drums[${'|'.repeat(lanes - 1)}]b`)
    assert.deepEqual(lanesOf(itemOf(next, 1)), goes)
  }
  // How loud each was is as it was.
  const loud = changed(chain, 1, {
    outs: [{ level: 0, on: true },
      { level: -6, on: false }]
  })
  assert.deepEqual(itemOf(outsApart(loud, 1, names(2)), 1).outs,
    [{ level: 0, on: true, lane: 0 }, { level: -6, on: false, lane: 1 }])
  // One in a lane already has nowhere to part.
  const inLane = besides(chain, 1)
  assert.is(outsApart(inLane, 1, names(2)), inLane)
})

test('a lane is called by what plays into it, and nothing else plays there', (
  assert
) => {
  const names = { 1: ['Main', 'Kick', 'Snare', 'Hat', 'Ride'] }
  const next = outsApart(chainOf('drums', 'eq', 'b'), 1, names)
  const { key } = next.steps[1]
  const all = (chain) => itemOf(chain, key).lanes
    .map((_, lane) => laneSaid(chain, itemOf(chain, key), lane, names))
  assert.deepEqual(all(next), ['The rest', 'Kick', 'Snare', 'Hat', 'Ride'])
  const to = (...lanes) => changed(next, 1, {
    outs: lanes.map((lane) => ({ level: 0, on: true, lane }))
  })
  assert.deepEqual(all(to(0, 1, 1, 2, 9)),
    ['The rest', 'Kick and Snare', 'Hat', 'Lane 4', 'Lane 5'])
  assert.deepEqual(all(to(0, 1, 1, 1, 1)).slice(0, 3),
    ['The rest', 'Kick and 3 more', 'Lane 3'])
  // Only what is before it plays into it, and nothing before another.
  assert.deepEqual(sendersOf(next, key).map(({ plugin }) => plugin), ['drums'])
  assert.is(splitAfter(next, 1).key, key)
  assert.is(splitAfter(next, 2), undefined)
  const two = outsApart(next, 2, {})
  assert.deepEqual(sendersOf(two, two.last).map(({ plugin }) => plugin), ['eq'])
})

test('one road again has every output with the rest', (assert) => {
  const names = { 1: ['Main', 'Kick', 'Snare'] }
  const next = outsApart(chainOf('drums', 'b'), 1, names)
  const { key } = next.steps[1]
  const full = added(next, { split: key, lane: 1, at: 0 }, step('eq'))
  const whole = joined(full, key)
  assert.is(said(whole), 'drumseqb')
  assert.deepEqual(lanesOf(itemOf(whole, 1)), [0, 0, 0])
  // Fewer lanes and more again leave each where it was said to go.
  const less = byOutput(byOutput(full, key, names, 2), key, names, 3)
  assert.deepEqual(lanesOf(itemOf(less, 1)), [0, 1, 2])
})

test('a sidechain can hear only what is before it', (assert) => {
  const split = besides(chainOf('a', 'b', 'c'), 2)
  const { key } = split.steps[1]
  const chain = added(split, { split: key, lane: 1, at: 0 }, step('d'))
  const names = (of) => before(chain, of).map(({ plugin }) => plugin).join('')
  assert.deepEqual([1, 2, 5, 3].map(names), ['', 'a', 'a', 'abd'])
})

test('a step is changed wherever it is', (assert) => {
  const chain = besides(chainOf('a', 'b'), 1)
  assert.is(itemOf(changed(chain, 1, { trim: 3 }), 1).trim, 3)
  assert.is(itemOf(changed(chain, 2, { trim: 3 }), 1).trim, 0)
})

test('the river has every step between the joints either side of it', (
  assert
) => {
  const plain = laid(chainOf('a', 'b'), 400, 300)
  assert.deepEqual(plain.steps.map(({ x, w, key }) => [x, w, key]),
    [[0, 200, 1], [200, 200, 2]])
  assert.deepEqual(plain.runs.map(({ from, to }) => [from.after, to.after]),
    [[0, 1], [1, 2]])
  assert.deepEqual(plain.gaps.map(({ x }) => x), [0, 200, 400])
  assert.is(laid(EMPTY, 400, 300).runs.length, 1)

  const chain = besides(chainOf('a', 'b', 'c'), 2)
  const { key } = chain.steps[1]
  const lay = laid(chain, 700, 400)
  // It ends where the glass does, and the lanes do not lie on each
  // other.
  const end = Math.max(...lay.runs.map(({ x, w }) => x + w))
  assert.true(Math.abs(end - 700) < 1e-6)
  const [one, two] = lay.splits[0].lanes
  assert.true(one.y + one.h < two.y)
  assert.is(lay.runs.at(-1).from.after, key)
  assert.is(lay.gaps.length, 7)
})

test('a chain longer than the glass goes on past it, wide enough to read', (
  assert
) => {
  assert.is(wideFor(EMPTY, 900), 900)
  assert.is(wideFor(chainOf('a', 'b', 'c', 'd'), 900), 900)
  const long = chainOf(...Array(MOST).fill('x'))
  assert.is(MOST, 64)
  assert.is(wideFor(long, 900), MOST * LEAST)
  const { steps } = laid(long, wideFor(long, 900), 260)
  steps.forEach(({ w }) => assert.is(w, LEAST))

  // It goes along no further than it takes to have a step on the glass.
  const to = (along, k) => alongTo(along, steps[k], 900, MOST * LEAST)
  assert.is(to(0, 0), 0)
  assert.is(to(0, 3), 0)
  assert.is(to(0, 10), 11 * LEAST + LEAST / 3 - 900)
  assert.is(to(0, MOST - 1), MOST * LEAST - 900)
  assert.is(to(5000, 2), 2 * LEAST - LEAST / 3)
})

test('a step is as bright in little as it does much', (assert) => {
  const joint = (after, db) =>
    ({ after, lane: null, db: Array(STREAMS).fill(db) })
  const shown = flowed({}, [joint(0, -20), joint(1, -20), joint(2, -14)])
  assert.is(muchOf(shown['0:'], shown['1:']), 0)
  assert.true(muchOf(shown['1:'], shown['2:']) > 0.9)
  assert.is(muchOf(null, shown['1:']), 0)
})

test('what is let go of goes to the nearest gap of its own road', (assert) => {
  const chain = besides(chainOf('a', 'b', 'c'), 2)
  const { key } = chain.steps[1]
  const lay = laid(chain, 700, 400)
  const [, low] = lay.splits[0].lanes
  assert.deepEqual(nearest(lay.gaps, 0, 100).place, { at: 0 })
  assert.deepEqual(nearest(lay.gaps, 300, low.y + 5).place,
    { split: key, lane: 1, at: 0 })
  assert.deepEqual(nearest(lay.gaps, 690, 100).place, { at: 3 })
})

test('a stream is as wide as it is loud, and falls slower than it rises', (
  assert
) => {
  assert.is(wideOf(-20, -20), 1)
  assert.is(wideOf(-90, -20), 0)
  assert.true(wideOf(-40, -20) > wideOf(-50, -20))
  const joint = (db) => ({ after: 0, lane: null, db: Array(STREAMS).fill(db) })
  const loud = flowed({}, [joint(-10)])
  const less = flowed(loud, [joint(-30)])
  assert.is(less['0:'].db[0], -16)
  assert.is(flowed(less, [joint(-5)])['0:'].db[0], -5)
  assert.is(topOf(less), -16)
  assert.is(topOf({}), -48)
})

test('no bar is drawn over the words beside it, up or down', (assert) => {
  const [boxes, words] = [[], []]
  const ctx = {
    fillRect: (x, y, w, h) => boxes.push([y, y + h]),
    fillText: (text, x, y) => words.push([y - 10, y + 3]),
    measureText: (text) => ({ width: text.length * 6 })
  }
  ;[[6, 6, 6], [-6, -6, -6], [200, -200, 0]].forEach((by) =>
    bars({ ctx, width: 270, height: 110 }, by, 'sans-serif'))

  assert.is(words.length, 12)
  assert.deepEqual(boxes.filter(([top, end]) =>
    words.some(([from, to]) => top < to && end > from)), [])
})

test('what a step does is told pitch by pitch, on the whole', (assert) => {
  const joint = (after, db) => ({ after, lane: null, db })
  const ends = (lows, highs) => Array.from({ length: STREAMS }, (_, k) =>
    k < STREAMS / 2 ? lows : highs)
  const shown = flowed({}, [joint(0, ends(-20, -90)), joint(1, ends(-26, -90))])
  const by = between(shown['0:'], shown['1:'])
  assert.true(Math.abs(by[0] + 6) < 0.1)
  // Next to nothing before and after is nothing done.
  assert.is(by.at(-1), 0)
  assert.is(spanOf(by), 6)
  assert.is(spanOf([0, -13]), 24)
  assert.is(spanOf([200]), 48)
  // One look is not the whole of it.
  const next = flowed(shown, [joint(0, ends(-20, -90)), joint(1, ends(-20, -90))])
  assert.true(between(next['0:'], next['1:'])[0] < -5)
  assert.true(toneOf(6) > toneOf(0) && toneOf(0) > toneOf(-6))
  assert.deepEqual([toneOf(40), toneOf(-40)].map((x) => x.toFixed(2)),
    ['1.00', '0.10'])
})

test('how much louder a step makes it leaves its matching out', (assert) => {
  const joint = (rms, up) => ({ rms, up })
  const cases = [
    [{ trim: 0, match: true }, joint(-20), joint(-20, -6), 6, '+6.0 dB'],
    // One just put in the chain says nothing of a trim yet.
    [{ match: true }, joint(-20), joint(-20, -6), 6, '+6.0 dB'],
    [{ trim: 3, match: false }, joint(-20), joint(-15, 0), 2, '+2.0 dB'],
    [{ trim: 0, match: false }, joint(-20), joint(-23.5, 0), -3.5, '-3.5 dB'],
    [{ trim: 0, match: false }, joint(-20), joint(-20.01, 0), 0, '0.0 dB'],
    [{ trim: 0, match: true }, joint(-90), joint(-90, 4), null, ''],
    // An instrument that plays into silence is not so much louder than it.
    [{ trim: 0, match: false }, joint(-90), joint(-20, 0), null, '']
  ]
  cases.forEach(([one, from, to, want, words]) => {
    assert.is(louder(one, from, to), want)
    assert.is(louderSaid(want), words)
  })
})

test('the highs of a sound parted by pitch are drawn over the lows', (assert) => {
  const chain = {
    ...EMPTY,
    steps: [{
      kind: 'split', key: 1, split: 'pitch', at: [1000], lanes: [{ steps: [] }, { steps: [] }]
    }]
  }
  const [{ lanes }] = laid(chain, 900, 260).splits
  assert.deepEqual(lanes.map(({ name }) => name), ['Lows', 'Highs'])
  assert.true(lanes[1].y < lanes[0].y)
  // Four lanes still have room to be seen in.
  const four = { ...chain.steps[0], lanes: Array(4).fill({ steps: [] }) }
  const { splits } = laid({ ...chain, steps: [four] }, 900, 260)
  splits[0].lanes.forEach(({ h }) => assert.true(h > 12, `${h}`))
})

test('many lanes lie clear of one another with their names over them', (
  assert
) => {
  const split = besides(chainOf('a', 'b', 'c', 'd'), 2)
  const { key } = split.steps[1]
  const lanes = (how, count, height) => {
    const wide = parted(split, key, how, count)
    const full = moved(wide, 3, { split: key, lane: 1, at: 0 })
    return laid(full, 900, height)
  }
  for (let count = 5; count <= MOST_LANES; count += 1) {
    for (const how of ['alike', 'pitch']) {
      const lay = lanes(how, count, 280)
      const roads = [...lay.splits[0].lanes].sort((a, b) => a.y - b.y)
      roads.forEach(({ y, h, over }, i) => {
        assert.true(h >= 12, `${count}: ${h} tall`)
        // Its names are over it, and under the lane above.
        const above = roads[i - 1]
        assert.true(over >= 15, `${over}`)
        assert.true(!above || y - over >= above.y + above.h - 1e-6)
      })
      const { y, h } = roads.at(-1)
      assert.true(y + h <= 280)
      // What a lane is called ends before its first step begins.
      const first = Math.min(...lay.steps.filter(({ place }) => place.split)
        .map(({ x }) => x))
      assert.true(first - lay.splits[0].lanes[0].x >= 58)
      const end = Math.max(...lay.runs.map(({ x, w }) => x + w))
      assert.true(Math.abs(end - 900) < 1e-6)
    }
  }
  // What is let go of over a lane's names is let go of on that lane.
  const lay = lanes('alike', 8, 280)
  const { x } = lay.gaps.find(({ place }) => place.split)
  lay.splits[0].lanes.forEach(({ y, h, over, lane }) => {
    [y - over + 1, y + h - 1].forEach((at) => assert.deepEqual(
      nearest(lay.gaps, x, at).place, { split: key, lane, at: 0 }))
  })
})

test('one of many lanes by pitch gives most of its road to its own', (
  assert
) => {
  const split = besides(chainOf('a'), 1)
  const { key } = split.steps[0]
  const roadsOf = (count) =>
    laid(parted(split, key, 'pitch', count), 900, 280).splits[0].lanes
  // From the top of the road down, whole and in order whatever is wide.
  const pitches = Array.from({ length: 101 }, (_, i) => i / 100)
  roadsOf(8).forEach((road) => {
    assert.true(Math.abs(downOf(road, 1)) < 1e-9)
    assert.true(Math.abs(downOf(road, 0) - 1) < 1e-9)
    const downs = pitches.map((pitch) => downOf(road, pitch))
    downs.slice(1).forEach((down, i) => assert.true(down < downs[i]))
  })
  const [, , , mids] = roadsOf(8)
  const at = (hz) => Math.log(hz / 25) / Math.log(720)
  assert.true(downOf(mids, at(300)) - downOf(mids, at(700)) > 0.6)
  // A few have room to be drawn as the river is.
  assert.true(Math.abs(downOf(roadsOf(4)[1], 0.3) - 0.7) < 1e-9)
})

test('lanes that all have the whole sound are no brighter where they meet', (
  assert
) => {
  for (const many of [1, 2, 4, 8]) {
    const over = 1 - Math.pow(1 - withOthers(many), many)
    assert.true(Math.abs(over - withOthers(1)) < 1e-9, `${many}`)
  }
})

// ---- the page itself, worked by hand

const { withBrowser, close } = keptBrowser()
test.after(close)

// The page on a chain of four: `fn` has the tab, `chain()` what the
// side was last told of it, and `does(verb, ...args)` works it.
const onPage = (fn, size) => {
  const scene = {
    ...readScenes('kit-chain').find(({ name }) => name === 'editor'), ...size
  }
  return withSite('kit-chain', [scene], ({ site, dumped }) =>
    withBrowser(async (browser) => {
      const url = writeScene(site, scene.name, dumped.scenes[scene.name])
      const tab = await openScene(browser, url, scene, dumped.size)
      const told = (what) => tab.evaluate(`window.posted
        .filter(({ type, data }) => type === 'side' && data.${what})
        .at(-1)?.data.${what} ?? null`)
      const does = async (verb, ...args) => {
        await STEPS[verb](tab, args)
        await STEPS.wait(tab, [90])
      }
      const says = (data) => does('tell', { type: 'side', data })
      await fn({ tab, told, does, says })
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
      await tab.close()
    }))
}

const keysOf = ({ steps }) => steps.map(({ key }) => key)
const nameAt = (key) => `[data-step='${key}'] .chain-name`

test('a stretch is moved, rested and brought back by hand', async (assert) => {
  await onPage(async ({ tab, told, does }) => {
    const undo = () => does('key', 'z', { ctrl: true })

    await does('slide', nameAt(4), -430)
    assert.deepEqual(keysOf(await told('chain')), [1, 2, 4, 3])
    await undo()
    assert.deepEqual(keysOf(await told('chain')), [1, 2, 3, 4])

    await does('drag', nameAt(2), -60)
    assert.is((await told('chain')).steps[1].on, false)
    await does('drag', nameAt(2), -60)
    assert.is((await told('chain')).steps[1].on, true)

    // By the keyboard as well, which stays on the step it moved.
    await does('focus', "[data-step='1']")
    await does('key', 'ArrowRight')
    await does('key', 'ArrowRight')
    assert.deepEqual(keysOf(await told('chain')), [2, 3, 1, 4])
    await does('key', 'Delete')
    assert.deepEqual(keysOf(await told('chain')), [2, 3, 4])
    await undo()
    assert.deepEqual(keysOf(await told('chain')), [2, 3, 1, 4])

    // A press that goes nowhere only picks it.
    await does('click', nameAt(3))
    assert.is(await tab.evaluate(
      "document.querySelector('.chain-head b').textContent"), 'Ballast')
    assert.deepEqual(keysOf(await told('chain')), [2, 3, 1, 4])
  })
})

test('a chain longer than the glass is gone along by hand', async (assert) => {
  await onPage(async ({ tab, told, does, says }) => {
    const is = (js) => tab.evaluate(js)
    const isLong = "getComputedStyle(find('.chain-whole')).display !== 'none'"
    assert.false(await is(isLong), 'four are all on the glass')

    const names = Array.from({ length: MOST }, (_, i) => `Kit Valve ${i + 1}`)
    const chain = chainOf(...names)
    const tells = (chain) => says({
      kind: 'chain', chain, not: {}, keyed: [], titles: []
    })
    await tells(chain)
    assert.true(await is(isLong))
    assert.is(await is("document.querySelectorAll('.chain-marks i').length"),
      MOST)
    // How far the middle of a step is along the glass, as a part of it.
    const partOf = (key) => is(`(() => {
      const view = find('.chain-over').getBoundingClientRect()
      const one = find('[data-step="${key}"]').getBoundingClientRect()
      return ((one.left + one.right) / 2 - view.left) / view.width
    })()`)
    const isOn = async (key) => {
      const part = await partOf(key)
      return part > 0 && part < 1
    }
    assert.deepEqual([await isOn(1), await isOn(MOST)], [true, false])
    // There is no more to put in, and no gap offers to.
    assert.is(await is("document.querySelectorAll('.chain-gap').length"), 0)

    await does('clickAt', '.chain-whole', [0.99, 0.5])
    assert.deepEqual([await isOn(1), await isOn(MOST)], [false, true])
    await does('focus', '.chain-whole')
    await does('key', 'Home')
    assert.true(await isOn(1))

    // One moved by the keyboard stays in sight.
    await does('focus', "[data-step='8']")
    for (let i = 0; i < 6; i += 1) await does('key', 'ArrowRight')
    assert.is(keysOf(await told('chain')).indexOf(8), 13)
    assert.true(await isOn(8), 'it is followed')

    // And one held by the end of the glass goes on along the road.
    await tells(chain)
    await does('focus', '.chain-whole')
    await does('key', 'Home')
    const { x, w } = await is(`(() => {
      const view = find('.chain-over').getBoundingClientRect()
      const one = find("[data-step='1'] .chain-name").getBoundingClientRect()
      return { x: view.right - (one.left + one.right) / 2, w: view.width }
    })()`)
    assert.true(w > 0)
    await does('press', nameAt(1), x - 10)
    await STEPS.wait(tab, [900])
    assert.false(await isOn(4), 'the road has gone by')
    await tab.evaluate(`find("[data-step='1']").dispatchEvent(
      new PointerEvent('pointerup', { bubbles: true, button: 0 }))`)
    await STEPS.wait(tab, [90])
    assert.true(keysOf(await told('chain')).indexOf(1) > 9)
  })
})

test('a plugin is put in where it was asked for', async (assert) => {
  await onPage(async ({ told, does, says }) => {
    await does('click', '.chain-gap')
    assert.is(await told('list'), true)
    await says({ kind: 'there', all: THERE })
    await does('click', { sel: '.kit-drawer .kit-own-item', text: 'Shiver' })
    assert.is(await told('pick'), 'Shiver')
    assert.is(await told('format'), 'CLAP')
    const one = { kind: 'ours', file: 'Shiver', clap: 'a.shiver', plugin: 'Shiver' }
    await says({ kind: 'picked', for: 'CLAP Shiver', all: [one] })

    const chain = await told('chain')
    assert.deepEqual(keysOf(chain), [5, 1, 2, 3, 4])
    assert.is(chain.steps[0].plugin, 'Shiver')
  })
})

test('one there in both formats is one row, and either goes in', async (assert) => {
  await onPage(async ({ tab, told, does, says }) => {
    const rows = () => tab.evaluate(
      "[...document.querySelectorAll('.kit-drawer .kit-own-item')]" +
      '.map((row) => row.textContent)')
    await does('click', '.chain-gap')
    await says({ kind: 'there', all: THERE })
    assert.deepEqual(await rows(),
      ['ElsewhereVST3', 'Kit EQCLAP', 'ShiverCLAP, VST3'])
    // One that is only there as one has nothing else to offer.
    assert.is(await tab.evaluate(
      "document.querySelectorAll('.kit-drawer .kit-own-more').length"), 1)
    await does('click', '.kit-drawer .kit-own-more')
    await does('click', { sel: '[role=menuitem]', text: 'Use the VST3' })
    assert.is(await told('pick'), 'Shiver')
    assert.is(await told('format'), 'VST3')

    // What comes back for the one that was asked for before is not it.
    const one = { kind: 'ours', file: 'Shiver', vst3: 'AB', plugin: 'Shiver' }
    await says({ kind: 'picked', for: 'CLAP Shiver', all: [one] })
    assert.is(await told('chain'), null)
    await says({ kind: 'picked', for: 'VST3 Shiver', all: [one] })
    assert.is((await told('chain')).steps[0].vst3, 'AB')
    assert.is(await tab.evaluate(
      "document.querySelector('.chain-head span').textContent"), 'VST3')
  })
})

test('a whole channel of a song is put in, as one step to undo', async (
  assert
) => {
  await onPage(async ({ tab, told, does, says }) => {
    await does('click', '.chain-gap')
    assert.is(await told('songs'), true)
    await says({
      kind: 'channels',
      all: [{
        id: 'Slow Water/Bass',
        song: 'Slow Water',
        channel: 'Bass',
        at: 1,
        plugins: ['Kit EQ', 'Shiver'],
        ordered: true,
        left: 1
      }]
    })
    await does('click', {
      sel: '.kit-drawer [role=tab]', text: 'A whole channel'
    })
    const row = { sel: '.kit-drawer .kit-own-item', text: 'Bass, Slow Water' }
    assert.true((await tab.evaluate(
      "document.querySelector('.kit-drawer .kit-own-item').textContent"))
      .includes('Kit EQ, then Shiver. 1 more had gone by its last save'))
    await does('click', row)
    assert.deepEqual([await told('channel'), await told('past')],
      ['Slow Water/Bass', 4])

    const brought = {
      kind: 'brought',
      id: 'Slow Water/Bass',
      song: 'Slow Water',
      channel: 'Bass',
      chain: past(4, 'Kit EQ', 'Shiver'),
      not: [{ name: 'Gone', why: 'It is not on this computer' }],
      ordered: true,
      left: 0
    }
    // What was numbered before the page gave out more is asked for
    // again.
    await says({ ...brought, past: 3 })
    assert.is(await told('chain'), null)
    await says({ ...brought, past: 4 })
    assert.deepEqual(keysOf(await told('chain')), [1, 2, 3, 4, 5, 6])
    assert.is(await tab.evaluate(
      "document.querySelector('[role=status]').textContent"),
    '2 put in from Bass, Slow Water. Gone left out: it is not on this ' +
    'computer. In the order they were added there')
    // It is where a person is looking, too.
    assert.true((await tab.evaluate(
      "document.querySelector('.kit-drawer').textContent"))
      .includes('Gone left out: it is not on this computer'))
    assert.true((await tab.evaluate(
      "document.querySelector('.kit-hint').textContent"))
      .includes('2 put in'))
    await does('click', '.kit-drawer .kit-done')
    await does('key', 'z', { ctrl: true })
    assert.deepEqual(keysOf(await told('chain')), [1, 2, 3, 4])
    // What was said of it is so no longer.
    assert.is(await tab.evaluate(
      "document.querySelector('[role=status]').textContent"), '')
  })
})

test('every pill says what it does while help is on', async (assert) => {
  await onPage(async ({ tab, does }) => {
    const said = () => tab.evaluate(
      "document.querySelector('.kit-tip')?.textContent ?? null")
    await does('click', '.kit-tool.kit-help')
    const pills = ['Add a plugin', 'What would be missed', 'Hands']
    for (const text of pills) {
      await does('hover', { sel: '.kit-starts', text })
      await does('wait', 200)
      assert.true((await said())?.startsWith(text), text)
      await does('away')
    }
    await does('hover', nameAt(2))
    await does('wait', 200)
    assert.true((await said())?.startsWith('A step'))
    // Those of one step, once it is picked.
    await does('click', nameAt(2))
    for (const text of ['Its settings', 'Solo', 'Whole chain']) {
      await does('hover', { sel: '.kit-starts', text })
      await does('wait', 200)
      assert.true((await said())?.startsWith(text), text)
    }
    assert.deepEqual(await tab.evaluate(unhelped), [])
  })
})

test('an instrument is said to be one, and which notes it hears is its own', (
  assert
) => {
  return onPage(async ({ tab, told, does, says }) => {
    const text = (sel) => tab.evaluate(
      `[...document.querySelectorAll('${sel}')].map((el) => el.textContent)`)
    const { data } = readScenes('kit-chain')
      .find(({ name }) => name === 'editor').steps
      .filter(([verb]) => verb === 'tell')
      .map(([, told]) => told).find(({ data }) => data.kind === 'chain')
    await says({ ...data, instruments: [3], noted: [2, 3] })

    await does('click', nameAt(3))
    assert.true((await text('.chain-head > span'))[0].startsWith('Instrument'))
    assert.deepEqual(await text('.chain-flags button'),
      ['Plays', 'Hears the notes'])
    await does('click', { sel: '.chain-flags button', text: 'Hears the notes' })
    assert.is((await told('chain')).steps[2].notes, false)
    await does('key', 'z', { ctrl: true })
    assert.true((await told('chain')).steps[2].notes !== false)

    // Any other that takes notes has it among what else can be done.
    const items = async (key) => {
      await does('click', nameAt(key))
      await does('click', { sel: '.chain-does .kit-picker', text: 'More' })
      return (await text('[role=menuitemradio], [role=menuitemcheckbox], ' +
        '[role=menuitem], [role=option]')).join(' / ')
    }
    assert.false((await items(1)).includes('notes'))
    await does('key', 'Escape')
    assert.true((await items(2)).includes('Keep the notes from it'))
    assert.deepEqual(await text('.chain-flags button'), ['Plays', 'Matched'])
  })
})

test('who hears the notes a step plays is picked for those that play', (
  assert
) => {
  return onPage(async ({ tab, told, does, says }) => {
    const text = (sel) => tab.evaluate(
      `[...document.querySelectorAll('${sel}')].map((el) => el.textContent)`)
    const { data } = readScenes('kit-chain')
      .find(({ name }) => name === 'editor').steps
      .filter(([verb]) => verb === 'tell')
      .map(([, told]) => told).find(({ data }) => data.kind === 'chain')
    await says({
      ...data,
      instruments: [3],
      noted: [1, 2, 3],
      players: { 1: 'instead', 3: 'nothing' }
    })
    const pick = async (now, to) => {
      await does('click', { sel: '.chain-does .kit-picker', text: now })
      await does('click', { sel: '[role=option], [role^=menuitem]', text: to })
      return (await told('chain')).steps
    }

    // One that is there for its notes is said to be, and has them go on.
    await does('click', nameAt(1))
    assert.true((await text('.chain-head > span'))[0].startsWith('Plays notes'))
    assert.deepEqual(await text('.chain-flags button'),
      ['Plays', 'Hears the notes'])
    const [first] = await pick('Only its notes go on', 'Those after it, with')
    assert.is(first.gives, 'too')
    // As it was to begin with, nothing is said of it.
    const [again] = await pick('Its notes go on too', 'Those after it, and only')
    assert.is(again.gives, undefined)

    await does('click', nameAt(3))
    const steps = await pick('Its notes are not heard', 'Those after it, and only')
    assert.is(steps[2].gives, 'instead')

    // One that plays none has nothing to pick.
    await does('click', nameAt(2))
    assert.false((await text('.chain-does .kit-picker')).join()
      .includes('notes'))
  })
})

test('every output of a step that has several is heard, each as it is set', (
  assert
) => {
  return onPage(async ({ tab, told, does, says }) => {
    const text = (sel) => tab.evaluate(
      `[...document.querySelectorAll('${sel}')].map((el) => el.textContent)`)
    const { data } = readScenes('kit-chain')
      .find(({ name }) => name === 'editor').steps
      .filter(([verb]) => verb === 'tell')
      .map(([, told]) => told).find(({ data }) => data.kind === 'chain')
    await says({
      ...data, instruments: [3], outputs: { 3: ['Main', 'Kick', 'Hat'] }
    })
    // One with a single output has nothing to choose.
    await does('click', nameAt(2))
    assert.false((await text('.chain-does button')).join().includes('output'))

    // A chain from before has the first alone, and says so.
    await does('click', nameAt(3))
    await does('click', { sel: '.kit-starts', text: 'Its first output' })
    const rows = () => text('.kit-drawer .kit-prefs-name')
    assert.is((await rows()).length, 1)
    await does('click', { sel: '.kit-drawer button', text: 'Every output' })
    assert.deepEqual((await told('chain')).steps[2].outs, [])
    assert.deepEqual((await rows()).slice(1), ['Main', 'Kick', 'Hat'])

    // Each is left out or turned by itself, and one press of undo is one
    // thing done.
    const slider = '.kit-drawer [role=slider][aria-label^="Kick"]'
    await tab.evaluate(`document.querySelector('${slider}').focus()`)
    await does('key', 'ArrowDown')
    const { outs } = (await told('chain')).steps[2]
    assert.is(outs.length, 2)
    assert.deepEqual(outs[0], { level: 0, on: true, lane: 0 })
    assert.true(outs[1].level < 0 && outs[1].on)
    await does('key', 'z', { ctrl: true })
    assert.is((await told('chain')).steps[2].outs[1]?.level ?? 0, 0)

    await does('click', '.kit-drawer [aria-label="Hat is heard"]')
    const left = (await told('chain')).steps[2].outs
    assert.deepEqual(left[2], { level: 0, on: false, lane: 0 })

    await does('click', { sel: '.kit-drawer button', text: 'Its first alone' })
    assert.is((await told('chain')).steps[2].outs, undefined)
    assert.is((await rows()).length, 1)
  })
})

test('each output goes down a lane at a press, and into another by its row', (
  assert
) => {
  return onPage(async ({ tab, told, does, says }) => {
    const text = (sel) => tab.evaluate(
      `[...document.querySelectorAll('${sel}')].map((el) => el.textContent)`)
    const { data } = readScenes('kit-chain')
      .find(({ name }) => name === 'editor').steps
      .filter(([verb]) => verb === 'tell')
      .map(([, told]) => told).find(({ data }) => data.kind === 'chain')
    const outputs = { 3: ['Main', 'Kick', 'Hat'] }
    await says({ ...data, instruments: [3], outputs })
    await does('click', nameAt(3))
    await does('click', '[aria-label="What else can be done to it"]')
    await does('click',
      { sel: '.kit-pop button', text: 'Give each output a lane' })
    const parts = (await told('chain')).steps
    const at = parts.findIndex(({ key }) => key === 3)
    assert.is(parts[at + 1].split, 'outputs')
    assert.is(parts[at + 1].lanes.length, 3)
    assert.deepEqual(lanesOf(parts[at]), [0, 1, 2])

    // The split is picked, and opens what plays into it.
    await does('click', { sel: '.kit-starts', text: 'Outputs of' })
    const goes = () => text('.kit-drawer .kit-picker')
    assert.deepEqual(await goes(), ['The rest', 'Lane 2', 'Lane 3'])
    await does('click', '.kit-drawer [aria-label="Where Hat goes"]')
    assert.true((await text('.kit-pop')).join().includes('With Kick'))
    await does('click', { sel: '.kit-pop button', text: 'Lane 2' })
    assert.deepEqual(lanesOf((await told('chain')).steps[at]), [0, 1, 1])
    assert.deepEqual(await goes(), ['The rest', 'Lane 2', 'Lane 2'])
    await does('key', 'z', { ctrl: true })
    assert.deepEqual(lanesOf((await told('chain')).steps[at]), [0, 1, 2])
  })
})

test('all of a new instrument is heard, and nothing is said of an effect', (
  assert
) => {
  return onPage(async ({ told, does, says }) => {
    const add = async (one) => {
      await does('click', '.chain-gap')
      await says({ kind: 'there', all: THERE })
      await does('click', { sel: '.kit-drawer .kit-own-item', text: 'Shiver' })
      await says({ kind: 'picked', for: 'CLAP Shiver', all: [one] })
      const { steps, last } = await told('chain')
      return steps.find(({ key }) => key === last)
    }
    const one = { kind: 'ours', file: 'Shiver', clap: 'a', maker: 'M' }
    const drums = { ...one, plugin: 'Low Tide', instrument: true }
    assert.deepEqual((await add(drums)).outs, [])
    assert.is((await add({ ...one, plugin: 'Shiver' })).outs, undefined)
  })
})

test('chains that sound the same are in the same words, outputs and all', (
  assert
) => {
  const words = (outs) =>
    wordsOf({ steps: [{ key: 1, clap: 'a', outs }], hands: [] })
  const plain = { level: 0, on: true }
  assert.is(words([]), words([plain, plain]))
  assert.is(words([{ level: -3 }]), words([{ level: -3, on: true }, plain]))
  assert.true(words(undefined) !== words([]))
  assert.true(words([plain, { level: 0, on: false }]) !== words([]))
  assert.is(words([{ ...plain, lane: 0 }]), words([]))
  assert.true(words([plain, { ...plain, lane: 1 }]) !== words([]))
})

test('an instrument is marked as one where it is picked', async (assert) => {
  await onPage(async ({ tab, does, says }) => {
    const rows = () => tab.evaluate(
      "[...document.querySelectorAll('.kit-drawer .kit-own-item')]" +
      '.map((row) => row.textContent)')
    const all = [
      { kind: 'ours', file: 'Shiver', clap: 'a', plugin: 'Low Tide', maker: 'M', instrument: true },
      { kind: 'ours', file: 'Shiver', clap: 'b', plugin: 'Shiver', maker: 'M' },
      { kind: 'ours', file: 'Shiver', clap: 'c', plugin: 'Up', maker: 'M', player: true }
    ]
    await does('click', '.chain-gap')
    await says({ kind: 'there', all: THERE })
    await does('click', { sel: '.kit-drawer .kit-own-item', text: 'Shiver' })
    await says({ kind: 'picked', for: 'CLAP Shiver', all })
    assert.deepEqual(await rows(), ['Low TideMInstrument', 'ShiverM', 'UpMPlays notes'])
    // And in the whole list, once it is known what is in the file.
    await does('click', { sel: '.kit-drawer button', text: 'Back' })
    assert.deepEqual(await rows(),
      ['ElsewhereVST3', 'Kit EQCLAP', 'ShiverInstrument, CLAP, VST3'])
  })
})

test('eight lanes fit, with every name read whole, in the smallest window', (
  assert
) => {
  return onPage(async ({ tab, does, says }) => {
    const split = besides(chainOf('Kit EQ', 'Kit Valve', 'Ballast'), 2)
    const { key } = split.steps[1]
    const spilt = `[...document.querySelectorAll(
      '.chain-stretch b, .chain-numbers .kit-title, .chain-numbers ' +
      '.kit-value, .chain-head *')]
      .filter((el) => el.scrollWidth > el.clientWidth + 1 &&
        el.clientWidth > 0 && getComputedStyle(el).display !== 'inline')
      .map((el) => el.className + ' ' + el.textContent)`
    // The sheet is as tall as it is, and what is in it stays in it.
    const over = `(() => {
      const box = document.querySelector('.chain-sheet').getBoundingClientRect()
      return [...document.querySelectorAll('.chain-sheet *')].filter((el) => {
        const r = el.getBoundingClientRect()
        return r.height && (r.top < box.top - 1 || r.bottom > box.bottom + 1 ||
          r.right > box.right + 1)
      }).map((el) => el.className)
    })()`
    for (const density of ['regular', 'dense']) {
      await tab.evaluate(
        `document.documentElement.dataset.density = '${density}'`)
      for (const how of ['alike', 'pitch']) {
        for (const count of [4, 5, 8]) {
          const wide = moved(parted(split, key, how, count), 3,
            { split: key, lane: count - 1, at: 0 })
          await says({
            kind: 'chain', chain: wide, not: {}, keyed: [], titles: []
          })
          await does('wait', 100)
          await tab.evaluate(`document.querySelector(
            '.chain-split[aria-pressed=false]')?.click()`)
          await does('wait', 100)
          const said = `${density}, ${count} ${how}`
          assert.deepEqual(await tab.evaluate(crowded), [], said)
          assert.deepEqual(await tab.evaluate(spilt), [], said)
          assert.deepEqual(await tab.evaluate(over), [], said)
          assert.is(await tab.evaluate(
            "document.querySelectorAll('.chain-numbers > *').length"),
          how === 'alike' ? 1 : count, said)
        }
      }
    }
  }, { width: 750, height: 480 })
})

test('a Hand takes the next setting that is moved', async (assert) => {
  await onPage(async ({ told, does, says }) => {
    await does('click', { sel: '.kit-starts', text: 'Hands' })
    await does('click', { sel: '.kit-drawer [role=tab]', text: 'Hand 2' })
    await does('click', { sel: '.kit-drawer button', text: 'Learn' })
    // As it is when it is moved in the plugin's own window.
    await says({
      kind: 'settings',
      step: 2,
      in_all: 1,
      rows: [{
        id: 9,
        title: 'Grid',
        group: '',
        lo: 0,
        hi: 10,
        at: 3,
        default: 5,
        stepped: false,
        choices: null,
        words: '3'
      }]
    })
    await says({ kind: 'moved', all: [{ step: 2, id: 9, to: 4, words: '4' }] })

    assert.deepEqual((await told('chain')).hands.at(-1),
      { hand: 1, step: 2, id: 9, from: 0, to: 10 })
  })
})

test('what each step is worth is asked for, and stands until a change', async (
  assert
) => {
  await onPage(async ({ tab, told, does, says }) => {
    const worth = () => tab.evaluate(`[...document
      .querySelectorAll('.chain-stretch small')].map((el) => el.textContent)`)
    const ask = () => does('click', {
      sel: '.kit-starts', text: 'What would be missed'
    })
    const steps = [[1, 3.24], [2, 0], [3, 0.3], [4, 1]]
      .map(([step, by]) => ({ step, by, up: 0 }))
    const all = [
      'Missed by 3.2 dB', 'Not missed', 'Hardly missed', 'Missed by 1.0 dB'
    ]
    await ask()
    assert.is(await told('missed'), true)
    await says({ kind: 'missed', steps, floor: 0 })
    assert.deepEqual(await worth(), all)

    // One at rest makes the others worth something else.
    await does('drag', nameAt(2), -60)
    assert.false((await worth()).some((said) => all.includes(said)))

    // An answer to a chain that has changed since is no answer.
    await ask()
    await does('drag', nameAt(2), -60)
    await says({ kind: 'missed', steps, floor: 0 })
    assert.false((await worth()).some((said) => all.includes(said)))

    // And where there is nothing to go by, it says so.
    await ask()
    await says({ kind: 'missed', steps: [], trouble: 'Play something first' })
    assert.is(await tab.evaluate(
      "document.querySelector('[role=status]').textContent"),
    'Play something first')
  })
})

test('a step opens its own editor, or its settings where it has none', async (
  assert
) => {
  await onPage(async ({ tab, told, does }) => {
    await does('click', nameAt(1))
    await does('click', { sel: '.kit-starts', text: 'Its editor' })
    assert.is(await told('edit'), 1)
    // With a real mouse, which stays where it was while the sheet of
    // what it picked comes up: on one picked already, on another, and
    // with none picked.
    for (const [key, isBare] of [[1], [3], [2, true]]) {
      if (isBare) await does('click', nameAt(3))
      // Long enough that no press before this is one of the two.
      await does('wait', 600)
      await tab.evaluate('window.posted.length = 0')
      const at = await tab.evaluate(`(() => {
        const to = document.querySelector("${nameAt(key)}")
          .getBoundingClientRect()
        return { x: (to.left + to.right) / 2, y: (to.top + to.bottom) / 2 }
      })()`)
      for (const clickCount of [1, 2]) {
        for (const type of ['mousePressed', 'mouseReleased']) {
          await tab.send('Input.dispatchMouseEvent',
            { type, ...at, button: 'left', clickCount })
        }
      }
      await does('wait', 90)
      assert.is(await told('edit'), key, `${key} opens`)
      assert.is(await tab.evaluate(
        "document.querySelector('.chain-stretch[aria-pressed=true]')" +
        '?.dataset.step'), String(key), `${key} stays picked`)
    }
  })
})

test('what is typed as the list of plugins opens is looked for', async (
  assert
) => {
  await onPage(async ({ tab, does, says }) => {
    const all = ['Ballast', 'Kit Valve'].map((name) =>
      ({ name, formats: ['VST3'] }))
    await does('click', '.chain-gap')
    await says({ kind: 'there', all })
    await tab.send('Input.insertText', { text: 'valv' })
    await does('wait', 90)
    const names = await tab.evaluate(
      "[...document.querySelectorAll('.kit-own-list [tabindex]')]" +
      '.map((el) => el.textContent)')
    assert.true(names.some((name) => name.includes('Kit Valve')))
    assert.false(names.some((name) => name.includes('Ballast')))
  })
})

test('a step that hears the track\'s sidechain can take a sent one', async (
  assert
) => {
  await onPage(async ({ tab, does, says }) => {
    const { data } = readScenes('kit-chain')
      .find(({ name }) => name === 'editor').steps
      .filter(([verb]) => verb === 'tell')
      .map(([, told]) => told).find(({ data }) => data.kind === 'chain')
    const pills = () => tab.evaluate(
      "[...document.querySelectorAll('.kit-foot .kit-sender-pick')]" +
      '.map((el) => el.textContent)')
    const hearing = (hears) => {
      const steps = data.chain.steps.map((step) =>
        step.key === 3 ? { ...step, hears } : step)
      return says({ ...data, keyed: [3], chain: { ...data.chain, steps } })
    }
    await hearing(0)
    await does('click', nameAt(3))
    assert.deepEqual(await pills(), ['Routed by the host'])
    // One that hears something of the chain's own takes from nobody.
    await does('wait', 800)
    await hearing('in')
    assert.deepEqual(await pills(), [])
    await does('click', nameAt(2))
    assert.deepEqual(await pills(), [])
  })
})

test('a step\'s mix and trim are its own', async (assert) => {
  await onPage(async ({ told, does }) => {
    await does('click', nameAt(1))
    await does('click', { sel: '.chain-flags button', text: 'Matched' })
    assert.is((await told('chain')).steps[0].match, false)
    await does('slide', '.chain-numbers .kit-scrub', -40)
    const [{ mix }, other] = (await told('chain')).steps
    assert.true(mix.much[0] < 1, `${mix.much}`)
    assert.is(other.mix.much[0], 1)
  })
})

test('a preset brings its plugins, and one undo takes them out again', async (
  assert
) => {
  await onPage(async ({ tab, told, does, says }) => {
    const text = (sel) => tab.evaluate(
      `document.querySelector(${JSON.stringify(sel)})?.textContent`)
    const names = () => tab.evaluate(
      "[...document.querySelectorAll('.chain-name b')].map((b) => b.textContent)")
    const dot = () => tab.evaluate(
      "document.querySelector('.kit-preset').dataset.changed")
    const before = await names()
    await does('tell', {
      type: 'presets',
      dir: 'C:/Presets',
      list: [{
        name: 'Bass', values: { mix: 0.5 }, holds: 'Shiver, Kit EQ', more: 'a'
      }]
    })
    await does('click', '.kit-preset')
    await does('click', { sel: '.kit-preset-pick', text: 'Bass' })
    assert.deepEqual(await tab.evaluate(
      "window.posted.find(({ type }) => type === 'preset-give').from"),
    { own: 'Bass' })
    assert.deepEqual(await names(), before)

    const one = (key, plugin) => ({
      ...step(plugin), key, file: plugin, clap: `a.${plugin}`
    })
    const chain = {
      ...EMPTY, steps: [one(5, 'Shiver'), one(6, 'Kit EQ')], last: 6
    }
    await says({ kind: 'laid', chain })
    assert.deepEqual(keysOf(await told('chain')), [5, 6])
    assert.deepEqual(await names(), ['Shiver', 'Kit EQ'])
    assert.is(await text('.kit-preset-at'), 'Bass')
    assert.is(await dot(), 'false')

    await does('key', 'z', { ctrl: true })
    assert.deepEqual(await names(), before)
    const back = await told('chain')
    // The numbers it brought are not given to anything else.
    assert.deepEqual([keysOf(back), back.last], [[1, 2, 3, 4], 6])
    await does('key', 'z', { ctrl: true, shift: true })
    assert.deepEqual(await names(), ['Shiver', 'Kit EQ'])
    assert.is(await dot(), 'false')
    await does('focus', "[data-step='5']")
    await does('key', 'Delete')
    assert.is(await dot(), 'true')
  })
})
