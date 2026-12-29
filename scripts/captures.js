// What Kit Introspect kept, for whoever works on the plugins
// (docs/captures.md).
//
//   npm run captures                     list them, newest first
//   npm run captures -- show [NAME]      what one says, and its files
//   npm run captures -- replay [NAME]    run it again through the plugin
//                                        as it is built today
//   npm run captures -- brief [NAME]     write what of it may go in the
//                                        repo, to ideas/captures
//
//   --words      a brief with what is a person's own to tell as well: the
//                note, and which plugins of other makers there were
//   --home PATH  where Captures is, in place of %APPDATA%/doesdev
//
// NAME is any part of a capture's name; without one it is the newest.
// A capture holds a person's sound, so none is ever committed: a brief
// is what is left without the sound, the pictures and the names.

import { spawnSync } from 'node:child_process'
import {
  existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync
} from 'node:fs'
import { homedir } from 'node:os'
import { join, relative } from 'node:path'
import { pathToFileURL } from 'node:url'
import { parseArgs } from 'node:util'
import { ROOT, pluginDir, plugins } from './lib/plugins.js'

const SCHEMA = 'dap-capture-1'
const BRIEFS = join('ideas', 'captures')

// Where the kit keeps a person's things (`kit::defaults::home`).
const homeOf = ({ APPDATA, XDG_CONFIG_HOME }) =>
  join(APPDATA || XDG_CONFIG_HOME || join(homedir(), '.config'), 'doesdev')

export const captures = (home) => {
  const all = join(home, 'Captures')
  if (!existsSync(all)) return []
  return readdirSync(all)
    .filter((name) => !name.startsWith('.') &&
      existsSync(join(all, name, 'capture.json')))
    .sort()
    .reverse()
    .map((name) => ({ name, dir: join(all, name) }))
}

export const picked = (all, name) =>
  all.find((one) => !name || one.name.includes(name)) || null

export const readCapture = (dir) =>
  JSON.parse(readFileSync(join(dir, 'capture.json'), 'utf8'))

export const lineOf = (name, { note, found = [] }) => {
  const wrong = found.filter((one) => one.wrong).length
  return [name, wrong && `${wrong} wrong`, note].filter(Boolean).join('  ')
}

// The plugin of ours that goes by this id, by its folder.
export const folderOf = (clapId, sources) => Object.keys(sources)
  .find((name) => sources[name].includes(`"${clapId}"`)) || null

const sourcesOf = () => Object.fromEntries(plugins().map((name) =>
  [name, readFileSync(join(pluginDir(name), 'src', 'lib.rs'), 'utf8')]))

const setOf = ({ settings = [] }) => settings
  .filter(({ moved }) => moved)
  .map(({ key, title, text }) => ({ key, title, text }))

const plugin = (one) => ({
  plugin: one.plugin, version: one.version, settings: setOf(one)
})

// Which of other makers' plugins a person has is theirs to tell, whether
// they described one or it was held and looked at.
const NOBODY = { plugin: 'one of another maker\'s' }

const whatOf = (words, what) => what.maker && !words
  ? { ...NOBODY, settings: [] }
  : { clap_id: what.clap_id, ...plugin(what) }

// Only what the plugins say of themselves, each part named here: what a
// later capture has more of stays out until it is added.
const stepOf = (words) => (step) => {
  if (step.kind === 'ours') return plugin(step)
  if (!words) return NOBODY
  const { name, maker, version, settings = [], notes } = step
  return {
    plugin: name,
    maker,
    version,
    settings: settings.map(({ title, text }) => ({ title, text })),
    notes
  }
}

// The plugin a setting was moved on is said by its name alone: what
// the capture calls it may have the track's.
const movedOf = (whose) => (moved) => ({
  plugin: whose[moved.uid] ?? null,
  key: moved.key,
  title: moved.title,
  from: moved.from_text,
  to: moved.to_text,
  did: moved.did?.said ?? null
})

// The numbers of those whose moves would tell which they are.
const strangersOf = ({ what, chain }) =>
  [what, ...(chain?.steps ?? [])]
    .filter(({ maker }) => maker)
    .map(({ uid }) => uid)

const whoseOf = ({ what, chain }) => Object.fromEntries(
  [what, ...(chain?.steps ?? [])]
    .filter(({ uid, plugin }) => uid && plugin)
    .map(({ uid, plugin }) => [uid, plugin]))

export const briefOf = (said, words = false) => ({
  schema: 'dap-brief-1',
  made: said.made,
  by: said.by,
  rate: said.rate,
  ...(words && said.note ? { note: said.note } : {}),
  what: whatOf(words, said.what),
  chain: said.chain?.steps?.map(stepOf(words)) ?? null,
  live: said.live && {
    loudness: said.live.loudness,
    true_peaks: said.live.true_peaks,
    cost: said.live.cost,
    curves: said.live.curves ?? null
  },
  test: said.test ?? null,
  points_hz: said.points_hz,
  moves: (said.moves ?? [])
    .filter(({ uid }) => words || !strangersOf(said).includes(uid))
    .map(movedOf(whoseOf(said))),
  host: said.host
    ? {
        host: said.host.host,
        format: said.host.format,
        record: said.host.record
      }
    : null,
  found: (said.found ?? []).map(({ kind, wrong, said }) =>
    ({ kind, wrong, said }))
})

