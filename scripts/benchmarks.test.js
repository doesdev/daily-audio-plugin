// The benchmark rule's own teeth: each way of falling short is caught.

import test from 'mvt'
import {
  POINTS, TOOLS, builders, longSince, pluginProblems, registerProblems,
  rustTestNames, testNames
} from './benchmarks.js'

const leader = { who: 'The best one', does: 'It well', source: null }
const good = {
  id: 'a',
  looked: '2026-12-26',
  what: 'A thing',
  covers: ['value'],
  leaders: [leader],
  ours: 'The same',
  verdict: 'meets',
  proof: ['it works']
}
const problems = (entry, built = ['value'], tests = ['it works']) =>
  registerProblems({ entries: [entry] }, built, tests)

test('a sound register has nothing wrong with it', (assert) => {
  assert.deepEqual(problems(good), [])
})

test('each way a register falls short is said', (assert) => {
  const cases = [
    [{ ...good, proof: [] }, 'claims "meets" with no test'],
    [{ ...good, proof: ['it sings'] }, 'no test is named "it sings"'],
    [{ ...good, leaders: [] }, 'names no leader'],
    [{ ...good, leaders: [{ who: 'X' }] }, 'who and what they do'],
    [{ ...good, verdict: 'fine' }, 'verdict is not one of'],
    [{ ...good, verdict: 'under', proof: [] }, 'must say the gap'],
    [{ ...good, ours: '' }, 'what ours does'],
    [{ ...good, looked: undefined }, 'when its leaders were last looked up'],
    [{ ...good, looked: 'in May' }, 'when its leaders were last looked up'],
    [{ ...good, covers: [] }, 'value is built but no benchmark covers it'],
    [{ ...good, covers: ['value', 'dial'] }, 'covers dial, which is not built']
  ]

  cases.forEach(([entry, want]) => assert.true(
    problems(entry).some((said) => said.includes(want)), want
  ))
})

test('exceeding is claimed only with nothing missing and each extra shown', (
  assert
) => {
  const from = { ...leader, source: 'https://maker.example/manual' }
  const best = {
    ...good,
    verdict: 'exceeds',
    leaders: [from, { ...from, who: 'The other one' }],
    past: [{ what: 'It hums as well', proof: 'it hums' }]
  }
  const tests = ['it works', 'it hums']
  const said = (entry) => problems(entry, ['value'], tests).join()
  const cases = [
    [{ ...best, gap: 'It has no x' }, 'nothing its leaders do can be missing'],
    [{ ...best, leaders: [from] }, 'at least two leaders'],
    [{ ...best, leaders: [from, leader] }, 'a source for each leader'],
    [{ ...best, past: undefined }, 'what it does that none of them does'],
    [{ ...best, past: [{ what: 'It hums' }] }, 'a test of its own'],
    [{ ...best, past: [{ what: 'It hums', proof: 'it sings' }] },
      'a test of its own']
  ]

  assert.is(said(best), '')
  cases.forEach(([entry, want]) => assert.true(
    said(entry).includes(want), want
  ))
})

test('one thing has one entry', (assert) => {
  const twice = { entries: [good, { ...good, covers: [] }] }

  assert.deepEqual(registerProblems(twice, ['value'], ['it works']),
    ['kit: a: has more than one entry'])
})

test('entries whose leaders have not been looked up for long are told', (assert) => {
  const at = (id, looked) => ({ ...good, id, looked })
  const entries = [
    at('new', '2026-12-20'), at('old', '2026-06-01'), at('older', '2026-01-05')
  ]

  assert.deepEqual(longSince(entries, '2026-12-26').map(({ id }) => id),
    ['older', 'old'])
  assert.deepEqual(longSince(entries, '2026-07-01').map(({ id }) => id), [])
})

test('under the bar is allowed when it says the gap and what is next', (assert) => {
  const under = { ...good, verdict: 'under', proof: [], gap: 'No x', next: 'Do x' }

  assert.deepEqual(problems(under), [])
})

test('the kit\'s builders and its tests are read from their source', (assert) => {
  const source = `export const clamp = 1
// ---- the DOM
export const h = 1
export const value = 1
const hidden = 1
export const pad = 1`
  const tests = `test('a thing works', () => {})
test('it\\'s fine', async () => {})`

  assert.deepEqual(builders(source), ['value', 'pad'])
  assert.deepEqual(testNames(tests), ['a thing works', "it's fine"])
  assert.deepEqual(rustTestNames(`
    #[test]
    fn it_fades() {}
    #[test]
    #[ignore = "slow"]
    fn it_waits() {}
    fn helper() {}`), ['it_fades', 'it_waits'])
})

