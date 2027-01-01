// The scripts' own tests: the parts that decide what gets made,
// checked and released.

import test from 'mvt'
import {
  mkdtempSync, mkdirSync, readFileSync, rmSync, cpSync, existsSync,
  writeFileSync
} from 'node:fs'
import { spawnSync } from 'node:child_process'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { layout, userFolders } from './bundle.js'
import {
  EM_DASH, EN_DASH, checkImages, checkNovelty, checkSettings, findDashes,
  imagesShown, sectionsOf
} from './docs.js'
import { browserPath, readActivePort } from './lib/browser.js'
import { inLanes } from './lib/lanes.js'
import {
  KEBAB, ROOT, displayName, exampleOf, exampleProblems, examplesIn, manifest,
  pageTests, pascal, pending, plugins, ships, snake, tagOf, versionOf
} from './lib/plugins.js'
import { classId, create, rewrite } from './new.js'
import {
  FORMATS, notes, releaseArgs, releaseEach, releasesFrom, setupNotes, zip, zipEntries, zipName
} from './release.js'
import { programOf } from './shots.js'

test('finds every em and en dash by line', (assert) => {
  const text = `fine - line\nan em${EM_DASH}dash\n\n2${EN_DASH}3 and ${EM_DASH}`

  assert.deepEqual(findDashes('a.md', text), [
    'a.md:2 has an em dash',
    'a.md:4 has an em dash',
    'a.md:4 has an en dash'
  ])
  assert.deepEqual(findDashes('a.md', 'plain - text'), [])
})

test('a manual, its pictures and its scenes must agree', (assert) => {
  const manual = '![One](images/one.png)\n\n![Two](images/two-b.png)\n' +
    '![One again](images/one.png) and [a link](images/not-shown.png)'

  assert.deepEqual(imagesShown(manual), ['one', 'two-b'])
  assert.deepEqual(checkImages(['one'], ['one'], ['one']), [])
  assert.deepEqual(checkImages(['one', 'gone'], ['one', 'spare'], ['one', 'new']), [
    'the manual shows images/gone.png, which is not there',
    'images/spare.png is in no part of the manual',
    'images/spare.png has no scene that makes it',
    'scene new has no picture yet: npm run shots'
  ])
})

test('the manual must name every setting as a host does', (assert) => {
  const manual = '**Drive** pushes it. Tone is mentioned, not described.'

  assert.deepEqual(checkSettings(['Drive'], manual), [])
  assert.deepEqual(checkSettings(['Drive', 'Tone'], manual), [
    'the manual does not describe the setting **Tone**'
  ])
})

test('a plugin that ships says what is new about it', (assert) => {
  const full = '# X\n\n## What is new\n\nIt folds time.\n\n' +
    '## Nearest existing things\n\n- A: differs.\n\n## Where I looked\n\nKVR.\n' +
    '\n## Against the best of its kind\n\nWorse on presets.\n'
  const thin = '# X\n\n## What is new\n\nTODO: say\n\n## Where I looked\n\nKVR.'

  assert.deepEqual(sectionsOf(full)['What is new'], 'It folds time.')
  assert.deepEqual(checkNovelty(full), [])
  assert.deepEqual(checkNovelty(null), ['there is no NOVELTY.md'])
  assert.deepEqual(checkNovelty(thin), [
    'NOVELTY.md says nothing under "What is new"',
    'NOVELTY.md says nothing under "Nearest existing things"',
    'NOVELTY.md says nothing under "Against the best of its kind"'
  ])
})

test('a manifest says its version and whether it ships', (assert) => {
  const shipped = '[package]\nname = "a"\nversion = "1.2.3"\n\n[lib]\n'
  const held = `${shipped}\n[package.metadata.kit]\nrelease = false\n`

  assert.is(versionOf(shipped), '1.2.3')
  assert.true(ships(shipped))
  assert.false(ships(held))
  assert.true(ships(`${shipped}\n[package.metadata.kit]\nrelease = true\n`))
  assert.false(ships(manifestOf('template')))
})

