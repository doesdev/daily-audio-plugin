// Seating Plan's page draws from sums the sound is made with. Each is
// held to the same numbers as tests/sound.rs has: change one and
// change the other.

import test from 'mvt'
import {
  FROM_THE_MIDDLE, HIGH_TO_LOW, LOW_TO_HIGH, exampleSeats, heardSeats, hzOf,
  nameOf, pitchFraction, seatOf
} from './plan.js'

const near = (a, b, by = 1e-6) => Math.abs(a - b) < by

test('a seat is where the sound puts it', (assert) => {
  const cases = [
    [0, 1, LOW_TO_HIGH, 0],
    [0, 2, LOW_TO_HIGH, -1],
    [1, 2, LOW_TO_HIGH, 1],
    [1, 3, LOW_TO_HIGH, 0],
    [1, 5, LOW_TO_HIGH, -0.5],
    [0, 2, HIGH_TO_LOW, 1],
    [3, 4, HIGH_TO_LOW, -1],
    [0, 3, FROM_THE_MIDDLE, 0],
    [1, 3, FROM_THE_MIDDLE, -1],
    [2, 3, FROM_THE_MIDDLE, 1],
    [1, 5, FROM_THE_MIDDLE, -0.5],
    [4, 5, FROM_THE_MIDDLE, 1],
    [3, 4, FROM_THE_MIDDLE, -1]
  ]
  cases.forEach(([rank, count, order, want]) => {
    const got = seatOf(rank, count, order)
    assert.true(near(got, want), `${rank} of ${count}, ${order}: ${got}`)
  })
})

test('a pitch is read as the sound sends it', (assert) => {
  const cases = [[40, 0], [80, 1 / 7], [5120, 1], [20, 0], [640, 4 / 7]]
  cases.forEach(([hz, want]) =>
    assert.true(near(pitchFraction(hz), want), `${hz} Hz`))
  assert.true(near(hzOf(pitchFraction(440)), 440, 1e-6))
})

test('a pitch is named by its nearest note', (assert) => {
  assert.is(nameOf(440), 'A4')
  assert.is(nameOf(261.63), 'C4')
  assert.is(nameOf(130), 'C3')
  assert.is(nameOf(466), 'A#4')
})

test('only the seats with a note in them are drawn', (assert) => {
  const meters = [
    { place: 0.1, pitch: pitchFraction(200), size: 0.6 },
    { place: 0.5, pitch: 0, size: 0 }
  ]
  const seats = heardSeats(meters)
  assert.is(seats.length, 1)
  assert.true(near(seats[0].across, -0.8) && near(seats[0].hz, 200, 1e-6))
})

test('the chord drawn with no sound is seated as set', (assert) => {
  const four = exampleSeats({ spread: 0.5, order: LOW_TO_HIGH, seats: 6 })
  const want = [-0.5, -0.5 / 3, 0.5 / 3, 0.5]
  four.forEach((seat, i) =>
    assert.true(near(seat.across, want[i]), `${i}: ${seat.across}`))
  const two = exampleSeats({ spread: 1, order: LOW_TO_HIGH, seats: 2 })
  assert.deepEqual(two.map((s) => s.across), [-1, 1, 0, 0])
  assert.deepEqual(two.map((s) => s.seated), [true, true, false, false])
})
