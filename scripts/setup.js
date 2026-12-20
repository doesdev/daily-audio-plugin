// The setup: one file that installs every plugin (docs/setup.md).
//
//   npm run setup -- pack     build every plugin that ships and write
//                             them as one pack, target/setup/plugins.dappack
//   npm run setup -- build    `pack`, then build dap-setup carrying it,
//                             into target/dist/setup with its SHA256SUMS,
//                             and dap-setup-cli beside it for the checks
//
// The pack's form is in setup/src/pack.rs, which reads it.

import { spawnSync, execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import {
  cpSync, existsSync, mkdirSync, readFileSync, writeFileSync
} from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { deflateRawSync } from 'node:zlib'
import { PLATFORMS, bundle } from './bundle.js'
import {
  ROOT, manifest, pluginDir, plugins, ships, versionOf
} from './lib/plugins.js'

const MAGIC = Buffer.from('DAPPACK1')
const EXT = process.platform === 'win32' ? '.exe' : ''
// The setup a person runs, and the same with a console for checks.
const EXE = `dap-setup${EXT}`
const CLI = `dap-setup-cli${EXT}`

// One line on what a plugin is: its README's first sentence that is
// not a heading or a picture.
export const aboutOf = (readme) => {
  const first = readme.split(/\n\s*\n/)
    .map((block) => block.trim())
    .filter((block) => block && !/^[#!]/.test(block))[0] ?? ''
  const flat = first.replace(/\s+/g, ' ')
  return flat.match(/^.*?[.!?](?=\s|$)/)?.[0] ?? flat
}

const deflated = (library) => deflateRawSync(library, { level: 9 })

// How a library lies in the pack: its length, its length deflated,
// and the sum the setup holds it to.
const lying = (library, packed) => ({
  len: library.length,
  packed: packed.length,
  sha256: createHash('sha256').update(library).digest('hex')
})

// The pack for these plugins: [{ id, name, about, version, library }],
// `library` a Buffer. `store`, if given, is the library every plugin
// shares, { file, version, library }: it lies after the plugins.
export const packOf = (entries, made, store) => {
  const packed = entries.map(({ library }) => deflated(library))
  const kept = store ? [deflated(store.library)] : []
  const index = Buffer.from(JSON.stringify({
    made,
    plugins: entries.map(({ id, name, about, version, library }, i) => ({
      id, name, about, version, ...lying(library, packed[i])
    })),
    ...(store && {
      store: {
        file: store.file,
        version: store.version,
        ...lying(store.library, kept[0])
      }
    })
  }))
  const length = Buffer.alloc(4)
  length.writeUInt32LE(index.length)
  return Buffer.concat([MAGIC, length, index, ...packed, ...kept])
}

// The store's library (docs/decisions/0010), built for release: one
// file every plugin loads, which the setup puts in place.
const STORE = 'kit-store'
export const storeFile = (platform = process.platform) =>
  PLATFORMS[platform].lib('dap_store')

const builtStore = () => {
  execFileSync(
    process.env.CARGO || 'cargo',
    ['build', '--release', '-p', STORE],
    { cwd: ROOT, stdio: 'inherit' }
  )
  const file = storeFile()
  const built = join(ROOT, 'target', 'release', file)
  if (!existsSync(built)) throw new Error(`${built} was not built`)
  const cargo = readFileSync(join(ROOT, 'kit', 'store', 'Cargo.toml'), 'utf8')
  return { file, version: versionOf(cargo), library: readFileSync(built) }
}

// Every plugin that ships, newest first by folder date is not known
// here, so by name: the window sorts as it likes.
const shipping = () => plugins().filter((name) => ships(manifest(name)))

const today = () => new Date().toISOString().slice(0, 10)

export const pack = ({ store = false } = {}) => {
  const entries = shipping().map((id) => {
    const { out, name, paths } = bundle(id)
    return {
      id,
      name,
      about: aboutOf(readFileSync(join(pluginDir(id), 'README.md'), 'utf8')),
      version: versionOf(manifest(id)),
      library: readFileSync(join(out, paths.clap))
    }
  })
  const dir = join(ROOT, 'target', 'setup')
  mkdirSync(dir, { recursive: true })
  const file = join(dir, 'plugins.dappack')
  const made = today()
  // The store is parked (docs/decisions/0015) and nothing a plugin
  // does needs its library, so a release does not carry it. `store`
  // is the way back: `pack({ store: true })`.
  const kept = store ? builtStore() : undefined
  writeFileSync(file, packOf(entries, made, kept))
  return { file, entries, made, store: kept }
}

export const build = () => {
  const { file, entries, made, store } = pack()
  // Its own target folder, so carrying never leaks into an everyday
  // build of the same crate.
  const target = join(ROOT, 'target', 'setup')
  execFileSync(
    process.env.CARGO || 'cargo',
    ['build', '--release', '-p', 'dap-setup', '--target-dir', target],
    { cwd: ROOT, stdio: 'inherit', env: { ...process.env, DAP_CARRY: file } }
  )
  const out = join(ROOT, 'target', 'dist', 'setup')
  mkdirSync(out, { recursive: true })
  const [exe, cli] = [EXE, CLI].map((name) => {
    const built = join(target, 'release', name)
    if (!existsSync(built)) throw new Error(`${built} was not built`)
    cpSync(built, join(out, name))
    return join(out, name)
  })
  // The built setup is asked what it carries: a release that carries
  // nothing, or not what was packed, stops here.
  const carries = execFileSync(cli, ['--carries'], { encoding: 'utf8' })
    .trim().split('\n')
  const want = [
    `Made ${made}`,
    ...entries.map((e) => `${e.name} ${e.version} (${e.id})`)
  ]
  if (carries.join('\n') !== want.join('\n')) {
    throw new Error(`the setup carries\n${carries.join('\n')}\nnot\n${want.join('\n')}`)
  }
  // And that it carries no store, while the store is parked: asked
  // for one, a setup without it says so and fails.
  const kept = spawnSync(cli, ['--store'], { encoding: 'utf8' })
  const wanted = store ? `${store.file} ${store.version}` : ''
  if (kept.stdout.trim() !== wanted || (kept.status === 0) !== !!store) {
    throw new Error(`the setup carries the store as "${kept.stdout.trim()}"`)
  }
  const sum = createHash('sha256').update(readFileSync(exe)).digest('hex')
  writeFileSync(join(out, 'SHA256SUMS'), `${sum}  ${EXE}\n`)
  return { exe, cli, carries }
}

const main = ([command]) => {
  try {
    if (command === 'pack') {
      const { file, entries, store } = pack()
      const and = store ? ` and ${store.file}` : ''
      console.log(`setup: ${entries.length} plugins${and} in ${file}`)
      return 0
    }
    if (command === 'build') {
      const { exe, carries } = build()
      console.log(`setup: ${exe} carries\n  ${carries.join('\n  ')}`)
      return 0
    }
    console.error('setup: npm run setup -- pack | build')
    return 2
  } catch (ex) {
    console.error(`setup: ${ex.message}`)
    return 1
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  process.exitCode = main(process.argv.slice(2))
}
