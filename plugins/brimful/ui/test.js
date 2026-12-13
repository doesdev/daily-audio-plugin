// What the Ceiling tab says of how the ceiling is held, playing and
// in a file.

import test from 'mvt'
import { DEPTHS, heldOf, costSaid, leversOf } from './held.js'

const [LIGHT, FAIR, , PRISTINE] = DEPTHS.map((_, depth) => depth)

test('a file that follows is held as what is played', (assert) => {
  assert.deepEqual(heldOf(FAIR, true, PRISTINE),
    { playing: FAIR, file: FAIR, follows: true })
  assert.deepEqual(heldOf(FAIR, false, PRISTINE),
    { playing: FAIR, file: PRISTINE, follows: false })
})

test('it is news only where the file is not what is heard', (assert) => {
  const cases = [
    // playing, follows, file, news, how the file's words start
    [LIGHT, true, PRISTINE, false, 'The file is what you hear.'],
    [FAIR, false, FAIR, false, 'As you hear it.'],
    [LIGHT, false, PRISTINE, true, 'Not what you hear.'],
    [PRISTINE, false, LIGHT, true, 'Not what you hear.']
  ]

  cases.forEach(([playing, follows, file, news, starts]) => {
    const said = costSaid(heldOf(playing, follows, file))
    assert.is(said.news, news, `${playing} ${follows} ${file}`)
    assert.true(said.file[0].startsWith(starts), said.file[0])
  })
})

test('each depth says what it costs, in full and in short', (assert) => {
  DEPTHS.forEach((_, depth) => {
    const [full, short] = costSaid(heldOf(depth, true, depth)).playing
    assert.true(full.length > short.length && short.length > 0, full)
    assert.true(full.endsWith(short) || depth === LIGHT, full)
  })
})

test('each line has its lever, and a file\'s only where it differs',
  (assert) => {
    const cases = [
      // playing, follows, file, the lever under each
      [LIGHT, true, PRISTINE, 'ahead', null],
      [FAIR, true, LIGHT, 'tones', null],
      [LIGHT, false, PRISTINE, 'ahead', 'tones'],
      [PRISTINE, false, LIGHT, 'tones', 'ahead'],
      [FAIR, false, PRISTINE, 'tones', null],
      [LIGHT, false, LIGHT, 'ahead', null]
    ]

    cases.forEach(([playing, follows, file, under, beside]) => {
      assert.deepEqual(leversOf(heldOf(playing, follows, file)),
        { playing: under, file: beside })
    })
  })
