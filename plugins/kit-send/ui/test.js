// What Kit Send's picture says of the sound, without a page.

import test from 'mvt'
import { spectrum } from '../../../kit/ui/kit.js'
import {
  FLOOR_DB, STEPS, named, seats, sentDb, stepHz, stepsOf, tallOf
} from './flow.js'

const tone = (hz) => Array.from({ length: 2048 }, (_, i) =>
  0.5 * Math.sin(2 * Math.PI * hz * i / 48000))

test('a tone is loudest at its own pitch, at the level it has', (assert) => {
  ;[100, 1000, 9000].forEach((hz) => {
    const steps = stepsOf(spectrum(tone(hz)), 48000)
    const top = steps.indexOf(Math.max(...steps))
    assert.is(steps.length, STEPS)
    assert.true(Math.abs(Math.log2(stepHz(top) / hz)) < 0.35, `${hz} Hz`)
    assert.true(Math.abs(steps[top] + 6) < 2, `${steps[top]} dB`)
  })
})

test('what is sent is drawn as tall as it is loud', (assert) => {
  const cases = [[0, 1], [FLOOR_DB / 2, 0.5], [FLOOR_DB, 0], [-120, 0], [6, 1]]
  cases.forEach(([db, want]) => assert.is(tallOf(db), want, `${db} dB`))
  assert.is(sentDb(-12, 1, 0), -12)
  assert.is(sentDb(-12, 1, 6), -6)
  assert.true(Math.abs(sentDb(-12, 0.5, 0) + 18.02) < 0.01)
  assert.is(tallOf(sentDb(0, 0, 0)), 0)
})

test('the names sit about the middle, and too many are counted', (assert) => {
  assert.deepEqual(seats(1), [0.5])
  ;[2, 3, 5].forEach((count) => {
    const at = seats(count)
    assert.true(Math.abs(at[0] + at[count - 1] - 1) < 1e-9)
    assert.true(at[0] >= 0 && at[count - 1] <= 1)
  })
  assert.deepEqual(named(['a', 'b'], 5), ['a', 'b'])
  assert.deepEqual(named(['a', 'b', 'c', 'd'], 3), ['a', 'b', 'and 2 more'])
})
