// The check is run with the Rust toolchain CI pins, or it says so and
// stops. A newer clippy has lints the pinned one does not know: a run
// on 16 December made the code clean for a newer one, and CI, on the
// pinned one, then failed on the name of a lint it had never heard
// of. Run as a script it prints what it found and fails on a
// difference.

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

// What is wrong, in words, or null where the two agree.
export const problem = (want, have) => {
  if (!want) return `${WORKFLOW} pins no toolchain under RUST`
  if (!have) return 'rustc did not say which version it is'
  if (want === have) return null
  return `this is Rust ${have} and CI checks with ${want}. ` +
    `Install and use CI's: rustup toolchain install ${want} ` +
    `--component clippy,rustfmt, then rustup override set ${want} ` +
    'in the repository. Code is not changed to suit another toolchain.'
}

const main = () => {
  const want = pinned(readFileSync(join(ROOT, WORKFLOW), 'utf8'))
  const rustc = process.env.RUSTC || 'rustc'
  const said = spawnSync(rustc, ['--version'], { encoding: 'utf8' })
  const have = versionOf(said.stdout ?? '')
  const wrong = problem(want, have)
  if (wrong) {
    console.error(`toolchain: ${wrong}`)
    return 1
  }
  console.log(`toolchain: Rust ${have}, as CI checks with`)
  return 0
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exitCode = main()
}
