// Sore Spot's page works out how rough each band of the partials it is
// told is, and the push a reading gives, to draw them. Each is held to
// the same numbers as the sound (tests/sound.rs): change one and
// change the other.

import test from 'mvt'
import {
  RESTING, WORST, amplitudes, bandOf, pair, pairs, pushAt, pushOf,
  roughnessByBand, shareAt
} from './spot.js'

const near = (a, b, by) => Math.abs(a - b) < by
const BORDERS = [250, 3500]

test('the page s reading by band is the sound s', (assert) => {
  const some = [
    [110, 0.5], [123.5, 0.4], [440, 0.25], [466.16, 0.2], [4000, 0.1],
    [4130, 0.1]
  ]
  const read = roughnessByBand(some, BORDERS)
  ;[0.9193337, 0.9755195, 0.9426548].forEach((want, b) =>
    assert.true(near(read[b], want, 1e-6), `band ${b}: ${read[b]}`))
  assert.is(roughnessByBand([], BORDERS).join(), '0,0,0')
  assert.is(roughnessByBand([[440, 1]], BORDERS).join(), '0,0,0')
})

test('a pair counts in the band of its lower partial', (assert) => {
  const [one] = pairs([[240, 1], [262, 1]], BORDERS)
  assert.is(one.band, 0)
  assert.is(bandOf(250, BORDERS), 1)
  assert.is(bandOf(3500, BORDERS), 2)
})

test('two pure tones rub most a little apart and are a reading of one',
  (assert) => {
    const s = 0.24 / (0.0207 * 440 + 18.96)
    const at = Math.log(5.75 / 3.5) / 2.25 / s
    const top = pair(440, 1, 440 + at, 1) / 2
    assert.true(near(top, WORST, 1e-6), `${top}`)
  })

test('the push follows From and To as the sound s does', (assert) => {
  assert.is(shareAt(75, 25, 125), 0.5)
  assert.is(shareAt(50, 50, 50), 1)
  assert.is(shareAt(49, 50, 10), 0)
  assert.is(pushAt(0, 15, 25, 125, 75), 7.5)
  assert.is(pushOf(0), -12)
  assert.is(pushOf(1), 24)
})

test('what is drawn at rest rubs low down and not up high', (assert) => {
  const read = roughnessByBand(amplitudes(RESTING), BORDERS)
  assert.true(read[0] > 0.3, `low ${read[0]}`)
  assert.true(read[2] === 0, `top ${read[2]}`)
})
