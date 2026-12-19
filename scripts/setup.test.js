import test from 'mvt'
import { execFileSync } from 'node:child_process'
import {
  existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync
} from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { ROOT } from './lib/plugins.js'
import { aboutOf, packOf } from './setup.js'

const setup = (args) => execFileSync(
  process.env.CARGO || 'cargo',
  ['run', '-q', '-p', 'dap-setup', '--bin', 'dap-setup-cli', '--', ...args],
  { cwd: ROOT, encoding: 'utf8' }
).trim().split('\n')

test('a plugin\'s one line is its README\'s first sentence', (assert) => {
  const readme = [
    '# Stillroom', '',
    '![The editor](docs/shots/editor.png)', '',
    'A reverb whose room grows while the note\nholds still. It listens.',
    '', 'More.'
  ].join('\n')
  assert.is(
    aboutOf(readme),
    'A reverb whose room grows while the note holds still.'
  )
  assert.is(aboutOf('# Only a heading'), '')
  assert.is(aboutOf('No full stop here'), 'No full stop here')
})

test('the setup reads a pack this script wrote, and installs from it', (
  assert
) => {
  const dir = mkdtempSync(join(tmpdir(), 'dap-setup-test-'))
  const libraries = [
    Buffer.alloc(40000, 7),
    Buffer.from(Array.from({ length: 30000 }, (_, i) => (i * 31) % 251))
  ]
  const store = {
    file: 'dap_store.dll',
    version: '0.1.0',
    library: Buffer.from(Array.from({ length: 20000 }, (_, i) => (i * 7) % 253))
  }
  const file = join(dir, 'plugins.dappack')
  writeFileSync(file, packOf([
    {
      id: 'stillroom',
      name: 'Stillroom',
      about: 'A reverb.',
      version: '0.1.3',
      library: libraries[0]
    },
    {
      id: 'hand-me-down',
      name: 'Hand Me Down',
      about: 'A body.',
      version: '0.4.1',
      library: libraries[1]
    }
  ], '2026-12-03', store))

  // The library the plugins share is carried, and is not one of them.
  assert.deepEqual(setup(['--carries', '--pack', file]), [
    'Made 2026-12-03',
    'Stillroom 0.1.3 (stillroom)',
    'Hand Me Down 0.4.1 (hand-me-down)'
  ])
  assert.deepEqual(setup(['--store', '--pack', file]), ['dap_store.dll 0.1.0'])

  const local = join(dir, 'local')
  const at = ['--pack', file, '--local', local]
  assert.deepEqual(setup(['--plan', ...at]), [
    'Stillroom: will install 0.1.3',
    'Hand Me Down: will install 0.4.1',
    'Install 2'
  ])
  assert.deepEqual(setup(['--install', '--only', 'hand-me-down', ...at]), [
    'Hand Me Down: installed 0.4.1'
  ])
  const common = join(local, 'Programs', 'Common')
  const vst3 = join(
    common, 'VST3', 'Hand Me Down.vst3', 'Contents', 'x86_64-win',
    'Hand Me Down.vst3'
  )
  assert.truthy(readFileSync(vst3).equals(libraries[1]))
  assert.truthy(
    readFileSync(join(common, 'CLAP', 'Hand Me Down.clap'))
      .equals(libraries[1])
  )
  assert.deepEqual(setup(['--plan', ...at]), [
    'Stillroom: will install 0.1.3',
    'Hand Me Down: up to date at 0.4.1',
    'Install 1'
  ])
  // It came with the first plugin, where a plugin looks for it, and
  // goes with the last.
  const shared = join(local, 'doesdev', 'Store', store.file)
  assert.truthy(readFileSync(shared).equals(store.library))
  assert.deepEqual(setup(['--remove-all', ...at]), ['Hand Me Down: removed'])
  assert.falsy(existsSync(shared))
  rmSync(dir, { recursive: true, force: true })
})
