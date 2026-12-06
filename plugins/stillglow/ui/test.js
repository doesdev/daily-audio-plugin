// Stillglow's page works out the push, the lean and the harmonics a
// stillness gives, to draw them. Each is held to the same numbers as
// the sound (tests/sound.rs): change one and change the other.

import test from 'mvt'
import {
  ladder, leanAt, madeUp, modelPhrase, noteFraction, pushAt, slopeAt
} from './glow.js'
import { stillness, tubeCurve } from '../../../kit/ui/kit.js'

const near = (a, b, by) => Math.abs(a - b) < by

test('the push and the lean run from moving to held in a straight line',
  (assert) => {
    const pushes = [
      [0, 12, 0, 0],
      [0, 12, 1, 12],
      [-6, 18, 0.25, 0],
      [6, -6, 0.5, 0],
      [0, 12, -1, 0],
      [0, 12, 2, 12]
    ]
    pushes.forEach(([moving, held, still, want]) => {
      const got = pushAt(moving, held, still)
      assert.true(near(got, want, 1e-6), `${moving} ${held} ${still}: ${got}`)
    })
    const leans = [[50, 0, 0], [50, 1, 0.5], [-100, 0.5, -0.5], [100, 3, 1]]
    leans.forEach(([lean, still, want]) => {
      assert.true(near(leanAt(lean, still), want, 1e-6), `${lean} ${still}`)
    })
  })

test('the note meter is evenly in octaves', (assert) => {
  const notes = [[100, 0], [1200, 1], [346.41, 0.5], [30, 0]]
  notes.forEach(([hz, want]) => {
    assert.true(near(noteFraction(hz), want, 1e-3), `${hz} Hz`)
  })
})

test('a quiet sound is made up to what the valve alone gives it',
  (assert) => {
    assert.true(near(slopeAt(tubeCurve, 0, 0, 2), 1, 1e-3))
    assert.true(slopeAt(tubeCurve, 0.5, 0, 2) < 0.85)
    assert.true(near(madeUp(tubeCurve, 12, 0, 0, 0, 2),
      Math.pow(10, 12 / 20), 1e-3))
    const want = slopeAt(tubeCurve, 0.7, 0, 2) / slopeAt(tubeCurve, 0.2, 0, 2)
    assert.true(near(madeUp(tubeCurve, 0, 0.2, 0.5, 0, 2), want, 1e-4))
  })

test('the harmonics turn from odd to even as it leans', (assert) => {
  const cases = [
    [[0.25, 12, 0, 0.5, 0, 2], [-15.507, -28.817, -34.831, -79.681]],
    [[0.25, 6, 0.2, 0.3, 0.4, 0], [-18.950, -37.726, -47.752, -85.474]]
  ]
  cases.forEach(([args, want]) => {
    const got = ladder(tubeCurve, ...args)
    want.forEach((w, k) => {
      assert.true(near(got[k], w, 0.05), `rung ${k + 2}: ${got[k]}`)
    })
  })
  const straight = ladder(tubeCurve, 0.25, 12, 0, 0, 0, 2)
  ;[0, 2, 4, 6].forEach((k) => assert.true(straight[k] < -100))
  assert.true(straight[1] > -30)
})

test('the phrase at rest glows on the held note and not on the run',
  (assert) => {
    const settings = { settle: 600, letGo: 120, steady: 60, rests: 0 }
    const phrase = modelPhrase(settings, stillness)
    const at = (t) => phrase.find((p) => p.t >= t).still
    assert.true(at(0.9) < 0.3, `the run: ${at(0.9)}`)
    assert.true(at(3) > 0.95, `held: ${at(3)}`)
  })
