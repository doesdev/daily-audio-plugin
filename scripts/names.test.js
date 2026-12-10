import test from 'mvt'
import {
  named, opening, problems, section, spoken, unlisted, whos
} from './names.js'

const NAMES = ['Pro-L', 'SPL', 'Vox', 'spiff', 'bx_', 'Kraftur']

test('a product is found as a word of its own, as written', (assert) => {
  assert.deepEqual(named('As Pro-L 2 has, and Kraftur.', NAMES),
    ['Pro-L', 'Kraftur'])
  assert.deepEqual(named('A Vox, and bx_digital.', NAMES), ['Vox', 'bx_'])
  assert.deepEqual(named('SPLIT_MS, voxel, Spiff, a Voxengo', NAMES), [])
  assert.deepEqual(named('Kraftur, and Kraftur again', NAMES), ['Kraftur'])
})

test('a source file is read less its comments', (assert) => {
  const source = [
    '//! Cut where Kraftur cuts.',
    'const SPLIT_MS: f32 = 6.0;',
    '    // as Pro-L 2 has',
    '.about("What Kraftur calls its mix")'
  ].join('\n')
  assert.deepEqual(named(spoken(source), NAMES), ['Kraftur'])
  assert.falsy(spoken(source).includes('Pro-L'))
})

test('what a release\'s notes quote is found', (assert) => {
  const readme = '# Echo\n\n![it](a.png)\n\nAn echo.\n\nLike a Vox.\n'
  assert.is(opening(readme), 'An echo.')
  const novelty = '# N\n\n## What is new\n\nA thing.\n\n' +
    '## Nearest existing things\n\nPro-L 2.\n'
  assert.is(section(novelty, 'What is new').trim(), 'A thing.')
  assert.is(section(novelty, 'Not there'), '')
})

test('what ships and names another product is said, with where', (assert) => {
  const texts = [
    ['plugins/echo/docs/manual.md', 'Cut where Kraftur cuts them.'],
    ['plugins/echo/CHANGELOG.md', 'Its tail can be frozen.']
  ]
  assert.deepEqual(problems(texts, NAMES), [
    'plugins/echo/docs/manual.md names Kraftur: ' +
      'what ships names no other product'
  ])
  assert.deepEqual(problems(texts.slice(1), NAMES), [])
})

test('a register\'s leader the list would miss is said', (assert) => {
  const sheet = {
    entries: [{ leaders: [{ who: 'FabFilter Pro-L 2' }, { who: 'New One' }] }],
    points: { picture: { leaders: [{ who: 'ITU-R BS.1770' }] } }
  }
  assert.deepEqual(whos(sheet),
    ['FabFilter Pro-L 2', 'New One', 'ITU-R BS.1770'])
  assert.deepEqual(unlisted([sheet], NAMES), [
    'a register names New One, which scripts/names.js does not list'
  ])
})
