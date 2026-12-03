// The setup's page, in a headless browser over a stand-in for the
// setup: what it draws from what it is told, and what it says back.
// What it is told here is what the real setup says, asked on the
// command line, so the page and the setup cannot drift apart.

import test from 'mvt'
import { execFileSync } from 'node:child_process'
import {
  mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync
} from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { withBrowser } from '../../scripts/lib/browser.js'
import { ROOT } from '../../scripts/lib/plugins.js'
import { packOf } from '../../scripts/setup.js'
import { ticking } from './setup.js'

const HERE = import.meta.dirname
const read = (name) => readFileSync(join(HERE, name), 'utf8')

// The page as one file, with a stand-in `ipc` that keeps what is said.
export const standIn = () => read('index.html')
  .replace(
    '<link rel="stylesheet" href="fonts.css">',
    `<style>${readFileSync(join(ROOT, 'kit', 'ui', 'fonts.css'), 'utf8')}</style>`
  )
  .replace(
    '<link rel="stylesheet" href="setup.css">',
    `<style>${read('setup.css')}</style>`
  )
  .replace(
    '<script type="module" src="setup.js"></script>',
    '<script>window.said = []; window.ipc = { postMessage: (m) => ' +
    `window.said.push(JSON.parse(m)) }</script>
    <script type="module">${read('setup.js')}</script>`
  )

const plugin = (id, name, version, about) => ({
  id, name, version, about, library: Buffer.from(`${id} ${version}`)
})

// A machine with two of four installed, one of them behind: the real
// setup's own account of it.
export const scene = () => {
  const dir = mkdtempSync(join(tmpdir(), 'dap-setup-page-'))
  const cli = (args) => execFileSync(
    process.env.CARGO || 'cargo',
    ['run', '-q', '-p', 'dap-setup', '--bin', 'dap-setup-cli', '--', ...args],
    { cwd: ROOT, encoding: 'utf8' }
  ).trim()
  const local = join(dir, 'local')
  const old = join(dir, 'old.dappack')
  writeFileSync(old, packOf([
    plugin('lodestone', 'Lodestone', '0.3.0', ''),
    plugin('shiver', 'Shiver', '0.2.1', '')
  ], '2026-11-20'))
  cli(['--install', '--pack', old, '--local', local])
  const now = join(dir, 'now.dappack')
  writeFileSync(now, packOf([
    plugin('stillroom', 'Stillroom', '0.1.3',
      'A reverb whose room grows while the note holds still.'),
    plugin('grit-iron', 'Grit Iron', '0.1.1',
      'A transformer whose core crackles.'),
    plugin('shiver', 'Shiver', '0.2.1',
      'A valve whose grid is shaken by its own loudspeaker.'),
    plugin('lodestone', 'Lodestone', '0.3.1',
      'A transformer whose core remembers the last hit.')
  ], '2026-12-03'))
  const state = (ticked) => JSON.parse(cli([
    '--state', '--pack', now, '--local', local,
    ...(ticked ? ['--ticked', ticked.join(',')] : [])
  ]))
  const made = {
    first: state(),
    all: state(['stillroom', 'grit-iron', 'shiver', 'lodestone']),
    fewer: state(['stillroom', 'lodestone'])
  }
  rmSync(dir, { recursive: true, force: true })
  return made
}

const DONE = {
  kind: 'done',
  title: 'Done, with one left over',
  rows: [
    { name: 'Grit Iron', said: 'Installed 0.1.1', why: null },
    { name: 'Lodestone', said: 'Updated to 0.3.1', why: null },
    {
      name: 'Stillroom',
      said: 'Not done',
      why: 'Stillroom.vst3 is in use. Close the host that has Stillroom ' +
        'open, then run Setup again.'
    }
  ],
  folders: {
    vst3: 'C:\\Users\\you\\AppData\\Local\\Programs\\Common\\VST3',
    clap: 'C:\\Users\\you\\AppData\\Local\\Programs\\Common\\CLAP'
  }
}

// Opens the page in `browser` at the window's size; `dark` for the
// dark theme.
export const openPage = async (browser, dir, dark = false) => {
  const file = join(dir, `setup-${dark ? 'dark' : 'light'}.html`)
  writeFileSync(file, standIn())
  const tab = await browser.open()
  await tab.send('Emulation.setDeviceMetricsOverride', {
    width: 760, height: 720, deviceScaleFactor: 2, mobile: false
  })
  await tab.send('Emulation.setEmulatedMedia', {
    features: [{
      name: 'prefers-color-scheme', value: dark ? 'dark' : 'light'
    }]
  })
  await tab.goto(pathToFileURL(file).href)
  return tab
}

export const tell = (tab, msg) =>
  tab.evaluate(`window.dap.told(${JSON.stringify(msg)}); true`)

export const shot = async (tab, file) => {
  const { data } = await tab.send('Page.captureScreenshot', { format: 'png' })
  writeFileSync(file, Buffer.from(data, 'base64'))
}

