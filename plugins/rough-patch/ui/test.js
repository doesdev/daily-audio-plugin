// Rough Patch's page works out how rough the partials it is told are,
// and the push a reading gives, to draw them. Each is held to the same
// numbers as the sound (tests/sound.rs): change one and change the
// other.

import test from 'mvt'
import {
  RESTING, WORST, amplitudes, pair, pairs, pushAt, roughness, shareAt
} from './rub.js'

const near = (a, b, by) => Math.abs(a - b) < by

test('the page s roughness is the sound s', (assert) => {
  const some = [
    [220, 0.5], [233.08, 0.4], [440, 0.25], [466.16, 0.2], [659.26, 0.1]
  ]
  assert.true(near(roughness(some), 0.885351, 1e-5), `${roughness(some)}`)
  assert.is(roughness([]), 0)
  assert.is(roughness([[440, 1]]), 0)
})

test('two pure tones rub most a little apart and are a reading of one',
  (assert) => {
    const s = 0.24 / (0.0207 * 440 + 18.96)
    const at = Math.log(5.75 / 3.5) / 2.25 / s
    const top = pair(440, 1, 440 + at, 1) / 2
    assert.true(near(top, WORST, 1e-6), `${top}`)
    assert.true(near(pair(440, 1, 440, 1), 0, 1e-12))
  })

test('each pair says its share of the reading', (assert) => {
  const some = [[440, 0.5], [466.16, 0.5], [880, 0.2]]
  const all = pairs(some)
  assert.is(all.length, 3)
  const sum = all.reduce((s, { rough }) => s + rough, 0)
  assert.true(near(sum / 100, roughness(some), 1e-12))
  const loudest = all.reduce((a, b) => (b.rough > a.rough ? b : a))
  assert.is(loudest.low, 440)
  assert.is(loudest.high, 466.16)
})

test('the push runs from smooth to rough between from and to', (assert) => {
  const cases = [
    [0, 10, 50, 0], [10, 10, 50, 0], [30, 10, 50, 0.5], [50, 10, 50, 1],
    [90, 10, 50, 1], [29, 30, 30, 0], [30, 30, 30, 1], [40, 60, 20, 0]
  ]
  cases.forEach(([rub, from, to, want]) => {
    assert.true(near(shareAt(rub, from, to), want, 1e-6), `${rub}`)
  })
  assert.true(near(pushAt(0, 12, 10, 50, 30), 6, 1e-6))
  assert.true(near(pushAt(12, -6, 10, 50, 50), -6, 1e-6))
})

test('the resting picture is a rough semitone', (assert) => {
  assert.is(RESTING.length, 10)
  assert.true(roughness(amplitudes(RESTING)) > 0.5)
})
