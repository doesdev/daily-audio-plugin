// What Kit Sides' picture says of each half going out.

import test from 'mvt'
import { changed, heldBy, outSaid, said } from './halves.js'

const REST = {
  balance: 0,
  listen: 0,
  sides_from: 0,
  sides_taken: 100,
  sides_makeup: 0,
  output: 0,
  bypass: 0
}

test('a half is told going out only where a setting changes it', (assert) => {
  const cases = [
    // what is set, the middle, the sides
    [{}, false, false],
    [{ balance: -30 }, false, true],
    [{ balance: 30 }, true, false],
    [{ listen: 1 }, false, true],
    [{ listen: 2 }, true, false],
    [{ sides_from: 120 }, false, true],
    // What is taken from the sides goes into the middle, where any is.
    [{ sides_from: 120, sides_makeup: 100 }, true, true],
    [{ sides_makeup: 100 }, false, false],
    // With none of it taken there is no guard.
    [{ sides_from: 120, sides_taken: 0, sides_makeup: 100 }, false, false],
    [{ output: 3 }, true, true],
    [{ output: -3 }, true, true],
    [{ output: -3, sides_from: 120, balance: 30, bypass: 1 }, false, false]
  ]
  cases.forEach(([set, mid, side]) => assert.deepEqual(
    changed({ ...REST, ...set }), { mid, side }, JSON.stringify(set)))
})

test('it says how loud a half goes out, or that it is not heard', (assert) => {
  const cases = [
    // came in, goes out, said
    [0.55, 0.25, '-45 dB going out'],
    [0.55, 0.65, '-21 dB going out'],
    [0.55, 0, 'not heard'],
    // Nothing came in, so there is nothing to say of it.
    [0, 0, '']
  ]
  cases.forEach(([came, goes, want]) =>
    assert.is(outSaid(came, goes), want))
  assert.is(said(0.55), '-27 dB')
  // Over full scale it says by how much, to a tenth.
  assert.is(said(1), '0 dB')
  assert.is(said(1 + 3.2 / 60), '+3.2 dB')
  assert.is(said(0), 'silent')
})

test('a bar is purple while what shapes it is held', (assert) => {
  const cases = [
    // held, the middle, the sides
    [null, false, false],
    ['balance', true, true],
    ['listen', true, true],
    ['output', true, true],
    ['sides_from', false, true],
    ['sides_slope', false, true],
    ['sides_taken', false, true],
    ['sides_makeup', true, false]
  ]
  cases.forEach(([key, mid, side]) =>
    assert.deepEqual(heldBy(key), { mid, side }, String(key)))
})
