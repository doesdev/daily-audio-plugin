// Switchgear's page works out the shape one strike draws and what the
// meter reads, to draw them. Each is held to the same numbers as the
// sound (tests/sound.rs): change one and change the other.

import test from 'mvt'
import {
  MOST_LEAN, PUSH_MS, TICK_MS, inrushFraction, lately, strike
} from './core.js'

const near = (a, b, by = 1e-5) => Math.abs(a - b) < by

const peakOf = (points) => points.reduce(
  (most, [, reading]) => (reading > most ? reading : most), 0)

const at = (points, ms) => points.reduce((best, point) =>
  Math.abs(point[0] - ms) < Math.abs(best[0] - ms) ? point : best)

test('the model peaks where the sound\'s meter peaks', (assert) => {
  // tests/sound.rs pins the meter for one standard hit at Inrush all
  // the way: 0.261596650, and half of it at half the Inrush. The model
  // is calibrated to those, and held to them here within one part in
  // two hundred, and to its own exact numbers besides.
  const full = peakOf(strike({ inrush: 100, settle: 400 }))
  assert.true(near(full, 0.261_596_650, 0.003), `${full}`)
  assert.true(near(full, 0.260_650, 1e-6), `${full}`)
  const half = peakOf(strike({ inrush: 50, settle: 400 }))
  assert.true(near(half, 0.130_798_325, 0.002), `${half}`)
  assert.true(near(half * 2, full, 1e-9), `${half}`)
})

test('the model holds to the meter across the whole of Settle',
  (assert) => {
    // The meter's peak at each end and through the middle of the range,
    // measured the way tests/sound.rs measures it. The model is an
    // approximation of the sound, held here to within one part in
    // twenty; the calibration itself is pinned above.
    const cases = [
      [20, 0.105_577],
      [100, 0.203_081],
      [1000, 0.283_033],
      [4000, 0.298_582]
    ]
    cases.forEach(([settle, measured]) => {
      const model = peakOf(strike({ inrush: 100, settle }))
      const err = Math.abs(model - measured) / measured
      assert.true(err < 0.05, `settle ${settle}: ${model} vs ${measured}`)
    })
  })

test('the reading relaxes to a thousandth of itself over Settle',
  (assert) => {
    const points = strike({ inrush: 100, settle: 400 })
    assert.is(points[0][0], 0)
    assert.is(points[0][1], 0)
    const end = at(points, PUSH_MS)[1]
    const last = points[points.length - 1]
    assert.true(near(last[0], 400, 1e-9), `${last[0]}`)
    // Past the push it is pure relaxation: exact, and held exactly.
    const want = end * Math.exp(-Math.log(1000) * (400 - PUSH_MS) / 400)
    assert.true(near(last[1], want, 1e-9), `${last[1]}`)
    // Which is well relaxed by the end of the window: the sound has it
    // at a thousandth over the whole Settle.
    assert.true(last[1] < end / 500, `${last[1]} ${end}`)
  })

test('the meter reads a lean over the furthest a core can lean',
  (assert) => {
    // The reading tests/sound.rs pins, as a lean: 0.261596650 of the
    // furthest is that lean on the core's own scale.
    const cases = [
      [0, 0],
      [MOST_LEAN, 1],
      [0.392_394_975, 0.261_596_650],
      [-1, 0],
      [3, 1]
    ]
    cases.forEach(([lean, want]) => {
      assert.true(near(inrushFraction(lean), want, 1e-6), `${lean}`)
    })
  })
test('the lean really held is drawn on the strike\'s own scale of time',
  (assert) => {
    // Four seconds of readings, one a tick, and a window of 400 ms:
    // only the last 400 ms are shown, a tick apart, the newest at the
    // window's right.
    const readings = Array.from({ length: 120 }, (_, i) => i / 120)
    const shown = lately(readings, 400)
    assert.is(shown.length, Math.floor(400 / TICK_MS) + 1)
    const last = shown[shown.length - 1]
    assert.is(last[0], 400)
    assert.is(last[1], readings[119])
    assert.is(shown[shown.length - 2][0], 400 - TICK_MS)
    assert.true(shown[0][0] >= 0, `${shown[0][0]}`)
    // A window longer than what is kept shows all that is kept, and
    // one reading alone is the dot at Now.
    assert.is(lately(readings, 100000).length, 120)
    assert.deepEqual(lately([0.5], 400), [[400, 0.5]])
    assert.deepEqual(lately([], 400), [])
  })
