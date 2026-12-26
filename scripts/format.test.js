import test from 'mvt'
import { parted } from './format.js'

const crate = (name, ...longs) =>
  ({ name, files: longs.map((long) => 'x'.repeat(long - 1)) })

test('crates are formatted in goes that fit on a command line', (assert) => {
  const cases = [
    ['none', [], []],
    ['all that fit go together',
      [crate('a', 4), crate('b', 3, 3)], [['a', 'b']]],
    ['the first that does not fit starts another go',
      [crate('a', 6), crate('b', 5), crate('c', 5)], [['a'], ['b', 'c']]],
    ['one too long by itself goes by itself',
      [crate('a', 9, 9), crate('b', 1)], [['a'], ['b']]]
  ]
  cases.forEach(([said, crates, want]) =>
    assert.deepEqual(parted(crates, 10), want, said))
})