const manifestOf = (plugin) =>
  readFileSync(join(ROOT, 'plugins', plugin, 'Cargo.toml'), 'utf8')

test('only shipped plugins with an untagged version are pending', (assert) => {
  const toml = (version, extra = '') =>
    `[package]\nname = "x"\nversion = "${version}"\n${extra}`
  const manifests = {
    fresh: toml('0.1.0'),
    done: toml('0.1.0'),
    bumped: toml('0.2.0'),
    held: toml('0.1.0', '[package.metadata.kit]\nrelease = false\n')
  }
  const tagged = ['done-v0.1.0', 'bumped-v0.1.0']

  assert.deepEqual(pending(Object.keys(manifests), manifests, tagged), [
    { name: 'fresh', version: '0.1.0' },
    { name: 'bumped', version: '0.2.0' }
  ])
  assert.is(tagOf('tape-bloom', '0.1.0'), 'tape-bloom-v0.1.0')
})

test('names: kebab for folders, snake and Pascal for code', (assert) => {
  const good = ['bloom', 'tape-bloom', 'x2', 'a-1-b']
  const bad = ['', 'Tape', 'tape_bloom', '-tape', 'tape-', 'tape--bloom', '2x']

  good.forEach((name) => assert.true(KEBAB.test(name)))
  bad.forEach((name) => assert.false(KEBAB.test(name)))
  assert.is(snake('tape-bloom'), 'tape_bloom')
  assert.is(pascal('tape-bloom'), 'TapeBloom')
  assert.is(displayName('  name: "Tape Bloom",\n  vendor: "x"'), 'Tape Bloom')
})

test('each plugin names its examples after itself, so none overwrite another', (assert) => {
  const own = (name) => ['spec', 'demo'].map((kind) =>
    `[[example]]\nname = "${exampleOf(name, kind)}"\npath = "examples/${kind}.rs"\n`
  ).join('\n')
  const bare = '[[example]]\nname = "spec"\npath = "examples/spec.rs"\n'

  assert.deepEqual(examplesIn(own('a')), ['a-spec', 'a-demo'])
  assert.deepEqual(exampleProblems({ a: own('a'), b: own('b') }), [])
  assert.deepEqual(exampleProblems({ a: bare, b: bare }), [
    'a: declares no example "a-spec"',
    'a: declares no example "a-demo"',
    'b: declares no example "b-spec"',
    'b: declares no example "b-demo"',
    'example "spec" is declared by more than one plugin'
  ])
  assert.deepEqual(exampleProblems({ a: own('a'), b: own('a') }), [
    'b: declares no example "b-spec"',
    'b: declares no example "b-demo"',
    'example "a-spec" is declared by more than one plugin',
    'example "a-demo" is declared by more than one plugin'
  ])
})

test('no two plugins in the repo share an example', (assert) => {
  const manifests = Object.fromEntries(
    plugins().map((name) => [name, manifest(name)]))

  assert.deepEqual(exampleProblems(manifests), [])
})

test('a class id is four words as the spec writes them', (assert) => {
  const bytes = Buffer.from('9c1e52a74b3d4f108e6a2d915c07b3f4', 'hex')

  assert.is(classId(bytes),
    '[0x9C1E_52A7, 0x4B3D_4F10, 0x8E6A_2D91, 0x5C07_B3F4]')
  assert.not(classId(), classId())
})

