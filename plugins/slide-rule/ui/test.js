// Slide Rule's page works the circuit and its cores out to draw them.
// Both are held here to the sound's own figures (src/values.rs and
// kit/dsp/src/metal.rs): change one and change the other.

import test from 'mvt'
import {
  NOTCHES, acrossOf, curveOf, fullSays, hardOf, hzAt, loopOf, partsOf
} from './wires.js'

const near = (a, b, by) => Math.abs(a - b) < by

test('the picture is the circuit the sound goes through', (assert) => {
  const cases = [
    [{ low: 12, high: 0 }, [12.1207, 4.7946, 0.0443, 0.0036]],
    [{ low: 5, lowAt: 1, high: 0 }, [5.2897, 4.6037, 0.2650, 0.0212]],
    [{ low: -9, high: 0 }, [-9.3508, -7.2025, -0.2115, -0.0167]],
    [{ low: 0, high: 12, highAt: 2 }, [0.0836, 0.1107, 4.1382, 11.9355]],
    [{ low: 0, high: 1, core: 1 }, [0.1807, 0.8230, 1.3224, 1.2809]],
    [{ low: 0, high: -16 }, [-0.0696, -0.1291, -6.2576, -16.4417]],
    [{ low: -6, high: -11, core: 2 }, [-6.1792, -4.9493, -5.3193, -11.0988]],
    [{ low: 8, lowAt: 1, high: 7, highAt: 3, core: 1 },
      [8.4453, 6.9863, 2.1745, 6.5631]]
  ]
  cases.forEach(([slides, want]) =>
    curveOf(slides, [30, 200, 3000, 11000]).forEach((db, n) => assert.true(
      near(db, want[n], 0.001), `${JSON.stringify(slides)}: ${db}`)))
})

test('a core\'s loop is the one the sound\'s own goes round', (assert) => {
  const cases = [
    [0, [0.21069, 0.53090, -0.21069, -0.53090]],
    [1, [0.22443, 0.57844, -0.22443, -0.57844]],
    [2, [0.13948, 1.06262, -0.13948, -1.06262]]
  ]
  cases.forEach(([core, want]) => {
    const round = loopOf(core, 0.6)
    want.forEach((took, n) => assert.true(
      near(round[4 + n * 16][0], took, 1e-4), `${round[4 + n * 16][0]}`))
  })
})

test('with both slides in the middle nothing is done to any pitch', (assert) => {
  curveOf({ low: 0, high: 0 }, [20, 1000, 20000]).forEach((db) =>
    assert.true(near(db, 0, 1e-9)))
})

test('a slide stops every two decibels from its top to its foot', (assert) => {
  assert.is(NOTCHES.length, 15)
  assert.is(NOTCHES[0], 12)
  assert.is(NOTCHES[6], 0)
  assert.is(NOTCHES.at(-1), -16)
})

test('a fuller core is harder to magnetise, and an empty one is not', (assert) => {
  assert.is(hardOf(1, 0), 1)
  assert.true(near(hardOf(1, 0.05), 1, 0.05))
  assert.true(hardOf(1, 0.7) > 2)
  // Steel lets go of its regions first, and is easier for it.
  assert.true(hardOf(2, 0.1) < 0.75)
})

test('each move is a part in the way and its answer to ground', (assert) => {
  const cases = [
    [{ low: 0, high: 0 }, [[null, null], [null, null]]],
    [{ low: 4, high: -4 },
      [[{ full: 0 }, { cap: true }], [{ full: 1 }, { cap: true }]]],
    [{ low: -4, high: 4 }, [[{ cap: true }, { full: 0 }],
      [{ full: 1, cap: true }, { full: 2, cap: true }]]]
  ]
  cases.forEach(([slides, want]) =>
    assert.is(JSON.stringify(partsOf(slides)), JSON.stringify(want)))
})

test('places and fillings are said as they are', (assert) => {
  assert.true(near(hzAt(acrossOf(440)), 440, 1e-9))
  const cases = [
    [0, 'at rest'], [0.034, '3.4% full'], [0.42, '42% full'], [1, 'full']
  ]
  cases.forEach(([full, said]) => assert.is(fullSays(full), said))
})
