// Elbow Room's page works out how rough the partials it is told are,
// and how wide a reading puts the sound, to draw them. Each is held to
// the same numbers as the sound (tests/sound.rs and Rough Patch's):
// change one and change the other.

import test from 'mvt'
import {
  PHRASE, amplitudes, chordOf, modelled, pair, roughness, roughSaid,
  shareAt, widthAt, WORST
} from './room.js'

const near = (a, b, by) => Math.abs(a - b) < by

test('the page s roughness is the sound s', (assert) => {
  const some = [
    [220, 0.5], [233.08, 0.4], [440, 0.25], [466.16, 0.2], [659.26, 0.1]
  ]
  assert.true(near(roughness(some), 88.5351, 1e-3), `${roughness(some)}`)
  assert.is(roughness([]), 0)
  assert.is(roughness([[440, 1]]), 0)
  assert.true(near(pair(440, 1, 440, 1), 0, 1e-12))
  assert.true(WORST > 0.09 && WORST < 0.091)
})

test('the page s width is the sound s', (assert) => {
  const cases = [
    [0, 10, 50, 0], [30, 10, 50, 0.5], [90, 10, 50, 1], [29, 30, 30, 0],
    [30, 30, 30, 1]
  ]
  cases.forEach(([rub, from, to, want]) => {
    assert.true(near(shareAt(rub, from, to), want, 1e-6), `${rub}`)
  })
  assert.true(near(widthAt(0, 80, 10, 50, 30), 0.4, 1e-6))
  assert.true(near(widthAt(80, 20, 10, 50, 50), 0.2, 1e-6))
  assert.true(near(widthAt(0, 100, 0, 100, 300), 1, 1e-6))
})

test('the made up phrase opens on the cluster and the semitone',
  (assert) => {
    const settings = {
      smooth: 0, rough: 80, from: 25, to: 125, rise: 60, fall: 400
    }
    const read = modelled(settings)
    const at = (secs) => read[Math.round(secs * 30) - 1]
    assert.true(at(1).width < 0.2, `the note ${at(1).width}`)
    assert.true(at(2.1).width > 0.4, `the cluster ${at(2.1).width}`)
    assert.true(at(4).width > 0.4, `the semitone ${at(4).width}`)
    const fifth = roughness(amplitudes(chordOf(PHRASE[2])))
    const semitone = roughness(amplitudes(chordOf(PHRASE[3])))
    assert.true(semitone > 2 * fifth, `${semitone} against ${fifth}`)
  })

test('the glass says how rough in words', (assert) => {
  assert.is(roughSaid(0, 25, 125), 'Nothing rubs')
  assert.is(roughSaid(10, 25, 125), 'The notes agree, 10% rough')
  assert.is(roughSaid(60, 25, 125), 'The notes rub, 60% rough')
  assert.is(roughSaid(200, 25, 125), 'The notes rub hard, 200% rough')
})