test('one box changing leaves the others as they were', (assert) => {
  const rows = [
    { id: 'a', ticked: true }, { id: 'b', ticked: false },
    { id: 'c', ticked: true }
  ]
  assert.deepEqual(ticking(rows, 'b', true), ['a', 'b', 'c'])
  assert.deepEqual(ticking(rows, 'a', false), ['c'])
})

test('the page draws what the setup says and says what is clicked', async (
  assert
) => {
  const told = scene()
  const dir = mkdtempSync(join(tmpdir(), 'dap-setup-page-'))
  await withBrowser(async (browser) => {
    const tab = await openPage(browser, dir)
    const said = () => tab.evaluate('window.said')
    const text = (sel) => tab.evaluate(
      `[...document.querySelectorAll(${JSON.stringify(sel)})]` +
      '.map((n) => n.textContent)'
    )
    assert.deepEqual(await said(), [{ do: 'ready' }])

    // Opened on a machine that has two: only those two are ticked,
    // and the one that is behind will update.
    await tell(tab, { kind: 'state', ...told.first })
    assert.deepEqual(await text('.name'), [
      'Stillroom', 'Grit Iron', 'Shiver', 'Lodestone'
    ])
    assert.deepEqual(await text('.will'), [
      'Not installed', 'Not installed', 'Up to date', 'Will update'
    ])
    assert.deepEqual(await text('.version'), [
      '0.1.3', '0.1.1', '0.2.1', '0.3.0 to 0.3.1'
    ])
    assert.is(await tab.evaluate('go.textContent'), 'Update 1')
    assert.is(await tab.evaluate('go.disabled'), false)
    assert.is(
      await tab.evaluate('made.textContent'),
      'Setup, 3 December 2026. A new plugin every day, on one kit.'
    )

    // Ticking one says so, with every tick as it now stands.
    await tab.evaluate(
      'document.querySelectorAll(".row input")[0].click(); true'
    )
    assert.deepEqual((await said()).at(-1), {
      do: 'plan', ticked: ['stillroom', 'shiver', 'lodestone'], system: false
    })
    await tab.evaluate('document.getElementById("all").click(); true')
    assert.deepEqual((await said()).at(-1).ticked, [
      'stillroom', 'grit-iron', 'shiver', 'lodestone'
    ])
    await tell(tab, { kind: 'state', ...told.all })
    assert.is(await tab.evaluate('go.textContent'), 'Install 2, update 1')

    // Unticking an installed plugin is said in red before it is done.
    await tell(tab, { kind: 'state', ...told.fewer })
    assert.is(await tab.evaluate('go.textContent'), 'Install 1, update 1, remove 1')
    assert.deepEqual(await text('.will.alarm'), ['Will be removed'])

    // The Common Files tick goes with whatever is said next.
    await tab.evaluate('document.getElementById("system").click(); true')
    assert.is((await said()).at(-1).system, true)

    // The button says what it is doing and cannot be pressed twice.
    await tab.evaluate('go.click(); true')
    assert.is((await said()).at(-1).do, 'apply')
    assert.is(await tab.evaluate('go.disabled'), true)
    assert.is(await tab.evaluate('go.textContent'), 'Working')

    await tell(tab, DONE)
    assert.is(await tab.evaluate('choose.hidden'), true)
    assert.is(await tab.evaluate('title.textContent'), 'Done, with one left over')
    assert.deepEqual(await text('#outcomes .why'), [DONE.rows[2].why])
    await tab.evaluate('document.getElementById("folder").click(); true')
    await tab.evaluate('document.getElementById("close").click(); true')
    assert.deepEqual((await said()).slice(-2).map((m) => m.do), [
      'folder', 'close'
    ])
    assert.deepEqual(tab.errors, [])

    // Nothing to do: the button says so and cannot be pressed.
    const idle = await openPage(browser, dir)
    await tell(idle, { kind: 'state', ...told.first, button: null })
    assert.is(await idle.evaluate('go.textContent'), 'Nothing to do')
    assert.is(await idle.evaluate('go.disabled'), true)
  })
  rmSync(dir, { recursive: true, force: true })
})

// `node setup/ui/test.js --shots DIR` also writes the window's four
// pictures there: choosing and done, light and dark.
const shotsAt = process.argv.indexOf('--shots')
if (shotsAt > 0) {
  test('the pictures are taken', async (assert) => {
    const out = process.argv[shotsAt + 1]
    mkdirSync(out, { recursive: true })
    const told = scene()
    const dir = mkdtempSync(join(tmpdir(), 'dap-setup-shots-'))
    await withBrowser(async (browser) => {
      for (const dark of [false, true]) {
        const theme = dark ? 'dark' : 'light'
        const tab = await openPage(browser, dir, dark)
        await tell(tab, { kind: 'state', ...told.fewer })
        await shot(tab, join(out, `setup-choose-${theme}.png`))
        await tell(tab, DONE)
        await shot(tab, join(out, `setup-done-${theme}.png`))
      }
    })
    rmSync(dir, { recursive: true, force: true })
    assert.truthy(true)
  })
}
