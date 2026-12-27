// What Kit Introspect's page makes of the numbers it is told, without
// a page.

import test from 'mvt'
import {
  POINTS, acrossOf, alike, allHarmonics, canDiffer, clamp, costSaid, dbSaid,
  hzAt, hzSaid, msSaid, nth, pointAt, reachOf, shareSaid, standsSaid, stepSaid,
  steps, summedDb
} from './read.js'

test('a pitch is where it is read back from', (assert) => {
  assert.is(acrossOf(20), 0)
  assert.is(acrossOf(20000), 1)
  ;[31, 440, 1000, 12000].forEach((hz) =>
    assert.true(Math.abs(hzAt(acrossOf(hz)) / hz - 1) < 1e-9, `${hz} Hz`))
  assert.is(hzAt(-1), 20)
  assert.is(pointAt(0), 0)
  assert.is(pointAt(1), POINTS - 1)
  assert.is(pointAt(2), POINTS - 1)
})

test('readings are said in words a person uses', (assert) => {
  const cases = [
    [hzSaid(63.4), '63 Hz'], [hzSaid(1250), '1.3 kHz'],
    [hzSaid(12000), '12 kHz'],
    [dbSaid(3), '+3.0 dB'], [dbSaid(-0.25), '-0.3 dB'], [dbSaid(12, 0), '+12 dB'],
    [dbSaid(-Infinity), 'nothing'],
    [shareSaid(0.42), '42%'], [shareSaid(0.031), '3.1%'],
    [shareSaid(0.0024), '0.24%'],
    [msSaid(0.5), '0.50 ms'], [msSaid(12.34), '12.3 ms'],
    [msSaid(-250), '-250 ms'],
    [nth(0), '2nd'], [nth(5), '7th']
  ]
  cases.forEach(([is, want]) => assert.is(is, want))
})

test('a scale holds what is on it and does not jump back', (assert) => {
  assert.is(reachOf([]), 3)
  assert.is(reachOf([1, -2]), 3)
  assert.is(reachOf([1, -2.95]), 6)
  assert.is(reachOf([500]), 96)
  assert.is(reachOf([null, NaN, 5]), 6)
  // It was wider, and the line is still near the edge of the narrower.
  assert.is(reachOf([5.5], 12), 12)
  assert.is(reachOf([4], 12), 6)
})

test('levels are summed by their power', (assert) => {
  assert.true(Math.abs(summedDb([-20, -20]) + 16.99) < 0.01)
  const all = allHarmonics([[-20, -60], [-20, -200]])
  assert.true(Math.abs(all[0] + 16.99) < 0.01)
  assert.true(Math.abs(all[1] + 60) < 0.01)
  assert.deepEqual(allHarmonics([]), [])
})

test('a line drawn in steps loses none of its peaks', (assert) => {
  const line = Array.from({ length: 240 }, (_, i) => i === 77 ? 9 : 0)
  const drawn = steps(line, 60)
  assert.is(drawn.length, 60)
  assert.is(Math.max(...drawn), 9)
  assert.is(drawn[19], 9)
  assert.deepEqual(steps([1, 2], 4), [1, 1, 2, 2])
})

test('two lines that are one are known for it', (assert) => {
  assert.true(alike([1, 2], [1.1, 1.9]))
  assert.false(alike([1, 2], [1, 3]))
  assert.is(clamp(5, 0, 1), 1)
})

test('it says why there is nothing to see, and only then', (assert) => {
  const all = [
    'none', 'away', 'asking', 'instrument', 'no-end', 'apart', 'stopped',
    'quiet'
  ]
  all.forEach((stands) =>
    assert.is(standsSaid(stands, false).length, 2, stands))
  assert.is(standsSaid('on', false), null)
  // A test needs no music, and anything else is still in the way.
  assert.is(standsSaid('quiet', true), null)
  assert.is(standsSaid('stopped', true), null)
  assert.is(standsSaid('away', true)[0], 'It is not open')
})

test('a step says what it does and costs wherever it can be looked at',
  (assert) => {
    const cases = [
      [{ kind: 'ours', uid: '7', here: true, louder: -3, cost: 0.02 },
        '-3.0 dB, 2.0%'],
      [{ kind: 'other', uid: '7', here: true, louder: null, cost: 0.002 },
        'quiet, 0.20%'],
      [{ kind: 'other', uid: '7', here: false, maker: 'Somebody' },
        'Somebody'],
      [{ kind: 'ours', here: false }, 'Not open'],
      [{ kind: 'other', maker: '' }, 'Described by hand']
    ]
    cases.forEach(([step, want]) => assert.is(stepSaid(step), want))
  })

test('what it costs is all of it, unless some of it cannot be seen',
  (assert) => {
    const [ours, held, told] = [
      { kind: 'ours', uid: '1' }, { kind: 'other', uid: '2' },
      { kind: 'other' }
    ]
    const cases = [
      [undefined, 'Costs'],
      [{ whole: false, held: false, steps: [ours, told] }, 'Costs'],
      [{ whole: true, held: false, steps: [ours] }, 'Costs'],
      [{ whole: true, held: false, steps: [ours, told] }, 'Ours cost'],
      // One that holds it all has the time of all of it.
      [{ whole: true, held: true, steps: [ours, held, told] }, 'Costs']
    ]
    cases.forEach(([chain, want]) => assert.is(costSaid(chain), want))
  })

test('what is changed can be heard where there is one place to do it',
  (assert) => {
    const live = {}
    assert.false(canDiffer({ who: { whole: false } }))
    assert.true(canDiffer({ live, who: { whole: false } }))
    assert.false(canDiffer({
      live, who: { whole: true }, chain: { held: false }
    }))
    assert.true(canDiffer({
      live, who: { whole: true }, chain: { held: true }
    }))
  })
