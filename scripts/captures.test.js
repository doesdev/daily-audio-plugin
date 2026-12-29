// What may leave a capture, and how one is found and run again.

import test from 'mvt'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import {
  againText, briefOf, briefText, captures, folderOf, lineOf, picked,
  readAgain
} from './captures.js'

const said = {
  schema: 'dap-capture-1',
  made: '2026-12-25T08:40:44Z',
  by: { plugin: 'Kit Introspect', version: '0.1.0' },
  rate: 48000,
  note: 'PRIVATE pumps on the kick',
  sound: ['before.wav', 'after.wav'],
  what: {
    label: 'PRIVATE on PRIVATE',
    plugin: 'Undertow',
    version: '0.9.1',
    clap_id: 'dev.doesdev.undertow',
    track: 'PRIVATE',
    called: 'PRIVATE',
    id: 'PRIVATE',
    uid: 'PRIVATE',
    state: '1-undertow.state',
    settings: [
      { key: 'drive', title: 'Drive', text: '12.0 dB', moved: true },
      { key: 'mix', title: 'Mix', text: '100%', moved: false }
    ]
  },
  chain: {
    end: 'PRIVATE',
    steps: [
      {
        kind: 'ours',
        label: 'PRIVATE',
        track: 'PRIVATE',
        plugin: 'Kit EQ',
        version: '0.2.0',
        settings: []
      },
      {
        kind: 'other',
        label: 'PRIVATE',
        name: 'PRIVATE',
        maker: 'PRIVATE',
        pictures: ['PRIVATE.png'],
        settings: [{ title: 'PRIVATE', text: 'PRIVATE' }]
      }
    ]
  },
  live: { loudness: [-20, -18], true_peaks: [-6, -3], more: 'PRIVATE' },
  host: {
    host: 'A host 12',
    format: 'VST3',
    record: 'dap-host-calls-1\nbegin\tsound',
    more: 'PRIVATE'
  },
  moves: [{
    who: 'PRIVATE',
    uid: 'PRIVATE',
    key: 'drive',
    title: 'Drive',
    from_text: '0.0 dB',
    to_text: '12.0 dB',
    did: { said: '6.0 dB louder' }
  }],
  found: [{ kind: 'standing', wrong: true, said: 'It stands off nought' }]
}

test('a brief has nothing of the person whose sound it was', (assert) => {
  const brief = briefOf(said)
  assert.falsy(JSON.stringify(brief).includes('PRIVATE'))
  assert.falsy(briefText(brief).includes('PRIVATE'))
})

test('a brief has what the plugins said of themselves', (assert) => {
  const text = briefText(briefOf(said))
  const lines = [
    '# Undertow 0.9.1',
    '- Wrong: It stands off nought (`standing`)',
    '- Drive: 12.0 dB (`drive`)',
    '1. Kit EQ',
    '2. one of another maker\'s',
    '- Undertow, Drive: 0.0 dB to 12.0 dB. 6.0 dB louder',
    'A host 12, which had it as a VST3. What it asked is in the readings, ' +
      'as a script to run again.'
  ]
  lines.forEach((line) => assert.true(text.split('\n').includes(line), line))
  assert.falsy(text.includes('100%'))
})

test('what a person wrote is in it only when asked for', (assert) => {
  const brief = briefOf(said, true)
  assert.is(brief.note, said.note)
  assert.is(brief.chain[1].plugin, 'PRIVATE')
  // And never who they are to their own project.
  assert.falsy(JSON.stringify(brief.what).includes('PRIVATE'))
  assert.falsy(JSON.stringify(brief).includes('PRIVATE.png'))
})

test('one of another maker\'s that was looked at is nobody in a brief',
  (assert) => {
    const held = {
      ...said,
      what: {
        ...said.what,
        plugin: 'PRIVATE',
        maker: 'PRIVATE',
        version: 'PRIVATE',
        clap_id: 'PRIVATE.PRIVATE',
        settings: [
          { key: '40', title: 'PRIVATE', text: 'PRIVATE', moved: true }
        ]
      },
      chain: {
        steps: [{
          kind: 'other',
          uid: 'another',
          plugin: 'PRIVATE',
          maker: 'PRIVATE',
          settings: []
        }]
      },
      moves: [
        { ...said.moves[0], title: 'PRIVATE', from_text: 'PRIVATE' },
        { ...said.moves[0], uid: 'another', title: 'PRIVATE' }
      ]
    }
    const brief = briefOf(held)
    assert.falsy(JSON.stringify(brief).includes('PRIVATE'))
    const text = briefText(brief)
    assert.falsy(text.includes('PRIVATE'))
    assert.is(text.split('\n')[0], '# one of another maker\'s')
    // What it did to the sound is ours to say.
    assert.is(brief.found.length, 1)
    assert.is(briefOf(held, true).what.plugin, 'PRIVATE')
    assert.is(briefOf(held, true).moves.length, 2)
  })

test('captures are found newest first, and none half made', (assert) => {
  const home = mkdtempSync(join(tmpdir(), 'kit-captures-'))
  const names = [
    '2026-12-24T100000-undertow', '2026-12-25T084044-kit-eq', '.x.part'
  ]
  names.forEach((name) => {
    mkdirSync(join(home, 'Captures', name), { recursive: true })
    writeFileSync(join(home, 'Captures', name, 'capture.json'), '{}')
  })
  mkdirSync(join(home, 'Captures', '2026-12-26T000000-empty'))
  const all = captures(home)
  assert.deepEqual(all.map(({ name }) => name), [names[1], names[0]])
  assert.is(picked(all).name, names[1])
  assert.is(picked(all, 'undertow').name, names[0])
  assert.is(picked(all, 'nothing'), null)
  assert.deepEqual(captures(join(home, 'nowhere')), [])
  rmSync(home, { recursive: true })
})

test('a capture is listed with what is wrong and its note', (assert) => {
  assert.is(lineOf('one', { note: 'Pumps', found: said.found }),
    'one  1 wrong  Pumps')
  assert.is(lineOf('one', {}), 'one')
})

test('the plugin it is of is found by its id, whole', (assert) => {
  const sources = {
    'kit-eq-two': 'clap_id: "dev.doesdev.kit-eq-two"',
    'kit-eq': 'clap_id: "dev.doesdev.kit-eq"'
  }
  assert.is(folderOf('dev.doesdev.kit-eq', sources), 'kit-eq')
  assert.is(folderOf('dev.doesdev.kit', sources), null)
})

test('what running it again came to is said plainly', (assert) => {
  const again = {
    off_db: [-12, null], louder_db: 0.5, unplaced: 0, keyed: false
  }
  const printed = `running 1 test\ntest it ... again: ${
    JSON.stringify(again)}\nok\n`
  assert.deepEqual(readAgain(printed), again)
  assert.is(readAgain('nothing of it'), null)
  const cases = [
    [again, '1 of 2 seconds come out as they did, to the bit.'],
    [again, 'It is 0.50 dB louder than it was.'],
    [{ ...again, off_db: [null] }, 'It comes out as it did, to the bit.'],
    [{ trouble: 'it is of a whole chain' },
      'It cannot be run again: it is of a whole chain.']
  ]
  cases.forEach(([is, want]) =>
    assert.true(againText(is).includes(want), want))
})
