// At Odds' page draws from sums the sound is made with. Each is held
// to the same numbers as tests/sound.rs has: change one and change
// the other.

import test from 'mvt'
import {
  examplePartials, heardPartials, outFor, partnerOf, pitchFraction,
  spacedRub
} from './odds.js'

const near = (a, b, by = 1e-6) => Math.abs(a - b) < by

test('a pair rubs as the sound has it', (assert) => {
  const cases = [
    [440, 466.16, 0.999907],
    [440, 660, 0.007536],
    [1000, 1040, 0.995677],
    [200, 212, 0.87463],
    [3000, 3100, 0.954437]
  ]
  cases.forEach(([f1, f2, want]) => {
    assert.truthy(near(spacedRub(f1, f2), want, 1e-5), `${f1} and ${f2}`)
  })
})

test('a rub takes a partial out as the sound has it', (assert) => {
  const cases = [
    [0.1, 0.2, 0.6, 0], [0.4, 0.2, 0.6, 0.5], [0.9, 0.2, 0.6, 1],
    [0.3, 0.3, 0.3, 1]
  ]
  cases.forEach(([rub, from, to, want]) => {
    assert.truthy(near(outFor(rub, from, to), want), `${rub} ${from} ${to}`)
  })
})

test('a pitch and a partner are read as they are sent', (assert) => {
  const pitches = [[40, 0], [80, 1 / 7], [440, 0.4942045], [5120, 1],
    [9000, 1]]
  pitches.forEach(([hz, want]) => {
    assert.truthy(near(pitchFraction(hz), want), `${hz} Hz`)
  })
  assert.is(partnerOf(0), null)
  assert.is(partnerOf(1 / 12), 0)
  assert.is(partnerOf(1), 11)
})

test('a partner is found among those heard', (assert) => {
  const meters = [
    { place: 0.1, pitch: 0.49, size: 0.8, with: 3 / 12 },
    { place: 0.5, pitch: 0, size: 0, with: 0 },
    { place: 0.9, pitch: 0.5, size: 0.8, with: 1 / 12 },
    { place: 0.5, pitch: 0.7, size: 0.5, with: 0 }
  ]
  const heard = heardPartials(meters)
  assert.is(heard.length, 3)
  assert.is(heard[0].partner, 1)
  assert.is(heard[1].partner, 0)
  assert.is(heard[2].partner, null)
  assert.truthy(near(heard[0].across, -0.8))
})

test('with no sound the cluster parts and the rest stay', (assert) => {
  const drawn = examplePartials({ apart: 1, from: 0.15, to: 0.6 })
  assert.truthy(Math.abs(drawn[0].across) < 0.05, 'the fifth below')
  assert.truthy(Math.abs(drawn[4].across) < 0.05, 'the octave above')
  assert.truthy(drawn[1].across < -0.5 && drawn[2].across > 0.5)
  assert.truthy(drawn[3].across < -0.5)
})
