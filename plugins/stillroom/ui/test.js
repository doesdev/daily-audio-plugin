// Stillroom's page works out how still the note is and how long the
// room is, to draw them. Each is held to the same numbers as the
// sound (tests/sound.rs): change one and change the other.

import test from 'mvt'
import {
  decayAt, hzOfNote, modelPhrase, noteFraction, roomFraction
} from './still.js'
import { stillness } from '../../../kit/ui/kit.js'

const RATE = 48000
const near = (a, b, by) => Math.abs(a - b) < by

test('the decay runs from moving to held evenly in a log', (assert) => {
  const cases = [
    [0.8, 12, 0, 0.8],
    [0.8, 12, 1, 12],
    [1, 16, 0.5, 4],
    [2, 0.5, 1, 0.5],
    [0.8, 12, -1, 0.8],
    [0.8, 12, 2, 12]
  ]
  cases.forEach(([moving, held, still, want]) => {
    const got = decayAt(moving, held, still)
    assert.true(near(got / want, 1, 1e-5), `${moving} ${held} ${still}: ${got}`)
  })
})

test('the meters scales are an octave and a ratio apart', (assert) => {
  const notes = [[100, 0], [1200, 1], [346.41, 0.5], [30, 0]]
  notes.forEach(([hz, want]) => {
    assert.true(near(noteFraction(hz), want, 1e-3), `${hz} Hz`)
  })
  assert.true(near(hzOfNote(noteFraction(440)), 440, 1e-6))
  const rooms = [[0.2, 0], [60, 1], [3.4641, 0.5], [100, 1]]
  rooms.forEach(([s, want]) => {
    assert.true(near(roomFraction(s), want, 1e-3), `${s} s`)
  })
})

// Readings of `hz` for `secs`, a sample at a time as the sound does.
const hold = (model, hz, secs) => {
  let still = 0
  for (let i = 0; i < Math.round(secs * RATE); i++) {
    still = model.next(hz, 1 / RATE)
  }
  return still
}

test('a note held for settle is still and a new one lets it go',
  (assert) => {
    const s = stillness({ settle: 500, letGo: 100, steady: 50, rests: 0 })
    const half = hold(s, 220, 0.25)
    assert.true(near(half, 0.5, 0.02), `half way: ${half}`)
    const full = hold(s, 221, 0.3)
    assert.true(full > 0.999, `past settle: ${full}`)
    const gone = hold(s, 247, 0.1)
    assert.true(gone < 0.25, `a new note: ${gone}`)
  })

test('a rest keeps, grows or shortens the room as asked', (assert) => {
  const cases = [[0, 0.5, 0.5], [1, 0.5, 1], [2, 0, 0.05]]
  cases.forEach(([rests, low, high]) => {
    const s = stillness({ settle: 1000, letGo: 100, steady: 50, rests })
    hold(s, 220, 0.5)
    const after = hold(s, null, 0.6)
    assert.true(after >= low - 0.02 && after <= high + 0.02,
      `${rests}: ${after}`)
  })
})

test('the phrase drawn at rest keeps the run short and grows the held note',
  (assert) => {
    const settings = {
      moving: 0.8, held: 12, settle: 700, letGo: 120, steady: 60, rests: 0
    }
    const phrase = modelPhrase(settings, stillness)
    const at = (t) => phrase[Math.round(t / 0.01)]
    assert.true(at(0.9).decay < 1.2, `in the run: ${at(0.9).decay}`)
    assert.true(at(3.4).decay > 11.9, `held: ${at(3.4).decay}`)
    assert.true(near(at(3.9).decay, at(3.4).decay, 1e-9), 'kept in the rest')
  })
