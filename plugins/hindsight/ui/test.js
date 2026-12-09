// Hindsight's page reads the lag and the squeeze by the sums the
// sound tells them by, held to it by the same numbers in
// tests/sound.rs (`the_lag_and_the_squeeze_are_told_to_the_page_as_it_
// reads_them`): change one and change the other.

import test from 'mvt'
import {
  READS_AS_STRIKES, givenDb, lagRead, moreRead, saidOf, shown, timing
} from './seen.js'

const near = (a, b, by) => Math.abs(a - b) < by

test('the lag is read as the sound tells it', (assert) => {
  assert.is(lagRead(0.5), 0)
  assert.is(lagRead(0.5 + 37 / 2048), 37)
  assert.is(lagRead(0.5 - 11 / 2048), -11)
})

test('the squeeze is read as the sound tells it', (assert) => {
  assert.true(near(moreRead(0.5), 0, 1e-9))
  assert.true(near(moreRead(0.5 + 2.6 / 48), 2.6, 1e-9))
  assert.true(near(moreRead(0.5 - 3 / 48), -3, 1e-9))
})

test('a bus that strikes is told from one that holds as the sound tells', (
  assert
) => {
  assert.is(READS_AS_STRIKES, 0.02)
  const of = { playing: true, sent: 0.8, there: 0.9, lag: 0.5 }
  const holds = { sent: 0.8, reads: 0.004 }
  const hits = saidOf(0, {
    ...of, reads: 0.06, more: 0.5 + 2.6 / 48, beside: holds
  })
  assert.is(hits.reads, 'strikes, in time')
  assert.is(hits.note,
    'the chain takes 2.6 dB more off its hits than off the rest')
  const bass = saidOf(1, { ...of, reads: 0.004, more: 0.5 + 2.6 / 48 })
  assert.is(bass.reads, 'holds, in time')
  assert.is(bass.note, "dips 2.6 dB under each of key 1's hits")
})

test('what a chain takes off hits is not said with no bus that holds', (
  assert
) => {
  const of = { playing: true, sent: 0.8, there: 0.9, lag: 0.5, reads: 0.2 }
  const alone = saidOf(0, { ...of, more: 0.52, beside: { sent: 0 } })
  assert.is(alone.note, 'what the chain takes shows beside a bus that holds')
  const both = saidOf(0, {
    ...of, more: 0.52, beside: { sent: 0.8, reads: 0.3 }
  })
  assert.is(both.note, alone.note)
})

test('a bus that is late or ahead says so, and is not made up for if late', (
  assert
) => {
  assert.is(timing(-11), '11 samples behind the mix, not made up for')
  assert.is(timing(1), '1 sample ahead of the mix, kept back')
})

test('an empty side input says it is empty, and nothing playing is shown', (
  assert
) => {
  const empty = saidOf(1, { playing: true, sent: 0 })
  assert.is(empty.empty, 'Nothing is on the second side input.')
  const resting = saidOf(0, { playing: false })
  assert.is(resting.reads, 'shown: nothing is playing')
})

test('back gives a bus what the chain took, and no more than 12 dB', (
  assert
) => {
  assert.true(near(givenDb(-3, -6, 0, 0), -6, 1e-9))
  assert.true(near(givenDb(-3, -6, 1, 0), -3, 1e-9))
  assert.true(near(givenDb(-3, -6, 0.5, -1), -5.5, 1e-9))
  assert.true(near(givenDb(0, -20, 1.5, 0), -8, 1e-9))
})

test('what is shown strikes on the first lane and holds on the second', (
  assert
) => {
  const first = shown(0)
  const second = shown(1)
  assert.is(first.length, 120)
  assert.is(first.filter((m) => m.struck).length, 20)
  assert.is(second.filter((m) => m.struck).length, 0)
  assert.true(first.every((m) => m.found < m.sent))
})