test('a new plugin is the template under its own names', (assert) => {
  const about = {
    name: 'tape-bloom',
    display: 'Tape Bloom',
    instrument: false,
    ids: ['[1, 2, 3, 4]', '[5, 6, 7, 8]']
  }
  const lib = readFileSync(join(ROOT, 'plugins/template/src/lib.rs'), 'utf8')
  const made = rewrite(lib, about)

  assert.contains(made, 'name: "Tape Bloom"')
  assert.contains(made, 'clap_id: "dev.doesdev.tape-bloom"')
  assert.contains(made, 'vst3_processor: [1, 2, 3, 4]')
  assert.contains(made, 'vst3_controller: [5, 6, 7, 8]')
  assert.contains(made, 'pub struct TapeBloom')
  assert.contains(made, 'kit_clap::export!(TapeBloom);')
  assert.doesNotContain(made, 'Template')
  assert.doesNotContain(made, 'dev.doesdev.template')

  const toml = rewrite(manifestOf('template'), about)
  assert.contains(toml, 'name = "tape-bloom"')
  assert.deepEqual(examplesIn(toml), ['tape-bloom-spec', 'tape-bloom-demo'])
  assert.true(ships(toml))
  const suite = rewrite('kit_test::suite!(template::Template);', about)
  assert.is(suite, 'kit_test::suite!(tape_bloom::TapeBloom);')

  const synth = rewrite(lib, { ...about, instrument: true })
  assert.contains(synth, 'role: Role::Instrument')
  assert.contains(synth, 'midi_in: true')
  assert.contains(synth, 'audio_in: 0')
})

test('new makes the folder, and refuses a bad or taken name', (assert) => {
  const root = mkdtempSync(join(tmpdir(), 'kit-new-'))
  try {
    cpSync(join(ROOT, 'plugins', 'template'), join(root, 'plugins', 'template'), {
      recursive: true
    })
    const dir = create('tape-bloom', 'Tape Bloom', { root })
    const novelty = readFileSync(join(dir, 'NOVELTY.md'), 'utf8')

    assert.true(existsSync(join(dir, 'src', 'lib.rs')))
    assert.false(existsSync(join(dir, 'docs', 'images')))
    assert.is(checkNovelty(novelty).length, 4)
    assert.throws(() => create('tape-bloom', 'Tape Bloom', { root }))
    assert.throws(() => create('Tape Bloom', 'Tape Bloom', { root }))
    assert.throws(() => create('other', '', { root }))
  } finally {
    rmSync(root, { recursive: true, force: true })
  }
})

test('a new plugin starts at 0.1.0, whatever the template is at', (assert) => {
  const names = { name: 'tape-bloom', display: 'Tape Bloom', ids: ['', ''] }
  const cargo = '[package]\nname = "template"\nversion = "0.1.2"\n\n' +
    '[dependencies]\nkit = { version = "2.0.0" }\n'

  assert.is(rewrite(cargo, names), '[package]\nname = "tape-bloom"\n' +
    'version = "0.1.0"\n\n[dependencies]\nkit = { version = "2.0.0" }\n')
})

test('a release zip names its files with no ./ before them', (assert) => {
  // Windows' own zip handling shows an archive whose entries start
  // with ./ as empty: the first Undertow release was one.
  const root = mkdtempSync(join(tmpdir(), 'kit-zip-'))
  try {
    const stage = join(root, 'stage')
    mkdirSync(join(stage, 'Thing.vst3', 'Contents'), { recursive: true })
    mkdirSync(join(stage, 'demos'))
    writeFileSync(join(stage, 'LICENSE.txt'), 'MIT')
    writeFileSync(join(stage, 'Thing.vst3', 'Contents', 'Thing.vst3'), 'x')
    writeFileSync(join(stage, 'demos', 'one.wav'), 'y')
    // This platform's way, and Windows' way wherever bsdtar is found.
    const bsdtar = process.platform !== 'win32' &&
      spawnSync('bsdtar', ['--version']).status === 0
    const ways = [
      {}, ...(bsdtar ? [{ platform: 'win32', tar: 'bsdtar' }] : [])
    ]
    ways.forEach((way, i) => {
      const file = join(root, `thing-${i}.zip`)
      zip(stage, file, way)
      const names = zipEntries(readFileSync(file))
        .map((name) => name.replace(/\/$/, ''))
      const as = way.platform ?? process.platform

      assert.deepEqual(names.filter((n) => /^(\.\/|\/|\.$)/.test(n)), [],
        `${as}: ${names.join(', ')}`)
      for (const want of [
        'LICENSE.txt', 'Thing.vst3/Contents/Thing.vst3', 'demos/one.wav'
      ]) assert.true(names.includes(want), `${as}: no ${want}`)
    })
  } finally {
    rmSync(root, { recursive: true, force: true })
  }
})

