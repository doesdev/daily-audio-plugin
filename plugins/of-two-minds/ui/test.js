// The page's own sums, with the same numbers as tests/sound.rs, where
// the plugin works the crowds on as well.

import test from 'mvt'
import { ahead, agreed, fromPlaces, place, said, start, step } from './minds.js'

const near = (a, b, by = 1e-9) => Math.abs(a - b) <= by
const RULE = { pull: 0.8, across: 0.5, lag: 87 }

test('the crowds go where the plugin takes them', (assert) => {
  const at = [...Array(37)].reduce((now) => step(now, RULE), start(5))
  const [left, right] = agreed(at)
  assert.true(near(left, 0.5923356001316252))
  assert.true(near(right, 0.9085449720665177))
  assert.true(near(place(at[0][0]), 0.04715555177128117))
  assert.true(near(place(at[1][2]), 0.03098865727528244))
})

test('what lies ahead is the same steps taken', (assert) => {
  const from = start(4)
  const coming = ahead(from, RULE, 3)
  const third = step(step(step(from, RULE), RULE), RULE)
  assert.is(coming.length, 3)
  assert.true(near(coming[2][0], agreed(third)[0]))
})

test('the meters are made phases again where the plugin left them', (assert) => {
  const places = [0.5, 0.75, 0.25, 0.5, 0.5, 0.5, 0.5, 0, 0.5, 0.5, 0.5, 0.5]
  const [left, right] = fromPlaces(places, 3)
  assert.is(left.length, 3)
  assert.true(near(left[1], Math.PI / 2))
  assert.true(near(right[1], -Math.PI))
})

test('it says which side agrees', (assert) => {
  assert.is(said([1, 0.3]), 'The left claps as one; the right is of many minds')
  assert.is(said([0.99, 0.99]), 'Both sides clap as one')
  assert.is(said([0.4, 0.3]), 'Neither side agrees')
})
