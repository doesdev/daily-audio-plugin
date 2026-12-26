// The rule that the check runs on the toolchain CI pins.

import test from 'mvt'
import { pinned, versionOf, problem, isNewer } from './toolchain.js'

test('the pin is read from the workflow\'s env', (assert) => {
  const cases = [
    ['env:\n  NODE: 22\n  RUST: 1.97.0\njobs:\n', '1.97.0'],
    ['env:\n  RUST: "1.98.1"\n', '1.98.1'],
    ['env:\n  RUST: stable\n', null],
    ['jobs:\n  check:\n', null]
  ]

  cases.forEach(([workflow, want]) => {
    assert.is(pinned(workflow), want, workflow)
  })
})

test('the version is read from what rustc says', (assert) => {
  assert.is(versionOf('rustc 1.97.0 (2d8144b78 2026-07-07)\n'), '1.97.0')
  assert.is(versionOf('rustc 1.99.0-nightly (abc 2026-12-01)'), '1.99.0')
  assert.is(versionOf('command not found'), null)
})

test('an older toolchain than the pinned one stops, and says why', (assert) => {
  assert.is(problem('1.97.0', '1.97.0'), null)
  assert.true(problem('1.98.0', '1.97.0').includes('CI checks with 1.98.0'))
  assert.true(problem('1.98.0', '1.97.0').includes('rustup override set'))
  assert.true(problem(null, '1.97.0').includes('pins no toolchain'))
  assert.true(problem('1.97.0', null).includes('did not say'))
})

// Drip Feed was made on a machine whose Rust had moved on and that
// could not fetch CI's: a day's work sat as a draft for the want of it.
test('a newer toolchain than the pinned one goes on', (assert) => {
  const cases = [
    ['1.97.0', '1.97.0', false],
    ['1.97.0', '1.97.1', true],
    ['1.97.0', '1.100.1', true],
    ['1.100.1', '1.97.0', false],
    ['1.100.1', '1.100.0', false],
    ['1.97.0', '2.0.0', true],
    [null, '1.97.0', false],
    ['1.97.0', null, false]
  ]

  cases.forEach(([want, have, newer]) => {
    assert.is(isNewer(want, have), newer, `${want} ${have}`)
    if (newer) assert.is(problem(want, have), null, `${want} ${have}`)
  })
})
