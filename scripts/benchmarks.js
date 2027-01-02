// `node scripts/benchmarks.js`: holds the kit and every plugin to the
// rule in docs/benchmarks.md. Each thing the kit does has an entry in
// kit/benchmarks.json naming who does it best, what they do, how the
// kit compares and the tests that prove it. Nothing is added to the
// kit without one, and "meets" is not claimed without a test.

import { readFileSync, existsSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { ROOT, pluginDir, plugins } from './lib/plugins.js'

export const VERDICTS = ['exceeds', 'meets', 'under']

// The seven things docs/design.md says the best editors share.
export const POINTS = [
  'picture', 'precision', 'compare', 'explains', 'fits', 'character',
  'presets'
]

// Exports that are parts, not things a person does.
const PARTS = ['h', 'icon', 'ICONS', 'helpFor', 'auto', 'control']

// What the kit's page builds: every export after the pure parts.
export const builders = (source) => {
  const dom = source.slice(source.indexOf('// ---- the DOM'))
  return [...dom.matchAll(/^export const (\w+)/gm)]
    .map((match) => match[1])
    .filter((name) => !PARTS.includes(name))
}

// The names of the tests in a test file.
export const testNames = (source) =>
  [...source.matchAll(/^test\('((?:[^'\\]|\\.)*)'/gm)]
    .map((match) => match[1].replace(/\\'/g, "'"))

const filled = (text) => typeof text === 'string' && text.trim().length > 0

const leaderProblems = (where, leaders) => [
  ...(Array.isArray(leaders) && leaders.length
    ? []
    : [`${where}: names no leader`]),
  ...(leaders ?? [])
    .filter((leader) => !filled(leader.who) || !filled(leader.does))
    .map(() => `${where}: a leader needs who and what they do`)
]

const DATE = /^\d{4}-\d{2}-\d{2}$/
// How long what is said of the leaders is taken as it stands: they ship
// new versions, and an entry that was right is not for ever.
const LONG = 180 * 24 * 60 * 60 * 1000

// The entries whose leaders were last looked up long before `now`, the
// one longest ago first.
export const longSince = (entries, now) => entries
  .filter(({ looked }) => Date.parse(now) - Date.parse(looked) > LONG)
  .sort((a, b) => Date.parse(a.looked) - Date.parse(b.looked))

// What a claim to exceed must have, past what one to meet must: nothing
// missing, leaders who were looked up and not remembered, and each
// thing none of them does with a test that shows it.
const exceedingProblems = (at, { gap, leaders, past }, tests) => {
  const extras = Array.isArray(past) ? past : []
  const all = leaders ?? []
  return [
    [filled(gap), 'nothing its leaders do can be missing, and it has a gap'],
    [all.length < 2, 'needs at least two leaders'],
    [!all.every(({ source }) => filled(source)), 'needs a source for each leader'],
    [!extras.length, 'needs `past`, what it does that none of them does'],
    [!extras.every(({ what, proof }) => filled(what) && tests.includes(proof)),
      'each thing in `past` needs a test of its own']
  ].filter(([wrong]) => wrong).map(([, why]) => `${at}: to exceed, ${why}`)
}

// Everything wrong with the kit's register, in words.
export const registerProblems = (register, built, tests) => {
  const entries = register.entries ?? []
  const covered = entries.flatMap((entry) => entry.covers ?? [])
  const ids = entries.map((entry) => entry.id)
  const twice = new Set(ids.filter((id, i) => ids.indexOf(id) !== i))
  const each = entries.flatMap((entry) => {
    const at = `kit: ${entry.id}`
    const proof = entry.proof ?? []
    const claims = entry.verdict !== 'under'
    return [
      ...(filled(entry.what) && filled(entry.ours)
        ? []
        : [`${at}: needs what it is and what ours does`]),
      ...(DATE.test(entry.looked ?? '')
        ? []
        : [`${at}: needs \`looked\`, when its leaders were last looked up`]),
      ...(VERDICTS.includes(entry.verdict)
        ? []
        : [`${at}: verdict is not one of ${VERDICTS.join(', ')}`]),
      ...leaderProblems(at, entry.leaders),
      ...(claims && !proof.length
        ? [`${at}: claims "${entry.verdict}" with no test to prove it`]
        : []),
      ...proof.filter((name) => !tests.includes(name))
        .map((name) => `${at}: no test is named "${name}"`),
      ...(entry.verdict === 'exceeds'
        ? exceedingProblems(at, entry, tests)
        : []),
      ...(entry.verdict === 'under' && !(filled(entry.gap) && filled(entry.next))
        ? [`${at}: under the bar, so it must say the gap and what is next`]
        : [])
    ]
  })
  return [
    ...built.filter((name) => !covered.includes(name))
      .map((name) => `kit: ${name} is built but no benchmark covers it`),
    ...covered.filter((name) => !built.includes(name))
      .map((name) => `kit: a benchmark covers ${name}, which is not built`),
    ...[...twice].map((id) => `kit: ${id}: has more than one entry`),
    ...each
  ]
}

// The tools every effect ships with where they make sense, and the
// call in a plugin's source that gives it each.
// Some are for a plugin of a kind: one that works on mid and side,
// models a valve or a transformer, or is worked by a sound (`follow`,
// for one with a sidechain). A plugin that is not of the kind says so
// in a few words.
export const TOOLS = {
  mix: 'kit::mix(',
  match: 'kit::level_match(',
  mid_side: ['kit::listen(', 'kit::listen_sides('],
  tube: 'kit::tube_bias(',
  transformer: 'kit::iron_drive(',
  quality: 'kit::oversampling(',
  levels: 'kit::level_link(',
  stereo: 'kit::sides_from(',
  bands: 'kit::band_count(',
  follow: 'kit::key_from(',
  eq: 'kit::eq_bands(',
  coil: 'kit::coil_drive(',
  // The owner's standing rule (`docs/quality.md`): a plugin that makes
  // anything cheaper while playing ships a When rendering setting that
  // starts at Best, and takes the full path in a render. A bend's own
  // and an equaliser's are that setting too.
  render: ['kit::render_best(', 'kit::render_quality(', 'kit::eq_render('],
  dither: 'kit::dither(',
  // The other half of that rule: a full path that is not a rate can
  // be played too, light until asked, so what a render will be can
  // be heard before it is made (`docs/quality.md`, "Playing it").
  played: 'kit::play_best(',
  // The kit gives sending to every plugin it exports, with nothing
  // written in the plugin (`docs/decisions/0017`), so what says a
  // plugin has it is that it is the kit's to run. Taking what is sent
  // comes with a sidechain in the same way.
  send: 'kit_vst3::export!(',
  sent: 'const KEY_IN: u32',
  // A sound a person brings in, kept with the song: for a plugin with a
  // voice of its own that a sound could be.
  brought: 'kit_sound::CARRIES',
  // The broad settings found from the song for a mark a person names
  // (`docs/decisions/0031`), for a plugin that brings a sound up to a
  // loudness.
  learn: 'kit::learn_aim('
}

// A plugin says of each tool either `true`, and then its source has
// it, or why it does not make sense here. This list is the standing
// order of `docs/daily-run.md`, "When the kit grows": a tool added to
// the kit is added here in the same change, and from then the check
// fails until every plugin in the line-up has answered for it.
const toolProblems = (at, sheet, source) => Object.entries(TOOLS)
  .flatMap(([tool, call]) => {
    const said = sheet.tools?.[tool]
    if (said === true) {
      const has = [call].flat().some((one) => source.includes(one)) ||
        source.includes(`"${tool}"`)
      return has ? [] : [`${at}: says it has ${tool}, but its source does not`]
    }
    return filled(said)
      ? []
      : [`${at}: tools.${tool} must be true, or say why it makes no sense here`]
  })

// Everything wrong with one plugin's comparison with its field.
export const pluginProblems = (name, sheet, source = '') => {
  const at = `${name}`
  if (!sheet) return [`${at}: has no benchmark.json`]
  return [
    ...toolProblems(at, sheet, source),
    ...(sheet.plugin === name
      ? []
      : [`${at}: benchmark.json is about "${sheet.plugin}": write this one's`]),
    ...(filled(sheet.kind) ? [] : [`${at}: does not say what kind it is`]),
    ...leaderProblems(at, sheet.leaders),
    ...((sheet.leaders ?? []).length >= 2
      ? []
      : [`${at}: names fewer than two of the best of its kind`]),
    ...POINTS.flatMap((point) => {
      const said = sheet.points?.[point]
      if (!said) return [`${at}: says nothing on ${point}`]
      return [
        ...(VERDICTS.includes(said.verdict)
          ? []
          : [`${at}: ${point} has no verdict`]),
        ...(filled(said.note) ? [] : [`${at}: ${point} has no note`])
      ]
    })
  ]
}

// The names of the tests in a Rust source file.
export const rustTestNames = (source) =>
  [...source.matchAll(/#\[test\]\s+(?:#\[[^\]]*\]\s+)*fn (\w+)/g)]
    .map((match) => match[1])

const read = (file) => readFileSync(join(ROOT, file), 'utf8')

// The kit's Rust tests a benchmark may name as proof.
const RUST = [
  'kit/core/tests/sends.rs', 'kit/core/src/board.rs',
  'kit/core/src/made.rs',
  'kit/core/src/everywhere.rs', 'kit/core/src/past.rs',
  'kit/core/src/song.rs', 'kit/core/src/glance.rs',
  'kit/webui/src/window.rs',
  'kit/core/src/send.rs', 'kit/webui/src/bridge.rs',
  'kit/store/tests/store.rs', 'kit/store-client/tests/front.rs',
  'setup/src/install.rs', 'kit/webui/src/choices.rs',
  'kit/webui/src/themes.rs', 'kit/webui/src/pitches.rs',
  'kit/dsp/src/widen.rs', 'kit/dsp/src/turned.rs',
  'plugins/stillwide/tests/sound.rs',
  'kit/clap/src/transport.rs', 'kit/vst3/src/transport.rs',
  'kit/test/tests/keeps.rs', 'kit/core/src/keep.rs', 'kit/core/src/side.rs',
  'kit/test/tests/several.rs',
  'kit/test/src/heard.rs', 'kit/test/src/words.rs', 'kit/core/src/aim.rs',
  'plugins/brimful/tests/learn.rs',
  'kit/core/src/runner.rs', 'kit/core/src/scope.rs',
  'kit/webui/src/presets.rs', 'kit/webui/src/feed.rs',
  'kit/webui/tests/brought.rs',
  'kit/vst3/src/connect.rs', 'kit/vst3/src/editor.rs',
  'kit/core/src/learn.rs', 'kit/core/src/state.rs',
  'kit/vst3/tests/host.rs', 'kit/clap/tests/host.rs',
  'kit/dsp/src/body.rs', 'kit/sound/src/sound.rs', 'kit/sound/tests/side.rs',
  'kit/dsp/src/rub.rs',
  'kit/webui/tests/dropped.rs',
  'kit/dsp/src/level_match.rs', 'kit/dsp/src/mid_side.rs',
  'kit/dsp/src/tube.rs', 'kit/dsp/src/transformer.rs',
  'kit/dsp/src/coupling.rs', 'kit/dsp/src/alone.rs',
  'kit/core/src/link.rs', 'kit/core/src/denormal.rs',
  'kit/test/tests/teeth.rs', 'kit/test/tests/again.rs', 'kit/test/src/lib.rs',
  'kit/core/src/look.rs', 'kit/probe/src/against.rs',
  'kit/probe/src/sweep.rs', 'kit/probe/src/tones.rs',
  'kit/probe/src/scan.rs',
  'kit/dsp/src/oversample.rs', 'kit/hold/tests/held.rs',
  'kit/hold/tests/leaving.rs', 'kit/hold/src/runs.rs',
  'kit/core/src/defaults.rs', 'kit/dsp/src/smooth.rs',
  'kit/dsp/src/mid_side.rs', 'kit/dsp/src/correlation.rs',
  'kit/core/src/param.rs', 'kit/dsp/src/bands.rs', 'kit/dsp/src/split.rs',
  'kit/core/src/runner.rs',
  'kit/core/src/scope.rs', 'kit/vst3/tests/host.rs', 'kit/clap/tests/host.rs',
  'kit/dsp/src/svf.rs', 'kit/webui/src/spread.rs', 'kit/dsp/src/follow.rs', 'kit/dsp/src/pitch.rs', 'kit/dsp/src/early.rs', 'kit/dsp/src/reverb.rs', 'kit/dsp/src/thicken.rs', 'kit/dsp/src/shift.rs',
  'kit/dsp/src/likeness.rs', 'kit/dsp/src/echoes.rs',
  'kit/dsp/src/still_pitch.rs', 'plugins/stillroom/tests/sound.rs',
  'kit/dsp/src/loudness.rs', 'kit/dsp/src/course.rs', 'kit/dsp/src/stillness.rs',
  'kit/dsp/src/least.rs', 'kit/dsp/src/held.rs', 'kit/dsp/src/wait.rs',
  'kit/dsp/src/eq.rs', 'kit/dsp/src/eq/linear.rs',
  'kit/dsp/src/eq/stands.rs', 'kit/dsp/src/eq/finds.rs',
  'kit/dsp/src/eq/old.rs', 'kit/dsp/src/eq/make_up.rs',
  'kit/dsp/src/eq/coils.rs', 'kit/dsp/src/eq/lifting.rs',
  'kit/dsp/src/eq/opened.rs', 'kit/dsp/src/eq/channel.rs',
  'plugins/kit-room/tests/sound.rs',
  'kit/dsp/src/inductor.rs', 'kit/dsp/src/arms.rs',
  'kit/dsp/src/circuit.rs', 'kit/dsp/src/metal.rs',
  'plugins/kit-eq/tests/sound.rs',
  'kit/core/src/eq.rs', 'kit/dsp/src/valve_loop.rs',
  'kit/dsp/src/transient.rs', 'kit/dsp/src/transient_split.rs',
  'kit/dsp/src/transient_reference.rs', 'kit/dsp/src/transient_ongoing.rs',
  'kit/dsp/src/transient_fit.rs', 'kit/dsp/src/ceiling.rs',
  'kit/dsp/src/band_ride.rs', 'kit/dsp/src/follower.rs',
  'kit/dsp/src/dither.rs', 'kit/dsp/src/frames.rs',
  'kit/dsp/src/level_pair.rs',
  'kit/dsp/src/two_lengths.rs', 'kit/dsp/src/partials.rs',
  'kit/dsp/src/habit.rs', 'kit/core/src/round.rs',
  'kit/clap/src/menu.rs', 'kit/vst3/src/menu.rs', 'kit/webui/src/hosted.rs',
  'kit/clap/src/gui.rs', 'kit/webui/src/drag.rs', 'kit/webui/src/sizes.rs',
  'kit/clap/tests/sized.rs', 'kit/vst3/tests/sized.rs',
  'kit/hold/tests/awkward.rs', 'kit/webui/src/songs/tests.rs',
  'plugins/kit-chain/tests/looked.rs', 'plugins/kit-chain/tests/sound.rs',
  'plugins/kit-chain/tests/crew.rs', 'plugins/kit-chain/tests/plays.rs',
  'plugins/kit-chain/tests/notes.rs',
  'plugins/kit-introspect/tests/sound.rs',
  'plugins/seating-plan/tests/sound.rs'
]

export const allProblems = () => {
  const register = JSON.parse(read('kit/benchmarks.json'))
  const tests = [
    ...['kit/ui/test.js', 'kit/ui/limit.test.js', 'kit/ui/tone.test.js',
      'kit/ui/sound-file.test.js', 'kit/ui/sound.test.js',
      'kit/ui/gallery.test.js', 'scripts/benchmarks.test.js', 'plugins/kit-chain/ui/test.js',
      'plugins/kit-introspect/ui/test.js']
      .flatMap((file) => testNames(read(file))),
    ...RUST.flatMap((file) => rustTestNames(read(file)))
  ]
  const sheets = plugins().flatMap((name) => {
    const file = join(pluginDir(name), 'benchmark.json')
    const sheet = existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : null
    const lib = join(pluginDir(name), 'src', 'lib.rs')
    const source = existsSync(lib) ? readFileSync(lib, 'utf8') : ''
    return pluginProblems(name, sheet, source)
  })
  return {
    register,
    problems: [
      ...registerProblems(register, ['kit/ui/kit.js', 'kit/ui/limit.js',
        'kit/ui/sound.js']
        .flatMap((file) => builders(read(file))), tests),
      ...sheets
    ]
  }
}

const main = () => {
  const { register, problems } = allProblems()
  problems.forEach((problem) => console.error(`benchmarks: ${problem}`))
  const count = (verdict) =>
    register.entries.filter((entry) => entry.verdict === verdict).length
  const unsourced = register.entries
    .flatMap((entry) => entry.leaders)
    .filter((leader) => !leader.source).length
  console.log(`benchmarks: ${register.entries.length} in the kit: ` +
    VERDICTS.map((verdict) => `${count(verdict)} ${verdict}`).join(', '))
  register.entries.filter((entry) => entry.verdict === 'under')
    .forEach((entry) => console.log(`benchmarks: under: ${entry.id}: ${entry.gap}`))
  if (unsourced) {
    console.log(`benchmarks: ${unsourced} claims about leaders rest on memory, ` +
      'not a source: check each when its control is next touched')
  }
  const old = longSince(register.entries, new Date().toISOString())
  if (old.length) {
    console.log(`benchmarks: ${old.length} not looked up for half a year, ` +
      `longest ago first: ${old.map(({ id }) => id).join(', ')}`)
  }
  return problems.length ? 1 : 0
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exitCode = main()
}
