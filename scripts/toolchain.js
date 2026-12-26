// The check is run with the Rust toolchain CI pins, or it says so. A
// newer clippy has lints the pinned one does not know: a run on 16
// December made the code clean for a newer one, and CI, on the pinned
// one, then failed on the name of a lint it had never heard of.
//
// An older one stops the check. A newer one goes on, with its lints
// and its format left to CI (`check.js`): the daily run's machine moves
// on by itself and may not be able to fetch the pinned one, and on 26
// December a finished plugin sat as a draft for that alone.

import { spawnSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { ROOT } from './lib/plugins.js'

const WORKFLOW = '.github/workflows/check.yml'

// The version CI installs: `RUST: 1.97.0` in the workflow's env.
export const pinned = (workflow) =>
  workflow.match(/^\s*RUST:\s*["']?(\d+\.\d+\.\d+)["']?\s*$/m)?.[1] ?? null

// The version in what `rustc --version` prints.
export const versionOf = (said) =>
  said.match(/^rustc (\d+\.\d+\.\d+)/)?.[1] ?? null

// Whether `have` came out after `want`.
export const isNewer = (want, have) => {
  if (!want || !have) return false
  const [a, b] = [want, have].map((version) => version.split('.').map(Number))
  const at = a.findIndex((n, i) => n !== b[i])
  return at >= 0 && b[at] > a[at]
}

// What is wrong, in words, or null where the check can go on.
export const problem = (want, have) => {
  if (!want) return `${WORKFLOW} pins no toolchain under RUST`
  if (!have) return 'rustc did not say which version it is'
  if (want === have || isNewer(want, have)) return null
  return `this is Rust ${have} and CI checks with ${want}. ` +
    `Install and use CI's: rustup toolchain install ${want} ` +
    `--component clippy,rustfmt, then rustup override set ${want} ` +
    'in the repository. Code is not changed to suit another toolchain.'
}

// The version CI pins, and the one there is here.
export const versions = () => {
  const rustc = process.env.RUSTC || 'rustc'
  const said = spawnSync(rustc, ['--version'], { encoding: 'utf8' })
  return {
    want: pinned(readFileSync(join(ROOT, WORKFLOW), 'utf8')),
    have: versionOf(said.stdout ?? '')
  }
}

const main = () => {
  const { want, have } = versions()
  const wrong = problem(want, have)
  if (wrong) {
    console.error(`toolchain: ${wrong}`)
    return 1
  }
  console.log(isNewer(want, have)
    ? `toolchain: Rust ${have}, newer than CI's ${want}. The check goes on, ` +
      'and what only the newer one objects to is left to CI'
    : `toolchain: Rust ${have}, as CI checks with`)
  return 0
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exitCode = main()
}
