// The page's own sums, with the same numbers as tests/sound.rs where
// the sound does them too.

import test from 'mvt'
import {
  COLUMNS, columnsOf, gainDb, hitsOf, modelled, movedSaid, said, slipSaid
} from './round.js'

const near = (a, b, by = 1e-9) => Math.abs(a - b) <= by
const asked = { tame: 0.8, lift: 0.5, range: 12, newHits: 0.25 }

test('the gain is what the plugin does', (assert) => {
  const cases = [
    [6, 6, -4.8], [-6, -6, 3], [6, 10.5, -3], [10.5, 10.5, -5.25],
    [30, 30, -6], [-30, -30, 0], [-8, -8, 4], [0, 0, 0]
  ]
  cases.forEach(([off, furthest, want]) =>
    assert.true(near(gainDb(off, furthest, asked), want, 1e-4)))
})

test('the plugin\'s picture is read column by column', (assert) => {
  const columns = Array.from({ length: COLUMNS }, (_, k) =>
    k === 1 ? [null, -20, 0] : [-12, -6, -4.8])
  const read = columnsOf({ columns }, 0.5)
  assert.deepEqual(read[0], { usual: -12, now: -6, moved: -4.8, reached: true })
  assert.is(read[1].usual, null)
  assert.true(read[48].reached)
  assert.false(read[49].reached)
})

test('the bar shown at rest has one of each kind of hit in it', (assert) => {
  const bar = modelled(asked)
  assert.is(bar.length, COLUMNS)
  assert.true(bar.some(({ moved }) => moved < -3), 'one is brought down')
  assert.true(bar.some(({ moved }) => moved > 2), 'one is lifted')
  const alone = modelled({ ...asked, newHits: 0 })
  // The stranger, on the column of the sixteenth's half past thirteen.
  assert.is(alone[81].moved, 0)
  assert.true(alone[81].now > alone[81].usual + 10)
  const still = modelled({ ...asked, tame: 0, lift: 0 })
  assert.true(still.every(({ moved }) => near(moved, 0)))
})

test('what it is doing is said in words', (assert) => {
  const known = { rounds: 4, stopped: false, columns: [[-12, -12, 0]] }
  const cases = [
    [null, false, 'Nothing heard yet: a bar shown'],
    [{ ...known, stopped: true }, false, 'The song is stopped'],
    [{ ...known, rounds: 0, waiting: true }, true,
      'Kept for another Round: waiting'],
    [{ ...known, rounds: 0 }, true, 'Listening: the first time round'],
    [known, false, 'What is usual, heard 4 times'],
    [{ ...known, rounds: 1 }, false, 'What is usual, heard once'],
    [known, true, 'Kept: learning no more']
  ]
  cases.forEach(([told, kept, want]) => assert.is(said(told, kept), want))
  assert.is(movedSaid(-4.25), 'Down 4.3 dB')
  assert.is(movedSaid(2), 'Up 2.0 dB')
  assert.is(movedSaid(0.04), 'As usual')
})

test('how early or late the last hit came is said in words', (assert) => {
  const told = { hits: [[0.5, 9.5], [0, -4], [0.75, null], [0.9, 1]] }
  const hits = (place) => hitsOf(told, place)
  assert.deepEqual(hits(0.6).map(({ at, reached }) => [at, reached]),
    [[0, true], [0.5, true], [0.9, false]])
  assert.is(slipSaid(hits(0.1)), '4 ms early')
  assert.is(slipSaid(hits(0.6)), '10 ms late')
  assert.is(slipSaid(hits(0.95)), null)
  // One from before there was any such thing to tell.
  assert.is(slipSaid(hitsOf({}, 1)), null)
  assert.is(movedSaid(-4.25, '10 ms late'), 'Down 4.3 dB, 10 ms late')
  assert.is(movedSaid(0, '10 ms late'), '10 ms late')
})
