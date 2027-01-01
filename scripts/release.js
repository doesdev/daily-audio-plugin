// Releases, one plugin at a time. A plugin's version is its crate's;
// a version is released under the tag PLUGIN-vVERSION.
//
//   npm run release -- pending       the plugins that ship and whose
//                                    version is not out yet, as JSON
//   npm run release -- dist PLUGIN   target/dist/PLUGIN/: the zip
//                                    (VST3, CLAP, manual, demos),
//                                    SHA256SUMS and NOTES.md, which
//                                    quotes the changelogs
//   npm run release -- publish       `dist` and a GitHub release for
//                                    each pending plugin, through the
//                                    gh CLI
//
// The release workflow runs `publish` whenever main changes.

import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import {
  cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync,
  writeFileSync
} from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { bundle } from './bundle.js'
import { build as buildSetup } from './setup.js'
import { changes } from './changelog.js'
import { buildPdf, checkDocs, sectionsOf } from './docs.js'
import {
  ROOT, exampleOf, manifest, pending, pluginDir, plugins, tagOf, versionOf
} from './lib/plugins.js'

const fail = (code, message) => Object.assign(new Error(message), { code })

export const zipName = (plugin, version, platform = process.platform) => {
  const os = { win32: 'windows', darwin: 'macos' }[platform] ?? platform
  return `${plugin}-${version}-${os}-x64.zip`
}

// Where the setup is always found: its release is replaced, not added to.
export const SETUP_TAG = 'setup'
export const SETUP_URL = 'https://github.com/doesdev/daily-audio-plugin/' +
  `releases/download/${SETUP_TAG}/dap-setup.exe`

// Which formats, on which system: said near the top of every page,
// as it was the first thing asked when the plugins were first shown.
export const FORMATS = '**Formats:** VST3 and CLAP, for Windows 11 x64. ' +
  'Not yet macOS, AU or AAX.'