test('a plugin answers on all seven points against two leaders', (assert) => {
  const points = Object.fromEntries(
    POINTS.map((point) => [point, { verdict: 'meets', note: 'Yes' }]))
  const none = 'It has none'
  const tools = {
    mix: true,
    match: 'An instrument: nothing comes in to match',
    mid_side: none,
    tube: none,
    transformer: none,
    quality: none,
    levels: none,
    stereo: none,
    bands: none,
    follow: none,
    eq: none,
    coil: none,
    render: none,
    dither: none,
    played: none,
    send: none,
    sent: none,
    brought: none,
    learn: none
  }
  const sheet = {
    plugin: 'echo', kind: 'Delay', leaders: [leader, leader], points, tools
  }
  const source = 'kit::mix(3),'
  const says = (changed, want) => assert.true(
    pluginProblems('echo', changed).some((said) => said.includes(want)), want)

  assert.deepEqual(pluginProblems('echo', sheet, source), [])
  says(null, 'has no benchmark.json')
  says({ ...sheet, plugin: 'template' }, 'is about "template"')
  says({ ...sheet, leaders: [leader] }, 'fewer than two')
  says({ ...sheet, points: { ...points, picture: undefined } }, 'nothing on picture')
  says({ ...sheet, points: { ...points, presets: { verdict: 'under' } } },
    'presets has no note')
})

test('a plugin ships a mix and a level match, or says why not', (assert) => {
  const points = Object.fromEntries(
    POINTS.map((point) => [point, { verdict: 'meets', note: 'Yes' }]))
  const rest = {
    mid_side: 'No',
    tube: 'No',
    transformer: 'No',
    quality: 'No',
    levels: 'No',
    stereo: 'No',
    bands: 'No',
    follow: 'No',
    eq: 'No',
    coil: 'No',
    render: 'No',
    dither: 'No',
    played: 'No',
    send: 'No',
    sent: 'No',
    brought: 'No',
    learn: 'No'
  }
  const sheet = (tools) => ({
    plugin: 'echo',
    kind: 'Delay',
    leaders: [leader, leader],
    points,
    tools: tools && { ...rest, ...tools }
  })
  const both = 'kit::mix(3), kit::level_match(8),'
  const said = (tools, source) => pluginProblems('echo', sheet(tools), source)

  assert.deepEqual(said({ mix: true, match: true }, both), [])
  // A mix under its own name counts: one shipped before the kit's.
  assert.deepEqual(said({ mix: true, match: true },
    'range(4, "mix", "Mix"), kit::level_match(8)'), [])
  assert.deepEqual(said({ mix: 'A tuner: it makes no sound', match: 'The same' }, ''), [])

  const cases = [
    [undefined, both, 'tools.mix must be true'],
    [{ mix: true }, both, 'tools.match must be true'],
    [{ mix: true, match: true }, 'kit::mix(3),', 'says it has match'],
    [{ mix: true, match: '  ' }, both, 'tools.match must be true'],
    [{ mix: false, match: true }, both, 'tools.mix must be true']
  ]
  cases.forEach(([tools, source, want]) => assert.true(
    said(tools, source).some((problem) => problem.includes(want)), want))
})

test('mid and side, a valve and a transformer bring the kit\'s tools', (assert) => {
  const no = 'It has none'
  const points = Object.fromEntries(
    POINTS.map((point) => [point, { verdict: 'meets', note: 'Yes' }]))
  const said = (tools, source) => pluginProblems('echo', {
    plugin: 'echo',
    kind: 'Delay',
    leaders: [leader, leader],
    points,
    tools: {
      mix: true,
      match: true,
      quality: no,
      levels: no,
      stereo: no,
      bands: no,
      follow: no,
      eq: no,
      coil: no,
      render: no,
      dither: no,
      played: no,
      send: no,
      sent: no,
      brought: no,
      learn: no,
      ...tools
    }
  }, 'kit::mix(3), kit::level_match(8), ' + source)
  const all = 'kit::listen(9), kit::tube_bias(10), kit::iron_drive(14),'

  assert.deepEqual(
    said({ mid_side: true, tube: true, transformer: true }, all), [])
  assert.deepEqual(said({ mid_side: no, tube: no, transformer: no }, ''), [])

  const cases = [
    [{ tube: no, transformer: no }, '', 'tools.mid_side must be true'],
    [{ mid_side: true, tube: no, transformer: no }, '', 'says it has mid_side'],
    [{ mid_side: no, tube: true, transformer: no }, '', 'says it has tube'],
    [{ mid_side: no, tube: no, transformer: true }, '',
      'says it has transformer']
  ]
  cases.forEach(([tools, source, want]) => assert.true(
    said(tools, source).some((problem) => problem.includes(want)), want))
})

