// What Kit Send's picture says of the sound, without a page.

import test from 'mvt'
import { spectrum } from '../../../kit/ui/kit.js'
import {
  FLOOR_DB, STEPS, cut, named, seats, sentDb, stepHz, stepsOf, tallOf
} from './flow.js'
import {
  endSaid, isOpen, labelOf, moved, put, same, underOf, within, without
} from './steps.js'

const tone = (hz) => Array.from({ length: 2048 }, (_, i) =>
  0.5 * Math.sin(2 * Math.PI * hz * i / 48000))

test('a tone is loudest at its own pitch, at the level it has', (assert) => {
  ;[100, 1000, 9000].forEach((hz) => {
    const steps = stepsOf(spectrum(tone(hz)), 48000)
    const top = steps.indexOf(Math.max(...steps))
    assert.is(steps.length, STEPS)
    assert.true(Math.abs(Math.log2(stepHz(top) / hz)) < 0.35, `${hz} Hz`)
    assert.true(Math.abs(steps[top] + 6) < 2, `${steps[top]} dB`)
  })
})

test('what is sent is drawn as tall as it is loud', (assert) => {
  const cases = [[0, 1], [FLOOR_DB / 2, 0.5], [FLOOR_DB, 0], [-120, 0], [6, 1]]
  cases.forEach(([db, want]) => assert.is(tallOf(db), want, `${db} dB`))
  assert.is(sentDb(-12, 1, 0), -12)
  assert.is(sentDb(-12, 1, 6), -6)
  assert.true(Math.abs(sentDb(-12, 0.5, 0) + 18.02) < 0.01)
  assert.is(tallOf(sentDb(0, 0, 0)), 0)
})

test('the names sit about the middle, and too many are counted', (assert) => {
  assert.deepEqual(seats(1), [0.5])
  ;[2, 3, 5].forEach((count) => {
    const at = seats(count)
    assert.true(Math.abs(at[0] + at[count - 1] - 1) < 1e-9)
    assert.true(at[0] >= 0 && at[count - 1] <= 1)
  })
  assert.deepEqual(named(['a', 'b'], 5), ['a', 'b'])
  assert.deepEqual(named(['a', 'b', 'c', 'd'], 3), ['a', 'b', 'and 2 more'])
})

test('a name with no room for all of it ends in dots', (assert) => {
  const wide = (text) => text.length
  const cases = [
    ['Bass, Ballast', 13, 'Bass, Ballast'],
    ['Bass, Ballast', 12, 'Bass, Bal...'],
    ['Bass, Ballast', 9, 'Bass,...'],
    ['Bass', 3, '...'], ['Bass', 1, '...'], ['', 0, '']
  ]

  cases.forEach(([text, room, want]) =>
    assert.is(cut(text, room, wide), want, `${text} in ${room}`))
})

const bass = {
  kind: 'ours', id: '12', uid: '3', plugin: 'Undertow', track: 'Bass'
}

test('a chain is put in order, one step at a time', (assert) => {
  const cases = [
    [moved(['a', 'b', 'c'], 0, 1), ['b', 'a', 'c']],
    [moved(['a', 'b', 'c'], 2, 0), ['c', 'a', 'b']],
    [moved(['a', 'b'], 0, -1), ['a', 'b']],
    [moved(['a', 'b'], 1, 2), ['a', 'b']],
    [without(['a', 'b', 'c'], 1), ['a', 'c']],
    [put(['a', 'b'], 1, 'z'), ['a', 'z']]
  ]
  cases.forEach(([is, want]) => assert.deepEqual(is, want))
})

test('one of ours is known by its number, now or in a project', (assert) => {
  assert.true(same(bass, { id: '0', uid: '3' }))
  assert.true(same(bass, { id: '12', uid: '99' }))
  assert.false(same(bass, { id: '13', uid: '4' }))
  assert.false(same({ id: '0', uid: '0' }, { id: '0', uid: '0' }))
  assert.true(isOpen(bass, [{ id: '1', uid: '1' }, bass]))
  assert.is(underOf(bass, []), 'Not open')
  assert.is(underOf(bass, [bass]), 'Ours')
})

test('a step and an end are said by name', (assert) => {
  assert.is(labelOf(bass), 'Undertow on Bass')
  assert.is(labelOf({ ...bass, called: 'The low end' }), 'The low end')
  assert.is(labelOf({ kind: 'other', name: '' }), 'Something else')
  assert.is(labelOf({ kind: 'of another day', name: 'New' }), 'New')
  assert.is(endSaid(null), 'Ends at Kit Introspect')
  assert.is(endSaid(bass), 'Ends at Undertow on Bass')
})

test('a picture is made smaller and never larger', (assert) => {
  assert.deepEqual(within(2800, 1400, 1400), [1400, 700])
  assert.deepEqual(within(300, 200, 1400), [300, 200])
  assert.deepEqual(within(9000, 1, 1400), [1400, 1])
})