// What a brief says first, for a reader.
export const briefText = (brief) => {
  const section = (title, lines) => lines.length
    ? ['', `## ${title}`, '', ...lines]
    : []
  const set = ({ settings }) => settings
    .map(({ title, text }) => `${title} ${text}`).join(', ')
  const step = (one, i) =>
    `${i + 1}. ${one.plugin}${set({ settings: one.settings ?? [] })
      .replace(/^(?=.)/, ': ')}`
  const move = ({ plugin, title, from, to, did }) =>
    `- ${plugin ? `${plugin}, ` : ''}${title}: ${from} to ${to}.${did ? ` ${did}` : ''}`
  return [
    `# ${[brief.what.plugin, brief.what.version].filter(Boolean).join(' ')}`,
    '',
    `Captured ${brief.made.slice(0, 10)} at ${brief.rate} Hz. The readings ` +
      'are in the file of the same name beside this one.',
    ...section('What was said of it', brief.note ? [brief.note] : []),
    ...section('Found', brief.found.map(({ kind, wrong, said }) =>
      `- ${wrong ? 'Wrong: ' : ''}${said} (\`${kind}\`)`)),
    ...section('Settings away from where they start',
      brief.what.settings.map(({ key, title, text }) =>
        `- ${title}: ${text} (\`${key}\`)`)),
    ...section('The chain', (brief.chain ?? []).map(step)),
    ...section('What was moved', brief.moves.map(move)),
    ...section('The host', brief.host
      ? [`${brief.host.host || 'One that gives no name'}, which had it as a ` +
          `${brief.host.format}. What it asked is in the readings, as a ` +
          'script to run again.']
      : []),
    ''
  ].join('\n')
}

// What running one again came to, in words.
export const againText = (again) => {
  if (again.trouble) return [`It cannot be run again: ${again.trouble}.`]
  const off = again.off_db
  const same = off.filter((db) => db === null).length
  const last = off[off.length - 1]
  return [
    same === off.length
      ? 'It comes out as it did, to the bit.'
      : `${same} of ${off.length} seconds come out as they did, to the bit.`,
    ...(same === off.length
      ? []
      : [
          `Off by, in dB against what came out, a second to each: ${
            off.map((db) => db === null ? 'same' : db.toFixed(1)).join(', ')}.`,
          'The first seconds are off for any plugin that remembers what it ' +
            `heard before them. The last says the most: ${
              last === null ? 'the same' : `${last.toFixed(1)} dB`}.`
        ]),
    ...(again.moved
      ? ['A second a setting was moved in is off a little: it glides by ' +
          'the host\'s blocks.']
      : []),
    `It is ${again.louder_db.toFixed(2)} dB louder than it was.`,
    ...(again.unplaced
      ? [`Settings moved ${again.unplaced} times at no known place: up to ` +
          'the last of them it was set otherwise.']
      : []),
    ...(again.keyed
      ? ['It has a sidechain, which a capture does not hold: with one in ' +
          'use this is not the same.']
      : []),
    'What it makes now is beside the rest, as now.wav.'
  ]
}

export const readAgain = (printed) => {
  const line = printed.split('\n').find((one) => /\bagain: \{/.test(one))
  return line ? JSON.parse(line.slice(line.indexOf('{'))) : null
}

const replay = ({ dir }) => {
  const { clap_id: clapId, maker } = readCapture(dir).what
  const folder = maker ? null : folderOf(clapId, sourcesOf())
  if (!folder) return ['It is of no plugin in this repo.', 1]
  const { stdout, status } = spawnSync(process.env.CARGO || 'cargo', [
    'test', '--release', '-p', folder, '--test', 'suite',
    'a_capture_run_again', '--', '--ignored', '--nocapture'
  ], {
    cwd: ROOT,
    encoding: 'utf8',
    env: { ...process.env, DAP_CAPTURE: dir },
    stdio: ['ignore', 'pipe', 'inherit']
  })
  const again = readAgain(stdout)
  if (status !== 0 || !again) return ['It could not be run.', 1]
  return [againText(again).join('\n'), again.trouble ? 1 : 0]
}

const show = ({ name, dir }) => [[
  readFileSync(join(dir, 'summary.md'), 'utf8'),
  dir,
  ...readdirSync(dir).map((file) => `  ${file}`),
  '',
  `Run it again: npm run captures -- replay ${name}`
].join('\n'), 0]

const brief = ({ dir }, { words }) => {
  const said = briefOf(readCapture(dir), words)
  const folder = said.what.clap_id?.split('.').pop() ?? 'another-makers'
  const stamp = said.made.replace(/:/g, '').replace(/Z$/, '')
  const at = join(ROOT, BRIEFS, `${stamp}-${folder}`)
  mkdirSync(join(ROOT, BRIEFS), { recursive: true })
  writeFileSync(`${at}.json`, `${JSON.stringify(said)}\n`)
  writeFileSync(`${at}.md`, briefText(said))
  return [`${relative(ROOT, at)}.md and .json: read them before they are ` +
    'committed.', 0]
}

const DO = { show, replay, brief }

const main = () => {
  const { values, positionals: [verb = 'list', name] } = parseArgs({
    allowPositionals: true,
    options: { words: { type: 'boolean' }, home: { type: 'string' } }
  })
  if (verb !== 'list' && !DO[verb]) {
    return [`captures: no "${verb}": list, show, replay or brief`, 2]
  }
  const home = values.home || homeOf(process.env)
  const all = captures(home)
  if (!all.length) return [`No captures in ${join(home, 'Captures')}.`, 0]
  if (verb === 'list') {
    return [all.map((one) => lineOf(one.name, readCapture(one.dir)))
      .join('\n'), 0]
  }
  const one = picked(all, name)
  if (!one) return [`captures: none is called "${name}"`, 1]
  const { schema } = readCapture(one.dir)
  if (schema !== SCHEMA) {
    return [`captures: "${one.name}" is a ${schema}, not a ${SCHEMA}`, 1]
  }
  return DO[verb](one, values)
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [said, code] = main()
  console.log(said)
  process.exitCode = code
}