test('work in lanes is all done, no more at once than asked', async (assert) => {
  let now = 0
  let most = 0
  const done = []
  const problems = await inLanes([1, 2, 3, 4, 5], 2, async (n) => {
    most = Math.max(most, ++now)
    await new Promise((resolve) => setTimeout(resolve, 5))
    now--
    done.push(n)
  })

  assert.deepEqual(problems, [])
  assert.deepEqual(done.sort(), [1, 2, 3, 4, 5])
  assert.is(most, 2)
})

test('once one lane fails, nothing new is started and it is said', async (assert) => {
  const begun = []
  const problems = await inLanes([1, 2, 3, 4, 5, 6], 2, async (n) => {
    begun.push(n)
    await new Promise((resolve) => setTimeout(resolve, 5))
    if (n === 2) throw new Error('two')
  })

  assert.deepEqual(problems.map((ex) => ex.message), ['two'])
  assert.true(begun.length < 6, `begun: ${begun.join(', ')}`)
})

test('the program a build made is found in what cargo said', (assert) => {
  const line = (name, executable) =>
    JSON.stringify({ target: { name }, executable })
  const said = [
    line('thing', null), line('thing-spec', '/t/thing-spec'),
    '{"reason":"build-finished","success":true}', ''
  ].join('\n')

  assert.is(programOf(said, 'thing-spec'), '/t/thing-spec')
  assert.is(programOf(said, 'thing'), null)
  assert.is(programOf('', 'thing-spec'), null)
})

test('a bundle is laid out as hosts expect', (assert) => {
  const win = layout('Tape Bloom', 'win32').vst3.replace(/\\/g, '/')
  const linux = layout('Tape Bloom', 'linux').vst3.replace(/\\/g, '/')
  const folders = userFolders('win32', { LOCALAPPDATA: 'L' })

  assert.is(win, 'Tape Bloom.vst3/Contents/x86_64-win/Tape Bloom.vst3')
  assert.is(linux, 'Tape Bloom.vst3/Contents/x86_64-linux/Tape Bloom.so')
  assert.is(layout('Tape Bloom', 'win32').clap, 'Tape Bloom.clap')
  assert.is(folders.vst3.replace(/\\/g, '/'), 'L/Programs/Common/VST3')
})

test('the setup says which formats it installs', (assert) => {
  const made = setupNotes(['Made 9 December 2026', 'Brimful 0.1.0'], 'abc')
  assert.contains(made, FORMATS)
  assert.true(made.indexOf(FORMATS) < made.indexOf('not code signed'))
})

