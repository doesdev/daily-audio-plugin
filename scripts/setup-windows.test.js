// What `setup-windows.ps1` promises. On Windows it is run, on the
// machine the check itself runs on, which has by then everything the
// script calls needed.

import { spawnSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import test from 'mvt'
import { ROOT } from './lib/plugins.js'

const FILE = join(ROOT, 'scripts', 'setup-windows.ps1')
const read = (...path) => readFileSync(join(ROOT, ...path), 'utf8')
const run = (...flags) => spawnSync('powershell', [
  '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', FILE, ...flags
], { encoding: 'utf8', cwd: ROOT })

test('an old PowerShell reads it as it was written: plain ASCII', (assert) => {
  const odd = [...read('scripts', 'setup-windows.ps1')]
    .filter((c) => c.charCodeAt(0) > 126)
  assert.deepEqual(odd, [])
})

test('it writes down no version that is pinned elsewhere', (assert) => {
  const script = read('scripts', 'setup-windows.ps1')
  const [, rust] = read('.github', 'workflows', 'check.yml')
    .match(/^\s*RUST:\s*(\S+)$/m)
  assert.false(script.includes(rust), `Rust ${rust}`)
  assert.false(/Node \d/.test(script))
})

if (process.platform === 'win32') {
  test('the machine that passes the check is one it calls ready', (assert) => {
    const { status, stdout, stderr } = run()
    // Compared as a list, so a failure says which.
    const missing = stdout.split(/\r?\n/).filter((l) => /MISSING/.test(l))
    assert.deepEqual(missing, [])
    assert.deepEqual([status, stderr], [0, ''])
    assert.true(stdout.includes('ready'))
  })

  test('a flag it does not know is refused, not passed by', (assert) => {
    const { status, stdout } = run('--instal')
    assert.is(status, 2, stdout)
    assert.true(stdout.includes('--instal'), stdout)
  })

  test('--help says what it does and does nothing', (assert) => {
    const { status, stdout } = run('--help')
    assert.is(status, 0, stdout)
    assert.true(stdout.includes('--install'), stdout)
    assert.false(stdout.includes('looking'), stdout)
  })
}
