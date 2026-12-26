// `npm run format`: every crate as rustfmt has it. `--check` changes
// nothing and fails where one is not. `cargo fmt --all` hands rustfmt
// every file at once, each by its whole path, and Windows takes no more
// than 32767 characters in one command: a line-up that grows by a
// plugin a day goes past that. So the crates go a few at a time.

import { execFileSync, spawnSync } from 'node:child_process'
import { pathToFileURL } from 'node:url'
import { ROOT } from './lib/plugins.js'

const cargo = process.env.CARGO || 'cargo'

// The most characters of paths in one go, well under what Windows takes.
const ROOM = 16000

// `crates` parted so that the paths of each part come to `room` or
// less. One that is over by itself goes by itself.
export const parted = (crates, room = ROOM) => {
  const parts = []
  let left = 0
  crates.forEach(({ name, files }) => {
    const long = files.reduce((sum, file) => sum + file.length + 1, 0)
    if (!parts.length || long > left) {
      parts.push([])
      left = room
    }
    parts.at(-1).push(name)
    left -= long
  })
  return parts
}

const crates = () => {
  const args = ['metadata', '--no-deps', '--format-version', '1']
  const said = execFileSync(cargo, args, {
    cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 28
  })
  return JSON.parse(said).packages.map(({ name, targets }) =>
    ({ name, files: targets.map((target) => target.src_path) }))
}

// Every part is gone through, so that all there is to say is said.
export const format = (check) => parted(crates())
  .map((names) => {
    const args = ['fmt', ...names.flatMap((name) => ['-p', name])]
    if (check) args.push('--check')
    const done = spawnSync(cargo, args, { cwd: ROOT, stdio: 'inherit' })
    return done.status === 0
  })
  .every(Boolean)

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  if (!format(process.argv.includes('--check'))) process.exitCode = 1
}
