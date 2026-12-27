// The page's own sums, with the same numbers as tests/sound.rs where
// the sound does them too.

import test from 'mvt'
import {
  COLUMNS, columnsOf, modelled, said, standShare, standingSaid, standsOf,
  standsSaid
} from './script.js'

const near = (a, b, by = 1e-9) => Math.abs(a - b) <= by

test('the share played is what the plugin plays', (assert) => {
  const shares = [
    [12, 18, 0], [19.5, 18, 0.5], [21, 18, 1], [18.5, 18, 0.0740741]
  ]
  shares.forEach(([under, missing, want]) =>
    assert.true(near(standShare(under, missing), want, 1e-4)))
})

test('the plugin\'s picture is read column by column', (assert) => {
  const columns = Array.from({ length: COLUMNS }, (_, k) =>
    k === 1 ? [null, -20, null] : [-12, -6, -14])
  const read = columnsOf({ columns }, 0.5)
  assert.deepEqual(read[0], { usual: -12, now: -6, stood: -14, reached: true })
  assert.is(read[1].usual, null)
  assert.is(read[1].stood, null)
  assert.true(read[48].reached)
  assert.false(read[49].reached)
})

test('columns stood in for side by side are one stand-in', (assert) => {
  const cells = Array.from({ length: COLUMNS }, (_, k) => ({
    stood: [10, 11, 12].includes(k) ? -20 + k : k === 40 ? -30 : null
  }))
  const runs = standsOf(cells)
  assert.is(runs.length, 2)
  assert.deepEqual(runs[0], { from: 10, until: 12, level: -8 })
  assert.deepEqual(runs[1], { from: 40, until: 40, level: -30 })
})

test('the bar shown before anything is heard has one hit stood in for', (
  assert
) => {
  const cells = modelled()
  const runs = standsOf(cells)
  assert.is(runs.length, 1)
  // At the fourth beat, where the backbeat was left out.
  assert.is(runs[0].from, COLUMNS * 3 / 4)
  assert.true(near(runs[0].level, -14, 1e-9))
  assert.true(cells.every(({ now, usual }) => now <= usual))
})

test('it says what it is doing', (assert) => {
  assert.is(said(null), 'Nothing heard yet: a bar shown')
  assert.is(said({ stopped: true }), 'The song is stopped')
  assert.is(said({ rounds: 0 }), 'Listening: the first time round')
  assert.is(said({ rounds: 1 }), 'What is usual, heard once')
  assert.is(said({ rounds: 4 }), 'What is usual, heard 4 times')
  assert.is(standingSaid(0), 'Playing as it was')
  assert.is(standingSaid(0.5), 'Standing in')
  assert.is(standsSaid([]), 'Nothing left out this time round')
  assert.is(standsSaid([{}, {}]), 'Stood in 2 times this time round')
})
