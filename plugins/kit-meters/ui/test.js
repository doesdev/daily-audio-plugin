// What Kit Meters' picture says of its readings.

import test from 'mvt'
import {
  NOTHING, against, clocked, have, highestSaid, reading, said, spreadIn, taken,
  wentAt
} from './told.js'

test('a reading comes back from the share it was sent as', (assert) => {
  assert.is(reading(0, -70, 5), null)
  assert.is(reading(0.8, -70, 5), -10)
  assert.is(said(reading(0.744, -70, 5), 'LUFS'), '-14.2 LUFS')
  assert.is(said(null, 'LUFS'), 'Nothing yet')
})

test('the highest is said once there is one', (assert) => {
  assert.is(highestSaid(-9.84), 'highest -9.8')
  assert.is(highestSaid(null), '')
})

test('it says how far a reading is from the target', (assert) => {
  const cases = [
    // reads, said against -14
    [null, ''],
    [-14.4, 'on target'],
    [-12, '2.0 over'],
    [-18.3, '4.3 under']
  ]
  cases.forEach(([value, want]) => assert.is(against(value, -14), want))
})

test('it takes in what it lacked of how the loudness went', (assert) => {
  const say = (count, each, from, stretches) =>
    ({ count, each, from, seconds: 9, stretches, spread: [] })
  const first = taken(NOTHING, say(1, 1, 0, [['a'], ['b']]))
  assert.is(have(first).join(), '1,1,2')
  // The last it had is told again, as it may have grown.
  const next = taken(first, say(1, 1, 1, [['B'], ['c']]))
  assert.is(next.stretches.join(), 'a,B,c')
  // Every two made one, or a new count: all of it again.
  const halved = taken(next, say(1, 2, 0, [['d']]))
  assert.is(have(halved).join(), '1,2,1')
  assert.is(have(taken(halved, say(2, 1, 0, []))).join(), '2,1,0')
})

test('a place in the song is said as a clock says it', (assert) => {
  const cases = [
    // seconds, said
    [0, '0:00'],
    [59.9, '0:59'],
    [184, '3:04'],
    [3_725, '1:02:05']
  ]
  cases.forEach(([at, want]) => assert.is(clocked(at), want))
  const went = {
    each: 20, seconds: 5, stretches: [[-20, -18, -9], [null, null, null], [-9, -8.04, -7]]
  }
  assert.is(wentAt(went, 0), '0:00, short term -18.0')
  assert.is(wentAt(went, 0.5), '0:02, silence')
  assert.is(wentAt(went, 1), '0:05, short term -8.0')
  assert.is(wentAt(NOTHING, 0.5), '')
})

test('how often each loudness was heard is a share of the most', (assert) => {
  const spread = Array.from({ length: 75 }, () => 0)
  ;[spread[10], spread[50], spread[56]] = [99, 5, 20]
  assert.is(JSON.stringify(spreadIn({ spread }, -40, 0)), JSON.stringify([
    { lufs: -20, share: 0.25 }, { lufs: -14, share: 1 }
  ]))
  assert.is(spreadIn(NOTHING, -40, 0).length, 0)
})
