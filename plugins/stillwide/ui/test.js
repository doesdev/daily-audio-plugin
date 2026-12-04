// Stillwide's page works out how wide a stillness makes it, to draw
// it. Each is held to the same numbers as the sound (tests/sound.rs):
// change one and change the other.

import test from 'mvt'
import { hzOfNote, modelPhrase, noteFraction, widthAt } from './wide.js'
import { stillness } from '../../../kit/ui/kit.js'

const near = (a, b, by) => Math.abs(a - b) < by

test('the width runs from moving to held in a straight line', (assert) => {
  const cases = [
    [0, 0.7, 0, 0],
    [0, 0.7, 1, 0.7],
    [0.2, 0.6, 0.5, 0.4],
    [0.8, 0.1, 1, 0.1],
    [0.3, 0.9, -1, 0.3],
    [0.3, 0.9, 2, 0.9]
  ]
  cases.forEach(([moving, held, still, want]) => {
    const got = widthAt(moving, held, still)
    assert.true(near(got, want, 1e-6), `${moving} ${held} ${still}: ${got}`)
  })
})

test('the note meter is evenly in octaves', (assert) => {
  const notes = [[100, 0], [1200, 1], [346.41, 0.5], [30, 0]]
  notes.forEach(([hz, want]) => {
    assert.true(near(noteFraction(hz), want, 1e-3), `${hz} Hz`)
  })
  assert.true(near(hzOfNote(noteFraction(440)), 440, 1e-6))
})

test('the phrase drawn at rest keeps the run narrow and opens the held note',
  (assert) => {
    const settings = {
      moving: 0, held: 70, settle: 700, letGo: 120, steady: 60, rests: 0
    }
    const phrase = modelPhrase(settings, stillness)
    const at = (t) => phrase[Math.round(t / 0.01)]
    assert.true(at(0.9).width < 15, `in the run: ${at(0.9).width}`)
    assert.true(at(3.4).width > 69.9, `held: ${at(3.4).width}`)
    assert.true(near(at(3.9).width, at(3.4).width, 1e-9), 'kept in the rest')
  })
