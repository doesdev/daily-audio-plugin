// The parts of a limiter's page: what is said of how a ceiling is held,
// playing and in a file, and of a ridden band.

import test from 'mvt'
import {
  DEPTHS, bandSaid, costSaid, dbOf, heldOf, leanOf, leanSaid, leversOf
} from './limit.js'

const COSTS = [3, 5, 13]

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
    const said = costSaid(heldOf(playing, follows, file), COSTS)
    assert.is(said.news, news, `${playing} ${follows} ${file}`)
    assert.true(said.file[0].startsWith(starts), said.file[0])
  })
})

test('each depth says what it costs, in full and in short', (assert) => {
  DEPTHS.forEach((_, depth) => {
    const [full, short] = costSaid(heldOf(depth, true, depth), COSTS).playing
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

test('what a way costs is said in the plugin\'s own figures', (assert) => {
  const said = (costs) => costSaid(heldOf(2, true, 2), costs).playing[1]

  assert.is(said([3, 5, 13]), '32 ms later, 5 times the cost.')
  assert.is(said([4, 9, 30]), '32 ms later, 9 times the cost.')
})

test('a band says where it reaches and how hard it is pushed', (assert) => {
  const at = { lowTo: 250, middleTo: 3500 }

  assert.is(bandSaid(0, { ...at, push: 4.1 }), 'to 250 Hz, pushed 4.1 dB')
  assert.is(bandSaid(1, { ...at, push: 0 }), 'to 3.5 kHz, not pushed')
  assert.is(bandSaid(2, { ...at, push: -2 }), 'from 3.5 kHz, pulled 2.0 dB')
})

test('a band says where it now sits in the balance', (assert) => {
  const cases = [
    [0.5, 0, 'in its place'],
    [0.25, -6, '6.0 dB lower in the balance'],
    [0.625, 3, '3.0 dB higher in the balance']
  ]

  cases.forEach(([share, db, words]) => {
    assert.is(leanOf(share), db)
    assert.is(leanSaid(leanOf(share)), words)
  })
  assert.is(dbOf(1), 0)
  assert.is(dbOf(0.5), -30)
})