// What the release says: what the plugin is, what is new about it,
// and how to install it.
export const notes = (name, readme, novelty, zip, changed = '') => {
  // The README's first paragraph that is not a heading or a picture,
  // whole: it is usually wrapped over several lines.
  const about = readme.split(/\n\s*\n/)
    .map((block) => block.trim())
    .filter((block) => block && !/^[#!]/.test(block))[0] ?? ''
  const fresh = sectionsOf(novelty ?? '')['What is new'] ?? ''
  return [
    `# ${name}`,
    '',
    about,
    '',
    FORMATS,
    // What this version changed comes before what the plugin is
    // about: it is what someone who already has it came to read.
    ...(changed ? ['', changed] : []),
    ...(fresh ? ['', '## What is new about it', '', fresh] : []),
    '',
    '## Install',
    '',
    `The easy way is [the setup](${SETUP_URL}): one file that`,
    'installs, updates and removes every Daily Audio Plugin, with a',
    'tick for each.',
    '',
    `Or by hand. Unzip \`${zip}\`. Copy \`${name}.vst3\` (the whole folder) to`,
    '`C:\\Program Files\\Common Files\\VST3`, or `' + name + '.clap` to',
    '`C:\\Program Files\\Common Files\\CLAP`, then rescan in your host.',
    'The manual is the PDF in the zip. Windows 11, x64.',
    ''
  ].join('\n')
}

// The names in a zip's central directory, in order: enough to check
// what a person unzipping it will see.
export const zipEntries = (buffer) => {
  const names = []
  let at = buffer.indexOf(Buffer.from([0x50, 0x4b, 0x01, 0x02]))
  while (at >= 0 && buffer.readUInt32LE(at) === 0x02014b50) {
    const [nameLength, extraLength, commentLength] =
      [28, 30, 32].map((offset) => buffer.readUInt16LE(at + offset))
    names.push(buffer.toString('utf8', at + 46, at + 46 + nameLength))
    at += 46 + nameLength + extraLength + commentLength
  }
  return names
}

// Windows' own tar, by its whole path: in Git Bash the first `tar` on
// the PATH is GNU's, which writes no zip and reads C: as another machine.
const TAR = process.platform === 'win32'
  ? join(process.env.SystemRoot || 'C:\\Windows', 'System32', 'tar.exe')
  : 'tar'

// How to zip `dir` into `file` on `platform`. Windows ships bsdtar,
// which writes a zip by the file's extension, and `tar` is its name
// there. What is in `dir` is named one by one rather than as ".":
// bsdtar puts ./ before every entry of ".", and Windows' own zip
// handling then shows the archive as empty.
export const zipCommand = (dir, file, opts = {}) => {
  const { platform = process.platform, tar = TAR } = opts
  const entries = readdirSync(dir).sort()
  return platform === 'win32'
    ? { cmd: tar, args: ['-a', '-cf', file, '-C', dir, ...entries] }
    : { cmd: 'zip', args: ['-qr', file, ...entries], cwd: dir }
}

export const zip = (dir, file, opts = {}) => {
  rmSync(file, { force: true })
  const { cmd, args, cwd } = zipCommand(dir, file, opts)
  execFileSync(cmd, args, { cwd })
}

export const dist = async (plugin) => {
  const problems = checkDocs(plugin)
  if (problems.length) throw fail('DOCS', problems.join('\n'))

  const dir = pluginDir(plugin)
  const version = versionOf(manifest(plugin))
  const out = join(ROOT, 'target', 'dist', plugin)
  const stage = join(out, 'stage')
  rmSync(out, { recursive: true, force: true })
  mkdirSync(stage, { recursive: true })

  const { out: bundled, name, paths } = bundle(plugin)
  cpSync(join(bundled, `${name}.vst3`), join(stage, `${name}.vst3`), {
    recursive: true
  })
  cpSync(join(bundled, paths.clap), join(stage, paths.clap))
  const manual = await buildPdf(plugin)
  cpSync(manual, join(stage, `${name} manual.pdf`))
  execFileSync(
    process.env.CARGO || 'cargo',
    ['run', '-q', '--release', '-p', plugin, '--example',
      exampleOf(plugin, 'demo'), '--',
      join(stage, 'demos')],
    { cwd: ROOT, stdio: 'inherit' }
  )
  cpSync(join(ROOT, 'LICENSE'), join(stage, 'LICENSE.txt'))

  const file = join(out, zipName(plugin, version))
  zip(stage, file)
  const sum = createHash('sha256').update(readFileSync(file)).digest('hex')
  writeFileSync(join(out, 'SHA256SUMS'), `${sum}  ${zipName(plugin, version)}\n`)
  const read = (f) => existsSync(f) ? readFileSync(f, 'utf8') : null
  writeFileSync(join(out, 'NOTES.md'), notes(
    name,
    read(join(dir, 'README.md')) ?? '',
    read(join(dir, 'NOVELTY.md')),
    zipName(plugin, version),
    changes(
      read(join(dir, 'CHANGELOG.md')),
      read(join(ROOT, 'kit', 'CHANGELOG.md')),
      version)
  ))
  rmSync(stage, { recursive: true, force: true })
  return { out, file, tag: tagOf(plugin, version), name, version }
}

// What the setup's release says. `carries` is what the built setup
// said it has inside: the day it was made, then a plugin a line.
export const setupNotes = ([made, ...plugins], sums) => [
  '# Daily Audio Plugin Setup',
  '',
  'One file that installs, updates and removes every Daily Audio',
  'Plugin. Run `dap-setup.exe`, tick what you want and press the',
  'button. Run a newer one to update; open Daily Audio Plugin from',
  'Installed apps or the Start menu to change or remove anything.',
  '',
  FORMATS + ' The setup installs both formats.',
  '',
  'Everything goes in your own account\'s plugin folders and nothing',
  'asks for an administrator, unless you tick the box that also puts',
  'the VST3s in `C:\\Program Files\\Common Files\\VST3`, where every host',
  'looks. Windows 11, x64.',
  '',
  'The setup is not code signed, so Windows may say it "protected',
  'your PC": choose More info, then Run anyway, only for a file from',
  'this page. Its SHA-256:',
  '',
  '```',
  sums.trim(),
  '```',
  '',
  `## What it carries (${made.toLowerCase()})`,
  '',
  ...plugins.map((line) => `- ${line.replace(/ \([^)]*\)$/, '')}`),
  ''
].join('\n')

// The tags of what is out, from GitHub's list with one release a line. A
// tag alone is not out: GitHub can make one and then fail at its release.
export const releasesFrom = (listed) => listed.split('\n')
  .filter((line) => line.trim())
  .map((line) => JSON.parse(line))
  .filter(({ draft }) => !draft)
  .map((release) => release.tag_name)

const releases = () => releasesFrom(execFileSync('gh', [
  'api', '--paginate', 'repos/{owner}/{repo}/releases?per_page=100',
  '--jq', '.[] | {tag_name, draft} | tojson'
], { cwd: ROOT, encoding: 'utf8' }))

const waiting = () => {
  const names = plugins()
  const manifests = Object.fromEntries(names.map((n) => [n, manifest(n)]))
  return pending(names, manifests, releases())
}

// The gh CLI's arguments for a release of what `dist` made.
export const releaseArgs = ({ out, file, tag, name, version }) => [
  'release', 'create', tag,
  file, join(out, 'SHA256SUMS'),
  '--title', `${name} ${version}`,
  '--notes-file', join(out, 'NOTES.md')
]

// Releases each in turn and gives back those that were refused: one
// that is must not keep the rest, or the setup, from going out.
export const releaseEach = async (names, release, say = console.error) => {
  const failed = []
  for (const name of names) {
    try {
      await release(name)
    } catch (ex) {
      failed.push(name)
      say(`release: ${name}: ${ex.message}`)
    }
  }
  return failed
}

const publish = async () => {
  const todo = waiting()
  if (!todo.length) console.log('release: nothing is waiting to be released')
  const failed = await releaseEach(todo.map(({ name }) => name), async (name) => {
    const made = await dist(name)
    execFileSync('gh', releaseArgs(made), { cwd: ROOT, stdio: 'inherit' })
    console.log(`release: published ${made.tag}`)
  })
  // The setup carries the latest of everything, so it is made again
  // whenever anything was released, and the first time it is missing.
  if (process.platform === 'win32' && (todo.length || !releases().includes(SETUP_TAG))) {
    const { exe, carries } = buildSetup()
    const out = join(exe, '..')
    writeFileSync(join(out, 'NOTES.md'), setupNotes(
      carries, readFileSync(join(out, 'SHA256SUMS'), 'utf8')
    ))
    try {
      execFileSync(
        'gh', ['release', 'delete', SETUP_TAG, '--yes', '--cleanup-tag'],
        { cwd: ROOT, stdio: 'ignore' }
      )
    } catch { /* there was none to replace */ }
    execFileSync('gh', [
      'release', 'create', SETUP_TAG, exe, join(out, 'SHA256SUMS'),
      '--title', 'Daily Audio Plugin Setup',
      '--notes-file', join(out, 'NOTES.md'),
      '--target', 'main',
      '--latest=false'
    ], { cwd: ROOT, stdio: 'inherit' })
    console.log('release: published the setup')
  }
  if (failed.length) console.error(`release: not out: ${failed.join(', ')}`)
  return failed.length ? 1 : 0
}

const main = async ([command, plugin]) => {
  try {
    if (command === 'pending') {
      console.log(JSON.stringify(waiting()))
      return 0
    }
    if (command === 'publish') return await publish()
    if (command === 'dist' && plugin) {
      const made = await dist(plugin)
      console.log(`release: ${made.file}`)
      console.log(`release: tag ${made.tag}`)
      return 0
    }
    console.error('release: npm run release -- pending | dist PLUGIN | publish')
    return 1
  } catch (err) {
    console.error(`release: ${err.message}${err.code ? ` (${err.code})` : ''}`)
    return 1
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exitCode = await main(process.argv.slice(2))
}
