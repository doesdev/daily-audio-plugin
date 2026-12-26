// What the check makes of a step that fails.

import test from 'mvt'
import { STEPS, isLeftToCi } from './check.js'

test('a newer Rust has only its lints and its format left to CI', (assert) => {
  const left = (newer) => STEPS
    .map(([name]) => name)
    .filter((name) => isLeftToCi(name, newer))

  assert.deepEqual(left(true), ['format', 'lint'])
  assert.deepEqual(left(false), [])
})
