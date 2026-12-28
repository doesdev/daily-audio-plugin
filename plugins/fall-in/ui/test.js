// Fall In's page works out each overtone's path as the sound does
// (src/law.rs, and the test of the same numbers in tests/sound.rs):
// change one and change the other.

import test from 'mvt'
import {
  PARTIALS, caughtAt, harmonic, heardOff, isNote, overtones, ownRatios, path,
  pullAt, ratios, settleFor
} from './ladder.js'

const near = (a, b, by = 1e-5) => Math.abs(a - b) < by
const [BAR, BOWL, DRUM, WIRE] = [0, 1, 2, 3]

test('the bodies are the sound\'s', (assert) => {
  assert.true(near(ratios(BOWL)[1], 2.828427))
  assert.true(near(ratios(BOWL)[2], 5.423261))
  assert.true(near(ratios(BAR)[1], 2.756536))
  assert.true(near(ratios(BAR)[5], 18.63789, 1e-4))
  assert.is(ratios(DRUM)[3], 2.296)
  assert.true(near(ratios(WIRE)[3], 4.550372))
  assert.is(ratios(WIRE).length, 12)
})

test('an overtone is pulled to the harmonic nearest it', (assert) => {
  assert.is(harmonic(0.4), 1)
  assert.is(harmonic(5.42), 5)
  assert.is(harmonic(2.83), 3)
})

test('one too far off for the pull beats as Adler\'s rule says', (assert) => {
  const cases = [
    [0.42, 0.2, -0.369324], [-0.42, 0.2, 0.369324], [0.17, 0.2, 0],
    [0.3, 0, -0.3]
  ]
  cases.forEach(([off, pull, heard]) =>
    assert.true(near(heardOff(off, pull), heard, 1e-6)))
})

test('the nearer it starts, the sooner it is caught', (assert) => {
  assert.is(caughtAt(0.42, 0.2, 1), null)
  assert.true(near(caughtAt(-0.1, 0.4, 2), 0.5, 1e-12))
  assert.true(caughtAt(0.1, 0.5, 2) < caughtAt(0.3, 0.5, 2))
})

test('a harder strike takes longer to be pulled in full', (assert) => {
  assert.is(settleFor(1, 0, 1), 1)
  assert.is(settleFor(1, 1, 1), 4)
  assert.true(near(settleFor(2, 0.5, 0.5), 2.75, 1e-12))
  assert.is(pullAt(0.4, 2, 1), 0.2)
  assert.is(pullAt(0.4, 2, 5), 0.4)
  assert.is(pullAt(0.4, 0, 0), 0.4)
})

test('a path runs from the body\'s pitch to its rung', (assert) => {
  const at = { body: BOWL, pull: 0.5, settle: 2 }
  const second = overtones(at)[1]
  assert.is(second.rung, 3)
  const run = path(second, at, 3)
  assert.true(near(run[0][1], second.ratio, 1e-12))
  assert.is(run.at(-1)[1], 3)
  // The fundamental is its own rung from the start.
  assert.is(overtones(at)[0].caught, 0)
})

test('a sound\'s overtones are those the sound strikes', (assert) => {
  // The same numbers are in tests/sound.rs.
  const modes = Array.from({ length: 14 }, (_, k) => [3.5 - 0.25 * k, 1, 1])
  assert.deepEqual(ownRatios(modes),
    Array.from({ length: PARTIALS }, (_, k) => 0.75 + 0.25 * k))
  const own = overtones({ body: BOWL, own: [[2.3, 1, 1], [1, 1, 1]], pull: 1 })
  assert.deepEqual(own.map(({ rung }) => rung), [1, 2])
  assert.true(isNote(1.004) && !isNote(1.1))
})
