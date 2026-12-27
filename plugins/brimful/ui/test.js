// What Brimful's picture says of how loud it is.

import test from 'mvt'
import { against, loudSaid, readingOf } from './told.js'

test('a reading comes back from the share it was sent as', (assert) => {
  assert.is(readingOf(0, [-70, 5]), null)
  assert.is(readingOf(0.8, [-70, 5]), -10)
})

test('it says how far the loudness is from the target', (assert) => {
  assert.is(against(-9.2, -14), '4.8 over -14')
  assert.is(against(-14.5, -13.5), '1.0 under -13.5')
  assert.is(against(-14.01, -14), 'on -14')
})

test('the loudness is said longest first, PLR the first to go', (assert) => {
  const now = { integrated: -9.2, range: 4.1, peak: -1 }
  const least = '-9.2 integrated'
  const said = `${least}, 4.8 over -14, range 4.1 LU`
  assert.deepEqual(loudSaid(now, -14), [
    `${said}, true peak -1.0, PLR 8.2`, `${said}, true peak -1.0`, said, least
  ])
  assert.deepEqual(loudSaid({ ...now, peak: null }, -14), [said, least])
  assert.deepEqual(loudSaid({ ...now, integrated: null }, -14),
    ['Nothing counted yet'])
})
