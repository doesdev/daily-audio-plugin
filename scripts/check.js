// `npm run check`: everything a change must pass, in order, stopping
// at the first step that fails. CI runs exactly this, on Windows.
//
// The editor's WebView2 tests only build and run on Windows; elsewhere
// they are skipped and the check says so, because a pass here is then
// not the whole story.

import { spawnSync } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { availableParallelism, tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { checkDocs } from './docs.js'
import { format } from './format.js'
import { inLanes } from './lib/lanes.js'
import { ROOT, pageTests, plugins } from './lib/plugins.js'
import { takeShots } from './shots.js'
import { isNewer, versions } from './toolchain.js'

const WINDOWS = process.platform === 'win32'
const cargo = process.env.CARGO || 'cargo'

// How many plugins' scenes are drawn at once, each in a browser of its
// own. A scene that plays its meters mostly waits on the clock, so more
// at once costs little, up to what the machine can draw.
const LANES = Math.min(6, Math.max(2, availableParallelism() - 1))

const run = (command, args) => () => {
  const done = spawnSync(command, args, { cwd: ROOT, stdio: 'inherit' })
  return done.status === 0
}

const node = (file) => run(process.execPath, [file])

// Each plugin's manual against the plugin itself.
const docs = () => plugins().map((plugin) => {
  const problems = checkDocs(plugin)
  problems.forEach((p) => console.error(`docs: ${plugin}: ${p}`))
  return problems.length === 0
}).every(Boolean)

// Each plugin's own page tests, where it has them.
const pages = () => pageTests()
  .map((file) => node(file)())
  .every(Boolean)

// Each plugin's every scene loads and draws with no error from its
// page. The pictures go to a temp folder: the ones in the repo are
// only replaced by `npm run shots`.
const scenes = async () => {
  const out = mkdtempSync(join(tmpdir(), 'kit-check-shots-'))
  try {
    const problems = await inLanes(plugins(), LANES, async (plugin) => {
      const taken = await takeShots(plugin, [], join(out, plugin))
      console.log(`scenes: ${plugin}: ${taken.length} drawn`)
    })
    problems.forEach((err) => console.error(
      `scenes: ${err.message}${err.code ? ` (${err.code})` : ''}`
    ))
    return problems.length === 0
  } finally {
    rmSync(out, { recursive: true, force: true })
  }
}

export const STEPS = [
  ['the rule on the toolchain', node('scripts/toolchain.test.js')],
  ['what is left to CI', node('scripts/check.test.js')],
  ['the toolchain is the one CI checks with', node('scripts/toolchain.js')],
  ['the crates a format takes at once', node('scripts/format.test.js')],
  ['format', () => format(true)],
  ['lint', run(cargo, [
    'clippy', '--workspace', '--all-targets', '--', '-D', 'warnings'
  ])],
  ['tests', run(cargo, ['test', '--workspace'])],
  ...(WINDOWS
    ? [['editor in a real webview', run(cargo, [
        'test', '--workspace', '--', '--ignored', '--test-threads=1'
      ])]]
    : []),
  ['markdown', node('scripts/lib/markdown.test.js')],
  ['scripts', node('scripts/test.js')],
  ['the Windows setup', node('scripts/setup-windows.test.js')],
  ['licences', node('scripts/licences.test.js')],
  ['the played sounds', node('scripts/played-sounds.test.js')],
  ['every licence allows shipping', node('scripts/licences.js')],
  ['the setup reads what the release packs', node('scripts/setup.test.js')],
  ['the setup\'s page', node('setup/ui/test.js')],
  ['the page', node('kit/ui/test.js')],
  ['a limiter\'s page', node('kit/ui/limit.test.js')],
  ['one tone made like another', node('kit/ui/tone.test.js')],
  ['a sound file read', node('kit/ui/sound-file.test.js')],
  ['a sound brought in by the page', node('kit/ui/sound.test.js')],
  ['the rest of the page, on the gallery', node('kit/ui/gallery.test.js')],
  ['each plugin\'s own page', pages],
  ['what may leave a capture', node('scripts/captures.test.js')],
  ['the benchmark rule', node('scripts/benchmarks.test.js')],
  ['held to the best of the field', node('scripts/benchmarks.js')],
  ['changelogs', node('scripts/changelog.test.js')],
  ['every change is written down', node('scripts/changelog.js')],
  ['the rule on naming other products', node('scripts/names.test.js')],
  ['nothing that ships names another product', node('scripts/names.js')],
  ['manuals', docs],
  ['scenes', scenes]
]

// What a newer Rust may judge otherwise than CI's does. CI runs the
// pinned one, so there nothing is ever left.
const JUDGED_BY_RUST = ['format', 'lint']
export const isLeftToCi = (name, newer) =>
  newer && JUDGED_BY_RUST.includes(name)

const main = async () => {
  const { want, have } = versions()
  const newer = isNewer(want, have)
  const left = []
  for (const [name, step] of STEPS) {
    console.log(`\ncheck: ${name}`)
    if (await step()) continue
    if (!isLeftToCi(name, newer)) {
      console.error(`\ncheck: failed at: ${name}`)
      return 1
    }
    left.push(name)
  }
  console.log('\ncheck: all passed' +
    (left.length ? `, but for ${left.join(' and ')}` : ''))
  if (left.length) {
    console.log(`check: ${left.join(' and ')} failed under Rust ${have}, and ` +
      `CI judges by ${want}. Put right what is said of your own code, in ` +
      'words the older one knows, and say the rest in the pull request')
  }
  if (!WINDOWS) {
    console.log('check: the WebView2 editor tests were skipped: ' +
      'they run on Windows only, in CI')
  }
  return 0
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exitCode = await main()
}
