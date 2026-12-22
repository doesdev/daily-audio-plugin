// The page's own rows, with the same numbers as tests/sound.rs, which
// holds the sound to them.

import test from 'mvt'
import {
  BOB, HELD, HUNT, LEAST_BELLS, MOST_BELLS, cameFrom, change, course,
  placesOf, row, said, shown
} from './ring.js'

const bellsEach = Array.from(
  { length: MOST_BELLS - LEAST_BELLS + 1 }, (_, k) => k + LEAST_BELLS)

test('every method comes back round and rings no row twice', (assert) => {
  bellsEach.forEach((bells) => {
    const cases = [
      [HUNT, 2 * bells], [BOB, 2 * bells * (bells - 1)], [HELD, 1]
    ]
    cases.forEach(([method, want]) => {
      assert.is(course(method, bells), want)
      const rows = Array.from({ length: want },
        (_, r) => row(method, bells, r).join(''))
      assert.is(new Set(rows).size, want)
      assert.is(row(method, bells, want).join(''), rows[0])
    })
  })
})

test('the first changes are the methods as rung', (assert) => {
  assert.is(row(HUNT, 6, 1).join(''), '103254')
  assert.is(row(HUNT, 6, 2).join(''), '130524')
  // 1234 2143 2413 4231 4321 3412 3142 1324, then 1342.
  assert.is(row(BOB, 4, 7).join(''), '0213')
  assert.is(row(BOB, 4, 8).join(''), '0231')
})

test('no place moves more than one step a change', (assert) => {
  bellsEach.forEach((bells) => [HUNT, BOB, HELD].forEach((method) => {
    Array.from({ length: course(method, bells) }).forEach((_, j) => {
      const from = change(method, bells, j)
      Array.from({ length: bells }).forEach((_, place) => {
        const came = cameFrom(from, bells, place)
        assert.true(Math.abs(came - place) <= 1)
        assert.is(cameFrom(from, bells, came), place)
      })
    })
  }))
})

test('a row can be turned into where each sound stands', (assert) => {
  assert.is(placesOf([1, 3, 0, 2]).join(''), '2031')
})

test('the whole course is shown when it fits', (assert) => {
  assert.is(shown(16, 5, 30).length, 17)
  assert.is(shown(16, 5, 30)[0], 0)
  const some = shown(112, 40, 24)
  assert.is(some.length, 24)
  assert.is(some[0], 32)
})

test('it says where in the course it is', (assert) => {
  assert.is(said(HUNT, 8, 0), 'In rounds, the order as played')
  assert.is(said(HUNT, 8, 3), 'The 3rd change of 16, back in rounds in 13')
  assert.is(said(BOB, 8, 111), 'The 111th change of 112, back in rounds in 1')
  assert.is(said(HELD, 5, 0), 'Held: each time round as it was played')
})
