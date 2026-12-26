// What Kit Meters' picture says of its readings.

import test from 'mvt'
import { against, highestSaid, reading, said } from './told.js'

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
