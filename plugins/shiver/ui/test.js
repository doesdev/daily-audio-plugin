// Shiver's page works out where the wires ring, what the loop gives
// back and how long a ring lasts, to draw them. Each is held to the
// same numbers as the sound (tests/sound.rs): change one and change
// the other.

import test from 'mvt'
import { fallen, loopGain, modeHz, ringsFor, said } from './grid.js'

const near = (a, b, by = 1e-6) => Math.abs(a - b) < by

test('the wires pitches and the loops gain are what the sound has',
  (assert) => {
    const pitches = [
      [2800, 0.3, 0, 0, 2800],
      [2800, 0.3, 1, 0, 2900.8],
      [1000, 1, 1, 2, 6052.48],
      [500, 0, 0, 1, 1378]
    ]
    pitches.forEach(([pitch, spread, side, mode, want]) => {
      const got = modeHz(pitch, spread, side, mode)
      assert.true(near(got, want, 1e-2), `${pitch} ${side} ${mode}: ${got}`)
    })
    const gains = [[0.5, 0.4, 0.5], [1, 1, 2.5], [0, 1, 0], [0.8, 0.5, 1]]
    gains.forEach(([shake, ping, want]) => {
      const got = loopGain(shake, ping)
      assert.true(near(got, want), `${shake} ${ping}: ${got}`)
    })
    assert.true(near(ringsFor(0.4, 0.5), 0.8))
    assert.true(near(ringsFor(1, 0), 1))
    assert.is(ringsFor(0.2, 1), Infinity)
  })

test('a ring falls sixty dB in as long as it lasts, or not at all',
  (assert) => {
    assert.true(near(fallen(0.4, 0.5, 0.8), -60))
    assert.true(near(fallen(1, 0, 0.5), -30))
    assert.is(fallen(0.2, 2.5, 3), 0)
  })

test('the header says how long a hit rings, or that it howls',
  (assert) => {
    assert.is(said(0.4, 0.5), 'A hit rings for 800 ms')
    assert.is(said(1, 0.5), 'A hit rings for 2.0 s')
    assert.is(said(0.4, 1.2), 'The loop holds the ring up: it howls')
  })
