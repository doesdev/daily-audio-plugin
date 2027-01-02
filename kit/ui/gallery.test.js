// The rest of the kit's page, driven on the gallery: presets, a
// value's menu, the panels, help, bypass, groups, the fader, paired
// controls and the pad. Each is held to what docs/benchmarks.md says
// the best of its kind does.

import test from 'mvt'
import {
  EMPTY, ICONS, NO_HISTORY, TIES, fallFor, fallen, fingerprint, helpFor, holdFor,
  ironCurve, linkNames, linkState, linkedTo, prefsFor, textFit, tubeCurve,
  ago, placeSaid, plainOf, presetBy, presetIn, presetFaults, presetMoves, presetValues, presetWords, savedValues,
  presetsIn, presetsTagged, recorded, redone, reduce, songsBy, tagFor, tagsFrom,
  takenSays, tidyOf, twiceOf, undone, groupsOf, mainOf, othersIn, bandsIn,
  eqCurve, eqFound, glanceHz, pinned, pinsFrom
} from './kit.js'
import { keptBrowser } from '../../scripts/lib/browser.js'
import {
  FILES, HEARD, LIMITED, OTHERS, PARAMS, SCENES, SENDS, SONGS, TAKEN, openGallery,
  withGallery
} from '../../scripts/gallery.js'
import { inLanes } from '../../scripts/lib/lanes.js'
import { STEPS, crowded, sound, unhelped } from '../../scripts/shots.js'

// One browser for the whole file, a fresh context in it for each test.
const { withBrowser, close } = keptBrowser()
test.after(close)

const [DRIVE, TONE, MIX, OUTPUT, SHAPE] = PARAMS

test('a preset names settings in their own terms and leaves the rest', (assert) => {
  const rows = [DRIVE, TONE, SHAPE]
  const values = presetValues(rows, { drive: 18, shape: 'Fold', gone: 3 })

  assert.deepEqual(values, [0.5, TONE.default, 1])
  assert.deepEqual(presetValues(rows), rows.map((row) => row.default))
  assert.deepEqual(presetValues(rows, { shape: 'Nope' }), rows.map((r) => r.default))
})

test('a preset turns a switch on or off by true or false', (assert) => {
  const rows = [true, false].map((on, i) =>
    ({ ...SHAPE, key: `s${i}`, choices: ['Off', 'On'], default: Number(!on) }))

  assert.deepEqual(presetValues(rows, { s0: true, s1: false }), [1, 0])
  assert.deepEqual(
    presetFaults(rows, { name: 'One', values: { s0: true, s1: false } }), [])
  assert.is(presetFaults([SHAPE],
    { name: 'One', values: { shape: true } }).length, 1)
})

test('a preset that says what no setting has is told of', (assert) => {
  const rows = [DRIVE, SHAPE]
  const cases = [
    [{ drive: DRIVE.lo, shape: SHAPE.choices[0] }, 0],
    [{ shape: 1 }, 0], [{}, 0], [undefined, 0],
    [{ drive: DRIVE.hi + 1 }, 1], [{ shape: 'Nope' }, 1], [{ shape: 99 }, 1],
    [{ gone: 3, shape: 'Nope' }, 2]
  ]

  cases.forEach(([values, many]) => assert.is(
    presetFaults(rows, { name: 'One', values }).length, many))
  assert.is(presetFaults(rows, { name: 'One', values: { gone: 3 } })[0],
    'the preset "One" sets gone to 3, and there is no such setting')
})

test('what was saved before a setting has it as things were then', (assert) => {
  const rows = [{ key: 'mix', default: 1, unsaid: 1 },
    { key: 'near', default: 1, unsaid: 0 }, { key: 'old', default: 0.5 }]
  const cases = [
    [{}, [1, 0, 0.5]],
    [{ mix: 0 }, [0, 0, 0.5]],
    [{ near: 1, old: 0 }, [1, 1, 0]]
  ]

  cases.forEach(([saved, want]) =>
    assert.deepEqual(savedValues(rows, (row) => saved[row.key]), want))
})

test('a preset is told apart by its first four numbers', (assert) => {
  const rows = [DRIVE, SHAPE, TONE, MIX, OUTPUT, DRIVE]

  assert.deepEqual(fingerprint(rows, [0.1, 1, 0.2, 0.3, 0.4, 0.5]),
    [0.1, 0.2, 0.3, 0.4])
})

test('a preset moves only what differs and is not locked', (assert) => {
  assert.deepEqual(presetMoves([0, 0.5, 1], [0.2, 0.5, 0]),
    [[0, 0, 0.2], [2, 1, 0]])
  assert.deepEqual(presetMoves([0, 0.5, 1], [0.2, 0.5, 0], [2]), [[0, 0, 0.2]])
})

test('a preset loaded is one step to undo', (assert) => {
  const batch = [{ index: 0, before: 0, after: 1 }, { index: 2, before: 1, after: 0 }]
  const loaded = recorded(NO_HISTORY, { batch })
  const [back, change] = undone(loaded)

  assert.is(loaded.past.length, 1)
  assert.deepEqual(change.batch, batch)
  assert.deepEqual(redone(back)[1].batch, batch)
  assert.is(recorded(NO_HISTORY, { batch: [] }), NO_HISTORY)
})

test('a pair moves together, apart, or one against the other', (assert) => {
  const start = { lead: 0.4, other: 0.5 }
  const cases = [
    ['linked', 0.6, 0.7], ['linked', 1, 1], ['mirrored', 0.6, 0.3],
    ['mirrored', 1, 0], ['opposed', 0.6, 0.4], ['opposed', 0, 1]
  ]

  cases.forEach(([tie, lead, want]) => assert.true(
    Math.abs(TIES[tie](start, lead) - want) < 1e-9, `${tie} at ${lead}`
  ))
})

test('preferences fall back to their defaults, one by one', (assert) => {
  assert.deepEqual(prefsFor(null),
    {
      hold: '2 s',
      motion: 'Full',
      fine: 'With Shift',
      fall: 'Medium',
      before: 'Shown',
      grain: 'Fine',
      pace: 'Quick',
      leans: 'As it is',
      deep: '96 dB',
      parts: 'Together',
      lows: 'Quick',
      piano: 'Shown',
      reach: '12 dB',
      snap: 'In quarters',
      zoom: '1x',
      shown: 'In and out',
      taken: 'Shown',
      loud: 'Shown',
      back: '0.3 s',
      screen: 'Picture'
    })
  assert.is(fallFor('Fast'), 40 / 60)
  assert.is(fallFor('Medium'), 20 / 60)
  assert.is(fallFor(undefined), 20 / 60)
  assert.is(prefsFor({ hold: 'Off', motion: 'Wobbly' }).hold, 'Off')
  assert.is(prefsFor({ hold: 'Off', motion: 'Wobbly' }).motion, 'Full')
  assert.is(holdFor('Off'), 0)
  assert.is(holdFor('2 s'), 2000)
  assert.is(holdFor('Until pressed'), Infinity)
})

test('help adds a setting\'s range and where it rests', (assert) => {
  assert.is(helpFor(DRIVE), ' From 0.0 dB to 36.0 dB. Rests at 12.0 dB.')
  assert.is(helpFor(SHAPE), ' One of Soft, Hard, Fold.')
  assert.is(helpFor(undefined), '')
})

// ---- the page

const key = (name) => `[data-key="${name}"]`
const text = (tab, sel) => tab.evaluate(
  `document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`
)
// What the page has told the host, but for the steps it leaves for the
// next page, which follow a moment after any gesture.
const told = "window.posted.filter(({ type }) => type !== 'steps')"
const posted = (tab) => tab.evaluate(`${told}.slice(1)`)
const types = (sent) => sent.map((m) => m.type).join(' ')
const click = (tab, spec) => STEPS.click(tab, [spec])
const has = (tab, sel) => tab.evaluate(
  `Boolean(document.querySelector(${JSON.stringify(sel)}))`
)

const onGallery = (page, steps, fn, size) => withGallery((site) =>
  withBrowser(async (browser) => {
    const scene = { name: 'test', page, steps, size }
    const tab = await openGallery(browser, site, scene)
    try {
      await fn(tab)
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
    } finally {
      await tab.close()
    }
  }))

// What lies under the fold of a list that scrolls has not spilled, so long
// as the list itself is inside.
const spills = `[...document.querySelectorAll('#app *')].filter((el) => {
  const out = document.getElementById('app').getBoundingClientRect()
  const r = el.getBoundingClientRect()
  const scrolled = (at) => at && at.id !== 'app' &&
    ((/auto|scroll/.test(getComputedStyle(at).overflowY) &&
      at.scrollHeight > at.clientHeight &&
      at.getBoundingClientRect().bottom <= out.bottom + 1) ||
      scrolled(at.parentElement))
  return r.width && (r.right > out.right + 1 ||
    (r.bottom > out.bottom + 1 && !scrolled(el.parentElement)))
}).map((el) => el.className)`

test('a preset loads as one step, names itself, and undoes as one', async (assert) => {
  const steps = [['click', '.kit-preset']]
  await onGallery('main', steps, async (tab) => {
    assert.is(await text(tab, '.kit-preset-at'), 'Init')
    await tab.evaluate(`[...document.querySelectorAll('.kit-preset-pick')]
      .find((el) => el.textContent.includes('Broken radio')).click() ?? true`)

    assert.is(await text(tab, '.kit-preset-at'), 'Broken radio')
    await click(tab, '.kit-done')
    assert.is(await text(tab, `${key('drive')} .kit-value`), '34.0 dB')
    assert.is(await text(tab, '.kit-option[aria-pressed="true"]'), 'Fold')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-preset").dataset.changed'), 'false')

    await STEPS.key(tab, ['z', { ctrl: true }])
    assert.is(await text(tab, `${key('drive')} .kit-value`), '12.0 dB')
    assert.is(await text(tab, '.kit-option[aria-pressed="true"]'), 'Soft')
    // As it was called too, and that is what it is.
    assert.is(await text(tab, '.kit-preset-at'), 'Init')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-preset").dataset.changed'), 'false')
    await STEPS.key(tab, ['z', { ctrl: true, shift: true }])
    assert.is(await text(tab, '.kit-preset-at'), 'Broken radio')
  })
})

test('A and B each go by the preset they were set from', async (assert) => {
  await onGallery('main', [], async (tab) => {
    const flip = () => tab.evaluate('window.kit.session.flip() ?? true')
    const load = (name) => tab.evaluate(`window.kit.presets.load(
      window.kit.presets.list().find((p) => p.name === '${name}')) ?? true`)
    const at = () => text(tab, '.kit-preset-at')
    const changed = () => tab.evaluate(
      'document.querySelector(".kit-preset").dataset.changed')
    const can = () => tab.evaluate('window.kit.session.canUndo')

    // Loaded where nothing differs from it there is nothing to undo.
    await load('Init')
    assert.false(await can())
    await flip()
    assert.is(await at(), 'Init')
    await load('Broken radio')
    await flip()
    assert.deepEqual([await at(), await changed()], ['Init', 'false'])
    await flip()
    assert.deepEqual([await at(), await changed()], ['Broken radio', 'false'])
    await click(tab, '.kit-undo')
    assert.is(await at(), 'Init')

    // One changed by hand goes by its preset and says so, there and back.
    await load('Broken radio')
    await STEPS.dblclick(tab, ['[data-key="drive"] .kit-value'])
    await STEPS.type(tab, ['6', 'Enter'])
    assert.deepEqual([await at(), await changed()], ['Broken radio', 'true'])
    await click(tab, '.kit-undo')
    assert.deepEqual([await at(), await changed()], ['Broken radio', 'false'])
    await click(tab, '.kit-undo')
    assert.deepEqual([await at(), await changed()], ['Init', 'false'])
  })
})

test('pointing at a preset tries it, and leaving puts things back', async (assert) => {
  const drive = 'window.kit.store.get().values[0]'
  await onGallery('main', [['click', '.kit-preset']], async (tab) => {
    const before = await tab.evaluate(drive)
    await tab.evaluate(`[...document.querySelectorAll('.kit-preset-pick')]
      .find((el) => el.textContent.includes('Warm tape'))
      .dispatchEvent(new PointerEvent('pointermove', { movementX: 1 })) ?? true`)
    assert.is(await tab.evaluate(drive), 0.5)

    await tab.evaluate(`document.querySelector('.kit-preset-list')
      .dispatchEvent(new PointerEvent('pointerleave')) ?? true`)
    assert.is(await tab.evaluate(drive), before)
    // Trying one is not a change of the person's: nothing to undo.
    assert.true(await tab.evaluate('document.querySelector(".kit-undo").disabled'))
  })
})

test('a preset of one\'s own is saved, kept, found and deleted', async (assert) => {
  const kept = 'JSON.parse(localStorage.getItem("kit-presets:Gallery"))'
  const steps = [
    ['dblclick', `${key('drive')} .kit-value`], ['type', '30', 'Enter'],
    ['click', '.kit-preset'], ['click', '.kit-save']
  ]
  await onGallery('main', steps, async (tab) => {
    await tab.send('Input.insertText', { text: 'Init' })
    await STEPS.key(tab, ['Enter'])

    // A factory name is not written over.
    assert.is(await text(tab, '.kit-preset-at'), 'Init (mine)')
    const saved = await tab.evaluate(kept)
    assert.is(saved.length, 1)
    assert.true(Math.abs(saved[0].values.drive - 30 / 36) < 1e-9)

    await click(tab, '.kit-find')
    await tab.send('Input.insertText', { text: 'mine' })
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-preset-row").length'), 1)
    await click(tab, '.kit-preset-drop')
    assert.deepEqual(await tab.evaluate(kept), [])
    assert.is(await text(tab, '.kit-preset-at'), 'Init')
  })
})

// Put in whole, the words went in however little the field was kept.
const letters = async (tab, words) => {
  for (const one of words) await tab.send('Input.insertText', { text: one })
}

test('the field presets are found by is typed in letter by letter', async (assert) => {
  const typedIn = `(() => {
    const el = document.activeElement
    return [el.getAttribute('aria-label'), el.value, el.selectionStart]
  })()`
  await onGallery('main', [['click', '.kit-preset']], async (tab) => {
    await click(tab, '.kit-find')
    await letters(tab, 'wrm')
    assert.deepEqual(await tab.evaluate(typedIn), ['Find a preset', 'wrm', 3])
    // In the middle of the word it goes on from there.
    await tab.evaluate('document.activeElement.setSelectionRange(1, 1)')
    await letters(tab, 'a')
    assert.deepEqual(await tab.evaluate(typedIn), ['Find a preset', 'warm', 2])
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-preset-row").length'), 1)

    // With a new one being named, the field typed in keeps the keys, and
    // the name so far is still there.
    await click(tab, '.kit-save')
    await letters(tab, 'Mine')
    await click(tab, '.kit-find')
    await letters(tab, 'x')
    assert.is((await tab.evaluate(typedIn))[0], 'Find a preset')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-find[aria-label=Name]").value'), 'Mine')
  })
})

test('a value\'s menu resets, copies, pastes and locks', async (assert) => {
  const item = (name) => ({ sel: '.kit-pop button', text: name })
  const steps = [
    ['dblclick', `${key('drive')} .kit-value`], ['type', '6', 'Enter'],
    ['menu', `${key('drive')} .kit-scrub`], ['click', item('Copy')],
    ['menu', `${key('output')} .kit-scrub`], ['click', item('Paste')],
    ['menu', `${key('drive')} .kit-scrub`], ['click', item('Return to')],
    ['menu', `${key('mix')} .kit-scrub`], ['click', item('Lock')]
  ]
  await onGallery('main', steps, async (tab) => {
    assert.is(await text(tab, `${key('output')} .kit-value`), '6.0 dB')
    assert.is(await text(tab, `${key('drive')} .kit-value`), '12.0 dB')
    assert.is(await tab.evaluate(
      `document.querySelector('${key('mix')}').dataset.locked`), 'true')
    assert.false(await has(tab, '.kit-pop'))

    // Locked, Mix sits out a preset that would move it.
    await tab.evaluate(`window.kit.session.apply(
      window.kit.store.get().values.map(() => 0)) ?? true`)
    assert.is(await text(tab, `${key('mix')} .kit-value`), '100 %')
    assert.is(await text(tab, `${key('tone')} .kit-value`), '200 Hz')
  })
})

test('a digit starts a value with no click first, and Delete is the default', async (assert) => {
  const steps = [['focus', `${key('drive')} .kit-scrub`], ['key', '2']]
  await onGallery('main', steps, async (tab) => {
    await tab.send('Input.insertText', { text: '4' })
    await STEPS.key(tab, ['Enter'])
    assert.is(await text(tab, `${key('drive')} .kit-value`), '24.0 dB')

    await STEPS.focus(tab, [`${key('drive')} .kit-scrub`])
    await STEPS.key(tab, ['Delete'])
    assert.is(await text(tab, `${key('drive')} .kit-value`), '12.0 dB')
    assert.is(types(await posted(tab)), 'begin set end begin set end')
  })
})

test('input and output are one knob, linked until parted', async (assert) => {
  const plain = (key) => `(() => {
    const el = document.querySelector('.kit-ring[data-ring="${key}"]')
    return el.getAttribute('aria-valuetext')
  })()`
  const box = (sel) => `(() => {
    const r = document.querySelector('${sel}').getBoundingClientRect()
    return { top: r.top, bottom: r.bottom, left: r.left, right: r.right }
  })()`
  await onGallery('levels', [], async (tab) => {
    // It stands beside the meters it sets: the names on one line, and
    // the link at its foot level with the foot of the lower meter.
    const name = await tab.evaluate(box('.kit-levels .kit-title'))
    const first = await tab.evaluate(box('.kit-stacked .kit-title'))
    const link = await tab.evaluate(box('.kit-rings-link'))
    const rings = await tab.evaluate(box('.kit-rings'))
    const foot = await tab.evaluate(
      box('.kit-stacked .kit-meter:last-child .kit-segments'))
    assert.truthy(Math.abs(name.top - first.top) < 1, 'the names line up')
    assert.truthy(Math.abs(link.bottom - foot.bottom) < 1, 'the feet line up')
    assert.truthy(Math.abs((rings.right - rings.left) -
      (rings.bottom - rings.top)) < 1, 'the knob is round')
    assert.truthy(rings.top - name.bottom > 8, 'the name has room under it')
    assert.deepEqual(await tab.evaluate(spills), [])

    // Linked: one drag moves both, opposite ways by the same amount.
    await STEPS.drag(tab, ['.kit-rings', 40])
    assert.is(await tab.evaluate(plain('input')), '12.0 dB')
    assert.is(await tab.evaluate(plain('output')), '-12.0 dB')
    const moved = (await posted(tab)).map((m) => [m.type, m.id])
    assert.deepEqual(moved.filter(([type]) => type === 'begin'),
      [['begin', 42], ['begin', 3]])
    assert.deepEqual(moved.filter(([type]) => type === 'end'),
      [['end', 42], ['end', 3]])

    // Parted: the outer ring is output's alone, the inner input's.
    await click(tab, '.kit-rings-link')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-rings-link").getAttribute("aria-pressed")'),
    'false')
    const r = await tab.evaluate(box('.kit-rings'))
    const mid = { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }
    const size = r.right - r.left
    await STEPS.dragAt(tab, [{ x: mid.x - size * 0.42, y: mid.y }, 20])
    assert.is(await tab.evaluate(plain('input')), '12.0 dB')
    assert.is(await tab.evaluate(plain('output')), '-7.5 dB')
    await STEPS.dragAt(tab, [{ x: mid.x - size * 0.2, y: mid.y }, -20])
    assert.is(await tab.evaluate(plain('input')), '6.0 dB')
    assert.is(await tab.evaluate(plain('output')), '-7.5 dB')

    // Linked again they go on from where they are.
    await click(tab, '.kit-rings-link')
    await STEPS.dragAt(tab, [{ x: mid.x - size * 0.2, y: mid.y }, 10])
    assert.is(await tab.evaluate(plain('input')), '9.0 dB')
    assert.is(await tab.evaluate(plain('output')), '-10.5 dB')
  })
})

test('a row of a plugin\'s quality has the menu every setting has', async (assert) => {
  const row = '[data-setting="oversampling"]'
  const item = (name) => ({ sel: '.kit-pop button', text: name })
  const pressed = `document.querySelector(
    '${row} .kit-option[aria-pressed="true"]').textContent`
  const own = ['click', { sel: '.kit-drawer-tab', text: 'Gallery' }]
  await onGallery('main', [['click', '.kit-settings'], own], async (tab) => {
    await click(tab, { sel: `${row} .kit-option`, text: '4x' })
    assert.is(await tab.evaluate(pressed), '4x')

    // The row shows what its menu did.
    await STEPS.menu(tab, [row])
    await click(tab, item('Return to Auto'))
    assert.is(await tab.evaluate(pressed), 'Auto')
    assert.deepEqual((await posted(tab)).filter(({ type }) =>
      type === 'host-menu'), [{ type: 'host-menu', id: 40 }])

    // What is no setting of the host's has none.
    await STEPS.menu(tab, ['[data-setting="keep-as-default"]'])
    assert.false(await has(tab, '.kit-pop'))
  })
})

test('quality is the plugin\'s own, and can be kept as the default', async (assert) => {
  const pick = (row, name) => ({
    sel: `[data-setting="${row}"] .kit-option`, text: name
  })
  const pressed = (row) => `[...document.querySelectorAll(
    '[data-setting="${row}"] .kit-option[aria-pressed="true"]')]
    .map((b) => b.textContent)`
  const own = ['click', { sel: '.kit-drawer-tab', text: 'Gallery' }]
  await onGallery('main', [['click', '.kit-settings'], own], async (tab) => {
    assert.deepEqual(await tab.evaluate(pressed('oversampling')), ['Auto'])
    assert.deepEqual(await tab.evaluate(pressed('when-rendering')), ['Best'])
    // The filters are the ones that keep the top in step.
    assert.deepEqual(await tab.evaluate(pressed('filters')), ['In step'])
    // Playing is light until the full path is asked for.
    assert.deepEqual(await tab.evaluate(pressed('when-playing')), ['Light'])
    assert.deepEqual(await tab.evaluate(pressed('keep-as-default')), [])

    // A setting like any other: the host is told, and can undo it.
    await click(tab, pick('oversampling', '4x'))
    assert.deepEqual(await tab.evaluate(pressed('oversampling')), ['4x'])
    assert.deepEqual((await posted(tab)).map((m) => [m.type, m.id]),
      [['begin', 40], ['set', 40], ['end', 40]])

    // Kept for every plugin of ours: all of them, as they stand.
    await click(tab, pick('keep-as-default', 'For every DAP plugin'))
    assert.deepEqual((await posted(tab)).slice(3), [
      { type: 'default', id: 40, reach: 'all', plain: 3 },
      { type: 'default', id: 93, reach: 'all', plain: 0 },
      { type: 'default', id: 90, reach: 'all', plain: 0 },
      { type: 'default', id: 41, reach: 'all', plain: 0 }
    ])
    assert.deepEqual(await tab.evaluate(pressed('keep-as-default')),
      ['For every DAP plugin'])

    // Moved again, they are no longer what was kept.
    await click(tab, pick('when-rendering', 'As playing'))
    assert.deepEqual(await tab.evaluate(pressed('keep-as-default')), [])
    await click(tab, pick('keep-as-default', 'For Gallery'))
    assert.deepEqual((await posted(tab)).slice(-4), [
      { type: 'default', id: 40, reach: 'plugin', plain: 3 },
      { type: 'default', id: 93, reach: 'plugin', plain: 0 },
      { type: 'default', id: 90, reach: 'plugin', plain: 0 },
      { type: 'default', id: 41, reach: 'plugin', plain: 1 }
    ])

    // The full path played is a setting like the others.
    await click(tab, pick('when-playing', 'As rendered'))
    assert.deepEqual(await tab.evaluate(pressed('when-playing')),
      ['As rendered'])
    assert.deepEqual((await posted(tab)).slice(-3).map((m) => [m.type, m.id]),
      [['begin', 90], ['set', 90], ['end', 90]])
    // It is over what is chosen for playing, and says so there.
    const note = (name) => text(tab, `[data-setting="${name}"] small`)
    assert.is(await note('oversampling'), 'As rendered holds now')
    assert.is(await note('filters'), 'As rendered holds now')
    await click(tab, pick('when-playing', 'Light'))
    assert.is(await note('oversampling'), 'While playing')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a rule over every plugin\'s quality is given and taken back, and each says it holds', async (assert) => {
  const row = (name) => `[data-setting="${name}"]`
  const pick = (name, text) => ({ sel: `${row(name)} .kit-option`, text })
  const pressed = (name) => `document.querySelector(
    '${row(name)} .kit-option[aria-pressed="true"]').textContent`
  const own = ['click', { sel: '.kit-drawer-tab', text: 'Gallery' }]
  const best = 'when-rendering,-everywhere'
  const light = 'while-playing,-everywhere'
  const soon = 'delay,-everywhere'
  const told = (renders, plays, soonest = false) => ({
    type: 'links',
    me: '9',
    everywhere: {
      'renders-best': renders, 'plays-light': plays, 'plays-soon': soonest
    }
  })
  await onGallery('main', [['click', '.kit-settings'], own], async (tab) => {
    const note = (name) => text(tab, `${row(name)} small`)
    // A host from before it says nothing of it, and it is not offered.
    assert.false(await has(tab, row(best)))
    await STEPS.tell(tab, [told(false, false)])
    await click(tab, own[1])
    assert.is(await tab.evaluate(pressed(best)), 'As each is set')
    assert.is(await note('when-rendering'), 'To a file')

    await click(tab, pick(best, 'Best'))
    await click(tab, pick(light, 'Lightest'))
    assert.deepEqual((await posted(tab)).slice(-2), [
      { type: 'rule', name: 'renders-best', on: true },
      { type: 'rule', name: 'plays-light', on: true }
    ])
    // It shows once it holds, wherever it was given.
    await STEPS.tell(tab, [told(true, true)])
    assert.is(await tab.evaluate(pressed(best)), 'Best')
    assert.is(await tab.evaluate(pressed(light)), 'Lightest')
    assert.is(await note('when-rendering'), 'Best everywhere holds now')
    assert.is(await note('oversampling'), 'Lightest everywhere holds now')
    // This one's own is still there to be seen, and to be set.
    assert.is(await tab.evaluate(pressed('oversampling')), 'Auto')
    assert.deepEqual(await tab.evaluate(spills), [])

    await click(tab, pick(soon, 'Least delay'))
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'rule', name: 'plays-soon', on: true })
    await STEPS.tell(tab, [told(true, true, true)])
    assert.is(await tab.evaluate(pressed(soon)), 'Least delay')

    await click(tab, pick(best, 'As each is set'))
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'rule', name: 'renders-best', on: false })
  })
})

test('a panel widens over it all and moves nothing under it', async (assert) => {
  const box = (sel) => `(() => {
    const r = document.querySelector('${sel}').getBoundingClientRect()
    return [r.left, r.top, r.right, r.bottom].map((v) => Math.round(v))
  })()`
  const wide = 'document.querySelector(".kit-sheet").hasAttribute("data-wide")'
  await onGallery('main', [], async (tab) => {
    const glass = await tab.evaluate(box('.kit-glass'))
    const sheet = await tab.evaluate(box('.kit-sheet'))
    const app = await tab.evaluate(box('#app'))

    // Presets open in the sheet, which is never smaller for them. They
    // are taller than it: it goes up over the glass, which stays put.
    await click(tab, '.kit-preset')
    assert.false(await tab.evaluate(wide))
    const grown = await tab.evaluate(box('.kit-sheet'))
    assert.true(grown[3] - grown[1] > sheet[3] - sheet[1])
    assert.deepEqual([grown[0], grown[2], grown[3]], [sheet[0], sheet[2], sheet[3]])
    assert.deepEqual(await tab.evaluate(box('.kit-glass')), glass)

    // Widened they lie over the whole editor, and the glass under
    // them is where it was.
    await click(tab, '.kit-widen')
    assert.true(await tab.evaluate(wide))
    const over = await tab.evaluate(box('.kit-sheet'))
    assert.deepEqual(over, [app[0] + 18, app[1] + 18, app[2] - 18, app[3] - 18])
    assert.deepEqual(await tab.evaluate(box('.kit-glass')), glass)
    assert.deepEqual(await tab.evaluate(spills), [])

    // Done puts everything back, and the choice is remembered.
    await click(tab, '.kit-done')
    assert.deepEqual(await tab.evaluate(box('.kit-sheet')), sheet)
    assert.deepEqual(await tab.evaluate(box('.kit-glass')), glass)
    await click(tab, '.kit-preset')
    assert.true(await tab.evaluate(wide))
    await click(tab, '.kit-widen')
    assert.deepEqual(await tab.evaluate(box('.kit-sheet')), grown)
    // For every editor in every host, as the theme is.
    assert.deepEqual((await posted(tab)).filter(({ type }) => type === 'choice')
      .map(({ key, value }) => [key, value]),
    [['wide.presets', 'on'], ['wide.presets', 'off']])
    await click(tab, '.kit-done')
    await STEPS.tell(tab, [{ type: 'choices', values: { 'wide.presets': 'on' } }])
    await click(tab, '.kit-preset')
    assert.true(await tab.evaluate(wide))
    await click(tab, '.kit-done')
    assert.deepEqual(await tab.evaluate(box('.kit-sheet')), sheet)
    assert.deepEqual(await tab.evaluate(box('.kit-glass')), glass)

    // Settings is deep and used beside the editor, so it opens in the
    // drawer: under the header, inside the window, and neither the
    // glass nor the sheet moves for it.
    await click(tab, '.kit-settings')
    assert.false(await tab.evaluate(wide))
    assert.deepEqual(await tab.evaluate(box('.kit-glass')), glass)
    assert.deepEqual(await tab.evaluate(box('.kit-sheet')), sheet)
    const drawer = await tab.evaluate(box('.kit-drawer'))
    const header = await tab.evaluate(box('.kit-header'))
    assert.true(drawer[1] >= header[3])
    assert.true(drawer[2] <= app[2] && drawer[3] <= app[3])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a band of the Mix is heard alone by a click or a hold, until the sheet shuts', async (assert) => {
  const steps = [['click', '.kit-bands-open'],
    ['bands', [120, 800, 5000], [20, 100, 60, 0]]]
  const heard = (tab) => tab.evaluate(`[...document.querySelectorAll(
    '.kit-band-hear[aria-pressed="true"]')].map((el) => el.dataset.hear).join()`)
  const last = async (tab) => (await posted(tab)).filter(({ type }) =>
    type === 'hear').at(-1)
  const [on, off] = [
    (band) => ({ type: 'hear', set: 'mix', band, how: 'round' }),
    { type: 'hear', set: 'mix', band: null }
  ]
  await onGallery('main', steps, async (tab) => {
    const settings = await tab.evaluate('window.kit.store.get().values.join()')
    await click(tab, '[data-hear="1"]')
    assert.is(await heard(tab), '1')
    assert.deepEqual(await last(tab), on(2))
    // Another takes its place, and a press on that one stops it.
    await click(tab, '[data-hear="2"]')
    assert.is(await heard(tab), '2')
    assert.deepEqual(await last(tab), on(3))
    await click(tab, '[data-hear="2"]')
    assert.is(await heard(tab), '')
    assert.deepEqual(await last(tab), off)

    // Held, it lasts as long as it is held.
    await STEPS.press(tab, ['[data-hear="0"]', 0])
    assert.is(await heard(tab), '0')
    await tab.evaluate('new Promise((resolve) => setTimeout(resolve, 450))')
    await tab.evaluate(`document.querySelector('[data-hear="0"]')
      .dispatchEvent(new PointerEvent('pointerup', { bubbles: true })) ?? true`)
    assert.is(await heard(tab), '')

    // Only what is changed, of the whole and then of a band.
    await click(tab, '.kit-hear-change')
    assert.deepEqual(await last(tab),
      { type: 'hear', set: 'mix', band: null, how: 'change' })
    await click(tab, '[data-hear="1"]')
    assert.deepEqual(await last(tab), { ...on(2), how: 'change' })
    await click(tab, '.kit-hear-change')
    assert.deepEqual(await last(tab), on(2))
    await click(tab, '[data-hear="1"]')
    assert.deepEqual(await last(tab), off)

    // It is no setting, and it ends with the sheet.
    assert.is(await tab.evaluate('window.kit.store.get().values.join()'), settings)
    await tab.evaluate(`document.querySelector('[data-hear="3"]').click() ?? true`)
    assert.deepEqual(await last(tab), on(4))
    await tab.evaluate(`document.querySelector('.kit-done').click() ?? true`)
    await tab.evaluate('new Promise((resolve) => setTimeout(resolve, 200))')
    assert.deepEqual(await last(tab), off)
  })
  // With one band there is nothing to hear alone.
  await onGallery('main', [['click', '.kit-bands-open']], async (tab) =>
    assert.false(await has(tab, '.kit-band-hear')))
})

test('the Mix can be set band by band from the button beside it', async (assert) => {
  const plain = (key) => `(() => {
    const { params, values } = window.kit.store.get()
    const i = params.findIndex((p) => p.key === '${key}')
    const row = params[i]
    return Math.round(row.lo + Math.pow(values[i], row.skew || 1) * (row.hi - row.lo))
  })()`
  const at = (key) => (tab) => tab.evaluate(plain(key))
  const late = (tab) => text(tab, '.kit-bands-late')
  const count = (tab, sel) => tab.evaluate(
    `document.querySelectorAll(${JSON.stringify(sel)}).length`)
  const box = (sel) => `(() => {
    const r = document.querySelector('${sel}').getBoundingClientRect()
    return [r.left, r.top, r.right, r.bottom]
  })()`
  const dbl = async (tab, sel, part) => {
    const [x0, y0, x1, y1] = await tab.evaluate(box(sel))
    const point = { x: x0 + (x1 - x0) * part, y: (y0 + y1) / 2 }
    const press = (type, clickCount) => tab.send('Input.dispatchMouseEvent',
      { type, ...point, button: 'left', clickCount })
    await press('mousePressed', 1)
    await press('mouseReleased', 1)
    await press('mousePressed', 2)
    await press('mouseReleased', 2)
  }
  await onGallery('main', [], async (tab) => {
    // The way in is beside the name, and at rest Mix is its number.
    assert.true(await has(tab, '[data-key="mix"] .kit-title .kit-bands-open'))
    assert.false(await has(tab, '[data-key="mix"][data-banded]'))
    await click(tab, '.kit-bands-open')
    assert.is(await text(tab, '.kit-panel-title'), 'Mix')
    assert.is(await count(tab, '.kit-band'), 1)
    assert.is(await late(tab), 'No latency')
    assert.true(await tab.evaluate(
      'document.querySelector(".kit-one-band").disabled'))

    // One band is the plain Mix: dragged down, Mix goes down.
    await STEPS.drag(tab, ['[data-band="0"]', -30])
    const mix = await at('mix')(tab)
    assert.true(mix < 90 && mix > 40, `${mix}`)

    // A double click cuts the band in two there, each half with its
    // mix, and from then on it has latency and says how much.
    await tab.evaluate('window.posted.length = 1')
    await dbl(tab, '.kit-bands', 2 / 3)
    assert.is(await at('bands')(tab), 2)
    const border = await at('border_1')(tab)
    assert.true(Math.abs(border - 2000) < 150, `${border}`)
    assert.is(await at('mix_1')(tab), mix)
    assert.is(await at('mix_2')(tab), mix)
    assert.is(await late(tab), '5 ms latency')
    // The host is told of it as one gesture on each setting.
    const sent = (await posted(tab)).map((m) => m.type)
    assert.is(sent.filter((t) => t === 'begin').length,
      sent.filter((t) => t === 'end').length)
    assert.true(sent.indexOf('set') > sent.lastIndexOf('begin') - 1)

    // The upper band is dragged down: its mix alone moves.
    await STEPS.drag(tab, ['[data-band="1"]', -20])
    assert.is(await at('mix_1')(tab), mix)
    assert.true(await at('mix_2')(tab) < mix)

    // The border is dragged down the spectrum, and the latency
    // follows it and says why.
    const [x0, y0, x1, y1] = await tab.evaluate(box('[data-border="0"]'))
    const from = { x: (x0 + x1) / 2, y: (y0 + y1) / 2 }
    const move = (type, x) => tab.send('Input.dispatchMouseEvent',
      { type, x, y: from.y, button: 'left', buttons: 1, clickCount: 1 })
    await move('mousePressed', from.x)
    await move('mouseMoved', from.x - 330)
    assert.true(await has(tab, '[data-border="0"][data-held]'))
    await move('mouseReleased', from.x - 330)
    const low = await at('border_1')(tab)
    assert.true(low < 100 && low >= 25, `${low}`)
    assert.is(await late(tab), low * 2 >= 100 ? '20 ms latency' : '40 ms latency')
    assert.is(await text(tab, '.kit-bands-why'), 'It was 5')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-bands-why").title'),
    'It was 5, for wider bands')

    // With the keyboard: a band is cut with Enter, a border moved a
    // semitone a press and taken away with Delete.
    await STEPS.focus(tab, ['[data-band="1"]'])
    await STEPS.key(tab, ['Enter'])
    assert.is(await at('bands')(tab), 3)
    assert.is(await count(tab, '.kit-border'), 2)
    await STEPS.focus(tab, ['[data-border="1"]'])
    const before = await at('border_2')(tab)
    await STEPS.key(tab, ['ArrowRight'])
    const after = await at('border_2')(tab)
    assert.true(Math.abs(after / before - Math.pow(2, 1 / 12)) < 0.01,
      `${before} ${after}`)
    await STEPS.key(tab, ['Delete'])
    assert.is(await at('bands')(tab), 2)

    // Shut, the bands stand where Mix's number was.
    await click(tab, '.kit-done')
    assert.true(await has(tab, '[data-key="mix"][data-banded]'))
    assert.is(await count(tab, '.kit-bands-spark i'), 2)
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-bands-open").getAttribute("aria-pressed")'),
    'true')

    // Told apart with no latency there is none, whatever the borders, and
    // it says what that costs. Both are one press away from each other.
    await click(tab, '.kit-bands-spark')
    const line = 'document.querySelector(".kit-bands polyline").getAttribute("points")'
    const linear = await tab.evaluate(line)
    await click(tab, '.kit-bands-how')
    assert.is(await late(tab), 'No latency')
    assert.is(await text(tab, '.kit-bands-why'), 'Phase turned')
    assert.not(await tab.evaluate(line), linear)
    await click(tab, '.kit-bands-how')
    assert.true((await late(tab)).endsWith('ms latency'))
    assert.is(await tab.evaluate(line), linear)

    // One band is the plain Mix again, at the lowest band's mix, with
    // no latency.
    await click(tab, '.kit-one-band')
    assert.is(await at('bands')(tab), 1)
    assert.is(await at('mix')(tab), mix)
    assert.is(await late(tab), 'No latency')
    await click(tab, '.kit-done')
    assert.false(await has(tab, '[data-key="mix"][data-banded]'))
  })
})

test('how alike the sides are is on the glass, and its button opens Stereo', async (assert) => {
  const said = 'document.querySelector(".kit-alike-said").textContent'
  const frames = `new Promise((r) => requestAnimationFrame(() =>
    requestAnimationFrame(() => r(true))))`
  const many = (tab, msg) => Array.from({ length: 12 }).reduce(
    (done) => done.then(() => STEPS.tell(tab, [msg])), Promise.resolve())
  await onGallery('tone', [], async (tab) => {
    // Nothing playing: no number and no dot, and the line says so.
    assert.is(await tab.evaluate(said), '')
    assert.true(await tab.evaluate(
      'document.querySelector(".kit-alike-dot").hidden'))

    // Mostly middle: well over nought, and not news.
    await many(tab, sound(0.3, 0.13))
    const over = await tab.evaluate(said)
    assert.true(/^\+0\.[5-9]$/.test(over), over)
    assert.false(await has(tab, '.kit-alike[data-under]'))

    // Mostly sides: under nought, which is.
    await many(tab, sound(0.1, 0.3))
    const under = await tab.evaluate(said)
    assert.true(/^-0\.[5-9]$/.test(under), under)
    assert.true(await has(tab, '.kit-alike[data-under]'))

    // The line is only read: pressing it opens nothing.
    await click(tab, '.kit-alike-line')
    assert.false(await has(tab, '.kit-panel'))

    // The button before it opens the Stereo sheet and shows pressed.
    await click(tab, '.kit-stereo-open')
    assert.is(await text(tab, '.kit-panel-title'), 'Stereo')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-stereo-open").getAttribute("aria-pressed")'),
    'true')
    await many(tab, sound(0.3, 0.13))
    await tab.evaluate(frames)
    const figure = (key) => text(tab, `[data-figure="${key}"] .kit-number`)
    assert.is(await figure('alike'), await tab.evaluate(said))
    // The middle peaks at 0.3 of full scale or a little under.
    const mid = await figure('mid')
    assert.true(['-10', '-11', '-12'].includes(mid), mid)
    assert.true(Number(await figure('side')) < -17)
    // Something has been drawn inside the square.
    assert.true(await tab.evaluate(`(() => {
      const c = document.querySelector('.kit-stereo-picture canvas')
      const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
      let lit = 0
      for (let i = 3; i < d.length; i += 4) lit += d[i] > 150 ? 1 : 0
      return lit > 200
    })()`))

    // The guard is a value like any other, and says Off at its lowest.
    assert.is(await text(tab, '[data-key="sides_from"] .kit-number'), 'Off')

    // Beside it is how fast it falls, and how much of what it takes the
    // middle gets, none as it opens.
    assert.is(await text(tab, '[data-key="sides_makeup"] .kit-number'), '0')
    assert.true((await text(tab, '.kit-stereo [data-key="sides_slope"]'))
      .includes('12'))

    // What it takes can be heard alone, once it takes something: a
    // click and it stays, and with the guard it goes.
    const ears = '.kit-stereo-guard .kit-eq-round'
    const ear = () => tab.evaluate(`(() => {
      const el = document.querySelector('${ears}')
      return [el.disabled, el.getAttribute('aria-pressed')]
    })()`)
    const slid = (by) =>
      STEPS.slide(tab, ['[data-key="sides_from"] .kit-scrub', by])
    const asked = async () => (await posted(tab)).filter(({ type }) =>
      type === 'hear').at(-1)
    assert.deepEqual(await ear(), [true, 'false'])
    await slid(49)
    assert.deepEqual(await ear(), [false, 'false'])
    await click(tab, ears)
    assert.deepEqual(await ear(), [false, 'true'])
    assert.is((await asked()).set, 'guard')
    assert.is((await asked()).band, 1)
    await slid(-400)
    assert.deepEqual(await ear(), [true, 'false'])
    assert.is((await asked()).band, null)

    // Mono is the listen pills' Mid by another name, both ways.
    const heard = `[...document.querySelectorAll('.kit-listen .kit-option')]
      .find((el) => el.getAttribute('aria-pressed') === 'true').textContent`
    await click(tab, '.kit-mono')
    assert.is(await tab.evaluate(heard), 'Mid')
    await click(tab, '.kit-mono')
    assert.is(await tab.evaluate(heard), 'Both')
    await click(tab, { sel: '.kit-listen .kit-option', text: 'Mid' })
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-mono").getAttribute("aria-pressed")'), 'true')

    await click(tab, '.kit-done')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-stereo-open").getAttribute("aria-pressed")'),
    'false')
  })
})

test('the number is the plugin\'s own measure where it sends one', async (assert) => {
  const said = 'document.querySelector(".kit-alike-said").textContent'
  await onGallery('tone', [], async (tab) => {
    // Mostly middle by what was sent, which the page would call well
    // over nought; the plugin, having heard every sample, says under.
    const msg = { ...sound(0.3, 0.13), at: 4800, alike: -0.4 }
    await STEPS.tell(tab, [msg])
    // Shown as it came, at once: it has been eased already.
    assert.is(await tab.evaluate(said), '-0.4')
    assert.true(await has(tab, '.kit-alike[data-under]'))
    await STEPS.tell(tab, [{ ...msg, at: 6400, alike: 0.62 }])
    assert.is(await tab.evaluate(said), '+0.6')
    assert.false(await has(tab, '.kit-alike[data-under]'))
  })
})

test('which side is louder is on the glass under how alike they are', async (assert) => {
  const said = 'document.querySelector(".kit-leans-said").textContent'
  const dot = 'document.querySelector(".kit-leans-dot")'
  const at = `Number(${dot}.style.getPropertyValue('--at'))`
  const named = `document.querySelector('.kit-leans-line')
    .getAttribute('aria-label')`
  await onGallery('tone', [], async (tab) => {
    const tall = 'document.querySelector(".kit-alike").offsetHeight'
    const before = await tab.evaluate(tall)
    assert.is(await tab.evaluate(said), '')
    assert.true(await tab.evaluate(`${dot}.hidden`))
    assert.is(await tab.evaluate(named),
      'Which side is louder: nothing is playing')
    const cases = [
      // leans, said, where along the line, and to a screen reader
      [0, '0.0', 0.5, 'The left and the right are as loud as each other'],
      [3, 'R 3.0', 0.625, 'The right is 3.0 dB louder than the left'],
      [-6, 'L 6.0', 0.25, 'The left is 6.0 dB louder than the right'],
      // The line ends at twelve; the number goes on.
      [-24, 'L 24', 0, 'The left is 24 dB louder than the right'],
      [60, 'R only', 1, 'Only the right is playing']
    ]
    for (const [leans, want, along, aloud] of cases) {
      await STEPS.tell(tab, [{ ...sound(0.3, 0.13), at: 4800, alike: 0.5, leans }])
      assert.is(await tab.evaluate(said), want)
      assert.is(await tab.evaluate(at), along)
      assert.is(await tab.evaluate(named), aloud)
    }
    // It is never news, and nothing grew for it.
    assert.is(await tab.evaluate(tall), before)
    const row = `(() => {
      const r = document.querySelector('.kit-leans-said')
      return r.scrollWidth <= r.clientWidth + 1
    })()`
    assert.true(await tab.evaluate(row), 'its number fits')
    // The sheet says it too.
    await click(tab, '.kit-stereo-open')
    await STEPS.tell(tab, [{ ...sound(0.3, 0.13), at: 6400, alike: 0.5, leans: -1.25 }])
    const figure = '[data-figure="leans"]'
    assert.is(await text(tab, `${figure} .kit-title`), 'Leans left')
    assert.is(await text(tab, `${figure} .kit-value`), '1.3 dB')
  })
})

test('clipped samples are counted beside the lamp, and one press puts both back', async (assert) => {
  const level = '[data-key="level"]'
  const lit = `document.querySelector('${level}').dataset.clipped ?? null`
  const count = () => `document.querySelector('${level} .kit-clipped').textContent`
  const other = `document.querySelector('[data-key="input"] .kit-clipped')
    .textContent`
  const lamp = `document.querySelector('${level} .kit-zone-lamp')
    .getAttribute('aria-label')`
  const msg = { ...sound(0.3, 0.13), at: 4800, alike: 0.5, leans: 0 }
  const box = `(() => {
    const r = document.querySelector('${level}').getBoundingClientRect()
    return [r.left, r.top, r.width, r.height]
  })()`
  await onGallery('tone', [], async (tab) => {
    const before = await tab.evaluate(box)
    await STEPS.tell(tab, [{ ...msg, clipped: 0 }])
    assert.is(await tab.evaluate(count()), '')
    assert.is(await tab.evaluate(lit), null)
    // The count lights the lamp by itself: no reading of the level need
    // have shown the clip.
    await STEPS.tell(tab, [{ ...msg, at: 6400, clipped: 12 }])
    assert.is(await tab.evaluate(count()), '12 clipped')
    assert.is(await tab.evaluate(lit), 'true')
    assert.true((await tab.evaluate(lamp))
      .endsWith('clipped, 12 samples. Put the lamp out'))
    assert.deepEqual(await tab.evaluate(box), before, 'nothing moved')
    // What comes in has one of its own, and nothing there clipped.
    assert.is(await tab.evaluate(other), '')
    // Both stay until they are put back, and go together.
    await STEPS.tell(tab, [{ ...msg, at: 8000, clipped: 12 }])
    assert.is(await tab.evaluate(count()), '12 clipped')
    await click(tab, `${level} .kit-clipped`)
    assert.is(await tab.evaluate(count()), '')
    assert.is(await tab.evaluate(lit), null)
    // One clipped on its way in is put back by itself.
    await STEPS.tell(tab, [{ ...msg, at: 8800, clipped: 13, clippedIn: 4 }])
    assert.is(await tab.evaluate(other), '4 clipped')
    await click(tab, '[data-key="input"] .kit-clipped')
    assert.is(await tab.evaluate(other), '')
    assert.is(await tab.evaluate(count()), '1 clipped')
    // Then counted from there.
    await STEPS.tell(tab, [{ ...msg, at: 9600, clipped: 15 }])
    assert.is(await tab.evaluate(count()), '3 clipped')
    // The longest it gets fits beside the name.
    await STEPS.tell(tab, [{ ...msg, at: 11200, clipped: 123456789 }])
    assert.true(await tab.evaluate(`(() => {
      const name = document.querySelector('${level} .kit-title')
      const words = document.createRange()
      words.selectNodeContents(name)
      return words.getBoundingClientRect().right + 4 <
        document.querySelector('${level} .kit-clipped')
          .getBoundingClientRect().left
    })()`))
  })
})

test('clipped samples are red in the picture of left against right, drawn either way', async (assert) => {
  const frames = `new Promise((r) => requestAnimationFrame(() =>
    requestAnimationFrame(() => r(true))))`
  const red = `(() => {
    const c = document.querySelector('.kit-stereo-picture canvas')
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
    let n = 0
    for (let i = 0; i < d.length; i += 4) {
      if (d[i + 3] > 100 && d[i] > d[i + 1] + 60) n += 1
    }
    return n
  })()`
  await onGallery('tone', [['click', '.kit-stereo-open'], ['widen']], async (tab) => {
    const quiet = sound(0.3, 0.13)
    // Three samples of the thousand on the left at full scale.
    const loud = {
      ...quiet,
      output: quiet.output.map((v, i) => (i % 400 === 1 ? 9000 : v)),
      side: quiet.side.map((v, i) => (i % 400 === 1 ? 9000 : v))
    }
    for (const view of ['Dots', 'Fan']) {
      await click(tab, { sel: '.kit-stereo-views .kit-option', text: view })
      await STEPS.tell(tab, [{ ...quiet, at: 480000 }])
      await tab.evaluate(frames)
      assert.is(await tab.evaluate(red), 0, view)
      await STEPS.tell(tab, [{ ...loud, at: 960000 }])
      await tab.evaluate(frames)
      assert.true(await tab.evaluate(red) > 5, view)
      await STEPS.tell(tab, [{ ...quiet, at: 1440000 }])
    }
  })
})

test('the picture of left against right remembers where the sound has been', async (assert) => {
  const frames = `new Promise((r) => requestAnimationFrame(() =>
    requestAnimationFrame(() => r(true))))`
  // How many points of the picture are lit well out to either side,
  // past a quarter of the way from the middle: faintly, and brightly.
  const wide = `(() => {
    const c = document.querySelector('.kit-stereo-picture canvas')
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
    const out = { faint: 0, bright: 0 }
    for (let y = 0; y < c.height; y += 1) {
      for (let x = 0; x < c.width; x += 1) {
        const far = Math.abs(x - c.width / 2) > c.width / 8
        const up = Math.abs(y - c.height / 2) < c.height / 5
        const lit = d[(y * c.width + x) * 4 + 3]
        if (!far || !up) continue
        if (lit > 150) out.bright += 1
        else if (lit > 8 && lit < 90) out.faint += 1
      }
    }
    return out
  })()`
  await onGallery('tone', [['click', '.kit-stereo-open']], async (tab) => {
    // Wide to begin with and narrowing to the middle alone: by the
    // end nothing new is out at the sides, and what was is still
    // there, fainter.
    await STEPS.sound(tab, [0.2, 0, 0.3])
    await tab.evaluate(frames)
    const narrowed = await tab.evaluate(wide)
    // Steady in the middle from the start: nothing out there but the
    // square's own lines, which the two have alike.
    await STEPS.sound(tab, [0.2, 0])
    await tab.evaluate(frames)
    const steady = await tab.evaluate(wide)
    const said = JSON.stringify({ narrowed, steady })
    assert.true(narrowed.faint - steady.faint > 40, said)
    // (A faint point over a line can tip a few of its points bright.)
    assert.true(Math.abs(narrowed.bright - steady.bright) < 10, said)
  })
})

test('given the whole window the Stereo sheet shows more, and as it sits it does not', async (assert) => {
  const seen = (spec) => `(() => {
    const el = document.querySelector(${JSON.stringify(spec)})
    return Boolean(el && el.getClientRects().length)
  })()`
  const side = 'document.querySelector(".kit-stereo-picture").offsetWidth'
  const more = ['.kit-stereo-views', '.kit-stereo-trace', '.kit-stereo-spread']
  await onGallery('tone', [['click', '.kit-stereo-open']], async (tab) => {
    // As it sits: the picture and its figures, and nothing squeezed in.
    for (const spec of more) assert.false(await tab.evaluate(seen(spec)), spec)
    const small = await tab.evaluate(side)
    await STEPS.widen(tab, [])
    for (const spec of more) assert.true(await tab.evaluate(seen(spec)), spec)
    assert.true(await tab.evaluate(side) > small * 2)
    // And put back, it is as it was.
    await STEPS.widen(tab, [])
    for (const spec of more) assert.false(await tab.evaluate(seen(spec)), spec)
    assert.is(await tab.evaluate(side), small)
  })
})

test('the picture is drawn as dots or as a fan, and the choice is kept', async (assert) => {
  const frames = `new Promise((r) => requestAnimationFrame(() =>
    requestAnimationFrame(() => r(true))))`
  const pressed = `[...document.querySelectorAll('.kit-stereo-views .kit-option')]
    .map((el) => el.textContent + ':' + el.getAttribute('aria-pressed'))`
  // Which way it says it is drawn, and how much of it is lit above
  // and below where a fan stands, three quarters of the way down the
  // square: dots lie all about the middle, and so does their frame;
  // a fan and its frame have nothing under its foot.
  const drawn = `(() => {
    const el = document.querySelector('.kit-stereo-picture')
    const c = el.querySelector('canvas')
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
    const lit = (from, to) => {
      let n = 0
      for (let y = Math.round(c.height * from); y < c.height * to; y += 1) {
        for (let x = 0; x < c.width; x += 1) {
          if (d[(y * c.width + x) * 4 + 3] > 40) n += 1
        }
      }
      return n
    }
    return { view: el.dataset.view, above: lit(0.3, 0.74), under: lit(0.78, 1) }
  })()`
  const steps = [['click', '.kit-stereo-open'], ['widen']]
  await onGallery('tone', steps, async (tab) => {
    assert.deepEqual(await tab.evaluate(pressed), ['Dots:true', 'Fan:false'])
    await STEPS.sound(tab, [0.3, 0.1])
    await tab.evaluate(frames)
    const dots = await tab.evaluate(drawn)
    assert.is(dots.view, 'dots')
    assert.true(dots.above > 500 && dots.under > 50, JSON.stringify(dots))

    await click(tab, '.kit-stereo-views .kit-option:last-child')
    assert.deepEqual(await tab.evaluate(pressed), ['Dots:false', 'Fan:true'])
    await tab.evaluate(frames)
    const fan = await tab.evaluate(drawn)
    assert.is(fan.view, 'fan')
    assert.true(fan.above > 500, JSON.stringify(fan))
    assert.is(fan.under, 0, JSON.stringify(fan))

    // Closed and opened again, it is still a fan.
    await click(tab, '.kit-done')
    await click(tab, '.kit-stereo-open')
    assert.deepEqual(await tab.evaluate(pressed), ['Dots:false', 'Fan:true'])
  })
})

test('the number over ten seconds keeps a moment under nought in sight', async (assert) => {
  const frames = `new Promise((r) => requestAnimationFrame(() =>
    requestAnimationFrame(() => r(true))))`
  // Whether anything red is drawn on the trace, and where its line
  // ends: the newest reading is at the right edge.
  const trace = `(() => {
    const c = document.querySelector('.kit-stereo-trace canvas')
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
    let red = 0
    for (let i = 0; i < d.length; i += 4) {
      if (d[i + 3] > 60 && d[i] > d[i + 1] * 1.6 && d[i] > d[i + 2] * 1.6) red += 1
    }
    return { red, label: c.parentNode.getAttribute('aria-label') }
  })()`
  await onGallery('tone', [], async (tab) => {
    // It is gathered with the sheet shut: ten seconds in which the
    // sides took over for a moment, and came back.
    await STEPS.sound(tab, [0.3, 0.13, 0.02, { seconds: 10 }])
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-alike-said").textContent'), '+0.7')
    await click(tab, '.kit-stereo-open')
    await STEPS.widen(tab, [])
    await STEPS.tell(tab, [{ ...sound(0.3, 0.13), at: 600000, alike: 0.7 }])
    await tab.evaluate(frames)
    const seen = await tab.evaluate(trace)
    assert.true(seen.red > 200, JSON.stringify(seen))
    assert.true(seen.label.includes('under nought for some of it'), seen.label)
  })
  await onGallery('tone', [['click', '.kit-stereo-open'], ['widen']], async (tab) => {
    // Never under: nothing red, and it says so.
    await STEPS.sound(tab, [0.3, 0.05])
    await tab.evaluate(frames)
    const seen = await tab.evaluate(trace)
    assert.is(seen.red, 0, JSON.stringify(seen))
    assert.true(seen.label.includes('over nought throughout'), seen.label)
  })
})

test('each band says how alike the sides are and which is louder', async (assert) => {
  const cells = `[...document.querySelectorAll('.kit-spread-bands > span')]
    .map((el) => [...el.querySelectorAll('span')]
      .map((part) => part.textContent).join(' '))`
  const most = `[...document.querySelectorAll('.kit-spread-bands > span')]
    .map((el) => [...el.querySelectorAll('small')]
      .map((part) => part.textContent).join(' '))`
  const under = `[...document.querySelectorAll('span.kit-band-alike')]
    .map((el) => el.hasAttribute('data-under'))`
  const labels = `[...document.querySelectorAll('.kit-spread-bands > span')]
    .map((el) => el.getAttribute('aria-label'))`
  const told = {
    type: 'signal',
    rate: 48000,
    at: 2048,
    scale: 1000,
    input: [0, 0],
    output: [0, 0],
    side: [0, 0],
    alike: 0.5,
    leans: 0,
    clipped: 0,
    spread: Array(48).fill(100),
    bands: [[1, 0], [0.42, -1.5], [-0.3, 2.25], [0, -60], null]
  }
  await onGallery('tone', [['click', '.kit-stereo-open'], ['widen']], async (tab) => {
    assert.deepEqual(await tab.evaluate(cells), [' ', ' ', ' ', ' ', ' '])
    await STEPS.tell(tab, [told])
    assert.deepEqual(await tab.evaluate(cells),
      ['+1.0 0.0', '+0.4 L 1.5', '-0.3 R 2.3', '+0.0 L only', ' '])
    // Under nought is news, and red, as it is over time.
    assert.deepEqual(await tab.evaluate(under),
      [false, false, true, false, false])
    const said = await tab.evaluate(labels)
    assert.true(said[2].startsWith('320 hertz to 1.3 kilohertz: -0.3 alike. '),
      said[2])
    assert.is(said[4], '5 to 20 kilohertz: silent')
    // Where each has been stays under it for ten seconds of sound.
    const calm = [[1, 0], [0.42, -1.5], [0.5, 0], [0.9, 0], null]
    await STEPS.tell(tab, [{ ...told, at: 48000 * 5, bands: calm }])
    assert.deepEqual(await tab.evaluate(most),
      ['+1.0 0.0', '+0.4 L 1.5', '-0.3 R 2.3', '+0.0 L only', ' '])
    await STEPS.tell(tab, [{ ...told, at: 48000 * 11, bands: calm }])
    assert.deepEqual(await tab.evaluate(most),
      ['+1.0 0.0', '+0.4 L 1.5', '+0.5 0.0', '+0.9 0.0', ' '])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a theme let go of on an editor is kept and put on, or said not to be one', async (assert) => {
  const night = {
    name: 'Night', base: 'dark', colours: { accent: '#ff8800' }
  }
  const drop = (what) => `(() => {
    const data = new DataTransfer()
    data.items.add(new File([${JSON.stringify(JSON.stringify(what))}], 'one.json'))
    document.querySelector('.kit-glass').dispatchEvent(new DragEvent('drop',
      { dataTransfer: data, bubbles: true, cancelable: true }))
    return new Promise((resolve) => setTimeout(() => resolve(true), 60))
  })()`
  const saves = "window.posted.filter(({ type }) => type === 'theme-save')"
  const hint = "document.querySelector('.kit-foot').textContent"
  await onGallery('main', [], async (tab) => {
    await tab.evaluate(drop(night))
    assert.deepEqual(await tab.evaluate(saves),
      [{ type: 'theme-save', theme: night, over: null }])
    // The host has the say: refused, it says why, and nothing changes.
    await STEPS.tell(tab, [{
      type: 'theme-tried', why: 'another theme here is already called Night'
    }])
    assert.true((await tab.evaluate(hint))
      .includes('another theme here is already called Night.'))
    // Kept, it is what the editor wears.
    await tab.evaluate(drop({ ...night, name: 'Dusk' }))
    await STEPS.tell(tab, [{ type: 'theme-tried', saved: 'Dusk' }])
    assert.deepEqual((await posted(tab)).filter(({ key }) => key === 'theme'),
      [{ type: 'choice', key: 'theme', value: 'Dusk' }])
    // A preset is not taken for one.
    await tab.evaluate(drop({ name: 'Warm', values: {} }))
    assert.is((await tab.evaluate(saves)).length, 2)
  })
})

test('what a held note is listened for by is said on its pill and chosen in its panel', async (assert) => {
  const pill = '.kit-stands'
  const press = (n, row) =>
    `.kit-stands-panel > :nth-child(${row}) .kit-option:nth-child(${n})`
  const dot = `document.querySelector('${pill}').dataset.on`
  await onGallery('stands', [], async (tab) => {
    assert.is(await text(tab, pill), 'One note')
    assert.is(await tab.evaluate(dot), 'false')
    await click(tab, pill)
    await click(tab, press(2, 1))
    await click(tab, press(3, 2))
    // The pill says both with the panel open, and it stays open.
    assert.is(await text(tab, pill), 'Chords')
    assert.is(await tab.evaluate(dot), 'true')
    assert.true(await has(tab, '.kit-stands-panel'))
    await click(tab, pill)
    assert.false(await has(tab, '.kit-stands-panel'))
  })
})

test('how far back the stereo readings look is chosen in Settings and told to the plugin', async (assert) => {
  const told = "window.posted.filter(({ type }) => type === 'look-back')"
  await onGallery('tone', [], async (tab) => {
    await tab.evaluate('new Promise((r) => setTimeout(() => r(true), 100))')
    // As it comes there is nothing to say.
    assert.deepEqual(await tab.evaluate(told), [])
    await click(tab, '.kit-settings')
    await click(tab, {
      sel: '[data-setting="stereo-readings"] .kit-option', text: '3 s'
    })
    assert.deepEqual(await tab.evaluate(told),
      [{ type: 'look-back', seconds: 3 }])
    // Chosen in another editor, this one's plugin is told as well.
    await STEPS.tell(tab, [{ type: 'choices', values: { back: '0.1 s' } }])
    assert.deepEqual((await tab.evaluate(told)).at(-1),
      { type: 'look-back', seconds: 0.1 })
  })
})

test('a faint line is round all the sound has done since the sheet was opened', async (assert) => {
  // How much is drawn far out to either side, where only the sides
  // alone reach.
  const out = `(() => {
    const canvas = document.querySelector('.kit-stereo-picture canvas')
    const { width, height } = canvas
    const { data } = canvas.getContext('2d').getImageData(0, 0, width, height)
    let n = 0
    for (let y = Math.round(height * 0.43); y < height * 0.48; y++) {
      for (let x = 0; x < width * 0.35; x++) n += data[(y * width + x) * 4 + 3] > 60
    }
    return n
  })()`
  const wait = 'new Promise((r) => setTimeout(() => r(true), 120))'
  const wave = Array.from({ length: 512 }, (_, i) =>
    Math.round(300 * Math.sin(i / 9)))
  const flat = wave.map(() => 0)
  const msg = (at, output, side) => ({
    ...sound(0.3, 0.13), at, scale: 1000, input: output, output, side, alike: 0, leans: 0
  })
  await onGallery('tone', [['click', '.kit-stereo-open']], async (tab) => {
    await STEPS.tell(tab, [msg(4800, wave, flat)])
    await tab.evaluate(wait)
    const before = await tab.evaluate(out)
    await STEPS.tell(tab, [msg(9600, flat, wave)])
    // Long after, the sides themselves are gone from the picture.
    await STEPS.tell(tab, [msg(48000 * 20, wave, flat)])
    await tab.evaluate(wait)
    const after = await tab.evaluate(out)
    assert.true(after > before + 20, `${before}, then ${after}`)
  })
})

test('the average stands in the bar as a mark, and what clipped with no window open is told', async (assert) => {
  const marked = (key) => `(() => {
    const all = [...document.querySelectorAll(
      '[data-key="${key}"] .kit-segment')]
    const i = all.findIndex((el) => el.hasAttribute('data-mean'))
    return i < 0 ? null : [i, Number(all[i].style.getPropertyValue('--mean'))]
  })()`
  const msg = { ...sound(0.3, 0.13), at: 4800, alike: 0.5, leans: 0 }
  await onGallery('tone', [], async (tab) => {
    assert.is(await tab.evaluate(marked('level')), null)
    await STEPS.tell(tab, [{ ...msg, means: [-42, -18], clipped: 0, clippedShut: 12 }])
    assert.deepEqual(await tab.evaluate(marked('input')), [0, 0.5])
    assert.deepEqual(await tab.evaluate(marked('level')), [1, 0.5])
    // Clips from before are not news: no lamp and no count, but told
    // to who asks.
    assert.is(await tab.evaluate(`document.querySelector(
      '[data-key="level"]').dataset.clipped ?? null`), null)
    await click(tab, '.kit-tool.kit-help')
    await STEPS.hover(tab, ['[data-key="level"] .kit-zone-lamp'])
    await tab.evaluate('new Promise((r) => setTimeout(() => r(true), 400))')
    const tip = await text(tab, '.kit-tip span')
    assert.true(tip.includes(
      'Before this window opened, 12 samples had clipped.'), tip)
    // The bar's own help says what the mark is.
    await STEPS.hover(tab, ['[data-key="level"] .kit-zone-green'])
    await tab.evaluate('new Promise((r) => setTimeout(() => r(true), 400))')
    const bar = await text(tab, '.kit-tip span')
    assert.true(bar.includes('average over a third of a second'), bar)
    // Silent, there is no mark.
    await STEPS.tell(tab, [{ ...msg, at: 9600, means: [-120, -120] }])
    assert.is(await tab.evaluate(marked('level')), null)
  })
})

test('where two bands part is dragged, told to the plugin and kept', async (assert) => {
  const widths = `(() => {
    const all = [...document.querySelectorAll('.kit-spread-bands > span')]
      .map((el) => el.getBoundingClientRect().width)
    const sum = all.reduce((a, b) => a + b)
    return all.map((w) => Math.round(w / sum * 100))
  })()`
  const grip = (k) => `document.querySelectorAll('.kit-spread-border')[${k}]`
  const at = (k) => `(() => {
    const el = ${grip(k)}
    const box = el.getBoundingClientRect()
    return { x: box.left + box.width / 2, y: box.top + box.height / 2,
      w: el.parentNode.getBoundingClientRect().width }
  })()`
  const said = (k) => `${grip(k)}.getAttribute('aria-valuetext')`
  const kept = "localStorage.getItem('kit-stereo-borders')"
  const press = (tab, type, x, y, buttons = 1) =>
    tab.send('Input.dispatchMouseEvent', {
      type, x, y, button: 'left', buttons, clickCount: 1
    })
  const steps = [['click', '.kit-stereo-open'], ['widen']]
  const borders = async (tab) => (await posted(tab))
    .filter(({ type }) => type === 'borders').at(-1)?.hz
  await onGallery('tone', steps, async (tab) => {
    assert.deepEqual(await tab.evaluate(widths), [20, 20, 20, 20, 20])
    // As they come there is nothing to tell.
    assert.is(await borders(tab), undefined)
    const { x, y, w } = await tab.evaluate(at(1))
    await press(tab, 'mousePressed', x, y)
    await press(tab, 'mouseMoved', x + w * 0.1, y)
    const wider = await tab.evaluate(widths)
    assert.true(Math.abs(wider[1] - 30) <= 1 && Math.abs(wider[2] - 10) <= 1,
      JSON.stringify(wider))
    // It stops an octave from the next, however far it is dragged.
    await press(tab, 'mouseMoved', x + w * 0.6, y)
    await press(tab, 'mouseReleased', x + w * 0.6, y, 0)
    assert.is((await borders(tab))[1], 631)
    assert.deepEqual(JSON.parse(await tab.evaluate(kept)), await borders(tab))
    // By the keys, a semitone and an octave.
    await tab.evaluate(`${grip(1)}.focus()`)
    await STEPS.key(tab, ['ArrowLeft'])
    assert.is((await borders(tab))[1], 596)
    assert.is(await tab.evaluate(said(1)), await tab.evaluate(
      `${grip(1)}.textContent`))
    // The bands are named by where they part now.
    const label = await tab.evaluate(`document.querySelector(
      '.kit-spread-bands > span:nth-child(2)').getAttribute('aria-label')`)
    assert.is(label, '80 to 600 hertz: silent')
    assert.deepEqual(await tab.evaluate(spills), [])
    // The sheet shut and opened again, they are where they were left.
    await click(tab, '.kit-done')
    await click(tab, '.kit-stereo-open')
    assert.is(await tab.evaluate(`${grip(1)}.getAttribute('aria-valuenow')`),
      '596')
    // Double-clicked, all four are back.
    await tab.evaluate(`${grip(1)}.dispatchEvent(
      new MouseEvent('dblclick', { bubbles: true })) ?? true`)
    assert.deepEqual(await tab.evaluate(widths), [20, 20, 20, 20, 20])
    assert.is(await tab.evaluate(kept), null)
    assert.is(Math.round((await borders(tab))[1]), 317)
  })
})

test('which side was louder over ten seconds is drawn, the left over the middle', async (assert) => {
  const frames = `new Promise((r) => requestAnimationFrame(() =>
    requestAnimationFrame(() => r(true))))`
  // How much is drawn in the upper and the lower half, past the letters.
  const drawn = `(() => {
    const c = document.querySelector('.kit-leans-trace canvas')
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
    const lit = (from, to) => {
      let n = 0
      for (let y = Math.round(c.height * from); y < c.height * to; y += 1) {
        for (let x = 40; x < c.width; x += 1) {
          if (d[(y * c.width + x) * 4 + 3] > 60) n += 1
        }
      }
      return n
    }
    return { left: lit(0, 0.44), right: lit(0.56, 1),
      label: c.parentNode.getAttribute('aria-label') }
  })()`
  const steps = [['click', '.kit-stereo-open'], ['widen']]
  for (const [leans, one, other] of [[-6, 'left', 'right'], [6, 'right', 'left']]) {
    await onGallery('tone', steps, async (tab) => {
      for (const k of [1, 2, 3, 4]) {
        await STEPS.tell(tab, [
          { ...sound(0.3, 0.13), at: k * 48000, alike: 0.5, leans }
        ])
      }
      await tab.evaluate(frames)
      const seen = await tab.evaluate(drawn)
      assert.true(seen[one] > 100 && seen[other] === 0, JSON.stringify(seen))
      const by = `${leans < 0 ? 'L' : 'R'} 6.0`
      assert.true(seen.label.endsWith(`from ${by} to ${by} dB`), seen.label)
    })
  }
})

test('what the guard takes is seen: the sides before it, dashed over what is left', async (assert) => {
  const frames = `new Promise((r) => requestAnimationFrame(() =>
    requestAnimationFrame(() => r(true))))`
  const label = `document.querySelector(
    '.kit-stereo-spread .kit-strip-room').getAttribute('aria-label')`
  // How much is drawn high up in the bass, left of the guard.
  const high = `(() => {
    const c = document.querySelector('.kit-stereo-spread canvas')
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
    let n = 0
    for (let y = Math.round(c.height * 0.15); y < c.height * 0.5; y += 1) {
      for (let x = 0; x < c.width * 0.2; x += 1) {
        if (d[(y * c.width + x) * 4 + 3] > 60) n += 1
      }
    }
    return n
  })()`
  const told = (more) => ({
    ...sound(0.3, 0.13),
    alike: 0.5,
    leans: 0,
    spread: Array.from({ length: 48 }, (_, k) => (k < 15 ? 20 : 200)),
    bands: [null, null, null, null, null],
    ...more
  })
  const steps = [['click', '.kit-stereo-open'], ['widen'],
    ['slide', '[data-key="sides_from"] .kit-scrub', 49]]
  await onGallery('tone', steps, async (tab) => {
    await STEPS.tell(tab, [told({ at: 4800, before: null })])
    await tab.evaluate(frames)
    assert.is(await tab.evaluate(high), 0)
    assert.true((await tab.evaluate(label)).includes('at most 2 percent. '))
    assert.false(await has(tab, '.kit-stereo-spread[data-before]'))
    await STEPS.tell(tab, [told({ at: 9600, before: Array(48).fill(700) })])
    await tab.evaluate(frames)
    assert.true(await tab.evaluate(high) > 30)
    assert.true((await tab.evaluate(label))
      .includes('at most 2 percent, and 70 before the guard. '))
    assert.true(await has(tab, '.kit-stereo-spread[data-before]'))
    // Off, it goes again.
    await STEPS.tell(tab, [told({ at: 14400, before: null })])
    await tab.evaluate(frames)
    assert.is(await tab.evaluate(high), 0)
  })
})

test('the guard is put where the bass on the sides is seen to be', async (assert) => {
  const frames = `new Promise((r) => requestAnimationFrame(() =>
    requestAnimationFrame(() => r(true))))`
  const guard = `document.querySelector(
    '.kit-stereo [data-key="sides_from"] .kit-number').textContent`
  const room = `(() => {
    const box = document.querySelector('.kit-stereo-spread .kit-strip-room')
      .getBoundingClientRect()
    return { x: box.left, y: box.top + box.height / 2, w: box.width }
  })()`
  const label = `document.querySelector(
    '.kit-stereo-spread .kit-strip-room').getAttribute('aria-label')`
  const press = (tab, type, point, buttons = 1) =>
    tab.send('Input.dispatchMouseEvent', {
      type, ...point, button: 'left', buttons, clickCount: 1
    })
  const steps = [['click', '.kit-stereo-open'], ['widen']]
  await onGallery('tone', steps, async (tab) => {
    assert.true((await tab.evaluate(label)).includes('nothing has played'))
    await STEPS.sound(tab, [0.3, 0.13])
    await tab.evaluate(frames)
    // Read out for someone who cannot see it: how much of the bass
    // is on the sides, and where the guard is.
    const said = await tab.evaluate(label)
    assert.true(/Below 110 hertz, at most \d+ percent/.test(said), said)
    assert.true(said.includes('Sides from: Off'), said)

    // 20 Hz to 20 kHz is three tenfolds, so 100 Hz is 0.233 of the
    // way along. Pressed there, the guard is there, and dragged on
    // to where 200 Hz is, it follows.
    const { x, y, w } = await tab.evaluate(room)
    const at = (hz) => ({ x: x + w * Math.log10(hz / 20) / 3, y })
    await press(tab, 'mouseMoved', at(100), 0)
    await press(tab, 'mousePressed', at(100))
    assert.is(await tab.evaluate(guard), '100')
    await press(tab, 'mouseMoved', at(200))
    assert.is(await tab.evaluate(guard), '200')
    // Past where Sides from ends the setting after it goes on, as far
    // as the strip does, and the number is the one number.
    await press(tab, 'mouseMoved', at(5000))
    assert.is(await tab.evaluate(guard), '5000')
    // Off the start it is Off.
    await press(tab, 'mouseMoved', { x: x - 30, y })
    // Nought, which the plugin's own words for it call Off.
    assert.is(await tab.evaluate(guard), '0')
    await press(tab, 'mouseMoved', at(120))
    await press(tab, 'mouseReleased', at(120), 0)
    assert.is(await tab.evaluate(guard), '120')
    assert.true((await tab.evaluate(label)).includes('Sides from: 120 Hz'))

    // How fast it falls is told with it.
    await click(tab, '.kit-stereo [data-key="sides_slope"] .kit-chooser')
    await tab.evaluate('document.activeElement.nextElementSibling.click()')
    assert.true((await tab.evaluate(label)).includes('120 Hz, 24 dB/oct'))
    // And how much is taken, once it is not all.
    await STEPS.slide(tab, ['.kit-stereo [data-key="sides_taken"] .kit-scrub', -40])
    assert.true(/24 dB\/oct, \d+% taken/.test(await tab.evaluate(label)))

    // By the keyboard the one number goes on over 300 Hz and back, and
    // both settings are told.
    await press(tab, 'mousePressed', at(300))
    await press(tab, 'mouseReleased', at(300), 0)
    const key = async (name) => {
      await tab.evaluate(`document.querySelector(
        '.kit-stereo [data-key="sides_from"] [role="slider"], ' +
        '.kit-stereo [data-key="sides_from"][role="slider"]').focus()`)
      await STEPS.key(tab, [name])
      return Number(await tab.evaluate(guard))
    }
    const up = await key('ArrowUp')
    assert.true(up > 300 && up < 500, String(up))
    const down = await key('ArrowDown')
    assert.true(down < up && down >= 300, String(down))
    // Low down, where bass is, a press is a step of 5 Hz.
    await press(tab, 'mousePressed', at(100))
    await press(tab, 'mouseReleased', at(100), 0)
    assert.is(await key('ArrowUp'), 105)
    assert.is(await key('ArrowDown'), 100)
    assert.is(await key('ArrowDown'), 95)
    await key('Delete')
    assert.is(await key('ArrowUp'), 5)
    assert.is(await key('ArrowUp'), 10)
    assert.is(await key('ArrowDown'), 5)
  })
})

// What in an open panel is cut off or made to scroll, and what in its
// bar lies over something else in the bar.
const cut = `(() => {
  const all = [...document.querySelectorAll('.kit-panel, .kit-panel *')]
  const short = all.filter((el) =>
    el.scrollHeight > el.clientHeight + 1 &&
    ['auto', 'scroll'].includes(getComputedStyle(el).overflowY))
  const bar = [...document.querySelectorAll('.kit-panel-bar > *')]
    .map((el) => [el, el.getBoundingClientRect()])
    .filter(([, r]) => r.width)
  const over = bar.filter(([, a], i) => bar.some(([, b], j) => j > i &&
    a.right > b.left + 1 && b.right > a.left + 1 &&
    a.bottom > b.top + 1 && b.bottom > a.top + 1))
  // A button's mark lies inside the button.
  const out = [...document.querySelectorAll('.kit-panel-bar button svg')]
    .filter((el) => {
      const [a, b] = [el, el.parentElement].map((e) => e.getBoundingClientRect())
      return a.left < b.left - 1 || a.right > b.right + 1
    }).map((el) => el.parentElement)
  return [...short, ...over.map(([el]) => el), ...out]
    .map((el) => el.className)
})()`

const SHAPES = [
  ['at its own size', {}],
  ['in a tall window', { width: 1250, height: 920 }],
  ['in a narrow window', { width: 620, height: 700 }],
  ['in a short wide window', { width: 1300, height: 420 }]
]

const opened = (assert, page, open, density, [where, size]) =>
  withGallery((site) => withBrowser(async (browser) => {
    const scene = { name: 'test', page, steps: [], ...size }
    const tab = await openGallery(browser, site, scene)
    const said = `${open}, ${density}, ${where}`
    try {
      await tab.evaluate(
        `document.documentElement.dataset.density = '${density}'`)
      const glass = `(() => {
        const r = document.querySelector('.kit-glass').getBoundingClientRect()
        return [r.left, r.top, r.right, r.bottom].map(Math.round)
      })()`
      const before = await tab.evaluate(glass)
      await click(tab, open)
      // Either it is whole in the sheet, or it is laid over it all, and
      // the glass is moved by neither.
      assert.deepEqual(await tab.evaluate(glass), before, said)
      const isWide = await tab.evaluate(
        'document.querySelector(".kit-sheet").hasAttribute("data-wide")')
      if (!isWide) {
        assert.deepEqual(await tab.evaluate(cut), [], said)
        assert.deepEqual(await tab.evaluate(crowded), [], said)
      }
      assert.deepEqual(await tab.evaluate(spills), [], said)
    } finally {
      await tab.close()
    }
  }))

test('in the sheet no panel is cut off or scrolls, whatever the window', async (assert) => {
  const opens = [
    ['main', '.kit-preset'],
    ['tone', '.kit-open-tube'],
    ['tone', '.kit-open-transformer']
  ]
  const cases = SHAPES.flatMap((shape) => opens.flatMap(([page, open]) =>
    ['regular', 'dense'].map((density) => [page, open, density, shape])))
  await cases.reduce((done, [page, open, density, shape]) =>
    done.then(() => opened(assert, page, open, density, shape)),
  Promise.resolve())
})

test('settings are chosen in the drawer and kept for every editor', async (assert) => {
  const pick = (row, name) => ({
    sel: `[data-setting="${row}"] .kit-option`, text: name
  })
  const root = (name) => `document.documentElement.dataset.${name}`
  await onGallery('main', [['click', '.kit-settings']], async (tab) => {
    const tabbed = (name) => ({ sel: '.kit-drawer-tab', text: name })
    await click(tab, pick('density', 'Dense'))
    await click(tab, pick('theme', 'Light'))
    await click(tab, tabbed('Feel'))
    await click(tab, pick('peak-hold', 'Until pressed'))
    await click(tab, tabbed('Look'))
    await click(tab, pick('motion', 'Still'))

    assert.is(await tab.evaluate(root('density')), 'dense')
    assert.is(await tab.evaluate(root('theme')), 'light')
    assert.is(await tab.evaluate(root('motion')), 'still')
    assert.deepEqual(await tab.evaluate('JSON.parse(localStorage.getItem("kit-prefs"))'),
      {
        hold: 'Until pressed',
        motion: 'Still',
        fine: 'With Shift',
        fall: 'Medium',
        before: 'Shown',
        grain: 'Fine',
        pace: 'Quick',
        leans: 'As it is',
        deep: '96 dB',
        parts: 'Together',
        lows: 'Quick',
        piano: 'Shown',
        reach: '12 dB',
        snap: 'In quarters',
        zoom: '1x',
        shown: 'In and out',
        taken: 'Shown',
        loud: 'Shown',
        back: '0.3 s',
        screen: 'Picture'
      })
    assert.deepEqual(await tab.evaluate(spills), [])

    await click(tab, pick('theme', 'Auto'))
    assert.is(await tab.evaluate('localStorage.getItem("kit-theme")'), null)
    await STEPS.key(tab, ['Escape'])
    assert.false(await has(tab, '.kit-panel'))
    // Each was said to the host, to keep for every editor in every
    // host: following the computer by its name there.
    const said = (key, value) => ({ type: 'choice', key, value })
    assert.deepEqual(await posted(tab), [
      said('density', 'dense'), said('theme', 'light'),
      said('hold', 'Until pressed'), said('motion', 'Still'),
      said('theme', 'system')
    ])
  })
})

test('help only adds: the foot says the same, and a card says the rest', async (assert) => {
  const hover = ['hover', `${key('drive')} .kit-scrub`]
  const foot = 'How hard the signal is pushed into the shaper'
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
  await onGallery('main', [hover], async (tab) => {
    // Off: the foot explains, and no card comes.
    assert.is(await text(tab, '.kit-hint-about'), foot)
    await wait(700)
    assert.false(await has(tab, '.kit-tip'))

    await click(tab, '.kit-help')
    await STEPS.hover(tab, hover.slice(1))
    await wait(300)
    assert.is(await text(tab, '.kit-hint-about'), foot)
    assert.is(await text(tab, '.kit-tip b'), 'Drive')
    assert.is(await text(tab, '.kit-tip span'),
      `${foot}. From 0.0 dB to 36.0 dB. Rests at 12.0 dB.`)
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-help").ariaPressed'), 'true')

    // And off again is as it was.
    await click(tab, '.kit-help')
    await STEPS.hover(tab, hover.slice(1))
    await wait(700)
    assert.is(await text(tab, '.kit-hint-about'), foot)
    assert.false(await has(tab, '.kit-tip'))
  })
})

test('the plugin\'s own bypass is one press, and says which it is', async (assert) => {
  await onGallery('main', [['click', '.kit-power']], async (tab) => {
    const sent = await posted(tab)

    assert.is(types(sent), 'begin set end')
    assert.deepEqual([sent[1].id, sent[1].value], [5, 1])
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-power").ariaLabel'),
    'Bypassed. Press to turn on')
    assert.is(await tab.evaluate('document.documentElement.dataset.bypassed'), 'true')
  })
})

test('groups show one at a time, and every group\'s values in its tab', async (assert) => {
  const titles = `[...document.querySelectorAll('.kit-setting .kit-title')]
    .map((el) => el.textContent)`
  await onGallery('groups', [], async (tab) => {
    assert.deepEqual(await tab.evaluate(titles),
      ['Cutoff', 'Resonance', 'Low', 'High'])
    assert.is(await tab.evaluate('document.querySelectorAll(".kit-tab i").length'), 12)

    await tab.evaluate('document.querySelectorAll(".kit-tab")[0].click() ?? true')
    assert.deepEqual(await tab.evaluate(titles), ['Drive', 'Tone', 'Mix', 'Output'])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a group shows those of its settings that are in use, in their order', async (assert) => {
  // The titles as they stand across the sheet, and the first tab's bars.
  const stand = `(() => {
    const box = (el) => el.getBoundingClientRect()
    const shown = [...document.querySelectorAll('.kit-setting')]
      .filter((el) => box(el).width)
      .sort((a, b) => box(a).top - box(b).top || box(a).left - box(b).left)
    return {
      titles: shown.map((el) => el.querySelector('.kit-title').textContent),
      bars: document.querySelector('.kit-tab').querySelectorAll('i').length
    }
  })()`
  await onGallery('some', [], async (tab) => {
    const tell = async (at) => {
      const values = PARAMS.map((row) => at[row.key] ?? row.default)
      const texts = PARAMS.map(() => '1')
      await STEPS.tell(tab, [{ type: 'state', values, texts }])
      return tab.evaluate(stand)
    }
    const first = await tell({ drive: 1, mix: 0 })
    assert.is(first.titles[0], 'Drive')
    assert.false(first.titles.includes('Mix'))
    assert.is(first.titles.length, first.bars)

    const then = await tell({ drive: 0, mix: 1 })
    assert.is(then.titles[0], 'Mix')
    assert.false(then.titles.includes('Drive'))
    assert.is(then.bars, first.bars)
    assert.deepEqual(await tab.evaluate(spills), [])
    // One that was out of sight could not be measured, so it is as it
    // comes into it: as large as a page that began with it has it.
    await STEPS.wait(tab, [90])
    const fit = "document.querySelector('[data-key=mix] .kit-value').style.getPropertyValue('--fit')"
    const now = await tab.evaluate(fit)
    await tab.evaluate("window.dispatchEvent(new Event('resize')) ?? true")
    await STEPS.wait(tab, [90])
    assert.is(now, await tab.evaluate(fit))
  })
})

test('a page is told which group is shown, the first one too', async (assert) => {
  await onGallery('groups', [], async (tab) => {
    const shown = 'document.body.dataset.shown'
    assert.is(await tab.evaluate(shown), 'Filter')

    await tab.evaluate('document.querySelectorAll(".kit-tab")[2].click() ?? true')
    assert.is(await tab.evaluate(shown), 'Stereo')
  })
})

test('a fader is dragged up and down, as one gesture', async (assert) => {
  await onGallery('pairs', [], async (tab) => {
    await STEPS.drag(tab, [`${key('feed')} .kit-fader-track`, 30])
    const sent = await posted(tab)

    assert.is(types(sent), 'begin set end')
    assert.is(sent[1].id, 14)
    assert.true(sent[1].value > PARAMS[14].default)
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a slider is slid along as one gesture, and says its number only when touched', async (
  assert
) => {
  const track = `${key('cutoff')} .kit-slider-track`
  const said = `document.querySelector('${key('cutoff')}').textContent`
  const thumb = `(() => {
    const of = (sel) => document.querySelector(sel).getBoundingClientRect()
    const [line, dot] = [of('${track}'), of('${key('cutoff')} .kit-slider-thumb')]
    return [dot.left >= line.left - 0.5, dot.right <= line.right + 0.5]
  })()`
  await onGallery('lists', [], async (tab) => {
    const number = `getComputedStyle(document.querySelector(
      '${key('cutoff')} .kit-slider-said')).opacity`
    await STEPS.away(tab)
    assert.is(await tab.evaluate(number), '0')
    await STEPS.hover(tab, [track])
    assert.is(await tab.evaluate(number), '1')
    await STEPS.slide(tab, [track, 30])
    const sent = await posted(tab)

    assert.is(types(sent), 'begin set end')
    assert.is(sent[1].id, 12)
    assert.true(sent[1].value > PARAMS[12].default)
    // Its number is typed as any other is: a digit, with it in hand.
    const pads = `${key('cutoff')} .kit-slider-said`
    await STEPS.focus(tab, [track])
    await STEPS.key(tab, ['4'])
    assert.true(await has(tab, `${pads} .kit-entry`))
    await STEPS.key(tab, ['Escape'])
    await STEPS.dblclick(tab, [pads])
    await STEPS.type(tab, ['40', 'Enter'])
    assert.contains(await text(tab, pads), '40')
    assert.contains(await tab.evaluate(said), 'Closed')
    // The thumb stays on its line at either end.
    await STEPS.slide(tab, [track, 900])
    assert.deepEqual(await tab.evaluate(thumb), [true, true])
    await STEPS.slide(tab, [track, -1800])
    assert.deepEqual(await tab.evaluate(thumb), [true, true])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a fader\'s number is typed over, and its menu is the setting\'s', async (
  assert
) => {
  const says = (id) => `(() => {
    const { params, texts } = window.kit.store.get()
    return texts[params.findIndex((row) => row.key === '${id}')]
  })()`
  await onGallery('pairs', [], async (tab) => {
    const cap = `${key('output')} .kit-fader-cap`
    await STEPS.dblclick(tab, [cap])
    assert.true(await has(tab, `${cap} .kit-entry`))
    await STEPS.type(tab, ['-6', 'Enter'])
    assert.is(await tab.evaluate(says('output')), '-6.0 dB')
    assert.is(types(await posted(tab)), 'begin set end')
    await STEPS.menu(tab, [cap])
    assert.contains(await text(tab, '.kit-pop'), 'Type a value')
    assert.contains(await text(tab, '.kit-pop'), 'Copy')
  })
})

test('a fader whose line is its meter shows the level it sets', async (assert) => {
  const fills = `[...document.querySelectorAll(
    '${key('output')} .kit-segment')].map((el) =>
    Number(el.style.getPropertyValue('--fill')))`
  const at = `Number(document.querySelector(
    '${key('output')} .kit-fader-track').style.getPropertyValue('--at'))`
  await onGallery('pairs', [], async (tab) => {
    const meter = (level) => STEPS.tell(tab, [{
      type: 'meters', levels: [level, 0.5], levelTexts: ['', '']
    }])
    const rest = await tab.evaluate(at)
    await meter(0)
    assert.deepEqual([...new Set(await tab.evaluate(fills))], [0])
    await meter(0.7)
    const half = await tab.evaluate(fills)
    assert.is(half[0], 1)
    assert.is(half.at(-1), 0)
    await meter(1)
    assert.true((await tab.evaluate(fills)).filter((fill) => fill === 1)
      .length > half.filter((fill) => fill === 1).length)
    // The level plays under the cap and never moves it.
    assert.is(await tab.evaluate(at), rest)
  })
})

test('opposed settings trade: what one gains the other gives up', async (assert) => {
  await onGallery('pairs', [], async (tab) => {
    await STEPS.slide(tab, [`${key('mid')} .kit-oppose`, 40])
    const sent = await posted(tab)
    const [mid, side] = await tab.evaluate(
      '[6, 7].map((i) => window.kit.store.get().values[i])')

    assert.is(types(sent), 'begin begin set set end end')
    assert.true(mid > 0.5)
    assert.true(Math.abs(mid + side - 1) < 1e-9)
  })
})

test('either number over an opposed line is typed, and has its own menu', async (
  assert
) => {
  const values = '[6, 7].map((i) => window.kit.store.get().values[i])'
  const near = (a, b) => a.every((x, i) => Math.abs(x - b[i]) < 1e-6)
  await onGallery('pairs', [], async (tab) => {
    const [mid, side] = [1, 2].map((n) =>
      `${key('mid')} .kit-side:nth-child(${n}) .kit-value`)
    await STEPS.dblclick(tab, [mid])
    await STEPS.type(tab, ['70%', 'Enter'])
    assert.true(near(await tab.evaluate(values), [0.7, 0.3]))
    assert.is(types(await posted(tab)), 'begin begin set set end end')
    await STEPS.dblclick(tab, [side])
    await STEPS.type(tab, ['40%', 'Enter'])
    assert.true(near(await tab.evaluate(values), [0.6, 0.4]))
    // From the keys the line is typed as its first number.
    await STEPS.focus(tab, ['.kit-oppose'])
    await STEPS.key(tab, ['5'])
    assert.true(await has(tab, `${mid} .kit-entry`))
    await STEPS.key(tab, ['Escape'])
    for (const on of [side, mid]) {
      await STEPS.menu(tab, [on])
      await click(tab, { sel: '.kit-pop button', text: 'Type a value' })
      assert.true(await has(tab, `${on} .kit-entry`))
      await STEPS.key(tab, ['Escape'])
    }
  })
})

test('the stretch between a span\'s ends is moved whole by the keys', async (
  assert
) => {
  const values = '[8, 9].map((i) => window.kit.store.get().values[i])'
  await onGallery('pairs', [], async (tab) => {
    const wide = ([lo, hi]) => hi - lo
    const before = await tab.evaluate(values)
    await STEPS.focus(tab, ['.kit-span-fill'])
    await STEPS.key(tab, ['ArrowRight'])
    const after = await tab.evaluate(values)
    assert.true(after[0] > before[0])
    assert.true(Math.abs(wide(after) - wide(before)) < 1e-9)
    assert.is(types(await posted(tab)), 'begin begin set set end end')
    // It stops with its width kept when an end has nowhere to go.
    for (let i = 0; i < 60; i++) await STEPS.key(tab, ['ArrowLeft'])
    const least = await tab.evaluate(values)
    assert.true(least[0] < 0.02)
    assert.true(Math.abs(wide(least) - wide(before)) < 1e-9)
    await STEPS.key(tab, ['Delete'])
    assert.deepEqual(await tab.evaluate(values), before)
    assert.is(await tab.evaluate(`document.querySelector('.kit-span-fill')
      .getAttribute('aria-label')`), 'Low to High, together')
  })
})

test('linked settings keep their gap, until the link is let go', async (assert) => {
  const values = '[10, 11].map((i) => window.kit.store.get().values[i])'
  await onGallery('pairs', [], async (tab) => {
    await STEPS.slide(tab, [`${key('left')} .kit-scrub`, 30])
    const [left, right] = await tab.evaluate(values)
    assert.true(left > 0.12)
    assert.true(Math.abs(right - left - 0.02) < 1e-9)

    await click(tab, '.kit-link')
    await STEPS.slide(tab, [`${key('left')} .kit-scrub`, 20])
    const after = await tab.evaluate(values)
    assert.true(after[0] > left)
    assert.is(after[1], right)
  })
})

test('a span moves by either end, or whole by its middle', async (assert) => {
  const values = '[8, 9].map((i) => window.kit.store.get().values[i])'
  await onGallery('pairs', [], async (tab) => {
    const [low, high] = await tab.evaluate(values)
    await STEPS.slide(tab, [`${key('low')} .kit-span-fill`, 30])
    const moved = await tab.evaluate(values)
    assert.true(moved[0] > low)
    assert.true(Math.abs((moved[1] - moved[0]) - (high - low)) < 1e-9)

    await STEPS.slide(tab, [`${key('low')} .kit-span-hi`, 20])
    const stretched = await tab.evaluate(values)
    assert.is(stretched[0], moved[0])
    assert.true(stretched[1] > moved[1])
  })
})

test('each end of a span is typed, moved by the keys and put back, and says which it is', async (assert) => {
  const [lo, hi] = ['.kit-span-lo', '.kit-span-hi']
  const plain = `[8, 9].map((i) => {
    const { params, values } = window.kit.store.get()
    const { lo, hi } = params[i]
    return Math.round(lo + values[i] * (hi - lo))
  })`
  const says = (sel) => tabOf.evaluate(`['role', 'aria-label', 'aria-valuetext',
    'aria-valuemin', 'aria-valuemax', 'aria-valuenow'].map((name) =>
    document.querySelector('${sel}').getAttribute(name))`)
  let tabOf = null
  await onGallery('pairs', [], async (tab) => {
    tabOf = tab
    assert.deepEqual(await says(lo),
      ['slider', 'From: Low', '220 Hz', '20', '1220', '220'])
    assert.deepEqual(await says(hi),
      ['slider', 'To: High', '1220 Hz', '220', '2020', '1220'])

    // The keys: one step of the range, one gesture, that end alone.
    await STEPS.focus(tab, [lo])
    await STEPS.key(tab, ['ArrowRight'])
    assert.deepEqual(await tab.evaluate(plain), [260, 1220])
    assert.is(types(await posted(tab)), 'begin set end')
    assert.is((await posted(tab))[0].id, 8)
    await STEPS.focus(tab, [hi])
    await STEPS.key(tab, ['ArrowDown', { shift: true }])
    assert.deepEqual(await tab.evaluate(plain), [260, 1216])
    // The foot of the sheet speaks of the end that has the keyboard.
    assert.contains(await text(tab, '.kit-foot'), 'Where the band ends')

    // A digit starts a value, as on any number, and Enter does.
    await STEPS.key(tab, ['9'])
    assert.true(await has(tab, `${key('high')} .kit-entry`))
    await STEPS.type(tab, ['A5', 'Enter'])
    assert.deepEqual(await tab.evaluate(plain), [260, 880])
    await STEPS.dblclick(tab, [`${key('low')} .kit-side .kit-value`])
    await STEPS.type(tab, ['x2', 'Enter'])
    assert.deepEqual(await tab.evaluate(plain), [520, 880])

    // Neither passes the other, however it is moved.
    await STEPS.focus(tab, [lo])
    await STEPS.key(tab, ['Enter'])
    await STEPS.type(tab, ['1.5k', 'Enter'])
    assert.deepEqual(await tab.evaluate(plain), [880, 880])
    await STEPS.focus(tab, [lo])
    await STEPS.key(tab, ['Delete'])
    assert.deepEqual(await tab.evaluate(plain), [220, 880])
    await STEPS.dblclick(tab, [hi])
    assert.deepEqual(await tab.evaluate(plain), [220, 1220])
    // The wheel takes the end it is over, by its number or its line.
    await STEPS.wheel(tab, [`${key('low')} .kit-side .kit-value`, 2])
    await STEPS.wheel(tab, [hi, -1])
    assert.deepEqual(await tab.evaluate(plain), [300, 1180])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a span\'s ends come apart again from either end of its line, and a menu is of the end it is on', async (assert) => {
  const values = '[8, 9].map((i) => window.kit.store.get().values[i])'
  await onGallery('pairs', [['set', 'low', 20], ['set', 'high', 20]], async (tab) => {
    // Together at the bottom, only the upper one has anywhere to go.
    await STEPS.slide(tab, ['.kit-span-hi', 60])
    const [low, high] = await tab.evaluate(values)
    assert.is(low, 0)
    assert.true(high > 0.05)
    await STEPS.set(tab, ['high', 2020])
    await STEPS.set(tab, ['low', 2020])
    await STEPS.slide(tab, ['.kit-span-lo', -60])
    const [from, to] = await tab.evaluate(values)
    assert.is(to, 1)
    assert.true(from < 0.95)

    await STEPS.menu(tab, ['.kit-span-hi'])
    await click(tab, { sel: '.kit-pop button', text: 'Type a value' })
    assert.true(await has(tab, `${key('high')} .kit-entry`))
    await STEPS.type(tab, ['2000', 'Enter'])
    assert.true((await tab.evaluate(values))[1] < 1)
  })
})

test('a run of the wheel is one gesture and one step to undo, and a rest ends it', async (assert) => {
  const value = 'window.kit.store.get().values[0]'
  const drive = `${key('drive')} .kit-scrub`
  const near = (a, b) => Math.abs(a - b) < 1e-9
  await onGallery('main', [], async (tab) => {
    const start = await tab.evaluate(value)
    await STEPS.wheel(tab, [drive, 3])
    await STEPS.wait(tab, [700])
    assert.is(types(await posted(tab)), 'begin set set set end')
    assert.true(near(await tab.evaluate(value), start + 0.06))
    // Another run is another step.
    await STEPS.wheel(tab, [drive, -1])
    await STEPS.wait(tab, [700])
    await STEPS.key(tab, ['z', { ctrl: true }])
    assert.true(near(await tab.evaluate(value), start + 0.06))
    await STEPS.key(tab, ['z', { ctrl: true }])
    assert.true(near(await tab.evaluate(value), start))

    // Undone in the middle of one, all of it so far goes back, and the
    // host is not left with it held.
    await STEPS.wheel(tab, [drive, 2])
    await STEPS.key(tab, ['z', { ctrl: true }])
    assert.true(near(await tab.evaluate(value), start))
    const sent = await posted(tab)
    const count = (type) => sent.filter((m) => m.type === type).length
    assert.is(count('begin'), count('end'))

    // Another control ends it at once.
    const from = sent.length
    await STEPS.wheel(tab, [drive, 1])
    await STEPS.wheel(tab, [`${key('mix')} .kit-scrub`, -1])
    await STEPS.wait(tab, [700])
    const both = (await posted(tab)).slice(from)
    assert.is(types(both), 'begin set end begin set end')
  })
})

test('an arrow key held down is one gesture and one step to undo, and each press is its own', async (assert) => {
  const value = 'window.kit.store.get().values[0]'
  const near = (a, b) => Math.abs(a - b) < 1e-9
  const down = (tab, autoRepeat) => tab.send('Input.dispatchKeyEvent',
    { type: 'keyDown', key: 'ArrowUp', code: 'ArrowUp', autoRepeat })
  const up = (tab) => tab.send('Input.dispatchKeyEvent',
    { type: 'keyUp', key: 'ArrowUp', code: 'ArrowUp' })
  await onGallery('main', [], async (tab) => {
    const start = await tab.evaluate(value)
    await STEPS.focus(tab, [`${key('drive')} .kit-scrub`])
    await down(tab, false)
    for (let i = 0; i < 4; i++) await down(tab, true)
    await up(tab)
    assert.is(types(await posted(tab)), 'begin set set set set set end')
    assert.true(near(await tab.evaluate(value), start + 0.1))
    // Pressed twice and let go between, it is two.
    for (let i = 0; i < 2; i++) await STEPS.key(tab, ['ArrowUp'])
    for (const back of [0.12, 0.1, 0]) {
      await STEPS.key(tab, ['z', { ctrl: true }])
      assert.true(near(await tab.evaluate(value), start + back))
    }

    // Moved on from with the key still down, nothing is left held.
    await down(tab, false)
    await STEPS.key(tab, ['z', { ctrl: true }])
    assert.true(near(await tab.evaluate(value), start))
    const sent = await posted(tab)
    const count = (type) => sent.filter((m) => m.type === type).length
    assert.is(count('begin'), count('end'))
  })
})

test('Shift is fine on the wheel too, the way it is turned, and so is always fine', async (assert) => {
  const value = 'window.kit.store.get().values[0]'
  const drive = `${key('drive')} .kit-scrub`
  await onGallery('main', [], async (tab) => {
    const start = await tab.evaluate(value)
    const moved = async () => (await tab.evaluate(value)) - start
    await STEPS.wheel(tab, [drive, 2, { shift: true }])
    assert.true(Math.abs(await moved() - 0.004) < 1e-9)
    await STEPS.wheel(tab, [drive, -2, { shift: true }])
    assert.true(Math.abs(await moved()) < 1e-9)

    await click(tab, '.kit-settings')
    await click(tab, { sel: '.kit-drawer [role="tab"]', text: 'Feel' })
    await click(tab, { sel: '.kit-prefs button', text: 'Always' })
    await click(tab, '.kit-drawer .kit-done')
    await STEPS.wheel(tab, [drive, 1])
    assert.true(Math.abs(await moved() - 0.002) < 1e-9)
    await STEPS.focus(tab, [drive])
    await STEPS.key(tab, ['ArrowUp'])
    assert.true(Math.abs(await moved() - 0.004) < 1e-9)
  })
})

test('the pad moves two settings with one point', async (assert) => {
  await onGallery('pairs', [], async (tab) => {
    await click(tab, '.kit-pad-dot')
    const before = (await posted(tab)).length
    await STEPS.slide(tab, ['.kit-pad-dot', 30])
    const sent = (await posted(tab)).slice(before)

    assert.is(types(sent.slice(0, 2)), 'begin begin')
    assert.is(types(sent.slice(-2)), 'end end')
    assert.true(await tab.evaluate('window.kit.store.get().values[12]') > 0.6)
  })
})

test('the pad\'s point is moved finely, by the keys, and put back', async (
  assert
) => {
  const values = '[12, 13].map((i) => window.kit.store.get().values[i])'
  const rests = [12, 13].map((i) => PARAMS[i].default)
  await onGallery('pairs', [], async (tab) => {
    const at = () => tab.evaluate(values)
    // A press anywhere on it moves nothing by itself.
    await click(tab, '.kit-pad')
    assert.deepEqual(await at(), rests)
    await STEPS.slide(tab, ['.kit-pad', 40])
    const [far] = await at()
    await STEPS.dblclick(tab, ['.kit-pad'])
    assert.deepEqual(await at(), rests)
    const from = await tab.evaluate(middle('.kit-pad'))
    const to = { x: from.x + 40, y: from.y }
    await pointer(tab, 'mousePressed', from, SHIFT)
    await pointer(tab, 'mouseMoved', to, SHIFT)
    await pointer(tab, 'mouseReleased', to, SHIFT)
    const [near] = await at()
    assert.true(near > rests[0])
    assert.true(near - rests[0] < (far - rests[0]) / 5)

    await STEPS.focus(tab, ['.kit-pad-dot'])
    await STEPS.key(tab, ['Delete'])
    assert.deepEqual(await at(), rests)
    await STEPS.key(tab, ['ArrowRight'])
    const [x, y] = await at()
    assert.true(x > rests[0])
    assert.is(y, rests[1])
    await STEPS.key(tab, ['ArrowUp'])
    const up = await at()
    assert.is(up[0], x)
    assert.true(up[1] > y)
    const said = await tab.evaluate(`document.querySelector('.kit-pad-dot')
      .getAttribute('aria-valuetext')`)
    assert.is(said, 'Cutoff 62 %, Resonance 37 %')
  })
})

test('a list among numbers stands on their line, dense or not', async (assert) => {
  const line = (sel) => `[...document.querySelectorAll('${sel}')]
    .filter((el) => el.closest('.kit-values')
      ?.querySelector('.kit-menu > .kit-chooser'))
    .map((el) => Math.round(el.getBoundingClientRect().bottom))`
  for (const density of ['regular', 'dense']) {
    await onGallery('lists', [], async (tab) => {
      await tab.evaluate(`document.documentElement.dataset.density = '${density}'`)
      const [list] = await tab.evaluate(line('.kit-menu > .kit-chooser'))
      const bars = await tab.evaluate(line('.kit-setting .kit-line'))
      assert.true(bars.length > 0)
      bars.forEach((bar) => assert.true(Math.abs(bar - list) <= 1))
    })
  }
})

test('a list among numbers keeps its words on one line, drawn smaller where they are too wide', async (assert) => {
  const list = '.kit-values > .kit-menu > .kit-chooser'
  await onGallery('lists', [], async (tab) => {
    const at = (width) => tab.evaluate(`(() => {
      const list = document.querySelector('${list}')
      const menu = list.parentElement
      menu.style.cssText = 'width: ${width}px; flex: none; min-width: 0'
      list.querySelector('.kit-chosen').textContent = 'High shelf'
      window.dispatchEvent(new Event('resize'))
      return new Promise((resolve) => requestAnimationFrame(() =>
        requestAnimationFrame(() => {
          const words = list.querySelector('.kit-chosen')
          const range = document.createRange()
          range.selectNodeContents(words)
          const line = document.querySelector('.kit-setting .kit-line')
          resolve({
            lines: range.getClientRects().length,
            over: words.getBoundingClientRect().right -
              list.querySelector('.kit-icon').getBoundingClientRect().left,
            size: parseFloat(getComputedStyle(words).fontSize),
            off: Math.abs(list.getBoundingClientRect().bottom -
              line.getBoundingClientRect().bottom)
          })
        })))
    })()`)
    const [wide, narrow, least] = [await at(320), await at(150), await at(60)]
    ;[wide, narrow].forEach((it) => {
      assert.is(it.lines, 1)
      assert.true(it.over <= 0)
      assert.true(it.off <= 1)
    })
    assert.true(narrow.size < wide.size)
    // Its neighbours keep their room: it is the words that give.
    const across = await tab.evaluate(`(() => {
      const menu = document.querySelector('${list}').parentElement
      menu.style.cssText = ''
      menu.parentElement.style.cssText =
        'width: 460px; column-gap: 0; grid-template-columns: 1fr 1fr 1fr'
      window.dispatchEvent(new Event('resize'))
      return new Promise((resolve) => requestAnimationFrame(() =>
        requestAnimationFrame(() =>
          resolve(menu.getBoundingClientRect().width))))
    })()`)
    assert.true(across < 155, `${across} px of 460 in three`)
    // With no room at any size that can be read they go on two lines.
    assert.is(least.lines, 2)
    assert.is(least.size, wide.size)
  })
})

test('a choice of many opens a list in the house style', async (assert) => {
  const chosen = `${key('mode')} .kit-chosen`
  await onGallery('lists', [['click', '.kit-chooser']], async (tab) => {
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-pop button").length'), 6)
    await click(tab, { sel: '.kit-pop button', text: 'Lydian' })
    const sent = await posted(tab)

    assert.is(types(sent), 'begin set end')
    assert.deepEqual([sent[1].id, sent[1].value], [15, 0.6])
    assert.is(await text(tab, chosen), 'Lydian')
    assert.false(await has(tab, '.kit-pop'))

    // The arrows step through it without opening it.
    await STEPS.focus(tab, ['.kit-chooser'])
    await STEPS.key(tab, ['ArrowDown'])
    assert.is(await text(tab, chosen), 'Mixolydian')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a switch says what it is and which way it is', async (assert) => {
  await onGallery('lists', [], async (tab) => {
    assert.is(await text(tab, '.kit-switch-said'), 'Freeze off')
    await click(tab, '.kit-switch')
    const sent = await posted(tab)

    assert.deepEqual([sent[1].id, sent[1].value], [16, 1])
    assert.is(await text(tab, '.kit-switch-said'), 'Freeze on')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-switch").ariaChecked'), 'true')
  })
})

test('a preset from a newer version asks before it loads what fits', async (assert) => {
  const steps = [
    ['click', '.kit-preset'],
    ['click', { sel: '.kit-preset-pick', text: 'From the future' }]
  ]
  const pick = (name) => ({ sel: '.kit-notice .kit-option', text: name })
  await onGallery('main', steps, async (tab) => {
    assert.contains(await text(tab, '.kit-notice-title'), 'From the future')
    assert.contains(await text(tab, '.kit-notice p'),
      '2 of its settings are not known here: sparkle, air.')
    // Nothing has moved, and the name is still the old one.
    assert.is(await text(tab, `${key('drive')} .kit-value`), '12.0 dB')
    assert.is(await text(tab, '.kit-preset-at'), 'Init')

    await click(tab, pick('Load what fits'))
    assert.false(await has(tab, '.kit-notice'))
    assert.is(await text(tab, `${key('drive')} .kit-value`), '20.0 dB')
    assert.is(await text(tab, '.kit-preset-at'), 'From the future')
  })
})

test('a notice cancelled leaves everything as it was', async (assert) => {
  const steps = [
    ['click', '.kit-preset'],
    ['click', { sel: '.kit-preset-pick', text: 'From the future' }],
    ['click', { sel: '.kit-notice .kit-option', text: 'Cancel' }]
  ]
  await onGallery('main', steps, async (tab) => {
    assert.false(await has(tab, '.kit-notice'))
    assert.is(await text(tab, `${key('drive')} .kit-value`), '12.0 dB')
    assert.true(await tab.evaluate('document.querySelector(".kit-undo").disabled'))
    assert.is(await tab.evaluate(
      'getComputedStyle(document.querySelector(".kit-picture")).display'),
    'block')
  })
})

test('where the host keeps presets as files, the page asks it to', async (assert) => {
  const files = {
    type: 'presets',
    list: [{ name: 'From disk', values: { drive: 0.75 } }],
    dir: 'C:/Presets'
  }
  const steps = [['tell', files], ['click', '.kit-preset'], ['click', '.kit-save']]
  const names = `[...document.querySelectorAll('.kit-preset-name')]
    .map((el) => el.textContent)`
  await onGallery('main', steps, async (tab) => {
    assert.true((await tab.evaluate(names)).includes('From disk'))
    await tab.send('Input.insertText', { text: 'Kept' })
    await STEPS.key(tab, ['Enter'])
    const saved = (await posted(tab)).at(-1)

    assert.is(saved.type, 'preset-save')
    assert.is(saved.name, 'Kept')
    assert.is(saved.values.drive, PARAMS[0].default)
    // Shown at once, and nothing is kept by the page itself.
    assert.true((await tab.evaluate(names)).includes('Kept'))
    assert.is(await tab.evaluate('localStorage.getItem("kit-presets:Gallery")'), null)

    await click(tab, '.kit-preset-drop')
    const dropped = (await posted(tab)).at(-1)
    assert.is(dropped.type, 'preset-delete')
  })
})

test('tags are read from what was typed, and narrow a list together', (assert) => {
  const known = ['Drums', 'Dark']
  const typed = [
    ['', []], [' , ,', []], ['slow', ['slow']],
    ['drums, new  one ,DRUMS', ['Drums', 'new one']],
    ['x'.repeat(40), ['x'.repeat(24)]],
    ['a,b,c,d,e,f,g,h,i,j', [...'abcdefgh']]
  ]
  typed.forEach(([words, want]) =>
    assert.deepEqual(tagsFrom(words, known), want))

  const list = ['One', 'Two', 'Three'].map((name) => ({ name }))
  const tags = { One: ['a', 'b'], Two: ['b'] }
  const cases = [
    [[], 'One Two Three'], [['b'], 'One Two'], [['a', 'b'], 'One'], [['c'], '']
  ]
  cases.forEach(([wanted, want]) => assert.is(
    presetsTagged(list, tags, wanted).map(({ name }) => name).join(' '), want))
})

test('a view of the presets, and stepping on through it', (assert) => {
  const list = [
    { name: 'Init', by: 'Factory' }, { name: 'Warm', by: 'Factory' },
    { name: 'One', by: 'Mine' }, { name: 'Two', by: 'Mine' }
  ]
  const views = [
    ['All', 'Init Warm One Two'], ['Mine', 'One Two'], ['Starred', 'Warm Two']
  ]
  const steps = [
    ['Init', 1, 'Warm'], ['Two', 1, 'Init'], ['Init', -1, 'Two'],
    // From one that is on no list: a song's, or one deleted.
    ['Gone', 1, 'Init'], ['Gone', -1, 'Two']
  ]

  views.forEach(([view, want]) => assert.is(
    presetsIn(list, view, ['Two', 'Warm']).map(({ name }) => name).join(' '),
    want))
  steps.forEach(([name, by, want]) =>
    assert.is(presetBy(list, name, by).name, want))
  assert.is(presetBy([], 'Init', 1), undefined)
})

const BESIDE = ['.kit-preset-step:nth-child(1)', '.kit-preset-step:nth-child(2)']
const LEFT = (sel) =>
  `document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect().left`
const NAMES = `[...document.querySelectorAll('.kit-preset-name')]
  .map((el) => el.firstChild.textContent)`

test('the arrows beside the preset load the one before and the next', async (assert) => {
  const [before, after] = BESIDE
  await onGallery('main', [['click', '.kit-preset']], async (tab) => {
    const names = await tab.evaluate(NAMES)
    await click(tab, '.kit-done')
    await click(tab, after)
    assert.is(await text(tab, '.kit-preset-at'), names[1])
    const there = await tab.evaluate(LEFT(after))
    // It is a preset loaded: one step to undo.
    assert.false(await tab.evaluate('document.querySelector(".kit-undo").disabled'))
    await click(tab, after)
    assert.is(await tab.evaluate(LEFT(after)), there)
    await click(tab, before)
    await click(tab, before)
    await click(tab, before)
    assert.is(await text(tab, '.kit-preset-at'), names.filter((name) =>
      name !== 'From the future').at(-1))
  })
})

test('undo names a preset as it is called now, and none that has gone', async (assert) => {
  const list = ['Kick', 'Snare', 'Tom']
    .map((name, i) => ({ name, values: { drive: 0.7 + i / 10 } }))
  const steps = [['tell', { type: 'presets', list, dir: 'C:/Presets' }]]
  await onGallery('main', steps, async (tab) => {
    const presets = (does) =>
      tab.evaluate(`(({ presets }) => ${does})(window.kit) ?? true`)
    const load = (name) => presets(
      `presets.load(presets.list().find((p) => p.name === '${name}'))`)
    const at = () => text(tab, '.kit-preset-at')
    await load('Kick')
    await load('Snare')
    await load('Tom')
    await presets("presets.rename('Kick', 'Boom')")
    await presets("presets.remove('Snare')")
    await click(tab, '.kit-undo')
    assert.is(await at(), 'Init')
    assert.is(await tab.evaluate(DOT), 'true')
    await click(tab, '.kit-undo')
    assert.is(await at(), 'Boom')
    assert.is(await tab.evaluate(DOT), 'false')
  })
})

test('A and B with the same settings are the same, whatever they go by', async (assert) => {
  const list = [{ name: 'Kick', values: { drive: 0.75 } }]
  const steps = [['tell', { type: 'presets', list, dir: 'C:/Presets' }]]
  await onGallery('main', steps, async (tab) => {
    const apart = () => tab.evaluate('window.kit.session.apart')
    await tab.evaluate(`window.kit.presets.load(
      window.kit.presets.list().find((p) => p.name === 'Kick')) ?? true`)
    await tab.evaluate('window.kit.session.flip() ?? true')
    await tab.evaluate("window.kit.presets.save('Mine') && true")
    assert.false(await apart())
    // Made as this one is, the other goes by what this one does.
    await click(tab, '.kit-undo')
    assert.true(await apart())
    await tab.evaluate('window.kit.session.copy() ?? true')
    await tab.evaluate('window.kit.session.flip() ?? true')
    assert.is(await text(tab, '.kit-preset-at'), 'Init')
    await click(tab, '.kit-undo')
    assert.is(await text(tab, '.kit-preset-at'), 'Kick')
  })
})

test('any preset can be the one a new instance opens with', async (assert) => {
  const opens = (name) =>
    `[aria-label="Open new ones with ${name}"]`
  const lit = `[...document.querySelectorAll('.kit-preset-opens')]
    .filter((el) => el.ariaPressed === 'true').map((el) => el.ariaLabel)`
  const mine = { ...FILES, list: [{ name: 'Mine', values: { drive: 1 } }] }

  await onGallery('main', [['click', '.kit-preset']], async (tab) => {
    // With nowhere to keep it, it is not offered.
    assert.false(await has(tab, '.kit-preset-opens'))
    await STEPS.tell(tab, [mine])
    assert.deepEqual(await tab.evaluate(lit), ['Open new ones with Init'])

    // One of a person's is named, for its file to be read; one of the
    // plugin's own goes with its settings, which only the page has.
    await click(tab, opens('Mine'))
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'preset-opens', name: 'Mine' })
    assert.deepEqual(await tab.evaluate(lit), ['Open new ones with Mine'])
    await click(tab, opens('Warm tape'))
    const sent = (await posted(tab)).at(-1)
    assert.is(sent.name, 'Warm tape')
    assert.true(Object.keys(sent.values).includes('drive'))
    await click(tab, opens('Init'))
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'preset-opens', name: null })
    assert.deepEqual(await tab.evaluate(lit), ['Open new ones with Init'])
    assert.deepEqual(await tab.evaluate(spills), [])
  })

  // An instance that opened with one says its name, and one that was
  // since changed, or is another project's, does not.
  const values = `Object.fromEntries(window.kit.store.get().params
    .map((row, i) => [row.key, window.kit.store.get().values[i]]))`
  await onGallery('main', [], async (tab) => {
    const now = await tab.evaluate(values)
    const other = { name: 'Other', values: { ...now, drive: 0.123 } }
    const list = [{ name: 'As it is', values: now }, other]
    await STEPS.tell(tab, [{ ...FILES, list, opens: 'Other' }])
    assert.is(await text(tab, '.kit-preset-at'), 'Init')
  })
  await onGallery('main', [], async (tab) => {
    const list = [{ name: 'As it is', values: await tab.evaluate(values) }]
    await STEPS.tell(tab, [{ ...FILES, list, opens: 'As it is' }])
    assert.is(await text(tab, '.kit-preset-at'), 'As it is')
  })
})

test('starred presets are a view of their own, which the arrows keep to', async (assert) => {
  const told = { ...FILES, starred: ['Warm tape'] }
  await onGallery('main', [['tell', told], ['click', '.kit-preset']], async (tab) => {
    await click(tab, '.kit-starred')
    assert.deepEqual(await tab.evaluate(NAMES), ['Warm tape'])
    await click(tab, { sel: '.kit-panel-bar .kit-option', text: 'All' })
    await tab.evaluate(`document.querySelector(
      '.kit-preset-star[aria-label="Star Broken radio"]').click() ?? true`)
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'preset-star', name: 'Broken radio', on: true })
    await click(tab, '.kit-starred')
    assert.is((await tab.evaluate(NAMES)).length, 2)

    await click(tab, '.kit-done')
    const seen = []
    for (const step of [1, 1, 1]) {
      await click(tab, BESIDE[step])
      seen.push(await text(tab, '.kit-preset-at'))
    }
    assert.is(new Set(seen).size, 2)
    assert.is(seen[0], seen[2])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a preset is tagged, and the list and the arrows are narrowed by a tag', async (assert) => {
  const told = { ...FILES, tags: { 'Warm tape': ['Drums', 'dark'] } }
  const pills = `[...document.querySelectorAll('.kit-tags .kit-option')]
    .map((el) => el.textContent)`
  const field = '.kit-preset-tagging input'
  const tag = (name) => `[aria-label="Tag ${name}"]`
  const type = (words) => `(() => {
    document.querySelector('${field}').value = ${JSON.stringify(words)}
    return true
  })()`
  await onGallery('main', [['click', '.kit-preset']], async (tab) => {
    // Nothing tagged, no line of tags; tagged on the page itself where
    // the host keeps no files.
    assert.false(await has(tab, '.kit-tags'))
    await click(tab, tag('Warm tape'))
    await tab.evaluate(type('slow'))
    await STEPS.key(tab, ['Enter'])
    assert.deepEqual(await tab.evaluate(pills), ['slow'])

    await STEPS.tell(tab, [told])
    assert.deepEqual(await tab.evaluate(pills), ['dark', 'Drums'])
    // One already used is written as it was, and one twice is one.
    await click(tab, tag('Broken radio'))
    await tab.evaluate(type('drums, loud , LOUD,'))
    await STEPS.key(tab, ['Enter'])
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'preset-tag', name: 'Broken radio', tags: ['Drums', 'loud'] })
    assert.is(await text(tab, `.kit-preset-row:has(${tag('Broken radio')}) small`),
      'Drums, loud')

    // Escape leaves them as they were.
    const sent = (await posted(tab)).length
    await click(tab, tag('Broken radio'))
    await tab.evaluate(type('else'))
    await STEPS.key(tab, ['Escape'])
    assert.is((await posted(tab)).length, sent)
    assert.true(await has(tab, '.kit-preset-list'))

    // Each tag chosen narrows further, and what is left is stepped to.
    await click(tab, { sel: '.kit-tags .kit-option', text: 'Drums' })
    assert.is((await tab.evaluate(NAMES)).length, 2)
    await click(tab, { sel: '.kit-tags .kit-option', text: 'dark' })
    assert.deepEqual(await tab.evaluate(NAMES), ['Warm tape'])
    assert.deepEqual(await tab.evaluate(spills), [])
    await click(tab, '.kit-done')
    await click(tab, BESIDE[1])
    assert.is(await text(tab, '.kit-preset-at'), 'Warm tape')
    await click(tab, BESIDE[1])
    assert.is(await text(tab, '.kit-preset-at'), 'Warm tape')
  })
})

test('a plugin\'s own presets come tagged, and a folder is one more to narrow by', async (assert) => {
  const pills = `[...document.querySelectorAll('.kit-tags .kit-option')]
    .map((el) => el.textContent)`
  const narrow = (tab, text) => click(tab, { sel: '.kit-tags .kit-option', text })
  const all = ['Bass', 'Drums', 'Gentle', 'Strong', 'Voice', 'Wide']
  await onGallery('tagged', [['click', '.kit-preset']], async (tab) => {
    assert.deepEqual(await tab.evaluate(pills), all)
    await narrow(tab, 'Drums')
    assert.is((await tab.evaluate(NAMES)).length, 3)
    await narrow(tab, 'Wide')
    assert.deepEqual(await tab.evaluate(NAMES), ['Wide on the drums'])
    await narrow(tab, 'Drums')
    await narrow(tab, 'Wide')

    // One in a folder has it as a tag, and is not asked to be typed.
    await STEPS.tell(tab, [{
      type: 'presets',
      list: [{ name: 'Mine', folder: 'Tuesday', values: { drive: 0.4 } }],
      tags: { 'Gentle on the bass': ['Slow'] },
      dir: 'C:/Presets'
    }])
    assert.deepEqual(await tab.evaluate(pills),
      ['Bass', 'Drums', 'Gentle', 'Slow', 'Strong', 'Tuesday', 'Voice', 'Wide'])
    await narrow(tab, 'Tuesday')
    assert.deepEqual(await tab.evaluate(NAMES), ['Mine'])
    await click(tab, '[aria-label="Tag Mine"]')
    assert.is(await tab.evaluate(
      `document.querySelector('.kit-preset-tags').value`), '')
    await STEPS.key(tab, ['Escape'])
    await narrow(tab, 'Tuesday')

    // A person's words take the place of the ones it came with, and with
    // none of theirs it has those again.
    const said = (name) => text(tab,
      `.kit-preset-row:has([aria-label="Tag ${name}"]) small`)
    assert.is(await said('Gentle on the bass'), 'Slow')
    await STEPS.tell(tab, [{
      type: 'presets', list: [], tags: {}, dir: 'C:/Presets'
    }])
    assert.is(await said('Gentle on the bass'), 'Bass, Gentle')
  })
})

test('a preset\'s words say each setting as it was meant, and nothing else is one', (assert) => {
  const words = presetWords('Gallery', PARAMS, 'Mine', PARAMS.map((row) => row.default))
  const back = presetIn(words, PARAMS)
  assert.is(back.plugin, 'Gallery')
  assert.is(back.name, 'Mine')
  PARAMS.forEach((row) => assert.true(
    Math.abs(back.values[row.key] - row.default) < 1e-6, row.key))

  // Sent from a release whose Drive went half as far.
  const drive = PARAMS.find(({ key }) => key === 'drive')
  const wider = PARAMS.map((row) => row === drive
    ? { ...row, hi: row.lo + 2 * (row.hi - row.lo) }
    : row)
  const at = presetIn(words, wider).values.drive
  assert.true(Math.abs(plainOf(wider[PARAMS.indexOf(drive)], at) -
    plainOf(drive, drive.default)) < 1e-6)

  ;['', 'hello', '{}', '[1]', 'null', '{"name":"x"}', '{"name":"x","values":3}']
    .forEach((text) => assert.is(presetIn(text, PARAMS), null, text))
})

test('all the settings go to the clipboard and come back, and a file is let go of', async (assert) => {
  const at = `document.querySelector('.kit-preset-at').textContent`
  const drive = 'window.kit.store.get().values[0]'
  const drop = (text) => `new Promise((resolve) => {
    const data = new DataTransfer()
    data.items.add(new File([${JSON.stringify(text)}], 'one.json'))
    const over = new DragEvent('dragover',
      { dataTransfer: data, bubbles: true, cancelable: true })
    const let_go = new DragEvent('drop',
      { dataTransfer: data, bubbles: true, cancelable: true })
    document.querySelector('.kit-glass').dispatchEvent(over)
    document.querySelector('.kit-glass').dispatchEvent(let_go)
    setTimeout(() => resolve([over.defaultPrevented, let_go.defaultPrevented]), 50)
  })`
  const hint = `document.querySelector('.kit-foot').textContent`
  await onGallery('main', [], async (tab) => {
    // What is written is caught, and what is read is given: no test may
    // touch the clipboard of whoever runs it.
    await tab.evaluate(`Object.defineProperty(navigator, 'clipboard', { value: {
      writeText: async (text) => { window.copied = text },
      readText: async () => window.copied
    } }) && true`)
    await STEPS.set(tab, ['drive', 27])
    const was = await tab.evaluate(drive)
    await STEPS.menu(tab, ['.kit-preset'])
    await click(tab, { sel: '.kit-pop button', text: 'Copy these settings' })
    const copied = JSON.parse(await tab.evaluate('window.copied'))
    assert.is(copied.plugin, 'Gallery')
    assert.is(copied.values.drive, was)

    await STEPS.set(tab, ['drive', 0.1])
    const low = await tab.evaluate(drive)
    assert.not(low, was)
    await tab.evaluate(`document.querySelector('.kit-preset').focus() ?? true`)
    await STEPS.key(tab, ['v', { ctrl: true }])
    await STEPS.wait(tab, [50])
    assert.is(await tab.evaluate(drive), was)
    // One step to undo.
    await click(tab, '[aria-label^="Undo"]')
    assert.is(await tab.evaluate(drive), low)

    // A preset's file, anywhere on the editor. It is not saved.
    const file = JSON.stringify({ ...copied, name: 'From a friend' })
    assert.deepEqual(await tab.evaluate(drop(file)), [true, true])
    assert.is(await tab.evaluate(at), 'From a friend')
    assert.is(await tab.evaluate(drive), was)
    assert.false((await posted(tab)).some(({ type }) => type === 'preset-save'))

    // What is no preset, or another plugin's, changes nothing and says so.
    for (const [text, says] of [
      ['hello', 'There is no preset in that'],
      [JSON.stringify({ ...copied, plugin: 'Other' }), 'That is a preset for Other']
    ]) {
      assert.deepEqual(await tab.evaluate(drop(text)), [true, true])
      assert.is(await tab.evaluate(at), 'From a friend')
      assert.true((await tab.evaluate(hint)).includes(says), says)
    }
  })
})

test('a preset of one\'s own is called something else', async (assert) => {
  const name = '.kit-preset-called'
  const type = (words) => `(() => {
    document.querySelector('${name}').value = ${JSON.stringify(words)}
    return true
  })()`
  const list = ['Kick', 'Snare'].map((name) => ({ name, values: { drive: 0.75 } }))
  const steps = [['tell', { type: 'presets', list, dir: 'C:/Presets' }],
    ['click', '.kit-preset']]
  await onGallery('main', steps, async (tab) => {
    // One of the plugin's own is not.
    await click(tab, '[aria-label="Tag Glue"]')
    assert.false(await has(tab, name))
    await STEPS.key(tab, ['Escape'])
    await click(tab, { sel: '.kit-preset-pick', text: 'Kick' })
    await click(tab, '[aria-label="Tag Kick"]')
    await tab.evaluate(type(' Boom '))
    // From the name to the tags is one thing being done.
    await tab.evaluate(`document.querySelector('${name}').focus() ?? true`)
    await tab.evaluate(`document.querySelector('.kit-preset-tags').focus() ?? true`)
    assert.true(await has(tab, name))
    await STEPS.key(tab, ['Enter'])
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'preset-rename', name: 'Kick', to: 'Boom' })
    assert.is(await text(tab, '.kit-preset-at'), 'Boom')
    assert.true((await tab.evaluate(NAMES)).includes('Boom'))
    // Not over another.
    const sent = (await posted(tab)).length
    await click(tab, '[aria-label="Tag Boom"]')
    await tab.evaluate(type('Snare'))
    await STEPS.key(tab, ['Enter'])
    assert.is((await posted(tab)).length, sent)
    assert.is((await tab.evaluate(NAMES)).filter((one) => one === 'Snare').length, 1)
  })
})

test('a preset deleted or saved over is put back in a press', async (assert) => {
  const list = [{ name: 'From disk', values: { drive: 0.75 } }]
  const drive = `window.kit.store.get().files
    .find(({ name }) => name === 'From disk')?.values.drive`
  const steps = [['tell', { type: 'presets', list, dir: 'C:/Presets' }],
    ['click', '.kit-preset']]
  await onGallery('main', steps, async (tab) => {
    assert.false(await has(tab, '.kit-put-back'))
    await click(tab, '.kit-preset-drop')
    assert.is(await tab.evaluate(drive), undefined)
    await click(tab, '.kit-put-back')
    assert.is(await tab.evaluate(drive), 0.75)
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'preset-back', name: 'From disk' })
    assert.false(await has(tab, '.kit-put-back'))

    await click(tab, '.kit-save')
    await tab.send('Input.insertText', { text: 'From disk' })
    await STEPS.key(tab, ['Enter'])
    assert.is(await tab.evaluate(drive), PARAMS[0].default)
    await click(tab, '.kit-put-back')
    assert.is(await tab.evaluate(drive), 0.75)
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'preset-back', name: 'From disk', over: true })
  })
})

test('a preset that could not be saved is said to be, and is not listed', async (assert) => {
  const told = { type: 'presets', list: [], dir: 'C:/Presets' }
  const steps = [['tell', told], ['click', '.kit-preset'], ['click', '.kit-save']]
  await onGallery('main', steps, async (tab) => {
    await tab.send('Input.insertText', { text: 'Lost' })
    await STEPS.key(tab, ['Enter'])
    assert.true((await tab.evaluate(NAMES)).includes('Lost'))
    // The disk was full: the host answers with what there is.
    await STEPS.tell(tab, [told])
    assert.false((await tab.evaluate(NAMES)).includes('Lost'))
    assert.is(await text(tab, '.kit-song-none'),
      'Lost could not be saved. Nothing in the folder changed')
    // One that is kept says nothing.
    await click(tab, '.kit-save')
    await tab.send('Input.insertText', { text: 'Kept' })
    await STEPS.key(tab, ['Enter'])
    const { values } = (await posted(tab)).at(-1)
    await STEPS.tell(tab, [{ ...told, list: [{ name: 'Kept', values }] }])
    assert.false(await has(tab, '.kit-song-none'))
  })
})

// One of a person's own, and one of a song's, that carry a chain.
const HELD = {
  ...FILES,
  list: [{ name: 'Thick', values: { drive: 0.75 }, holds: 'Two, Three', more: 'a' }]
}
const HELD_SONG = {
  ...SONGS,
  list: [{ ...SONGS.list[0], holds: 'Two, Three', more: 'a' }]
}
// The gallery with a plugin's own chain, whose presets carry it.
const withChain = (tab) => tab.evaluate(`{
  const { presets, session } = window.kit
  window.chain = 'One'
  const put = (to) => { window.chain = to; presets.moved() }
  session.also({ now: () => window.chain, put })
  presets.carries(() => window.chain)
  window.gives = (after) => presets.given({ before: window.chain, after, put })
}`)
const DRIVE_AT = 'window.kit.store.get().values[0]'
const DOT = 'document.querySelector(".kit-preset").dataset.changed'

test('a preset that carries more is loaded with it, and undone as one', async (assert) => {
  const steps = [['tell', HELD], ['click', '.kit-preset']]
  const thick = { sel: '.kit-preset-pick', text: 'Thick' }
  await onGallery('main', steps, async (tab) => {
    await withChain(tab)
    assert.is(await text(tab, '.kit-preset-name small'), 'Two, Three')
    // Pointed at, it is not tried: nothing is made for a pointer.
    await STEPS.hover(tab, [thick])
    await STEPS.hover(tab, [thick])
    assert.is(await tab.evaluate(DRIVE_AT), PARAMS[0].default)

    await click(tab, thick)
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'preset-give', from: { own: 'Thick' } })
    // Neither half before the other.
    assert.is(await tab.evaluate(DRIVE_AT), PARAMS[0].default)
    await tab.evaluate('window.gives("Two, Three")')
    assert.is(await tab.evaluate(DRIVE_AT), 0.75)
    assert.is(await tab.evaluate('window.chain'), 'Two, Three')
    assert.is(await text(tab, '.kit-preset-at'), 'Thick')
    assert.is(await tab.evaluate(DOT), 'false')

    await click(tab, '.kit-undo')
    assert.is(await tab.evaluate(DRIVE_AT), PARAMS[0].default)
    assert.is(await tab.evaluate('window.chain'), 'One')
    assert.is(await text(tab, '.kit-preset-at'), 'Init')
    await click(tab, '.kit-redo')
    assert.is(await tab.evaluate(DRIVE_AT), 0.75)
    assert.is(await tab.evaluate('window.chain'), 'Two, Three')
    assert.is(await text(tab, '.kit-preset-at'), 'Thick')
    assert.is(await tab.evaluate(DOT), 'false')
    // The dot is for what it carries as well.
    await tab.evaluate('window.chain = "Two"; window.kit.presets.moved()')
    assert.is(await tab.evaluate(DOT), 'true')
  })
})

test('a preset whose file has gone is loaded as its settings', async (assert) => {
  const steps = [['tell', HELD], ['click', '.kit-preset']]
  await onGallery('main', steps, async (tab) => {
    await withChain(tab)
    await click(tab, { sel: '.kit-preset-pick', text: 'Thick' })
    await STEPS.tell(tab, [{ type: 'preset-refused' }])
    assert.is(await tab.evaluate(DRIVE_AT), 0.75)
    assert.is(await tab.evaluate('window.chain'), 'One')
    assert.is(await tab.evaluate(DOT), 'false')
  })
})

test('one that carries nothing leaves what the plugin has alone', async (assert) => {
  await onGallery('main', [['click', '.kit-preset']], async (tab) => {
    await withChain(tab)
    await click(tab, { sel: '.kit-preset-pick', text: 'Init' })
    assert.is(await tab.evaluate('window.chain'), 'One')
    assert.false((await posted(tab)).some(({ type }) => type === 'preset-give'))
  })
})

test('one a song used is loaded and kept with what it carries', async (assert) => {
  const from = { song: 'Slow Water/Bass/Gallery.vstpreset' }
  await onGallery('main', inSongs(['tell', HELD_SONG]), async (tab) => {
    await withChain(tab)
    await click(tab, '.kit-song-pick')
    assert.deepEqual((await posted(tab)).at(-1), { type: 'preset-give', from })
    await tab.evaluate('window.gives("Two, Three")')
    assert.is(await text(tab, '.kit-preset-at'), 'Bass, Slow Water')
    assert.is(await tab.evaluate('window.chain'), 'Two, Three')

    await click(tab, '.kit-song-keep')
    const saved = (await posted(tab)).at(-1)
    assert.deepEqual([saved.type, saved.from], ['preset-save', from])
    assert.is(await text(tab, '.kit-preset-name small'), 'Two, Three')
  })
})

const DAY = 24 * 60 * 60

test('how long ago is said as a person would', (assert) => {
  const cases = [
    [-5, 'today'], [0.9, 'today'], [1, 'yesterday'], [2, '2 days ago'],
    [13, '13 days ago'], [14, '2 weeks ago'], [59, '8 weeks ago'],
    [60, '2 months ago'], [364, '12 months ago'], [365, '1 year ago'],
    [800, '2 years ago']
  ]
  cases.forEach(([days, said]) =>
    assert.is(ago(1e9 - days * DAY, 1e9), said, `${days}`))
})

test('what songs used is by song, then channel, and found by any word', (assert) => {
  const shape = (opts) => songsBy(SONGS.list, 'Gallery', opts).map((song) =>
    [song.song, ...song.channels.map(({ channel, items }) =>
      `${channel}: ${items.map((one) => one.name)}`)])

  // The song saved last first, and this plugin's alone.
  assert.deepEqual(shape(), [
    ['Slow Water', 'Bass: Gallery', 'Drums: Gallery,Gallery 2', 'Old Pad: Gallery'],
    ['Glass Hour', 'Master: Gallery']
  ])
  assert.deepEqual(shape({ typed: 'BASS water' }), [['Slow Water', 'Bass: Gallery']])
  assert.deepEqual(shape({ typed: 'master', every: true }),
    [['Glass Hour', 'Master: Gallery,Kit Limiter']])
  assert.deepEqual(shape({ typed: 'ceiling', every: true }),
    [['Glass Hour', 'Master: Kit Limiter']])
  assert.deepEqual(shape({ typed: 'nowhere' }), [])
})

test('what could go is told once each, with why', (assert) => {
  const one = (id, song, at, moved = 'Drive 1 dB', values = { drive: id }) =>
    ({ id, song, at, moved, values, plugin: 'Gallery' })
  const now = 500 * DAY
  const list = [
    one(1, 'A', now),
    one(2, 'A', now - 60, ''),
    // The same as 1, and older: 1 is the one to keep.
    { ...one(1, 'A', now - 120), id: 3 },
    // Long before its song's last save, and just before it.
    one(4, 'A', now - 2 * DAY),
    one(5, 'A', now - 300),
    // A song nobody has saved for over a year, whole.
    one(6, 'B', now - 400 * DAY),
    // Nothing moved, and two set alike, but for what they carry.
    { ...one(7, 'A', now, ''), more: 'a' },
    { ...one(1, 'A', now - 90), id: 8, more: 'b' }
  ]
  assert.deepEqual(tidyOf(list, now).map(({ ids }) => ids), [[2], [3], [4], [6]])
  assert.deepEqual(tidyOf([], now), [])
})

test('of presets that say the same, the first by name is kept', (assert) => {
  const presets = [
    { name: 'A', values: { drive: 0.5, mix: 1 } },
    { name: 'B', values: { mix: 1, drive: 0.5 } },
    { name: 'C', values: { mix: 0.9, drive: 0.5 } },
    { name: 'D', values: { drive: 0.5, mix: 1 }, more: 'a' }
  ]
  assert.deepEqual(twiceOf(presets), ['B'])
})

const inSongs = (...more) => [
  ['tell', FILES], ['click', '.kit-preset'],
  ['click', { sel: '.kit-option', text: 'Songs' }], ['tell', SONGS], ...more
]
const songNames = `[...document.querySelectorAll('.kit-song-name')]
  .map((el) => el.textContent)`

test('a song is looked in only where there is somewhere it is kept', async (assert) => {
  await onGallery('main', [['click', '.kit-preset']], async (tab) => {
    const pills = `[...document.querySelectorAll('.kit-panel-bar .kit-option')]
      .map((el) => el.textContent)`
    assert.false((await tab.evaluate(pills)).includes('Songs'))
    await STEPS.tell(tab, [FILES])
    await click(tab, '.kit-done')
    await click(tab, '.kit-preset')
    assert.true((await tab.evaluate(pills)).includes('Songs'))
  })
})

test('what a song used is loaded as a preset is, and undone as one', async (assert) => {
  await onGallery('main', inSongs(), async (tab) => {
    assert.true((await posted(tab)).some(({ type }) => type === 'songs'))
    assert.deepEqual(await tab.evaluate(songNames),
      ['Gallery', 'Gallery', 'Gallery 2', 'Gallery', 'Gallery'])
    await click(tab, '.kit-song-row .kit-song-pick')
    assert.is(await text(tab, '.kit-preset-at'), 'Bass, Slow Water')
    const drive = 'window.kit.store.get().values[0]'
    assert.is(await tab.evaluate(drive), 0.75)
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-preset").dataset.changed'), 'false')
    await click(tab, '.kit-undo')
    assert.is(await tab.evaluate(drive), PARAMS[0].default)
    assert.is(await text(tab, '.kit-preset-at'), 'Init')
    // It is on no list, and is known again all the same.
    await click(tab, '.kit-redo')
    assert.is(await text(tab, '.kit-preset-at'), 'Bass, Slow Water')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-preset").dataset.changed'), 'false')
  })
})

test('what a song used is kept among a person\'s own in a press', async (assert) => {
  await onGallery('main', inSongs(['click', '.kit-song-keep']), async (tab) => {
    const saved = (await posted(tab)).filter(({ type }) => type === 'preset-save')
    assert.deepEqual(saved, [{
      type: 'preset-save',
      name: 'Bass, Slow Water',
      values: { drive: 0.75, tone: 0.4 },
      // Where it is from, for it to carry what that does and never
      // what the plugin has now.
      from: { song: 'Slow Water/Bass/Gallery.vstpreset' }
    }])
    assert.is(await text(tab, '.kit-preset-name'), 'Bass, Slow Water')
  })
})

test('another plugin\'s are read and not loaded', async (assert) => {
  await onGallery('main', inSongs(['click', '.kit-every']), async (tab) => {
    assert.true((await tab.evaluate(songNames)).includes('Kit Limiter'))
    const said = `[...document.querySelectorAll('.kit-song-row')]
      .filter((el) => !el.querySelector('button.kit-song-pick'))
      .map((el) => el.querySelector('.kit-song-moved').textContent)`
    assert.deepEqual(await tab.evaluate(said),
      ['Low cut 40 Hz, Bell 2.1 dB', 'Gain 4.5 dB, Ceiling -1 dB'])
  })
})

test('one, or all shown of a song, is taken out and can be put back', async (assert) => {
  await onGallery('main', inSongs(), async (tab) => {
    await click(tab, '.kit-song-row .kit-preset-drop')
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'songs-remove', ids: ['Slow Water/Bass/Gallery.vstpreset'] })
    await click(tab, '.kit-song-head .kit-preset-drop')
    // Only what is shown: the other plugins\' stay.
    assert.deepEqual((await posted(tab)).at(-1).ids, [
      'Slow Water/Bass/Gallery.vstpreset',
      'Slow Water/Drums/Gallery.vstpreset',
      'Slow Water/Drums/Gallery 2.vstpreset',
      'Slow Water/Old Pad/Gallery.vstpreset'
    ])
    await click(tab, '.kit-tidy')
    assert.false(await has(tab, '.kit-put-back'))
    await STEPS.tell(tab, [{ ...SONGS, back: true }])
    await click(tab, '.kit-put-back')
    assert.deepEqual((await posted(tab)).at(-1), { type: 'songs-restore' })
  })
})

test('the presets\' bar is one line, whatever is shown', async (assert) => {
  const tops = `new Set([...document.querySelectorAll('.kit-panel-bar > *')]
    .filter((el) => el.offsetHeight)
    .map((el) => el.offsetTop + el.offsetHeight / 2)).size`
  await onGallery('main', inSongs(), async (tab) => {
    await STEPS.tell(tab, [{ ...SONGS, back: true }])
    assert.is(await tab.evaluate(tops), 1, 'songs')
    await click(tab, '.kit-tidy')
    assert.is(await tab.evaluate(tops), 1, 'tidying')
    await click(tab, { sel: '.kit-panel-bar .kit-option', text: 'All' })
    assert.is(await tab.evaluate(tops), 1, 'presets')
  })
})

test('a person\'s own twice over are taken out and put back in a press each', async (assert) => {
  const files = {
    ...FILES,
    list: [
      { name: 'One', values: { drive: 0.75 } },
      { name: 'Two', values: { drive: 0.75 } }
    ]
  }
  const steps = [['tell', files], ['click', '.kit-preset'],
    ['click', { sel: '.kit-option', text: 'Songs' }],
    ['tell', { ...SONGS, list: [] }], ['click', '.kit-tidy']]
  await onGallery('main', steps, async (tab) => {
    await click(tab, '.kit-song-out')
    assert.deepEqual((await posted(tab)).at(-1), { type: 'preset-delete', name: 'Two' })
    assert.is(await text(tab, '.kit-song-none'), 'Nothing to tidy')
    await click(tab, '.kit-put-back')
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'preset-back', name: 'Two' })
  })
})

test('what is kept is chosen for every plugin, for one, and for the host', async (assert) => {
  const steps = [['tell', FILES], ['click', '.kit-settings'],
    ['click', { sel: '.kit-drawer-tab', text: 'Songs' }]]
  const now = (row) => `document.querySelector(
    '[data-setting="${row}"] [aria-pressed="true"]').textContent`
  const cases = [
    ['keep-what-songs-use', 'On', 'Off', 'songs', 'off'],
    ['keep-gallery', 'As above', 'On', 'songs.gallery', 'on'],
    ['in-the-host', 'Off', 'Mine and songs', 'host-presets', 'songs']
  ]
  await onGallery('main', steps, async (tab) => {
    for (const [row, standard, pick, key, value] of cases) {
      assert.is(await tab.evaluate(now(row)), standard, row)
      await click(tab, { sel: `[data-setting="${row}"] button`, text: pick })
      assert.deepEqual((await posted(tab)).at(-1), { type: 'choice', key, value })
      assert.is(await tab.evaluate(now(row)), pick, row)
    }
    // Chosen in another editor, it shows here.
    await STEPS.tell(tab, [{ type: 'choices', values: { songs: 'on' } }])
    assert.is(await tab.evaluate(now(cases[0][0])), 'On')
  })
})

test('a setting says what it has learned, is waiting for, or is locked against', (assert) => {
  const learn = { waiting: 4, map: { 9: 74, 4: 1 } }
  const cases = [
    [9, learn, false, ' (CC 74)'],
    [9, learn, true, ' (CC 74, locked)'],
    [4, learn, false, ' (move a controller, CC 1)'],
    [2, learn, false, ''],
    [2, null, true, ' (locked)'],
    [2, null, false, '']
  ]

  cases.forEach(([id, told, locked, want]) =>
    assert.is(tagFor(id, told, locked), want))
  assert.is(EMPTY.learn, null)
  assert.deepEqual(reduce(EMPTY, { type: 'learn', waiting: null }).learn,
    { waiting: null, map: {} })
})

test('a setting learns a controller from its menu, and says so', async (assert) => {
  const item = (name) => ({ sel: '.kit-pop button', text: name })
  const tag = `${key('drive')} .kit-tag`
  const told = (waiting, map) => ['tell', { type: 'learn', waiting, map }]
  const items = `[...document.querySelectorAll('.kit-pop button')]
    .map((el) => el.querySelector('span').textContent)`
  await onGallery('main', [['menu', `${key('drive')} .kit-scrub`]], async (tab) => {
    // A host that has said nothing of learning is not offered it.
    assert.false((await tab.evaluate(items)).some((name) => /controller/.test(name)))
    await STEPS.key(tab, ['Escape'])

    await STEPS.tell(tab, told(null, {}).slice(1))
    await STEPS.menu(tab, [`${key('drive')} .kit-scrub`])
    await click(tab, item('Learn a controller'))
    assert.deepEqual((await posted(tab)).at(-1), { type: 'learn', id: 0 })

    // The host says it is waiting, then that controller 74 was moved.
    await STEPS.tell(tab, told(0, {}).slice(1))
    assert.is(await text(tab, tag), ' (move a controller)')
    assert.is(await tab.evaluate(
      `document.querySelector('${key('drive')}').dataset.learning`), 'true')
    await STEPS.key(tab, ['Escape'])
    assert.deepEqual((await posted(tab)).at(-1), { type: 'learn', id: null })

    await STEPS.tell(tab, told(null, { 0: 74 }).slice(1))
    assert.is(await text(tab, tag), ' (CC 74)')
    await STEPS.menu(tab, [`${key('drive')} .kit-scrub`])
    await click(tab, item('Forget controller 74'))
    assert.deepEqual((await posted(tab)).at(-1), { type: 'forget', id: 0 })
  })
})

test('what the host offers for a setting is in its menu, and is done by it', async (assert) => {
  const DRIVE = `${key('drive')} .kit-scrub`
  const item = (name) => ({ sel: '.kit-pop button', text: name })
  const ours = (all) => all.filter(({ type }) => /^host-/.test(type))
  const told = (id, names) => ['tell', {
    type: 'host-menu',
    id,
    items: names.map((name, at) => ({ name, can: at !== 1, on: at === 2 }))
  }]
  const NAMES = ['Show the lane', 'Remove', 'Slot 1']
  await onGallery('main', [['menu', DRIVE]], async (tab) => {
    const line = '.kit-pop-line'
    assert.deepEqual(ours(await posted(tab)), [{ type: 'host-menu', id: 0 }])
    // A host with nothing to offer leaves the menu as it is, and so
    // does an answer about another setting.
    await STEPS.tell(tab, told(0, []).slice(1))
    await STEPS.tell(tab, told(1, NAMES).slice(1))
    assert.false(await has(tab, line))

    await STEPS.tell(tab, told(0, NAMES).slice(1))
    assert.is(await text(tab, line), 'From the host')
    assert.deepEqual(await tab.evaluate(`[...document.querySelectorAll(
      '.kit-pop-line ~ button')].map((el) => [el.textContent, el.disabled,
        el.ariaChecked])`),
    [['Show the lane', false, null], ['Remove', true, null],
      ['Slot 1', false, 'true']])
    await click(tab, item('Slot 1'))
    assert.deepEqual(ours(await posted(tab)).at(-1), { type: 'host-do', nth: 2 })
    assert.false(await has(tab, '.kit-pop'))

    // Put away with nothing chosen, the host has its menu back.
    await STEPS.menu(tab, [DRIVE])
    await STEPS.tell(tab, told(0, NAMES).slice(1))
    await STEPS.key(tab, ['Escape'])
    assert.deepEqual(ours(await posted(tab)).at(-1),
      { type: 'host-menu', id: null })
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a group of the host\'s opens in the menu under its name, by the keys too', async (assert) => {
  const DRIVE = `${key('drive')} .kit-scrub`
  const items = [
    { name: 'Show the lane', can: true, on: false },
    { name: 'LFO 1', can: true, on: false, in: ['Modulate'] },
    { name: 'LFO 2', can: true, on: true, in: ['Modulate'] },
    ...Array.from({ length: 256 }, (_, n) => ({
      name: `CC ${n % 128}`,
      can: true,
      on: false,
      in: ['Controllers', `Channel ${1 + Math.floor(n / 128)}`]
    }))
  ]
  const shown = (tab) => tab.evaluate(`[...document.querySelectorAll(
    '.kit-pop-line ~ button, .kit-pop-line ~ .kit-pop-group button')]
    .map((el) => el.querySelector('span').textContent)`)
  const on = (tab) => tab.evaluate(
    'document.activeElement.querySelector(\'span\')?.textContent')
  const press = async (tab, ...keys) => {
    for (const one of keys) await STEPS.key(tab, [one])
  }
  await onGallery('main', [['menu', DRIVE]], async (tab) => {
    await STEPS.tell(tab, [{ type: 'host-menu', id: 0, items }])
    assert.deepEqual(await shown(tab),
      ['Show the lane', 'Modulate', 'Controllers'])
    await click(tab, { sel: '.kit-pop button', text: 'Modulate' })
    assert.deepEqual(await shown(tab),
      ['Show the lane', 'Modulate', 'LFO 1', 'LFO 2', 'Controllers'])

    // One open at a time, one inside another, and each found again by
    // where the host had it.
    await click(tab, { sel: '.kit-pop button', text: 'Controllers' })
    assert.deepEqual(await shown(tab), ['Show the lane', 'Modulate',
      'Controllers', 'Channel 1', 'Channel 2'])
    await press(tab, 'End')
    assert.is(await on(tab), 'Channel 2')
    await press(tab, 'ArrowRight', 'ArrowDown', 'ArrowDown')
    assert.is(await on(tab), 'CC 1')
    await press(tab, 'ArrowLeft')
    assert.is(await on(tab), 'Channel 2')
    await press(tab, 'ArrowRight', 'ArrowDown', 'ArrowDown')
    await tab.evaluate('document.activeElement.click()')
    assert.deepEqual((await posted(tab)).filter(({ type }) =>
      type === 'host-do').at(-1), { type: 'host-do', nth: 3 + 128 + 1 })
    assert.false(await has(tab, '.kit-pop'))
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('an editor takes the whole screen by a button or a key, and Escape gives it back', async (assert) => {
  const last = async (tab) => (await posted(tab)).at(-1)
  const full = (tab, on) => STEPS.tell(tab, [{ type: 'full', on }])
  await onGallery('main', [], async (tab) => {
    // Where the host side has not said it can, nothing offers it.
    const shown = `getComputedStyle(document.querySelector('.kit-full'))
      .display !== 'none'`
    assert.false(await tab.evaluate(shown))
    const before = (await posted(tab)).length
    await STEPS.key(tab, ['F11'])
    assert.is((await posted(tab)).length, before)

    // In a narrow header it is folded away, and is in Settings.
    await full(tab, false)
    await click(tab, '.kit-settings')
    await click(tab, { sel: '.kit-prefs button', text: 'On' })
    assert.deepEqual(await last(tab), { type: 'full', on: true })
    await STEPS.key(tab, ['Escape'])
    await tab.send('Emulation.setDeviceMetricsOverride', {
      width: 1000, height: 520, deviceScaleFactor: 1, mobile: false
    })
    await STEPS.wait(tab, [100])
    assert.true(await tab.evaluate(shown))
    await click(tab, '.kit-full')
    assert.deepEqual(await last(tab), { type: 'full', on: true })
    await STEPS.key(tab, ['F11'])
    assert.deepEqual(await last(tab), { type: 'full', on: true })

    // What is open over it goes first, and then the screen.
    await full(tab, true)
    assert.is(await tab.evaluate(
      'document.querySelector(\'.kit-full\').getAttribute(\'aria-label\')'),
    'Back to the window (Escape)')
    await click(tab, '.kit-settings')
    await STEPS.key(tab, ['Escape'])
    assert.false(await has(tab, '.kit-drawer'))
    assert.deepEqual((await posted(tab)).filter(({ type, on }) =>
      type === 'full' && !on), [])
    await STEPS.key(tab, ['Escape'])
    assert.deepEqual(await last(tab), { type: 'full', on: false })
  })
})

test('in a whole screen things keep near their size and the picture has the room', async (assert) => {
  const sizes = `(() => {
    const app = document.getElementById('app')
    const h = (sel) => document.querySelector(sel).getBoundingClientRect()
    return [Number(app.style.zoom), h('.kit-picture').height,
      h('#app').width, innerWidth]
  })()`
  await onGallery('main', [], async (tab) => {
    await STEPS.tell(tab, [{ type: 'full', on: false }])
    const [zoom] = await tab.evaluate(sizes)
    await STEPS.tell(tab, [{ type: 'full', on: true }])
    await tab.send('Emulation.setDeviceMetricsOverride', {
      width: 1920, height: 1200, deviceScaleFactor: 1, mobile: false
    })
    await STEPS.wait(tab, [100])
    const [near, tall, wide, room] = await tab.evaluate(sizes)
    assert.true(near >= zoom, `${near} was ${zoom}`)
    assert.is(Math.round(wide), room)
    assert.deepEqual(await tab.evaluate(spills), [])

    await click(tab, '.kit-settings')
    await click(tab, { sel: '.kit-prefs button', text: 'Everything' })
    await click(tab, { sel: '.kit-drawer button', text: 'Done' })
    const [large, less] = await tab.evaluate(sizes)
    assert.true(large > near * 1.5, `${large} beside ${near}`)
    assert.true(less < tall, `the picture was ${tall} and is ${less}`)
  })
})

test('whatever shows a setting, a right-click opens the one menu', async (assert) => {
  const items = `[...document.querySelectorAll('.kit-pop')].map((el) =>
    [...el.querySelectorAll('button span')].map((one) => one.textContent))`
  const pages = [
    ['main', []], ['pairs', []], ['tone', []],
    ['product', [['click', { sel: '.kit-starts', text: 'More' }]]]
  ]
  await Promise.all(pages.map(([page, steps]) =>
    onGallery(page, steps, async (tab) => {
      await STEPS.tell(tab, [{ type: 'learn', waiting: null, map: {} }])
      const shown = await tab.evaluate(`[
        ...[...document.querySelectorAll(
          '.kit-control[data-key]:not(.kit-meter)')]
          .filter((el) => el.getClientRects().length)
          .map((el) => '.kit-control[data-key="' + el.dataset.key + '"]'),
        ...['.kit-power', '.kit-match']
          .filter((name) => document.querySelector(name))
      ]`)
      assert.true(shown.length > 2, page)
      for (const sel of shown) {
        await tab.evaluate(`(() => {
          const el = document.querySelector('${sel}')
          const at = el.getBoundingClientRect()
          const [clientX, clientY] =
            [at.left + at.width / 2, at.top + at.height / 2]
          const hit = document.elementFromPoint(clientX, clientY)
          ;(el.contains(hit) ? hit : el).dispatchEvent(
            new MouseEvent('contextmenu', {
              bubbles: true, cancelable: true, clientX, clientY
            }))
          return true
        })()`)
        const menus = await tab.evaluate(items)
        if (menus.length !== 1) {
          throw new Error(`${page} ${sel}: ${menus.length} menus`)
        }
        if (!menus[0].includes('Learn a controller')) {
          throw new Error(`${page} ${sel}: ${menus[0].join(', ')}`)
        }
        const [first, ...rest] = menus[0]
          .filter((name) => name !== 'Type a value')
        assert.is(first.slice(0, 10), 'Return to ')
        assert.deepEqual(rest.slice(0, 4), ['Copy', 'Paste',
          'Lock against presets', 'Learn a controller'])
        await STEPS.key(tab, ['Escape'])
      }
    })))
})

test('a press of a button turns a switch over, chosen in its menu or in Settings', async (assert) => {
  const told = (map, presses) => [{
    type: 'learn', waiting: null, map, presses
  }]
  const last = async (tab) => (await posted(tab)).at(-1)
  const items = (tab) => tab.evaluate(`[...document.querySelectorAll(
    '.kit-pop button span')].map((el) => el.textContent)`)
  await onGallery('main', [], async (tab) => {
    const [bypass, drive] = await tab.evaluate(`['bypass', 'drive'].map((key) =>
      window.kit.store.get().params.find((row) => row.key === key).id)`)
    await STEPS.tell(tab, told({ [bypass]: 20, [drive]: 21 }, []))
    await STEPS.menu(tab, ['.kit-power'])
    await click(tab, {
      sel: '.kit-pop button', text: 'Turn over with each press'
    })
    assert.deepEqual(await last(tab), { type: 'press', id: bypass, on: true })

    await STEPS.tell(tab, told({ [bypass]: 20, [drive]: 21 }, [bypass]))
    assert.is(await tab.evaluate(`document.querySelector('.kit-power')
      .getAttribute('aria-description')`), '(CC 20, by press)')
    await STEPS.menu(tab, ['.kit-power'])
    await click(tab, { sel: '.kit-pop button', text: 'Follow controller 20' })
    assert.deepEqual(await last(tab), { type: 'press', id: bypass, on: false })

    // A number has nothing to turn over.
    await STEPS.menu(tab, [`${key('drive')} .kit-scrub`])
    assert.false((await items(tab)).some((name) => /press/.test(name)))
    await STEPS.key(tab, ['Escape'])

    await click(tab, '.kit-settings')
    await click(tab, { sel: '.kit-drawer-tab', text: 'Controllers' })
    assert.contains(await text(tab, '.kit-prefs'), 
      'Turns over with each press of 20')
    await click(tab, { sel: '.kit-prefs button', text: 'Follow' })
    assert.deepEqual(await last(tab), { type: 'press', id: bypass, on: false })
    const before = (await posted(tab)).length
    await click(tab, { sel: '.kit-prefs button', text: 'Forget all' })
    assert.deepEqual((await posted(tab)).slice(before), [
      { type: 'forget', id: drive }, { type: 'forget', id: bypass }
    ].sort((a, b) => (a.id === drive ? -1 : 1)))
  })
})

test('a switch learns a controller, and Settings lists what is bound', async (assert) => {
  const told = (waiting, map) => [{ type: 'learn', waiting, map }]
  await onGallery('main', [], async (tab) => {
    const [bypass, match] = await tab.evaluate(`['bypass', 'match'].map((key) =>
      window.kit.store.get().params.find((row) => row.key === key).id)`)
    await STEPS.tell(tab, told(null, {}))
    await STEPS.menu(tab, ['.kit-power'])
    await click(tab, { sel: '.kit-pop button', text: 'Learn a controller' })
    assert.deepEqual((await posted(tab)).at(-1), { type: 'learn', id: bypass })
    await STEPS.tell(tab, told(bypass, {}))
    assert.true(await has(tab, '.kit-power[data-learning]'))

    await STEPS.tell(tab, told(null, { [bypass]: 20, [match]: 21 }))
    assert.false(await has(tab, '.kit-power[data-learning]'))
    assert.is(await tab.evaluate(`document.querySelector('.kit-power')
      .getAttribute('aria-description')`), '(CC 20)')
    await click(tab, '.kit-settings')
    await click(tab, { sel: '.kit-drawer-tab', text: 'Controllers' })
    const rows = `[...document.querySelectorAll('.kit-prefs .kit-prefs-name')]
      .map((el) => el.innerText.replace(/\\s+/g, ' '))`
    assert.deepEqual(await tab.evaluate(rows), [
      'Bypass Follows controller 20',
      'Match Follows controller 21',
      'Every one of them Let go of all at once'
    ])
    await click(tab, { sel: '.kit-prefs button', text: 'Forget' })
    assert.deepEqual((await posted(tab)).at(-1), { type: 'forget', id: bypass })
    // The list follows the host as it answers.
    await STEPS.tell(tab, told(null, {}))
    assert.is(await text(tab, '.kit-prefs-name small'),
      'Right-click any setting and choose Learn a controller')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('what is learned can be what a new one starts with', async (assert) => {
  await onGallery('main', [], async (tab) => {
    const [bypass, match] = await tab.evaluate(`['bypass', 'match'].map((key) =>
      window.kit.store.get().params.find((row) => row.key === key).id)`)
    const tell = (map, starts) => STEPS.tell(tab,
      [{ type: 'learn', waiting: null, map, presses: [], starts }])
    const last = `(() => {
      const row = [...document.querySelectorAll('.kit-prefs .kit-prefs-name')]
        .find((el) => el.innerText.startsWith('A new'))
      if (!row) return null
      const all = [...row.parentElement.querySelectorAll('button')]
      return [row.innerText, ...all.map((el) => el.innerText)]
        .map((words) => words.replace(/\\s+/g, ' ')).join(' | ')
    })()`
    await tell({}, {})
    await click(tab, '.kit-settings')
    await click(tab, { sel: '.kit-drawer-tab', text: 'Controllers' })
    assert.is(await tab.evaluate(last), null, 'nothing to say of none')
    const mine = { [bypass]: 20, [match]: 21 }
    const kept = { [bypass]: [20, false], [match]: [21, false] }
    // [what this one follows, what a new one does, what is said]
    const cases = [
      [mine, {}, 'A new Gallery Starts with none | Keep these'],
      [mine, kept, 'A new Gallery Starts with these | None'],
      [{ [bypass]: 20 }, kept, 'A new Gallery Starts with others' +
        ' | Keep these | Use those | None'],
      [{}, kept, 'A new Gallery Starts with others' +
        ' | Use those | None']
    ]
    for (const [map, starts, says] of cases) {
      await tell(map, starts)
      assert.is(await tab.evaluate(last), says)
      assert.deepEqual(await tab.evaluate(spills), [])
    }
    await click(tab, { sel: '.kit-prefs button', text: 'Use those' })
    assert.deepEqual((await posted(tab)).at(-1), { type: 'map', to: 'use' })
  })
})

test('a row of a drawer and a fader are typed as a value is', async (assert) => {
  const at = (id) => `(() => {
    const { params, texts } = window.kit.store.get()
    return texts[params.findIndex((row) => row.id === ${id})]
  })()`
  const pages = [
    ['product', [['click', { sel: '.kit-starts', text: 'More' }]],
      '.kit-rows', '[role="slider"]'],
    ['pairs', [], '#app', '.kit-fader-track']
  ]
  for (const [page, steps, within, line] of pages) {
    await onGallery(page, steps, async (tab) => {
      const id = await tab.evaluate(`Number(document.querySelector(
        '${within} ${line}').closest('[data-id]').dataset.id)`)
      const on = `${within} [data-id="${id}"] ${line}`
      const before = await tab.evaluate(at(id))
      await STEPS.focus(tab, [on])
      await STEPS.key(tab, ['Enter'])
      await STEPS.type(tab, ['0', 'Enter'])
      const typed = await tab.evaluate(at(id))
      assert.not(typed, before)
      assert.is(parseFloat(typed), 0)
      assert.false(await has(tab, '.kit-entry'))
      // What was typed in it moved nothing by itself.
      const sent = await posted(tab)
      assert.is(types(sent), 'begin set end', page)
    })
  }
})

test('what was changed since the preset is marked in a drawer, with a way back', async (assert) => {
  const open = ['click', { sel: '.kit-starts', text: 'More' }]
  await onGallery('product', [open], async (tab) => {
    const row = (name) => `.kit-drawer [data-key="${name}"]`
    const back = (name) => `${row(name)} .kit-row-back`
    const marked = () => tab.evaluate(`[...document.querySelectorAll(
      '.kit-drawer .kit-row-back')].filter((el) => !el.hidden)
      .map((el) => el.closest('[data-key]').dataset.key)`)
    const all = () => tab.evaluate(`(({ hidden, textContent }) =>
      hidden ? null : textContent)(document.querySelector('.kit-drawer-back'))`)
    const settings = () => tab.evaluate(SETTINGS)
    const names = await tab.evaluate(`[...document.querySelectorAll(
      '.kit-drawer .kit-rows [data-key]')].map((el) => el.dataset.key)`)
    const [one, two] = names
    const line = (name) => `${row(name)} .kit-slider-track`
    // A preset that has one of them away from where it rests.
    await STEPS.slide(tab, [line(two), 40])
    await tab.evaluate("window.kit.presets.save('Mine') && true")
    assert.deepEqual([await marked(), await all()], [[], null])
    const saved = await settings()

    await STEPS.slide(tab, [line(one), 30])
    await STEPS.slide(tab, [line(two), -20])
    assert.deepEqual([await marked(), await all()], [[one, two], 'Put 2 back'])
    assert.true((await tab.evaluate(
      `document.querySelector('${back(one)}').ariaLabel`)).endsWith('as Mine has it'))
    assert.deepEqual(await tab.evaluate(spills), [])
    const both = await settings()

    await click(tab, back(one))
    assert.deepEqual([await marked(), await all()], [[two], 'Put 1 back'])
    // From its menu as well, wherever the setting is shown.
    await STEPS.menu(tab, [line(two)])
    const items = await tab.evaluate(`[...document.querySelectorAll(
      '.kit-pop button span')].map((el) => el.textContent)`)
    assert.is(items.filter((said) => said.endsWith(', as Mine')).length, 1)
    await STEPS.key(tab, ['Escape'])

    await STEPS.key(tab, ['z', { ctrl: true }])
    assert.deepEqual(await settings(), both)
    await click(tab, '.kit-drawer-back')
    assert.deepEqual(await settings(), saved)
    assert.deepEqual([await marked(), await all()], [[], null])
    await STEPS.key(tab, ['z', { ctrl: true }])
    assert.deepEqual(await settings(), both)

    // Which preset it was is there for the next page too.
    await STEPS.wait(tab, [200])
    const { notes } = await tab.evaluate(
      "window.posted.filter(({ type }) => type === 'steps').at(-1).data")
    assert.is(notes.preset.at, 'Mine')
  })
})

test('words in a row of a product\'s own can be typed over', async (assert) => {
  await onGallery('product', [], async (tab) => {
    await tab.evaluate(`import('./kit/kit.js').then(({ ownRow, ownRows, ownValue }) => {
      let bars = 4
      window.typed = []
      const typed = (said) => {
        window.typed.push(said)
        const n = Number(said)
        if (n > 0) bars = n
      }
      document.querySelector('.kit-sheet').append(ownRows(
        ownRow('Length', null, ownValue('4 bars', {
          label: 'Length', typed, said: () => bars + ' bars'
        })),
        ownRow('Key', null, ownValue('C'))))
      return true
    })`)
    const LENGTH = '[data-own="Length"] .kit-row-value'
    const typed = () => tab.evaluate('window.typed')
    await STEPS.dblclick(tab, [LENGTH])
    await STEPS.type(tab, ['8', 'Enter'])
    assert.is(await text(tab, LENGTH), '8 bars')
    // The keyboard is on it still, and a digit starts afresh.
    await STEPS.focus(tab, [LENGTH])
    await STEPS.key(tab, ['Enter'])
    await STEPS.type(tab, ['no', 'Enter'])
    assert.is(await text(tab, LENGTH), '8 bars')
    assert.is(await tab.evaluate(
      `document.activeElement === document.querySelector('${LENGTH}')`), true)
    await STEPS.key(tab, ['Enter'])
    await STEPS.type(tab, ['9', 'Escape'])
    assert.is(await text(tab, LENGTH), '8 bars')
    assert.deepEqual(await typed(), ['8', 'no'])
    // Plain words are words.
    await STEPS.dblclick(tab, ['[data-own="Key"] .kit-row-value'])
    assert.false(await has(tab, '.kit-entry'))
  })
})

test('level matching is one press in the header, and says which way it is', async (assert) => {
  const label = 'document.querySelector(".kit-match").ariaLabel'
  await onGallery('main', [], async (tab) => {
    assert.is(await tab.evaluate(label),
      'Match how loud it goes out to how loud it came in')
    await click(tab, '.kit-match')
    const sent = await posted(tab)

    assert.is(types(sent), 'begin set end')
    assert.deepEqual([sent[1].id, sent[1].value], [17, 1])
    assert.is(await tab.evaluate(label),
      'Level matched to what comes in. Press to stop')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-match").ariaPressed'), 'true')
    // It is the header's, not one more switch among the settings.
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-sheet [data-key=match]").length'), 0)
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a long note under the name gives way: the tools stay on the glass', async (assert) => {
  const fits = `(() => {
    const glass = document.querySelector('.kit-glass').getBoundingClientRect()
    const last = document.querySelector('.kit-power').getBoundingClientRect()
    return glass.right - last.right
  })()`
  await onGallery('main', [], async (tab) => {
    await tab.evaluate(`(document.querySelector('.kit-note').textContent =
      'A note a good deal longer than the header has any room for') && true`)
    assert.true(await tab.evaluate(fits) >= 20)
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a bar never falls under the level, and a wide text is scaled to fit', (assert) => {
  assert.is(fallen(0.9, 0.3, 0.5, 20 / 60), 0.9 - 10 / 60)
  assert.is(fallen(0.9, 0.3, 60, 20 / 60), 0.3)
  assert.is(fallen(0.2, 0.3, 1, 20 / 60), 0.3)
  assert.is(fallen(0.9, 0.3, -1, 20 / 60), 0.9)

  assert.is(textFit(80, 100), 1)
  assert.is(textFit(200, 100), 0.6)
  assert.is(textFit(125, 100), 0.8)
  assert.is(textFit(0, 100), 1)
})

// Where everything on the page is, to tell whether anything moved.
const places = `JSON.stringify([...document.querySelectorAll(
  '.kit-glass, .kit-sheet, .kit-foot, .kit-control, .kit-tool, .kit-picture'
)].map((el) => {
  const r = el.getBoundingClientRect()
  return [r.left, r.top, r.width, r.height].map((v) => Math.round(v * 10))
}))`

test('pointing at anything moves nothing, at any density, help on or off', async (assert) => {
  const over = [
    `${key('drive')} .kit-scrub`, `${key('tone')} .kit-scrub`,
    `${key('output')} .kit-scrub`, '.kit-option', '.kit-undo', '.kit-settings',
    '.kit-match', '.kit-power', '.kit-preset', `${key('input')}`
  ]
  await onGallery('main', [], async (tab) => {
    for (const help of [false, true]) {
      if (help) await click(tab, '.kit-help')
      for (const density of ['roomy', 'regular', 'dense']) {
        await STEPS.away(tab, [])
        const before = await tab.evaluate(places)
        for (const spec of over) {
          await STEPS.hover(tab, [spec])
          await new Promise((resolve) => setTimeout(resolve, 160))
          assert.is(await tab.evaluate(places), before,
            `${spec}, ${density}, help ${help}`)
        }
        await click(tab, '.kit-density')
      }
    }
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a hint too long for its two lines is drawn smaller, in the same box', async (assert) => {
  const size = 'parseFloat(document.querySelector(".kit-hint").style.fontSize)'
  const height = 'document.querySelector(".kit-hint").getBoundingClientRect().height'
  await onGallery('main', [['hover', `${key('drive')} .kit-scrub`]], async (tab) => {
    const tall = await tab.evaluate(height)
    assert.is(await tab.evaluate(size), 13)

    await STEPS.hover(tab, [`${key('tone')} .kit-scrub`])
    assert.true(await tab.evaluate(size) < 13)
    assert.true(await tab.evaluate(size) >= 10.5)
    assert.is(await tab.evaluate(height), tall)
  })
})

test('a hint drawn at its smallest shows two whole lines and no part of a third', async (assert) => {
  await onGallery('tone', [], async (tab) => {
    const [box, line] = await tab.evaluate(`(() => {
      const el = document.querySelector('.kit-hint')
      el.style.fontSize = '10.5px'
      return [el.clientHeight, parseFloat(getComputedStyle(el).lineHeight)]
    })()`)
    assert.is(box, 2 * line, `${box} high, lines ${line} apart`)
  })
})

// Several at a time, in one browser: there are a great many of them.
test('nothing there is to press goes without a word of help', async (assert) => {
  const mute = []
  await withGallery((site) => withBrowser(async (browser) => {
    const lanes = await inLanes(SCENES, 4, async (scene) => {
      const tab = await openGallery(browser, site, scene)
      try {
        const left = await tab.evaluate(unhelped)
        mute.push(...left.map((what) => `${scene.name}: ${what}`))
      } finally {
        await tab.close()
      }
    })
    if (lanes.length) throw lanes[0]
  }))
  assert.deepEqual(mute, [])
})

test('with help on, a button says what it does, and without it only its name', async (assert) => {
  await onGallery('product', [], async (tab) => {
    const at = { sel: '.kit-starts', text: 'More' }
    await STEPS.hover(tab, [at])
    await STEPS.wait(tab, [600])
    assert.false(await has(tab, '.kit-tip'))
    await STEPS.away(tab)
    await click(tab, '.kit-tool.kit-help')
    await STEPS.hover(tab, [at])
    await STEPS.wait(tab, [250])
    assert.is(await text(tab, '.kit-tip b'), 'More')
    assert.is(await text(tab, '.kit-tip span'),
      'The settings that are not on the sheet.')
    // One that is an icon has its name either way.
    await STEPS.away(tab)
    await STEPS.hover(tab, ['.kit-tool.kit-help'])
    await STEPS.wait(tab, [250])
    assert.is(await text(tab, '.kit-tip b'),
      'Help is on. Press to turn it off')
    assert.true(await has(tab, '.kit-tip span'))
  })
})

test('every tooltip is the house\'s own, and a press puts it away', async (assert) => {
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
  await onGallery('main', [], async (tab) => {
    // Nothing anywhere would make the browser draw one of its own.
    assert.is(await tab.evaluate('document.querySelectorAll("[title]").length'), 0)

    await STEPS.hover(tab, ['.kit-undo'])
    assert.false(await has(tab, '.kit-tip'))
    await wait(600)
    assert.is(await text(tab, '.kit-tip b'), 'Undo (Ctrl+Z)')
    assert.false(await has(tab, '.kit-tip span'))

    await click(tab, '.kit-help')
    assert.false(await has(tab, '.kit-tip'))
    await STEPS.hover(tab, ['.kit-undo'])
    await wait(300)
    assert.contains(await text(tab, '.kit-tip span'), 'Steps back')
    // It stays on the page.
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a meter holds its number and lets its bar fall at a pace', async (assert) => {
  const reading = (level, said) => [{
    type: 'meters', levels: [level, 0.5], levelTexts: [said, '-30 dB']
  }]
  const fill = (n) => `Number(getComputedStyle(document.querySelectorAll(
    '[data-key="level"] .kit-segment')[${n}]).getPropertyValue('--fill'))`
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
  await onGallery('main', [], async (tab) => {
    await STEPS.tell(tab, reading(0.9, '-6 dB'))
    await STEPS.tell(tab, reading(0.3, '-42 dB'))
    await wait(100)

    // The reading dropped 36 dB at once; the bar has only begun to.
    assert.is(await text(tab, '[data-key="level"] .kit-value'), '-6 dB')
    assert.true(await tab.evaluate(fill(1)) > 0.5)

    await wait(2400)
    assert.is(await tab.evaluate(fill(1)), 0)
    assert.true(Math.abs(await tab.evaluate(fill(0)) - 0.5) < 0.01)
    // The hold has run out too, and the number says where it is now.
    assert.is(await text(tab, '[data-key="level"] .kit-value'), '-42 dB')
  })
})

test('a peak over full scale says how far over, with the bar as full as at it', async (
  assert
) => {
  const reading = (level, said) => [{
    type: 'meters', levels: [level, 0.5], levelTexts: [said, '-30 dB']
  }]
  const fills = `[...document.querySelectorAll(
    '[data-key="level"] .kit-segment')].map((el) =>
    Number(getComputedStyle(el).getPropertyValue('--fill')))`
  const number = '[data-key="level"] .kit-value'
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
  await onGallery('main', [], async (tab) => {
    await STEPS.tell(tab, reading(1.5, '+30.0 dB'))
    assert.is(await text(tab, number), '+30.0 dB')
    assert.deepEqual(await tab.evaluate(fills), [1, 1, 1, 1, 1, 1])
    // A lesser peak while the first is held is not the one to turn
    // down by, though both fill the bar.
    await STEPS.tell(tab, reading(1.01, '+0.6 dB'))
    assert.is(await text(tab, number), '+30.0 dB')

    // The bar falls from full, not from where the peak was: 20 dB a
    // second from 30 over would leave the red full for a second more.
    await STEPS.tell(tab, reading(0.3, '-42 dB'))
    await wait(700)
    const [, , , , red, lamp] = await tab.evaluate(fills)
    assert.deepEqual([red, lamp], [0, 0])
    assert.is(await text(tab, number), '+30.0 dB')
  })
})

test('the clip lamp is put out by a key, and says by name whether it clipped', async (
  assert
) => {
  const reading = (level, said) => [{
    type: 'meters', levels: [level, 0.5], levelTexts: [said, '-30 dB']
  }]
  const el = '[data-key="level"]'
  const lamp = `document.querySelector('${el} .kit-zone-lamp')`
  const clipped = `document.querySelector('${el}').dataset.clipped ?? null`
  await onGallery('main', [], async (tab) => {
    const named = () => tab.evaluate(`${lamp}.getAttribute('aria-label')`)
    assert.is(await named(), 'Level has not clipped')
    assert.is(await tab.evaluate(`${lamp}.tabIndex`), 0)
    // A meter's own parts are not read out, so the lamp is not one.
    assert.is(await tab.evaluate(`${lamp}.closest('[role="meter"]')`), null)
    assert.is(await tab.evaluate(`document.querySelector(
      '${el} [role="meter"]').getAttribute('aria-label')`), 'Level')

    for (const key of ['Enter', ' ']) {
      await STEPS.tell(tab, reading(1.1, '+6.0 dB'))
      await STEPS.tell(tab, reading(0.5, '-30 dB'))
      assert.is(await tab.evaluate(clipped), 'true')
      assert.is(await named(), 'Level clipped. Put the lamp out')
      assert.is(await tab.evaluate(`document.querySelector(
        '${el} [role="meter"]').getAttribute('aria-valuetext')`), '+6.0 dB')

      await tab.evaluate(`${lamp}.focus() ?? true`)
      await STEPS.key(tab, [key])
      assert.is(await tab.evaluate(clipped), null, key)
      assert.is(await text(tab, `${el} .kit-value`), '-30 dB')
      assert.is(await named(), 'Level has not clipped')
      assert.true(await tab.evaluate(`document.activeElement === ${lamp}`))
    }
  })
})

test('a number too wide for its column is drawn smaller, not over its neighbour, and its line stays level with theirs', async (assert) => {
  const texts = PARAMS.map((row, i) => (i === 1 ? '16000.0 Hz' : 'x'))
  const state = { type: 'state', values: PARAMS.map((r) => r.default), texts }
  const fit = `Number(document.querySelector('${key('tone')} .kit-value')
    .style.getPropertyValue('--fit'))`
  const inside = `(() => {
    const box = document.querySelector('${key('tone')}').getBoundingClientRect()
    const unit = document.querySelector('${key('tone')} .kit-unit')
      .getBoundingClientRect()
    return box.right - unit.right
  })()`
  await onGallery('main', [['tell', state]], async (tab) => {
    await tab.evaluate('new Promise((r) => requestAnimationFrame(() => r(true)))')
    assert.true(await tab.evaluate(fit) < 1)
    assert.true(await tab.evaluate(inside) >= -1)
    const lineTop = (name) => `document.querySelector('${key(name)} .kit-line')
      .getBoundingClientRect().top`
    const [fitted, neighbour] = [
      await tab.evaluate(lineTop('tone')),
      await tab.evaluate(lineTop('drive'))
    ]
    assert.true(Math.abs(fitted - neighbour) < 0.5,
      `line at ${fitted}, its neighbour's at ${neighbour}`)
  })
})

test('a number too wide for its column is drawn smaller on a tab opened later too', async (assert) => {
  const texts = PARAMS.map((row, i) => (i === 1 ? '160000.0 Hz' : 'x'))
  const state = { type: 'state', values: PARAMS.map((r) => r.default), texts }
  await onGallery('groups', [['tell', state]], async (tab) => {
    await tab.evaluate('document.querySelectorAll(".kit-tab")[0].click() ?? true')
    await tab.evaluate(`new Promise((resolve) =>
      requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))`)
    const over = await tab.evaluate(`(() => {
      const of = (name) => document.querySelector('${key('tone')} ' + name)
        .getBoundingClientRect()
      return of('.kit-number').right + of('.kit-unit').width -
        of('.kit-value').right
    })()`)
    assert.true(over <= 1, `${over} px past its column`)
  })
})

test('a fitted number keeps its unit beside it, whatever size it comes to', async (assert) => {
  // A typeface's widths are rounded at each size, so a number drawn at
  // seven tenths is not always seven tenths as wide.
  const wraps = `(() => {
    const box = document.querySelector('${key('tone')} .kit-value')
    const [number, unit] = ['.kit-number', '.kit-unit']
      .map((name) => box.querySelector(name))
    return Array.from({ length: 60 }, (_, i) => 80 + i).filter((width) => {
      box.style.width = \`\${width}px\`
      document.fonts.dispatchEvent(new Event('loadingdone'))
      // Under the least size there is no more to take off.
      return Number(box.style.getPropertyValue('--fit')) > 0.6 &&
        unit.getBoundingClientRect().left <
          number.getBoundingClientRect().right - 1
    })
  })()`
  const texts = PARAMS.map((row, i) => (i === 1 ? '3500 Hz' : 'x'))
  const state = { type: 'state', values: PARAMS.map((r) => r.default), texts }
  await onGallery('main', [['tell', state]], async (tab) => {
    await tab.evaluate('document.fonts.ready.then(() => true)')
    assert.deepEqual(await tab.evaluate(wraps), [])
  })
})

test('a number is fitted again once the typeface it is drawn in has come', async (assert) => {
  const texts = PARAMS.map((row, i) => (i === 1 ? '16000.0 Hz' : 'x'))
  const state = { type: 'state', values: PARAMS.map((r) => r.default), texts }
  const fit = `Number(document.querySelector('${key('tone')} .kit-value')
    .style.getPropertyValue('--fit'))`
  await onGallery('main', [['tell', state]], async (tab) => {
    await tab.evaluate('document.fonts.ready.then(() => true)')
    // As it is left where what stood in for the typeface was narrow
    // enough to need no fitting.
    await tab.evaluate(`document.querySelector('${key('tone')} .kit-value')
      .style.setProperty('--fit', 1)`)
    await tab.evaluate(`document.fonts.dispatchEvent(new Event('loadingdone'))
      && new Promise((r) => requestAnimationFrame(() =>
        requestAnimationFrame(() => r(true))))`)
    assert.true(await tab.evaluate(fit) < 1)
  })
})

test('the windows draw the curves the sound is made with', (assert) => {
  // The same numbers are in kit/dsp/src/tube.rs and transformer.rs.
  const tube = [
    [0.5, 0, 0.462117], [0.5, 1, 0.423433], [2, 0.5, 0.891878],
    [-2, 1, -0.964028], [3, 1, 0.666502]
  ]
  const staged = [
    [0.5, 0, 0, 0.480953], [-1, 0, 0, -0.712415], [-3, 0, 0, -0.931110],
    [1, 1, 0, 0.618432], [0.5, 0, 1, 0.470160], [-2, 0.5, 1, -0.949105]
  ]
  const iron = [
    [0.5, 4, 0, 0.246240], [0.5, 4, 1, 0.241007], [0.2, 2, 0.5, 0.194357],
    [-1, 4, 1, -0.249832], [0.3, 0, 1, 0.3]
  ]
  const close = (got, want) => Math.abs(got - want) < 1e-5

  tube.forEach(([x, grid, want]) =>
    assert.true(close(tubeCurve(x, grid), want), `tube ${x} ${grid}`))
  staged.forEach(([x, grid, stage, want]) => assert.true(
    close(tubeCurve(x, grid, stage), want), `tube ${x} ${grid} ${stage}`))
  iron.forEach(([x, push, steel, want]) => assert.true(
    close(ironCurve(x, push, steel), want), `iron ${x} ${push} ${steel}`))
  // At rest a valve is tanh and a transformer is a wire.
  assert.is(tubeCurve(0.7, 0), Math.tanh(0.7))
  assert.is(ironCurve(0.7, 0), 0.7)
})

test('a valve and a transformer each have a window, the same everywhere', async (assert) => {
  const titles = `[...document.querySelectorAll('.kit-panel .kit-setting .kit-title')]
    .map((el) => el.firstChild.textContent)`
  const moved = (kind) =>
    `document.querySelector('.kit-open-${kind}').dataset.moved`
  const inked = `(() => {
    const c = document.querySelector('.kit-tone-curve canvas')
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
    let sum = 0
    for (let i = 3; i < d.length; i += 4) sum += d[i]
    return sum
  })()`
  const frame = 'new Promise((r) => requestAnimationFrame(() => r(true)))'
  await onGallery('tone', [['click', '.kit-open-tube']], async (tab) => {
    assert.is(await text(tab, '.kit-panel-title'), 'Tube')
    assert.deepEqual(await tab.evaluate(titles),
      ['Bias', 'Grid', 'Bloom', 'Feedback', 'Sag', 'Glow'])
    // How it is wired is a choice in the window's bar, not a number.
    assert.is(await text(tab,
      `.kit-panel-bar ${key('tube_stage')} [aria-pressed="true"]`), 'Pentode')
    assert.is(await tab.evaluate(moved('tube')), 'false')
    await tab.evaluate(frame)
    const before = await tab.evaluate(inked)
    assert.true(before > 0)

    // A setting in the window is a setting like any other, the curve
    // follows it, and the way in says something is no longer at rest.
    await STEPS.dblclick(tab, [`${key('tube_grid')} .kit-value`])
    await STEPS.type(tab, ['100', 'Enter'])
    await tab.evaluate(frame)
    await tab.evaluate(frame)
    const sent = await posted(tab)
    assert.deepEqual([sent[1].id, sent[1].value], [21, 1])
    assert.not(await tab.evaluate(inked), before)
    assert.is(await tab.evaluate(moved('tube')), 'true')
    assert.deepEqual(await tab.evaluate(spills), [])

    // "At rest" puts the whole window back as one step to undo.
    await click(tab, '.kit-rest')
    assert.is(await text(tab, `${key('tube_grid')} .kit-value`), '0 %')
    assert.is(await tab.evaluate(moved('tube')), 'false')
    await click(tab, '.kit-done')

    await click(tab, '.kit-open-transformer')
    assert.is(await text(tab, '.kit-panel-title'), 'Transformer')
    assert.deepEqual(await tab.evaluate(titles),
      ['Drive', 'Size', 'Iron', 'Source', 'Grip', 'Top', 'Ring'])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('the coil has a window beside the valve\'s and the transformer\'s', async (assert) => {
  const titles = `[...document.querySelectorAll('.kit-tone .kit-title')]
    .map((el) => el.firstChild.textContent)`
  const plainOf = (tab, name) => tab.evaluate(`(() => {
    const s = window.kit.store.get()
    const i = s.params.findIndex((p) => p.key === '${name}')
    return s.texts[i]
  })()`)
  await onGallery('tone', [['click', '.kit-open-coil']], async (tab) => {
    assert.is(await text(tab, '.kit-panel-title'), 'Coil')
    // The core's three levers; how much of it bands share is not one.
    assert.deepEqual(await tab.evaluate(titles), ['Drive', 'Size', 'Iron'])
    assert.true(await has(tab, '.kit-tone-curve canvas'))
    assert.is(await text(tab, '.kit-character'), 'Character')
    await click(tab, '.kit-character')
    await click(tab, { sel: '.kit-pop button', text: 'A large steel choke' })
    assert.is(await text(tab, '.kit-character'), 'A large steel choke')
    assert.is(await plainOf(tab, 'coil_size'), '60 Hz')
    // A character leaves alone what is not the window's.
    assert.is(await plainOf(tab, 'coil_share'), '100 %')
    await tab.evaluate(`(() => {
      const s = window.kit.store.get()
      window.kit.session.put(
        s.params.findIndex((p) => p.key === 'coil_share'), 0.25)
    })()`)
    await click(tab, '.kit-rest')
    assert.is(await plainOf(tab, 'coil_size'), '100 Hz')
    assert.is(await plainOf(tab, 'coil_share'), '25 %', 'nor does At rest')
  })
})

test('a plugin with neither has no way into a window, and theirs stay off the sheet', async (assert) => {
  await onGallery('main', [], async (tab) => {
    // The gallery has both, so both ways in are there, but none of
    // their settings is among the sheet's own.
    assert.true(await has(tab, '.kit-open-tube'))
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-values [data-key^=tube_]").length'), 0)
  })
})

test('either half is soloed from the glass, and one control weighs them', async (assert) => {
  const pressed = `document.querySelector(
    '.kit-listen .kit-option[aria-pressed="true"]').textContent`
  await onGallery('tone', [], async (tab) => {
    assert.is(await tab.evaluate(pressed), 'Both')
    await click(tab, { sel: '.kit-listen .kit-option', text: 'Side' })
    const sent = await posted(tab)

    assert.deepEqual([sent[1].id, sent[1].value], [19, 1])
    assert.is(await tab.evaluate(pressed), 'Side')
    // The balance rests in the middle and fills from there.
    assert.true(await has(tab, `${key('balance')}.kit-bipolar`))
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a switch among a foot\'s pills is one pill, pressed while on', async (assert) => {
  const pressed = `document.querySelector('${key('freeze')} .kit-option')
    .getAttribute('aria-pressed')`
  await onGallery('mirror', [], async (tab) => {
    assert.is(await tab.evaluate(pressed), 'false')
    await click(tab, `${key('freeze')} .kit-option`)
    const sent = await posted(tab)

    assert.deepEqual([sent[1].id, sent[1].value], [16, 1])
    assert.is(await tab.evaluate(pressed), 'true')
    assert.is(await text(tab, `${key('freeze')} .kit-option`), 'Freeze')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

const attr = (tab, sel, name) => tab.evaluate(
  `document.querySelector(${JSON.stringify(sel)})` +
  `.getAttribute(${JSON.stringify(name)})`)
const panelOpen = 'document.querySelector(".kit-sheet").dataset.panel ?? null'

test('the Sidechain switch has the way into its sheet set inside it', async (assert) => {
  await onGallery('tone', [], async (tab) => {
    // One pill: its name switches the sidechain on and opens nothing.
    assert.is(await text(tab, '.kit-follow-switch'), 'Sidechain')
    assert.true(await has(tab, '.kit-follow > .kit-follow-open'))
    await click(tab, '.kit-follow-switch')
    const sent = await posted(tab)
    assert.deepEqual([sent[1].id, sent[1].value], [28, 1])
    assert.is(await attr(tab, '.kit-follow-switch', 'aria-pressed'), 'true')
    assert.is(await tab.evaluate(panelOpen), null)

    // The button inside it opens the sheet, switches nothing, and
    // shows pressed while the sheet is open.
    await click(tab, '.kit-follow-open')
    assert.is(await tab.evaluate(panelOpen), 'follow')
    assert.is(await attr(tab, '.kit-follow-open', 'aria-pressed'), 'true')
    assert.is(await attr(tab, '.kit-follow-switch', 'aria-pressed'), 'true')
    assert.is((await posted(tab)).length, sent.length)
    assert.is(await text(tab, '.kit-follow-said'), 'Listens to every pitch')
    await click(tab, '.kit-panel .kit-done')
    assert.is(await tab.evaluate(panelOpen), null)
    assert.is(await attr(tab, '.kit-follow-open', 'aria-pressed'), 'false')

    // With the sheet shut it is marked while what is followed has
    // been narrowed, and not otherwise.
    assert.false(await has(tab, '.kit-follow[data-set]'))
    await STEPS.set(tab, ['key_from', 200])
    assert.true(await has(tab, '.kit-follow[data-set]'))
    await STEPS.set(tab, ['key_from', 20])
    assert.false(await has(tab, '.kit-follow[data-set]'))
    await STEPS.set(tab, ['key_of', 2])
    assert.true(await has(tab, '.kit-follow[data-set]'))
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('the left or the right alone is one of the parts that can be followed', async (assert) => {
  const parts = `[...document.querySelectorAll(
    '.kit-follow-sheet [aria-label="Part followed"] .kit-option')]
    .map((el) => el.textContent + (el.getAttribute('aria-pressed') === 'true'
      ? '*'
      : '')).join(' ')`
  const held = `['key_of', 'key_side'].map((key) => {
    const { params, values } = window.kit.store.get()
    return values[params.findIndex((row) => row.key === key)]
  })`
  const press = (tab, name) => click(tab,
    { sel: '.kit-follow-sheet [aria-label="Part followed"] .kit-option', text: name })
  await onGallery('tone', [['click', '.kit-follow-open']], async (tab) => {
    assert.is(await tab.evaluate(parts), 'Stereo* Left Right Middle Sides')
    // One side alone leaves the part as it was and takes its place, so
    // what a host has automated keeps meaning what it meant.
    await press(tab, 'Sides')
    assert.deepEqual(await tab.evaluate(held), [1, 0])
    await press(tab, 'Right')
    assert.is(await tab.evaluate(parts), 'Stereo Left Right* Middle Sides')
    assert.deepEqual(await tab.evaluate(held), [1, 1])
    assert.true(await has(tab, '.kit-follow[data-set]'))
    // Back to another part is both of them at once, and one undo.
    await press(tab, 'Middle')
    assert.is(await tab.evaluate(parts), 'Stereo Left Right Middle* Sides')
    assert.deepEqual(await tab.evaluate(held), [0.5, 0])
    await click(tab, '.kit-undo')
    assert.deepEqual(await tab.evaluate(held), [1, 1])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a cut in front of what is followed can be a wall', async (assert) => {
  const names = `[...document.querySelectorAll(
    '.kit-follow-bands .kit-eq-values .kit-title')]
    .map((el) => el.textContent)`
  const steps = [['click', '.kit-follow-open'], ['click', '.kit-follow-to-bands']]
  await onGallery('tone', steps, async (tab) => {
    await STEPS.set(tab, ['key1_on', 1])
    await STEPS.set(tab, ['key1_shape', 3])
    assert.deepEqual(await tab.evaluate(names),
      ['Frequency', 'Slope', 'Ring', 'Wall', 'Shape'])
    // With it on there is neither a slope nor a ring to set.
    await STEPS.set(tab, ['key1_wall', 1])
    assert.deepEqual(await tab.evaluate(names), ['Frequency', 'Wall', 'Shape'])
    // Left on under a bell it is nothing to it.
    await STEPS.set(tab, ['key1_shape', 0])
    assert.deepEqual(await tab.evaluate(names),
      ['Frequency', 'Gain', 'Width', 'Shape'])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('bands go in front of what is followed, from the Sidechain sheet', async (assert) => {
  const on = `window.kit.store.get().params.filter((row, i) =>
    /^key\\d_on$/.test(row.key) && window.kit.store.get().values[i] > 0.5)
    .map(({ key }) => key)`
  const pill = '.kit-follow-to-bands'
  await onGallery('tone', [['click', '.kit-follow-open']], async (tab) => {
    assert.is(await text(tab, pill), 'Bands')
    await click(tab, pill)
    assert.is(await tab.evaluate(panelOpen), 'follow-bands')
    assert.is(await attr(tab, '.kit-follow-open', 'aria-pressed'), 'true')

    // One is added, a bell with its three numbers; nothing of a band
    // that follows a level is offered.
    await click(tab, '.kit-follow-bands [aria-label="Add a band"]')
    assert.deepEqual(await tab.evaluate(on), ['key1_on'])
    assert.is(await tab.evaluate(
      `document.querySelectorAll('.kit-follow-bands .kit-number').length`), 3)
    assert.is((await tab.evaluate(`document.querySelector('.kit-follow-bands')
      .innerText`)).includes('Follows level'), false)
    assert.deepEqual(await tab.evaluate(spills), [])

    // It can be heard alone, and is let go when the bands are left.
    const heard = `window.posted.filter((msg) => msg.type === 'hear')
      .map(({ set, band }) => [set, band])`
    await click(tab, '.kit-follow-bands .kit-eq-hear')
    assert.deepEqual(await tab.evaluate(heard), [['key', 1]])
    assert.is(await attr(tab, '.kit-follow-bands .kit-eq-hear',
      'aria-pressed'), 'true')

    // Back on the sheet it says so, and shut, the way in is marked.
    await click(tab, '.kit-follow-back')
    assert.deepEqual((await tab.evaluate(heard)).at(-1), ['key', null])
    assert.is(await tab.evaluate(panelOpen), 'follow')
    assert.is(await text(tab, pill), '1 band')
    assert.is(await attr(tab, pill, 'aria-pressed'), 'true')
    await click(tab, '.kit-panel .kit-done')
    assert.true(await has(tab, '.kit-follow[data-set]'))

    // Opened again it is the same equaliser, and one taken away is one
    // step to undo.
    await click(tab, '.kit-follow-open')
    await click(tab, pill)
    await click(tab, '.kit-follow-bands [aria-label="Take this band away"]')
    assert.deepEqual(await tab.evaluate(on), [])
    await click(tab, '.kit-panel .kit-done')
    await click(tab, '.kit-undo')
    assert.deepEqual(await tab.evaluate(on), ['key1_on'])
  })
})

test('either edge of what is followed is dragged on its strip', async (assert) => {
  const frames = `new Promise((r) => requestAnimationFrame(() =>
    requestAnimationFrame(() => r(true))))`
  const room = `(() => {
    const box = document.querySelector('.kit-follow-strip .kit-strip-room')
      .getBoundingClientRect()
    return { x: box.left, y: box.top + box.height / 2, w: box.width }
  })()`
  const label = `document.querySelector(
    '.kit-follow-strip .kit-strip-room').getAttribute('aria-label')`
  const press = (tab, type, point, buttons = 1) =>
    tab.send('Input.dispatchMouseEvent', {
      type, ...point, button: 'left', buttons, clickCount: 1
    })
  const plain = (name) => `(() => {
    const { params, values } = window.kit.store.get()
    const index = params.findIndex((p) => p.key === '${name}')
    const row = params[index]
    return Math.round(row.lo + Math.pow(values[index], row.skew) *
      (row.hi - row.lo))
  })()`
  await onGallery('tone', [['click', '.kit-follow-open']], async (tab) => {
    assert.true((await tab.evaluate(label)).includes('Nothing is playing'))
    await STEPS.sound(tab, [0.3, 0.13, 0.13, { followed: true }])
    await tab.evaluate(frames)
    assert.true((await tab.evaluate(label)).includes('how loud what is followed'))

    const { x, y, w } = await tab.evaluate(room)
    const at = (hz) => ({ x: x + w * Math.log10(hz / 20) / 3, y })
    // Pressed low down it is the low edge that is taken, as one
    // gesture, and it goes where it is dragged.
    await press(tab, 'mouseMoved', at(100), 0)
    await press(tab, 'mousePressed', at(100))
    assert.is(await tab.evaluate(plain('key_from')), 100)
    await press(tab, 'mouseMoved', at(300))
    await press(tab, 'mouseReleased', at(300), 0)
    assert.is(await tab.evaluate(plain('key_from')), 300)
    const sent = (await posted(tab)).filter((m) => m.id === 71)
    assert.is(sent[0].type, 'begin')
    assert.is(sent[sent.length - 1].type, 'end')
    assert.is(sent.filter((m) => m.type === 'begin').length, 1)

    // Pressed high up it is the high edge, which stops an octave
    // over the low one however far it is dragged.
    await press(tab, 'mouseMoved', at(8000), 0)
    await press(tab, 'mousePressed', at(8000))
    assert.is(await tab.evaluate(plain('key_to')), 8000)
    await press(tab, 'mouseMoved', at(50))
    await press(tab, 'mouseReleased', at(50), 0)
    assert.is(await tab.evaluate(plain('key_to')), 600)
    assert.is(await tab.evaluate(plain('key_from')), 300)
    assert.is(await text(tab, '.kit-follow-said'),
      'Listens from 300 Hz to 600 Hz')
    assert.true((await tab.evaluate(label)).startsWith(
      'Listens from 300 Hz to 600 Hz'))
  })
})

test('what is followed is heard while its pill is held, or until it is pressed again', async (assert) => {
  const press = (tab, type, point, buttons = 1) =>
    tab.send('Input.dispatchMouseEvent', {
      type, ...point, button: 'left', buttons, clickCount: 1
    })
  const middle = (sel) => `(() => {
    const box = document.querySelector('${sel}').getBoundingClientRect()
    return { x: box.left + box.width / 2, y: box.top + box.height / 2 }
  })()`
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
  const heard = async (tab) => (await posted(tab))
    .filter((m) => m.id === 73 && m.type === 'set').map((m) => m.value)
  await onGallery('tone', [['click', '.kit-follow-open']], async (tab) => {
    const sheet = await tab.evaluate(middle('.kit-panel-bar .kit-hear'))
    // A press and a quick release leaves it on.
    await press(tab, 'mouseMoved', sheet, 0)
    await press(tab, 'mousePressed', sheet)
    assert.deepEqual(await heard(tab), [1])
    await press(tab, 'mouseReleased', sheet, 0)
    assert.deepEqual(await heard(tab), [1])
    // The pill among the listen pills on the glass is the same
    // switch, and the rest of them stand back while it is on.
    assert.is(await attr(tab, '.kit-listen .kit-hear', 'aria-pressed'), 'true')
    assert.true(await has(tab, '.kit-listen[data-followed]'))
    assert.true(await has(tab, '.kit-follow[data-set]'))
    // Pressed again it is off.
    await press(tab, 'mousePressed', sheet)
    await press(tab, 'mouseReleased', sheet, 0)
    assert.deepEqual(await heard(tab), [1, 0])
    // Held, it is on for as long as it is held and no longer.
    await press(tab, 'mousePressed', sheet)
    assert.deepEqual(await heard(tab), [1, 0, 1])
    await wait(450)
    await press(tab, 'mouseReleased', sheet, 0)
    assert.deepEqual(await heard(tab), [1, 0, 1, 0])
    assert.false(await has(tab, '.kit-listen[data-followed]'))
  })
})

test('the Sidechain sheet fits as it sits, and given the whole window shows its edges as numbers', async (assert) => {
  const shown = (sel) => `(() => {
    const el = document.querySelector('${sel}')
    return Boolean(el && el.getBoundingClientRect().height)
  })()`
  await onGallery('tone', [['click', '.kit-follow-open']], async (tab) => {
    // As it sits: not laid over the editor, nothing cut, the strip
    // there and the numbers not.
    assert.false(await has(tab, '.kit-sheet[data-wide]'))
    assert.deepEqual(await tab.evaluate(crowded), [])
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.true(await tab.evaluate(shown('.kit-follow-strip canvas')))
    assert.false(await tab.evaluate(shown(`.kit-follow-sheet ${key('key_from')}`)))
    await STEPS.widen(tab)
    assert.true(await has(tab, '.kit-sheet[data-wide]'))
    assert.true(await tab.evaluate(shown(`.kit-follow-sheet ${key('key_from')}`)))
    assert.true(await tab.evaluate(shown(`.kit-follow-sheet ${key('key_to')}`)))
    assert.deepEqual(await tab.evaluate(spills), [])
    // Every name is read whole: none is wider than its own place.
    assert.deepEqual(await tab.evaluate(`
      [...document.querySelectorAll('.kit-follow-more .kit-title')]
        .filter((el) => {
          const words = document.createRange()
          words.selectNodeContents(el)
          const place = el.closest('.kit-value-of, .kit-control')
            .getBoundingClientRect()
          return words.getBoundingClientRect().right > place.right + 1
        }).map((el) => el.textContent)`), [])
  })
})

test('the foot\'s first words fit their two lines before anything is pointed at', async (assert) => {
  // The tone page's foot is the fullest: a switch and two windows.
  await onGallery('tone', [], async (tab) => {
    // Once the typeface has come and the page has had a frame to
    // fit its words in it, which it does unasked.
    await tab.evaluate(`document.fonts.ready.then(() =>
      new Promise((r) => requestAnimationFrame(() =>
        requestAnimationFrame(() => r(true)))))`)
    const [full, box, said] = await tab.evaluate(`(() => {
      const el = document.querySelector('.kit-hint')
      return [el.scrollHeight, el.clientHeight,
        el.textContent + ' at ' + el.style.fontSize +
        ' in ' + el.clientWidth]
    })()`)
    if (full > box + 1) throw new Error(`${full} in ${box}: ${said}`)
    assert.true(full <= box + 1)
  })
})

test('a foot too crowded for its first words says them in fewer, whole', async (assert) => {
  await onGallery('tone', [], async (tab) => {
    const read = `(() => {
      const el = document.querySelector('.kit-hint')
      return [el.textContent, el.scrollHeight, el.clientHeight]
    })()`
    // Three ways into windows and a narrow sheet: no room for it all.
    await tab.evaluate(`(() => {
      const el = document.querySelector('.kit-hint')
      el.style.flex = '0 0 235px'
      window.dispatchEvent(new Event('resize'))
      return true
    })()`)
    const [said, full, box] = await tab.evaluate(read)
    assert.is(said,
      'Drag a number to change it. Shift for fine. Double-click to type one.')
    assert.true(full <= box + 1, `${full} in ${box}`)
    // Given the room back, it says the whole of it again.
    await tab.evaluate(`(() => {
      const el = document.querySelector('.kit-hint')
      el.style.flex = ''
      window.dispatchEvent(new Event('resize'))
      return true
    })()`)
    const [again] = await tab.evaluate(read)
    assert.true(again.endsWith('or its line for the default.'))
  })
})

test('a character sets the whole window in one step, and is named while it holds', async (assert) => {
  const said = (tab) => text(tab, '.kit-character')
  const pick = async (tab, name) => {
    await click(tab, '.kit-character')
    await click(tab, { sel: '.kit-pop button', text: name })
  }
  await onGallery('tone', [['click', '.kit-open-tube']], async (tab) => {
    assert.is(await said(tab), 'Character')
    await pick(tab, 'Starved plate')

    assert.is(await said(tab), 'Starved plate')
    assert.is(await text(tab, `${key('tube_bias')} .kit-value`), '-60 %')
    assert.is(await text(tab,
      `${key('tube_stage')} [aria-pressed="true"]`), 'Triode')
    // What a character does not name goes to its rest.
    assert.is(await text(tab, `${key('tube_glow')} .kit-value`), '0 %')
    // Nothing outside the window moves.
    await click(tab, '.kit-done')
    assert.is(await text(tab, `${key('drive')} .kit-value`), '12.0 dB')
    await click(tab, '.kit-open-tube')

    // Refined from there it is no longer that character.
    await STEPS.dblclick(tab, [`${key('tube_sag')} .kit-value`])
    await STEPS.type(tab, ['10', 'Enter'])
    assert.is(await said(tab), 'Character')
    // And one undo is the whole character.
    await click(tab, '.kit-undo')
    assert.is(await said(tab), 'Starved plate')
    await click(tab, '.kit-undo')
    assert.is(await text(tab, `${key('tube_bias')} .kit-value`), '0 %')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('the transformer window names the kinds of iron it stands for', async (assert) => {
  await onGallery('tone', [['click', '.kit-open-transformer']], async (tab) => {
    await click(tab, '.kit-character')
    const names = await tab.evaluate(
      '[...document.querySelectorAll(".kit-pop button")].map((b) => b.textContent)')
    assert.deepEqual(names, [
      'Mic output, T14 kind', 'Ouncer, O-12 kind',
      'Gapped output, LO1166 kind', 'Clean nickel input', 'Big steel output'
    ])
    await click(tab, { sel: '.kit-pop button', text: 'Gapped output, LO1166 kind' })
    assert.is(await text(tab, `${key('iron_grip')} .kit-value`), '60 %')
    assert.is(await text(tab, `${key('iron_size')} .kit-value`), '30 Hz')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

const LINKS = {
  type: 'links',
  me: '9',
  groups: { 0: '700' },
  peers: [
    { uid: '1', name: 'Undertow', keys: { drive: '700', bypass: '0' } },
    { uid: '2', name: 'Undertow', keys: { drive: '0', bypass: '0' } },
    { uid: '3', name: 'Aftersound', keys: { bypass: '0', mix: '0' } }
  ]
}

test('instances are told apart, and each stands somewhere to a setting', (assert) => {
  const links = reduce(EMPTY, LINKS).links
  const [drive, bypass] = [{ id: 0, key: 'drive' }, { id: 5, key: 'bypass' }]

  assert.is(EMPTY.links, null)
  assert.deepEqual(linkNames(links.peers).map((peer) => peer.label),
    ['Undertow 1', 'Undertow 2', 'Aftersound'])
  const stands = (rows) => links.peers.map((peer) =>
    linkState(links, rows, peer).state)
  // Linked, not linked, and without the setting at all.
  assert.deepEqual(stands([drive]), ['all', 'off', 'none'])
  // Of two settings, one linked is some; a peer with either can link.
  assert.deepEqual(stands([drive, bypass]), ['some', 'off', 'off'])
  assert.deepEqual(linkedTo(links, [drive]).map((peer) => peer.uid), ['1'])
  assert.deepEqual(linkedTo(links, [bypass]), [])
  assert.deepEqual(linkedTo(null, [drive]), [])

  // Where the host names tracks, the track is what tells them apart,
  // and a number only what the track leaves alike.
  const tracked = [
    { name: 'Undertow', track: 'Drum Bus' },
    { name: 'Undertow', track: 'Bass' },
    { name: 'Undertow', track: 'Bass' },
    { name: 'Aftersound', track: '' },
    { name: 'Undertow' }
  ]
  assert.deepEqual(linkNames(tracked).map((peer) => peer.label), [
    'Drum Bus, Undertow', 'Bass, Undertow 1', 'Bass, Undertow 2',
    'Aftersound', 'Undertow'
  ])
})

test('every instance is in the order of the host\'s tracks, and found by any word', (assert) => {
  const peers = [
    { uid: '1', name: 'Undertow', track: 'Bass', order: 3 },
    { uid: '2', name: 'Kit Limiter' },
    { uid: '3', name: 'Undertow', track: 'Drum Bus', order: 0 },
    { uid: '4', name: 'Aftersound', track: 'Bass', order: 3 }
  ]
  const uids = (typed) => othersIn(peers, typed).map(({ uid }) => uid).join('')
  // Those the host says nothing of come last.
  assert.is(uids(), '3412')
  assert.is(uids('undertow'), '31')
  assert.is(uids('  bass UNDER '), '1')
  assert.is(uids('nothing'), '')

  const rows = [
    { key: 'kind', kind: 'list', group: '' },
    { key: 'drive', kind: 'range', group: 'Tone' },
    { key: 'mix', kind: 'range', group: 'Mix' },
    { key: 'bypass', kind: 'list', group: '' }
  ]
  const main = (own) => mainOf({ rows, own }).map(({ row }) => row.key)
  // Its own numbers, or the kit's where it has none of its own.
  assert.deepEqual(main(2), ['drive'])
  assert.deepEqual(main(1), ['drive', 'mix'])
  assert.deepEqual(groupsOf({ rows, own: 2 }, 'Undertow'), [
    { title: 'Undertow', ats: [0, 1] },
    { title: 'Mix', ats: [2] },
    { title: 'Others', ats: [3] }
  ])
})

test('every other instance is seen and set from one', async (assert) => {
  const row = (uid, rest = '') => `[data-uid="${uid}"] ${rest}`
  const names = `[...document.querySelectorAll('.kit-other-name b')]
    .map((el) => el.textContent)`
  const last = async (tab, type) =>
    (await posted(tab)).filter((msg) => msg.type === type).at(-1)
  await onGallery('tone', [['tell', OTHERS.links]], async (tab) => {
    await click(tab, '.kit-tool.kit-others')
    // It asks to be told of them, and says what it has.
    assert.deepEqual(await last(tab, 'watch'), { type: 'watch', have: [] })
    assert.deepEqual(await tab.evaluate(names),
      ['Drum Bus', 'Bass', 'Keys', 'Kit Limiter'])
    assert.is(await text(tab, row(2, '.kit-other-none')), 'Asking it')
    await STEPS.tell(tab, [OTHERS.told])
    assert.is(await text(tab, row(1, '[data-key="drive"] output')), '12.0 dB')
    assert.true(await has(tab, `${row(2).trim()}[data-bypassed]`))
    // The first is chosen, and all it has is in the sheet, by group.
    assert.true(await has(tab, `${row(2).trim()}[data-chosen="true"]`))
    await click(tab, row(1, '.kit-other-name'))
    assert.is(await text(tab, '.kit-others-all [data-key="tone"] output'), '-30 %')
    await click(tab, { sel: '.kit-others-all [role="tab"]', text: 'Mix' })
    assert.is(await text(tab, '.kit-others-all [data-key="mix"] output'), '100 %')

    // The way in is in Settings too, where a header has no room for it,
    // and in the list a setting is linked from.
    await click(tab, '.kit-back')
    await click(tab, '.kit-tool.kit-settings')
    await click(tab, { sel: '.kit-drawer [role="tab"]', text: 'Instances' })
    await click(tab, { sel: '.kit-drawer .kit-option', text: 'Open' })
    assert.true(await has(tab, '.kit-others'))
    await click(tab, '.kit-back')
    await STEPS.menu(tab, [`${key('drive')} .kit-scrub`])
    await click(tab, {
      sel: '.kit-pop button', text: 'Link Drive with other instances'
    })
    await click(tab, '.kit-see-others')
    await STEPS.tell(tab, [OTHERS.told])

    // Moved here, that one is told, and it stands there in both places.
    await STEPS.focus(tab, [row(1, '[data-key="drive"]')])
    await STEPS.key(tab, ['Delete'])
    assert.deepEqual(await last(tab, 'put'),
      { type: 'put', peer: '1', key: 'drive', value: 0 })
    assert.is(await text(tab, row(1, '[data-key="drive"] output')), '0.0 dB')
    await click(tab, row(1, '.kit-other-power'))
    assert.deepEqual(await last(tab, 'put'),
      { type: 'put', peer: '1', key: 'bypass', value: 1 })
    assert.true(await has(tab, `${row(1).trim()}[data-bypassed]`))
    // And what it is moved to there is shown here.
    await tab.evaluate('new Promise((done) => setTimeout(done, 600))')
    await STEPS.tell(tab, [{
      type: 'others',
      list: [{ uid: '1', values: [0.75, 0.35, 0.8, 1, 0.5, 0] }]
    }])
    assert.is(await text(tab, row(1, '[data-key="drive"] output')), '18.0 dB')
    assert.false(await has(tab, `${row(1).trim()}[data-bypassed]`))
    // Both moves are steps back from here, once it is all put away too.
    await click(tab, '.kit-back')
    assert.is((await last(tab, 'unwatch')).type, 'unwatch')
    await click(tab, '.kit-undo')
    assert.deepEqual(await last(tab, 'put'),
      { type: 'put', peer: '1', key: 'bypass', value: 0 })
    await click(tab, '.kit-undo')
    assert.deepEqual(await last(tab, 'put'),
      { type: 'put', peer: '1', key: 'drive', value: 0.5 })
    assert.deepEqual(tab.errors, [])
  })
})

test('one is pinned, or a run of them, or it alone', (assert) => {
  const shown = ['Drums', 'Bass', 'Keys', 'Voice']
  const cases = [
    [[], 'Bass', {}, ['Bass']],
    [['Bass'], 'Bass', {}, []],
    [['Drums'], 'Keys', { range: true, from: 'Drums' }, ['Drums', 'Bass', 'Keys']],
    [['Voice'], 'Bass', { range: true, from: 'Voice' }, ['Voice', 'Bass', 'Keys']],
    // With none pressed before it, Shift is a plain press.
    [[], 'Keys', { range: true, from: null }, ['Keys']],
    [['Drums', 'Bass'], 'Keys', { alone: true }, ['Keys']],
    [['Keys'], 'Keys', { alone: true }, []]
  ]
  cases.forEach(([pins, label, how, want]) =>
    assert.deepEqual(pinned(pins, shown, label, how), want))
})

test('what was kept of the pins is read, and what is not that is nothing', (assert) => {
  const none = { pins: [], only: false, sets: {} }
  ;[null, '', 'x', 'null', '[]', '{"pins":3,"sets":null}'].forEach((text) =>
    assert.deepEqual(pinsFrom(text), none))
  assert.deepEqual(
    pinsFrom('{"pins":["A","A",3],"only":true,"sets":{"Drums":["Kick",null]}}'),
    { pins: ['A'], only: true, sets: { Drums: ['Kick'] } })
})

test('the curve of another\'s equaliser is of the bands it has on', (assert) => {
  const band = (name, stands) => Object.fromEntries(
    ['on', 'shape', 'hz', 'gain', 'q', 'slope']
      .map((field, i) => [`${name}_${field}`, stands[i]]))
  const has = {
    ...band('eq1', [1, 0, 1000, 6, 1, 12]),
    ...band('eq2', [0, 0, 100, 9, 1, 12]),
    ...band('eq3', [1, 0, 99, 9, 1, 12]),
    eq3_bypass: 1,
    ...band('post1', [1, 3, 40, 0, 0.71, 24])
  }
  const bands = bandsIn((key) => has[key] ?? null)
  assert.deepEqual(bands.map(({ hz, slope }) => [hz, slope]),
    [[1000, 12], [40, 24]])
  assert.true(Math.abs(eqCurve(bands, 1000) - 6) < 0.1)
  assert.deepEqual(bandsIn(() => null), [])
  assert.is(Math.round(glanceHz(16)), 1008)
})

test('how each instance sounds is drawn in its row, with its equaliser over it', async (assert) => {
  const drawn = (uid) => `(() => {
    const canvas = document.querySelector('[data-uid="${uid}"] .kit-glance canvas')
    const { data } = canvas.getContext('2d')
      .getImageData(0, 0, canvas.width, canvas.height)
    return data.reduce((all, v, i) => all + (i % 4 === 3 ? v : 0), 0)
  })()`
  await onGallery('tone', [['tell', HEARD.links]], async (tab) => {
    await click(tab, '.kit-tool.kit-others')
    await STEPS.tell(tab, [HEARD.told])
    const frame = 'new Promise((done) => setTimeout(done, 60))'
    await tab.evaluate(frame)
    assert.true(await has(tab, '[data-uid="5"] .kit-glance[data-curve]'))
    assert.false(await has(tab, '[data-uid="1"] .kit-glance[data-curve]'))
    const loud = await tab.evaluate(drawn(1))
    await STEPS.tell(tab, [{
      type: 'others',
      list: [{ uid: '1', heard: [Array(30).fill(-96), Array(30).fill(-96)] }]
    }])
    assert.true(await tab.evaluate(drawn(1)) < loud / 4)
    // The host's colour for the track is beside its name, if it said.
    assert.is(await tab.evaluate(`getComputedStyle(document.querySelector(
      '[data-uid="1"] .kit-other-colour')).backgroundColor`), 'rgb(79, 143, 216)')
    assert.false(await has(tab, '[data-uid="3"] .kit-other-colour'))
    assert.deepEqual(tab.errors, [])
  })
})

test('a narrow window has room for the name of every number in a row', async (assert) => {
  const named = `[...document.querySelectorAll('.kit-small')]
    .filter((el) => el.getClientRects().length)
    .map((el) => el.querySelector('.kit-title').clientWidth)`
  for (const [size, each] of [[[615, 480], 2], [undefined, 4]]) {
    await onGallery('tone', [['tell', HEARD.links]], async (tab) => {
      await click(tab, '.kit-tool.kit-others')
      await STEPS.tell(tab, [HEARD.told])
      const widths = await tab.evaluate(named)
      assert.true(widths.length <= 4 * each && widths.length > 2 * each)
      assert.true(Math.min(...widths) > 14)
    }, size)
  }
})

test('those that are pinned are shown alone, and a set of them is kept', async (assert) => {
  const names = `[...document.querySelectorAll('.kit-other-name b')]
    .map((el) => el.textContent).join(' ')`
  const pin = (uid) => `[data-uid="${uid}"] .kit-other-pin`
  const inPop = (text) => ({ sel: '.kit-pop button', text })
  await onGallery('tone', [['tell', HEARD.links]], async (tab) => {
    await click(tab, '.kit-tool.kit-others')
    await STEPS.tell(tab, [HEARD.told])
    await click(tab, '.kit-pins-only')
    assert.is(await text(tab, '.kit-others > .kit-other-none'),
      'None that is open is pinned: the pin is at the end of each row')
    await click(tab, '.kit-pins-only')
    await click(tab, pin(1))
    assert.true(await has(tab, `${pin(1)}[aria-pressed="true"]`))
    // The two that share a colour, from the menu of either.
    await STEPS.menu(tab, [pin(5)])
    await click(tab, inPop('Pin all of its colour'))
    await click(tab, '.kit-pins-only')
    assert.is(await tab.evaluate(names), 'Drum Bus Bass Voice')
    assert.is(await text(tab, '.kit-others-count'), '3 of 4')

    await click(tab, '.kit-pins-sets')
    await click(tab, inPop('Keep these as a set'))
    await letters(tab, 'Mi')
    // One more opens while it is being named.
    const { peers } = HEARD.links
    await STEPS.tell(tab, [{
      ...HEARD.links, peers: [...peers, { ...peers[0], uid: 99, track: 'New' }]
    }])
    await letters(tab, 'ne')
    await STEPS.key(tab, ['Enter'])
    await STEPS.tell(tab, [HEARD.links])
    await click(tab, '.kit-pins-sets')
    await click(tab, inPop('Unpin all'))
    assert.is(await tab.evaluate(names), 'Drum Bus Bass Voice Keys')

    // It is there the next time, for whichever plugin looks.
    await click(tab, '.kit-back')
    await click(tab, '.kit-tool.kit-others')
    await STEPS.tell(tab, [HEARD.told])
    await click(tab, '.kit-pins-sets')
    await click(tab, inPop('Mine'))
    assert.is(await tab.evaluate(names), 'Drum Bus Bass Voice')
    await click(tab, '.kit-pins-sets')
    await click(tab, inPop('Let Mine go'))
    assert.is(await tab.evaluate(
      'JSON.stringify(JSON.parse(localStorage.getItem("kit-pins")).sets)'), '{}')
    assert.deepEqual(tab.errors, [])
  })
})

test('one that goes leaves the list, and nothing moves under a hand', async (assert) => {
  await onGallery('tone', [['tell', OTHERS.links]], async (tab) => {
    await click(tab, '.kit-tool.kit-others')
    await STEPS.tell(tab, [OTHERS.told])
    await tab.evaluate('document.querySelector(\'[data-uid="1"]\').held = true')
    const held = 'document.querySelector(\'[data-uid="1"]\')?.held ?? null'
    // Values and levels alone make no row again.
    await STEPS.tell(tab, [{
      type: 'others', list: [{ uid: '1', levels: [0.9] }]
    }])
    assert.is(await tab.evaluate(held), true)
    const gone = structuredClone(OTHERS.links)
    gone.peers = gone.peers.filter(({ uid }) => uid !== '2')
    await STEPS.tell(tab, [gone])
    assert.false(await has(tab, '[data-uid="2"]'))
    assert.is(await text(tab, '.kit-others-count'), '3 open')
    await tab.evaluate(`(() => {
      const field = document.querySelector('.kit-task-extra .kit-find')
      field.value = 'limiter'
      field.dispatchEvent(new Event('input'))
    })()`)
    assert.is(await text(tab, '.kit-others-count'), '1 of 3')
    await STEPS.tell(tab, [{ ...gone, peers: [] }])
    assert.is(await text(tab, '.kit-others > .kit-other-none'),
      'No other DAP instance is open')
    assert.deepEqual(tab.errors, [])
  })
})

test('a sender goes by what it is called, and how it stands is said', (assert) => {
  const { sends } = reduce(EMPTY, SENDS)
  assert.is(EMPTY.sends, null)
  assert.deepEqual(linkNames(sends.offered).map(({ label }) => label),
    ['The kick', 'Snare, Kit Send', 'Bass, Kit Iron'])
  ;[
    [{ stands: 'unset' }, '', 'Choose what it takes'],
    [{ stands: 'away' }, 'The kick', 'The kick is not here, so it hears silence'],
    [{ stands: 'away' }, '', 'Waiting for it to send'],
    [{ stands: 'quiet' }, 'The kick', 'Nothing is coming from The kick'],
    [{ stands: 'apart' }, 'The kick', 'The kick is at a sample rate too far from this one'],
    [{ stands: 'taking', late: 0 }, 'The kick', 'On time'],
    [{ stands: 'taking', late: 1.3 }, 'The kick', '1.3 ms late']
  ].forEach(([taken, label, said]) =>
    assert.is(takenSays(taken, label), said))
})

// What the page has asked of the host since it was last looked at.
const POSTS = `window.posted.splice(0)
  .filter(({ type }) => ['call', 'takes', 'set'].includes(type))`
const visible = (tab, sel) => tab.evaluate(
  `Boolean(document.querySelector(${JSON.stringify(sel)})?.offsetParent)`
)

test('a plugin is set to send from its header, and named there', async (assert) => {
  await onGallery('tone', [], async (tab) => {
    await tab.evaluate(`window.kit.receive(${JSON.stringify(SENDS)}) ?? true`)
    assert.is(await attr(tab, '.kit-send', 'aria-pressed'), 'false')
    await click(tab, '.kit-send')
    assert.is(await tab.evaluate(panelOpen), 'send')
    assert.is(await text(tab, '.kit-send-said'), 'Not sending')
    await click(tab, '.kit-send-on')
    assert.is(await attr(tab, '.kit-send', 'aria-pressed'), 'true')
    assert.is(await text(tab, '.kit-send-said'),
      'Taken by Bass, Undertow; Keys, Stillroom')
    // Unnamed it goes by its track and plugin, as a link does.
    assert.is(await attr(tab, '.kit-send-name', 'placeholder'),
      'Drum Bus, Gallery')
    assert.deepEqual(await tab.evaluate(spills), [])
    await tab.evaluate(POSTS)
    await tab.evaluate(`(() => {
      const field = document.querySelector('.kit-send-name')
      field.focus()
      field.value = ' The drums '
      field.blur()
      return true
    })()`)
    // The name, and then something the host sees, so that the project
    // is known to have changed.
    const [call, set] = await tab.evaluate(POSTS)
    assert.deepEqual(call, { type: 'call', name: 'The drums' })
    assert.deepEqual([set.type, set.id, set.value], ['set', 900, 1])
  })
})

test('the send has a mix by band of its own, and the Mix keeps its', async (assert) => {
  await onGallery('tone', [], async (tab) => {
    const at = (key) => tab.evaluate(`(() => {
      const { params, values } = window.kit.store.get()
      return values[params.findIndex((p) => p.key === '${key}')]
    })()`)
    await click(tab, '.kit-send')
    await tab.evaluate(`document.querySelector('.kit-send-mix .kit-band')
      .dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' })) ?? true`)
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-send-mix .kit-band").length'), 2)
    assert.is(await at('send_bands'), 0.2)
    assert.is(await at('bands'), 0)
    assert.true((await text(tab, '.kit-send-mix .kit-bands-late')).includes('ms'))
  })
})

test('the sidechain is its input, the host\'s, or one a plugin sends', async (assert) => {
  const chosen = `[...document.querySelectorAll('.kit-follow-of .kit-option')]
    .filter((el) => el.getAttribute('aria-pressed') === 'true')
    .map((el) => el.textContent)[0]`
  const pick = (name) => ({ sel: '.kit-follow-of .kit-option', text: name })
  await onGallery('tone', [], async (tab) => {
    await tab.evaluate(`window.kit.receive(${JSON.stringify(SENDS)}) ?? true`)
    await click(tab, '.kit-follow-open')
    assert.is(await tab.evaluate(chosen), 'Input')
    await click(tab, pick('Sidechain'))
    assert.is(await tab.evaluate(chosen), 'Sidechain')
    assert.false(await visible(tab, '.kit-sender-pick'))
    // With nobody chosen yet, Sent opens the list of who there is.
    await tab.evaluate(POSTS)
    await click(tab, pick('Sent'))
    assert.is(await tab.evaluate(chosen), 'Sent')
    assert.deepEqual(await tab.evaluate(
      '[...document.querySelectorAll(".kit-pop button span")].map((b) => b.textContent)'
    ), ['The kick', 'Snare, Kit Send', 'Bass, Kit Iron',
      'A pulse at the tempo', 'Notes played to it', 'How loud it is taken',
      'Wait for it in a render', 'Always wait for it'])
    await click(tab, { sel: '.kit-pop button', text: 'The kick' })
    const takes = (await tab.evaluate(POSTS)).filter((m) => m.type === 'takes')
    assert.deepEqual(takes, [{ type: 'takes', input: 0, peer: '11' }])
    await tab.evaluate(`window.kit.receive(${JSON.stringify(TAKEN)}) ?? true`)
    assert.is(await text(tab, '.kit-sender-pick'), 'The kick')
    assert.is(await text(tab, '.kit-follow-said'), '1.3 ms late')
    assert.deepEqual(await tab.evaluate(spills), [])
    await click(tab, pick('Input'))
    assert.false(await visible(tab, '.kit-sender-pick'))
  })
})

test('what is sent is waited for in a render, always or never, from its list', async (assert) => {
  const steps = [['tell', TAKEN], ['set', 'key', 1], ['set', 'key_sent', 1],
    ['click', '.kit-follow-open']]
  const waits = `(() => {
    const { params, values } = window.kit.store.get()
    return 2 * values[params.findIndex((p) => p.key === 'key_wait')]
  })()`
  await onGallery('tone', steps, async (tab) => {
    const press = async (name) => {
      await click(tab, '.kit-sender-pick')
      await click(tab, { sel: '.kit-pop button', text: name })
      return tab.evaluate(waits)
    }
    assert.is(await press('Wait for it in a render'), 1)
    assert.is(await press('Always wait for it'), 2)
    assert.is(await press('Always wait for it'), 0)
    // It is no part of a sound, so no preset moves it.
    await press('Always wait for it')
    await click(tab, '.kit-follow-open')
    await click(tab, '.kit-preset')
    await click(tab, { sel: '.kit-preset-pick', text: 'Init' })
    assert.is(await tab.evaluate(waits), 2)
  })
})

test('a sidechain can be a pulse at the tempo or the notes it is played', async (assert) => {
  const steps = [['tell', SENDS], ['click', '.kit-follow-open']]
  await onGallery('tone', steps, async (tab) => {
    const names = () => tab.evaluate(
      '[...document.querySelectorAll(".kit-pop button span")].map((b) => b.textContent)')
    const took = async () => (await tab.evaluate(POSTS))
      .filter((m) => m.type === 'takes').at(-1)?.peer
    const row = (text) => ({ sel: '.kit-pop button', text })
    const taken = (id, called, stands) => tab.evaluate(
      `window.kit.receive(${JSON.stringify({
        ...SENDS,
        taken: [{ ...SENDS.taken[0], uid: id, id, called, stands, made: true }]
      })}) ?? true`)
    await tab.evaluate(POSTS)
    await click(tab, { sel: '.kit-follow-of .kit-option', text: 'Sent' })
    await click(tab, row('A pulse at the tempo'))
    assert.deepEqual((await names()).slice(-3), ['1/8T', '1/16', '1/16T'])
    assert.deepEqual(await tab.evaluate(spills), [])
    await click(tab, row('1/8D'))
    assert.is(await took(), '33')
    await taken('33', 'Pulse, 1/8D', 'quiet')
    assert.is(await text(tab, '.kit-sender-pick'), 'Pulse, 1/8D')
    assert.is(await text(tab, '.kit-follow-said'),
      'It beats while the song plays')
    // A length keeps how far apart they are.
    await click(tab, '.kit-sender-pick')
    // There is nothing to wait for in what is made here.
    assert.false((await names()).includes('Always wait for it'))
    await click(tab, row('How long each pulse is'))
    assert.is((await names()).length, 9)
    await click(tab, row('90%'))
    assert.is(await took(), '110')
    await click(tab, '.kit-sender-pick')
    await click(tab, row('Notes played to it'))
    assert.is(await took(), '1')
    await taken('1', 'Notes played to it', 'taking')
    assert.is(await text(tab, '.kit-follow-said'),
      'Made here, with nothing routed')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('how loud a sidechain is taken is set beside where it comes from', async (assert) => {
  const steps = [['tell', TAKEN], ['set', 'key', 1], ['set', 'key_sent', 1],
    ['click', '.kit-follow-open']]
  await onGallery('tone', steps, async (tab) => {
    await click(tab, '.kit-sender-pick')
    await click(tab, { sel: '.kit-pop button', text: 'How loud it is taken' })
    assert.true(await visible(tab, '.kit-key-level'))
    assert.deepEqual(await tab.evaluate(spills), [])
    await tab.evaluate(`document.querySelector('.kit-key-level [role="slider"]')
      .dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp', bubbles: true })) ?? true`)
    assert.true(await tab.evaluate(`(() => {
      const { params, values } = window.kit.store.get()
      return values[params.findIndex((p) => p.key === 'key_taken')] > 0.5
    })()`))
    // In the sheet itself where it has the whole window, and only while
    // there is a sidechain.
    await tab.evaluate('document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })) ?? true')
    await click(tab, '.kit-sheet .kit-widen')
    const levels = () => tab.evaluate(`[...document.querySelectorAll(
      '.kit-follow-more [role="slider"]')].filter((el) => el.offsetWidth).length`)
    assert.is(await levels(), 3)
    await click(tab, { sel: '.kit-follow-of .kit-option', text: 'Input' })
    assert.is(await levels(), 2)
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('who is taken from and what a sender is called are steps to undo', async (assert) => {
  const steps = [['tell', TAKEN], ['set', 'key', 1], ['set', 'key_sent', 1],
    ['click', '.kit-follow-open']]
  await onGallery('tone', steps, async (tab) => {
    await tab.evaluate(POSTS)
    const last = async (type) => (await tab.evaluate(POSTS))
      .filter((m) => m.type === type).at(-1)
    await click(tab, '.kit-sender-pick')
    await click(tab, { sel: '.kit-pop button', text: 'Snare, Kit Send' })
    assert.is((await last('takes')).peer, '12')
    await tab.evaluate('window.kit.session.undo() ?? true')
    assert.is((await last('takes')).peer, '11')
    await tab.evaluate('window.kit.session.redo() ?? true')
    assert.is((await last('takes')).peer, '12')
    await tab.evaluate('window.kit.session.undo() ?? true')

    await click(tab, '.kit-send')
    const name = await tab.evaluate(`(() => {
      const field = document.querySelector('.kit-send-name')
      field.focus()
      field.value = 'The bass'
      field.blur()
      return window.kit.store.get().sends.called
    })()`)
    assert.is(name, 'The bass')
    assert.is((await last('call')).name, 'The bass')
    await tab.evaluate('window.kit.session.undo() ?? true')
    assert.is((await last('call')).name, '')
  })
})

test('a foot with too much in it cuts the sender short and keeps every pill on the sheet', async (assert) => {
  const { page, steps, size } = SCENES.find((s) => s.name === 'eq-level')
  await onGallery(page, steps, async (tab) => {
    const over = await tab.evaluate(`(() => {
      const sheet = document.querySelector('.kit-sheet').getBoundingClientRect()
      const pills = [...document.querySelectorAll('.kit-foot button')]
        .map((el) => [el.textContent, el.getBoundingClientRect()])
        .filter(([, box]) => box.width)
        .sort(([, a], [, b]) => a.left - b.left)
      return pills.filter(([, box], i) => box.right > sheet.right ||
        box.right > (pills[i + 1]?.[1].left ?? Infinity) + 1)
        .map(([name]) => name)
    })()`)
    assert.deepEqual(over, [])
  }, size)
})

test('a preset leaves what is sent and taken as it was', async (assert) => {
  await onGallery('tone', [], async (tab) => {
    await click(tab, '.kit-send')
    await click(tab, '.kit-send-on')
    const [on, changed] = await tab.evaluate(`(() => {
      const { store, session } = window.kit
      const { params, values } = store.get()
      return [values[params.findIndex((p) => p.key === 'send')], session.canUndo]
    })()`)
    assert.deepEqual([on, changed], [1, true])
    await click(tab, '.kit-preset')
    await click(tab, { sel: '.kit-preset-pick', text: 'Init' })
    assert.is(await attr(tab, '.kit-send', 'aria-pressed'), 'true')
  })
})

test('any control links to other instances from its menu, and says while it is', async (assert) => {
  const item = { sel: '.kit-pop button', text: 'Link Drive with other instances' }
  const boxes = `[...document.querySelectorAll('.kit-peer')].map((el) =>
    [el.textContent, el.getAttribute('aria-checked'), el.disabled])`
  const items = `[...document.querySelectorAll('.kit-pop button')]
    .map((el) => el.querySelector('span').textContent)`
  const drive = `${key('drive')} .kit-scrub`
  await onGallery('tone', [['menu', drive]], async (tab) => {
    // A host that has said nothing of linking is not offered it.
    assert.false((await tab.evaluate(items)).some((name) => /Link/.test(name)))
    await STEPS.key(tab, ['Escape'])
    assert.false(await has(tab, `${key('drive')}[data-linked]`))

    await STEPS.tell(tab, [LINKS])
    assert.true(await has(tab, `${key('drive')}[data-linked]`))
    assert.false(await has(tab, `${key('mix')}[data-linked]`))
    await STEPS.menu(tab, [drive])
    await click(tab, item)

    // Every instance is listed; one without the setting is dimmed.
    assert.is(await text(tab, '.kit-panel-title'), 'Link Drive')
    assert.deepEqual(await tab.evaluate(boxes), [
      ['Undertow 1', 'true', false], ['Undertow 2', 'false', false],
      ['Aftersound', 'false', true]
    ])
    assert.is(await text(tab, '.kit-panel-bar .kit-about'), '1 linked')

    // Ticking one asks the host to link it; unticking, to unlink.
    await click(tab, { sel: '.kit-peer', text: 'Undertow 2' })
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'tie', id: 0, peer: '2' })
    await click(tab, { sel: '.kit-peer', text: 'Undertow 1' })
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'untie', id: 0, peer: '1' })
    // All takes every instance that has it, and no other.
    await click(tab, '.kit-link-all')
    assert.deepEqual((await posted(tab)).slice(-2), [
      { type: 'tie', id: 0, peer: '1' }, { type: 'tie', id: 0, peer: '2' }
    ])

    // The list follows the host as it answers.
    const both = structuredClone(LINKS)
    both.peers[1].keys.drive = '700'
    await STEPS.tell(tab, [both])
    assert.is(await text(tab, '.kit-panel-bar .kit-about'), '2 linked')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a link that keeps the distance is chosen where links are made, and said', async (assert) => {
  const told = structuredClone(LINKS)
  told.peers.forEach((peer, i) => { peer.keeps = i !== 1 })
  told.peers.push({ uid: '4', name: 'Undertow', keeps: true, keys: { drive: '0' } })
  const pressed = `[...document.querySelectorAll('.kit-link-ways button')]
    .map((el) => el.getAttribute('aria-pressed')).join(' ')`
  const boxes = `[...document.querySelectorAll('.kit-peer')].map((el) =>
    [el.getAttribute('aria-checked'), el.disabled].join(' '))`
  const link = async (tab, title, on) => {
    await STEPS.menu(tab, [on])
    await click(tab, {
      sel: '.kit-pop button', text: `Link ${title} with other instances`
    })
  }
  await onGallery('tone', [['tell', told]], async (tab) => {
    await link(tab, 'Drive', `${key('drive')} .kit-scrub`)
    // As it always was until the other is chosen.
    assert.is(await tab.evaluate(pressed), 'true false')
    assert.is(await text(tab, '.kit-link-ways .kit-about'),
      'What is linked stands at one value')

    // Choosing the other makes the link there is that kind, and dims
    // an instance that is from before it.
    await click(tab, { sel: '.kit-link-ways button', text: 'Same distance' })
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'tie', id: 0, peer: '1', keeps: true })
    assert.is(await tab.evaluate(pressed), 'false true')
    assert.deepEqual(await tab.evaluate(boxes),
      ['true false', 'false true', 'false true', 'false false'])
    await click(tab, { sel: '.kit-peer', text: 'Undertow 3' })
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'tie', id: 0, peer: '4', keeps: true })
    await click(tab, '.kit-link-all')
    assert.deepEqual((await posted(tab)).slice(-2).map((m) => m.peer), ['1', '4'])

    // Opened again, it shows the kind the link is.
    const kept = structuredClone(told)
    kept.groups = { 0: '4503599627370505' }
    kept.keeps = [0]
    kept.peers[0].keys.drive = '4503599627370505'
    await STEPS.tell(tab, [kept])
    await click(tab, '.kit-done')
    await link(tab, 'Drive', `${key('drive')} .kit-scrub`)
    assert.is(await tab.evaluate(pressed), 'false true')
    assert.is(await text(tab, '.kit-panel-bar .kit-about'), '1 linked')
    await click(tab, { sel: '.kit-link-ways button', text: 'Same value' })
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'tie', id: 0, peer: '1' })
    assert.deepEqual(await tab.evaluate(spills), [])

    // A choice has no distance, so it is not asked of bypass.
    await click(tab, '.kit-done')
    await link(tab, 'Bypass', '.kit-power')
    assert.false(await has(tab, '.kit-link-ways'))
  })
})

test('a linked setting moves alone from its menu, or for a drag with Alt', async (assert) => {
  const told = structuredClone(LINKS)
  told.peers.forEach((peer) => { peer.keeps = true })
  const drive = `${key('drive')} .kit-scrub`
  const item = (text) => ({ sel: '.kit-pop button', text })
  const items = `[...document.querySelectorAll('.kit-pop button span')]
    .map((el) => el.textContent)`
  const alone = async (tab) => (await posted(tab))
    .filter(({ type }) => type === 'alone')
  await onGallery('tone', [['tell', told]], async (tab) => {
    const value = () => tab.evaluate('window.kit.store.get().values[0]')
    const start = await value()
    await STEPS.menu(tab, [drive])
    await click(tab, item('Move this one alone'))
    assert.deepEqual(await alone(tab),
      [{ type: 'alone', id: 0, on: true, at: start }])
    await STEPS.tell(tab, [{ ...told, keeps: [0], alone: [0] }])
    assert.is(await tab.evaluate(
      `document.querySelector('${key('drive')}').dataset.alone`), 'true')
    // Alone already, a drag with Alt leaves it so.
    const at = await tab.evaluate(middle(drive))
    const to = { ...at, x: at.x + 20 }
    const drag = async (held) => {
      await pointer(tab, 'mousePressed', at, held)
      await pointer(tab, 'mouseMoved', to, held)
      await pointer(tab, 'mouseReleased', to, held)
    }
    const ALT = 1
    await drag(ALT)
    assert.is((await alone(tab)).length, 1)
    await STEPS.menu(tab, [drive])
    await click(tab, item('Move with the others again'))
    assert.deepEqual((await alone(tab)).at(-1),
      { type: 'alone', id: 0, on: false, at: await value() })

    // With it, the drag is told as alone from before it starts until
    // after it ends, and says where it was left.
    await STEPS.tell(tab, [{ ...told, keeps: [0] }])
    const before = await value()
    const from = (await posted(tab)).length
    await drag(ALT)
    const sent = (await posted(tab)).slice(from)
    assert.is(types(sent), 'alone begin set end alone')
    assert.is(sent[0].at, before)
    assert.is(sent.at(-1).at, await value())
    assert.false(sent.at(-1).on)
    // And a plain drag is nothing of the kind.
    await drag(0)
    assert.is((await alone(tab)).length, 4)

    // Not offered where one it is linked with could not keep its
    // distance, nor for one that is linked to nothing.
    const old = structuredClone(told)
    old.peers[0].keeps = false
    await STEPS.tell(tab, [old])
    await STEPS.menu(tab, [drive])
    assert.false((await tab.evaluate(items)).includes('Move this one alone'))
    await STEPS.key(tab, ['Escape'])
    await STEPS.tell(tab, [{ ...told, groups: {} }])
    await STEPS.menu(tab, [drive])
    assert.false((await tab.evaluate(items)).includes('Move this one alone'))
  })
})

test('bypass and a whole window link as one, and the window says who with', async (assert) => {
  const told = structuredClone(LINKS)
  told.groups = { 20: '5', 21: '5' }
  told.peers[0].keys = { tube_bias: '5', tube_grid: '5', bypass: '0' }
  await onGallery('tone', [['tell', told]], async (tab) => {
    // The power button has the menu too.
    await STEPS.menu(tab, ['.kit-power'])
    await click(tab, { sel: '.kit-pop button', text: 'Link Bypass with other instances' })
    assert.is(await text(tab, '.kit-panel-title'), 'Link Bypass')
    await click(tab, { sel: '.kit-peer', text: 'Aftersound' })
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'tie', id: 5, peer: '3' })
    await click(tab, '.kit-done')

    // A choice has the menu every setting has, less typing, and one
    // right-click is one menu.
    await STEPS.menu(tab, [`${key('listen')} .kit-option`])
    assert.deepEqual(await tab.evaluate(`[...document.querySelectorAll(
      '.kit-pop button span')].map((el) => el.textContent)`),
    ['Return to Both', 'Copy', 'Paste', 'Lock against presets',
      'Link Listen with other instances'])
    await STEPS.key(tab, ['Escape'])

    // The Tube button links every setting of the window the other
    // instance has, and is marked while any of them is linked.
    assert.true(await has(tab, '.kit-open-tube[data-linked]'))
    await STEPS.menu(tab, ['.kit-open-tube'])
    await click(tab, { sel: '.kit-pop button', text: 'Link Tube with other instances' })
    const boxes = `[...document.querySelectorAll('.kit-peer')].map((el) =>
      [el.textContent, el.getAttribute('aria-checked'), el.disabled])`
    assert.deepEqual(await tab.evaluate(boxes), [
      ['Undertow 1', 'true', false], ['Undertow 2', 'false', true],
      ['Aftersound', 'false', true]
    ])
    await click(tab, '.kit-done')

    // In the window, the link button names who, opens the same list,
    // and Done there comes back to the window.
    await click(tab, '.kit-open-tube')
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-link-open").getAttribute("aria-label")'),
    'Linked with Undertow 1')
    await click(tab, '.kit-link-open')
    assert.is(await text(tab, '.kit-panel-title'), 'Link Tube')
    await click(tab, '.kit-done')
    assert.is(await text(tab, '.kit-panel-title'), 'Tube')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a right-click with no menu of ours opens no menu of the browser\'s', async (assert) => {
  await onGallery('main', [], async (tab) => {
    const allowed = (sel) => tab.evaluate(`document.querySelector('${sel}')
      .dispatchEvent(new MouseEvent('contextmenu', {
        bubbles: true, cancelable: true
      }))`)
    // dispatchEvent answers false when the default was prevented.
    assert.false(await allowed('.kit-glass'))
    assert.false(await allowed('.kit-name'))
    assert.false(await allowed('.kit-hint'))
    assert.false(await has(tab, '.kit-pop'))
  })
})

test('the button that links a pair is a circle, whatever else is called a link', async (assert) => {
  await onGallery('pairs', [], async (tab) => {
    const [wide, high, round] = await tab.evaluate(`(() => {
      const el = document.querySelector('.kit-link')
      const box = el.getBoundingClientRect()
      return [box.width, box.height, getComputedStyle(el).borderRadius]
    })()`)
    assert.is(Math.round(wide), Math.round(high))
    assert.is(round, '50%')
  })
})

test('the DAP mark heads every editor, with the name centred under it', async (assert) => {
  await onGallery('main', [], async (tab) => {
    const [mark, name, shown, note] = await tab.evaluate(`(() => {
      const box = (sel) => document.querySelector(sel).getBoundingClientRect()
      const [m, n] = [box('.kit-mark'), box('.kit-name')]
      const style = getComputedStyle(document.querySelector('.kit-mark'))
      const said = document.querySelector('.kit-note')
      return [
        [m.width, m.height, m.bottom <= n.top + 1],
        [n.left >= m.left - 1, n.right <= m.right + 1],
        style.backgroundImage.startsWith('url("data:image/svg+xml'),
        said ? said.getBoundingClientRect().width <= 1 : true
      ]
    })()`)
    assert.deepEqual(mark.slice(0, 2).map(Math.round), [128, 36])
    assert.true(mark[2], 'the name is beneath the mark')
    assert.deepEqual(name, [true, true])
    assert.true(shown, 'the mark is drawn')
    // What the plugin says of itself is kept for reading out, not shown.
    assert.true(note)
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-mark").getAttribute("aria-label")'), 'DAP')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('every icon is drawn in the middle of its box, and sits in the middle of its button', async (assert) => {
  // The drawing of each, measured as the page draws it, stroke and
  // all: its middle is the middle of the 20 by 20 box it is drawn in.
  const drawn = `import('./kit/kit.js').then(({ icon }) => {
    const names = ${JSON.stringify(Object.keys(ICONS).filter((k) => ICONS[k]))}
    return names.map((name) => {
      const svg = icon(name)
      document.body.append(svg)
      // The svg's own box is 20 by 20 on the page: where the drawing
      // falls in it is measured as it is drawn there.
      const [out, box] = [svg, svg.firstElementChild]
        .map((el) => el.getBoundingClientRect())
      svg.remove()
      return [name, (box.left + box.right - out.left - out.right) / 2,
        (box.top + box.bottom - out.top - out.bottom) / 2]
    }).filter(([, x, y]) => Math.abs(x) > 0.3 || Math.abs(y) > 0.3)
      .map(([name, x, y]) => name + ' ' + x.toFixed(2) + ' ' + y.toFixed(2))
  })`
  // And in each button that is an icon and nothing else, the icon's
  // middle is the button's, to half a pixel.
  const sat = `[...document.querySelectorAll('button')].filter((el) =>
    el.children.length === 1 && el.firstElementChild.matches('.kit-icon') &&
    !el.textContent.trim() && el.getBoundingClientRect().width)
    .map((el) => {
      const [b, i] = [el, el.firstElementChild].map((x) => x.getBoundingClientRect())
      return [el.className, (i.left + i.right - b.left - b.right) / 2,
        (i.top + i.bottom - b.top - b.bottom) / 2]
    })
    .filter(([, x, y]) => Math.abs(x) > 0.5 || Math.abs(y) > 0.5)
    .map(([name, x, y]) => name + ' ' + x.toFixed(2) + ' ' + y.toFixed(2))`
  await onGallery('tone', [], async (tab) => {
    assert.deepEqual(await tab.evaluate(drawn), [])
    assert.deepEqual(await tab.evaluate(sat), [])
  })
  for (const page of ['main', 'levels', 'groups', 'pairs', 'lists', 'mirror']) {
    await onGallery(page, [], async (tab) => {
      assert.deepEqual(await tab.evaluate(sat), [], page)
    })
  }
})

// ---- the equaliser (design/canvas/eq)

const EQ_SIZE = [960, 640]
const onEq = (steps, fn, size = EQ_SIZE) => withGallery((site) =>
  withBrowser(async (browser) => {
    const tab = await openGallery(browser, site, {
      name: 'test', page: 'eq', size, steps
    })
    try {
      await fn(tab)
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
    } finally {
      await tab.close()
    }
  }))
const EQ_GLASS = '.kit-eq-picture'
const eqBandSaid = (tab) => text(tab, '.kit-eq-row .kit-eq-select')
const eqTitles = (tab) => tab.evaluate(
  `[...document.querySelectorAll('.kit-eq-values .kit-title')]
    .map((el) => el.firstChild.textContent)`)
const eqValue = (tab, name) => tab.evaluate(`(() => {
  const s = window.kit.store.get()
  return s.values[s.params.findIndex((p) => p.key === ${JSON.stringify(name)})]
})()`)
// Where the third band's dot is on the glass, as shares of its box:
// 2.4 kHz across, and 6 dB up of 21 either way.
const THIRD = [Math.log(120) / Math.log(1000), 1 - (0.5 + 6 / 42)]
const release = (tab) => tab.send('Input.dispatchMouseEvent', {
  type: 'mouseReleased', x: 2, y: 2, button: 'left', clickCount: 1
})

test('the equaliser shows the lowest band first, with the numbers its shape is set by', async (assert) => {
  await onEq([], async (tab) => {
    assert.is(await eqBandSaid(tab), 'Band 1 of 5')
    assert.deepEqual(await eqTitles(tab), ['Frequency', 'Slope', 'Ring', 'Shape'])
    assert.is(await text(tab, '.kit-eq-part'), 'Side')

    await click(tab, '.kit-eq-round[aria-label="The band after"]')
    assert.is(await eqBandSaid(tab), 'Band 2 of 5')
    assert.deepEqual(await eqTitles(tab), ['Frequency', 'Gain', 'Width', 'Shape'])
    assert.is(await text(tab, '.kit-eq-part'), 'Both')

    await click(tab, '.kit-eq-round[aria-label="The band before"]')
    await click(tab, '.kit-eq-round[aria-label="The band before"]')
    assert.is(await eqBandSaid(tab), 'Band 5 of 5', 'and round to the last')
    // A 12 dB an octave shelf, which has a width of its own.
    assert.deepEqual(await eqTitles(tab),
      ['Frequency', 'Gain', 'Slope', 'Width', 'Shape'])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a dot dragged moves its band\'s pitch and gain, as one step to undo', async (assert) => {
  await onEq([['pressAt', EQ_GLASS, THIRD, 0, 0]], async (tab) => {
    assert.is(await eqBandSaid(tab), 'Band 3 of 5', 'pressing a dot chooses it')
    assert.is(await tab.evaluate('window.kit.touched()'), 'eq3_hz')
    const before = [await eqValue(tab, 'eq3_hz'), await eqValue(tab, 'eq3_gain')]

    await STEPS.pressAt(tab, [EQ_GLASS, THIRD, 60, 30])
    await release(tab)
    const after = [await eqValue(tab, 'eq3_hz'), await eqValue(tab, 'eq3_gain')]
    assert.true(after[0] > before[0], 'to the right is higher')
    assert.true(after[1] < before[1], 'and down is less')
    assert.is(await tab.evaluate('window.kit.touched()'), null)

    const sent = (await posted(tab)).filter((m) => m.type !== 'set')
    const ids = await tab.evaluate(`['eq3_hz', 'eq3_gain'].map((k) =>
      window.kit.store.get().params.find((p) => p.key === k).id)`)
    assert.deepEqual(sent.slice(-2).map((m) => [m.type, m.id]),
      [['end', ids[0]], ['end', ids[1]]], 'each is let go of once')

    await tab.evaluate('window.kit.session.undo()')
    assert.deepEqual(
      [await eqValue(tab, 'eq3_hz'), await eqValue(tab, 'eq3_gain')], before,
      'one undo puts both back')
  })
})

test('a band past the top of the picture has its dot at the edge, and is dragged from where it is', async (assert) => {
  await onEq([], async (tab) => {
    await STEPS.set(tab, ['eq5_hz', 28000])
    await STEPS.set(tab, ['eq5_gain', 0])
    const before = await eqValue(tab, 'eq5_hz')
    await STEPS.pressAt(tab, [EQ_GLASS, [0.997, 0.5], 0, -30])
    await release(tab)
    assert.is(await eqBandSaid(tab), 'Band 5 of 5', 'it can be taken hold of')
    assert.true(await eqValue(tab, 'eq5_gain') > 0.5)
    assert.true(Math.abs(await eqValue(tab, 'eq5_hz') - before) < 1e-6,
      'up is its gain and leaves its pitch')

    await STEPS.set(tab, ['eq5_gain', 0])
    await STEPS.pressAt(tab, [EQ_GLASS, [0.997, 0.5], -120, 0])
    await release(tab)
    assert.true(await eqValue(tab, 'eq5_hz') < before - 0.05, 'and left is lower')
  })
})

test('a double-click on the glass adds a band there, and it can be taken away', async (assert) => {
  await onEq([], async (tab) => {
    await tab.evaluate(`document.querySelector('${EQ_GLASS}').dispatchEvent(
      new MouseEvent('dblclick', (() => {
        const r = document.querySelector('${EQ_GLASS}').getBoundingClientRect()
        return { clientX: r.left + r.width * 0.5, clientY: r.top + r.height * 0.3,
          bubbles: true }
      })()))`)
    assert.is(await eqBandSaid(tab), 'Band 3 of 6', 'the new band, by pitch')
    assert.is(await eqValue(tab, 'eq6_on'), 1)
    assert.deepEqual(await eqTitles(tab), ['Frequency', 'Gain', 'Width', 'Shape'])
    assert.true(await eqValue(tab, 'eq6_gain') > 0.5, 'above the line is a lift')

    await tab.evaluate('window.kit.session.undo()')
    assert.is(await eqValue(tab, 'eq6_on'), 0, 'adding is one step to undo')
    assert.is(await eqBandSaid(tab), 'Band 1 of 5')

    await click(tab, '.kit-eq-round[aria-label="Take this band away"]')
    assert.is(await eqValue(tab, 'eq1_on'), 0)
    assert.is(await eqBandSaid(tab), 'Band 1 of 4', 'and the next is chosen')
  })
})

test('the picture draws a curve for each part that bands work on apart', async (assert) => {
  const said = (tab) => attr(tab, EQ_GLASS, 'aria-description')
  await onEq([], async (tab) => {
    // A cut on the sides and a bell in the middle.
    await settle(tab)
    assert.is(await said(tab), 'A curve each for Mid, Side')
    await STEPS.set(tab, ['eq2_place', 1])
    await settle(tab)
    assert.is(await said(tab), 'A curve each for Left, Right, Mid, Side')
    for (const n of [1, 2, 4]) await STEPS.set(tab, [`eq${n}_place`, 0])
    await settle(tab)
    assert.is(await said(tab), 'One curve for all of the sound')
  })
})

// The bands' pitches in Hz and their gains in dB, by their slots.
const eqPlains = (tab, field, ns) => tab.evaluate(
  `import('./kit/kit.js').then(({ plainOf }) => {
    const { params, values } = window.kit.store.get()
    return ${JSON.stringify(ns)}.map((n) => {
      const i = params.findIndex((p) => p.key === 'eq' + n + '_${field}')
      return plainOf(params[i], values[i])
    })
  })`)
const eqChosen = async (tab) =>
  (await attr(tab, EQ_GLASS, 'aria-label')).match(/^[^.]*chosen/)?.[0] ?? ''
// A press on the glass at a share of its box, with Shift held or not.
const pressGlass = async (tab, [fx, fy], shift = false) => {
  const box = await tab.evaluate(`(() => {
    const r = document.querySelector('${EQ_GLASS}').getBoundingClientRect()
    return [r.left, r.top, r.width, r.height]
  })()`)
  const at = {
    x: box[0] + fx * box[2],
    y: box[1] + fy * box[3],
    button: 'left',
    clickCount: 1,
    modifiers: shift ? 8 : 0
  }
  for (const type of ['mousePressed', 'mouseReleased']) {
    await tab.send('Input.dispatchMouseEvent', { ...at, type })
  }
}
// Where the second band's dot is: 220 Hz across, and 4 dB down.
const SECOND = [Math.log(11) / Math.log(1000), 1 - (0.5 - 4 / 42)]
const undo = (tab) => tab.evaluate('window.kit.session.undo()')

test('several bands are chosen with Shift or a box, and one press lets them go', async (assert) => {
  await onEq([], async (tab) => {
    await pressGlass(tab, SECOND)
    assert.is(await eqBandSaid(tab), 'Band 2 of 5')
    await pressGlass(tab, THIRD, true)
    assert.is(await eqBandSaid(tab), '2 of 5 bands')
    // The one pressed last is the one the sheet shows.
    assert.is(await eqChosen(tab), 'Bands 2 and 3 are chosen')
    await pressGlass(tab, THIRD, true)
    assert.is(await eqBandSaid(tab), 'Band 2 of 5', 'and pressed again it goes')

    // A box over empty picture: from between the first two, past the third.
    await STEPS.pressAt(tab, [EQ_GLASS, [0.25, 0.1], 420, 230])
    await release(tab)
    assert.is(await eqChosen(tab), 'Bands 2 and 3 are chosen')
    assert.is((await posted(tab)).filter((m) => m.type === 'set').length, 0,
      'choosing moves nothing')
    assert.deepEqual(await tab.evaluate(spills), [])

    // Over the keys, which are pressed for what they are.
    await pressGlass(tab, [0.5, 0.85])
    assert.is(await eqChosen(tab), '', 'a press on the glass lets them go')
    assert.true((await eqBandSaid(tab)).startsWith('Band '))
  })
})

test('with Alt the gains of those chosen are made more of together, and a click is still the power', async (assert) => {
  const ALT = 1
  await onEq([], async (tab) => {
    const at = async () =>
      [await eqPlains(tab, 'hz', [2, 3]), await eqPlains(tab, 'gain', [2, 3])]
    const box = await tab.evaluate(`(() => {
      const r = document.querySelector('${EQ_GLASS}').getBoundingClientRect()
      return [r.left, r.top, r.width, r.height]
    })()`)
    const point = (up) =>
      ({ x: box[0] + SECOND[0] * box[2], y: box[1] + SECOND[1] * box[3] - up })
    await pressGlass(tab, THIRD)
    await pressGlass(tab, SECOND, true)
    const [hz, gain] = await at()
    // A cut taken further down, and across as well, which is not asked for.
    await pointer(tab, 'mousePressed', point(0), ALT)
    await pointer(tab, 'mouseMoved', point(-20), ALT)
    await pointer(tab, 'mouseMoved', { ...point(-20), x: point(0).x + 50 }, ALT)
    await pointer(tab, 'mouseReleased', point(-20), ALT)
    const [toHz, toGain] = await at()
    assert.deepEqual(toHz, hz, 'no pitch has moved')
    const by = toGain[0] / gain[0]
    assert.true(by > 1.2, `further down: ${by}`)
    assert.true(Math.abs(toGain[1] / gain[1] - by) < 0.03, 'both by as much')
    await undo(tab)
    assert.deepEqual(await at(), [hz, gain], 'one step')
    // And a click with it switches them off, as it did.
    const off = () => eqPlains(tab, 'bypass', [2, 3])
    await pointer(tab, 'mousePressed', point(0), ALT)
    await pointer(tab, 'mouseReleased', point(0), ALT)
    assert.deepEqual(await off(), [1, 1])
  })
})

test('the band a double-click would make is shown where the pointer rests', async (assert) => {
  await onEq([], async (tab) => {
    const box = await tab.evaluate(`(() => {
      const r = document.querySelector('${EQ_GLASS}').getBoundingClientRect()
      return [r.left, r.top, r.width, r.height]
    })()`)
    const to = ([fx, fy]) => tab.send('Input.dispatchMouseEvent', {
      type: 'mouseMoved', x: box[0] + fx * box[2], y: box[1] + fy * box[3]
    })
    const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
    const picture = async () => {
      await settle(tab)
      return tab.evaluate(
        `document.querySelector('${EQ_GLASS} canvas').toDataURL()`)
    }
    const none = await picture()
    await to([0.5, 0.2])
    assert.is(await picture(), none, 'not as it goes by')
    await wait(500)
    assert.not(await picture(), none, 'but once it rests')
    await to([0.5, 0.22])
    assert.is(await picture(), none, 'and it goes when the pointer does')
    // Over a dot there is nothing to make, nor with nothing to make it of.
    await to(SECOND)
    await wait(500)
    assert.is(await picture(), none)
    assert.false((await posted(tab)).some((m) => m.type === 'set'))
  })
})

test('with Ctrl a dot that is listened to is dragged for its width', async (assert) => {
  const CTRL = 2
  await onEq([['pressAt', EQ_GLASS, SECOND, 0, 0]], async (tab) => {
    await release(tab)
    await click(tab, '.kit-eq-hear')
    const at = async () => [
      ...await eqPlains(tab, 'hz', [2]), ...await eqPlains(tab, 'q', [2])]
    const [hz, q] = await at()
    const box = await tab.evaluate(`(() => {
      const r = document.querySelector('${EQ_GLASS}').getBoundingClientRect()
      return [r.left, r.top, r.width, r.height]
    })()`)
    const point = (across) =>
      ({ x: box[0] + SECOND[0] * box[2] + across, y: box[1] + SECOND[1] * box[3] })
    await pointer(tab, 'mousePressed', point(0), CTRL)
    await pointer(tab, 'mouseMoved', point(10), CTRL)
    await pointer(tab, 'mouseMoved', point(70), CTRL)
    const wide = await at()
    assert.is(wide[0], hz, 'its pitch stays')
    assert.true(Math.abs(wide[1] / q - 0.5) < 0.03, `twice as wide: ${wide[1] / q}`)
    // Let go of, it goes on across from where it is.
    await pointer(tab, 'mouseMoved', point(71))
    const from = await at()
    assert.true(Math.abs(from[0] / hz - 1) < 0.03, `${from[0]}`)
    await pointer(tab, 'mouseMoved', point(120))
    assert.true((await at())[0] > hz * 1.2)
    assert.is((await at())[1], wide[1])
    await pointer(tab, 'mouseReleased', point(120))
    await undo(tab)
    assert.deepEqual(await at(), [hz, q], 'one step')
  })
})

test('bands chosen together move together, their distances kept, as one step to undo', async (assert) => {
  const at = async (tab) =>
    [await eqPlains(tab, 'hz', [2, 3]), await eqPlains(tab, 'gain', [2, 3])]
  await onEq([], async (tab) => {
    await pressGlass(tab, SECOND)
    await pressGlass(tab, THIRD, true)
    const [hz, gain] = await at(tab)
    await STEPS.pressAt(tab, [EQ_GLASS, SECOND, 60, -20])
    await release(tab)
    const [toHz, toGain] = await at(tab)
    assert.true(toHz[0] > hz[0] * 1.2 && toGain[0] > gain[0] + 1)
    const apart = (toHz[1] / toHz[0]) / (hz[1] / hz[0])
    assert.true(Math.abs(apart - 1) < 0.005, `the pitches keep: ${apart}`)
    const off = (toGain[1] - toGain[0]) - (gain[1] - gain[0])
    assert.true(Math.abs(off) < 0.11, `and the gains: ${off}`)
    assert.is(await eqChosen(tab), 'Bands 2 and 3 are chosen')
    // Every one of them is let go of.
    const sent = await posted(tab)
    const count = (type) => sent.filter((m) => m.type === type).length
    assert.is(count('begin'), count('end'))
    await undo(tab)
    assert.deepEqual(await at(tab), [hz, gain], 'one undo puts all back')

    // A number on the sheet moves them all as well.
    await STEPS.focus(tab, ['.kit-eq-values [role="slider"]'])
    await STEPS.key(tab, ['ArrowUp'])
    const up = await eqPlains(tab, 'hz', [2, 3])
    assert.true(up[0] > hz[0] && up[1] > hz[1])
    await undo(tab)
    assert.deepEqual(await at(tab), [hz, gain])
    // The part they work on is chosen for all of them.
    await click(tab, '.kit-eq-row .kit-eq-select:last-child')
    await click(tab, { sel: '.kit-eq-list button', text: 'Mid' })
    assert.deepEqual(await eqPlains(tab, 'place', [2, 3]), [3, 3])
    await undo(tab)
    assert.deepEqual(await eqPlains(tab, 'place', [2, 3]), [0, 0])
  })
})

test('bands chosen together are switched off and taken away as one', async (assert) => {
  await onEq([], async (tab) => {
    await pressGlass(tab, SECOND)
    await pressGlass(tab, THIRD, true)
    await click(tab, '.kit-eq-switch')
    assert.deepEqual(await eqPlains(tab, 'bypass', [1, 2, 3]), [0, 1, 1])
    assert.is(await attr(tab, '.kit-eq-switch', 'aria-label'),
      'These bands are off')
    await undo(tab)
    assert.deepEqual(await eqPlains(tab, 'bypass', [1, 2, 3]), [0, 0, 0])
    await click(tab, '.kit-eq-round[aria-label="Take these 2 bands away"]')
    assert.deepEqual(await eqPlains(tab, 'on', [1, 2, 3, 4]), [1, 0, 0, 1])
    assert.is(await eqBandSaid(tab), 'Band 2 of 3', 'and the next is chosen')
    await undo(tab)
    assert.deepEqual(await eqPlains(tab, 'on', [1, 2, 3, 4]), [1, 1, 1, 1])
  })
})

test('the keyboard chooses, moves, switches off and takes away bands on the picture', async (assert) => {
  const press = (tab, key, held) => STEPS.key(tab, [key, held])
  await onEq([], async (tab) => {
    await STEPS.focus(tab, [EQ_GLASS])
    await press(tab, 'ArrowRight', { ctrl: true })
    assert.is(await eqBandSaid(tab), 'Band 2 of 5')
    await press(tab, 'ArrowRight', { ctrl: true, shift: true })
    assert.is(await eqChosen(tab), 'Bands 2 and 3 are chosen')
    const was = await eqPlains(tab, 'gain', [2, 3])
    await press(tab, 'ArrowUp')
    const now = await eqPlains(tab, 'gain', [2, 3])
    assert.true(now[0] > was[0])
    assert.true(Math.abs(now[0] - was[0] - now[1] + was[1]) < 0.11)
    const hz = await eqPlains(tab, 'hz', [2, 3])
    await press(tab, 'ArrowLeft', { shift: true })
    const lower = await eqPlains(tab, 'hz', [2, 3])
    assert.true(lower[0] < hz[0] && lower[1] < hz[1])
    await undo(tab)
    await undo(tab)
    assert.deepEqual(await eqPlains(tab, 'gain', [2, 3]), was)

    await press(tab, 'Enter')
    assert.deepEqual(await eqPlains(tab, 'bypass', [2, 3]), [1, 1])
    await undo(tab)
    await press(tab, 'a', { ctrl: true })
    assert.is(await eqBandSaid(tab), '5 of 5 bands')
    await STEPS.key(tab, ['Escape'])
    assert.is(await eqChosen(tab), '')
    await press(tab, 'a', { ctrl: true })
    await press(tab, 'Delete')
    assert.is(await eqBandSaid(tab), 'No bands')
    await undo(tab)
    assert.deepEqual(await eqPlains(tab, 'on', [1, 2, 3, 4, 5]),
      [1, 1, 1, 1, 1])
  })
})

const eqHeard = async (tab) => (await posted(tab))
  .filter((m) => m.type === 'hear').map((m) => [m.set, m.band])
const pressed = (tab, sel) => attr(tab, sel, 'aria-pressed')

test('a band\'s power button switches it off and keeps it', async (assert) => {
  await onEq([], async (tab) => {
    assert.is(await pressed(tab, '.kit-eq-switch'), 'true')
    await click(tab, '.kit-eq-switch')
    assert.is(await eqValue(tab, 'eq1_bypass'), 1)
    assert.is(await eqValue(tab, 'eq1_on'), 1, 'it is still there')
    assert.is(await eqBandSaid(tab), 'Band 1 of 5')
    assert.is(await pressed(tab, '.kit-eq-switch'), 'false')
    assert.is(await attr(tab, '.kit-eq-switch', 'aria-label'),
      'This band is off')
    assert.is(await attr(tab, '.kit-eq-values', 'data-off'), 'true')

    await tab.evaluate('window.kit.session.undo()')
    assert.is(await eqValue(tab, 'eq1_bypass'), 0, 'one step to undo')
    assert.is(await pressed(tab, '.kit-eq-switch'), 'true')

    // In the list every band has its own, and pressing one leaves
    // the list open.
    await click(tab, '.kit-eq-row .kit-eq-select')
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-eq-list .kit-eq-power").length'), 5)
    await click(tab, '.kit-eq-item:nth-child(2) .kit-eq-power')
    assert.is(await eqValue(tab, 'eq2_bypass'), 1)
    assert.true(await has(tab, '.kit-eq-list'))
    assert.is(await text(tab, '.kit-eq-item:nth-child(2) .kit-eq-says'), 'off')
  })
})

test('what is listened to is turned up and down, and is as it was after', async (assert) => {
  await onEq([], async (tab) => {
    const said = async () => {
      const last = (await posted(tab)).filter((m) => m.type === 'hear').pop()
      return [last.band, last.db ?? 0]
    }
    const loud = '.kit-eq-loud'
    const isShown = () => tab.evaluate(
      `!document.querySelector('${loud}').hidden`)
    await pressGlass(tab, THIRD)
    assert.false(await isShown())
    await click(tab, '.kit-eq-hear')
    assert.true(await isShown())
    assert.is(await text(tab, loud), '0 dB')
    // The dot, up: how loud, and not the band's gain.
    const gain = await eqValue(tab, 'eq3_gain')
    await STEPS.pressAt(tab, [EQ_GLASS, THIRD, 0, -60])
    await release(tab)
    assert.is(await eqValue(tab, 'eq3_gain'), gain)
    const [band, db] = await said()
    assert.is(band, 3)
    assert.true(db > 0 && db <= 12, `${db} dB`)
    assert.is(await text(tab, loud), `+${db.toFixed(1)} dB`)
    // From the keyboard, on the picture.
    await tab.evaluate(`document.querySelector('${EQ_GLASS}').focus()`)
    await STEPS.key(tab, ['ArrowDown'])
    assert.deepEqual(await said(), [3, db - 1])
    // It goes with the listening to another band, and stops with it.
    await click(tab, '.kit-eq-round[aria-label="The band before"]')
    assert.deepEqual(await said(), [2, db - 1])
    await click(tab, '.kit-eq-hear')
    await click(tab, '.kit-eq-hear')
    assert.deepEqual(await said(), [2, 0])
  })
})

test('listening to a band latches, goes with the band chosen, and stops', async (assert) => {
  await onEq([], async (tab) => {
    await tab.evaluate('window.posted.length = 1')
    await click(tab, '.kit-eq-hear')
    assert.is(await pressed(tab, '.kit-eq-hear'), 'true')
    assert.deepEqual(await eqHeard(tab), [['eq', 1]])
    // It is no setting: nothing was set and there is nothing to undo.
    assert.false((await posted(tab)).some((m) => m.type === 'set'))

    await click(tab, '.kit-eq-round[aria-label="The band after"]')
    assert.deepEqual((await eqHeard(tab)).pop(), ['eq', 2])
    assert.is(await pressed(tab, '.kit-eq-hear'), 'true')

    await tab.evaluate(
      'window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }))')
    assert.deepEqual((await eqHeard(tab)).pop(), ['eq', null])
    assert.is(await pressed(tab, '.kit-eq-hear'), 'false')

    // Pressed twice it is on and off again.
    await click(tab, '.kit-eq-hear')
    await click(tab, '.kit-eq-hear')
    assert.deepEqual((await eqHeard(tab)).slice(-2), [['eq', 2], ['eq', null]])

    // While it listens the foot offers which is heard: the sound
    // round the band, or only what the band changes.
    const hows = async () => (await posted(tab))
      .filter((m) => m.type === 'hear').map((m) => m.how)
    assert.true(await tab.evaluate(
      'document.querySelector(".kit-eq-ways").hidden'))
    const phase = (to) => tab.evaluate(`(() => {
      const s = window.kit.store.get()
      window.kit.session.put(
        s.params.findIndex((p) => p.key === 'eq_phase'), ${to})
    })()`)
    await phase(0)
    await click(tab, '.kit-eq-hear')
    assert.false(await tab.evaluate(
      'document.querySelector(".kit-eq-ways").hidden'))
    assert.is((await hows()).pop(), 'round')
    await click(tab,
      { sel: '.kit-eq-ways button', text: 'Change' })
    assert.is((await hows()).pop(), 'change')
    assert.deepEqual((await eqHeard(tab)).pop(), ['eq', 2])
    // In linear phase a band is not apart from the rest: the choice
    // goes, and what is asked for is the sound round it.
    await phase(1)
    assert.is((await hows()).pop(), 'round')
    const offered = () => tab.evaluate(
      '[...document.querySelectorAll(".kit-eq-ways button")]' +
      '.filter((b) => !b.hidden).map((b) => b.textContent)')
    assert.deepEqual(await offered(), ['After', 'Before'])
    await phase(0)
    assert.is((await offered()).length, 3)
    // Before any band changed it.
    await click(tab, { sel: '.kit-eq-ways button', text: 'Before' })
    assert.is((await hows()).pop(), 'in')
    // They are on the picture's line of words and leave the foot as it was,
    // whatever the band has there.
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-foot .kit-eq-ways, ' +
      '.kit-foot .kit-eq-loud").length'), 0)
    const over = `(() => {
      const right = (el) => el.getBoundingClientRect().right
      return right(document.querySelector('.kit-eq-loud')) -
        right(document.querySelector('${EQ_GLASS}'))
    })()`
    assert.true(await tab.evaluate(over) < 0)
    assert.deepEqual(await tab.evaluate(crowded), [])
    await click(tab, { sel: '.kit-eq-ways button', text: 'After' })
    await click(tab, '.kit-eq-hear')
    assert.is(await pressed(tab, '.kit-eq-hear'), 'false')

    // Held, it lasts as long as it is held.
    const fire = (name) => tab.evaluate(
      `document.querySelector('.kit-eq-hear').dispatchEvent(` +
      `new PointerEvent('${name}', { button: 0, bubbles: true }))`)
    await fire('pointerdown')
    assert.is(await pressed(tab, '.kit-eq-hear'), 'true')
    await new Promise((resolve) => setTimeout(resolve, 420))
    await fire('pointerup')
    assert.is(await pressed(tab, '.kit-eq-hear'), 'false')
    assert.deepEqual((await eqHeard(tab)).pop(), ['eq', null])
    // Let go at once, it stays.
    await fire('pointerdown')
    await fire('pointerup')
    assert.is(await pressed(tab, '.kit-eq-hear'), 'true')
  })
})

// Whether the button over the picture has a dot, the pill or anything
// written under it: its box against where each band's dot stands.
const growBox = (tab) => tab.evaluate(`(() => {
  const [b, p] = ['.kit-eq-grow', '${EQ_GLASS}'].map((sel) =>
    document.querySelector(sel).getBoundingClientRect())
  return [b.left - p.left, b.top - p.top, b.width, p.width, p.height]
})()`)
test('the button over the picture has no ground and stands clear of a band', async (assert) => {
  await onEq([], async (tab) => {
    assert.is(await tab.evaluate(
      'getComputedStyle(document.querySelector(".kit-eq-grow")).backgroundColor'),
    'rgba(0, 0, 0, 0)')
    const [left, top, side, width] = await growBox(tab)
    assert.true(left + side > width - 2 && top < 2, 'top right, at rest')

    // A band lifted high at the very top of the picture: its dot is
    // in that corner, and the button leaves it.
    await tab.evaluate(`import('./kit/kit.js').then(({ normOf }) => {
      const s = window.kit.store.get()
      const put = (key, plain) => {
        const i = s.params.findIndex((p) => p.key === key)
        window.kit.session.put(i, normOf(s.params[i], plain))
      }
      put('eq5_shape', 0)
      put('eq5_gain', 20)
      put('eq5_hz', 17000)
    })`)
    await tab.evaluate('new Promise((r) => requestAnimationFrame(() => ' +
      'requestAnimationFrame(r)))')
    const moved = await growBox(tab)
    // Not the top left either, where the picture now writes its
    // highest line's dB: down the right, under the dot.
    assert.true(moved[1] > 60, `it has left that corner: ${moved}`)
    assert.true(moved[1] + moved[2] < moved[4] - 14,
      'and stands over the pitches written along the bottom')

    await click(tab, '.kit-eq-grow')
    assert.is(await attr(tab, '#app', 'data-full'), 'true')
    // The sheet keeps its row and the band's numbers, small; what
    // it says at the foot is put away.
    const tall = (sel) => tab.evaluate(
      `document.querySelector('${sel}').getBoundingClientRect().height`)
    assert.is(await tall('.kit-sheet .kit-foot'), 0)
    assert.true(await tall('.kit-eq-values') > 30)
    assert.true(await tall('.kit-eq-values') < 80, 'small')
    assert.is(await tab.evaluate('getComputedStyle(document.querySelector(' +
      '".kit-eq-values .kit-number")).fontSize'), '22px')
    assert.true(await has(tab, '.kit-eq-row'))
    await tab.evaluate(
      'window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }))')
    assert.is(await attr(tab, '#app', 'data-full'), null)
  })
})

test('the band selector lists every band, and choosing one shows it', async (assert) => {
  await onEq([['click', '.kit-eq-row .kit-eq-select']], async (tab) => {
    const rows = await tab.evaluate(
      `[...document.querySelectorAll('.kit-eq-list [role="option"]')]
        .map((el) => [...el.querySelectorAll('span')]
          .map((s) => s.textContent).join(' | '))`)
    assert.deepEqual(rows, [
      '1 | 45 Hz | 24 dB/oct', '2 | 220 Hz | -4.0 dB', '3 | 2.4 kHz | +6.0 dB',
      '4 | 6.2 kHz | follows level', '5 | 11 kHz | +4.0 dB', 'Add a band'
    ])
    assert.is(await attr(tab, '.kit-eq-list [aria-selected="true"]', 'role'),
      'option')
    assert.is(await attr(tab, '.kit-eq-row .kit-eq-select', 'aria-expanded'),
      'true')

    await click(tab, { sel: '.kit-eq-list button', text: '4' })
    assert.false(await has(tab, '.kit-eq-list'), 'choosing puts the list away')
    assert.is(await eqBandSaid(tab), 'Band 4 of 5')
    assert.is(await text(tab, '.kit-eq-part'), 'Mid')
  })
})

test('the part selector shows the part as a picture and sets it', async (assert) => {
  await onEq([['click', '.kit-eq-row .kit-eq-select:last-child']], async (tab) => {
    const names = await tab.evaluate(
      `[...document.querySelectorAll('.kit-eq-list .kit-eq-hz')]
        .map((el) => el.textContent)`)
    assert.deepEqual(names, ['Both', 'Left', 'Right', 'Mid', 'Side'])
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-eq-list svg.kit-eq-drawn").length'), 5)

    await click(tab, { sel: '.kit-eq-list button', text: 'Left' })
    assert.is(await eqValue(tab, 'eq1_place'), 0.25)
    assert.is(await text(tab, '.kit-eq-part'), 'Left')
    assert.true(await has(tab, '.kit-eq-part svg.kit-eq-drawn'))
  })
})

test('a band that follows the level has a second view, with how it follows', async (assert) => {
  await onEq([], async (tab) => {
    assert.true(await tab.evaluate(
      'document.querySelector(".kit-eq-row .kit-options").hidden'),
    'a cut cannot follow')
    await click(tab, '.kit-eq-round[aria-label="The band after"]')
    await click(tab, { sel: '.kit-eq-foot .kit-option', text: 'Follows level' })
    assert.is(await eqValue(tab, 'eq2_follows'), 1)
    assert.deepEqual(await eqTitles(tab),
      ['Threshold', 'Range', 'Reach', 'Attack', 'Release', 'Moves when'],
      'set to follow, it shows how')
    assert.is(await tab.evaluate(`new Set(
      [...document.querySelector('.kit-eq-values').children]
        .map((el) => Math.round(el.getBoundingClientRect().top))).size`), 1,
    'all six in one line')
    assert.false(await tab.evaluate(
      'document.querySelector(".kit-eq-foot-level").hidden'))

    // In linear phase the band says whether it is linear too.
    const linear = '.kit-eq-foot-level [data-key$="_linear"]'
    assert.true(await has(tab, linear))
    assert.false(await tab.evaluate(
      `document.querySelector('${linear}').hidden`))

    await click(tab, { sel: '.kit-eq-row .kit-option', text: 'Band' })
    assert.deepEqual(await eqTitles(tab), ['Frequency', 'Gain', 'Width', 'Shape'])
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a panel taller than the window stays in it and scrolls', async (assert) => {
  const at = `(() => {
    const el = document.querySelector('.kit-eq-panel')
    const { top, bottom } = el.getBoundingClientRect()
    return [top >= 0, bottom <= innerHeight, el.scrollHeight > el.clientHeight]
  })()`
  await onEq([['click', '.kit-eq-phase']], async (tab) => {
    assert.deepEqual(await tab.evaluate(at), [true, true, true])
  }, [720, 400])
})

test('the phase panel leaves the pill it opens from in sight', async (assert) => {
  const clear = `(() => {
    const box = (sel) => document.querySelector(sel).getBoundingClientRect()
    const el = document.querySelector('.kit-eq-panel')
    return [box('.kit-eq-panel').top >= box('.kit-eq-phase').bottom,
      el.scrollHeight <= el.clientHeight, el.scrollWidth <= el.clientWidth]
  })()`
  await onEq([['click', '.kit-eq-phase']], async (tab) => {
    assert.deepEqual(await tab.evaluate(clear), [true, true, true])
  })
})

test('as filters the phase panel dims what only linear phase uses', async (assert) => {
  // Two of them are called Length, and one of the two is ever shown.
  const dimmed = `[...document.querySelectorAll('.kit-eq-panel ' +
    '.kit-eq-group[data-off="true"]:not([hidden]) .kit-title')]
    .map((el) => el.textContent)`
  await onEq([['click', '.kit-eq-phase']], async (tab) => {
    // No band goes by what stands out, linear or not.
    assert.deepEqual(await tab.evaluate(dimmed), ['What stands out'])
    await click(tab, { sel: '.kit-eq-panel .kit-option', text: 'As filters' })
    // What a render gets, and what playing does, count either way.
    assert.deepEqual(await tab.evaluate(dimmed), ['Length', 'Linear from',
      'Bands that follow the level', 'What stands out', 'Length of a render'])
    // With an analog one's phase it is as late as filters are, by how far
    // ahead the one band that follows hears, and the same is dimmed.
    await click(tab, { sel: '.kit-eq-panel .kit-option', text: 'Analog' })
    assert.is(await text(tab, '.kit-eq-phase span'), 'Analog, 10 ms')
    assert.is(await eqValue(tab, 'eq_phase'), 0.5)
    assert.is((await tab.evaluate(dimmed)).length, 5)
    await click(tab, { sel: '.kit-eq-panel .kit-option', text: 'Nothing' })
    assert.is(await text(tab, '.kit-eq-phase span'), 'Analog, 1 ms')
    // With none that follows there is nothing to hear ahead for.
    await STEPS.set(tab, ['eq_ahead', 3])
    assert.is(await text(tab, '.kit-eq-phase span'), 'Analog, 20 ms')
    await STEPS.set(tab, ['eq4_follows', 0])
    assert.is(await text(tab, '.kit-eq-phase span'), 'Analog, 1 ms')
    assert.true((await tab.evaluate(dimmed)).includes('They hear ahead by'))
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('the phase pill says what linear phase costs and opens where it is chosen', async (assert) => {
  await onEq([['click', '.kit-eq-phase']], async (tab) => {
    assert.is(await text(tab, '.kit-eq-phase span'), 'Linear, 85 ms')
    assert.deepEqual(await tab.evaluate(
      `[...document.querySelectorAll(
        '.kit-eq-panel .kit-eq-group:not([hidden]) .kit-title')]
        .map((el) => el.textContent)`),
    ['Phase', 'Length', 'Linear from', 'Bands that follow the level',
      'They hear ahead by', 'What stands out', 'When playing',
      'When rendering', 'Length of a render'])
    // How many following bands are linear is said, not chosen, here:
    // each band says for itself.
    const followers = '.kit-eq-column:first-child .kit-eq-group:nth-child(5)'
    const counted = `${followers} .kit-eq-note`
    assert.is(await text(tab, counted),
      'The one that does is linear. Each is set on its own Level view.')
    assert.is(await tab.evaluate(
      `document.querySelectorAll('${followers} button').length`),
    0)
    await tab.evaluate(`(() => {
      const s = window.kit.store.get()
      window.kit.session.put(
        s.params.findIndex((p) => p.key === 'eq4_linear'), 0)
    })()`)
    assert.is(await text(tab, counted),
      'The one that does is not linear. Each is set on its own Level view.')

    await click(tab, { sel: '.kit-eq-panel .kit-option', text: '340 ms' })
    assert.is(await text(tab, '.kit-eq-phase span'), 'Linear, 340 ms')
    await click(tab, { sel: '.kit-eq-panel .kit-option', text: 'As filters' })
    // By how far ahead the band that follows hears.
    assert.is(await text(tab, '.kit-eq-phase span'), 'As filters, 10 ms')
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-eq-group")[1].dataset.off'), 'true',
    'with no linear phase its length is beside the point')

    await STEPS.key(tab, ['Escape'])
    assert.false(await has(tab, '.kit-eq-panel'))
  })
})

test('the equaliser fits its window in every density and both themes', async (assert) => {
  for (const presses of [0, 1, 2]) {
    const steps = Array.from({ length: presses }, () =>
      ['click', '.kit-density'])
    await onEq([...steps, ['away']], async (tab) => {
      assert.deepEqual(await tab.evaluate(spills), [], `density ${presses}`)
      assert.deepEqual(await tab.evaluate(crowded), [], `density ${presses}`)
    })
  }
})

test('two equalisers either side open in the page\'s place and are put away', async (assert) => {
  const hidden = (tab, sel) => tab.evaluate(
    `[...document.querySelectorAll(${JSON.stringify(sel)})]
      .map((el) => el.hidden)`)
  await onGallery('sides', [], async (tab) => {
    assert.deepEqual(await hidden(tab, '.kit-eq-picture'), [true, true])
    assert.deepEqual(await hidden(tab, '.kit-eq-row'), [true, true])
    assert.is(await text(tab, '.kit-eq-bar-note'),
      'what goes into the room, and what comes out of it')

    await click(tab, { sel: '.kit-eq-side', text: 'After the room' })
    assert.deepEqual(await hidden(tab, '.kit-eq-picture'), [true, false])
    assert.deepEqual(await hidden(tab, '.kit-eq-row'), [true, false])
    assert.deepEqual(await hidden(tab, '.kit-stage > .kit-picture:first-child'),
      [true], 'the page\'s own picture gives way')
    assert.is(await text(tab, '.kit-eq-bar-note'), 'what comes out of the room')
    assert.is(await attr(tab, '.kit-eq-side:last-of-type', 'aria-pressed'),
      'true')

    // A band added there is the equaliser after's, not the one before's.
    await click(tab, '.kit-eq-row:not([hidden]) [aria-label="Add a band"]')
    const on = (key) => tab.evaluate(`(() => {
      const s = window.kit.store.get()
      return s.values[s.params.findIndex((p) => p.key === '${key}')]
    })()`)
    assert.deepEqual([await on('post1_on'), await on('pre1_on')], [1, 0])

    await click(tab, { sel: '.kit-eq-side', text: 'Before the room' })
    assert.deepEqual(await hidden(tab, '.kit-eq-picture'), [false, true])
    await click(tab, '.kit-eq-done')
    assert.deepEqual(await hidden(tab, '.kit-eq-picture'), [true, true])
    assert.deepEqual(await hidden(tab, '.kit-stage > .kit-picture:first-child'),
      [false], 'and comes back')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('each of two equalisers either side has an auto gain of its own', async (assert) => {
  const shown = (tab) => tab.evaluate(
    `[...document.querySelectorAll('.kit-eq-bar .kit-eq-gain')]
      .map((el) => el.closest('[hidden]') ? '' : el.closest('button').textContent)
      .filter(Boolean).join()`)
  await onGallery('sides', [], async (tab) => {
    assert.is(await shown(tab), '', 'none while neither is open')
    await click(tab, { sel: '.kit-eq-side', text: 'After the room' })
    assert.is(await shown(tab), 'Auto gain')
    await click(tab, '.kit-eq-bar > :not([hidden]) > button:has(.kit-eq-gain)')
    assert.deepEqual([await eqValue(tab, 'post_auto_gain'),
      await eqValue(tab, 'pre_auto_gain')], [1, 0])
    // It says how much it is, by this one's bands and not the other's.
    await STEPS.set(tab, ['post1_on', 1])
    await STEPS.set(tab, ['post1_shape', 2])
    await STEPS.set(tab, ['post1_hz', 2000])
    await STEPS.set(tab, ['post1_gain', 12])
    const says = await shown(tab)
    assert.true(/^Auto gain .[4-9]\.\d dB$/.test(says), says)
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    await click(tab, { sel: '.kit-eq-side', text: 'Before the room' })
    assert.is(await shown(tab), 'Auto gain')
  })
})

// The sound as the host sends it either side of the equaliser `set`:
// as loud all the way across going in, and coming out 24 dB louder in
// the lower half of the picture and 24 quieter in the upper.
const lifted = (set) => ({
  type: 'signal',
  rate: 48000,
  scale: 16384,
  input: [0],
  output: [0],
  around: {
    [set]: [
      Array.from({ length: 160 }, () => -480),
      Array.from({ length: 160 }, (_, i) => (i < 80 ? -240 : -720))
    ]
  }
})
// How strongly the open equaliser's picture is drawn, 0 to 255, in the
// middle of a column `across` it (0 to 1), at each of `ups`, shares of
// its height.
const inkAt = (tab, across, ups) => tab.evaluate(`(() => {
  const c = document.querySelector('${EQ_GLASS}:not([hidden]) canvas')
  const [w, h] = [c.clientWidth, c.clientHeight]
  const by = c.width / w
  const x = Math.floor(${across} * w / 7) * 7 + 3.5
  return ${JSON.stringify(ups)}.map((up) => c.getContext('2d').getImageData(
    Math.round(x * by), Math.round((1 - up) * h * by), 1, 1).data[3])
})()`)
const settle = (tab) => tab.evaluate(`new Promise((resolve) =>
  requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))`)
const hearIt = async (tab, msg) => {
  await tab.evaluate(`window.kit.receive(${JSON.stringify(msg)}) ?? true`)
  await settle(tab)
}

test('what went into an equaliser is a dash over or under the top of what comes out', async (assert) => {
  await onGallery('sides', [], async (tab) => {
    await click(tab, { sel: '.kit-eq-side', text: 'After the room' })
    await hearIt(tab, lifted('post'))
    // Going in, every column stands at two fifths of the height; the
    // bands made the lower ones three fifths and the upper ones one.
    const at = 0.398
    const [body, dash, added, over] = await inkAt(tab, 0.3,
      [0.3, at, 0.55, 0.65])
    assert.true(body > 30 && Math.abs(body - added) < 3, `${body} ${added}`)
    assert.true(dash > body + 40, `the dash is ${dash} on ${body}`)
    assert.is(over, 0)
    const [stands, taken, mark, clear] = await inkAt(tab, 0.7,
      [0.1, 0.3, at, 0.45])
    assert.true(Math.abs(stands - body) < 3, 'the column is as it is anywhere')
    assert.true(taken > 5 && taken < body / 2, `what was taken is ${taken}`)
    assert.true(mark > taken + 40)
    assert.is(clear, 0)

    // The one before the room has its own, and nothing of this one's.
    await click(tab, { sel: '.kit-eq-side', text: 'Before the room' })
    await settle(tab)
    assert.deepEqual(await inkAt(tab, 0.3, [0.1, at]), [0, 0])
  })
})

test('what went into an equaliser can be put away, for every editor', async (assert) => {
  const pick = (text) => ({
    sel: '[data-setting="before-the-equaliser"] .kit-option', text
  })
  await onGallery('sides', [], async (tab) => {
    await click(tab, { sel: '.kit-eq-side', text: 'After the room' })
    await hearIt(tab, lifted('post'))
    const across = 0.7
    const drawn = await inkAt(tab, across, [0.1, 0.3])
    assert.true(drawn[1] > 5)
    await click(tab, '.kit-settings')
    await click(tab, pick('Away'))
    await STEPS.key(tab, ['Escape'])
    await settle(tab)
    // What comes out stays as it was.
    assert.deepEqual(await inkAt(tab, across, [0.1, 0.3]), [drawn[0], 0])
    assert.is(await tab.evaluate(
      'JSON.parse(localStorage.getItem("kit-prefs")).before'), 'Away')
    // Kept as a choice of looking, and no setting moved.
    const sent = await posted(tab)
    assert.deepEqual(sent.filter((m) => m.type === 'choice'),
      [{ type: 'choice', key: 'before', value: 'Away' }])
    assert.false(sent.some((m) => m.type === 'set'))
    // Another editor bringing it back brings it back here.
    await hearIt(tab, { type: 'choices', values: { before: 'Shown' } })
    assert.deepEqual(await inkAt(tab, across, [0.1, 0.3]), drawn)
  })
})

test('a plugin is asked for the sound round an equaliser only while it is open', async (assert) => {
  const asked = async (tab) => (await posted(tab))
    .filter((m) => m.type === 'around').map((m) => m.set)
  await onGallery('sides', [], async (tab) => {
    // An editor opened again has neither open, whatever the last had.
    assert.deepEqual(await asked(tab), [null])
    await click(tab, { sel: '.kit-eq-side', text: 'After the room' })
    await click(tab, { sel: '.kit-eq-side', text: 'Before the room' })
    await hearIt(tab, lifted('pre'))
    await new Promise((resolve) => setTimeout(resolve, 1100))
    await hearIt(tab, lifted('pre'))
    assert.deepEqual(await asked(tab), [null, 'post', 'pre'])
    // Sound that comes without it was sent by one that did not hear.
    const { around, ...bare } = lifted('pre')
    await hearIt(tab, bare)
    await hearIt(tab, bare)
    assert.deepEqual(await asked(tab), [null, 'post', 'pre', 'pre'])
    await click(tab, '.kit-eq-done')
    assert.deepEqual((await asked(tab)).slice(4), [null])
  })
})

test('a plugin can have the sound round one while neither is open', async (assert) => {
  const asked = async (tab) => (await posted(tab))
    .filter((m) => m.type === 'around').map((m) => m.set)
  await onGallery('sides-heard', [], async (tab) => {
    assert.deepEqual(await asked(tab), ['post'])
    // One that is open has it, and it goes back where it was after.
    await click(tab, { sel: '.kit-eq-side', text: 'Before the room' })
    assert.is((await asked(tab)).at(-1), 'pre')
    await click(tab, '.kit-eq-done')
    assert.is((await asked(tab)).at(-1), 'post')
    // A host that did not hear is asked again.
    const before = (await asked(tab)).length
    const { around, ...bare } = lifted('post')
    await new Promise((resolve) => setTimeout(resolve, 1100))
    await hearIt(tab, bare)
    await hearIt(tab, bare)
    assert.deepEqual((await asked(tab)).slice(before), ['post'])
  })
})

test('on a short picture the words over an equaliser keep clear of its scale', async (assert) => {
  const left = (sel) => `getComputedStyle(
    document.querySelector('${sel}:not([hidden]) .kit-eq-words')).left`
  await onEq([], async (tab) => {
    await settle(tab)
    assert.is(await tab.evaluate(left(EQ_GLASS)), '0px')
  })
  await onGallery('sides', [], async (tab) => {
    await click(tab, { sel: '.kit-eq-side', text: 'After the room' })
    // With a band to set, the numbers under it take their room.
    await STEPS.set(tab, ['post1_on', 1])
    await settle(tab)
    assert.is(await tab.evaluate(left(EQ_GLASS)), '40px')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

// A sound going into the kit's one equaliser and coming out of it as
// it went in: `level` dB all the way across, with a note at 440 Hz.
const noted = (level, note, more = {}) => {
  const levels = Array.from({ length: 160 }, (_, i) =>
    10 * ([70, 71, 72].includes(i) ? note - Math.abs(i - 71) * 12 : level))
  return {
    type: 'signal',
    rate: 48000,
    scale: 16384,
    input: [0],
    output: [0],
    around: { eq: [levels, levels] },
    ...more
  }
}

test('peaks go on gathering while one is looked for, and Ctrl takes several', async (assert) => {
  const grab = '.kit-eq-words button:nth-child(2)'
  const at = (i, db) => [(i + 0.5) / 160, 1 - 0.8 * (1 + db / 96)]
  // A note in one step of the sound, and nothing else standing out.
  const only = (step, db) => {
    const levels = Array.from({ length: 160 }, (_, i) =>
      10 * (Math.abs(i - step) < 2 ? db - 12 * Math.abs(i - step) : -60))
    return { ...noted(-60, -60), around: { eq: [levels, levels] } }
  }
  await onEq([], async (tab) => {
    await hearIt(tab, only(71, -20))
    await click(tab, grab)
    // Another note comes, and the first has gone: both are there.
    await hearIt(tab, only(110, -24))
    await hearIt(tab, only(40, -60))
    const press = (i, db, ctrl) => tab.evaluate(`(() => {
      const pic = document.querySelector('${EQ_GLASS}')
      const r = pic.getBoundingClientRect()
      const [x, y] = ${JSON.stringify(at(i, db))}
      const fire = (type, by) => pic.dispatchEvent(new PointerEvent(type, {
        button: 0, bubbles: true, pointerId: 1, ctrlKey: ${ctrl},
        clientX: r.left + x * r.width, clientY: r.top + y * r.height + by
      }))
      pic.setPointerCapture = () => {}
      fire('pointerdown', 0)
      fire('pointermove', 30)
      fire('pointerup', 30)
    })()`)
    await press(71, -20, true)
    assert.is(await pressed(tab, grab), 'true', 'it goes on')
    await press(110, -24, false)
    assert.is(await pressed(tab, grab), 'false')
    const [one, two] = await eqPlains(tab, 'hz', [6, 7])
    const step = (hz) => Math.log(hz / 20) / Math.log(1000) * 160 - 0.5
    assert.true(Math.abs(step(one) - 71) < 0.6, `${one} Hz`)
    assert.true(Math.abs(step(two) - 110) < 0.6, `${two} Hz`)
    // Each is a step of its own.
    await undo(tab)
    assert.deepEqual([await eqValue(tab, 'eq6_on'), await eqValue(tab,
      'eq7_on')], [1, 0])
    // One that is taken is not offered again while it goes on, by the
    // keyboard too.
    await undo(tab)
    await hearIt(tab, only(71, -20))
    await click(tab, grab)
    await hearIt(tab, only(110, -24))
    await STEPS.key(tab, ['Enter', 'Escape'])
    const [third] = await eqPlains(tab, 'hz', [6])
    assert.true(Math.abs(step(third) - 71) < 0.6, 'the furthest out first')
  })
})

test('the sound behind an equaliser is held still by a word on the glass', async (assert) => {
  const freeze = '.kit-eq-words button:first-child'
  await onEq([], async (tab) => {
    await hearIt(tab, noted(-48, -48))
    const body = (await inkAt(tab, 0.6, [0.2]))[0]
    assert.true(body > 20, `there is sound: ${body}`)
    assert.is(await text(tab, freeze), 'Freeze')
    await click(tab, freeze)
    assert.is(await pressed(tab, freeze), 'true')
    for (let i = 0; i < 40; i++) await hearIt(tab, noted(-120, -120))
    assert.is((await inkAt(tab, 0.6, [0.2]))[0], body, 'it stands')
    // The curve does not: only the sound is held.
    await STEPS.set(tab, ['eq3_gain', 0])
    // It goes on gathering: a louder moment stands from then on.
    const top = async () => (await inkAt(tab, 0.6, [0.55]))[0] > 20
    assert.false(await top())
    await hearIt(tab, noted(-24, -24))
    for (let i = 0; i < 40; i++) await hearIt(tab, noted(-120, -120))
    assert.true(await top(), 'the most there has been')
    await click(tab, freeze)
    assert.is(await pressed(tab, freeze), 'false')
    for (let i = 0; i < 40; i++) await hearIt(tab, noted(-120, -120))
    assert.is((await inkAt(tab, 0.6, [0.2]))[0], 0, 'and is let go')
    // With Shift it is the one moment.
    await hearIt(tab, noted(-48, -48))
    await tab.evaluate(`document.querySelector('${freeze}')
      .dispatchEvent(new MouseEvent('click', { shiftKey: true }))`)
    for (let i = 0; i < 40; i++) await hearIt(tab, noted(-24, -24))
    assert.deepEqual([(await inkAt(tab, 0.6, [0.2]))[0] > 20, await top()],
      [true, false])
    // It is a way of looking, and nothing the plugin is told of.
    assert.false((await posted(tab)).some((m) => m.type === 'set'))
  })
})

test('how fine and how quick the sound behind an equaliser is can be chosen', async (assert) => {
  const pick = (setting, text) =>
    ({ sel: `[data-setting="${setting}"] .kit-option`, text })
  await onEq([], async (tab) => {
    await hearIt(tab, noted(-48, -48))
    // In the gap after a narrow column there is nothing, and a broad
    // one lies over where that gap was.
    const gap = `(() => {
      const c = document.querySelector('${EQ_GLASS} canvas')
      const by = c.width / c.clientWidth
      const y = Math.round(c.clientHeight * 0.8 * by)
      const row = c.getContext('2d')
        .getImageData(0, y, Math.round(280 * by), 1).data
      return [...row].filter((_, i) => i % 4 === 3)
        .filter((v, i, all) => v < 20 && (all[i - 1] ?? 255) >= 20).length
    })()`
    const narrow = await tab.evaluate(gap)
    await click(tab, '.kit-settings')
    await click(tab, pick('detail-of-the-sound', 'Broad'))
    await click(tab, pick('pace-of-the-sound', 'Slow'))
    await STEPS.key(tab, ['Escape'])
    await settle(tab)
    const broad = await tab.evaluate(gap)
    assert.true(narrow > broad * 3 && broad > 5, `${narrow} ${broad}`)
    // Slow, a sound that stops is still there a moment after.
    for (let i = 0; i < 10; i++) await hearIt(tab, noted(-120, -120))
    assert.true((await inkAt(tab, 0.6, [0.2]))[0] > 20)
    const sent = (await posted(tab)).filter((m) => m.type === 'choice')
    assert.deepEqual(sent.map(({ key, value }) => [key, value]),
      [['grain', 'Broad'], ['pace', 'Slow']])
  })
})

test('how far down the sound is drawn, and how it leans, can be chosen', async (assert) => {
  const choose = async (tab, setting, text) => {
    await click(tab, '.kit-settings')
    await click(tab, { sel: `[data-setting="${setting}"] .kit-option`, text })
    await STEPS.key(tab, ['Escape'])
    // Frozen, it is still seen the new way.
    await settle(tab)
  }
  const isThere = async (tab, across, up) =>
    (await inkAt(tab, across, [up]))[0] > 20
  await onEq([], async (tab) => {
    // As loud at every pitch, three quarters of the way down the 96 dB.
    await hearIt(tab, noted(-72, -72))
    await click(tab, { sel: '.kit-eq-words button', text: 'Freeze' })
    assert.deepEqual([await isThere(tab, 0.6, 0.15), await isThere(tab, 0.6, 0.27)],
      [true, false])
    await choose(tab, 'depth-of-the-sound', '60 dB')
    assert.false(await isThere(tab, 0.6, 0.15))
    await choose(tab, 'depth-of-the-sound', '120 dB')
    assert.true(await isThere(tab, 0.6, 0.27))
    // 6 dB more an octave is 20 more by 10 kHz, and none at 1.
    await choose(tab, 'depth-of-the-sound', '96 dB')
    await choose(tab, 'slope-of-the-sound', '6 dB')
    assert.deepEqual([await isThere(tab, 0.9, 0.3), await isThere(tab, 0.58, 0.3)],
      [true, false])
    const sent = (await posted(tab)).filter((m) => m.type === 'choice')
    assert.deepEqual(sent.map(({ key, value }) => [key, value]).at(-1),
      ['leans', '6 dB'])
  })
})

test('the lowest notes behind an equaliser are asked for finely, and quickly again', async (assert) => {
  const pick = (text) =>
    ({ sel: '[data-setting="lowest-notes"] .kit-option', text })
  await onEq([], async (tab) => {
    await settle(tab)
    await click(tab, '.kit-settings')
    await click(tab, pick('Fine'))
    await click(tab, pick('Quick'))
    // Said as it opens too: an editor before it may have asked.
    const asked = (await posted(tab)).filter((m) => m.type === 'finely')
    assert.deepEqual(asked.map(({ on }) => on), [false, true, false])
  })
})

test('what comes out of an equaliser is drawn as two when that is chosen', async (assert) => {
  const said = '.kit-eq-said'
  const pick = (text) =>
    ({ sel: '[data-setting="parts-of-the-sound"] .kit-option', text })
  const levels = (db) => Array.from({ length: 160 }, () => db * 10)
  const both = noted(-48, -48, {
    parted: { eq: [levels(-48), levels(-90), levels(-72), levels(-24)] }
  })
  await onEq([], async (tab) => {
    await settle(tab)
    await click(tab, '.kit-settings')
    await click(tab, pick('Left, right'))
    await click(tab, pick('Middle, sides'))
    const asked = (await posted(tab)).filter((m) => m.type === 'parts')
    assert.deepEqual(asked.map(({ of }) => of), [null, 'ears', 'sides'])
    await STEPS.key(tab, ['Escape'])
    await hearIt(tab, noted(-48, -48))
    // Until it is told so, it is one sound.
    assert.is(await text(tab, said), '')
    const [low, high] = await inkAt(tab, 0.301, [0.1, 0.3])
    assert.true(high > 20, `one column: ${high}`)
    // The columns go to where they are and do not jump there.
    for (let i = 0; i < 60; i++) await hearIt(tab, both)
    assert.is(await text(tab, said),
      'The columns are the middle, the dashes the sides')
    // The middle stands a fifth of the way up and the sides three. What
    // went in of the middle stands over it, fainter, at two.
    const [stands, over] = await inkAt(tab, 0.301, [0.1, 0.3])
    assert.is(stands, low)
    assert.true(over > 0 && over < low, `what went in: ${over}`)
    const row = await tab.evaluate(`(() => {
      const c = document.querySelector('${EQ_GLASS}:not([hidden]) canvas')
      const y = Math.round(0.4 * c.height)
      const one = c.getContext('2d').getImageData(0, y - 2, c.width, 5).data
      const lit = Array.from({ length: c.width }, (_, x) =>
        [0, 1, 2, 3, 4].some((k) => one[(k * c.width + x) * 4 + 3] > 90))
      return lit.filter(Boolean).length / lit.length
    })()`)
    assert.true(row > 0.3 && row < 0.8, `a dashed line: ${row}`)
  })
})

test('another track and the sidechain are drawn as two with the sound', async (assert) => {
  const said = '.kit-eq-said'
  const levels = (db) => Array.from({ length: 160 }, () => db * 10)
  const ours = [-96, -120, -96, -120].map(levels)
  const links = {
    type: 'links',
    me: '9',
    peers: [{ uid: '1', name: 'Undertow', track: 'Bass', keys: {} }]
  }
  // How much of a row across the picture is lit, so high up.
  const lit = (tab, up) => tab.evaluate(`(() => {
    const c = document.querySelector('${EQ_GLASS}:not([hidden]) canvas')
    const y = Math.round((1 - ${up}) * c.height)
    const one = c.getContext('2d').getImageData(0, y - 2, c.width, 5).data
    const on = Array.from({ length: c.width }, (_, x) =>
      [0, 1, 2, 3, 4].some((k) => one[(k * c.width + x) * 4 + 3] > 90))
    return on.filter(Boolean).length / on.length
  })()`)
  await onEq([], async (tab) => {
    await tab.evaluate(`window.kit.receive(${JSON.stringify(links)}) ?? true`)
    await click(tab, '.kit-settings')
    await click(tab, {
      sel: '[data-setting="parts-of-the-sound"] .kit-option',
      text: 'Middle, sides'
    })
    await STEPS.key(tab, ['Escape'])
    // The other's middle three fifths up, and its sides two.
    const beside = noted(-96, -96, {
      parted: { eq: ours },
      beside: [{ peer: '1', levels: levels(-20), parted: [levels(-24), levels(-48)] }]
    })
    for (let i = 0; i < 60; i++) await hearIt(tab, beside)
    assert.is(await text(tab, said),
      'The line is Bass, Undertow, the dots its sides')
    assert.true(await tab.evaluate(`(() => {
      const one = document.querySelector('${said}')
      return one.scrollWidth <= one.clientWidth
    })()`), 'all of it is read')
    const [first, second] = [await lit(tab, 0.6), await lit(tab, 0.4)]
    assert.true(first > 0.95, `a whole line: ${first}`)
    assert.true(second > 0.2 && second < 0.8, `a dotted one: ${second}`)

    // The fourth band follows the level: set to the sidechain, chosen.
    await STEPS.set(tab, ['eq4_keyed', 1])
    for (let i = 0; i < 3; i++) {
      await click(tab, '.kit-eq-round[aria-label="The band after"]')
    }
    const keyed = noted(-120, -120, {
      parted: { eq: [...ours, levels(-24), levels(-48)] }
    })
    keyed.around.eq.push(levels(-20))
    await hearIt(tab, keyed)
    assert.is(await text(tab, said),
      'The stepped line is the sidechain, the dots its sides')
    const [key, its] = [await lit(tab, 0.6), await lit(tab, 0.4)]
    assert.true(key > 0.95, `a whole line: ${key}`)
    assert.true(its > 0.2 && its < 0.8, `a dotted one: ${its}`)
  })
})

test('a threshold is put where the loudest moves the band and the usual does not', (assert) => {
  const hits = (quiet, loud) => Array.from({ length: 100 }, (_, i) =>
    (i % 10 ? quiet : loud))
  const cases = [
    ['hits over what is quiet', hits(-60, -20), { reach: 12 }, -32],
    ['a sound that moves little', hits(-30, -24), { reach: 12 }, -30],
    ['a steady one', hits(-25, -25), { reach: 12 }, -25],
    ['silence between is nothing', [...hits(-60, -20), ...Array(900).fill(null)],
      { reach: 6 }, -26],
    ['for what is quiet', hits(-20, -60), { reach: 12, below: true }, -48],
    ['too little', hits(-20, -60).slice(0, 14), { reach: 12 }, null]
  ]
  cases.forEach(([name, levels, how, want]) =>
    assert.is(eqFound(levels, how), want, name))
})

test('a band goes both ways in a press, and is one band', async (assert) => {
  const fields = ['on', 'hz', 'q', 'gain', 'shape', 'place', 'follows',
    'threshold', 'range', 'reach', 'attack', 'release', 'below', 'bypass']
  const band = async (tab, n) => Object.fromEntries(await Promise.all(
    fields.map(async (field) => [field, await eqValue(tab, `eq${n}_${field}`)])))
  const lit = (tab) => tab.evaluate(
    "document.querySelector('.kit-eq-row .kit-eq-select').textContent")
  const way = (tab) => tab.evaluate(
    "document.querySelector('.kit-eq-values .kit-chosen').textContent")
  // The range that is shown.
  const shown = (tab) => tab.evaluate(`document.querySelectorAll(
    '.kit-eq-values .kit-setting .kit-number')[1].textContent`)
  const press = async (tab, key) => {
    await tab.evaluate(
      "document.querySelector('.kit-eq-picture').focus() ?? true")
    for (const type of ['keyDown', 'keyUp']) {
      await tab.send('Input.dispatchKeyEvent', { type, key, code: key })
    }
    await settle(tab)
  }
  await onEq([
    ['set', 'eq2_follows', 1],
    ['set', 'eq2_range', -9],
    ['set', 'eq2_attack', 30],
    ['click', '.kit-eq-round[aria-label="The band after"]'],
    ['click', { sel: '.kit-eq-row .kit-option', text: 'Level' }]
  ], async (tab) => {
    assert.true(await tab.evaluate(`(() => {
      const [button, title] = ['.kit-eq-other', '.kit-title:has(.kit-eq-other)']
        .map((sel) => document.querySelector(sel).getBoundingClientRect())
      return title.height < 1.5 * button.height
    })()`), 'beside the name and not under it')
    const was = await band(tab, 2)
    const said = await lit(tab)
    const other = Number(said.match(/of (\d+)/)[1]) + 1
    await click(tab, '.kit-eq-other')
    await settle(tab)
    assert.is(await lit(tab), said, 'no more bands than there were')
    assert.deepEqual(await band(tab, 2), was, 'the first is let be')
    // The first there was room for, on the same pitch, as wide, from the
    // same threshold, by as much the other way, and with no gain itself.
    const one = await band(tab, other)
    const range = (v) => Math.round((v * 2 - 1) * 1000)
    assert.is(range(one.range), -range(was.range))
    assert.is(one.below, 1 - was.below)
    assert.is(one.gain, 0.5)
    const same = ({ gain, range, below, ...rest }) => rest
    assert.deepEqual(same(one), same(was))
    // The new way is shown, and choosing the other shows that and moves
    // nothing.
    assert.is((await eqTitles(tab)).at(-1), 'Moves when')
    assert.deepEqual([await way(tab), await shown(tab)], ['Under', '9.0'])
    assert.deepEqual(await tab.evaluate(spills), [])
    await click(tab, '.kit-eq-values .kit-chooser')
    await click(tab, { sel: '.kit-pop [role="menuitem"]', text: 'Over' })
    await settle(tab)
    assert.deepEqual([await way(tab), await shown(tab)], ['Over', '-9.0'])
    assert.deepEqual(await band(tab, other), one)
    assert.deepEqual(await band(tab, 2), was)

    // What it is, both are: its pitch by the keys, and off by its button.
    await press(tab, 'ArrowRight')
    const [a, b] = [await band(tab, 2), await band(tab, other)]
    assert.true(a.hz > was.hz)
    assert.is(b.hz, a.hz)
    assert.is(await lit(tab), said)
    await press(tab, 'ArrowUp')
    assert.true((await band(tab, 2)).gain > was.gain)
    assert.is((await band(tab, other)).gain, 0.5, 'one gain, the first has')
    await tab.evaluate('window.kit.session.undo() ?? true')
    await tab.evaluate('window.kit.session.undo() ?? true')
    await settle(tab)
    assert.is((await band(tab, 2)).hz, was.hz)
    // By the mouse too: dragged across, and its width by the wheel.
    const box = await tab.evaluate(`(() => {
      const r = document.querySelector('.kit-eq-picture')
        .getBoundingClientRect()
      return { x: r.left, y: r.top, width: r.width, height: r.height }
    })()`)
    const at = { x: box.x + SECOND[0] * box.width, y: box.y + SECOND[1] * box.height }
    await tab.send('Input.dispatchMouseEvent',
      { type: 'mouseWheel', ...at, deltaX: 0, deltaY: -120 })
    await settle(tab)
    const wide = await band(tab, 2)
    assert.not(wide.q, was.q)
    assert.is((await band(tab, other)).q, wide.q)
    await pointer(tab, 'mousePressed', at)
    await pointer(tab, 'mouseMoved', { x: at.x + 40, y: at.y })
    await pointer(tab, 'mouseReleased', { x: at.x + 40, y: at.y })
    await settle(tab)
    const far = await band(tab, 2)
    assert.true(far.hz > was.hz)
    assert.is((await band(tab, other)).hz, far.hz)
    assert.is(await lit(tab), said)
    await click(tab, '.kit-eq-switch')
    await settle(tab)
    assert.is((await band(tab, 2)).bypass, 1)
    assert.is((await band(tab, other)).bypass, 1)
    await click(tab, '.kit-eq-switch')
    await settle(tab)

    // Without the way that is shown, and that taken back; then taken away
    // whole.
    await click(tab, '.kit-eq-oneway')
    await settle(tab)
    assert.is((await band(tab, other)).on, 0)
    const left = await band(tab, 2)
    assert.deepEqual([left.range, left.below], [one.range, one.below])
    assert.is(await way(tab), 'Under')
    await click(tab, '.kit-undo')
    await settle(tab)
    assert.is((await band(tab, other)).on, 1)
    await click(tab, '.kit-eq-round[aria-label="Take this band away"]')
    await settle(tab)
    assert.is((await band(tab, 2)).on, 0)
    assert.is((await band(tab, other)).on, 0)
  })
})

test('the longest linear phase is one more of its lengths', async (assert) => {
  await onEq([
    ['set', 'eq_phase', 2],
    ['set', 'eq_length', 2],
    ['click', '.kit-eq-phase']
  ], async (tab) => {
    const pill = () => text(tab, '.kit-eq-phase')
    const lit = () => tab.evaluate(`[...document.querySelectorAll(
      '.kit-eq-panel .kit-eq-group')]
      .find((group) => group.textContent.startsWith('Length'))
      .querySelector('[aria-pressed="true"]').textContent`)
    const press = async (name) => {
      await click(tab, { sel: '.kit-eq-panel .kit-option', text: name })
      await settle(tab)
    }
    const both = async () => [
      await eqValue(tab, 'eq_length'), await eqValue(tab, 'eq_longest')]
    assert.is(await lit(), '170 ms')
    await press('1.5 s')
    assert.deepEqual([await lit(), await pill()], ['1.5 s', 'Linear, 1.5 s'])
    assert.deepEqual(await both(), [0.5, 1])
    // Any other lets go of it, and one step takes both back.
    await press('680 ms')
    assert.deepEqual([await lit(), await pill()], ['680 ms', 'Linear, 680 ms'])
    assert.deepEqual(await both(), [1, 0])
    await undo(tab)
    await settle(tab)
    assert.deepEqual(await both(), [0.5, 1])
    assert.is(await lit(), '1.5 s')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a mixed phase has shorter lengths in the place of the long ones', async (assert) => {
  await onEq([
    ['set', 'eq_phase', 2],
    ['set', 'eq_length', 3],
    ['click', '.kit-eq-phase']
  ], async (tab) => {
    const pill = () => text(tab, '.kit-eq-phase')
    const shown = `[...document.querySelectorAll('.kit-eq-panel .kit-eq-group')]
      .filter((group) => group.checkVisibility() &&
        group.querySelector('.kit-title').textContent === 'Length')`
    const row = () => tab.evaluate(`${shown}.map((group) =>
      [...group.querySelectorAll('.kit-option')].map((one) =>
        (one.getAttribute('aria-pressed') === 'true' ? '*' : '') +
        one.textContent))`)
    const press = async (name) => {
      await tab.evaluate(`[...${shown}[0].querySelectorAll('.kit-option')]
        .find((one) => one.textContent === '${name}').click()`)
      await settle(tab)
    }
    const linear = ['40 ms', '85 ms', '170 ms', '*340 ms', '680 ms', '1.5 s']
    assert.deepEqual(await row(), [linear])
    // The long one it is set to is still there, as the last.
    await STEPS.set(tab, ['eq_linear_from', 4])
    await settle(tab)
    const short = ['1 ms', '2 ms', '5 ms', '10 ms', '20 ms', '40 ms']
    assert.deepEqual(await row(), [[...short, '*340 ms']])
    assert.is(await pill(), 'Mixed, 340 ms')
    await press('5 ms')
    assert.is(await pill(), 'Mixed, 5 ms')
    assert.deepEqual(await row(),
      [['1 ms', '2 ms', '*5 ms', '10 ms', '20 ms', '40 ms', '340 ms']])
    assert.deepEqual(await tab.evaluate(spills), [])
    // Every band linear again is as long as it was.
    await STEPS.set(tab, ['eq_linear_from', 0])
    await settle(tab)
    assert.deepEqual([await row(), await pill()], [[linear], 'Linear, 340 ms'])
    await STEPS.set(tab, ['eq_linear_from', 4])
    await settle(tab)
    // The shortest linear phase has is both's, and one step to undo.
    await press('40 ms')
    assert.deepEqual([await row(), await pill()],
      [[[...short.slice(0, 5), '*40 ms', '85 ms']], 'Mixed, 40 ms'])
    await undo(tab)
    await settle(tab)
    assert.is(await pill(), 'Mixed, 5 ms')
  })
})

test('a render can be longer than what is played', async (assert) => {
  await onEq([
    ['set', 'eq_phase', 2],
    ['set', 'eq_length', 2],
    ['click', '.kit-eq-phase']
  ], async (tab) => {
    const pill = () => text(tab, '.kit-eq-phase')
    const group = `[...document.querySelectorAll('.kit-eq-panel .kit-eq-group')]
      .find((group) => group.textContent.startsWith('Length of a render'))`
    const off = () => tab.evaluate(`${group}.dataset.off`)
    const press = (name) => tab.evaluate(`[...${group}
      .querySelectorAll('.kit-option')]
      .find((one) => one.textContent === '${name}').click()`)
    const set = async (key, value) => {
      await STEPS.set(tab, [key, value])
      await settle(tab)
    }
    assert.is(await off(), 'false')
    // Every choice is whole, and the panel leaves its pill in sight.
    assert.deepEqual(await tab.evaluate(`(() => {
      const box = (el) => el.getBoundingClientRect()
      const panel = box(document.querySelector('.kit-eq-panel'))
      const cut = [...document.querySelectorAll('.kit-eq-panel .kit-option')]
        .filter((el) => box(el).right > panel.right - 8 ||
          box(el).bottom > panel.bottom)
        .map((el) => el.textContent)
      const pill = box(document.querySelector('.kit-eq-phase'))
      return [cut, panel.top >= pill.bottom]
    })()`), [[], true])
    await press('1.5 s')
    await settle(tab)
    // What is played is as late as it was.
    assert.deepEqual([await eqValue(tab, 'eq_render_length'), await pill()],
      [1, 'Linear, 170 ms'])
    assert.deepEqual(await tab.evaluate(spills), [])
    // A render that is as playing has no use for it, nor have filters.
    await set('eq_render', 1)
    assert.is(await off(), 'true')
    await set('eq_render', 0)
    await set('eq_phase', 0)
    assert.is(await off(), 'true')
  })
})

test('a band both ways without its second way is as it was', async (assert) => {
  await onEq([
    ['set', 'eq2_follows', 1],
    ['set', 'eq2_range', -9],
    ['click', '.kit-eq-round[aria-label="The band after"]'],
    ['click', { sel: '.kit-eq-row .kit-option', text: 'Level' }],
    ['click', '.kit-eq-other'],
    ['click', '.kit-eq-oneway']
  ], async (tab) => {
    await settle(tab)
    assert.is(await eqValue(tab, 'eq2_on'), 1)
    assert.is(await eqValue(tab, 'eq2_below'), 0)
    assert.true(await eqValue(tab, 'eq2_range') < 0.5)
    assert.is(await tab.evaluate(
      "document.querySelector('.kit-eq-other').checkVisibility()"), true)
  })
})

test('a band shows how loud what it hears is and finds its threshold from it', async (assert) => {
  const finder = '.kit-eq-find'
  const mark = (tab) => tab.evaluate(`(() => {
    const el = document.querySelector('.kit-line-heard')
    return el.hidden ? null : Number(el.style.getPropertyValue('--heard'))
  })()`)
  const hears = (db, more = {}) => noted(-48, -48,
    { level: { set: 'eq', band: 2, db, ...more } })
  const plays = (tab, n) => tab.evaluate(`(() => {
    for (let i = 0; i < ${n}; i++) {
      window.kit.receive({ ...${JSON.stringify(hears(0))},
        level: { set: 'eq', band: 2, db: i % 10 ? -60 : -20 } })
    }
    return true
  })()`)
  await onEq([
    ['set', 'eq2_follows', 1],
    ['click', '.kit-eq-round[aria-label="The band after"]'],
    ['click', { sel: '.kit-eq-row .kit-option', text: 'Level' }]
  ], async (tab) => {
    const asked = async () => (await posted(tab))
      .filter((m) => m.type === 'level').map(({ set, band }) => [set, band])
    assert.deepEqual((await asked()).at(-1), ['eq', 2])
    assert.is(await mark(tab), null, 'nothing is heard yet')
    // -80 to 12 is the whole of the line.
    await hearIt(tab, hears(-34))
    assert.is(await mark(tab), 0.5)
    await hearIt(tab, hears(-10, { band: 3 }))
    assert.is(await mark(tab), 0.5, 'another band is not this one')
    await hearIt(tab, hears(null))
    assert.is(await mark(tab), null)

    const before = await eqValue(tab, 'eq2_threshold')
    await click(tab, finder)
    assert.is(await text(tab, '.kit-eq-finds'), '6 s')
    await plays(tab, 90)
    await settle(tab)
    assert.is(await text(tab, '.kit-eq-finds'), '3 s')
    assert.is(await eqValue(tab, 'eq2_threshold'), before, 'not yet')
    await plays(tab, 90)
    await settle(tab)
    assert.is(await pressed(tab, finder), 'false')
    assert.is(await text(tab, '.kit-eq-finds'), '')
    // Twelve under the hits, which is its reach.
    const plain = (await eqValue(tab, 'eq2_threshold')) * 92 - 80
    assert.true(Math.abs(plain + 32) < 0.1, `${plain}`)
    await click(tab, '.kit-undo')
    assert.is(await eqValue(tab, 'eq2_threshold'), before, 'one step back')

    // Left for another band before it is done, nothing is moved.
    await click(tab, finder)
    await plays(tab, 90)
    await click(tab, { sel: '.kit-eq-row .kit-option', text: 'Band' })
    await plays(tab, 180)
    assert.is(await eqValue(tab, 'eq2_threshold'), before)
    assert.deepEqual((await asked()).at(-1), ['eq', 0])
  })
})

test('a threshold goes on finding itself until somebody takes hold of it', async (assert) => {
  const keeper = '.kit-eq-keeps'
  // The one number that is seen.
  const says = (tab) => tab.evaluate(`[...document.querySelectorAll(
    '.kit-setting[data-finds] .kit-value')]
    .filter((el) => el.checkVisibility()).map((el) => el.textContent).join()`)
  const plays = (tab, found) => hearIt(tab, noted(-48, -48, {
    level: { set: 'eq', band: 2, db: -20, ...(found ? { found } : {}) }
  }))
  const filled = (tab) => tab.evaluate(`(() => {
    const line = document.querySelector('.kit-setting[data-finds] .kit-line')
    const wide = (el) => el.getBoundingClientRect().width
    return Math.round(100 * wide(line.firstChild) / wide(line)) / 100
  })()`)
  const plain = async (tab) =>
    Math.round(((await eqValue(tab, 'eq2_threshold')) * 92 - 80) * 10) / 10
  await onEq([
    ['set', 'eq2_follows', 1],
    ['click', '.kit-eq-round[aria-label="The band after"]'],
    ['click', { sel: '.kit-eq-row .kit-option', text: 'Level' }]
  ], async (tab) => {
    const was = await plain(tab)
    assert.is(await pressed(tab, keeper), 'false')
    await click(tab, keeper)
    assert.is(await eqValue(tab, 'eq2_finds'), 1)
    assert.is(await says(tab), 'Listening')
    assert.is(await filled(tab), 0)
    await plays(tab, -34)
    assert.is(await says(tab), '-34.0 dB')
    assert.is(await filled(tab), 0.5)
    assert.is(await plain(tab), was, 'what it was set to is kept')
    assert.deepEqual(await tab.evaluate(spills), [])
    // Finding it once has no place beside that.
    assert.false(await tab.evaluate(
      'document.querySelector(".kit-eq-find").checkVisibility()'))

    // Off again by its button, it is left where it had got to, and that is
    // one step.
    await click(tab, keeper)
    assert.is(await eqValue(tab, 'eq2_finds'), 0)
    assert.is(await plain(tab), -34)
    assert.is(await says(tab), '-34.0 dB')
    await click(tab, '.kit-undo')
    assert.deepEqual([await eqValue(tab, 'eq2_finds'), await plain(tab)],
      [1, was])

    // Moved by a key, it is moved from there and is by hand.
    await plays(tab, -30)
    await tab.evaluate(
      'document.querySelector(".kit-setting[data-finds] .kit-scrub").focus()')
    for (const type of ['keyDown', 'keyUp']) {
      await tab.send('Input.dispatchKeyEvent',
        { type, key: 'ArrowUp', code: 'ArrowUp' })
    }
    await settle(tab)
    assert.is(await eqValue(tab, 'eq2_finds'), 0)
    const now = await plain(tab)
    assert.true(now > -30 && now < -27, `${now}`)
  })
})

test('the sidechain is drawn while a band that listens to it is chosen', async (assert) => {
  const said = '.kit-eq-said'
  const heard = noted(-120, -120,
    { followed: Array.from({ length: 48 }, () => -24) })
  await onEq([], async (tab) => {
    // The fourth band follows the level: set to the sidechain, chosen.
    await STEPS.set(tab, ['eq4_keyed', 1])
    await hearIt(tab, heard)
    assert.true(await tab.evaluate(
      `document.querySelector('${said}').hidden`), 'another is chosen')
    const line = () => inkAt(tab, 0.6, [0.6])
    assert.is((await line())[0], 0)
    for (let i = 0; i < 3; i++) {
      await click(tab, '.kit-eq-round[aria-label="The band after"]')
    }
    await hearIt(tab, heard)
    assert.is(await text(tab, said), 'The stepped line is the sidechain')
    assert.true((await line())[0] > 60)
    await hearIt(tab, noted(-120, -120,
      { followed: Array.from({ length: 48 }, () => -120) }))
    assert.is(await text(tab, said), 'The sidechain is silent')
  })
})

test('another of our plugins can be drawn beside the sound, lit where the two are as loud', async (assert) => {
  const said = '.kit-eq-said'
  const word = { sel: '.kit-eq-words button', text: 'Another track' }
  const peer = (uid, track) => ({ uid, name: 'Undertow', track, keys: {} })
  const links = { type: 'links', me: '9', peers: [peer('1', 'Bass'), peer('2', 'Keys')] }
  const levels = (db) => Array.from({ length: 160 }, () => db * 10)
  // Ours stands half way up. The other end says who it is by its number.
  const heard = (db) => noted(-48, -48, {
    beside: [{ peer: '1', ...(db === null ? {} : { levels: levels(db) }) }]
  })
  await onEq([], async (tab) => {
    await tab.evaluate(`window.kit.receive(${JSON.stringify(links)}) ?? true`)
    await hearIt(tab, noted(-48, -48))
    const alone = (await inkAt(tab, 0.301, [0.2]))[0]
    await click(tab, word)
    await click(tab, { sel: '.kit-pop button', text: 'Bass, Undertow' })
    const asked = (await posted(tab)).filter((m) => m.type === 'beside')
    assert.deepEqual(asked.map((m) => m.peer), ['1'])
    await hearIt(tab, heard(null))
    assert.is(await text(tab, said), 'Waiting for Bass, Undertow')
    await hearIt(tab, heard(-24))
    assert.is(await text(tab, said), 'The line is Bass, Undertow')
    // Its line stands over ours, which is as it was.
    assert.true((await inkAt(tab, 0.301, [0.6]))[0] > 60, 'the line')
    assert.true(Math.abs((await inkAt(tab, 0.301, [0.2]))[0] - alone) < 4)
    for (let i = 0; i < 20; i++) await hearIt(tab, heard(-48))
    assert.true((await inkAt(tab, 0.301, [0.2]))[0] > alone + 40, 'lit')
    await hearIt(tab, heard(-120))
    assert.is(await text(tab, said), 'Bass, Undertow is silent')
    // A project opened before the other is says whose it waits for.
    await hearIt(tab, noted(-48, -48, {
      beside: [{ peer: '0', away: { called: '', track: 'Kick', name: 'Drum' } }]
    }))
    assert.is(await text(tab, said), 'Kick, Drum is not open yet')
    await click(tab, word)
    assert.is(await tab.evaluate("[...document.querySelectorAll('.kit-pop " +
      "button')].at(-1).textContent"), 'Kick, Drum, not open yet')
    await click(tab, { sel: '.kit-pop button', text: 'Kick' })
    assert.is((await posted(tab)).filter((m) => m.type === 'beside')
      .at(-1).less, 0, 'pressing it lets go of it')
    await hearIt(tab, heard(-120))
    await click(tab, word)
    await click(tab, { sel: '.kit-pop button', text: 'Nothing beside it' })
    await hearIt(tab, noted(-48, -48))
    assert.true(await tab.evaluate(
      `document.querySelector('${said}').hidden`))
    assert.is((await posted(tab)).filter((m) => m.type === 'beside')
      .at(-1).peer, null)
  })
})

test('up to four others can be drawn at once, each its own kind of line', async (assert) => {
  const word = { sel: '.kit-eq-words button', text: 'Another track' }
  const names = ['Bass', 'Keys', 'Drums', 'Voice', 'Pad']
  const links = {
    type: 'links',
    me: '9',
    peers: names.map((track, i) =>
      ({ uid: String(i + 1), name: 'Undertow', track, keys: {} }))
  }
  const levels = (db) => Array.from({ length: 160 }, () => db * 10)
  const said = `[...document.querySelectorAll('.kit-eq-besides > span')]
    .map((one) => [one.textContent, one.dataset.why, one.querySelector('line')
      .getAttribute('stroke-dasharray')])`
  // How much of a row of the picture is lit.
  const lit = (tab, up) => tab.evaluate(`(() => {
    const c = document.querySelector('${EQ_GLASS}:not([hidden]) canvas')
    const y = Math.round((1 - ${up}) * c.height)
    const one = c.getContext('2d').getImageData(0, y - 2, c.width, 5).data
    const on = Array.from({ length: c.width }, (_, x) =>
      [0, 1, 2, 3, 4].some((k) => one[(k * c.width + x) * 4 + 3] > 90))
    return on.filter(Boolean).length / on.length
  })()`)
  await onEq([], async (tab) => {
    await tab.evaluate(`window.kit.receive(${JSON.stringify(links)}) ?? true`)
    const choose = async (name) => {
      await click(tab, word)
      await click(tab, { sel: '.kit-pop button', text: name })
    }
    await hearIt(tab, noted(-96, -96))
    for (const name of names.slice(0, 4)) await choose(`${name}, Undertow`)
    const asked = (await posted(tab)).filter((m) => m.type === 'beside')
    assert.deepEqual(asked.map(({ peer, more }) => [peer, more]),
      [['1', true], ['2', true], ['3', true], ['4', true]])
    // There is no room for a fifth.
    await click(tab, word)
    assert.deepEqual(await tab.evaluate(
      `[...document.querySelectorAll('.kit-pop button:disabled')]
        .map((one) => one.textContent)`), ['Pad, Undertow'])
    await STEPS.key(tab, ['Escape'])

    const beside = [
      { peer: '1', levels: levels(-20) },
      { peer: '2', levels: levels(-42) },
      { peer: '3', levels: levels(-120) },
      { peer: '0', away: { called: '', track: 'Kick', name: 'Drum' } }
    ]
    const heard = noted(-96, -96, { beside })
    for (let i = 0; i < 60; i++) await hearIt(tab, heard)
    assert.deepEqual(await tab.evaluate(said), [
      ['Bass', 'false', ''],
      ['Keys', 'false', '11 4'],
      ['Drums, silent', 'true', '11 4 1 4'],
      ['Kick, not open yet', 'true', '1 3.5']
    ])
    assert.deepEqual(await tab.evaluate(spills), [])
    const at = (db) => 0.8 * (1 + db / 96)
    const [whole, dashed] = [await lit(tab, at(-20)), await lit(tab, at(-42))]
    assert.true(whole > 0.95, `a whole line: ${whole}`)
    assert.true(dashed > 0.5 && dashed < 0.92, `a dashed one: ${dashed}`)
    // Ours is lit where any one of them is as loud.
    const low = noted(-42, -42, { beside })
    const alone = noted(-42, -42, { beside: beside.slice(2) })
    for (let i = 0; i < 30; i++) await hearIt(tab, alone)
    const dim = (await inkAt(tab, 0.301, [0.2]))[0]
    for (let i = 0; i < 30; i++) await hearIt(tab, low)
    const bright = (await inkAt(tab, 0.301, [0.2]))[0]
    assert.true(bright > dim + 40, `lit: ${bright} over ${dim}`)

    // One is let go of by itself, and what is left is said as one is.
    await tab.evaluate('window.posted.length = 1')
    await choose('Keys, Undertow')
    assert.deepEqual((await posted(tab)).filter((m) => m.type === 'beside')
      .map(({ less }) => less), [1])
    await hearIt(tab, noted(-96, -96, { beside: beside.slice(0, 1) }))
    assert.is(await text(tab, '.kit-eq-said'), 'The line is Bass, Undertow')
    assert.deepEqual(await tab.evaluate(said), [])
  })
})

// ---- a tone matched to another's

// A quarter of a second of a sound going in and coming out, and what is
// on the sidechain, each as dB at a pitch.
const tuned = (before, after, key) => (_, k) => ({
  type: 'signal',
  rate: 48000,
  at: k * 12000,
  scale: 16384,
  input: [0],
  output: [0],
  around: {
    eq: [before, after, ...(key ? [key] : [])].map((of) =>
      Array.from({ length: 160 }, (_, i) =>
        Math.round(10 * of(20 * 1000 ** ((i + 0.5) / 160)))))
  }
})
const heardFor = async (tab, seconds, ...sounds) => {
  const run = Array.from({ length: seconds * 4 }, tuned(...sounds))
  await tab.evaluate(`${JSON.stringify(run)}.forEach((msg) =>
    window.kit.receive(msg)) ?? true`)
  await settle(tab)
}
const plainSong = (hz) => -30 - 3 * Math.log2(hz / 100)
// The same 9 dB louder, and 6 dB up round 1 kHz.
const fuller = (hz) => plainSong(hz) + 9 +
  6 * Math.exp(-((Math.log2(hz / 1000) / 0.8) ** 2))
const MATCHER = { sel: '.kit-eq-words button', text: 'Match tone' }
const HEARS = (text) => ({ sel: '.kit-eq-heard .kit-option', text })
const toneSaid = (tab) => text(tab, '.kit-eq-tone-said')
const bandsOn = (tab) => tab.evaluate(`(() => {
  const { params, values } = window.kit.store.get()
  return params.filter((p, i) => /^eq\\d+_on$/.test(p.key) && values[i])
    .length
})()`)

test('a tone is matched to the sidechain with bands placed as one step', async (assert) => {
  await onEq([['click', MATCHER]], async (tab) => {
    assert.is(await toneSaid(tab), 'Hear what it is to sound like')
    assert.true(await attr(tab, '.kit-eq-place', 'disabled') !== null)
    const before = await bandsOn(tab)
    await click(tab, HEARS('Sidechain'))
    // Nothing on it is said, and is not taken for a sound.
    await heardFor(tab, 2, plainSong, plainSong)
    assert.is(await toneSaid(tab), 'The sidechain is silent')
    await heardFor(tab, 3, plainSong, plainSong, fuller)
    await click(tab, HEARS('Sidechain'))
    assert.is(await attr(tab, '.kit-eq-heard .kit-option', 'aria-pressed'),
      'false')
    assert.true(/^Within 0\.\d dB/.test(await toneSaid(tab)),
      await toneSaid(tab))
    assert.is(await bandsOn(tab), before, 'nothing is placed yet')
    // Said as the picture is drawn, which is a frame after the press.
    await settle(tab)
    assert.true(/dotted line/.test(
      await attr(tab, EQ_GLASS, 'aria-description')))
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])

    await click(tab, '.kit-eq-place')
    const placed = await bandsOn(tab) - before
    assert.true(placed > 0 && placed <= 6, `${placed} placed`)
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-eq-place")'), null, 'and it is done')
    // Together they lift 1 kHz over 100 Hz by what was asked, however
    // much louder the other was.
    const lift = await tab.evaluate(`(async () => {
      const { eqCurve } = await import('./kit/kit.js')
      const { params, values } = window.kit.store.get()
      const of = (key) => {
        const i = params.findIndex((p) => p.key === key)
        const [p, v] = [params[i], values[i]]
        return p.kind === 'list'
          ? Math.round(v * p.steps)
          : p.lo + (p.hi - p.lo) * v ** p.skew
      }
      const bands = Array.from({ length: 24 }, (_, n) => n + 1)
        .filter((n) => n > ${before} && params.some((p) =>
          p.key === 'eq' + n + '_on'))
        .map((n) => ({
          on: of('eq' + n + '_on') === 1, shape: of('eq' + n + '_shape'),
          hz: of('eq' + n + '_hz'), gain: of('eq' + n + '_gain'),
          q: of('eq' + n + '_q'), slope: of('eq' + n + '_slope') + 6
        }))
      return eqCurve(bands, 1000) - eqCurve(bands, 100)
    })()`)
    assert.true(Math.abs(lift - 6) < 0.5, `${lift} dB`)

    await tab.evaluate('window.kit.session.undo()')
    assert.is(await bandsOn(tab), before, 'one undo takes them all away')
  })
})

test('what came in here a moment ago can be what a tone is matched to', async (assert) => {
  await onEq([['click', MATCHER]], async (tab) => {
    await click(tab, HEARS('This input'))
    // What comes in is what counts: the bands are no part of it.
    await heardFor(tab, 3, fuller, plainSong)
    await click(tab, HEARS('Hear'))
    assert.is(await toneSaid(tab), 'Play this sound')
    await heardFor(tab, 3, fuller, plainSong)
    await click(tab, HEARS('Hear'))
    assert.true(/^Within/.test(await toneSaid(tab)))
    // The bands there are, moved, are another sound to be heard.
    await STEPS.set(tab, ['eq2_gain', 3])
    await settle(tab)
    assert.is(await toneSaid(tab), 'Then hear this sound')
    // Left and come back to, what was heard to be like is still there.
    await STEPS.key(tab, ['Escape'])
    assert.is(await eqBandSaid(tab), 'Band 1 of 5')
    await click(tab, MATCHER)
    assert.is(await toneSaid(tab), 'Then hear this sound')
    assert.is(await text(tab, '.kit-eq-heard .kit-value'), '3 s heard')
  })
})

// Lets a WAV go on the window: `seconds` of a hiss at 48 kHz, whose top
// half is turned down by `soft`, both sides alike.
const letsHiss = (tab, name, seconds, soft, loud = 9000) => tab.evaluate(`(() => {
  const frames = ${seconds * 48000}
  const view = new DataView(new ArrayBuffer(44 + frames * 2))
  const word = (at, text) => [...text].forEach((c, i) =>
    view.setUint8(at + i, c.charCodeAt(0)))
  word(0, 'RIFF'); view.setUint32(4, 36 + frames * 2, true)
  word(8, 'WAVEfmt '); view.setUint32(16, 16, true)
  view.setUint16(20, 1, true); view.setUint16(22, 1, true)
  view.setUint32(24, 48000, true); view.setUint32(28, 96000, true)
  view.setUint16(32, 2, true); view.setUint16(34, 16, true)
  word(36, 'data'); view.setUint32(40, frames * 2, true)
  let [seed, was] = [1, 0]
  for (let i = 0; i < frames; i++) {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0
    const now = seed / 2 ** 32 - 0.5
    was += (1 - ${soft}) * (now - was)
    view.setInt16(44 + i * 2, ${loud} * was, true)
  }
  const dataTransfer = new DataTransfer()
  dataTransfer.items.add(new File([view.buffer], ${JSON.stringify(name)},
    { type: 'audio/wav' }))
  const go = (type) => document.querySelector('.kit-glass').dispatchEvent(
    new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer }))
  go('dragenter')
  const over = [...document.querySelectorAll('.kit-drop')]
    .filter((el) => !el.hidden).map((el) => el.textContent)
  go('drop')
  return over
})()`)
// Until the sheet no longer says it is reading.
const toneRead = async (tab) => {
  for (let k = 0; k < 100; k++) {
    await settle(tab)
    const said = await toneSaid(tab)
    if (!/^Reading/.test(said)) return said
  }
  return 'still reading'
}

test('a song let go of on the window is what a tone is matched to', async (assert) => {
  await onEq([], async (tab) => {
    const long = 'A very long name of a song that somebody mixed in the ' +
      'autumn, the second of the two.wav'
    assert.deepEqual(await letsHiss(tab, long, 5, 0.6),
      ['Let go to match its tone'])
    // It opens what it is for, and says whose tone it has.
    assert.true(/^A very long name of a song.*: now hear this sound$/.test(
      await toneRead(tab)), await toneSaid(tab))
    assert.is(await text(tab, '.kit-eq-heard .kit-value'), '5 s heard')
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    // No pill is on another.
    const pills = await tab.evaluate(`[...document.querySelectorAll(
      '.kit-eq-heard .kit-option')].map((el) => {
        const { left, right } = el.getBoundingClientRect()
        return [left, right]
      })`)
    assert.is(pills.length, 4)
    pills.slice(1).forEach(([left], i) => assert.true(left > pills[i][1]))
    await click(tab, HEARS('Hear'))
    await heardFor(tab, 3, plainSong, plainSong)
    await click(tab, HEARS('Hear'))
    assert.true(/^Within/.test(await toneSaid(tab)))
    // Left and come back to, it is there with its name; another sound
    // heard is not called by it.
    await STEPS.key(tab, ['Escape'])
    await click(tab, MATCHER)
    assert.true(/^A very long/.test(await toneSaid(tab)))
    await click(tab, HEARS('This input'))
    await heardFor(tab, 2, fuller, plainSong)
    await click(tab, HEARS('This input'))
    assert.is(await toneSaid(tab), 'Then hear this sound')
  })
})

// The same with the middle and the sides of each way beside it, and the left
// and the right: what each of [before, after, key] is, as [middle, sides] or
// with those two after them.
const tunedWide = (...ways) => (_, k) => {
  const levels = (of) => Array.from({ length: 160 }, (_, i) =>
    Math.round(10 * of(20 * 1000 ** ((i + 0.5) / 160))))
  return {
    ...tuned(...ways.map(([mid]) => mid))(_, k),
    halves: ways.map((parts) => [...parts, parts[0], parts[0]].slice(0, 4)
      .map(levels))
  }
}
const heardWide = async (tab, seconds, ...ways) => {
  const run = Array.from({ length: seconds * 4 }, tunedWide(...ways))
  await tab.evaluate(`${JSON.stringify(run)}.forEach((msg) =>
    window.kit.receive(msg)) ?? true`)
  await settle(tab)
}
// The parts the bands past the first `before` are on, by name.
const partsPlaced = (tab, before) => tab.evaluate(`(() => {
  const { params, values } = window.kit.store.get()
  const plain = (key) => {
    const i = params.findIndex((p) => p.key === key)
    return Math.round(values[i] * params[i].steps)
  }
  return Array.from({ length: 24 }, (_, n) => 'eq' + (n + 1) + '_')
    .slice(${before}).filter((key) => params.some((p) =>
      p.key === key + 'on') && plain(key + 'on'))
    .map((key) => ['Both', 'Left', 'Right', 'Mid', 'Side'][plain(key + 'place')])
})()`)

const matchBy = async (tab, name) => {
  await click(tab, '.kit-eq-halves')
  await click(tab, { sel: '.kit-pop [role="menuitem"]', text: name })
  await settle(tab)
}

test('the left and the right can be matched each by itself', async (assert) => {
  // The right of the other has more top, and its left is as this is.
  const airy = (hz) => plainSong(hz) + 6 / (1 + (4000 / hz) ** 4)
  const plain = [plainSong, plainSong, plainSong, plainSong]
  await onEq([['click', MATCHER]], async (tab) => {
    const before = await bandsOn(tab)
    await click(tab, HEARS('Sidechain'))
    await heardWide(tab, 3, plain, plain,
      [plainSong, plainSong, plainSong, airy])
    await click(tab, HEARS('Sidechain'))
    // By the middle and the sides there is nothing between them.
    await matchBy(tab, 'Mid and side')
    assert.is(await toneSaid(tab), 'No band is worth placing')
    await matchBy(tab, 'Left and right')
    assert.true(/^Within 0\.\d dB/.test(await toneSaid(tab)),
      await toneSaid(tab))
    assert.is(await text(tab, '.kit-eq-halves'), 'Left and right')
    assert.true(/one for the right/i.test(
      await attr(tab, EQ_GLASS, 'aria-description')),
    await attr(tab, EQ_GLASS, 'aria-description'))
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    await click(tab, '.kit-eq-place')
    const parts = await partsPlaced(tab, before)
    assert.true(parts.length > 0 && parts.every((part) => part === 'Right'),
      String(parts))
  })
})

test('the middle and the sides can be matched each by itself', async (assert) => {
  const sides = (hz) => plainSong(hz) - 6
  // The sides of the other have more top, and its middle is as this is.
  const airy = (hz) => sides(hz) + 6 / (1 + (4000 / hz) ** 4)
  await onEq([['click', MATCHER]], async (tab) => {
    // It asks for the two while it is open, and no longer.
    const asks = async () => (await posted(tab))
      .filter(({ type }) => type === 'halves').map(({ on }) => on)
    assert.deepEqual(await asks(), [true])
    const before = await bandsOn(tab)
    await click(tab, HEARS('Sidechain'))
    await heardWide(tab, 3, [plainSong, sides], [plainSong, sides],
      [plainSong, airy])
    await click(tab, HEARS('Sidechain'))
    assert.is(await toneSaid(tab), 'No band is worth placing')
    // Heard already, it can be turned on after.
    await matchBy(tab, 'Mid and side')
    assert.true(/^Within 0\.\d dB/.test(await toneSaid(tab)),
      await toneSaid(tab))
    assert.true(/one for the sides/.test(
      await attr(tab, EQ_GLASS, 'aria-description')))
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    await click(tab, '.kit-eq-place')
    const parts = await partsPlaced(tab, before)
    assert.true(parts.length > 0 && parts.every((part) => part === 'Side'),
      String(parts))
    assert.deepEqual(await asks(), [true, false])
    // What was heard is kept with both, for the next time.
    await click(tab, MATCHER)
    await click(tab, HEARS('Hear'))
    await heardWide(tab, 3, [plainSong, sides], [plainSong, sides])
    await click(tab, HEARS('Hear'))
    assert.true(/^Within/.test(await toneSaid(tab)), await toneSaid(tab))
  })
})

test('how wide the other is can be matched with its tone, in one step', async (assert) => {
  const sides = (hz) => plainSong(hz) - 6
  // The sides of the other are 6 dB louder, and nothing else is not alike.
  const both = [plainSong, sides, plainSong, plainSong]
  const other = [plainSong, plainSong, plainSong, (hz) => plainSong(hz) - 3]
  const wide = '.kit-eq-wide'
  const out = (tab, key) => tab.evaluate(`(() => {
    const { params, values } = window.kit.store.get()
    const i = params.findIndex((p) => p.key === '${key}')
    return Math.round(params[i].lo + values[i] * (params[i].hi - params[i].lo))
  })()`)
  // Each in another density, and by the square or not.
  for (const [name, title, says, key, to, presses] of [
    ['Mid and side', 'Width', 'Only 6.0 dB wider', 'balance', 29, 0],
    ['Mid and side', 'Width', 'Only 6.0 dB wider', 'balance', 29, 1],
    ['Left and right', 'Lean', 'Only 3.0 dB to the left', 'pan', -29, 2]
  ]) {
    const steps = Array.from({ length: presses }, () =>
      ['click', '.kit-density'])
    await onEq([...steps, ['click', MATCHER]], async (tab) => {
      const before = await bandsOn(tab)
      assert.true(await tab.evaluate(`document.querySelector('${wide}').hidden`))
      await click(tab, HEARS('Sidechain'))
      await heardWide(tab, 3, both, both, other)
      await click(tab, HEARS('Sidechain'))
      await matchBy(tab, name)
      assert.is(await text(tab, wide), title)
      assert.is(await toneSaid(tab), 'No band is worth placing')
      await click(tab, wide)
      assert.is(await attr(tab, wide, 'aria-pressed'), 'true')
      assert.is(await toneSaid(tab), says)
      assert.is(await text(tab, '.kit-eq-place'), `Set the ${title.toLowerCase()}`)
      assert.deepEqual(await tab.evaluate(spills), [])
      assert.deepEqual(await tab.evaluate(crowded), [])
      await click(tab, '.kit-eq-place')
      assert.is(await bandsOn(tab), before)
      assert.is(await out(tab, key), to)
      await click(tab, '[aria-label^="Undo"]')
      assert.is(await out(tab, key), 0)
    })
  }
})

test('a sound kept before its middle and sides were heard says to hear it again', async (assert) => {
  await onEq([['click', MATCHER]], async (tab) => {
    await click(tab, HEARS('This input'))
    await heardFor(tab, 3, fuller, plainSong)
    await click(tab, HEARS('This input'))
    await matchBy(tab, 'Mid and side')
    assert.is(await toneSaid(tab), 'Hear it again, for its middle and sides')
    await matchBy(tab, 'Left and right')
    assert.is(await toneSaid(tab), 'Hear it again, for its left and right')
    await matchBy(tab, 'Both sides')
    assert.is(await toneSaid(tab), 'Then hear this sound')
  })
})

test('a file with nothing in it is said to have nothing, and changes nothing', async (assert) => {
  await onEq([['click', MATCHER]], async (tab) => {
    await letsHiss(tab, 'Song.wav', 3, 0)
    assert.is(await toneRead(tab), 'Song: now hear this sound')
    await letsHiss(tab, 'Silence.wav', 3, 0, 0)
    assert.is(await toneRead(tab), 'That file is silent, or too short')
    assert.is(await text(tab, '.kit-eq-heard .kit-value'), '3 s heard')
    // Two let go of one after the other: the second is the one it has.
    await letsHiss(tab, 'Long.wav', 60, 0)
    await letsHiss(tab, 'Short.wav', 4, 0)
    assert.is(await toneRead(tab), 'Short: now hear this sound')
    await settle(tab)
    assert.is(await text(tab, '.kit-eq-heard .kit-value'), '4 s heard')
  })
})

test('how many bands a tone is matched with, and how much of it, can be said', async (assert) => {
  const placed = () => 'Number(document.querySelector(".kit-eq-place")' +
    '.textContent.match(/\\d+/)?.[0] ?? 0)'
  await onEq([['click', MATCHER]], async (tab) => {
    await click(tab, HEARS('Sidechain'))
    const bumpy = (hz) => plainSong(hz) + 5 * Math.sin(Math.log2(hz) * 2.2)
    await heardFor(tab, 3, plainSong, plainSong, bumpy)
    await click(tab, HEARS('Sidechain'))
    const many = await tab.evaluate(placed())
    assert.is(many, 3, 'as many as there are free')
    const least = async (key, presses) => {
      await tab.evaluate(`document.querySelector(
        '[data-key="${key}"] .kit-scrub').focus()`)
      for (let i = 0; i < presses; i++) await STEPS.key(tab, ['ArrowLeft'])
      await settle(tab)
    }
    await least('tone-most', 2)
    assert.is(await tab.evaluate(placed()), 1)
    await least('tone-amount', 100)
    assert.is(await tab.evaluate(placed()), 0)
    assert.is(await toneSaid(tab), 'No band is worth placing')
    // None of it was a step to undo.
    assert.is(await tab.evaluate('window.kit.session.canUndo'), false)
  })
})

test('a cut can be a wall, which says how it rings', async (assert) => {
  const names = `[...document.querySelectorAll('.kit-eq-values .kit-title')]
    .map((el) => el.firstChild.textContent)`
  const wall = { sel: '.kit-eq-foot .kit-option', text: 'Wall' }
  const comes = '.kit-eq-comes'
  await onEq([], async (tab) => {
    // The first band is a low cut at 45 Hz.
    assert.deepEqual(await tab.evaluate(names),
      ['Frequency', 'Slope', 'Ring', 'Shape'])
    await click(tab, wall)
    assert.deepEqual(await tab.evaluate(names), ['Frequency', 'Shape'])
    assert.is(await text(tab, comes), 'Rings before and after')
    await STEPS.set(tab, ['eq_phase', 0])
    assert.is(await text(tab, comes), 'Rings for 1.3 s')
    await STEPS.set(tab, ['eq1_hz', 566])
    assert.is(await text(tab, comes), 'Rings for 100 ms')
    assert.deepEqual(await tab.evaluate(spills), [])
    // A band that is no cut has nothing of it.
    await STEPS.set(tab, ['eq1_shape', 0])
    assert.is(await tab.evaluate(
      `document.querySelector('${comes}').offsetParent`), null)
    assert.is(await tab.evaluate(
      `find(${JSON.stringify(wall)}).offsetParent`), null)
  })
})

test('a tilt can be a straight line, which says how steep it is', async (assert) => {
  const straight = { sel: '.kit-eq-foot .kit-option', text: 'Straight line' }
  await onEq([], async (tab) => {
    await STEPS.set(tab, ['eq1_shape', 7])
    await STEPS.set(tab, ['eq1_gain', 6])
    assert.true(await has(tab, '.kit-eq-values [data-key="eq1_slope"]'))
    await click(tab, straight)
    assert.is(await text(tab, '.kit-eq-comes'), '+1.2 dB an octave')
    assert.false(await has(tab, '.kit-eq-values [data-key="eq1_slope"]'))
    // It follows the level as any with a gain does.
    await click(tab, { sel: '.kit-eq-foot .kit-option', text: 'Follows level' })
    assert.is(await eqValue(tab, 'eq1_follows'), 1)
    // Its switches for that have the room its own had.
    assert.is(await tab.evaluate(`find({
      sel: '.kit-eq-foot .kit-option', text: 'Straight line'
    }).offsetParent`), null)
    // The words beside them are fitted to what is left as it is drawn.
    await settle(tab)
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('how finely what stands out is found is chosen with the phase', async (assert) => {
  const dimmed = (tab) => tab.evaluate(`[...document.querySelectorAll(
    '.kit-eq-panel .kit-eq-group')].find((group) =>
      group.textContent.startsWith('What stands out')).dataset.off`)
  await onEq([
    ['set', 'eq2_follows', 1],
    ['click', '.kit-eq-phase']
  ], async (tab) => {
    // Nothing goes by it yet.
    assert.is(await dimmed(tab), 'true')
    await STEPS.set(tab, ['eq2_stands', 1])
    assert.is(await dimmed(tab), 'false')
    assert.is(await text(tab, '.kit-eq-phase'), 'Linear, 185 ms')
    await click(tab, { sel: '.kit-eq-panel .kit-option', text: 'Fine' })
    assert.is(await eqValue(tab, 'eq_resolution'), 1)
    assert.is(await text(tab, '.kit-eq-phase'), 'Linear, 275 ms')
    await click(tab, { sel: '.kit-eq-panel .kit-option', text: 'Quick' })
    assert.is(await text(tab, '.kit-eq-phase'), 'Linear, 135 ms')
    // So does a bell with a flat top; a notch has no gain to follow with.
    await STEPS.set(tab, ['eq2_flat', 1])
    assert.is(await text(tab, '.kit-eq-phase'), 'Linear, 135 ms')
    await STEPS.set(tab, ['eq2_shape', 5])
    assert.is(await text(tab, '.kit-eq-phase'), 'Linear, 85 ms')
  })
})

test('a bell can be flat on top, and then has a slope', async (assert) => {
  const pill = (text) => ({ sel: '.kit-eq-foot .kit-option', text })
  const slope = '.kit-eq-values [data-key="eq1_slope"]'
  const seen = (tab, text) => tab.evaluate(`find({
    sel: '.kit-eq-foot .kit-option', text: '${text}'
  })?.checkVisibility() ?? false`)
  await onEq([], async (tab) => {
    await STEPS.set(tab, ['eq1_shape', 0])
    await STEPS.set(tab, ['eq1_slope', 18])
    assert.false(await has(tab, slope))
    assert.true(await seen(tab, 'Follows level'))
    await click(tab, pill('Flat top'))
    assert.is(await eqValue(tab, 'eq1_flat'), 1)
    assert.true(await has(tab, slope))
    assert.true(await seen(tab, 'Follows level'))
    assert.is(await text(tab, '.kit-eq-comes'), '')
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    // A slope it cannot have says what it has.
    await STEPS.set(tab, ['eq1_slope', 90])
    assert.is(await text(tab, '.kit-eq-comes'), 'Held at 48 dB/oct')
    // A notch has steep sides by it, and says so.
    await STEPS.set(tab, ['eq1_shape', 5])
    assert.false(await seen(tab, 'Flat top'))
    assert.true(await seen(tab, 'Steep sides'))
    assert.true(await has(tab, slope))
    await click(tab, pill('Steep sides'))
    assert.is(await eqValue(tab, 'eq1_flat'), 0)
    assert.false(await has(tab, slope))
    await click(tab, pill('Steep sides'))
    // Nothing to a band of another shape.
    await STEPS.set(tab, ['eq1_shape', 8])
    assert.false(await seen(tab, 'Steep sides'))
    assert.false(await has(tab, slope))
  })
})

test('a band can be split, doubled, turned over and copied', async (assert) => {
  const press = (tab, text) =>
    click(tab, { sel: '.kit-pop button', text })
  const third = `document.querySelector('${EQ_GLASS} canvas')`
  const menuOn = (tab) => tab.evaluate(`(() => {
    const { left, top, width, height } = ${third}.getBoundingClientRect()
    ${third}.dispatchEvent(new MouseEvent('contextmenu', {
      bubbles: true,
      cancelable: true,
      clientX: left + width * ${THIRD[0]},
      clientY: top + height * ${THIRD[1]}
    }))
  })()`)
  // Every band in use, by one of its settings, nought to one.
  const of = (tab, field) => tab.evaluate(`(() => {
    const { params, values } = window.kit.store.get()
    const by = Object.fromEntries(params.map(({ key }, i) => [key, values[i]]))
    return Object.keys(by).filter((key) => /^eq\\d+_on$/.test(key) && by[key])
      .map((key) => by[key.replace('_on', '_${field}')])
  })()`)
  await onEq([], async (tab) => {
    await tab.evaluate(`Object.defineProperty(navigator, 'clipboard', { value: {
      writeText: async (text) => { window.copied = text },
      readText: async () => window.copied
    } }) && true`)
    const [places, gains] = [await of(tab, 'place'), await of(tab, 'gain')]
    const count = places.length
    await menuOn(tab)
    await press(tab, 'Split into left and right')
    const split = await of(tab, 'place')
    assert.is(split.length, count + 1)
    assert.is(split.filter((place) => place === 0.25).length,
      places.filter((place) => place === 0.25).length + 1)
    assert.is(split.filter((place) => place === 0.5).length,
      places.filter((place) => place === 0.5).length + 1)
    // One step to undo, whichever of the two it was.
    await click(tab, '[aria-label^="Undo"]')
    assert.deepEqual(await of(tab, 'place'), places)

    await menuOn(tab)
    await press(tab, 'Invert')
    assert.true(Math.abs((await of(tab, 'gain'))[2] + gains[2] - 1) < 1e-6)
    await click(tab, '[aria-label^="Undo"]')

    await menuOn(tab)
    await press(tab, 'Copy this band')
    const copied = JSON.parse(await tab.evaluate('window.copied'))
    assert.is(copied.bands.length, 1)
    assert.true(Math.abs(copied.bands[0].hz - 2400) < 5)
    await tab.evaluate(
      'document.querySelector(".kit-eq-picture").focus() ?? true')
    await STEPS.key(tab, ['v', { ctrl: true }])
    await STEPS.wait(tab, [50])
    const pitches = await of(tab, 'hz')
    assert.is(pitches.length, count + 1)
    assert.is(pitches.filter((hz) =>
      Math.abs(hz - pitches[2]) < 1e-4).length, 2)
  })
})

test('a band can go by another pitch and part than its own', async (assert) => {
  const tab3 = { sel: '.kit-eq-row .kit-option', text: 'Hears' }
  const hz = async (tab) => {
    const at = await eqValue(tab, 'eq2_ear_hz')
    return 10 + 29990 * at ** 4
  }
  const heard = async (tab) => (await posted(tab))
    .filter((m) => m.type === 'hear').at(-1)
  await onEq([
    ['set', 'eq2_follows', 1],
    ['click', '.kit-eq-round[aria-label="The band after"]'],
    ['click', tab3]
  ], async (tab) => {
    assert.deepEqual(await eqTitles(tab), ['Listens', 'To', 'Only hits'])
    // Told to listen elsewhere it starts from where it is, as one step.
    const own = 10 + 29990 * (await eqValue(tab, 'eq2_hz')) ** 4
    await click(tab, '.kit-eq-values > .kit-menu .kit-chooser')
    await click(tab, { sel: '.kit-pop [role="menuitem"]', text: 'Elsewhere' })
    assert.deepEqual(await eqTitles(tab), ['Listens', 'At', 'Width', 'To', 'Only hits'])
    assert.true(Math.abs(await hz(tab) / own - 1) < 0.01, `${await hz(tab)}`)
    await click(tab, '.kit-undo')
    assert.deepEqual([await eqValue(tab, 'eq2_ear'), await eqTitles(tab)],
      [0, ['Listens', 'To', 'Only hits']])
    await STEPS.set(tab, ['eq2_ear', 1])
    await STEPS.set(tab, ['eq2_ear_hz', 1000])

    // Its mark on the glass moves it, and nothing of the band.
    const was = await eqValue(tab, 'eq2_hz')
    const at = Math.log(50) / Math.log(1000)
    await STEPS.pressAt(tab, [`${EQ_GLASS} canvas`, [at, 0.5], 60, 0])
    await STEPS.boxAt(tab, [`${EQ_GLASS} canvas`, [at, 0.5], 60, 0])
    assert.true(await hz(tab) > 1200, `${await hz(tab)}`)
    assert.is(await eqValue(tab, 'eq2_hz'), was)

    // Against the whole sound, by how much.
    await click(tab, { sel: '.kit-eq-foot .kit-option', text: 'Whole sound' })
    assert.deepEqual((await eqTitles(tab)).slice(-2),
      ['Whole sound', 'Only hits'])
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])

    // The headphones play what it goes by, and beside its own numbers the
    // sound round it again.
    await click(tab, '.kit-eq-hear')
    assert.is((await heard(tab)).how, 'ear')
    assert.deepEqual(await tab.evaluate(crowded), [])
    await click(tab, { sel: '.kit-eq-row .kit-option', text: 'Band' })
    assert.is((await heard(tab)).how, 'round')
    await click(tab, tab3)
    assert.is((await heard(tab)).how, 'ear')
    await click(tab, '.kit-eq-hear')
    assert.is((await heard(tab)).band, null)

    // One that goes by what stands out hears itself.
    await STEPS.set(tab, ['eq2_stands', 1])
    assert.false(await tab.evaluate(`find({
      sel: '.kit-eq-row .kit-option', text: 'Hears'
    }).checkVisibility()`))
    assert.is((await eqTitles(tab))[0], 'Threshold')
  })
})

test('a curve drawn on the glass is the bands that come to it', async (assert) => {
  const word = { sel: '.kit-eq-words button', text: 'Draw' }
  // The bands in use, by what they are.
  const made = (tab) => tab.evaluate(`(() => {
    const { params, values } = window.kit.store.get()
    const by = Object.fromEntries(params.map(({ key }, i) => [key, values[i]]))
    return Object.keys(by).filter((key) => /^eq\\d+_on$/.test(key) && by[key])
      .map((key) => ['shape', 'hz', 'gain', 'slope']
        .map((field) => by[key.replace('_on', '_' + field)]))
  })()`)
  await onEq([], async (tab) => {
    const before = await made(tab)
    // Those there are taken out of the way, as one that starts would be.
    await tab.evaluate(`(() => {
      const { params } = window.kit.store.get()
      params.forEach(({ key }, i) => {
        if (/^eq\\d+_on$/.test(key)) window.kit.session.put(i, 0)
      })
    })()`)
    assert.is((await made(tab)).length, 0)
    const { left, top, width, height } = await tab.evaluate(`(() => {
      const { left, top, width, height } =
        document.querySelector('${EQ_GLASS} canvas').getBoundingClientRect()
      return { left, top, width, height }
    })()`)
    const mouse = (type, [x, y]) => tab.send('Input.dispatchMouseEvent', {
      type,
      x: left + width * x,
      y: top + height * y,
      button: 'left',
      buttons: type === 'mouseReleased' ? 0 : 1,
      clickCount: 1
    })
    const draw = async (points) => {
      await click(tab, word)
      assert.is(await attr(tab, EQ_GLASS, 'data-draws'), 'true')
      await mouse('mousePressed', points[0])
      for (const at of points.slice(1)) await mouse('mouseMoved', at)
      await mouse('mouseReleased', points.at(-1))
    }
    // Off the bottom at 40 Hz, up to nothing by 100, and a hill at 3 kHz.
    const across = (hz) => Math.log(hz / 20) / Math.log(1000)
    const hill = (hz) => 0.5 - 0.17 / (1 + (Math.log2(hz / 3000) * 1.6) ** 2)
    await draw([
      [across(38), 0.98], [across(52), 0.8], [across(72), 0.6],
      [across(90), 0.53], [across(130), 0.5], [across(300), 0.5],
      ...[600, 1000, 1500, 2000, 2500, 3000, 3600, 4500, 6000, 9000, 15000]
        .map((hz) => [across(hz), hill(hz)])
    ])
    const bands = await made(tab)
    assert.true(bands.length >= 2 && bands.length <= 4, `${bands.length}`)
    // A low cut, the list's fourth of nine, and a bell by 3 kHz.
    assert.is(bands.filter(([shape]) =>
      Math.abs(shape - 3 / 8) < 0.02).length, 1, JSON.stringify(bands))
    assert.true(bands.some(([shape, hz, gain]) => shape === 0 && gain > 0.55),
      JSON.stringify(bands))
    // It is left with the stroke, and one undo takes all of it away.
    assert.is(await attr(tab, EQ_GLASS, 'data-draws'), 'false')
    await click(tab, '[aria-label^="Undo"]')
    assert.is((await made(tab)).length, 0)
    // A mark is not a curve, and Escape leaves it.
    await draw([[0.5, 0.4], [0.505, 0.4]])
    assert.is((await made(tab)).length, 0)
    assert.is(await attr(tab, EQ_GLASS, 'data-draws'), 'true')
    await STEPS.key(tab, ['Escape'])
    assert.is(await attr(tab, EQ_GLASS, 'data-draws'), 'false')
    assert.true(before.length > 0)
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('what is done to the whole is a press away and lights its button', async (assert) => {
  const lit = (tab) => attr(tab, '.kit-eq-all', 'data-lit')
  await onGallery('gained', [], async (tab) => {
    assert.is(await lit(tab), 'false')
    await click(tab, '.kit-eq-all')
    assert.true(await has(tab, '.kit-eq-whole [data-key="pan"]'))
    await click(tab, { sel: '.kit-eq-whole .kit-option', text: 'Invert' })
    assert.is(await eqValue(tab, 'polarity'), 1)
    assert.is(await lit(tab), 'true')
    await click(tab, { sel: '.kit-eq-whole .kit-option', text: 'Invert' })
    assert.is(await lit(tab), 'false')
    assert.deepEqual(await tab.evaluate(spills), [])
    await STEPS.key(tab, ['Escape'])
    assert.false(await has(tab, '.kit-eq-whole'))
  }, [960, 640])
})

test('every band\'s gain can be scaled at once, and the picture goes by it', async (assert) => {
  const says = '.kit-eq-comes'
  // How far a drag of the first band's dot, from no gain, turns its Gain.
  const drags = async (tab) => {
    await STEPS.set(tab, ['eq1_gain', 0])
    await settle(tab)
    const at = await tab.evaluate(`(() => {
      const { left, top, width, height } =
        document.querySelector('${EQ_GLASS} canvas').getBoundingClientRect()
      const across = Math.log(700 / 20) / Math.log(1000)
      return { x: left + width * across, y: top + height / 2 }
    })()`)
    await STEPS.dragAt(tab, [at, 20])
    return 60 * await eqValue(tab, 'eq1_gain') - 30
  }
  await onEq([], async (tab) => {
    await STEPS.set(tab, ['eq1_shape', 0])
    await STEPS.set(tab, ['eq1_gain', 12])
    assert.is(await text(tab, says), '')
    await STEPS.set(tab, ['eq_scale', 50])
    assert.is(await text(tab, says), 'Scaled to +6.0 dB')
    // What it is set to stays as it was.
    assert.true((await text(tab, '.kit-eq-values [data-key="eq1_gain"]'))
      .includes('12.0'))
    await STEPS.set(tab, ['eq_scale', -100])
    assert.is(await text(tab, says), 'Scaled to -12.0 dB')
    // A dot stays under the hand, so the same drag asks for twice as much
    // of a half, and of less than nothing the other way.
    await STEPS.set(tab, ['eq1_hz', 700])
    await STEPS.set(tab, ['eq_scale', 100])
    const whole = await drags(tab)
    assert.true(whole > 1, `${whole} dB`)
    await STEPS.set(tab, ['eq_scale', 50])
    const half = await drags(tab)
    assert.true(Math.abs(half - 2 * whole) < 0.21, `${half}, ${whole}`)
    await STEPS.set(tab, ['eq_scale', -100])
    const over = await drags(tab)
    assert.true(Math.abs(over + whole) < 0.11, `${over}, ${whole}`)
    // With none there is nothing to drag it to but another pitch.
    await STEPS.set(tab, ['eq_scale', 0])
    assert.is(await drags(tab), 0)
  })
})

test('how far the picture goes is chosen on its scale, and opens for a band past it', async (assert) => {
  const number = '.kit-eq-reach'
  const at = (tab, db) => click(tab,
    { sel: '.kit-pop button', text: `Lines at ${db} dB` })
  // It is written as the picture is drawn, on the frame after.
  const says = async (tab) => {
    await tab.evaluate(`new Promise((resolve) => requestAnimationFrame(() =>
      requestAnimationFrame(() => resolve(1))))`)
    return text(tab, number)
  }
  await onEq([], async (tab) => {
    assert.is(await says(tab), '+12')
    await click(tab, number)
    await at(tab, 3)
    assert.is(await says(tab), '+6', 'as close as a band that is up 6 lets it')
    for (const n of [1, 2, 3, 4, 5]) {
      await STEPS.set(tab, [`eq${n}_follows`, 0])
      await STEPS.set(tab, [`eq${n}_gain`, 1])
    }
    assert.is(await says(tab), '+3')
    // A drag is as fine as it looks: the same way is a quarter as far.
    const spot = [THIRD[0], 0.5 - 1 / 10.5]
    const from = await eqValue(tab, 'eq3_gain')
    await STEPS.pressAt(tab, [EQ_GLASS, spot, 0, -20])
    await release(tab)
    const near = await eqValue(tab, 'eq3_gain') - from
    assert.true(near > 0)
    await STEPS.set(tab, ['eq3_gain', 1])
    await click(tab, number)
    await at(tab, 12)
    assert.is(await says(tab), '+12')
    await STEPS.pressAt(tab, [EQ_GLASS, [THIRD[0], 0.5 - 1 / 42], 0, -20])
    await release(tab)
    const far = await eqValue(tab, 'eq3_gain') - from
    assert.true(Math.abs(far / near - 4) < 0.4, `${far / near}`)
    // The number itself is no place to put a band.
    assert.is(await eqBandSaid(tab), 'Band 3 of 5')
    // Each side by itself is a letter, and says which.
    const side = '.kit-listen [aria-label="Left"]'
    if (await has(tab, side)) assert.is(await text(tab, side), 'L')
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a handle beside the picture scales every band, by quarters or freely', async (assert) => {
  const track = '.kit-eq-scale-track'
  const says = '.kit-eq-scale-said'
  const plain = async (tab) =>
    Math.round(300 * await eqValue(tab, 'eq_scale') - 100)
  await onEq([], async (tab) => {
    const tall = await tab.evaluate(
      `document.querySelector('${track}').clientHeight`)
    const there = await tab.evaluate(`(() => {
      const [a, b] = ['${track}', '${EQ_GLASS} canvas'].map((sel) =>
        document.querySelector(sel).getBoundingClientRect())
      return a.left >= b.right && a.height > 0.7 * b.height
    })()`)
    assert.true(there)
    assert.is(await text(tab, says), '100%')
    const gain = await eqValue(tab, 'eq1_gain')
    const hz = await eqValue(tab, 'eq1_hz')
    // Near a quarter is that quarter.
    await STEPS.drag(tab, [track, -tall * 57 / 300])
    assert.is(await plain(tab), 50)
    assert.is(await text(tab, says), '50%')
    // An arrow key is a quarter, and with Shift a hundredth or so.
    await STEPS.focus(tab, [track])
    await STEPS.key(tab, ['ArrowUp'])
    assert.is(await plain(tab), 75)
    await STEPS.key(tab, ['ArrowUp', { shift: true }])
    const fine = await plain(tab)
    assert.true(fine > 75 && fine < 80, `${fine}`)
    // The magnet off, it goes where it is put, and that is kept.
    await STEPS.dblclick(tab, [track])
    assert.is(await plain(tab), 100)
    await click(tab, '.kit-eq-scale-snap')
    assert.is(await attr(tab, '.kit-eq-scale-snap', 'aria-pressed'), 'false')
    await STEPS.drag(tab, [track, -tall * 57 / 300])
    assert.true(Math.abs(await plain(tab) - 43) < 3, `${await plain(tab)}`)
    await click(tab, '.kit-eq-scale-snap')
    assert.is(await attr(tab, '.kit-eq-scale-snap', 'aria-pressed'), 'true')
    // Typed, it is whatever is said.
    await STEPS.dblclick(tab, [says])
    await STEPS.type(tab, ['-33', 'Enter'])
    assert.is(await plain(tab), -33)
    // No band is moved or made by any of it.
    assert.is(await eqValue(tab, 'eq1_gain'), gain)
    assert.is(await eqValue(tab, 'eq1_hz'), hz)
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('a bell can narrow with its gain, and says how narrow it is', async (assert) => {
  const says = '.kit-eq-narrows + .kit-eq-finds'
  const pressed = (tab) => tab.evaluate(
    `document.querySelector('.kit-eq-narrows').ariaPressed`)
  await onEq([], async (tab) => {
    await STEPS.set(tab, ['eq1_shape', 0])
    await STEPS.set(tab, ['eq1_q', 1])
    await STEPS.set(tab, ['eq1_gain', 6])
    assert.is(await pressed(tab), 'false')
    await click(tab, '.kit-eq-narrows')
    assert.is(await eqValue(tab, 'eq1_narrows'), 1)
    assert.is(await pressed(tab), 'true')
    assert.is(await text(tab, says), '1.00')
    await STEPS.set(tab, ['eq1_gain', -12])
    assert.is(await text(tab, says), '1.40')
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    // Another band is as it was, and one of another shape has none.
    await click(tab, '.kit-eq-round[aria-label="The band after"]')
    assert.is(await pressed(tab), 'false')
    await click(tab, '.kit-eq-round[aria-label="The band before"]')
    assert.is(await pressed(tab), 'true')
    await STEPS.set(tab, ['eq1_shape', 5])
    assert.false(await tab.evaluate(
      'document.querySelector(".kit-eq-narrows").checkVisibility()'))
    assert.is(await text(tab, says), '')
  })
})

test('a 12 dB an octave shelf has a width of its own', async (assert) => {
  const width = '.kit-eq-values [data-key="eq1_shelf"]'
  await onEq([], async (tab) => {
    await STEPS.set(tab, ['eq1_shape', 2])
    await STEPS.set(tab, ['eq1_slope', 6])
    assert.true(await has(tab, width))
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    // At 6 there is no bend to widen, and a tilt has none either.
    await STEPS.set(tab, ['eq1_slope', 0])
    assert.false(await has(tab, width))
    await STEPS.set(tab, ['eq1_slope', 6])
    await STEPS.set(tab, ['eq1_shape', 7])
    assert.false(await has(tab, width))
  })
})

test('a shelf is as steep as is chosen, in one step, and one saved past 12 is held', async (assert) => {
  const slope = '.kit-eq-values [data-key="eq1_slope"] .kit-scrub'
  const says = '.kit-eq-comes'
  const choose = async (tab, text) => {
    await tab.evaluate(`document.querySelector('${slope}').focus()`)
    await STEPS.key(tab, ['Enter'])
    await STEPS.type(tab, [text, 'Enter'])
  }
  const follows = (tab) => tab.evaluate(`find({
    sel: '.kit-eq-foot .kit-option', text: 'Follows level'
  })?.checkVisibility() ?? false`)
  const both = (tab) => Promise.all(['eq1_slope', 'eq_steep', 'eq2_slope']
    .map((key) => eqValue(tab, key)))
  await onEq([], async (tab) => {
    await STEPS.set(tab, ['eq1_shape', 2])
    await STEPS.set(tab, ['eq1_slope', 18])
    await STEPS.set(tab, ['eq2_shape', 1])
    await STEPS.set(tab, ['eq2_slope', 30])
    // As it was before there were steeper.
    assert.is(await text(tab, says), 'Held at 12 dB/oct')
    assert.true(await has(tab, '.kit-eq-values [data-key="eq1_shelf"]'))
    assert.true(await follows(tab))
    await choose(tab, '48')
    assert.deepEqual(await both(tab), [42 / 90, 1, 6 / 90],
      'the other held one is set to what it was')
    assert.is(await text(tab, says), '')
    assert.false(await has(tab, '.kit-eq-values [data-key="eq1_shelf"]'))
    // It is many filters, and follows the level as one does.
    assert.true(await follows(tab))
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    await click(tab, '[aria-label^="Undo"]')
    assert.deepEqual(await both(tab), [18 / 90, 0, 30 / 90])
    // The arrows step past 12 by sixes.
    await STEPS.set(tab, ['eq1_slope', 6])
    await tab.evaluate(`document.querySelector('${slope}').focus()`)
    await STEPS.key(tab, ['ArrowUp'])
    assert.deepEqual(await both(tab), [12 / 90, 1, 6 / 90])
  })
})

test('a slope goes by sixes, by one with Shift, and is typed as any', async (assert) => {
  const slope = '.kit-eq-values [data-key="eq1_slope"] .kit-scrub'
  const says = '.kit-eq-values [data-key="eq1_slope"] .kit-value'
  const is = async (tab) => Math.round(await eqValue(tab, 'eq1_slope') * 90) + 6
  const type = async (tab, text) => {
    await STEPS.focus(tab, [slope])
    await STEPS.key(tab, ['Enter'])
    await STEPS.type(tab, [text, 'Enter'])
  }
  await onEq([], async (tab) => {
    await STEPS.set(tab, ['eq1_shape', 3])
    await STEPS.set(tab, ['eq1_slope', 18])
    await STEPS.wheel(tab, [slope, 1])
    assert.is(await is(tab), 30)
    await STEPS.wheel(tab, [slope, -2, { shift: true }])
    assert.is(await is(tab), 28)
    await STEPS.focus(tab, [slope])
    await STEPS.key(tab, ['ArrowDown'])
    assert.is(await is(tab), 24)
    await type(tab, '27')
    assert.is(await is(tab), 27)
    assert.is((await text(tab, says)).replace(/\s+/g, ' '), '27 dB/oct')
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    await STEPS.slide(tab, [slope, 40])
    const slid = await is(tab)
    assert.true(slid > 27 && slid % 6 === 0, `${slid}`)
    // A held shelf dragged past 12 is let go, all as one step to undo.
    await STEPS.set(tab, ['eq1_shape', 2])
    await STEPS.set(tab, ['eq1_slope', 6])
    await STEPS.set(tab, ['eq2_shape', 1])
    await STEPS.set(tab, ['eq2_slope', 30])
    await STEPS.slide(tab, [slope, 60])
    assert.true(await is(tab) > 12)
    assert.is(await eqValue(tab, 'eq_steep'), 1)
    assert.is(await eqValue(tab, 'eq2_slope'), 6 / 90)
    await click(tab, '[aria-label^="Undo"]')
    assert.is(await is(tab), 12)
    assert.is(await eqValue(tab, 'eq_steep'), 0)
    assert.is(await eqValue(tab, 'eq2_slope'), 30 / 90)
    // Between 6 and 12 it is many filters, and can follow the level too.
    await type(tab, '9')
    assert.is(await is(tab), 9)
    assert.is(await eqValue(tab, 'eq_steep'), 0)
    assert.true(await tab.evaluate(`find({
      sel: '.kit-eq-foot .kit-option', text: 'Follows level'
    })?.checkVisibility() ?? false`))
  })
})

test('linear phase can be for the bands from a pitch up', async (assert) => {
  await onGallery('eq', [], async (tab) => {
    const said = () => tab.evaluate(
      'document.querySelector(".kit-eq-phase span").textContent')
    await STEPS.set(tab, ['eq_phase', 2])
    assert.is(await said(), 'Linear, 85 ms')
    await click(tab, '.kit-eq-phase')
    await click(tab, { sel: '.kit-eq-panel .kit-option', text: '500 Hz' })
    assert.is(await said(), 'Mixed, 85 ms')
    // It is nothing to a band run as a filter, and is dimmed there.
    const dim = () => tab.evaluate(`[...document
      .querySelectorAll('.kit-eq-panel .kit-eq-group')].find((group) =>
      group.textContent.startsWith('Linear from')).dataset.off`)
    assert.is(await dim(), 'false')
    await STEPS.set(tab, ['eq_phase', 0])
    assert.is(await said(), 'As filters, 10 ms')
    assert.is(await dim(), 'true')
  })
})

test('a slope runs on under 6 by ones, as one number', async (assert) => {
  const slope = '.kit-eq-values [data-key="eq1_slope"] .kit-scrub'
  const says = async (tab) => (await text(tab,
    '.kit-eq-values [data-key="eq1_slope"] .kit-value')).replace(/\s+/g, ' ')
  // What the two settings under it are at: the slope, and how much gentler.
  const are = async (tab, n = 1) => [
    Math.round(await eqValue(tab, `eq${n}_slope`) * 90) + 6,
    Math.round(await eqValue(tab, `eq${n}_gentle`) * 5)
  ]
  const type = async (tab, text) => {
    await STEPS.focus(tab, [slope])
    await STEPS.key(tab, ['Enter'])
    await STEPS.type(tab, [text, 'Enter'])
  }
  await onEq([], async (tab) => {
    await STEPS.set(tab, ['eq1_shape', 3])
    await STEPS.set(tab, ['eq1_slope', 6])
    await type(tab, '3')
    assert.is(await says(tab), '3 dB/oct')
    assert.deepEqual(await are(tab), [6, 3])
    // One step to undo, though two settings moved.
    await click(tab, '[aria-label^="Undo"]')
    assert.is(await says(tab), '12 dB/oct')
    assert.deepEqual(await are(tab), [12, 0])
    // By sixes to 6, by ones under it, and no further than 1.
    const down = []
    await STEPS.focus(tab, [slope])
    for (const _ of Array(7)) {
      await STEPS.key(tab, ['ArrowDown'])
      down.push(await says(tab))
    }
    assert.deepEqual(down.map((it) => parseInt(it)), [6, 5, 4, 3, 2, 1, 1])
    for (const _ of Array(6)) await STEPS.key(tab, ['ArrowUp'])
    assert.is(await says(tab), '12 dB/oct')
    await STEPS.slide(tab, [slope, -200])
    assert.is(await says(tab), '1 dB/oct')
    await STEPS.slide(tab, [slope, 60])
    assert.deepEqual((await are(tab))[1], 0)
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    // A shelf that gentle can follow the level, and a bell has no slope.
    await STEPS.set(tab, ['eq1_shape', 1])
    await type(tab, '4')
    assert.deepEqual(await are(tab), [6, 2])
    const follows = () => tab.evaluate(`find({
      sel: '.kit-eq-foot .kit-option', text: 'Follows level'
    })?.checkVisibility() ?? false`)
    assert.true(await follows())
    await type(tab, '12')
    // The number keeps the keyboard where another goes from beside it.
    await STEPS.focus(tab, [slope])
    await STEPS.key(tab, ['ArrowDown'])
    await STEPS.key(tab, ['ArrowDown'])
    assert.is(await says(tab), '5 dB/oct')
    // A held one let go by the same number is still one step.
    await type(tab, '4')
    await type(tab, '24')
    assert.deepEqual(await are(tab), [24, 0])
    assert.is(await eqValue(tab, 'eq_steep'), 1)
    await click(tab, '[aria-label^="Undo"]')
    assert.deepEqual(await are(tab), [6, 2])
    assert.is(await eqValue(tab, 'eq_steep'), 0)
  })
})

test('a shelf can be one of an old circuit\'s, and has what that has', async (assert) => {
  const has = async (tab) => (await tab.evaluate(
    `[...document.querySelectorAll('.kit-eq-values [data-key]')]
      .map((el) => el.dataset.key.slice(4))`)).join(' ')
  const pill = '.kit-eq-foot [data-key="eq1_curve"] button'
  const press = async (tab, text) => {
    await click(tab, pill)
    await click(tab, { sel: '.kit-pop [role="menuitem"]', text })
  }
  // What the pill says, and what it offers.
  const says = (tab) => tab.evaluate(`(() => {
    const el = document.querySelector('${pill}')
    return el.checkVisibility() ? el.textContent + ' ' + el.dataset.lit : ''
  })()`)
  const offers = async (tab) => {
    await click(tab, pill)
    const names = await tab.evaluate(
      '[...document.querySelectorAll(".kit-pop button")].map((el) => el.textContent)')
    await STEPS.key(tab, ['Escape'])
    return names.join(' ')
  }
  // What help says of each is its own, and cut nowhere.
  // It is there a moment after the press, more of one on a busy machine.
  const whole = (tab, says) => tab.evaluate(`(async () => {
    const line = document.querySelector('.kit-foot > .kit-hint')
    const until = Date.now() + 2000
    while (!line.textContent.includes('${says}') && Date.now() < until) {
      await new Promise((resolve) => setTimeout(resolve, 20))
    }
    return line.textContent.includes('${says}') &&
      line.scrollHeight <= line.clientHeight + 1
  })()`)
  await onEq([], async (tab) => {
    await STEPS.set(tab, ['eq1_shape', 1])
    await STEPS.set(tab, ['eq1_slope', 6])
    assert.is(await has(tab), 'hz gain slope shelf shape')
    assert.is(await says(tab), 'Curve false')
    assert.is(await offers(tab),
      'Clean Passive Feedback Console Steady Broad Sliding Opened Channel')
    await press(tab, 'Passive')
    assert.is(await eqValue(tab, 'eq1_curve'), 1 / 3)
    assert.is(await says(tab), 'Passive true')
    // And it stays, whatever the list was in front of.
    await tab.evaluate('new Promise((resolve) => setTimeout(resolve, 400))')
    assert.true(await whole(tab, 'old passive'))
    // The slope is the circuit's own, and a width is its cut turned up.
    assert.is(await has(tab), 'hz gain shelf shape')
    await press(tab, 'Feedback')
    assert.is(await says(tab), 'Feedback true')
    assert.true(await whole(tab, 'old tone control'))
    assert.is(await has(tab), 'hz gain shape')
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    // The first tone control's, of the second setting, and back to this.
    await press(tab, 'Sliding')
    assert.deepEqual([await eqValue(tab, 'eq1_unit'), await says(tab)],
      [1, 'Sliding true'])
    assert.true(await whole(tab, 'Less of its highs'))
    assert.is(await has(tab), 'hz gain shape')
    await press(tab, 'Feedback')
    assert.is(await eqValue(tab, 'eq1_unit'), 0)
    // One undo has it back from clean.
    await press(tab, 'Clean')
    assert.is(await eqValue(tab, 'eq1_curve'), 0)
    await click(tab, '[aria-label^="Undo"]')
    assert.is(await eqValue(tab, 'eq1_curve'), 2 / 3)
    // A bell has only a passive one's or a desk's to choose: clean till
    // then, and with the desk's as narrow as its gain makes it.
    await STEPS.set(tab, ['eq1_shape', 0])
    assert.is(await has(tab), 'hz gain q shape')
    assert.is(await says(tab), 'Curve false')
    assert.is(await offers(tab),
      'Clean Passive Console Steady Broad Lifting Opened Channel')
    // A passive one's has a width to set, and a line of its own.
    await press(tab, 'Passive')
    assert.is(await says(tab), 'Passive true')
    assert.true(await whole(tab, 'all narrow'))
    assert.is(await has(tab), 'hz gain q shape')
    await press(tab, 'Clean')
    // The later desk's two have a width as well, and are a setting of their
    // own behind the one pill: one press, and one undo.
    await press(tab, 'Broad')
    assert.deepEqual([await eqValue(tab, 'eq1_unit'), await says(tab)],
      [2 / 3, 'Broad true'])
    assert.true(await whole(tab, 'broad until turned far'))
    assert.is(await has(tab), 'hz gain q shape')
    await press(tab, 'Steady')
    assert.is(await says(tab), 'Steady true')
    assert.true(await whole(tab, 'keeps its width'))
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    await click(tab, '[aria-label^="Undo"]')
    assert.is(await says(tab), 'Broad true')
    // The third setting's go on from there, and put the first two out of it.
    await press(tab, 'Lifting')
    assert.deepEqual([await eqValue(tab, 'eq1_further'), await says(tab)],
      [1 / 7, 'Lifting true'])
    assert.true(await whole(tab, 'only lifts'))
    assert.is(await has(tab), 'hz gain shape')
    await press(tab, 'Opened')
    assert.deepEqual([await eqValue(tab, 'eq1_further'), await says(tab)],
      [2 / 7, 'Opened true'])
    assert.true(await whole(tab, 'opened out'))
    assert.is(await has(tab), 'hz gain q shape')
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    await press(tab, 'Channel')
    assert.deepEqual([await eqValue(tab, 'eq1_further'), await says(tab)],
      [3 / 7, 'Channel true'])
    assert.true(await whole(tab, 'whole desk channel'))
    assert.is(await has(tab), 'hz gain q shape')
    // It has a cut at each end, and is the one with a high one: a pitch is
    // all either has to set.
    for (const [shape, all] of [
      [3, 'Clean Console Channel'], [4, 'Clean Channel']
    ]) {
      await STEPS.set(tab, ['eq1_shape', shape])
      assert.is(await says(tab), 'Channel true')
      assert.is(await has(tab), 'hz shape')
      assert.is(await offers(tab), all)
      assert.deepEqual(await tab.evaluate(spills), [])
      assert.deepEqual(await tab.evaluate(crowded), [])
    }
    // And a shelf's width is how much of a peak it is.
    await STEPS.set(tab, ['eq1_shape', 2])
    assert.is(await has(tab), 'hz gain shelf shape')
    await STEPS.set(tab, ['eq1_shape', 0])
    await press(tab, 'Broad')
    assert.deepEqual([await eqValue(tab, 'eq1_further'), await says(tab)],
      [0, 'Broad true'])
    await press(tab, 'Console')
    assert.is(await eqValue(tab, 'eq1_unit'), 0)
    assert.is(await eqValue(tab, 'eq1_curve'), 1)
    assert.true(await whole(tab, 'old desk'))
    assert.is(await has(tab), 'hz gain shape')
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    // A low cut has a desk's too, which leaves it its pitch and no wall.
    await STEPS.set(tab, ['eq1_shape', 3])
    assert.is(await says(tab), 'Console true')
    assert.is(await offers(tab), 'Clean Console Channel')
    assert.is(await has(tab), 'hz shape')
    const wall = () => tab.evaluate(`find({
      sel: '.kit-eq-foot .kit-option', text: 'Wall'
    })?.checkVisibility() ?? false`)
    assert.false(await wall())
    assert.deepEqual(await tab.evaluate(spills), [])
    await press(tab, 'Clean')
    assert.is(await has(tab), 'hz slope q shape')
    assert.true(await wall())
    // And a high cut has not that one's, but there is one it can have.
    await STEPS.set(tab, ['eq1_shape', 4])
    assert.is(await says(tab), 'Curve false')
    assert.is(await offers(tab), 'Clean Channel')
    // A notch has none.
    await STEPS.set(tab, ['eq1_shape', 5])
    assert.is(await says(tab), '')
  })
})

test('a band can go by what stands out in it, and says how late', async (assert) => {
  const pill = { sel: '.kit-eq-foot .kit-option', text: 'Stands out' }
  const shown = (tab, name) => tab.evaluate(`find({
    sel: '.kit-eq-foot .kit-option', text: '${name}'
  })?.checkVisibility() ?? false`)
  await onEq([
    ['set', 'eq2_follows', 1],
    ['click', '.kit-eq-round[aria-label="The band after"]'],
    ['click', { sel: '.kit-eq-row .kit-option', text: 'Level' }]
  ], async (tab) => {
    assert.is(await text(tab, '.kit-eq-phase'), 'Linear, 85 ms')
    assert.true(await shown(tab, 'Linear'))
    assert.false(await shown(tab, 'Highs sooner'))
    await click(tab, pill)
    assert.is(await text(tab, '.kit-eq-phase'), 'Linear, 185 ms')
    // It is linear already, and goes by what is loud. A key is a choice
    // of its own there: one saved with the other on goes by itself.
    assert.false(await shown(tab, 'Linear'))
    await STEPS.set(tab, ['eq2_keyed', 1])
    const key = `[...document.querySelectorAll('.kit-eq-foot .kit-option')]
      .filter((el) => el.textContent === 'Key' && el.checkVisibility())
      .map((el) => el.getAttribute('aria-pressed'))`
    assert.deepEqual(await tab.evaluate(key), ['false'])
    await click(tab, {
      sel: '.kit-eq-foot [data-away="false"] .kit-option', text: 'Key'
    })
    assert.deepEqual(await tab.evaluate(key), ['true'])
    assert.is(await eqValue(tab, 'eq2_stands_key'), 1)
    // The help has only what the switches leave it, and is cut nowhere.
    await tab.evaluate('document.activeElement.blur()')
    await STEPS.away(tab)
    await settle(tab)
    assert.true(await tab.evaluate(`(() => {
      const line = document.querySelector('.kit-foot > .kit-hint')
      return line.scrollHeight <= line.clientHeight + 1
    })()`))
    await STEPS.set(tab, ['eq2_stands_key', 0])
    await STEPS.set(tab, ['eq2_keyed', 0])
    assert.deepEqual(await eqTitles(tab),
      ['Threshold', 'Range', 'Reach', 'Attack', 'Release', 'Spread'])
    // Its threshold is the same at every pitch until it is asked to lean.
    assert.is(await eqValue(tab, 'eq2_lean'), 0)
    await click(tab, { ...pill, text: 'Highs sooner' })
    await tab.evaluate('document.activeElement.blur()')
    await STEPS.away(tab)
    await settle(tab)
    assert.is(await eqValue(tab, 'eq2_lean'), 1)
    assert.deepEqual(await tab.evaluate(spills), [])
    assert.deepEqual(await tab.evaluate(crowded), [])
    // What it takes can be heard alone, in linear phase as well.
    await STEPS.set(tab, ['eq_phase', 0])
    assert.is(await text(tab, '.kit-eq-phase'), 'As filters, 110 ms')
    await click(tab, '.kit-eq-hear')
    const change = `find(${JSON.stringify({
      sel: '.kit-eq-ways button', text: 'Change'
    })})`
    const isOffered = () => tab.evaluate(`!!${change} && !${change}.hidden`)
    const how = async () => (await posted(tab))
      .filter((m) => m.type === 'hear').at(-1).how
    assert.true(await isOffered())
    await click(tab, { sel: '.kit-eq-ways button', text: 'Change' })
    await STEPS.set(tab, ['eq_phase', 2])
    assert.deepEqual([await isOffered(), await how()], [true, 'change'])
    // The rest cannot, there.
    await click(tab, pill)
    assert.deepEqual([await isOffered(), await how()], [false, 'round'])
    await STEPS.set(tab, ['eq_phase', 0])
    assert.true(await isOffered())
    assert.is(await text(tab, '.kit-eq-phase'), 'As filters, 10 ms')
    assert.is((await eqTitles(tab)).at(-1), 'Moves when')
  })
})

test('several bands go to the notes they are nearest, each to its own, by one key', async (assert) => {
  await onEq([], async (tab) => {
    await pressGlass(tab, SECOND)
    await pressGlass(tab, THIRD, true)
    const was = await eqPlains(tab, 'hz', [2, 3])
    const from = (hz) => 12 * Math.log2(hz / 440)
    await STEPS.key(tab, ['n'])
    const now = await eqPlains(tab, 'hz', [2, 3])
    now.forEach((hz, i) => {
      const off = Math.abs(from(hz) - Math.round(from(was[i])))
      assert.true(off < 0.01, `${was[i]} Hz to ${hz}, ${off} of a semitone off`)
    })
    assert.notDeepEqual(now, was)
    await undo(tab)
    assert.deepEqual(await eqPlains(tab, 'hz', [2, 3]), was, 'one step')
  })
})

test('By this sound has Auto gain go by what is heard, and gives it back', async (assert) => {
  const ears = '[aria-label="By this sound"]'
  await onGallery('gained', [], async (tab) => {
    const is = () => tab.evaluate(`(() => {
      const el = document.querySelector('${ears}')
      return [el.disabled, el.dataset.lit]
    })()`)
    const says = () => tab.evaluate(
      'document.querySelector(\'.kit-eq-gain\').textContent')
    // All of it round 63 Hz, in the middle.
    const none = Array(30).fill(-1400)
    const bass = none.map((db, k) => (k > 2 && k < 6 ? -200 : db))
    const hear = (mid) => hearIt(tab, { ...noted(-20, -20), thirds: [mid, none] })
    const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
    // One low shelf that lifts, and nothing else.
    for (const n of [1, 2, 3, 4, 5]) await STEPS.set(tab, [`eq${n}_on`, 0])
    await STEPS.set(tab, ['eq2_on', 1])
    await STEPS.set(tab, ['eq2_shape', 1])
    await STEPS.set(tab, ['eq2_hz', 1000])
    await STEPS.set(tab, ['eq2_gain', 6])
    assert.deepEqual(await is(), [true, 'false'], 'nothing has been heard')
    await hear(bass)
    await wait(3100)
    // A gap counts for nothing.
    await hear(none)
    assert.deepEqual(await is(), [true, 'false'], 'nor for long enough')
    await hear(bass)
    assert.deepEqual(await is(), [false, 'false'])
    await click(tab, ears)
    assert.deepEqual(await is(), [false, 'true'])
    assert.is(await eqValue(tab, 'auto_gain'), 1, 'and Auto gain is on')
    assert.is(await says(), ' -6.0 dB')
    // A preset is a sound for any song, and leaves what was heard in this.
    await tab.evaluate(`window.kit.session.apply(
      window.kit.store.get().values.map(() => 0)) ?? true`)
    assert.is(await eqValue(tab, 'eq2_on'), 0, 'the bands are the preset\'s')
    assert.deepEqual(await is(), [false, 'true'])
    await undo(tab)
    assert.is(await says(), ' -6.0 dB')
    // One step, and pressed again it is the average, with Auto gain left on.
    await undo(tab)
    assert.deepEqual(await is(), [false, 'false'])
    assert.is(await eqValue(tab, 'auto_gain'), 0)
    await click(tab, ears)
    await click(tab, ears)
    assert.deepEqual(await is(), [false, 'false'])
    assert.is(await eqValue(tab, 'auto_gain'), 1)
    assert.not(await says(), ' -6.0 dB')
  })
})

test('Match once sets Output by what was heard, and lets Match go, as one step', async (assert) => {
  const once = '[aria-label="Match once"]'
  await onGallery('gained', [], async (tab) => {
    const isOff = () => tab.evaluate(
      `document.querySelector('${once}').disabled`)
    const at = async () => [
      Math.round(10 * await eqValue(tab, 'output') * 36 - 240) / 10,
      await eqValue(tab, 'match')
    ]
    const says = (came, goes) => hearIt(tab,
      { ...noted(-20, -20), matched: [came, goes] })
    const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
    assert.true(await isOff(), 'nothing has been heard')
    await STEPS.set(tab, ['match', 1])
    await STEPS.set(tab, ['output', 2])
    await says(-20, -14)
    assert.true(await isOff(), 'nor for long enough')
    await wait(1100)
    await says(-20, -14)
    assert.false(await isOff())
    // The page is told of a level in tenths and Match had it 2 dB over what
    // came in: it stays so.
    await click(tab, once)
    assert.deepEqual(await at(), [-4, 0])
    await undo(tab)
    assert.deepEqual(await at(), [2, 1], 'one step for the two')
    // With Match off it is by the two alone, and pressed again it stays.
    await STEPS.set(tab, ['match', 0])
    await click(tab, once)
    assert.deepEqual(await at(), [-6, 0])
    await click(tab, once)
    assert.deepEqual(await at(), [-6, 0])
    // A band moved, and what was heard before it is no measure of it.
    await STEPS.set(tab, ['eq3_gain', 12])
    assert.true(await isOff())
    // What is sent without the two, as while a band is listened to, counts
    // for nothing.
    await hearIt(tab, noted(-20, -20))
    await wait(1100)
    await hearIt(tab, noted(-20, -20))
    assert.true(await isOff())
  })
})

test('auto gain says how much the bands are made up for, as they move', async (assert) => {
  const gain = { sel: '.kit-option', text: 'Auto gain' }
  const says = (tab) => tab.evaluate(
    `find(${JSON.stringify(gain)}).textContent`)
  await onGallery('gained', [], async (tab) => {
    assert.is(await says(tab), 'Auto gain', 'off, it does nothing')
    await click(tab, gain)
    const before = await says(tab)
    assert.true(/^Auto gain [+-]\d+\.\d dB$/.test(before), before)
    await STEPS.set(tab, ['eq3_gain', 12])
    const db = (said) => Number(said.match(/[+-][\d.]+/)[0])
    assert.true(db(await says(tab)) < db(before) - 1, await says(tab))
    // One switched off counts for nothing.
    await STEPS.set(tab, ['eq3_bypass', 1])
    assert.true(db(await says(tab)) > db(before))
  })
})

test('the piano under an equaliser says the note of the band and can be put away', async (assert) => {
  const pick = { sel: '[data-setting="piano"] .kit-option', text: 'Away' }
  const low = `(() => {
    const c = document.querySelector('${EQ_GLASS} canvas')
    const by = c.width / c.clientWidth
    return [...c.getContext('2d').getImageData(0, c.height - Math.round(4 * by),
      c.width, 1).data].filter((v, i) => i % 4 === 3 && v > 80).length
  })()`
  await onEq([], async (tab) => {
    await settle(tab)
    const drawn = await tab.evaluate(low)
    assert.true(drawn > 500, `${drawn} pixels of keys`)
    // The third band is at 2.4 kHz.
    await click(tab, '.kit-eq-round[aria-label="The band after"]')
    await click(tab, '.kit-eq-round[aria-label="The band after"]')
    const note = () => attr(tab, '.kit-eq-values .kit-title', 'data-note')
    assert.is(await note(), 'D7 +37')
    await STEPS.set(tab, ['eq3_hz', 440])
    await settle(tab)
    assert.is(await note(), 'A4')
    await click(tab, '.kit-settings')
    await click(tab, pick)
    await STEPS.key(tab, ['Escape'])
    await settle(tab)
    assert.true(await tab.evaluate(low) < drawn / 4)
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

// A press on the piano under the picture at a pitch, let go of after a drag
// of so many pixels along it, a few at a time.
const pressKeys = async (tab, hz, by = 0, { count = 1, hold = false } = {}) => {
  const [left, foot, wide] = await tab.evaluate(`(() => {
    const r = document.querySelector('${EQ_GLASS}').getBoundingClientRect()
    return [r.left, r.bottom, r.width]
  })()`)
  const x = left + Math.log(hz / 20) / Math.log(1000) * wide
  // Low on it, where the white keys are.
  const at = (type, more) => tab.send('Input.dispatchMouseEvent', {
    type, y: foot - 3, button: 'left', buttons: 1, clickCount: count, ...more
  })
  await at('mouseMoved', { x, button: 'none', buttons: 0 })
  await at('mousePressed', { x })
  for (let i = 1; i <= 4 && by; i++) {
    await at('mouseMoved', { x: x + by * i / 4 })
  }
  if (!hold) await at('mouseReleased', { x: x + by })
}

test('a key of the piano takes the band to its note, and a drag goes from note to note', async (assert) => {
  await onEq([], async (tab) => {
    const hz = async (n) => (await eqPlains(tab, 'hz', [n]))[0]
    const cents = (is, want) => Math.abs(1200 * Math.log2(is / want))
    await pressGlass(tab, THIRD)
    const before = await hz(3)
    await pressKeys(tab, 440)
    assert.true(cents(await hz(3), 440) < 1, `${await hz(3)} Hz`)
    assert.is(await attr(tab, '.kit-eq-values .kit-title', 'data-note'), 'A4')
    await undo(tab)
    assert.is(await hz(3), before, 'one step')

    // Dragged, every place it comes to is a note.
    await pressKeys(tab, 440, 61, { hold: true })
    const there = 12 * Math.log2(await hz(3) / 440)
    assert.true(there > 4 && Math.abs(there - Math.round(there)) < 0.01,
      `${there} semitones`)
    await release(tab)
    await undo(tab)
    assert.is(await hz(3), before, 'and is one step as well')
    assert.is(await tab.evaluate('window.kit.session.canUndo'), false)

    // Low down a note is as true: E1 is no whole number of hertz.
    await pressKeys(tab, 41.2)
    assert.true(cents(await hz(3), 41.203) < 1, `${await hz(3)} Hz`)
    await undo(tab)

    // One with another band on it is that band's.
    await pressKeys(tab, await hz(2))
    assert.is(await eqBandSaid(tab), 'Band 2 of 5')
    // Two presses put one more there, and leave the one chosen be.
    const second = await hz(2)
    await pressKeys(tab, 1046.5)
    await pressKeys(tab, 1046.5, 0, { count: 2 })
    assert.is(await hz(2), second)
    assert.true(cents(await hz(6), 1046.5) < 1, `${await hz(6)} Hz`)
    assert.is(await eqValue(tab, 'eq6_on'), 1)
    assert.is(await eqBandSaid(tab), 'Band 3 of 6')
    await undo(tab)
    assert.is(await eqValue(tab, 'eq6_on'), 0)

    // From the keyboard, to the note it is nearest.
    await pressGlass(tab, THIRD)
    await STEPS.key(tab, ['n'])
    const off = 12 * Math.log2(await hz(3) / 440)
    assert.true(Math.abs(off - Math.round(off)) < 0.01, `${off}`)
    assert.is(Math.round(off), 29, 'D7')
  })
})

test('a peak of the sound is grabbed to put a band there, as one step to undo', async (assert) => {
  const grab = '.kit-eq-words button:nth-child(2)'
  // The note's place: its step of 160 across, and its height of 96 dB.
  const at = [71.5 / 160, 1 - 0.8 * (1 - 20 / 96)]
  await onEq([], async (tab) => {
    await hearIt(tab, noted(-60, -20))
    assert.is(await text(tab, grab), 'Grab a peak')
    await click(tab, grab)
    assert.is(await pressed(tab, grab), 'true')
    await STEPS.pressAt(tab, [EQ_GLASS, at, 0, 40])
    assert.is(await eqBandSaid(tab), 'Band 3 of 6')
    await release(tab)
    const [hz] = await eqPlains(tab, 'hz', [6])
    assert.true(Math.abs(12 * Math.log2(hz / 440)) < 0.6, `at ${hz} Hz`)
    assert.true((await eqPlains(tab, 'gain', [6]))[0] < -1, 'pulled down')
    assert.is(await pressed(tab, grab), 'false', 'one press, one band')
    const [q] = await eqPlains(tab, 'q', [6])
    assert.true(q > 6 && q <= 12, `as narrow as the peak: ${q}`)
    await undo(tab)
    assert.is(await eqValue(tab, 'eq6_on'), 0)
    assert.is(await tab.evaluate('window.kit.session.canUndo'), false)

    // With nothing standing out it says so, and Escape leaves it.
    await click(tab, grab)
    await STEPS.key(tab, ['Escape'])
    assert.is(await pressed(tab, grab), 'false')
    for (let i = 0; i < 40; i++) await hearIt(tab, noted(-60, -60))
    await click(tab, grab)
    assert.is(await text(tab, '.kit-eq-said'), 'No peak stands out')
  })
})

test('a peak is chosen and taken from the keyboard, and the sound goes on after', async (assert) => {
  const grab = '.kit-eq-words button:nth-child(2)'
  const freeze = '.kit-eq-words button:first-child'
  // Two notes, the one at 440 Hz standing out furthest.
  const two = noted(-60, -20)
  two.around.eq[1] = two.around.eq[1].map((v, i) => (i === 120 ? -300 : v))
  await onEq([], async (tab) => {
    await hearIt(tab, two)
    await click(tab, grab)
    await STEPS.key(tab, ['ArrowRight'])
    await STEPS.key(tab, ['Enter'])
    const [hz] = await eqPlains(tab, 'hz', [6])
    const at = 20 * 1000 ** (120.5 / 160)
    assert.true(Math.abs(12 * Math.log2(hz / at)) < 0.6, `at ${hz} Hz`)
    assert.is(await pressed(tab, grab), 'false')
    assert.is(await pressed(tab, freeze), 'false')
    await undo(tab)
    assert.is(await eqValue(tab, 'eq6_on'), 0, 'one step')
    // Held still before, it is held still after.
    await click(tab, freeze)
    await click(tab, grab)
    await STEPS.key(tab, ['Enter'])
    assert.true(await eqValue(tab, 'eq6_on') === 1)
    assert.is(await pressed(tab, freeze), 'true')
  })
})

test('bands put where there were none are shown', async (assert) => {
  await onGallery('sides', [], async (tab) => {
    await click(tab, { sel: '.kit-eq-side', text: 'After the room' })
    const said = '.kit-eq-row:not([hidden]) .kit-eq-select'
    assert.is(await text(tab, said), 'No bands')
    await STEPS.set(tab, ['post1_on', 1])
    assert.is(await text(tab, said), 'Band 1 of 1')
  })
})

// What a theme may set beyond our two (docs/themes.md). The jobs are
// read off the page as it draws them.
const CHOSEN = '.kit-option[aria-pressed="true"]'
const drawnAs = (set) => `(() => {
  const root = document.documentElement
  Object.entries(${JSON.stringify(set)}).forEach(([name, value]) =>
    root.style.setProperty(name, value))
  const probe = document.createElement('i')
  probe.style.color = 'var(--ink)'
  document.body.append(probe)
  const of = (sel) => getComputedStyle(document.querySelector(sel))
  const said = {
    ink: getComputedStyle(probe).color,
    chosen: of('${CHOSEN}').backgroundColor,
    glow: of('${CHOSEN}').boxShadow,
    other: of('.kit-option[aria-pressed="false"]').color,
    value: of('.kit-value').color
  }
  probe.remove()
  return said
})()`

test('in our own themes what is chosen is ink and nothing glows', async (assert) => {
  await onGallery('main', [], async (tab) => {
    const said = await tab.evaluate(drawnAs({}))

    assert.is(said.chosen, said.ink)
    assert.is(said.glow, 'none')
  })
})

test('a theme sets what is chosen and its glow, and ink stays ink', async (assert) => {
  const orchid = 'rgb(200, 107, 255)'
  const theme = { '--chosen': orchid, '--glow': `0 0 18px ${orchid}` }
  await onGallery('main', [], async (tab) => {
    const before = await tab.evaluate(drawnAs({}))
    const said = await tab.evaluate(drawnAs(theme))

    assert.is(said.chosen, orchid)
    assert.true(said.glow.includes('18px'))
    assert.is(said.ink, before.ink)
    assert.is(said.other, before.other)
    assert.is(said.value, before.value)
  })
})

test('settings say which theme files were left out, and where they go', async (
  assert
) => {
  const told = {
    type: 'themes',
    themes: [{ name: 'Dusk', base: 'dark', vars: { '--chosen': '#C86BFF' } }],
    refused: [{ file: 'pale.json', why: 'its ink cannot be read on its sheet' }],
    folder: '/somewhere/doesdev/themes'
  }
  const left = 'document.querySelector(".kit-themes-left")?.textContent ?? null'
  const tabbed = (name) => ({ sel: '.kit-drawer-tab', text: name })
  await onGallery('main', [], async (tab) => {
    await click(tab, '.kit-settings')
    // Until the host side has read the folder there is nothing to say.
    assert.is(await tab.evaluate(left), null)
    await tab.evaluate(`window.kit.receive(${JSON.stringify(told)}) ?? true`)
    const said = await tab.evaluate(left)
    assert.true(said.includes('pale.json was left out: its ink cannot be read'))
    assert.true(said.includes('Your own themes go in /somewhere/doesdev/themes'))
    // The theme that was taken is offered beside ours, and put on.
    await click(tab, { sel: '[data-setting="theme"] .kit-option', text: 'Dusk' })
    assert.is(await tab.evaluate('document.documentElement.dataset.look'), 'Dusk')
    // It is about how things look, and said only there.
    await click(tab, tabbed('Feel'))
    assert.is(await tab.evaluate(left), null)
  })
})

test('a plugin can have a theme of its own, and the others keep theirs', async (assert) => {
  const root = (name) =>
    `document.documentElement.dataset.${name} ?? null`
  const pick = (row, text) => ({ sel: `[data-setting="${row}"] .kit-option`, text })
  const chosen = (row) => `[...document.querySelectorAll(
    '[data-setting="${row}"] [aria-pressed="true"]')]
    .map((el) => el.textContent).join()`
  const themes = {
    type: 'themes',
    themes: [{ name: 'Dusk', base: 'dark', vars: { '--chosen': '#C86BFF' } }],
    folder: '/somewhere/doesdev/themes'
  }
  const WHOSE = 'theme-is-for'
  await onGallery('main', [], async (tab) => {
    const choices = async () => (await posted(tab))
      .filter(({ type }) => type === 'choice').map(({ key, value }) => [key, value])
    const drawn = async () =>
      [await tab.evaluate(root('look')), await tab.evaluate(root('theme'))]
    await STEPS.tell(tab, [themes])
    await click(tab, '.kit-settings')
    await click(tab, pick('theme', 'Light'))
    assert.is(await tab.evaluate(chosen(WHOSE)), 'Every plugin')

    // Its own starts as what it is drawn in, and goes its own way.
    await click(tab, pick(WHOSE, 'Gallery alone'))
    assert.deepEqual(await drawn(), [null, 'light'])
    await click(tab, pick('theme', 'Dusk'))
    assert.deepEqual(await drawn(), ['Dusk', 'dark'])
    assert.is(await tab.evaluate(chosen('theme')), 'Dusk')
    assert.deepEqual(await choices(), [['theme', 'light'],
      ['theme.gallery', 'light'], ['theme.gallery', 'Dusk']])
    await click(tab, pick('theme', 'Auto'))
    assert.deepEqual((await choices()).at(-1), ['theme.gallery', 'system'])
    assert.is(await tab.evaluate(chosen(WHOSE)), 'Gallery alone')

    // Chosen for it in another host, it is followed, and another
    // plugin's is not this one's.
    await STEPS.tell(tab, [{
      type: 'choices',
      values: { theme: 'dark', 'theme.gallery': 'light', 'theme.undertow': 'Dusk' }
    }])
    assert.deepEqual(await drawn(), [null, 'light'])
    // The button in the header changes the one it has.
    await tab.evaluate("document.querySelector('.kit-theme').click() ?? true")
    assert.deepEqual((await choices()).at(-1), ['theme.gallery', 'dark'])
    await STEPS.tell(tab, [{
      type: 'choices', values: { theme: 'light', 'theme.gallery': 'dark' }
    }])
    assert.deepEqual(await drawn(), [null, 'dark'])
    // Back with the rest, it is as they are.
    await click(tab, pick(WHOSE, 'Every plugin'))
    assert.deepEqual((await choices()).at(-1), ['theme.gallery', 'all'])
    assert.deepEqual(await drawn(), [null, 'light'])

    await tab.evaluate(`document.querySelector('.kit-themes-left')
      .scrollIntoView() ?? true`)
    await click(tab, { sel: '.kit-themes-left .kit-option', text: 'Open the folder' })
    assert.deepEqual((await posted(tab)).at(-1), { type: 'themes-open' })
  })
})

test('a theme is made on the page, seen as it is, and kept', async (assert) => {
  const root = (name) => `document.documentElement.dataset.${name} ?? null`
  const painted = (name) => `document.documentElement.style
    .getPropertyValue('${name}')`
  const row = (name, inside) => `[data-own="${name}"] ${inside}`
  const DUSK = {
    name: 'Dusk',
    base: 'dark',
    vars: { '--chosen': '#C86BFF' },
    made: { colours: { chosen: '#C86BFF' }, glow: null }
  }
  const list = {
    type: 'themes', themes: [DUSK], folder: '/somewhere/doesdev/themes'
  }
  await onGallery('main', [], async (tab) => {
    const last = async () => (await posted(tab)).at(-1)
    await STEPS.tell(tab, [{ ...list, themes: [] }])
    await click(tab, '.kit-settings')
    const make = { sel: '.kit-themes-left .kit-option', text: 'Make a theme' }
    await tab.evaluate(`document.querySelector('.kit-themes-left')
      .scrollIntoView() ?? true`)
    await click(tab, make)
    assert.deepEqual(await last(), {
      type: 'theme-try',
      theme: {
        name: '', base: 'dark', colours: {}, glow: { size: 0, strength: 0 }
      }
    })
    // More than the drawer is tall, it scrolls that way and no other.
    assert.true(await tab.evaluate(`[...document.querySelectorAll(
      '.kit-drawer-rows, .kit-drawer-rows *')].every((el) =>
      el.getBoundingClientRect().right <= document.querySelector('.kit-drawer')
        .getBoundingClientRect().right)`))

    // A colour is typed, tried by the host, and drawn as it answers.
    await tab.evaluate(`document.querySelector('${row('Chosen', '.kit-row-value')}')
      .dispatchEvent(new MouseEvent('dblclick', { bubbles: true })) ?? true`)
    await tab.evaluate(`(() => {
      const field = document.querySelector('${row('Chosen', '.kit-entry')}')
      field.value = 'c86bff'
      field.blur()
      return true
    })()`)
    assert.deepEqual((await last()).theme.colours, { chosen: '#C86BFF' })
    await STEPS.tell(tab, [{
      type: 'theme-tried', base: 'dark', vars: DUSK.vars
    }])
    assert.is(await tab.evaluate(painted('--chosen')), '#C86BFF')
    assert.is(await text(tab, row('Chosen', '.kit-row-value')), '#C86BFF')

    // One that could not be read is told, and what could be stays up.
    await STEPS.tell(tab, [{
      type: 'theme-tried', why: 'its ink cannot be read on its sheet (1.2 to 1)'
    }])
    assert.is(await text(tab, '.kit-theme-says'),
      'Its ink cannot be read on its sheet (1.2 to 1)')
    assert.is(await tab.evaluate(painted('--chosen')), '#C86BFF')

    // The picker is moved in without the row it is on being drawn anew.
    assert.true(await tab.evaluate(`(() => {
      const well = document.querySelector('${row('Ink', '.kit-theme-well')}')
      well.value = '#ffeedd'
      well.dispatchEvent(new Event('input', { bubbles: true }))
      window.kit.receive({ type: 'theme-tried', base: 'dark', vars: {} })
      return well.isConnected
    })()`))
    assert.is((await last()).theme.colours.ink, '#FFEEDD')

    // It is not kept without a name, and is put on once it is kept.
    const keep = { sel: '.kit-theme-keep .kit-option', text: 'Keep it' }
    await click(tab, keep)
    assert.is(await text(tab, '.kit-theme-says'), 'Give it a name first')
    await tab.evaluate(`(() => {
      const field = document.querySelector('.kit-theme-name')
      field.value = 'Dusk'
      field.dispatchEvent(new Event('input'))
      return true
    })()`)
    await click(tab, keep)
    const kept = await last()
    assert.deepEqual([kept.type, kept.theme.name, kept.over],
      ['theme-save', 'Dusk', null])
    await STEPS.told(tab, [[list, { type: 'theme-tried', saved: 'Dusk' }]])
    assert.false(await has(tab, '.kit-drawer'))
    assert.is(await tab.evaluate(root('look')), 'Dusk')

    // Changed later it goes on from what it was; put away, nothing of
    // what was tried stays.
    await click(tab, '.kit-settings')
    await click(tab, { sel: '.kit-themes-left .kit-option', text: 'Change Dusk' })
    assert.is(await text(tab, row('Chosen', '.kit-row-value')), '#C86BFF')
    await click(tab, { sel: row('Chosen', '.kit-option'), text: 'Ours' })
    assert.deepEqual((await last()).theme.colours, {})
    await STEPS.tell(tab, [{ type: 'theme-tried', base: 'dark', vars: {} }])
    assert.is(await tab.evaluate(painted('--chosen')), '')
    await STEPS.key(tab, ['Escape'])
    assert.is(await tab.evaluate(painted('--chosen')), '#C86BFF')
  })
})

test('a product of its own wears its wordmark and says who made it', async (
  assert
) => {
  const said = (sel) =>
    `document.querySelector('${sel}')?.textContent ?? null`
  // At the wider window such a product has: beside the kit's own
  // tools a wordmark and a transport do not fit a daily plugin's.
  const wide = (fn) => withGallery((site) => withBrowser(async (browser) => {
    const tab = await openGallery(browser, site, {
      name: 'test', page: 'product', size: [960, 640], steps: []
    })
    try {
      await fn(tab)
    } finally {
      await tab.close()
    }
  }))
  await wide(async (tab) => {
    assert.is(await tab.evaluate(said('.kit-wordmark .kit-name')), 'songbird')
    assert.is(await tab.evaluate(said('.kit-by')), 'by DAP')
    // The mark is a daily plugin's; a product has its own name there.
    assert.false(await has(tab, '.kit-mark'))
    assert.deepEqual(await tab.evaluate(spills), [])
  })
  await onGallery('main', [], async (tab) => {
    assert.true(await has(tab, '.kit-mark'))
    assert.false(await has(tab, '.kit-by'))
  })
})

test('play and record are pressed on and off, each on its own', async (
  assert
) => {
  const pressed = (kind) =>
    `document.querySelector('.kit-${kind}').getAttribute('aria-pressed')`
  const both = async (tab) =>
    [await tab.evaluate(pressed('play')), await tab.evaluate(pressed('record'))]
  await onGallery('product', [], async (tab) => {
    assert.deepEqual(await both(tab), ['false', 'false'])
    await click(tab, '.kit-play')
    assert.deepEqual(await both(tab), ['true', 'false'])
    await click(tab, '.kit-record')
    assert.deepEqual(await both(tab), ['true', 'true'])
    await click(tab, '.kit-play')
    assert.deepEqual(await both(tab), ['false', 'true'])
    // Each says what it is to someone who cannot see it.
    assert.is(await tab.evaluate(
      'document.querySelector(".kit-record").getAttribute("aria-label")'),
    'Record')
  })
})

test('a task takes the window and gives it back as it was', async (assert) => {
  const open = async (fn) => withGallery((site) =>
    withBrowser(async (browser) => {
      const tab = await openGallery(browser, site, {
        name: 'test', page: 'product', size: [960, 640], steps: []
      })
      try {
        await fn(tab)
        if (tab.errors.length) throw new Error(tab.errors.join('; '))
      } finally {
        await tab.close()
      }
    }))
  const shown = `[...document.querySelectorAll('#app > *')]
    .filter((el) => !el.hidden)
    .map((el) => el.dataset.task ?? el.className.split(' ')[0])`
  const feel = `document.querySelector('.kit-sheet:not([data-task]) ` +
    `.kit-slider-track').style.getPropertyValue('--at')`
  await open(async (tab) => {
    assert.deepEqual(await tab.evaluate(shown), ['kit-glass', 'kit-sheet'])
    await STEPS.slide(tab, [`${key('cutoff')} .kit-slider-track`, 40])
    const left = await tab.evaluate(feel)

    await click(tab, { sel: '.kit-starts', text: 'Edit notes' })
    assert.deepEqual(await tab.evaluate(shown), ['Notes', 'Notes'])
    assert.is(await text(tab, '.kit-task-name'), 'Notes')
    assert.deepEqual(await tab.evaluate(spills), [])
    // Back gives the window back, with what was there as it was left.
    await click(tab, '.kit-back')
    assert.deepEqual(await tab.evaluate(shown), ['kit-glass', 'kit-sheet'])
    assert.is(await tab.evaluate(feel), left)
    assert.false(await has(tab, '[data-task]'))

    // Escape does the same, after putting away whatever is open in it.
    await click(tab, { sel: '.kit-starts', text: 'Edit notes' })
    await STEPS.key(tab, ['Escape'])
    assert.deepEqual(await tab.evaluate(shown), ['kit-glass', 'kit-sheet'])
  })
})

test('a drawer with more tabs than fit shows there are more and reaches each', async (
  assert
) => {
  await withGallery((site) => withBrowser(async (browser) => {
    const tab = await openGallery(browser, site, {
      name: 'test', page: 'product', size: [960, 640], steps: []
    })
    const strip = '.kit-drawer-tabs'
    const more = () => tab.evaluate(
      `document.querySelector('${strip}').dataset.more ?? ''`)
    // Whether the chosen tab lies wholly inside the strip.
    const chosenShows = () => tab.evaluate(`(() => {
      const box = document.querySelector('${strip}').getBoundingClientRect()
      const r = document.querySelector(
        '${strip} [aria-selected="true"]').getBoundingClientRect()
      return r.left >= box.left - 1 && r.right <= box.right + 1
    })()`)
    try {
      await click(tab, { sel: '.kit-starts', text: 'More' })
      assert.deepEqual(await tab.evaluate(spills), [])
      // There are more than fit, and the strip says which way.
      assert.is(await more(), 'after')
      assert.true(await chosenShows())
      // The last is reached by the keys from the first, and shows.
      await tab.evaluate(
        `document.querySelector('${strip} [aria-selected="true"]').focus()`)
      await STEPS.key(tab, ['End'])
      assert.is(await text(tab, `${strip} [aria-selected="true"]`), 'Stereo')
      assert.true(await chosenShows())
      assert.is(await more(), 'before')
      assert.true(await has(tab,
        '.kit-drawer .kit-prefs-row[data-key="mid"]'))
      await STEPS.key(tab, ['ArrowLeft'])
      assert.is(await text(tab, `${strip} [aria-selected="true"]`), 'Shape')
      assert.true(await chosenShows())
      await STEPS.key(tab, ['Home'])
      assert.is(await text(tab, `${strip} [aria-selected="true"]`), 'Filter')
      assert.is(await more(), 'after')
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
    } finally {
      await tab.close()
    }
  }))
})

test('a list longer than the window stays inside it and scrolls', async (
  assert
) => {
  await onGallery('product', [], async (tab) => {
    await tab.evaluate(`import('./kit/kit.js').then((kit) => {
      const long = kit.picker('Family', {
        said: () => 'Long',
        items: () => Array.from({ length: 40 }, (_, i) =>
          ['Family ' + (i + 1), i === 30, () => {}])
      })
      long.id = 'long'
      document.querySelector('.kit-header').append(long)
      return true
    })`)
    await click(tab, '#long')
    const [inside, scrolls, shows] = await tab.evaluate(`(() => {
      const app = document.getElementById('app').getBoundingClientRect()
      const menu = document.querySelector('.kit-pop')
      const r = menu.getBoundingClientRect()
      const on = [...menu.querySelectorAll('button')][30]
        .getBoundingClientRect()
      return [
        r.top >= app.top && r.bottom <= app.bottom + 1,
        menu.scrollHeight > menu.clientHeight,
        on.top >= r.top && on.bottom <= r.bottom + 1
      ]
    })()`)
    // All of it is in the window, the rest is a scroll away, and it
    // opens on the one that is chosen.
    assert.true(inside)
    assert.true(scrolls)
    assert.true(shows)
  })
})

test('a list of things of a product is picked from by press and by key', async (
  assert
) => {
  await withGallery((site) => withBrowser(async (browser) => {
    const tab = await openGallery(browser, site, {
      name: 'test', page: 'product', size: [960, 640], steps: []
    })
    const list = '.kit-drawer .kit-own-list'
    const chosen = () => tab.evaluate(
      `[...document.querySelectorAll('${list} [aria-selected="true"]')]
        .map((el) => el.querySelector('b').textContent).join()`)
    const held = () => tab.evaluate(
      "document.activeElement.querySelector('b')?.textContent ?? ''")
    try {
      await click(tab, { sel: '.kit-starts', text: 'More' })
      await click(tab, { sel: '.kit-drawer-tab', text: 'Takes' })
      assert.is(await tab.evaluate(
        `document.querySelector('${list}').getAttribute('role')`), 'listbox')
      assert.is(await tab.evaluate(
        `document.querySelectorAll('${list} [role="option"]').length`), 3)
      // Each says what it is, a line about it, and a word at its end.
      assert.is(await text(tab, `${list} [role="option"] small`),
        'Voice, 8 bars')
      assert.is(await text(tab, `${list} [role="option"] .kit-own-item-end`),
        '0:16')
      assert.is(await chosen(), 'Take 3')
      // A press picks, and it is the product's to hear.
      await click(tab, { sel: `${list} [role="option"]`, text: 'Take 2' })
      assert.is(await chosen(), 'Take 2')
      // The arrows walk the list from the one picked, which is the
      // one Tab lands on; Enter picks.
      assert.is(await tab.evaluate(
        `document.querySelector('${list} [tabindex="0"] b').textContent`),
      'Take 2')
      await tab.evaluate(
        `document.querySelector('${list} [tabindex="0"]').focus()`)
      await STEPS.key(tab, ['ArrowDown'])
      assert.is(await held(), 'Take 1')
      await STEPS.key(tab, ['ArrowDown'])
      assert.is(await held(), 'Take 1')
      await STEPS.key(tab, ['Home'])
      assert.is(await held(), 'Take 3')
      await STEPS.key(tab, ['Enter'])
      assert.is(await chosen(), 'Take 3')
      assert.is(await held(), 'Take 3')
      assert.deepEqual((await posted(tab)).filter((m) => m.type === 'set'), [])
      assert.deepEqual(await tab.evaluate(spills), [])
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
    } finally {
      await tab.close()
    }
  }))
})

test('typing in a field of a product is told to it, and the arrow goes to its list', async (
  assert
) => {
  await withGallery((site) => withBrowser(async (browser) => {
    const tab = await openGallery(browser, site, {
      name: 'test', page: 'product', size: [960, 640], steps: []
    })
    const names = () => tab.evaluate(
      `[...document.querySelectorAll('.kit-drawer .kit-own-item b')]
        .map((el) => el.textContent).join()`)
    const type = (words) => tab.evaluate(`(() => {
      const field = document.querySelector('.kit-drawer .kit-own-find')
      field.focus()
      field.value = ${JSON.stringify(words)}
      field.dispatchEvent(new Event('input', { bubbles: true }))
      return true
    })()`)
    try {
      await click(tab, { sel: '.kit-starts', text: 'More' })
      await click(tab, { sel: '.kit-drawer-tab', text: 'Takes' })
      assert.is(await tab.evaluate(`document.querySelector(
        '.kit-drawer .kit-own-find').getAttribute('aria-label')`),
      'Find a take')
      await type('bass')
      assert.is(await names(), 'Take 1')
      // The field keeps the keyboard and what was typed while the
      // product draws again round it.
      assert.deepEqual(await tab.evaluate(`(({ activeElement: el }) =>
        [el.className.includes('kit-own-find'), el.value])(document)`),
      [true, 'bass'])
      // Down from the field is the first of what was found.
      await STEPS.key(tab, ['ArrowDown'])
      assert.is(await tab.evaluate(
        "document.activeElement.querySelector('b')?.textContent ?? ''"),
      'Take 1')
      // Nothing found is said, and Escape in the field empties it
      // before it shuts anything.
      await type('zither')
      assert.is(await text(tab, '.kit-drawer .kit-own-none'),
        'No take goes by "zither"')
      await STEPS.key(tab, ['Escape'])
      assert.true(await has(tab, '.kit-drawer'))
      assert.is(await names(), 'Take 3,Take 2,Take 1')
      assert.deepEqual(await tab.evaluate(spills), [])
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
    } finally {
      await tab.close()
    }
  }))
})

test('a row of a list has things to do to it, by press and by key', async (
  assert
) => {
  await withGallery((site) => withBrowser(async (browser) => {
    const tab = await openGallery(browser, site, {
      name: 'test', page: 'product', size: [960, 640], steps: []
    })
    const list = '.kit-drawer .kit-own-list'
    const names = () => tab.evaluate(
      `[...document.querySelectorAll('${list} .kit-own-item b')]
        .map((el) => el.textContent).join()`)
    const menu = () => tab.evaluate(
      `[...document.querySelectorAll('.kit-pop button span')]
        .map((el) => el.textContent).join()`)
    try {
      await click(tab, { sel: '.kit-starts', text: 'More' })
      await click(tab, { sel: '.kit-drawer-tab', text: 'Takes' })
      // Each row with something to do has a button for it, named for
      // the row, which is not the row's own press.
      assert.is(await tab.evaluate(`document.querySelector(
        '${list} .kit-own-more').getAttribute('aria-label')`),
      'More for Take 3')
      await click(tab, `${list} .kit-own-line:nth-child(2) .kit-own-more`)
      assert.is(await menu(), 'Rename,Delete')
      await click(tab, { sel: '.kit-pop button', text: 'Delete' })
      assert.is(await names(), 'Take 3,Take 1')
      // By key: right from a row is its star and then its button, left
      // is back, and
      // Delete on a row does what its list says Delete does.
      await tab.evaluate(
        `document.querySelector('${list} [tabindex="0"]').focus()`)
      await STEPS.key(tab, ['ArrowRight'])
      assert.is(await tab.evaluate(
        "document.activeElement.getAttribute('aria-label')"),
      'Put Take 3 in your favourites')
      await STEPS.key(tab, ['ArrowRight'])
      await STEPS.key(tab, ['ArrowRight'])
      assert.is(await tab.evaluate(
        "document.activeElement.getAttribute('aria-label')"),
      'More for Take 3')
      await STEPS.key(tab, ['ArrowLeft'])
      await STEPS.key(tab, ['ArrowLeft'])
      assert.is(await tab.evaluate(
        "document.activeElement.querySelector('b')?.textContent ?? ''"),
      'Take 3')
      await STEPS.key(tab, ['ArrowDown'])
      await STEPS.key(tab, ['Delete'])
      assert.is(await names(), 'Take 3')
      // The keyboard is left on a row, not lost with the one that went.
      assert.is(await tab.evaluate(
        "document.activeElement.querySelector('b')?.textContent ?? ''"),
      'Take 3')
      assert.deepEqual(await tab.evaluate(spills), [])
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
    } finally {
      await tab.close()
    }
  }))
})

test('a favourite in a list is starred where it is and comes first from then on', async (
  assert
) => {
  const list = '.kit-drawer .kit-own-list'
  const takes = async (tab, name = 'Takes') => {
    await click(tab, { sel: '.kit-starts', text: 'More' })
    await click(tab, { sel: '.kit-drawer-tab', text: name })
  }
  await onGallery('product', [], async (tab) => {
    const names = () => tab.evaluate(
      `[...document.querySelectorAll('${list} .kit-own-item b')]
        .map((el) => el.textContent).join()`)
    const pressed = () => tab.evaluate(
      `[...document.querySelectorAll('${list} .kit-own-star')]
        .map((el) => el.getAttribute('aria-pressed')).join()`)
    const star = `${list} .kit-own-line:nth-child(3) .kit-own-star`
    await takes(tab)
    assert.is(await names(), 'Take 3,Take 2,Take 1')
    // Seen before a row is looked at, or nobody would know of it.
    const seen = `+getComputedStyle(document.querySelector('${star}')).opacity`
    assert.is(await tab.evaluate(seen), 0.3)
    await click(tab, star)
    // The row stays under the pointer, and is not picked by it.
    assert.is(await names(), 'Take 3,Take 2,Take 1')
    assert.is(await pressed(), 'false,false,true')
    await click(tab, '.kit-done')
    await takes(tab)
    assert.is(await names(), 'Take 1,Take 3,Take 2')
    await click(tab, `${list} .kit-own-line:first-child .kit-own-star`)
    await click(tab, '.kit-done')
    await takes(tab)
    assert.is(await names(), 'Take 3,Take 2,Take 1')
    await click(tab, '.kit-done')

    // Where the host keeps files they are kept there.
    await STEPS.tell(tab, [{
      type: 'presets', list: [], dir: 'x', favourites: { takes: ['Take 2'] }
    }])
    await takes(tab)
    assert.is(await names(), 'Take 2,Take 3,Take 1')
    await click(tab, star)
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'favourite', list: 'takes', name: 'Take 1', on: true })
    assert.is(await pressed(), 'true,false,true')
  })
})

// ---- a long list, heard, named, tagged and picked from by the handful

const OWN = '.kit-drawer .kit-own-list'
const rowNames = `[...document.querySelectorAll('${OWN} .kit-own-item b')]
  .map((el) => el.textContent)`
const onRow = `document.activeElement.querySelector('b')?.textContent ?? ''`
const openLoops = async (tab) => {
  await click(tab, { sel: '.kit-starts', text: 'Loops' })
}
const onLoops = (fn) => onGallery('loops', [], async (tab) => {
  await openLoops(tab)
  await fn(tab)
})
const rowOf = (name) => `[...document.querySelectorAll('${OWN} .kit-own-item')]
  .find((el) => el.querySelector('b').textContent === '${name}')`
// A pointer's own doings on a row, with the keys held as it was pressed.
const point = (tab, name, type, given = {}) => tab.evaluate(`(() => {
  const el = ${rowOf(name)}
  const box = el.getBoundingClientRect()
  el.dispatchEvent(new PointerEvent('${type}', {
    bubbles: true, movementX: 3, buttons: 0, clientX: box.left + 20,
    clientY: box.top + 10, ...${JSON.stringify(given)}
  }))
  return true
})()`)
const pressRow = (tab, name, keys = {}) => tab.evaluate(`(() => {
  ${rowOf(name)}.dispatchEvent(new MouseEvent('click', {
    bubbles: true, ...${JSON.stringify(keys)}
  }))
  return true
})()`)

test('a list of thousands draws what is in sight and is walked end to end', async (assert) => {
  await onLoops(async (tab) => {
    const count = `document.querySelectorAll('${OWN} .kit-own-line').length`
    const body = `document.querySelector('.kit-drawer-rows')`
    const settled = () => tab.evaluate(
      `new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r(true))))`)
    await settled()
    assert.true(await tab.evaluate(count) < 80, 'only some are made')
    // It is as long as if they all were.
    const step = await tab.evaluate(`(() => {
      const [a, b] = document.querySelectorAll('${OWN} .kit-own-line')
      return b.offsetTop - a.offsetTop
    })()`)
    const tall = await tab.evaluate(`document.querySelector('${OWN}').offsetHeight`)
    assert.true(Math.abs(tall - step * 5000) < step, `${tall} of ${step * 5000}`)

    // Whatever is scrolled to is there, at its place.
    await tab.evaluate(`(${body}.scrollTop = ${step * 2500}) && true`)
    await settled()
    const seen = await tab.evaluate(`(() => {
      const box = ${body}.getBoundingClientRect()
      const at = document.elementFromPoint(box.left + 60, box.top + box.height / 2)
      return at.closest('.kit-own-line')?.querySelector('b').textContent ?? ''
    })()`)
    const at = Number(seen.replace('Loop ', ''))
    assert.true(at > 2490 && at < 2520, seen)
    assert.true(await tab.evaluate(count) < 80)

    // The keyboard goes from one end to the other and never falls out.
    await tab.evaluate(`${body}.scrollTop = 0; true`)
    await settled()
    await tab.evaluate(`document.querySelector('${OWN} [tabindex="0"]').focus() ?? true`)
    for (const [key, name] of [['End', 'Loop 5000'], ['ArrowUp', 'Loop 4999'],
      ['Home', 'Loop 1'], ['ArrowDown', 'Loop 2']]) {
      await STEPS.key(tab, [key])
      assert.is(await tab.evaluate(onRow), name, key)
      assert.true(await tab.evaluate(`(() => {
        const [box, el] = [${body}, document.activeElement]
          .map((one) => one.getBoundingClientRect())
        return el.top >= box.top - 1 && el.bottom <= box.bottom + 1
      })()`), `${name} is in sight`)
    }
    // Its place is kept while it is scrolled out of what is made.
    await tab.evaluate(`${body}.scrollTop = ${step * 3000}; true`)
    await settled()
    await STEPS.key(tab, ['ArrowDown'])
    assert.is(await tab.evaluate(onRow), 'Loop 3')
    // And said to who cannot see how many there are.
    assert.deepEqual(await tab.evaluate(
      `['aria-posinset', 'aria-setsize'].map((name) => document.activeElement.getAttribute(name))`),
    ['3', '5000'])
    // Drawn again by the product, the keyboard and the place are kept.
    await STEPS.key(tab, ['End'])
    await STEPS.key(tab, ['Enter'])
    assert.is(await tab.evaluate(onRow), 'Loop 5000')
    assert.is(await tab.evaluate('window.loops.chosen'), 'Loop 5000')
  })
})

test('a row is heard by pointing at it, and leaving it any way ends that', async (assert) => {
  await onLoops(async (tab) => {
    const heard = () => tab.evaluate('window.loops.heard.splice(0).join()')
    await point(tab, 'Loop 2', 'pointermove')
    await point(tab, 'Loop 2', 'pointermove')
    assert.is(await heard(), 'Loop 2')
    await point(tab, 'Loop 3', 'pointermove')
    assert.is(await heard(), 'Loop 3')
    // A list that moved under a still pointer changes nothing.
    await point(tab, 'Loop 4', 'pointermove', { movementX: 0 })
    assert.is(await heard(), '')
    // Off the rows.
    await tab.evaluate(`document.querySelector('.kit-drawer .kit-panel-bar')
      .dispatchEvent(new PointerEvent('pointermove', { bubbles: true, movementX: 3 })) || true`)
    assert.is(await heard(), 'quiet')
    // Picked: what was tried is put back before the pick.
    await point(tab, 'Loop 2', 'pointermove')
    await pressRow(tab, 'Loop 2')
    assert.is(await heard(), 'Loop 2,quiet')
    assert.is(await tab.evaluate('window.loops.chosen'), 'Loop 2')
    // The drawer shut from the keyboard with the pointer still there.
    await point(tab, 'Loop 3', 'pointermove')
    await STEPS.key(tab, ['Escape'])
    assert.is(await heard(), 'Loop 3,quiet')
  })
})

test('a row is given a new name where it stands', async (assert) => {
  const field = '.kit-own-typing'
  const type = (words) => `(() => {
    document.querySelector('${field}').value = ${JSON.stringify(words)}
    return true
  })()`
  await onLoops(async (tab) => {
    await tab.evaluate(`document.querySelector('${OWN} [tabindex="0"]').focus() ?? true`)
    await STEPS.key(tab, ['ArrowDown'])
    await STEPS.key(tab, ['F2'])
    assert.is(await tab.evaluate(`document.querySelector('${field}').value`), 'Loop 2')
    assert.true(await tab.evaluate(`document.activeElement.matches('${field}')`))
    await tab.evaluate(type(' Break '))
    await STEPS.key(tab, ['Enter'])
    assert.deepEqual((await tab.evaluate(rowNames)).slice(0, 3), ['Loop 1', 'Break', 'Loop 3'])
    // The keyboard is back on the row, by its new name.
    assert.is(await tab.evaluate(onRow), 'Break')

    // Refused: it stays to be put right, and Escape leaves it as it was.
    await STEPS.key(tab, ['F2'])
    await tab.evaluate(type('Loop 3'))
    await STEPS.key(tab, ['Enter'])
    assert.is(await tab.evaluate(
      `document.querySelector('${field}').getAttribute('aria-invalid')`), 'true')
    assert.is(await tab.evaluate(`document.querySelector('${field}').value`), 'Loop 3')
    await STEPS.key(tab, ['Escape'])
    assert.is(await tab.evaluate(onRow), 'Break')
    assert.true(await has(tab, '.kit-drawer'))
    // From the row's own button too.
    await click(tab, '[aria-label="More for Loop 3"]')
    await click(tab, { sel: '.kit-pop button', text: 'Rename' })
    assert.is(await tab.evaluate(`document.querySelector('${field}').value`), 'Loop 3')
  })
})

test('a list is narrowed by the tags its rows have, and a row is tagged where it stands', async (assert) => {
  const pressed = `[...document.querySelectorAll('.kit-own-tags [aria-pressed="true"]')]
    .map((el) => el.textContent).join()`
  await onLoops(async (tab) => {
    const first = async () => (await tab.evaluate(rowNames)).slice(0, 3).join()
    await click(tab, { sel: '.kit-own-tags .kit-option', text: 'Drums' })
    assert.is(await first(), 'Loop 2,Loop 4,Loop 6')
    await click(tab, { sel: '.kit-own-tags .kit-option', text: 'Slow' })
    assert.is(await first(), 'Loop 6,Loop 12,Loop 18')
    // Kept while the product draws the list again.
    await pressRow(tab, 'Loop 12')
    assert.is(await first(), 'Loop 6,Loop 12,Loop 18')
    assert.is(await tab.evaluate(pressed), 'Drums,Slow')
    await click(tab, { sel: '.kit-own-tags .kit-option', text: 'Drums' })
    assert.is(await first(), 'Loop 3,Loop 6,Loop 9')

    await click(tab, '[aria-label="More for Loop 3"]')
    await click(tab, { sel: '.kit-pop button', text: 'Tags' })
    await tab.evaluate(`(document.querySelector('.kit-own-typing').value = 'slow, Mine') && true`)
    await STEPS.key(tab, ['Enter'])
    // A word already in use keeps how it is written.
    assert.deepEqual(await tab.evaluate(`window.loops.tags['Loop 3']`), ['Slow', 'Mine'])
    await click(tab, { sel: '.kit-own-tags .kit-option', text: 'Mine' })
    assert.deepEqual(await tab.evaluate(rowNames), ['Loop 3'])
    // The last with a tag loses it: the list is not left narrowed to none.
    await click(tab, '[aria-label="More for Loop 3"]')
    await click(tab, { sel: '.kit-pop button', text: 'Tags' })
    await tab.evaluate(`document.querySelector('.kit-own-typing').value = 'Slow'; true`)
    await STEPS.key(tab, ['Enter'])
    assert.is(await tab.evaluate(pressed), 'Slow')
    assert.is(await first(), 'Loop 3,Loop 6,Loop 9')
  })
})

test('several rows are picked at once, and one thing is done to them all', async (assert) => {
  const picked = `[...document.querySelectorAll('${OWN} [aria-checked="true"] b')]
    .map((el) => el.textContent).join()`
  const bar = '.kit-own-several:not([hidden])'
  await onLoops(async (tab) => {
    const chosen = await tab.evaluate('window.loops.chosen')
    assert.false(await has(tab, bar))
    await pressRow(tab, 'Loop 2', { ctrlKey: true })
    await pressRow(tab, 'Loop 5', { shiftKey: true })
    await pressRow(tab, 'Loop 3', { ctrlKey: true })
    assert.is(await tab.evaluate(picked), 'Loop 2,Loop 4,Loop 5')
    assert.true((await text(tab, bar)).startsWith('3 picked'))
    // None of that chose one, or moved a row from under the pointer.
    assert.is(await tab.evaluate('window.loops.chosen'), chosen)
    await click(tab, { sel: `${bar} button`, text: 'Delete' })
    assert.deepEqual((await tab.evaluate(rowNames)).slice(0, 3), ['Loop 1', 'Loop 3', 'Loop 6'])
    assert.false(await has(tab, bar))

    // By key: Shift with the arrows, Ctrl A for all, Delete, and Escape.
    await tab.evaluate(`document.querySelector('${OWN} [tabindex="0"]').focus() ?? true`)
    await STEPS.key(tab, ['Home'])
    await STEPS.key(tab, ['ArrowDown', { shift: true }])
    assert.is(await tab.evaluate(picked), 'Loop 1,Loop 3')
    await STEPS.key(tab, ['Escape'])
    assert.is(await tab.evaluate(picked), '')
    assert.true(await has(tab, '.kit-drawer'))
    await STEPS.key(tab, ['a', { ctrl: true }])
    assert.true((await text(tab, bar)).startsWith('4997 picked'))
    // A plain press is one again.
    await pressRow(tab, 'Loop 6')
    assert.is(await tab.evaluate(picked), '')
    assert.is(await tab.evaluate('window.loops.chosen'), 'Loop 6')
  })
})

test('a row dragged off is given to the product, and is not a press', async (assert) => {
  await onLoops(async (tab) => {
    const chosen = await tab.evaluate('window.loops.chosen')
    const outs = () => tab.evaluate('window.loops.out.splice(0).join()')
    await point(tab, 'Loop 2', 'pointerdown', { buttons: 1, clientX: 100, clientY: 100 })
    await point(tab, 'Loop 2', 'pointermove', { buttons: 1, clientX: 102, clientY: 101 })
    assert.is(await outs(), '', 'a hand that is not quite still')
    await point(tab, 'Loop 2', 'pointermove', { buttons: 1, clientX: 112, clientY: 100 })
    await point(tab, 'Loop 2', 'pointermove', { buttons: 1, clientX: 130, clientY: 100 })
    assert.is(await outs(), 'Loop 2')
    await pressRow(tab, 'Loop 2')
    assert.is(await tab.evaluate('window.loops.chosen'), chosen)
    // Nothing was heard on the way, and the next press is one.
    assert.is(await tab.evaluate('window.loops.heard.join()'), '')
    await point(tab, 'Loop 2', 'pointerdown', { buttons: 1 })
    await pressRow(tab, 'Loop 2')
    assert.is(await tab.evaluate('window.loops.chosen'), 'Loop 2')
  })
})

test('what is put away gives the keyboard back to what opened it', async (assert) => {
  const at = `(({ activeElement: el }) => el === document.body
    ? 'nothing'
    : el.getAttribute('aria-label') ?? el.textContent)(document)`
  const press = (sel, text = '') => `(() => {
    const el = [...document.querySelectorAll('${sel}')]
      .find((one) => one.textContent.includes('${text}'))
    el.focus()
    el.click()
    return el.getAttribute('aria-label') ?? el.textContent
  })()`
  await onGallery('product', [], async (tab) => {
    const cases = [
      ['a panel', '.kit-preset', ''],
      ['the drawer', '.kit-settings', ''],
      ['a drawer of its own', '.kit-starts', 'More'],
      ['a task', '.kit-starts', 'Edit notes']
    ]
    await cases.reduce((done, [what, sel, words]) => done.then(async () => {
      const from = await tab.evaluate(press(sel, words))
      assert.false(await tab.evaluate(at) === from, what)
      await STEPS.key(tab, ['Escape'])
      assert.is(await tab.evaluate(at), from, what)
    }), Promise.resolve())

    // Another opened over it: it goes back to what opened that.
    await tab.evaluate(press('.kit-settings'))
    const last = await tab.evaluate(press('.kit-preset'))
    await STEPS.key(tab, ['Escape'])
    assert.is(await tab.evaluate(at), last)

    // Gone somewhere else meanwhile, it stays there.
    await tab.evaluate(press('.kit-settings'))
    await tab.evaluate("document.querySelector('.kit-preset').focus() ?? true")
    await tab.evaluate("document.querySelector('.kit-drawer .kit-done').click() ?? true")
    assert.is(await tab.evaluate(at), last)
  })
})

test('a picture draws again when the product says what it shows has changed', async (
  assert
) => {
  await onGallery('product', [], async (tab) => {
    await click(tab, { sel: '.kit-starts', text: 'Edit notes' })
    const frame = 'new Promise((done) => requestAnimationFrame(() => ' +
      'requestAnimationFrame(() => done(window.pictured))))'
    // Once it has been laid out and drawn, left alone it is not
    // drawn again.
    const settled = async (last, tries = 20) => {
      const next = await tab.evaluate(frame)
      return next === last || !tries ? next : settled(next, tries - 1)
    }
    const before = await settled(await tab.evaluate(frame))
    assert.is(await tab.evaluate(frame), before)
    // Asked twice before a frame, it is drawn once.
    await tab.evaluate(`(() => {
      const picture = document.querySelector('[data-task] .kit-picture')
      picture.refresh()
      picture.refresh()
      return true
    })()`)
    assert.is(await tab.evaluate(frame), before + 1)
  })
})

test('rows of a product look the same in a task as in a drawer', async (
  assert
) => {
  await withGallery((site) => withBrowser(async (browser) => {
    const tab = await openGallery(browser, site, {
      name: 'test', page: 'product', size: [960, 640], steps: []
    })
    // Where a row's name, the line under it and its first pill lie.
    const laid = (within, named) => tab.evaluate(`(() => {
      const row = document.querySelector(
        '${within} .kit-prefs-row[data-own="${named}"]')
      const box = (sel) => row.querySelector(sel).getBoundingClientRect()
      const [name, about, pill] = ['.kit-prefs-name', 'small', '.kit-option']
        .map(box)
      const size = (sel) => getComputedStyle(row.querySelector(sel)).fontSize
      return {
        under: about.top >= name.top + 10 && about.left === name.left,
        right: pill.left > about.right,
        tall: Math.round(row.getBoundingClientRect().height),
        sizes: [size('.kit-prefs-name'), size('small'), size('.kit-option')]
      }
    })()`)
    try {
      await click(tab, { sel: '.kit-starts', text: 'Edit notes' })
      const task = await laid('[data-task]', 'Snap')
      assert.true(task.under)
      assert.true(task.right)
      assert.deepEqual(await tab.evaluate(spills), [])
      await click(tab, '.kit-back')
      await click(tab, { sel: '.kit-starts', text: 'More' })
      await click(tab, { sel: '.kit-drawer-tab', text: 'Takes' })
      const drawer = await laid('.kit-drawer', 'Grid')
      assert.true(drawer.under)
      assert.deepEqual(task.sizes, drawer.sizes)
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
    } finally {
      await tab.close()
    }
  }))
})

test('what is no setting of the host\'s is worked and undone as one is', async (
  assert
) => {
  await onGallery('main', [], async (tab) => {
    const state = () => tab.evaluate('({ ...window.own })')
    await tab.evaluate(`import('./kit/kit.js').then(({ ownHandle, value }) => {
      const own = window.own = { trim: 0, order: 'ab', heard: 0 }
      const { session } = window.kit
      const listeners = new Set()
      const put = (key) => (to) => {
        own[key] = to
        listeners.forEach((fn) => fn())
      }
      const trim = ownHandle(session, {
        key: 'own_trim', title: 'Step trim', lo: -24, hi: 24, unit: 'dB',
        decimals: 1
      }, {
        now: () => own.trim,
        put: put('trim'),
        on: (fn) => listeners.add(fn),
        said: () => own.trim === 3 && 'A third'
      })
      trim.on(() => { own.heard++ })
      session.also({
        now: () => own.order, put: put('order')
      })
      window.reorder = (to) => {
        const before = own.order
        put('order')(to)
        session.record({ before, after: to, put: put('order') })
      }
      document.querySelector('.kit-values').append(value(trim))
      return true
    })`)
    const [TRIM, SAID] = ['.kit-scrub', '.kit-value']
      .map((sel) => `[data-key="own_trim"] ${sel}`)
    const said = () => tab.evaluate(
      `document.querySelector('${SAID}').textContent`)
    const before = await tab.evaluate(`${told}.length`)
    assert.is(await said(), '0.0 dB')
    await STEPS.dblclick(tab, [SAID])
    await STEPS.type(tab, ['-6', 'Enter'])
    assert.is((await state()).trim, -6)
    assert.is(await said(), '-6.0 dB')
    assert.true((await state()).heard > 0)
    await STEPS.focus(tab, [TRIM])
    await STEPS.key(tab, ['Delete'])
    assert.is((await state()).trim, 0)
    await tab.evaluate('window.reorder("ba") ?? true')

    // Back through all three, and forward again.
    await click(tab, '.kit-undo')
    assert.is((await state()).order, 'ab')
    await click(tab, '.kit-undo')
    assert.is((await state()).trim, -6)
    await click(tab, '.kit-undo')
    assert.is((await state()).trim, 0)
    await click(tab, '.kit-redo')
    assert.is(await said(), '-6.0 dB')
    await STEPS.dblclick(tab, [SAID])
    await STEPS.type(tab, ['3', 'Enter'])
    assert.is(await said(), 'A third')
    await click(tab, '.kit-undo')

    // A and B each keep it too.
    await tab.evaluate('window.kit.session.flip() ?? true')
    await tab.evaluate('window.reorder("b") ?? true')
    await tab.evaluate('window.kit.session.flip() ?? true')
    assert.is((await state()).order, 'ab')
    await tab.evaluate('window.kit.session.flip() ?? true')
    assert.is((await state()).order, 'b')
    // None of it is the host's.
    assert.is(await tab.evaluate(`${told}.length`), before)
  })
})

const SETTINGS = 'window.kit.store.get().values.slice()'
const middle = (sel, across = 0.5, up = 0.5) => `(() => {
  const r = document.querySelector('${sel}').getBoundingClientRect()
  return { x: r.left + r.width * ${across}, y: r.bottom - r.height * ${up} }
})()`
const SHIFT = 8
const pointer = (tab, type, point, modifiers = 0) =>
  tab.send('Input.dispatchMouseEvent', {
    type,
    ...point,
    button: 'left',
    buttons: type === 'mouseReleased' ? 0 : 1,
    clickCount: 1,
    modifiers
  })

test('Shift in the middle of a drag slows it and moves nothing', async (assert) => {
  const cases = [
    ['main', '[data-key="drive"] .kit-scrub', 40, 0],
    ['pairs', '.kit-span', 20, 0],
    ['levels', '.kit-rings', 0, 30]
  ]
  for (const [page, sel, across, up] of cases) {
    await onGallery(page, [], async (tab) => {
      const at = await tab.evaluate(middle(sel))
      const moved = (by) => ({ x: at.x + across + by, y: at.y - up - by })
      const first = await tab.evaluate(SETTINGS)
      await pointer(tab, 'mousePressed', at)
      await pointer(tab, 'mouseMoved', moved(0))
      const before = await tab.evaluate(SETTINGS)
      await pointer(tab, 'mouseMoved', moved(1), SHIFT)
      const after = await tab.evaluate(SETTINGS)
      await pointer(tab, 'mouseReleased', moved(1), SHIFT)
      const most = (a, b) => Math.max(...a.map((v, i) => Math.abs(v - b[i])))
      assert.true(most(first, before) > 0.05, `${sel} did not move`)
      assert.true(most(before, after) < 0.01,
        `${sel} jumped by ${most(before, after)}`)
    })
  }
})

test('a drag that moves two settings is one step to undo', async (assert) => {
  const undos = async (tab, first) => {
    const past = []
    while (await tab.evaluate('window.kit.session.canUndo')) {
      await click(tab, '.kit-undo')
      past.push(await tab.evaluate(SETTINGS))
    }
    assert.is(past.length, 1)
    assert.deepEqual(past[0], first)
  }
  await onGallery('pairs', [], async (tab) => {
    const sel = '.kit-pad'
    const first = await tab.evaluate(SETTINGS)
    await pointer(tab, 'mousePressed', await tab.evaluate(middle(sel, 0.3, 0.3)))
    await pointer(tab, 'mouseMoved', await tab.evaluate(middle(sel, 0.8, 0.9)))
    await pointer(tab, 'mouseReleased', await tab.evaluate(middle(sel, 0.8, 0.9)))
    const moved = await tab.evaluate(SETTINGS)
    assert.is(moved.filter((v, i) => v !== first[i]).length, 2)
    await undos(tab, first)
    await click(tab, '.kit-redo')
    assert.deepEqual(await tab.evaluate(SETTINGS), moved)
  })
})

test('one side is copied to the other, and undo there brings back what it was', async (assert) => {
  await onGallery('main', [], async (tab) => {
    const type = async (key, text) => {
      await STEPS.dblclick(tab, [`[data-key="${key}"] .kit-value`])
      await STEPS.type(tab, [text, 'Enter'])
    }
    const settings = () => tab.evaluate(SETTINGS)
    const flip = () => click(tab, '.kit-compare')
    const wide = (width) => tab.send('Emulation.setDeviceMetricsOverride', {
      width, height: 536, deviceScaleFactor: 1, mobile: false
    })
    const copy = () => tab.evaluate(`(({ disabled, ariaLabel }) =>
      [disabled, ariaLabel])(document.querySelector('.kit-copy'))`)

    // Nothing to copy until there are two that differ.
    await wide(940)
    await STEPS.wait(tab, [200])
    assert.deepEqual(await copy(), [true, 'Copy A to B'])
    await type('drive', '6')
    const a = await settings()
    await flip()
    assert.deepEqual(await copy(), [true, 'Copy B to A'])
    await type('drive', '30')
    const b = await settings()
    await flip()
    assert.deepEqual(await copy(), [false, 'Copy A to B'])

    await click(tab, '.kit-copy')
    assert.deepEqual(await copy(), [true, 'Copy A to B'])
    assert.deepEqual(await settings(), a)
    await flip()
    assert.deepEqual(await settings(), a)
    await click(tab, '.kit-undo')
    assert.deepEqual(await settings(), b)

    // By a right-click too, for a header with no room for the button.
    await wide(820)
    await STEPS.wait(tab, [200])
    await tab.evaluate(`document.querySelector('.kit-compare')
      .dispatchEvent(new MouseEvent('contextmenu', { bubbles: true }))`)
    await tab.evaluate(`[...document.querySelectorAll('.kit-pop button')]
      .find((el) => el.textContent.startsWith('Copy B to A')).click() ?? true`)
    await flip()
    assert.deepEqual(await settings(), b)
  })
})

test('undo, redo and both sides are there for the next page of the same instance, and in its project', async (assert) => {
  const settings = (tab) => tab.evaluate(SETTINGS)
  const flip = (tab) => click(tab, '.kit-compare')
  const own = (order) => `(() => {
    const { session } = window.kit
    window.own = '${order}'
    const put = (to) => { window.own = to }
    session.also({ key: 'order', now: () => window.own, put })
    window.reorder = (to) => {
      const before = window.own
      put(to)
      session.record({ before, after: to, put })
    }
    return true
  })()`
  let left, first, a, b
  await onGallery('main', [], async (tab) => {
    const type = async (text) => {
      await STEPS.dblclick(tab, ['[data-key="drive"] .kit-value'])
      await STEPS.type(tab, [text, 'Enter'])
    }
    await tab.evaluate(own('ab'))
    first = await settings(tab)
    await type('6')
    a = await settings(tab)
    await flip(tab)
    await tab.evaluate('window.reorder("ba") ?? true')
    await type('30')
    b = await settings(tab)
    await type('40')
    await click(tab, '.kit-undo')
    await STEPS.wait(tab, [200])
    left = await tab.evaluate(
      "window.posted.filter(({ type }) => type === 'steps').at(-1)")
  })
  // A project has the same.
  const project = { type: 'steps', data: left.saved }
  const shown = (told) => onGallery('main', [], async (tab) => {
    const at = async (want, order) => {
      assert.deepEqual(await settings(tab), want)
      assert.is(await tab.evaluate('window.own'), order)
    }
    await tab.evaluate(own('ba'))
    await tab.evaluate(`(() => {
      const { store, session, receive } = window.kit
      const { texts } = store.get()
      receive({ type: 'state', values: ${JSON.stringify(b)}, texts })
      receive(${JSON.stringify(told)})
      return session.slot
    })()`)
    assert.is(await tab.evaluate('window.kit.session.slot'), 'B')
    await click(tab, '.kit-redo')
    assert.true(await tab.evaluate('window.kit.session.canUndo'))
    await click(tab, '.kit-undo')
    await at(b, 'ba')
    await click(tab, '.kit-undo')
    await at(a, 'ba')
    await click(tab, '.kit-undo')
    await at(a, 'ab')
    await click(tab, '.kit-undo')
    await at(first, 'ab')
    await flip(tab)
    await at(a, 'ab')
    await click(tab, '.kit-undo')
    await at(first, 'ab')

    // Nothing takes the place of what was done here.
    await tab.evaluate(`window.kit.receive({ type: 'steps',
      data: { slot: 'B', history: { past: [], future: [] } } }) ?? true`)
    assert.is(await tab.evaluate('window.kit.session.slot'), 'A')
  })
  await shown(left)
  await shown(project)
})

test('a song opened again goes by the preset it was set from', async (assert) => {
  const at = (tab) => text(tab, '.kit-preset-at')
  const changed = (tab) => tab.evaluate(DOT)
  const saved = async (tab) => {
    await STEPS.wait(tab, [200])
    return tab.evaluate(`(() => {
      const { values, texts } = window.kit.store.get()
      const { saved } = window.posted
        .filter(({ type }) => type === 'steps').at(-1)
      return { values, texts, steps: saved }
    })()`)
  }
  const reopened = (song, then) => onGallery('main', [], async (tab) => {
    const { values, texts, steps } = song
    for (const told of [{ type: 'state', values, texts },
      { type: 'steps', data: steps }]) {
      await tab.evaluate(
        `window.kit.receive(${JSON.stringify(told)}) ?? true`)
    }
    await then(tab)
  })
  const load = (tab, one) => tab.evaluate(
    `(({ presets }) => presets.load(${one}))(window.kit) ?? true`)
  const listed = 'presets.list().find((p) => p.name === "Broken radio")'
  const ofASong = `presets.used({ id: 'Slow Water/Bass/Gallery.vstpreset',
    song: 'Slow Water', channel: 'Bass', values: { drive: 0.75 } })`
  const cases = [[listed, 'Broken radio'], [ofASong, 'Bass, Slow Water']]
  for (const [one, name] of cases) {
    let song, touched
    await onGallery('main', [], async (tab) => {
      await load(tab, one)
      song = await saved(tab)
      await STEPS.dblclick(tab, ['[data-key="drive"] .kit-value'])
      await STEPS.type(tab, ['6', 'Enter'])
      touched = await saved(tab)
    })
    await reopened(song, async (tab) => {
      assert.deepEqual([await at(tab), await changed(tab)], [name, 'false'])
      await click(tab, '.kit-undo')
      assert.is(await at(tab), 'Init')
    })
    // One changed since is said to be, and is as it was after an undo.
    await reopened(touched, async (tab) => {
      assert.deepEqual([await at(tab), await changed(tab)], [name, 'true'])
      await click(tab, '.kit-undo')
      assert.is(await changed(tab), 'false')
    })
  }
})

test('a page that nothing was done on leaves a project as it was', async (assert) => {
  await onGallery('main', [], async (tab) => {
    const saved = () => tab.evaluate(
      "window.posted.filter(({ type }) => type === 'steps').at(-1).saved")
    // Its preset's name is kept for the next page, and is no step.
    await tab.evaluate('window.kit.session.note("x", { now: () => 1 })() ?? true')
    await STEPS.wait(tab, [200])
    assert.is(await saved(), null)
    await click(tab, '.kit-compare')
    await STEPS.wait(tab, [200])
    assert.is((await saved()).slot, 'B')
  })
})

test('A and B each undo only what was done to them', async (assert) => {
  await onGallery('main', [], async (tab) => {
    const type = async (key, text) => {
      await STEPS.dblclick(tab, [`[data-key="${key}"] .kit-value`])
      await STEPS.type(tab, [text, 'Enter'])
    }
    const settings = () => tab.evaluate(SETTINGS)
    const flip = () => tab.evaluate('window.kit.session.flip() ?? true')
    const can = () => tab.evaluate('window.kit.session.canUndo')

    const first = await settings()
    await type('drive', '6')
    const a = await settings()
    // B starts as a copy of A, and what made it can be taken back there.
    await flip()
    assert.true(await can())
    await type('drive', '30')
    const b = await settings()
    await flip()
    assert.deepEqual(await settings(), a)
    await click(tab, '.kit-undo')
    assert.deepEqual(await settings(), first)
    assert.false(await can())
    await click(tab, '.kit-redo')
    assert.deepEqual(await settings(), a)
    // B is as it was left, and goes back to where it began.
    await flip()
    assert.deepEqual(await settings(), b)
    await click(tab, '.kit-undo')
    assert.deepEqual(await settings(), a)
  })
})

test('a list of a product with nothing in it says so', async (assert) => {
  await onGallery('product', [], async (tab) => {
    const made = await tab.evaluate(`import('./kit/kit.js').then((kit) => {
      const el = kit.ownList([], { empty: 'No takes yet' })
      return [el.getAttribute('role'), el.textContent]
    })`)
    assert.deepEqual(made, [null, 'No takes yet'])
  })
})

test('a tab of a drawer holds rows of a product beside its settings', async (
  assert
) => {
  await withGallery((site) => withBrowser(async (browser) => {
    const tab = await openGallery(browser, site, {
      name: 'test', page: 'product', size: [960, 640], steps: []
    })
    const own = (name) => `.kit-drawer .kit-prefs-row[data-own="${name}"]`
    const pressed = (name) => tab.evaluate(
      `[...document.querySelectorAll('${own(name)} .kit-option')]
        .filter((el) => el.getAttribute('aria-pressed') === 'true')
        .map((el) => el.textContent).join()`)
    try {
      await click(tab, { sel: '.kit-starts', text: 'More' })
      await click(tab, { sel: '.kit-drawer-tab', text: 'Takes' })
      // Its own rows look as a setting's do, and come first.
      assert.is(await text(tab, `${own('Grid')} .kit-prefs-name small`),
        'Notes to the bar when a take is cleaned')
      assert.true(await tab.evaluate(`document.querySelector(
        '.kit-drawer-rows').firstElementChild.matches('.kit-own')`))
      // A setting's row sits under them, in the same tab.
      assert.true(await has(tab,
        '.kit-drawer .kit-prefs-row[data-key="freeze"]'))
      assert.is(await pressed('Grid'), '1/16')
      assert.is(await text(tab, `${own('Last take')} .kit-row-value`),
        'Cleaned to 1/16')
      // However many words it takes, they are all there to read.
      assert.true(await tab.evaluate(`(({ scrollWidth, clientWidth }) =>
        scrollWidth <= clientWidth)(document.querySelector(
        '${own('Last take')} .kit-row-value'))`))
      // Picking one is the product's to hear: no setting moves, and
      // the tab is drawn again from what the product now says.
      await posted(tab)
      await click(tab, { sel: `${own('Grid')} .kit-option`, text: '1/8' })
      assert.is(await pressed('Grid'), '1/8')
      assert.is(await text(tab, `${own('Last take')} .kit-row-value`),
        'Cleaned to 1/8')
      assert.deepEqual((await posted(tab)).filter((m) => m.type === 'set'), [])
      assert.deepEqual(await tab.evaluate(spills), [])
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
    } finally {
      await tab.close()
    }
  }))
})

test('a product has a drawer of its own, its settings one to a row', async (
  assert
) => {
  const open = (fn) => withGallery((site) => withBrowser(async (browser) => {
    const tab = await openGallery(browser, site, {
      name: 'test', page: 'product', size: [960, 640], steps: []
    })
    try {
      await fn(tab)
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
    } finally {
      await tab.close()
    }
  }))
  const row = (name) => `.kit-drawer .kit-prefs-row[data-key="${name}"]`
  const said = (sel) => `document.querySelector('${sel}').textContent`
  await open(async (tab) => {
    await click(tab, { sel: '.kit-starts', text: 'More' })
    assert.is(await text(tab, '.kit-drawer .kit-panel-title'), 'More')
    assert.deepEqual(await tab.evaluate(spills), [])
    // A range is a line with a thumb and its value in words, moved as
    // one gesture for the host.
    const before = await tab.evaluate(said(`${row('cutoff')} .kit-row-value`))
    await STEPS.slide(tab, [`${row('cutoff')} .kit-slider-track`, 30])
    const sent = await posted(tab)
    assert.is(types(sent), 'begin set end')
    assert.is(sent[1].id, 12)
    const after = await tab.evaluate(said(`${row('cutoff')} .kit-row-value`))
    assert.true(after !== before)
    // The other tab: a short choice is pills, a long one opens a list.
    await click(tab, { sel: '.kit-drawer-tab', text: 'Modes' })
    assert.false(await has(tab, row('cutoff')))
    await click(tab, { sel: `${row('listen')} .kit-option`, text: 'Mid' })
    assert.is((await posted(tab)).at(-2).id, 19)
    assert.is(await tab.evaluate(said(`${row('mode')} .kit-row-pick`)), 'Ionian')
    await click(tab, `${row('mode')} .kit-row-pick`)
    await click(tab, { sel: '.kit-pop button', text: 'Lydian' })
    assert.is(await tab.evaluate(said(`${row('mode')} .kit-row-pick`)), 'Lydian')
    // Done puts it away.
    await click(tab, '.kit-drawer .kit-done')
    assert.false(await has(tab, '.kit-drawer'))
  })
})

test('a choice of a product\'s own is a pill in the header that opens a list', async (
  assert
) => {
  const said = 'document.querySelector(".kit-picker").textContent'
  await withGallery((site) => withBrowser(async (browser) => {
    const tab = await openGallery(browser, site, {
      name: 'test', page: 'product', size: [960, 640], steps: []
    })
    try {
      assert.is(await tab.evaluate(said), 'Voice')
      assert.deepEqual(await tab.evaluate(spills), [])
      await click(tab, '.kit-picker')
      await click(tab, { sel: '.kit-pop button', text: 'Drums' })
      assert.is(await tab.evaluate(said), 'Drums')
      assert.false(await has(tab, '.kit-pop'))
    } finally {
      await tab.close()
    }
  }))
})

test('a plugin too full for roomy is never shown roomier than it says', async (
  assert
) => {
  const density = 'document.documentElement.dataset.density'
  const press = 'document.querySelector(".kit-density").click() ?? true'
  await onGallery('close', [], async (tab) => {
    assert.is(await tab.evaluate(density), 'regular')
    await tab.evaluate(press)
    assert.is(await tab.evaluate(density), 'dense')
    await tab.evaluate(press)
    assert.is(await tab.evaluate(density), 'regular')
    assert.is(
      await tab.evaluate('document.querySelector(".kit-density").ariaLabel'),
      'Density: regular. Switch to dense'
    )
    // Settings offers the same two and no more.
    await click(tab, '.kit-settings')
    assert.deepEqual(await tab.evaluate(`[...document.querySelectorAll(
      '.kit-prefs-row[data-setting="density"] button')]
      .map((b) => b.textContent.trim())`), ['Regular', 'Dense'])
  })
})

test('what a person chose for every editor is kept by one that cannot show it',
  async (assert) => {
    const density = 'document.documentElement.dataset.density'
    await onGallery('close', [], async (tab) => {
      await tab.evaluate(`window.kit.receive({
        type: 'choices', values: { density: 'roomy' }
      }) ?? true`)
      // Shown as close as this plugin goes, and the choice is not
      // written over nor said back: the next editor is still roomy.
      assert.is(await tab.evaluate(density), 'regular')
      assert.is(await tab.evaluate('localStorage.getItem("kit-density")'),
        'roomy')
      assert.deepEqual(
        (await posted(tab)).filter((m) => m.key === 'density'), [])
    })
  })

test('a plugin with one density has no switch for it and no row in Settings',
  async (assert) => {
    await onGallery('closest', [], async (tab) => {
      assert.is(
        await tab.evaluate('document.documentElement.dataset.density'), 'dense')
      assert.false(await has(tab, '.kit-density'))
      await click(tab, '.kit-settings')
      assert.false(await has(tab, '.kit-prefs-row[data-setting="density"]'))
      assert.true(await has(tab, '.kit-prefs-row[data-setting="motion"]'))
    })
  })

test('a page a product brings says it is ready and wears what a person chose',
  async (assert) => {
    const root = 'document.documentElement.dataset'
    await onGallery('own', [], async (tab) => {
      assert.deepEqual(await tab.evaluate('window.posted[0]'),
        { type: 'ready' })
      // None of the kit's own page is built.
      assert.false(await has(tab, '.kit-glass'))
      await tab.evaluate(`window.kit.receive({
        type: 'choices', values: { theme: 'light', density: 'dense' }
      }) ?? true`)
      assert.is(await tab.evaluate(`${root}.theme`), 'light')
      assert.is(await tab.evaluate(`${root}.density`), 'dense')
    })
  })

test('a page a product brings talks with its side through the kit',
  async (assert) => {
    await onGallery('own', [], async (tab) => {
      await click(tab, '.own-say')
      assert.deepEqual((await posted(tab)).at(-1),
        { type: 'side', data: { type: 'sung', note: 57 } })
      await tab.evaluate(`window.kit.receive({
        type: 'side', data: { type: 'heard', note: 57 }
      }) ?? true`)
      assert.is(await text(tab, '.own-heard'), '{"type":"heard","note":57}')
    })
  })

test('what the kit says to its own page does not trouble one a product brings',
  async (assert) => {
    await onGallery('own', [], async (tab) => {
      const said = [
        { type: 'meters', levels: [0.5], levelTexts: ['-6 dB'] },
        { type: 'state', values: [] },
        { type: 'signal' },
        { type: 'presets', list: [] }
      ]
      for (const msg of said) {
        await tab.evaluate(`window.kit.receive(${JSON.stringify(msg)}) ?? true`)
      }
      assert.is(await text(tab, '.own-say'), 'Say')
    })
  })

test('a page a product brings places the kit\'s tools where it likes', async (
  assert
) => {
  await onGallery('placed', [], async (tab) => {
    // The tools are there, in its own head, and none of the kit's page.
    assert.true(await has(tab, '.own-head .kit-bar .kit-undo'))
    assert.true(await has(tab, '.own-head .kit-bar .kit-preset'))
    assert.false(await has(tab, '.kit-glass'))
    assert.false(await has(tab, '.kit-sheet'))
    // A setting of the kit's works, is a step, and is taken back.
    const drive = `${key('drive')} .kit-value`
    const was = await text(tab, drive)
    await tab.evaluate(`window.kit.session.record({ index: 0, before:
      window.kit.store.get().values[0], after: 1 }) ?? true`)
    assert.false(await tab.evaluate(
      'document.querySelector(".kit-undo").disabled'))
    await click(tab, '.kit-undo')
    assert.is(await text(tab, drive), was)
    // A and B, and a preset, as anywhere.
    await click(tab, '.kit-compare')
    assert.is(await text(tab, '.kit-compare-slot[data-on="true"]'), 'B')
    await click(tab, '.kit-preset')
    await tab.evaluate(`[...document.querySelectorAll('.kit-preset-pick')]
      .find((el) => el.textContent.includes('Broken radio')).click() ?? true`)
    assert.is(await text(tab, '.kit-preset-at'), 'Broken radio')
    assert.is(await text(tab, drive), '34.0 dB')
  }, [960, 640])
})

test('what the kit opens on a page a product brings lies over it, under its head', async (
  assert
) => {
  const inside = (opened) => `(() => {
    const box = (sel) => document.querySelector(sel).getBoundingClientRect()
    const [it, head, app] = ['${opened}', '.own-head', '#app'].map(box)
    return [it.top >= head.bottom, it.bottom <= app.bottom,
      it.right <= app.right]
  })()`
  await onGallery('placed', [], async (tab) => {
    // Settings, which is a drawer anywhere, and the presets, which on
    // the kit's page lie over a sheet: this page has none and is lent
    // one, which goes when they do.
    const cases = [
      ['.kit-settings', '.kit-drawer'], ['.kit-preset', '.kit-sheet']
    ]
    for (const [sel, opened] of cases) {
      await click(tab, sel)
      assert.deepEqual(await tab.evaluate(inside(opened)),
        [true, true, true], sel)
      assert.deepEqual(await tab.evaluate(spills), [], sel)
      await STEPS.key(tab, ['Escape'])
      assert.false(await has(tab, opened), sel)
      // And again, by the button that opened it.
      await click(tab, sel)
      await click(tab, sel)
      assert.false(await has(tab, opened), sel)
    }
    // No name in the list is cut short.
    await click(tab, '.kit-preset')
    assert.deepEqual(await tab.evaluate(
      `[...document.querySelectorAll('.kit-preset-pick *')]
        .filter((el) => el.scrollWidth > el.clientWidth + 1 &&
          getComputedStyle(el).display !== 'inline')
        .map((el) => el.className)`), [])
    await STEPS.key(tab, ['Escape'])
    // Help says what the page's own things are too.
    await click(tab, '.kit-help')
    await STEPS.hover(tab, ['.own-say'])
    await tab.evaluate('new Promise((r) => setTimeout(() => r(true), 300))')
    assert.is(await text(tab, '.kit-tip'), 'SaySays it.')
  }, [960, 640])
})

test('what is a page of its own is left as it has it beside the pieces', async (
  assert
) => {
  await onGallery('placed', [], async (tab) => {
    const style = (sel, name) => tab.evaluate(
      `getComputedStyle(document.querySelector('${sel}'))['${name}']`)
    assert.is(await style('.own-lane', 'boxSizing'), 'content-box')
    assert.is(await style('.own-say', 'cursor'), 'default')
    assert.is(await style('.kit-undo', 'boxSizing'), 'border-box')
    assert.is(await style('.kit-settings', 'cursor'), 'pointer')
    // A theme colours both.
    const ground = () => style('body', 'backgroundColor')
    const before = await ground()
    await click(tab, '.kit-theme')
    assert.not(await ground(), before)
    // What it is told is the page's to hear as well.
    assert.true((await tab.evaluate('window.heard')).includes('hello'))
  }, [960, 640])
})

test('the tools fold on a page a product brings where it has little room', async (
  assert
) => {
  const shown = (sel) => `(() => {
    const el = document.querySelector('.kit-bar ${sel}')
    return Boolean(el && el.getClientRects().length)
  })()`
  const cases = [
    [960, true], [620, false]
  ]
  for (const [width, wide] of cases) {
    await onGallery('placed', [['wait', 100]], async (tab) => {
      assert.is(await tab.evaluate(shown('.kit-theme')), wide, `${width}`)
      // What is the only way to something never goes.
      for (const sel of ['.kit-settings', '.kit-preset', '.kit-compare']) {
        assert.true(await tab.evaluate(shown(sel)), `${sel} at ${width}`)
      }
      const bar = "document.querySelector('.kit-bar')"
      assert.true(await tab.evaluate(
        `${bar}.scrollWidth <= ${bar}.clientWidth + 1`), `${width}`)
      assert.deepEqual(await tab.evaluate(spills), [], `${width}`)
    }, [width, 640])
  }
})

test('a key a page a product brings has used is not taken for undo', async (
  assert
) => {
  await onGallery('placed', [], async (tab) => {
    await click(tab, '.kit-compare')
    const slots = async () => (await posted(tab)).length
    await tab.evaluate(`window.addEventListener('keydown', (event) => {
      if (event.key === 'F11') event.preventDefault()
    }, true) ?? true`)
    const before = await slots()
    await STEPS.key(tab, ['F11'])
    assert.is(await slots(), before)
  }, [960, 640])
})

test('a live picture is drawn every frame, with nothing said to it', async (
  assert
) => {
  const drawn = (key) => `window.drawn[${JSON.stringify(key)}]`
  const wait = 'new Promise((r) => setTimeout(() => r(true), 400))'
  await onGallery('live', [], async (tab) => {
    await tab.evaluate(wait)
    const [live, still] = [await tab.evaluate(drawn('live')),
      await tab.evaluate(drawn('still'))]
    await tab.evaluate(wait)
    // Nothing was said in between: the live one kept on, and the one
    // drawn only when something changes did not.
    assert.true(await tab.evaluate(drawn('live')) - live >= 5,
      `${await tab.evaluate(drawn('live'))} after ${live}`)
    assert.is(await tab.evaluate(drawn('still')), still)
  })
})

test('a live picture off the page draws nothing, and goes on when it is back', async (assert) => {
  const drawn = 'window.drawn.live'
  await onGallery('live', [], async (tab) => {
    await tab.evaluate(`(() => {
      window.shelf = document.createElement('div')
      window.one = [...document.querySelectorAll('.kit-picture')][0]
      window.spot = window.one.parentElement
      window.asked = 0
      const ask = window.requestAnimationFrame.bind(window)
      window.requestAnimationFrame = (fn) => { window.asked += 1; return ask(fn) }
      window.one.remove()
      return true
    })()`)
    await STEPS.wait(tab, [200])
    const [asked, count] = await tab.evaluate(`[window.asked, ${drawn}]`)
    await STEPS.wait(tab, [200])
    assert.deepEqual(await tab.evaluate(`[window.asked, ${drawn}]`), [asked, count])
    await tab.evaluate('window.spot.prepend(window.one) ?? true')
    await STEPS.wait(tab, [300])
    assert.true(await tab.evaluate(drawn) - count >= 5)
  })
})

test('a live picture of all there has been starts with what was heard before it', async (
  assert
) => {
  const pen = '({ seconds: window.wide, heard: window.heard.length })'
  await onGallery('product', [], async (tab) => {
    // Twenty seconds from before the page was there.
    await STEPS.tell(tab, [{
      type: 'before',
      at: Array.from({ length: 600 }, (_, i) => i * 33.4 - 20040),
      levels: Array.from({ length: 600 }, () => [0.5, 0.5])
    }])
    await click(tab, { sel: '.kit-starts', text: 'Go through it' })
    await click(tab, { sel: '.kit-task-tabs button', text: 'Levels' })
    const wide = async (past) => {
      await STEPS.tell(tab, [{ type: 'choices', values: { past } }])
      await STEPS.wait(tab, [100])
      return tab.evaluate(pen)
    }
    const four = await wide('4 s')
    assert.is(four.seconds, 4)
    assert.true(four.heard >= 110 && four.heard <= 137, `${four.heard}`)
    const all = await wide('All')
    assert.true(all.seconds > 20 && all.seconds < 25, `${all.seconds}`)
    assert.is(all.heard, 601)
    // Closer together as it goes on: as wide as there has been sound.
    await STEPS.wait(tab, [300])
    assert.true((await tab.evaluate(pen)).seconds > all.seconds + 0.2)
  })
})

test('tasks a tab apart each wait as they were left, under one transport', async (assert) => {
  const heads = `[...document.querySelectorAll('.kit-task-tabs [role="tab"]')]
    .map((el) => [el.textContent, el.ariaSelected])`
  await onGallery('product', [], async (tab) => {
    await click(tab, { sel: '.kit-starts', text: 'Go through it' })
    assert.deepEqual(await tab.evaluate(heads),
      [['Notes', 'true'], ['Levels', 'false']])
    // The glass is dark in both themes: the tab that is open is light.
    for (const theme of ['light', 'dark']) {
      await STEPS.tell(tab, [{ type: 'choices', values: { theme } }])
      const ink = await tab.evaluate(`getComputedStyle(
        document.querySelector('.kit-task-tabs [aria-selected="true"]')).color`)
      assert.true(/^rgb\(2\d\d, 2\d\d, 2\d\d/.test(ink), `${theme}: ${ink}`)
    }
    await tab.evaluate('window.note = document.querySelector(\'[data-task]\')')
    await click(tab, '.kit-task-extra .kit-play')
    await click(tab, { sel: '.kit-task-tabs button', text: 'Levels' })
    assert.true(await has(tab, `[data-task="Levels"] ${key('output')}`))
    assert.false(await has(tab, '[data-task="Notes"]'))
    // What is beside the tabs is the same one, still going.
    assert.is(await tab.evaluate(`document.querySelector(
      '.kit-task-extra .kit-play').getAttribute('aria-pressed')`), 'true')
    // The arrows go from tab to tab, and the first is as it was.
    await STEPS.key(tab, ['ArrowRight'])
    assert.true(await tab.evaluate(
      'window.note === document.querySelector(\'[data-task="Notes"]\')'))
    assert.deepEqual(await tab.evaluate(spills), [])
    await STEPS.key(tab, ['Escape'])
    assert.false(await has(tab, '[data-task]'))
    assert.is(await tab.evaluate('document.activeElement.textContent'),
      'Go through it')
  })
})

test('a live picture has each reading with the time it was heard', async (
  assert
) => {
  const say = (level) => `(() => {
    window.kit.receive({
      type: 'meters', levels: [${level}, 0.5], levelTexts: ['', '']
    })
    return performance.now() / 1000
  })()`
  const wait = (ms) => `new Promise((r) => setTimeout(() => r(true), ${ms}))`
  await onGallery('live', [], async (tab) => {
    const from = await tab.evaluate(say(0.25))
    await tab.evaluate(wait(250))
    const to = await tab.evaluate(say(0.75))
    await tab.evaluate(wait(100))
    const heard = await tab.evaluate('window.heard')
    const first = heard.find((r) => r.value === 0.25)
    const next = heard.find((r) => r.value === 0.75)
    assert.true(Boolean(first && next), JSON.stringify(heard.slice(-4)))
    // As far apart as they were said, by the clock the picture is drawn
    // against, however busy the machine; and it has moved on since.
    assert.true(Math.abs((next.at - first.at) - (to - from)) < 0.01,
      `${next.at - first.at}`)
    assert.true(await tab.evaluate('window.now') > next.at)

    // One over full scale is drawn as full.
    await tab.evaluate(say(1.2))
    await tab.evaluate(wait(100))
    const last = (await tab.evaluate('window.heard')).at(-1)
    assert.is(last.value, 1)
  })
})

test('a page a product brings can offer the theme as its own control', async (
  assert
) => {
  const look = 'window.own.look'
  await onGallery('own', [], async (tab) => {
    assert.deepEqual(await tab.evaluate(`${look}.options()`),
      ['Light', 'Dark', 'Auto'])
    assert.is(await tab.evaluate(`${look}.now()`), 'Dark')
    await tab.evaluate(`${look}.on(() => { window.looked = ${look}.now() })`)
    await tab.evaluate(`${look}.pick('Light') ?? true`)
    assert.is(await tab.evaluate('document.documentElement.dataset.theme'),
      'light')
    assert.is(await tab.evaluate('window.looked'), 'Light')
    // Said to the host as Settings says it, for every other editor.
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'choice', key: 'theme', value: 'light' })
    await tab.evaluate(`${look}.pick('Auto') ?? true`)
    assert.is(await tab.evaluate(`${look}.now()`), 'Auto')
    assert.deepEqual((await posted(tab)).at(-1),
      { type: 'choice', key: 'theme', value: 'system' })
  })
})

test('a page a product brings asks the editor to scale it to its window', async (
  assert
) => {
  const zooms = `window.posted.filter((m) => m.type === 'zoom')
    .map((m) => Math.round(m.value * 1000) / 1000)`
  // As the editor would: at a zoom, the page sees that much less room.
  const seen = (tab, [width, height], zoom) =>
    tab.send('Emulation.setDeviceMetricsOverride', {
      width: Math.round(width / zoom),
      height: Math.round(height / zoom),
      deviceScaleFactor: 2,
      mobile: false
    })
  const settle = 'new Promise((r) => setTimeout(() => r(true), 150))'
  await onGallery('own', [], async (tab) => {
    // Laid out for half the window it opened in: asked for twice the size.
    assert.deepEqual(await tab.evaluate(zooms), [2])
    await seen(tab, [820, 536], 2)
    await tab.evaluate(settle)
    // Given it, the page is content: nothing more is asked.
    assert.deepEqual(await tab.evaluate(zooms), [2])
    // A window half as big again, of the same shape: half as much again.
    await seen(tab, [1230, 804], 2)
    await tab.evaluate(settle)
    assert.deepEqual(await tab.evaluate(zooms), [2, 3])
    // Never asked to be smaller than half the size it was laid out at.
    await seen(tab, [120, 80], 3)
    await tab.evaluate(settle)
    assert.deepEqual(await tab.evaluate(zooms), [2, 3, 0.5])
  })
})

test('a header folds before what a plugin says in it is cut short', async (assert) => {
  await onGallery('eq', [], async (tab) => {
    const said = `(() => {
      const el = document.querySelector('.kit-eq-phase span')
      return [el.textContent, el.scrollWidth <= el.clientWidth]
    })()`
    assert.deepEqual(await tab.evaluate(said), ['Linear, 85 ms', true])
    assert.true(await has(tab, '.kit-settings'))
  })
})

test('a place in a song is said in bars and beats, and only where the host says', (assert) => {
  const at = { beats: 9.5, bar: 8, bars: 2, signature: [4, 4] }
  ;[[at, '3.2'],
    [{ ...at, beats: 8 }, '3.1'],
    // A hair before the beat it is on.
    [{ ...at, beats: 10.9999999 }, '3.4'],
    // Six eighths have six beats, half a quarter each.
    [{ beats: 5.5, bar: 3, bars: 1, signature: [6, 8] }, '2.6'],
    [{ ...at, signature: null }, '3.2'],
    [{ ...at, beats: null }, ''],
    [{ ...at, bar: null }, ''],
    [{ ...at, bars: null }, ''],
    [null, '']
  ].forEach(([song, said]) => assert.is(placeSaid(song), said))
})

test('a clock in the header says the host\'s tempo and where the song is', async (assert) => {
  const song = {
    type: 'song', playing: true, recording: false, looping: false,
    tempo: 96.5, beats: 13.5, bar: 12, bars: 4, signature: [3, 4]
  }
  const pressed = (sel) =>
    `document.querySelector('${sel}').getAttribute('aria-pressed')`
  await onGallery('song', [['set', 'freeze', 1]], async (tab) => {
    const said = (sel) => text(tab, `.kit-clock ${sel}`)
    // Asked for once, however many show it.
    assert.is((await posted(tab)).filter(({ type }) => type === 'song').length, 1)
    assert.is(await said('.kit-clock-tempo'), '12.0', 'its own until the host says')
    await STEPS.tell(tab, [song])
    assert.is(await said('.kit-clock-tempo'), '96.5')
    assert.is(await said('.kit-clock-place'), '5.2')
    // The play button is lit by the host playing, and out as it stops.
    assert.is(await tab.evaluate(pressed('.kit-play')), 'true')
    assert.is(await tab.evaluate(pressed('.kit-record')), 'false')
    const wide = `document.querySelector('.kit-clock').offsetWidth`
    await STEPS.wait(tab, [80])
    const was = await tab.evaluate(wide)
    await STEPS.tell(tab, [{ ...song, playing: false, tempo: 104, beats: 14.2 }])
    assert.is(await tab.evaluate(pressed('.kit-play')), 'false')
    assert.is(await said('.kit-clock-tempo'), '104.0')
    assert.is(await said('.kit-clock-place'), '5.3')
    assert.is(await tab.evaluate(wide), was, 'nothing beside it moves')

    // Its own is typed over the number, and is then what is followed.
    await STEPS.dblclick(tab, ['.kit-clock-tempo'])
    await STEPS.type(tab, ['20', 'Enter'])
    assert.is(await said('.kit-clock-tempo'), '20.0')
    assert.is(await said('.kit-clock-word'), 'Own')
    await STEPS.tell(tab, [{ ...song, tempo: 90 }])
    assert.is(await said('.kit-clock-tempo'), '20.0')
    await click(tab, '.kit-clock-word')
    assert.is(await said('.kit-clock-tempo'), '90.0')
    assert.is(await said('.kit-clock-word'), 'Host')

    // Its own player's place, while that goes.
    await tab.evaluate(`(window.player.at = { playing: true, beats: 1, bar: 0, bars: 0,
      signature: [4, 4] }) && window.player.clock.refresh() || true`)
    assert.is(await said('.kit-clock-place'), '1.2')
  }, [1400, 640])
})

test('a plugin\'s own header pieces take fewer words before a tool goes', async (assert) => {
  const seen = (sel) => `[...document.querySelectorAll('.kit-header ${sel}')]
    .some((el) => el.getClientRects().length > 0)`
  const fold = `document.querySelector('.kit-header').dataset.fold ?? ''`
  // The header folds a moment after what is in it changes, and a busy
  // machine is late with that.
  const folded = (tab, want) => tab.evaluate(`new Promise((resolve) => {
    const from = performance.now()
    const look = () => {
      const is = (${fold}).includes('own')
      if (is === ${want} || performance.now() - from > 3000) return resolve(is)
      setTimeout(look, 20)
    }
    setTimeout(look, 60)
  })`)
  await onGallery('song', [], async (tab) => {
    assert.false(await folded(tab, false))
    assert.true(await tab.evaluate(seen('.kit-long')))
    assert.false(await tab.evaluate(seen('.kit-short')))
  }, [1400, 640])
  await onGallery('song', [], async (tab) => {
    await STEPS.tell(tab, [{
      type: 'song', playing: true, tempo: 120, beats: 1, bar: 0, bars: 0
    }])
    assert.true(await folded(tab, true))
    assert.false(await tab.evaluate(seen('.kit-long')))
    assert.true(await tab.evaluate(seen('.kit-short')))
    // The tempo stays, and every tool after it: the words went first.
    assert.is(await tab.evaluate(fold), 'tight full density theme others own')
    assert.true(await tab.evaluate(seen('.kit-clock-tempo')))
    assert.false(await tab.evaluate(seen('.kit-clock-place')))
    assert.true(await tab.evaluate(seen('.kit-undo')))
    const header = 'document.querySelector(".kit-header")'
    assert.true(await tab.evaluate(`${header}.scrollWidth <= ${header}.clientWidth + 1`))
  }, [1200, 640])
})

test('a header with more than its window holds folds away what Settings has',
  async (assert) => {
    const header = 'document.querySelector(".kit-header")'
    const fits = `${header}.scrollWidth <= ${header}.clientWidth + 1`
    const shown = (sel) => `(() => {
      const el = document.querySelector(${JSON.stringify(sel)})
      return Boolean(el && el.getClientRects().length)
    })()`
    // A wordmark and a transport beside every tool, in a daily
    // plugin's window: more than it holds.
    await onGallery('product', [], async (tab) => {
      assert.true(await tab.evaluate(fits))
      assert.false(await tab.evaluate(shown('.kit-density')))
      // What stays is what has no other home: Settings, where density
      // still is, help, and the plugin's own.
      assert.true(await tab.evaluate(shown('.kit-settings')))
      assert.true(await tab.evaluate(shown('.kit-help')))
      assert.true(await tab.evaluate(shown('.kit-play')))
    })
  })

test('a header with room for its tools hides none of them', async (assert) => {
  await onGallery('main', [], async (tab) => {
    const hidden = `[...document.querySelectorAll('.kit-header button')]
      .filter((el) => !el.getClientRects().length)
      .map((el) => el.className.split(' ').at(-1)).sort().join(' ')`
    const over = `(() => {
      const boxes = [...document.querySelector('.kit-header').children]
        .map((el) => el.getBoundingClientRect())
      return boxes.slice(1).filter((box, i) => box.left < boxes[i].right).length
    })()`
    // With every tool there is, at the size a plugin starts at: what is
    // in Settings as well, or a right-click on A and B away, makes room
    // for the arrows beside the preset.
    await STEPS.tell(tab, [{ type: 'full', on: false }])
    await STEPS.wait(tab, [100])
    assert.is(await tab.evaluate(hidden),
      'kit-copy kit-density kit-full kit-others kit-theme')
    assert.is(await tab.evaluate(over), 0)

    await tab.send('Emulation.setDeviceMetricsOverride', {
      width: 1040, height: 536, deviceScaleFactor: 2, mobile: false
    })
    await tab.evaluate('new Promise((resolve) => setTimeout(resolve, 200))')
    assert.is(await tab.evaluate(hidden), '')
    // And nothing in it lies over anything else.
    assert.is(await tab.evaluate(over), 0)
  })
})


// ---- a limiter's picture (limit.js)

const LIMIT_AT = {
  length: '.kit-limit-lengths button',
  most: '.kit-limit-most',
  moment: '.kit-limit-moment'
}
// A reading of the gallery's limiter, `at` ms in: what came to it and
// what went on, as the host sends them.
const limited = (at, came, went) => [{
  type: 'meters', at, levels: [went, came], levelTexts: ['', '']
}]
const momentRead = (tab) => tab.evaluate(
  `document.querySelector('${LIMIT_AT.moment}').getAttribute('aria-valuetext')`)
const lengthNow = (tab) => tab.evaluate(
  `[...document.querySelectorAll('${LIMIT_AT.length}')]
    .filter((el) => el.ariaPressed === 'true').map((el) => el.textContent)
    .join(' ')`)
const drawn = (tab) => tab.evaluate(`new Promise((r) =>
  requestAnimationFrame(() => requestAnimationFrame(() => r(true))))`)
// The pointer itself, over a share of the picture.
const overPicture = async (tab, fx, fy) => {
  const point = await tab.evaluate(`(() => {
    const r = document.querySelector('.kit-limit').getBoundingClientRect()
    return { x: r.left + ${fx} * r.width, y: r.top + ${fy} * r.height }
  })()`)
  await tab.send('Input.dispatchMouseEvent',
    { type: 'mouseMoved', ...point, button: 'none', buttons: 0 })
  await drawn(tab)
}

test('how long the picture is is chosen by a click or a key, kept, and said to the host', async (
  assert
) => {
  await onGallery('limit', LIMITED, async (tab) => {
    assert.is(await lengthNow(tab), '4 s')
    await click(tab, { sel: LIMIT_AT.length, text: '30 s' })
    assert.is(await lengthNow(tab), '30 s')
    assert.is(await tab.evaluate('localStorage.getItem("kit-past")'), '30 s')
    for (const [key, text] of [['Enter', '10 s'], [' ', '4 s']]) {
      await tab.evaluate(`window.find({
        sel: '${LIMIT_AT.length}', text: '${text}' }).focus() ?? true`)
      await STEPS.key(tab, [key])
      assert.is(await lengthNow(tab), text)
    }
    // No setting is moved by it: all the host hears is the choice.
    assert.deepEqual(await posted(tab), ['30 s', '10 s', '4 s'].map((value) =>
      ({ type: 'choice', key: 'past', value })))

    // Chosen in another editor, it is followed and not said back.
    await STEPS.tell(tab, [{ type: 'choices', values: { past: '10 s' } }])
    assert.is(await lengthNow(tab), '10 s')
    assert.is((await posted(tab)).filter(({ key }) => key === 'past').length, 3)
  })
})

test('a limiter\'s picture is looked at closer, and it is kept for every editor', async (
  assert
) => {
  const zoom = '.kit-limit-zoom'
  // How much of the picture has anything drawn on it.
  const inked = (tab) => tab.evaluate(`(() => {
    const canvas = document.querySelector('.kit-limit canvas')
    const { data } = canvas.getContext('2d')
      .getImageData(0, 0, canvas.width, canvas.height)
    return data.filter((_, i) => i % 4 === 3).filter((a) => a > 0).length
  })()`)
  await onGallery('limit', [], async (tab) => {
    // Coming in 1.2 dB over what goes on, which hangs from the line.
    await STEPS.told(tab, [Array.from({ length: 90 }, (_, i) =>
      limited(47 * i, 0.92, 0.9)[0])])
    await drawn(tab)
    assert.is(await text(tab, zoom), '1x')
    const far = await inked(tab)
    await click(tab, zoom)
    await drawn(tab)
    assert.is(await text(tab, zoom), '2x')
    const near = await inked(tab)
    assert.true(near > far, `${near} over ${far}`)
    await click(tab, zoom)
    assert.is(await text(tab, zoom), '4x')
    await click(tab, zoom)
    await drawn(tab)
    assert.is(await inked(tab), far)
    assert.deepEqual(await posted(tab), ['2x', '4x', '1x'].map((value) =>
      ({ type: 'choice', key: 'zoom', value })))

    // Chosen in another editor, it is followed and not said back.
    await STEPS.tell(tab, [{ type: 'choices', values: { zoom: '4x' } }])
    assert.is(await text(tab, zoom), '4x')
    assert.is((await posted(tab)).filter(({ key }) => key === 'zoom').length, 3)
  })
})

// The gallery's limiter with a minute of sound behind it, 47 ms a
// reading: quiet, but for one moment twenty seconds from its end.
const MINUTE = Array.from({ length: 1277 }, (_, i) =>
  limited(47 * i, i === 851 ? 0.95 : 0.5 + (i % 2) / 100, 0.5)[0])

test('the wheel goes closer to the moment pointed at, further and along', async (
  assert
) => {
  await onGallery('limit', [], async (tab) => {
    await STEPS.told(tab, [MINUTE])
    await drawn(tab)
    await click(tab, { sel: LIMIT_AT.length, text: '30 s' })
    const across = async (count) => {
      const said = []
      for (let i = 0; i < count; i++) {
        await overPicture(tab, (i + 0.5) / count, 0.4)
        said.push(await momentRead(tab))
      }
      return said
    }
    const wide = await across(150)
    const column = wide.findIndex((said) => said.includes('in -3.0 dB'))
    const loud = wide[column]
    assert.true(/^Ceiling, (19|20)\.\d s back, /.test(loud), loud)
    const share = (column + 0.5) / 150
    await overPicture(tab, share, 0.4)

    const turn = async (count, held) => {
      const point = await tab.evaluate(`(() => {
        const r = document.querySelector('.kit-limit').getBoundingClientRect()
        return { x: r.left + ${share} * r.width, y: r.top + 0.4 * r.height }
      })()`)
      await tab.send('Input.dispatchMouseEvent', {
        type: 'mouseWheel',
        ...point,
        ...(held
          ? { deltaX: 120 * count, deltaY: 0, modifiers: 8 }
          : { deltaX: 0, deltaY: 120 * count })
      })
      await drawn(tab)
      return momentRead(tab)
    }
    // Closer by three: a second of it, slot by slot, and the loud
    // moment is there to be pointed at.
    for (const _ of [1, 2, 3]) await turn(-1)
    assert.true((await turn(-1)).includes(' s back'))
    const near = await across(30)
    const found = near.filter((said) => said.includes('in -3.0 dB'))
    assert.true(found.length >= 1 && found.length <= 2, `${found.length}`)
    const ago = near.map((said) => Number(/, ([\d.]+) s back/.exec(said)[1]))
    assert.true(Math.abs(ago[0] - ago.at(-1) - 1) < 0.11, `${ago}`)

    // Along, and then as far out as there is.
    const before = Number(/, ([\d.]+) s/.exec(await turn(1, true))[1])
    assert.true(before > ago.at(-1), `${before}`)
    for (let i = 0; i < 6; i++) await turn(1)
    await overPicture(tab, 0.001, 0.4)
    assert.is((await momentRead(tab)).split(',')[1], ' 1 min 59 s back')

    // Let go of, it is as it was chosen, and nothing was moved.
    await STEPS.away(tab)
    await overPicture(tab, share, 0.4)
    assert.is(await momentRead(tab), loud)
    assert.deepEqual((await posted(tab)).filter(({ type }) =>
      type !== 'choice'), [])
  })
})

test('all there has been is one length, closer together each time it fills', async (
  assert
) => {
  await onGallery('limit', [], async (tab) => {
    await STEPS.told(tab, [MINUTE])
    await click(tab, { sel: LIMIT_AT.length, text: 'All' })
    assert.is(await tab.evaluate('localStorage.getItem("kit-past")'), 'All')
    // A minute is 1,800 slots: sixteen to a column of two hundred.
    const said = []
    for (let i = 0; i < 200; i += 1) {
      await overPicture(tab, (i + 0.5) / 200, 0.4)
      said.push(await momentRead(tab))
    }
    assert.is(said.filter((one) => one.includes('in -3.0 dB')).length, 1)
    assert.true(said[0].includes('nothing heard'), said[0])
    const oldest = said.find((one) => !one.includes('nothing heard'))
    assert.true(/ (59\.\d s|1 min \d s) back/.test(oldest), oldest)
  })
})

test('an editor opens on what was heard while it was shut', async (assert) => {
  await onGallery('limit', [], async (tab) => {
    await STEPS.tell(tab, [{
      type: 'before',
      at: Array.from({ length: 300 }, (_, i) => i * 33.4 - 10000),
      levels: Array.from({ length: 300 }, (_, i) => [0.5, i === 150 ? 0.9 : 0.5])
    }])
    await drawn(tab)
    await click(tab, { sel: LIMIT_AT.length, text: '10 s' })
    const said = []
    for (let i = 0; i < 150; i++) {
      await overPicture(tab, (i + 0.5) / 150, 0.4)
      said.push(await momentRead(tab))
    }
    assert.is(said.filter((one) => one.includes('in -6.0 dB')).length, 1)
    const at = said.findIndex((one) => one.includes('in -6.0 dB'))
    assert.true(Math.abs(at - 75) <= 3, `${at}`)
    // What was taken then is not news: that counts from the opening.
    await STEPS.away(tab)
    assert.is(await text(tab, LIMIT_AT.most), '0.0 dB at most')

    // What is said next goes on from it.
    await STEPS.tell(tab, limited(40, 0.8, 0.5))
    await overPicture(tab, 0.999, 0.4)
    assert.true((await momentRead(tab)).includes('in -12.0 dB'))
    await overPicture(tab, 0.985, 0.4)
    assert.true((await momentRead(tab)).includes('in -30.0 dB'))
  })
})

test('which levels a limiter\'s picture is of is chosen in Settings', async (
  assert
) => {
  const inked = (tab) => tab.evaluate(`(() => {
    const canvas = document.querySelector('.kit-limit canvas')
    const tall = Math.round(canvas.height * 0.6)
    const { data } = canvas.getContext('2d')
      .getImageData(0, 0, canvas.width, tall)
    return data.filter((_, i) => i % 4 === 3).filter((a) => a > 200).length
  })()`)
  await onGallery('limit', [], async (tab) => {
    await STEPS.told(tab, [Array.from({ length: 90 }, (_, i) =>
      limited(47 * i, 0.95, 0.9)[0])])
    await drawn(tab)
    const ink = {}
    for (const shown of ['In and out', 'In', 'Out', 'Taken']) {
      await STEPS.tell(tab, [{ type: 'choices', values: { shown } }])
      await drawn(tab)
      ink[shown] = await inked(tab)
    }
    assert.true(ink.In > ink.Out, JSON.stringify(ink))
    assert.true(ink.Out > ink.Taken, JSON.stringify(ink))
    assert.true(ink.Taken > 100, JSON.stringify(ink))
    // Both is what went on with what came in dim behind it.
    assert.true(Math.abs(ink['In and out'] / ink.Out - 1) < 0.1,
      JSON.stringify(ink))
    await STEPS.tell(tab, [{ type: 'choices', values: { shown: 'Taken' } }])

    await click(tab, '.kit-settings')
    await click(tab, {
      sel: '[data-setting="levels-drawn"] .kit-option', text: 'Out'
    })
    assert.deepEqual((await posted(tab)).filter(({ key }) => key === 'shown'),
      [{ type: 'choice', key: 'shown', value: 'Out' }])
  })
})

test('what was taken, and the loudness, can each be put away in Settings', async (
  assert
) => {
  // How much is drawn under the ceiling's line, where what was taken
  // hangs, and how high the line is: the lowest row that is all ink. The
  // most that was taken is a fainter one.
  const seen = (tab) => tab.evaluate(`(() => {
    const canvas = document.querySelector('.kit-limit canvas')
    const { width, height } = canvas
    const { data } = canvas.getContext('2d').getImageData(0, 0, width, height)
    const row = (y) => {
      let n = 0
      for (let x = 0; x < width; x++) n += data[(y * width + x) * 4] > 200
      return n
    }
    const rows = Array.from({ length: height }, (_, y) => row(y))
    const line = rows.findLastIndex((n) => n > width * 0.95)
    return [line, rows.slice(line + 2, line + 24).reduce((a, b) => a + b, 0)]
  })()`)
  await onGallery('limit', [], async (tab) => {
    await STEPS.told(tab, [Array.from({ length: 90 }, (_, i) =>
      limited(47 * i, 0.95, 0.85)[0])])
    await drawn(tab)
    const [line, hung] = await seen(tab)
    assert.true(hung > 200, `${hung}`)
    await click(tab, '.kit-settings')
    // A picture without the loudness has no say of it.
    assert.false(await has(tab, '[data-setting="loudness"]'))
    await click(tab, {
      sel: '[data-setting="what-was-taken"] .kit-option', text: 'Away'
    })
    assert.deepEqual((await posted(tab)).filter(({ key }) => key === 'taken'),
      [{ type: 'choice', key: 'taken', value: 'Away' }])
    await drawn(tab)
    const [still, left] = await seen(tab)
    assert.is(still, line)
    assert.true(left < hung / 10, `${left} of ${hung}`)
  })
  // One with it gives its room to the rest.
  await onGallery('limit-loud', [], async (tab) => {
    await STEPS.told(tab, [Array.from({ length: 90 }, (_, i) =>
      limited(47 * i, 0.95, 0.85)[0])])
    await drawn(tab)
    const [line] = await seen(tab)
    await click(tab, '.kit-settings')
    await click(tab, {
      sel: '[data-setting="loudness"] .kit-option', text: 'Away'
    })
    await drawn(tab)
    const [lower] = await seen(tab)
    assert.true(lower > line + 20, `${line} to ${lower}`)
  })
})

test('a longer picture holds what a shorter one has let go of', async (
  assert
) => {
  await onGallery('limit', [], async (tab) => {
    // One loud moment, then twenty seconds a good deal quieter.
    await STEPS.tell(tab, limited(0, 0.95, 0.9))
    await STEPS.told(tab, [Array.from({ length: 426 }, (_, i) =>
      limited(47 * (i + 1), 0.5 + (i % 2) / 100, 0.5)[0])])
    const oldest = async (length) => {
      await click(tab, { sel: LIMIT_AT.length, text: length })
      await tab.evaluate(
        `document.querySelector('${LIMIT_AT.moment}').focus() ?? true`)
      await STEPS.key(tab, ['Home'])
      await drawn(tab)
      return momentRead(tab)
    }
    assert.is(await oldest('4 s'),
      'Ceiling, 4.0 s back, in -29.4 dB, out -30.0 dB, 0.6 dB taken')
    assert.is(await oldest('30 s'), 'Ceiling, 29.8 s back, nothing heard')
    // By the clock the loud one is 20 seconds back, though there were
    // only 427 readings, which would be 14 at thirty a second.
    const back = async (steps) => {
      for (let i = 0; i < steps; i++) await STEPS.key(tab, ['ArrowRight'])
      await drawn(tab)
      return momentRead(tab)
    }
    const heard = await back(49)
    assert.is(heard, 'Ceiling, 20.0 s back, in -3.0 dB, out -6.0 dB, 3.0 dB taken')
  })
})

test('the most that was taken is kept until it is pressed, by pointer or by key', async (
  assert
) => {
  const words = (tab) => text(tab, LIMIT_AT.most)
  await onGallery('limit', [], async (tab) => {
    assert.true(await tab.evaluate(
      `document.querySelector('${LIMIT_AT.most}').hidden`))
    await STEPS.tell(tab, limited(0, 0.95, 0.9))
    // Long after it has gone from any picture.
    await STEPS.tell(tab, limited(60000, 0.6, 0.58))
    await drawn(tab)
    assert.is(await words(tab), '3.0 dB at most')

    for (const [i, start] of [
      () => click(tab, LIMIT_AT.most),
      ...['Enter', ' '].map((key) => async () => {
        await tab.evaluate(
          `document.querySelector('${LIMIT_AT.most}').focus() ?? true`)
        await STEPS.key(tab, [key])
      })
    ].entries()) {
      await start()
      assert.is(await words(tab), '0.0 dB at most')
      await STEPS.tell(tab, limited(60100 + i * 100, 0.7, 0.68 - i / 100))
      assert.is(await words(tab), `${(1.2 + i * 0.6).toFixed(1)} dB at most`)
    }
    assert.is(await tab.evaluate(
      `document.querySelector('${LIMIT_AT.most}').ariaLabel`),
    'The most taken: 2.4 dB. Start again')
    // It moved no setting and began no drag of the picture's.
    assert.deepEqual(await posted(tab), [])
  })
})

test('pointing at the picture reads that moment, and it stands still for it', async (
  assert
) => {
  await onGallery('limit', LIMITED, async (tab) => {
    assert.is(await momentRead(tab), 'now')
    await overPicture(tab, 0.5, 0.4)
    const said = await momentRead(tab)
    assert.true(/^Ceiling, 2\.0 s back, in -\d+\.\d dB, out -\d+\.\d dB, /
      .test(said), said)

    // The sound goes on under it: what is read does not.
    await STEPS.tell(tab, limited(214 * 47, 0.99, 0.5))
    await STEPS.tell(tab, limited(214 * 47 + 900, 0.98, 0.5))
    await drawn(tab)
    assert.is(await momentRead(tab), said)
    // Nor is the most that was taken missed meanwhile.
    assert.is(await text(tab, LIMIT_AT.most), '29.4 dB at most')

    await overPicture(tab, 0.5, 0.85)
    assert.true((await momentRead(tab)).startsWith('Taken, 2.0 s back, in'))
    await STEPS.away(tab)
    await drawn(tab)
    assert.is(await momentRead(tab), 'now')
    await overPicture(tab, 0.999, 0.4)
    assert.is(await momentRead(tab),
      'Ceiling, 0.0 s back, in -1.2 dB, out -30.0 dB, 28.8 dB taken')
  })
})

test('the arrow keys read what the pointer can, and Escape goes back to now', async (
  assert
) => {
  await onGallery('limit', LIMITED, async (tab) => {
    await tab.evaluate(
      `document.querySelector('${LIMIT_AT.moment}').focus() ?? true`)
    // Having the keyboard is not reading: the picture goes on.
    assert.is(await momentRead(tab), 'now')
    const cases = [
      ['ArrowLeft', {}, 'Ceiling, 0.0 s back'],
      ['ArrowLeft', { shift: true }, 'Ceiling, 0.3 s back'],
      ['ArrowDown', {}, 'Taken, 0.3 s back'],
      ['ArrowDown', {}, 'Taken, 0.3 s back'],
      ['ArrowRight', {}, 'Taken, 0.3 s back'],
      ['Home', {}, 'Taken, 4.0 s back'],
      ['ArrowUp', {}, 'Ceiling, 4.0 s back'],
      ['End', {}, 'Ceiling, 0.0 s back']
    ]
    for (const [key, held, starts] of cases) {
      await STEPS.key(tab, [key, held])
      await drawn(tab)
      const said = await momentRead(tab)
      assert.true(said.startsWith(starts), `${key}: ${said}`)
    }
    await STEPS.key(tab, ['Escape'])
    await drawn(tab)
    assert.is(await momentRead(tab), 'now')
    assert.deepEqual(await posted(tab), [])
    // The next one is the host's.
    await STEPS.key(tab, ['Escape'])
    assert.is(types(await posted(tab)), 'blur')
  })
})

test('dragging the picture still moves its setting, with nothing read meanwhile', async (
  assert
) => {
  await onGallery('limit', LIMITED, async (tab) => {
    await overPicture(tab, 0.5, 0.4)
    assert.not(await momentRead(tab), 'now')
    await STEPS.drag(tab, ['.kit-limit', 20])
    await drawn(tab)
    assert.is(await momentRead(tab), 'now')
    const sent = await posted(tab)
    assert.is(sent[0].type, 'begin')
    assert.is(sent.at(-1).type, 'end')
  })
})

test('nothing on a limiter\'s picture moves as it is pointed at or read', async (
  assert
) => {
  const boxes = `['.kit-limit', '${LIMIT_AT.most}', '.kit-limit-lengths',
    '.kit-sheet', '.kit-foot'].map((sel) => {
    const r = document.querySelector(sel).getBoundingClientRect()
    return [sel, r.left, r.top, sel === '${LIMIT_AT.most}' ? 0 : r.width]
      .join(' ')
  }).join('; ')`
  await onGallery('limit', LIMITED, async (tab) => {
    const before = await tab.evaluate(boxes)
    for (const [fx, fy] of [[0.5, 0.4], [0.2, 0.85], [0.1, 0.7]]) {
      await overPicture(tab, fx, fy)
      assert.is(await tab.evaluate(boxes), before, `${fx} ${fy}`)
    }
    for (const length of ['30 s', '10 s']) {
      await click(tab, { sel: LIMIT_AT.length, text: length })
      await drawn(tab)
      assert.is(await tab.evaluate(boxes), before, length)
    }
  })
})

test('while the sound rests the picture holds it, and while it was stopped there is nothing', async (
  assert
) => {
  const gone = (seconds) => [{
    type: 'signal',
    rate: 48000,
    scale: 16384,
    input: [0],
    output: [0],
    at: seconds * 48000
  }]
  const cases = [
    // How much sound went by in two seconds, and what is one back.
    [2, 'Ceiling, 1.0 s back, in -6.0 dB, out -6.0 dB, nothing taken'],
    [0, 'Ceiling, 1.0 s back, nothing heard']
  ]
  for (const [ran, said] of cases) {
    await onGallery('limit', [], async (tab) => {
      await STEPS.tell(tab, gone(5))
      await STEPS.tell(tab, limited(0, 0.9, 0.9))
      await STEPS.tell(tab, gone(5 + ran))
      await STEPS.tell(tab, limited(2000, 0.8, 0.8))
      await overPicture(tab, 1 - 30.5 / 120, 0.4)
      assert.is(await momentRead(tab), said)
    })
  }
})