test('a tool the kit gains is one every plugin answers for', (assert) => {
  // The standing order: these were added after the first plugins
  // shipped, and each of those then had to say yes or why not.
  const points = Object.fromEntries(
    POINTS.map((point) => [point, { verdict: 'meets', note: 'Yes' }]))
  const no = 'Nothing in it bends the sound'
  const older = {
    mix: true, match: true, mid_side: no, tube: no, transformer: no
  }
  const said = (tools, source) => pluginProblems('echo', {
    plugin: 'echo', kind: 'Delay', leaders: [leader, leader], points, tools
  }, 'kit::mix(3), kit::level_match(8), ' + source)

  // Written before the kit had them, it has answered for neither.
  assert.deepEqual(said(older, ''), [
    'echo: tools.quality must be true, or say why it makes no sense here',
    'echo: tools.levels must be true, or say why it makes no sense here',
    'echo: tools.stereo must be true, or say why it makes no sense here',
    'echo: tools.bands must be true, or say why it makes no sense here',
    'echo: tools.follow must be true, or say why it makes no sense here',
    'echo: tools.eq must be true, or say why it makes no sense here',
    'echo: tools.coil must be true, or say why it makes no sense here',
    'echo: tools.render must be true, or say why it makes no sense here',
    'echo: tools.dither must be true, or say why it makes no sense here',
    'echo: tools.played must be true, or say why it makes no sense here',
    'echo: tools.send must be true, or say why it makes no sense here',
    'echo: tools.sent must be true, or say why it makes no sense here',
    'echo: tools.brought must be true, or say why it makes no sense here',
    'echo: tools.learn must be true, or say why it makes no sense here'
  ])
  assert.deepEqual(
    said({
      ...older,
      quality: no,
      levels: no,
      stereo: no,
      bands: no,
      follow: no,
      eq: no,
      coil: no,
      render: no,
      dither: no,
      played: no,
      send: no,
      sent: no,
      brought: no,
      learn: no
    }, ''), [])
  assert.deepEqual(
    said({
      ...older,
      quality: true,
      levels: true,
      stereo: true,
      bands: true,
      follow: true,
      eq: true,
      coil: true,
      render: true,
      dither: true,
      played: true,
      send: true,
      sent: true,
      brought: true,
      learn: true
    },
    'kit::oversampling(21), kit::level_link(24), kit::sides_from(26), ' +
      'kit::band_count(27), kit::key_from(40), kit::eq_bands(EqSet::Main, 100),' +
      ' kit::coil_drive(50), kit::render_best(51), kit::dither(52),' +
      ' kit::play_best(53), kit::learn_aim(54), const KEY_IN: u32 = 2; kit_vst3::export!(Echo);' +
      ' kit_sound::CARRIES'),
    [])
  // And saying yes is not having it.
  assert.true(said({
    ...older, quality: no, levels: true, stereo: no, bands: no, follow: no
  }, '')
    .some((problem) => problem.includes('says it has levels')))
})

test('what is made cheaper for playing is whole in a render, by a setting', (assert) => {
  // The owner's standing rule: a plugin that makes anything cheaper
  // while playing ships a When rendering setting that starts at Best.
  // The kit's, a bend's own (whose first two choices are the same) or
  // an equaliser's all count.
  const points = Object.fromEntries(
    POINTS.map((point) => [point, { verdict: 'meets', note: 'Yes' }]))
  const no = 'Nothing in it is made cheaper while playing'
  const tools = {
    mix: true,
    match: true,
    mid_side: no,
    tube: no,
    transformer: no,
    quality: no,
    levels: no,
    stereo: no,
    bands: no,
    follow: no,
    eq: no,
    coil: no,
    dither: no,
    played: no,
    send: no,
    sent: no,
    brought: no,
    learn: no
  }
  const said = (render, source) => pluginProblems('echo', {
    plugin: 'echo',
    kind: 'Delay',
    leaders: [leader, leader],
    points,
    tools: { ...tools, render }
  }, 'kit::mix(3), kit::level_match(8), ' + source)

  ;['kit::render_best(30),', 'kit::render_quality(22),', 'kit::eq_render(9),']
    .forEach((source) => assert.deepEqual(said(true, source), [], source))
  assert.deepEqual(said(no, ''), [])
  assert.true(said(true, '').some((p) => p.includes('says it has render')))
  assert.true(said(undefined, '').some((p) => p.includes('tools.render must')))
})

test('a full path that can be played is a setting, off until asked', (assert) => {
  const points = Object.fromEntries(
    POINTS.map((point) => [point, { verdict: 'meets', note: 'Yes' }]))
  const no = 'Its full path is a rate, which Oversampling already plays'
  const tools = Object.fromEntries(
    Object.keys(TOOLS).map((tool) => [tool, no]))
  const said = (played, source) => pluginProblems('echo', {
    plugin: 'echo',
    kind: 'Delay',
    leaders: [leader, leader],
    points,
    tools: { ...tools, mix: true, match: true, played }
  }, 'kit::mix(3), kit::level_match(8), ' + source)

  assert.deepEqual(said(true, 'kit::play_best(53),'), [])
  assert.deepEqual(said(no, ''), [])
  assert.true(said(true, '').some((p) => p.includes('says it has played')))
  assert.true(said(undefined, '').some((p) => p.includes('tools.played must')))
})
