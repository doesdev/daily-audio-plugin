// The rule that the check runs on the toolchain CI pins.

import test from 'mvt'
import { pinned, versionOf, problem } from './toolchain.js'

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

test('only the pinned toolchain passes, and the rest say why', (assert) => {
  assert.is(problem('1.97.0', '1.97.0'), null)
  assert.true(problem('1.97.0', '1.98.0').includes('CI checks with 1.97.0'))
  assert.true(problem('1.97.0', '1.98.0').includes('rustup override set'))
  assert.true(problem(null, '1.97.0').includes('pins no toolchain'))
  assert.true(problem('1.97.0', null).includes('did not say'))
})
