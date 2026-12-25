// The page's own sums, with the same numbers as tests/sound.rs where
// the sound does them too.

import test from 'mvt'
import {
  COLUMNS, columnsOf, echoColumns, echoSamples, echoesOf, modelled,
  repeatDb, said, sentSaid, sentShare
} from './script.js'

const near = (a, b, by = 1e-9) => Math.abs(a - b) <= by

test('the echoes are where the plugin puts them', (assert) => {
  const samples = [6000, 8000, 12000, 18000, 24000, 36000, 48000]
  samples.forEach((want, choice) =>
    assert.true(near(echoSamples(choice, 120, 48000), want, 0.01)))
  assert.true(near(echoSamples(6, 20, 48000), 144000, 0.01))
  assert.true(near(repeatDb(45, 1), 0, 1e-4))
  assert.true(near(repeatDb(45, 3), -13.8708, 1e-3))
  const shares = [[3, 4, 0], [7, 4, 0.5], [10, 4, 1], [5, 4, 0.0740741]]
  shares.forEach(([stray, margin, want]) =>
    assert.true(near(sentShare(stray, margin), want, 1e-4)))
})

test('the plugin\'s picture is read column by column', (assert) => {
  const columns = Array.from({ length: COLUMNS }, (_, k) =>
    k === 1 ? [null, -20, 0] : [-12, -6, 6])
  const read = columnsOf({ columns }, 0.5)
  assert.deepEqual(read[0], { usual: -12, now: -6, over: 6, reached: true })
  assert.is(read[1].usual, null)
  assert.true(read[48].reached)
  assert.false(read[49].reached)
})

test('a run of what was sent is echoed once, from its loudest', (assert) => {
  const cells = Array.from({ length: COLUMNS }, (_, k) => ({
    now: k === 11 ? -10 : -14,
    over: [10, 11, 12].includes(k) ? 20 : 0
  }))
  const [run, ...more] = echoesOf(cells, {
    margin: 6, feedback: 50, columns: 18
  })
  assert.is(more.length, 0)
  assert.is(run.at, 11)
  assert.is(run.echoes[0].at, 29)
  assert.true(near(run.echoes[1].level, -10 + repeatDb(50, 2), 1e-9))
  // Round the round.
  assert.is(run.echoes[5].at, (11 + 6 * 18) % COLUMNS)
})

test('what is within its margin is not echoed', (assert) => {
  const cells = [{ now: -6, over: 3 }, { now: -6, over: 0 }]
  assert.is(echoesOf(cells, { margin: 6, feedback: 50, columns: 9 }).length, 0)
})

test('an echo goes as far as its note across the round', (assert) => {
  assert.is(echoColumns(4, 4), 24)
  assert.is(echoColumns(3, 4), 18)
  assert.is(echoColumns(6, 8), 24)
})

test('the bar shown before anything is heard has a fill and an accent', (
  assert
) => {
  const cells = modelled()
  const runs = echoesOf(cells, { margin: 6, feedback: 45, columns: 18 })
  assert.is(runs.length, 2)
  assert.true(cells.every((cell) => cell.over >= 0))
})

test('it says what it is doing', (assert) => {
  assert.is(said(null), 'Nothing heard yet: a bar shown')
  assert.is(said({ stopped: true }), 'The song is stopped')
  assert.is(said({ rounds: 0 }), 'Listening: the first time round')
  assert.is(said({ rounds: 1 }), 'What is usual, heard once')
  assert.is(said({ rounds: 4 }), 'What is usual, heard 4 times')
  assert.is(sentSaid(0), 'Passing dry')
  assert.is(sentSaid(0.5), 'Sending 50%')
})