test('release notes say what it is, what is new and how to install', (assert) => {
  const readme = '# Tape Bloom\n\n![x](y.png)\n\nA delay that blooms.\n\nMore.'
  const novelty = '## What is new\n\nIt blooms.\n\n## Where I looked\n\nKVR.'
  const made = notes('Tape Bloom', readme, novelty, 'tape-bloom-0.1.0.zip')

  assert.contains(made, '# Tape Bloom\n\nA delay that blooms.')
  assert.contains(made, '## What is new about it\n\nIt blooms.')
  assert.contains(made, 'Unzip `tape-bloom-0.1.0.zip`')
  assert.contains(made, 'releases/download/setup/dap-setup.exe')
  // Which formats and system it is for, up front, before what is new:
  // the first thing asked when it was first shown in public.
  assert.contains(made, 'A delay that blooms.\n\n' + FORMATS + '\n')
  assert.doesNotContain(notes('T', readme, null, 'z'), 'What is new')
  // What the version changed is quoted, ahead of what the plugin is
  // about, and left out where there is nothing to quote.
  const changed = '## What changed in 0.2.0\n\n- A freeze.'
  const told = notes('T', readme, novelty, 'z', changed)
  assert.contains(told, '- A freeze.')
  assert.true(told.indexOf('What changed') < told.indexOf('What is new'))
  assert.doesNotContain(notes('T', readme, novelty, 'z'), 'What changed')
  // A paragraph wrapped over lines is said whole, not cut at the first.
  const wrapped = '# T\n\nA delay that\nblooms.\n\nMore.'
  assert.contains(notes('T', wrapped, null, 'z'),
    '# T\n\nA delay that\nblooms.\n\n')
  assert.is(zipName('tape-bloom', '0.1.0', 'win32'),
    'tape-bloom-0.1.0-windows-x64.zip')
  const args = releaseArgs({
    out: 'o', file: 'o/a.zip', tag: 'tape-bloom-v0.1.0', name: 'Tape Bloom',
    version: '0.1.0'
  })
  assert.deepEqual(args.slice(0, 4),
    ['release', 'create', 'tape-bloom-v0.1.0', 'o/a.zip'])
  assert.is(args[args.indexOf('--title') + 1], 'Tape Bloom 0.1.0')
})

test('a tag with no release is still waiting for one', (assert) => {
  // GitHub made kit-ceiling-v0.5.0's tag and then failed at its release.
  const toml = '[package]\nversion = "0.5.0"\n'
  const manifests = { 'kit-ceiling': toml, brimful: toml }
  const listed = [
    { tag_name: 'brimful-v0.5.0', draft: false },
    { tag_name: 'kit-ceiling-v0.5.0', draft: true },
    { tag_name: 'setup', draft: false }
  ]
  const out = releasesFrom(listed.map((one) => JSON.stringify(one)).join('\n'))
  assert.deepEqual(out, ['brimful-v0.5.0', 'setup'])
  assert.deepEqual(pending(Object.keys(manifests), manifests, out), [
    { name: 'kit-ceiling', version: '0.5.0' }
  ])
  assert.deepEqual(releasesFrom(''), [])
})

test('a release that is refused does not hold up the ones after it', async (assert) => {
  const [done, said] = [[], []]
  const failed = await releaseEach(['a', 'b', 'c'], async (name) => {
    if (name === 'b') throw new Error('the notes are too long')
    done.push(name)
  }, (line) => said.push(line))
  assert.deepEqual(done, ['a', 'c'])
  assert.deepEqual(failed, ['b'])
  assert.deepEqual(said, ['release: b: the notes are too long'])
})

test('the browser is found, and its DevTools port read', (assert) => {
  const only = (path) => (candidate) => candidate === path

  assert.is(browserPath({ BROWSER: '/my/chrome' }, () => false), '/my/chrome')
  assert.is(browserPath({}, only('/usr/bin/chromium')), '/usr/bin/chromium')
  assert.is(browserPath({}, () => false), null)
  assert.is(readActivePort('9222\n/devtools/browser/abc\n'),
    'ws://127.0.0.1:9222/devtools/browser/abc')
  assert.is(readActivePort('nonsense'), null)
})

test('finds the page tests of the plugins that have them', (assert) => {
  const root = mkdtempSync(join(tmpdir(), 'kit-page-tests-'))
  const make = (name, files) => files.forEach((file) => {
    const path = join(root, 'plugins', name, file)
    mkdirSync(join(path, '..'), { recursive: true })
    writeFileSync(path, '')
  })
  try {
    make('has-one', ['Cargo.toml', 'ui/test.js'])
    make('has-none', ['Cargo.toml', 'ui/main.js'])
    make('not-a-crate', ['ui/test.js'])

    assert.deepEqual(pageTests(root),
      [join(root, 'plugins', 'has-one', 'ui', 'test.js')])
  } finally {
    rmSync(root, { recursive: true, force: true })
  }
})
