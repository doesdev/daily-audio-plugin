// The kit's page: its pure parts here under node, then the page itself
// in a headless browser over a stand-in host, playing the template
// plugin. What the WebView2 tests check on Windows with a real host,
// this checks everywhere: a drag is one gesture, the host's word wins.

import test from 'mvt'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import {
  sidesChosen, sidesMoves,
  DENSITIES, EMPTY, HOLD_MS, NO_HISTORY, clamp, countered, densitiesFor,
  densityFor, describe,
  differences, dragFrom, dragged, fitScale, fitted, held, screenScale, nextDensity, normOf, nudged,
  otherTheme, parseValue, parts, plainOf, recorded, redone, reduce, snap,
  ringArc, ringTurn, spectrum, steady, themeFor, undone, zoneFills, zoneOf,
  alikeOf, clippedSays, clippedSince, clips, fanClips, leansOf, leansSays,
  eased, peakDb, sidesOf, STEREO_FADES, stereoTrail, trailInk,
  sweep, makeReadings, heardTo, foldsFor, packed, unpacked, startsWith,
  themeIn, furthest, furthestBands, roundOf, zoneAt, ALIKE_REMEMBERS, alikeTrace, bandSaid, borderAt, bordersFrom, fanOf, guardAt, cornerMoves, spreadHz, spreadT,
  bandCurve, bandHz, bandLatency, bandMerge, bandOf, bandSlopes, bandSplit, bandT, bandsKept,
  bandsMean, FOLLOW_FROM, FOLLOW_TO, followEdgeAt, followEdges, followHeight,
  followNarrowed, followSays, followSnap, stillness,
  followedDb,
  eqAcross, eqCurve, eqDb, eqFree, eqGain, eqHasGain, eqHz, eqMoved, eqNearest, eqPaired,
  eqPulled,
  EQ_BROAD, EQ_CHANNEL, EQ_CONSOLE, EQ_FEEDBACK, EQ_LIFTING, EQ_PASSIVE, EQ_OPENED, EQ_SLIDING, EQ_STEADY, EQ_STRAIGHT, EQ_WALL, bandsIn, eqCanFollow, eqHeardOf, eqLean, eqMakeUp, eqWallSays, eqNew, eqOrder,
  besideAsked, eqBandsIn, eqWords, eqLateMs, eqLengthMs, eqPhaseSays, eqSays, eqSaysDb, eqSaysHz, eqShows, eqSlope,
  eqSpan, eqLineDb, eqSpot, eqUp, eqLive, eqWindowDb, eqHearSays, eqEar, eqClear,
  eqLinearSays, eqNarrowed, eqDot, eqClash, eqColumns, eqLines, eqNamesAt,
  eqParts, EQ_PLACES,
  eqGoes, eqInBox, eqScaled, eqKeyAt, eqKeys, eqMost, eqNote, eqPeaks, onceDb, eqShifted, noteHz, kept, keep, eqPillAt, coilHardAt, coilBandDb, coilHold, TONES,
  choicesFor, themesFrom, lookFor, leftFrom, helpFor, saidBy
} from './kit.js'
import { keptBrowser } from '../../scripts/lib/browser.js'
import { openScene, withSite, writeScene } from '../../scripts/shots.js'

const range = {
  kind: 'range', lo: 0, hi: 500, step: 0, decimals: 0, unit: 'ms', skew: 1,
  steps: 0
}
const stepped = { ...range, step: 5, steps: 100 }
const hz = { ...range, lo: 200, hi: 16000, skew: 3, unit: 'Hz' }
const list = { kind: 'list', choices: ['Soft', 'Hard', 'Fold'], steps: 2 }

test('values stay in range and land on their steps', (assert) => {
  const cases = [
    [range, 0.123, 0.123],
    [range, 1.7, 1],
    [range, -0.2, 0],
    [stepped, 0.123, 0.12],
    [list, 0.4, 0.5],
    [list, 0.8, 1]
  ]

  cases.forEach(([row, norm, want]) => assert.is(snap(row, norm), want))
  assert.is(clamp(5, 0, 3), 3)
})

test('a drag moves by its length, a fine one a tenth as far', (assert) => {
  assert.is(dragged(range, 0.5, 80), 1)
  assert.is(dragged(range, 0.5, -40), 0.25)
  assert.is(dragged(range, 0.5, 80, true), 0.55)
  assert.is(dragged(range, 0.9, 500), 1)
  // Along a control 300 long, 150 is half its travel.
  assert.is(dragged(range, 0, 150, false, 300), 0.5)
  // A list of three: a twitch does not change it, a pull does.
  assert.is(snap(list, dragged(list, 0, 10)), 0)
  assert.is(snap(list, dragged(list, 0, 70)), 0.5)
})

test('a nudge is a step where they are few, else a fiftieth', (assert) => {
  assert.is(nudged(list, 0, 1), 0.5)
  assert.is(nudged(list, 1, 1), 1)
  // A hundred steps is a range that rounds: a fiftieth, or one step
  // when fine, where it used to crawl a step at a time.
  assert.is(nudged(stepped, 0.5, -1), 0.48)
  assert.is(nudged(stepped, 0.5, -1, true), 0.49)
  assert.is(nudged(range, 0.5, 1), 0.52)
  assert.is(nudged(range, 0.5, 1, true), 0.502)
  assert.is(nudged(range, 0.5, -1), 0.48)
})

test('the first steps of a list by round numbers go by ones', (assert) => {
  const slopes = { steps: 96, coarse: 6, close: 6 }
  const down = []
  for (let at = 18 / 96; down.length < 5;) {
    at = nudged(slopes, at, -1)
    down.push(Math.round(at * 96))
  }
  assert.deepEqual(down, [12, 6, 5, 4, 3])
  assert.is(nudged(slopes, 6 / 96, 1), 12 / 96)
})

test('a list by round numbers stops at them, and Shift at any', (assert) => {
  const slopes = { steps: 90, coarse: 6 }
  const at = (plain) => (plain - 6) / 90
  const cases = [
    [24, 1, false, 30], [24, -1, false, 18], [27, 1, false, 30],
    [27, -1, false, 24], [96, 1, false, 96], [6, -1, false, 6],
    [24, 1, true, 25], [27, -1, true, 26]
  ]
  cases.forEach(([from, by, fine, want]) => assert.is(
    nudged(slopes, at(from), by, fine), at(want), `${from} by ${by}`))
  // 160 long: 3 pixels are under 2 dB, 12 are 6.75, 30 with Shift 1.7.
  const dragging = (from, moves) => {
    const drag = dragFrom(at(from), 0)
    return moves.map(([to, fine]) =>
      Math.round(snap(slopes, drag(slopes, to, fine)) * 90) + 6)
  }
  assert.deepEqual(dragging(24, [[3], [12], [21]]), [24, 30, 36])
  // One between them stays until it is really moved, and Shift let go
  // moves nothing.
  assert.deepEqual(dragging(27, [[1], [2], [9]]), [27, 27, 30])
  assert.deepEqual(dragging(24, [[30, true], [30], [31], [38]]),
    [26, 26, 26, 30])
})

test('a long list of numbers is typed and told as a range is', (assert) => {
  const row = {
    kind: 'list',
    steps: 90,
    default: 6 / 90,
    choices: Array.from({ length: 91 }, (_, i) => `${i + 6} dB/oct`)
  }
  const cases = [
    ['27', 27], ['27 dB', 27], ['27 dB/oct', 27], ['27.4', 27], ['9,6', 10],
    ['100', 96], ['1', 6], ['0', 6], ['-24', 6], ['steep', null], ['', null]
  ]
  cases.forEach(([text, want]) => {
    const norm = parseValue(row, text)
    assert.is(norm === null ? null : Math.round(norm * 90) + 6, want, text)
  })
  assert.is(helpFor(row), ' From 6 dB/oct to 96 dB/oct. Rests at 12 dB/oct.')
})

test('the slope of another equaliser is read as that one calls it', (assert) => {
  const row = (choices) => ({ kind: 'list', key: 'eq1_slope', choices })
  const sixteen = Array.from({ length: 16 }, (_, i) => `${6 * i + 6} dB/oct`)
  const all = Array.from({ length: 91 }, (_, i) => `${i + 6} dB/oct`)
  assert.is(saidBy(row(sixteen), 3 / 15), 24)
  assert.is(saidBy(row(all), 18 / 90), 24)
  assert.is(saidBy(row(all), 21 / 90), 27)
  assert.is(saidBy({ ...row(['Bell', 'Tilt']), key: 'eq1_shape' }, 1), 1)
})

test('a value splits into the number drawn large and its unit', (assert) => {
  const cases = [
    ['12.0 dB', ['12.0', 'dB']],
    ['-6.0 dB', ['-6.0', 'dB']],
    ['100 %', ['100', '%']],
    ['4.0 : 1', ['4.0', ': 1']],
    ['Soft', ['Soft', '']],
    ['', ['', '']]
  ]

  cases.forEach(([text, want]) => assert.deepEqual(parts(text), want))
})

test('a level fills six segments, breaking at -24, -12, -6, -3 and 0 dB', (assert) => {
  // A level is a fraction of the 60 dB under full scale.
  const at = (db) => 1 + db / 60
  const cases = [
    [-60, [0, 0, 0, 0, 0, 0]],
    [-42, [0.5, 0, 0, 0, 0, 0]],
    [-24, [1, 0, 0, 0, 0, 0]],
    [-18, [1, 0.5, 0, 0, 0, 0]],
    [-9, [1, 1, 0.5, 0, 0, 0]],
    [-4.5, [1, 1, 1, 0.5, 0, 0]],
    [-1.5, [1, 1, 1, 1, 0.5, 0]],
    [0, [1, 1, 1, 1, 1, 1]]
  ]

  cases.forEach(([db, want]) => assert.deepEqual(
    zoneFills(at(db)).map((v) => Math.round(v * 1000) / 1000), want, `${db} dB`
  ))
})

test('a level is named for the segment it has reached', (assert) => {
  const at = (db) => 1 + db / 60
  const cases = [
    [-60, 'ink'], [-30, 'ink'], [-20, 'green'], [-10, 'yellow'],
    [-5, 'orange'], [-2, 'red'], [0, 'red']
  ]

  cases.forEach(([db, want]) => assert.is(zoneOf(at(db)), want, `${db} dB`))
})

test('density is one of three, stepped round in order', (assert) => {
  assert.deepEqual(DENSITIES, ['roomy', 'regular', 'dense'])
  assert.is(densityFor('dense', 'roomy'), 'dense')
  assert.is(densityFor(null, 'regular'), 'regular')
  assert.is(densityFor('tiny', 'regular'), 'regular')
  assert.is(densityFor(null), 'roomy')
  assert.is(nextDensity('roomy'), 'regular')
  assert.is(nextDensity('regular'), 'dense')
  assert.is(nextDensity('dense'), 'roomy')
})

test('a plugin offers the densities it has room for, and no others', (
  assert
) => {
  const cases = [
    // Asked for nothing, or for nothing there is: all three.
    [undefined, DENSITIES],
    [[], DENSITIES],
    [['vast'], DENSITIES],
    // Always in the kit's order, whatever order they were asked in.
    [['dense', 'regular'], ['regular', 'dense']],
    [['dense'], ['dense']],
    [['roomy', 'tiny', 'dense'], ['roomy', 'dense']]
  ]
  cases.forEach(([asked, want]) =>
    assert.deepEqual(densitiesFor(asked), want, JSON.stringify(asked)))
})

test('a density a plugin leaves out is shown as the nearest closer one', (
  assert
) => {
  const close = ['regular', 'dense']
  const cases = [
    // [chosen before, the plugin's own, what it offers, what is shown]
    ['roomy', 'roomy', close, 'regular'],
    ['regular', 'roomy', close, 'regular'],
    ['dense', 'roomy', close, 'dense'],
    [null, 'roomy', close, 'regular'],
    [null, 'dense', close, 'dense'],
    ['roomy', 'roomy', ['dense'], 'dense'],
    // Nothing closer is offered: the closest that is.
    ['dense', 'roomy', ['roomy', 'regular'], 'regular'],
    ['tiny', 'tiny', close, 'regular']
  ]
  cases.forEach(([saved, own, offered, want]) => assert.is(
    densityFor(saved, own, offered), want, JSON.stringify([saved, own, offered])
  ))
  assert.is(nextDensity('regular', close), 'dense')
  assert.is(nextDensity('dense', close), 'regular')
  assert.is(nextDensity('dense', ['dense']), 'dense')
})

test('a value in its own terms, and back', (assert) => {
  const cases = [[range, 0.24, 120], [stepped, 0.123, 60], [list, 0.5, 1]]

  cases.forEach(([row, norm, plain]) => assert.is(plainOf(row, norm), plain))
  assert.is(Math.round(plainOf(hz, 0.5)), 2175)
  assert.is(normOf(range, 250), 0.5)
  assert.is(normOf(list, 2), 1)
  assert.true(Math.abs(plainOf(hz, normOf(hz, 6000)) - 6000) < 1e-6)
})

test('the page describes a value until the host does', (assert) => {
  assert.is(describe(range, 0.24), '120 ms')
  assert.is(describe(stepped, 0.123), '60 ms')
  assert.is(describe(hz, 0.5), '2175 Hz')
  assert.is(describe({ ...range, unit: '', decimals: 2 }, 0.5), '250.00')
  assert.is(describe(list, 0.5), 'Hard')
  assert.is(describe({ kind: 'meter' }, 0.5), '')
})

test('a typed value is read the way a person writes one', (assert) => {
  const plain = (row, text) => {
    const norm = parseValue(row, text)
    return norm === null ? null : Math.round(plainOf(row, norm) * 100) / 100
  }
  const cases = [
    [range, '120', 120],
    [range, ' 120 ms ', 120],
    [range, '120MS', 120],
    [range, '12,5', 12.5],
    [range, '900', 500],
    [range, '-4', 0],
    [stepped, '62', 60],
    [hz, '8k', 8000],
    [hz, '1.2k Hz', 1200],
    [hz, '8000hz', 8000],
    [list, 'fold', 2],
    [list, 'ha', 1],
    [range, 'loud', null],
    [range, '', null],
    [range, '1.2.3', null],
    [list, 'warm', null],
    [{ kind: 'meter' }, '3', null]
  ]

  cases.forEach(([row, text, want]) => assert.is(plain(row, text), want))
})

// The host is held to the same lines (kit/core/src/typed.rs).
test('what is typed comes to what the host makes of it', (assert) => {
  const table = readFileSync(
    new URL('../core/tests/typed.txt', import.meta.url), 'utf8')
  const lines = table.split(/\r?\n/)
    .filter((line) => line && !line.startsWith('#'))
  assert.true(lines.length > 40)
  lines.forEach((line) => {
    const [of, text, want] = line.split('|')
    const [lo, hi, unit] = of.split(' ')
    const row = { ...range, lo: Number(lo), hi: Number(hi), unit }
    const norm = parseValue(row, text)
    if (want.trim() === '-') return assert.is(norm, null, line)
    assert.true(norm !== null, line)
    assert.true(Math.abs(plainOf(row, norm) - Number(want)) < 1e-3, line)
  })
})

test('a multiple or a sum is of what is there, and one sign is the value\'s own', (assert) => {
  const db = { ...range, lo: -24, hi: 24, unit: 'dB' }
  const ratio = { ...range, lo: 1, hi: 20, unit: 'x' }
  const cases = [
    [hz, 1000, 'x2', 2000],
    [hz, 1000, '2x', 2000],
    [hz, 1000, '*1.5', 1500],
    [hz, 1000, '\u00d7 2', 2000],
    [hz, 1000, '/2', 500],
    [hz, 1000, '/0', null],
    [hz, 1000, '50%', 500],
    [hz, 1000, '150 %', 1500],
    [db, -6, '50%', -3],
    [{ ...range, hi: 100, unit: '%' }, 80, '50%', 50],
    [hz, 1000, '1.2.3%', null],
    [hz, 1000, '++1k', 2000],
    [hz, 1000, '--200 Hz', 800],
    // Out of range it stops at the end, as a number typed does.
    [hz, 1000, 'x100', 16000],
    [db, 6, '++3', 9],
    [db, 6, '--3', 3],
    [db, -6, 'x2', -12],
    // One sign is part of the number, whatever was there.
    [db, 6, '-3', -3],
    [db, 6, '+3', 3],
    [range, 100, '-3', 0],
    // Typed on to a number, a sign adds to it.
    [db, 0, '6 dB+3', 9],
    [db, 0, '-6-3', -9],
    [db, 0, '6.0 dB / 2', 3],
    [hz, 1000, 'A4 x2', 880],
    // A setting counted in times has 2x as its own value.
    [ratio, 4, '2x', 2],
    [ratio, 4, 'x2', 8],
    [db, 6, '++', null],
    [db, 6, 'x', null],
    [db, 6, '++3++3', null],
    [db, 6, '++loud', null]
  ]
  cases.forEach(([row, now, text, want]) => {
    const norm = parseValue(row, text, normOf(row, now))
    const got = norm === null
      ? null
      : Math.round(plainOf(row, norm) * 100) / 100
    assert.is(got, want, `${text} at ${now}`)
  })
  // With nothing there to be a multiple of, it is nonsense.
  assert.is(parseValue(hz, 'x2'), null)
  assert.is(parseValue({ ...hz, floor: 'Off' }, 'off'), 0)
})

test('the theme is the one chosen before, else the system\'s', (assert) => {
  assert.is(themeFor('light', false), 'light')
  assert.is(themeFor('dark', true), 'dark')
  assert.is(themeFor(null, true), 'light')
  assert.is(themeFor(null, false), 'dark')
  assert.is(themeFor('sepia', false), 'dark')
  assert.is(otherTheme('light'), 'dark')
  assert.is(otherTheme('dark'), 'light')
})

test('the page scales whole to its window, in proportion', (assert) => {
  const base = [720, 400]

  assert.is(fitScale([720, 400], base), 1)
  assert.is(fitScale([1440, 800], base), 2)
  assert.is(fitScale([1440, 400], base), 1)
  assert.is(fitScale([1080, 900], base), 1.5)
  assert.is(fitScale([100, 100], base), 0.5)
})

test('Shift pressed or let go part way through a drag moves nothing', (assert) => {
  const range = { steps: 0 }
  const cases = [
    // [from, where the pointer goes: [at, fine]..., what each gives]
    ['pressed', [[80, false], [80, true], [96, true]], [1, 1, 1]],
    ['pressed lower down', [[40, false], [40, true], [56, true], [40, true]],
      [0.75, 0.75, 0.76, 0.75]],
    ['let go', [[80, true], [80, false], [88, false]], [0.55, 0.55, 0.6]],
    ['both, and back to the start', [[40, false], [40, true], [40, false],
      [0, false]], [0.75, 0.75, 0.75, 0.5]]
  ]

  cases.forEach(([name, moves, wanted]) => {
    const drag = dragFrom(0.5, 0)
    const got = moves.map(([at, fine]) => drag(range, at, fine))
    assert.deepEqual(got.map((v) => Number(v.toFixed(6))), wanted, name)
  })
})

test('gestures that were under way together are one step to undo', (assert) => {
  const [a, b, c] = [0, 1, 2].map((index) => ({ index, before: 0, after: 1 }))
  const both = recorded(recorded(NO_HISTORY, a), b, true)
  const [back, change] = undone(both)

  assert.is(both.past.length, 1)
  assert.deepEqual(change.batch, [a, b])
  assert.deepEqual(redone(back)[1].batch, [a, b])
  assert.deepEqual(recorded(both, c, true).past, [{ batch: [a, b, c] }])
  // Nothing there to join, and nothing to add.
  assert.deepEqual(recorded(NO_HISTORY, a, true).past, [a])
  assert.is(recorded(both, { index: 3, before: 1, after: 1 }, true), both)
})

test('history steps back through gestures and forward again', (assert) => {
  const a = { index: 0, before: 0.1, after: 0.4 }
  const b = { index: 2, before: 0, after: 1 }
  const one = recorded(NO_HISTORY, a)
  const two = recorded(one, b)
  const [back, undid] = undone(two)
  const [again, redid] = redone(back)

  assert.deepEqual(undid, b)
  assert.deepEqual(back, { past: [a], future: [b] })
  assert.deepEqual(redid, b)
  assert.deepEqual(again, two)
  assert.is(undone(NO_HISTORY), null)
  assert.is(redone(two), null)
  // A gesture that ended where it began is nothing to undo, and a new
  // one after stepping back forgets what was ahead.
  assert.is(recorded(two, { index: 1, before: 0.5, after: 0.5 }), two)
  assert.deepEqual(recorded(back, a).future, [])
})

test('compare moves only the settings that differ', (assert) => {
  assert.deepEqual(differences([0.1, 0.5, 1], [0.1, 0.7, 0]), [[1, 0.7], [2, 0]])
  assert.deepEqual(differences([0.1, 0.5], [0.1, 0.5]), [])
})

test('a meter holds its peak for a moment, then lets go', (assert) => {
  const start = { level: 0, at: 0 }
  const up = held(start, 0.8, 100)
  const still = held(up, 0.3, 100 + HOLD_MS - 1)
  const let_go = held(up, 0.3, 100 + HOLD_MS + 1)

  assert.deepEqual(up, { level: 0.8, at: 100 })
  assert.is(still, up)
  assert.deepEqual(let_go, { level: 0.3, at: 100 + HOLD_MS + 1 })
  assert.deepEqual(held(up, 0.9, 200), { level: 0.9, at: 200 })
})

test('the store folds what the host says', (assert) => {
  const hello = {
    type: 'hello',
    version: 1,
    name: 'Thing',
    build: '1.0.0',
    size: [600, 300],
    params: [range, list],
    meters: [{ kind: 'meter' }],
    values: [0.2, 0.5],
    texts: ['100 ms', 'Hard'],
    levels: [0],
    levelTexts: ['silent']
  }
  const ready = reduce(EMPTY, hello)
  const moved = reduce(ready, { type: 'local', index: 0, value: 0.4 })
  const told = reduce(moved, {
    type: 'state', values: [0.4, 1], texts: ['200 ms', 'Fold']
  })
  const metered = reduce(told, {
    type: 'meters', levels: [0.5], levelTexts: ['-30 dB']
  })

  assert.false(EMPTY.ready)
  assert.true(ready.ready)
  assert.is(ready.name, 'Thing')
  assert.deepEqual(ready.size, [600, 300])
  assert.deepEqual(moved.values, [0.4, 0.5])
  assert.deepEqual(moved.texts, ['200 ms', 'Hard'])
  assert.deepEqual(told.texts, ['200 ms', 'Fold'])
  assert.deepEqual(metered.levelTexts, ['-30 dB'])
  assert.deepEqual([metered.levels, metered.peaks], [[0.5], [0.5]])
  // A level over full scale is full to whatever draws it, and how far
  // over it is stands beside that for what says a number.
  const over = { levels: [1.2], levelTexts: ['+12.0 dB'] }
  const states = [
    reduce(ready, { type: 'meters', ...over }),
    reduce(EMPTY, { ...hello, ...over })
  ]
  states.forEach(({ levels, peaks }) =>
    assert.deepEqual([levels, peaks], [[1], [1.2]]))
  assert.is(reduce(ready, { type: 'unheard-of' }), ready)
})

// ---- the page itself

// One browser for the whole file, a fresh context in it for each test.
const { withBrowser, close } = keptBrowser()
test.after(close)

const PLUGIN = 'template'
const MIX = '[data-key="mix"]'
const DRIVE = '[data-key="drive"]'
// But for the steps it leaves for the next page, a moment after each.
const posted = (tab) => tab.evaluate(
  "window.posted.slice(1).filter(({ type }) => type !== 'steps')")
const text = (tab, sel) => tab.evaluate(
  `document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`
)
const types = (sent) => sent.map((m) => m.type).join(' ')

// Runs `fn` with a tab on the template's page at its defaults.
const onPage = (steps, fn) => {
  const scene = { name: 'test', steps }
  return withSite(PLUGIN, [scene], ({ site, dumped }) =>
    withBrowser(async (browser) => {
      const url = writeScene(site, scene.name, dumped.scenes.test)
      const tab = await openScene(browser, url, scene, dumped.size)
      try {
        return await fn(tab)
      } finally {
        await tab.close()
      }
    }))
}

test('what one test leaves in the browser the next does not find', async (assert) => {
  const left = 'localStorage.getItem("left")'
  const found = await onPage([], async (tab) => {
    await tab.evaluate('localStorage.setItem("left", "here") ?? true')
    return tab.evaluate(left)
  })

  assert.is(found, 'here')
  assert.is(await onPage([], (tab) => tab.evaluate(left)), null)
})

test('the page builds itself from the hello', async (assert) => {
  await onPage([], async (tab) => {
    const count = (sel) => tab.evaluate(
      `document.querySelectorAll(${JSON.stringify(sel)}).length`
    )

    assert.is(await text(tab, '.kit-name'), 'Template')
    assert.is(await tab.evaluate('document.title'), 'Template')
    assert.is(await count('.kit-glass'), 1)
    assert.is(await count('.kit-sheet'), 1)
    assert.is(await count('.kit-setting'), 4)
    assert.is(await count('.kit-meter'), 2)
    assert.is(await count('.kit-segment'), 12)
    assert.is(await count('.kit-picture canvas'), 1)
    assert.is(await text(tab, `${DRIVE} .kit-value`), '12.0 dB')
    assert.is(await text(tab, `${DRIVE} .kit-number`), '12.0')
    assert.is(await text(tab, '.kit-option[aria-pressed="true"]'), 'Soft')
    assert.deepEqual(await tab.evaluate('window.posted'), [{ type: 'ready' }])
    assert.deepEqual(tab.errors, [])
  })
})

test('nothing on the page runs past its edge', async (assert) => {
  const spills = `[...document.querySelectorAll('#app *')].filter((el) => {
    const out = document.getElementById('app').getBoundingClientRect()
    const r = el.getBoundingClientRect()
    return r.width && (r.right > out.right + 1 || r.bottom > out.bottom + 1)
  }).map((el) => el.className)`
  await onPage([], async (tab) => {
    assert.deepEqual(await tab.evaluate(spills), [])
  })
})

test('the picture is drawn, and drawn again when a setting moves', async (assert) => {
  const inked = `(() => {
    const c = document.querySelector('.kit-picture canvas')
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
    let sum = 0
    for (let i = 3; i < d.length; i += 4) sum += d[i]
    return sum
  })()`
  const frame = 'new Promise((r) => requestAnimationFrame(() => r(true)))'
  await onPage([], async (tab) => {
    const before = await tab.evaluate(inked)
    assert.true(before > 0)

    await tab.evaluate(`document.querySelectorAll('.kit-option')[2].click() ?? true`)
    await tab.evaluate(frame)
    await tab.evaluate(frame)
    assert.not(await tab.evaluate(inked), before)
  })
})

test('the picture is drawn again when its box changes and the window does not', async (assert) => {
  // What sits beside the picture can change its size after it is
  // drawn (the knob of two rings does, once it knows how tall it is),
  // and the window has not changed. The picture is drawn again at
  // its new size, not stretched into it.
  const sized = `(() => {
    const c = document.querySelector('.kit-picture canvas')
    return Math.abs(c.width / c.clientWidth - c.height / c.clientHeight)
  })()`
  const squeeze = `(() => {
    const beside = document.querySelector('.kit-stage').firstElementChild
    beside.style.minWidth = (beside.offsetWidth + 120) + 'px'
    return true
  })()`
  const frame = 'new Promise((r) => requestAnimationFrame(() => r(true)))'
  await onPage([], async (tab) => {
    await tab.evaluate(frame)
    assert.true(await tab.evaluate(sized) < 0.01)
    await tab.evaluate(squeeze)
    await tab.evaluate(frame)
    await tab.evaluate(frame)
    assert.true(await tab.evaluate(sized) < 0.01,
      'drawn at the size it is shown')
  })
})

test('a slide along a value is one gesture for the host', async (assert) => {
  const width = `document.querySelector('${MIX} .kit-scrub')
    .getBoundingClientRect().width`
  await onPage([], async (tab) => {
    const half = Math.round(await tab.evaluate(width) / 2)
    const { STEPS } = await import('../../scripts/shots.js')
    await STEPS.slide(tab, [`${MIX} .kit-scrub`, -half])
    const sent = await posted(tab)

    assert.is(types(sent), 'begin set end')
    assert.true(sent.every((m) => m.id === 3))
    assert.true(Math.abs(sent[1].value - 0.5) < 0.01)
    // Shown at once, before the host has said what to call it.
    assert.is(await text(tab, `${MIX} .kit-value`), '50 %')
    // Purple is for what is being touched, and it is let go of now.
    assert.is(await tab.evaluate(
      `document.querySelector('${MIX}').dataset.held ?? null`
    ), null)
  })
})

test('a click, a key and a double-click are gestures too', async (assert) => {
  const steps = [
    ['click', { sel: '.kit-option', text: 'Fold' }],
    ['focus', `${DRIVE} .kit-scrub`],
    ['key', 'ArrowUp'],
    ['dblclick', `${DRIVE} .kit-line`]
  ]
  await onPage(steps, async (tab) => {
    const sent = await posted(tab)

    assert.is(types(sent), 'begin set end begin set end begin set end')
    assert.deepEqual([sent[1].id, sent[1].value], [1, 1])
    assert.is(sent[4].id, 0)
    assert.is(await text(tab, '.kit-option[aria-pressed="true"]'), 'Fold')
    assert.is(await text(tab, `${DRIVE} .kit-value`), '12.0 dB')
  })
})

test('a value can be typed, and nonsense leaves it alone', async (assert) => {
  const steps = [
    ['dblclick', `${DRIVE} .kit-value`],
    ['type', '24', 'Enter'],
    ['dblclick', '[data-key="tone"] .kit-value'],
    ['type', '8k', 'Enter'],
    ['dblclick', `${MIX} .kit-value`],
    ['type', 'loud', 'Enter']
  ]
  await onPage(steps, async (tab) => {
    const sent = await posted(tab)

    assert.is(types(sent), 'begin set end begin set end')
    assert.is(await text(tab, `${DRIVE} .kit-value`), '24.0 dB')
    assert.is(await text(tab, '[data-key="tone"] .kit-value'), '8000 Hz')
    assert.is(await text(tab, `${MIX} .kit-value`), '100 %')
  })
})

test('undo and redo step through the page\'s own changes', async (assert) => {
  const steps = [
    ['click', { sel: '.kit-option', text: 'Hard' }],
    ['click', { sel: '.kit-option', text: 'Fold' }]
  ]
  const chosen = '.kit-option[aria-pressed="true"]'
  const disabled = (sel) => `document.querySelector('${sel}').disabled`
  await onPage(steps, async (tab) => {
    const { STEPS } = await import('../../scripts/shots.js')
    assert.true(await tab.evaluate(disabled('.kit-redo')))

    await STEPS.click(tab, ['.kit-undo'])
    assert.is(await text(tab, chosen), 'Hard')
    await STEPS.key(tab, ['z', { ctrl: true }])
    assert.is(await text(tab, chosen), 'Soft')
    assert.true(await tab.evaluate(disabled('.kit-undo')))
    await STEPS.key(tab, ['z', { ctrl: true, shift: true }])
    await STEPS.click(tab, ['.kit-redo'])
    assert.is(await text(tab, chosen), 'Fold')

    // Each step went to the host as a gesture of its own.
    const sent = (await posted(tab)).slice(6)
    assert.is(types(sent), Array(4).fill('begin set end').join(' '))
  })
})

test('compare flips between two sets of settings', async (assert) => {
  const chosen = '.kit-option[aria-pressed="true"]'
  const slot = '.kit-compare-slot[data-on="true"]'
  await onPage([], async (tab) => {
    const { STEPS } = await import('../../scripts/shots.js')
    assert.is(await text(tab, slot), 'A')

    // B starts as a copy of A: the first flip changes nothing.
    await STEPS.click(tab, ['.kit-compare'])
    assert.is(await text(tab, slot), 'B')
    assert.deepEqual(await posted(tab), [])

    await STEPS.click(tab, [{ sel: '.kit-option', text: 'Fold' }])
    await STEPS.click(tab, ['.kit-compare'])
    assert.is(await text(tab, slot), 'A')
    assert.is(await text(tab, chosen), 'Soft')
    await STEPS.click(tab, ['.kit-compare'])
    assert.is(await text(tab, chosen), 'Fold')
  })
})

test('the foot of the sheet says what the pointer is over', async (assert) => {
  const steps = [['hover', `${DRIVE} .kit-scrub`]]
  await onPage(steps, async (tab) => {
    const { STEPS } = await import('../../scripts/shots.js')
    assert.is(await text(tab, '.kit-hint-what'), 'Drive')
    assert.is(await text(tab, '.kit-hint-about'),
      'How hard the signal is pushed into the shaper')

    await STEPS.away(tab, [])
    assert.is(await text(tab, '.kit-hint-what'), '')
    assert.contains(await text(tab, '.kit-hint-about'), 'Drag a number')
  })
})

test('a clip lights a lamp that stays lit until clicked', async (assert) => {
  const hot = { type: 'meters', levels: [1.02, 0.5], levelTexts: ['+1.2 dB', '-30 dB'] }
  const calm = { type: 'meters', levels: [0.5, 0.5], levelTexts: ['-30 dB', '-30 dB'] }
  const clipped = `document.querySelector('[data-key="level"]').dataset.clipped ?? null`
  await onPage([['tell', hot], ['tell', calm]], async (tab) => {
    assert.is(await tab.evaluate(clipped), 'true')
    // The number is the peak that is held, not the reading after it.
    assert.is(await text(tab, '[data-key="level"] .kit-value'), '+1.2 dB')
    assert.is(await tab.evaluate(
      `document.querySelector('[data-key="input"]').dataset.clipped ?? null`
    ), null)

    await tab.evaluate(`document.querySelector('[data-key="level"]').click() ?? true`)
    assert.is(await tab.evaluate(clipped), null)
    assert.is(await text(tab, '[data-key="level"] .kit-value'), '-30 dB')
  })
})

test('the theme switch flips the page and is remembered', async (assert) => {
  const theme = 'document.documentElement.dataset.theme'
  const ground = 'getComputedStyle(document.body).backgroundColor'
  await onPage([], async (tab) => {
    assert.is(await tab.evaluate(theme), 'dark')
    const dark = await tab.evaluate(ground)

    await tab.evaluate('document.querySelector(".kit-theme").click() ?? true')
    assert.is(await tab.evaluate(theme), 'light')
    assert.not(await tab.evaluate(ground), dark)
    assert.is(await tab.evaluate('localStorage.getItem("kit-theme")'), 'light')
    assert.is(
      await tab.evaluate('document.querySelector(".kit-theme").ariaLabel'),
      'Switch to the dark theme'
    )
    // The host is told, to keep it for every editor in every host.
    assert.deepEqual(await posted(tab), [
      { type: 'choice', key: 'theme', value: 'light' }
    ])
  })
})

test('density steps through three, shrinks the numbers and is remembered', async (assert) => {
  const density = 'document.documentElement.dataset.density'
  const size = `parseFloat(getComputedStyle(
    document.querySelector('${DRIVE} .kit-number')).fontSize)`
  await onPage([], async (tab) => {
    assert.is(await tab.evaluate(density), 'roomy')
    const roomy = await tab.evaluate(size)

    await tab.evaluate('document.querySelector(".kit-density").click() ?? true')
    assert.is(await tab.evaluate(density), 'regular')
    assert.true(await tab.evaluate(size) < roomy)
    assert.is(await tab.evaluate('localStorage.getItem("kit-density")'), 'regular')
    assert.is(
      await tab.evaluate('document.querySelector(".kit-density").ariaLabel'),
      'Density: regular. Switch to dense'
    )
    assert.deepEqual(await posted(tab), [
      { type: 'choice', key: 'density', value: 'regular' }
    ])
  })
})

test('a choice the store holds is taken, and one it lacks is sent', (
  assert
) => {
  const cases = [
    // Nothing either side: nothing to do.
    [{}, {}, {}, {}],
    // The store's wins over the page's own.
    [{ theme: 'light' }, { theme: 'dark' }, { theme: 'light' }, {}],
    [{ theme: 'light' }, { theme: 'light' }, {}, {}],
    // Following the computer has a name in the store and none here.
    [{ theme: 'system' }, { theme: null }, {}, {}],
    [{ theme: 'system' }, { theme: 'dark' }, { theme: 'system' }, {}],
    // What the store was never told, the page brings; a choice never
    // made is not one to bring.
    [{}, { theme: 'dark', density: null, hold: 'Off' }, {},
      { theme: 'dark', hold: 'Off' }],
    // Each is its own: one taken, one sent, one left.
    [{ density: 'dense', motion: 'Still' },
      { density: 'roomy', motion: 'Still', fall: 'Slow' },
      { density: 'dense' }, { fall: 'Slow' }],
    // A choice this page does not offer, from a newer one, is left
    // where it is and not written over.
    [{ density: 'vast', mood: 'calm' }, { density: 'roomy' }, {}, {}]
  ]
  cases.forEach(([told, mine, take, send]) => assert.deepEqual(
    choicesFor(told, mine), { take, send }, JSON.stringify({ told, mine })
  ))
})

test('what another editor chose is followed and not said back', async (
  assert
) => {
  const root = 'document.documentElement.dataset'
  await onPage([], async (tab) => {
    await tab.evaluate(`window.kit.receive({ type: 'choices', values: {
      theme: 'light', density: 'dense', motion: 'Still', mood: 'calm'
    } }) ?? true`)
    assert.is(await tab.evaluate(`${root}.theme`), 'light')
    assert.is(await tab.evaluate(`${root}.density`), 'dense')
    assert.is(await tab.evaluate(`${root}.motion`), 'still')
    // Kept by the page too, for the next time it opens.
    assert.is(await tab.evaluate('localStorage.getItem("kit-theme")'), 'light')
    assert.is(
      await tab.evaluate('localStorage.getItem("kit-density")'), 'dense')
    assert.is(await tab.evaluate(
      'JSON.parse(localStorage.getItem("kit-prefs")).motion'), 'Still')
    assert.is(
      await tab.evaluate('document.querySelector(".kit-theme").ariaLabel'),
      'Switch to the dark theme'
    )
    assert.deepEqual(await posted(tab), [])
    // Back to following the computer, whichever way it is set.
    await tab.evaluate(`window.kit.receive({ type: 'choices', values: {
      theme: 'system', density: 'dense', motion: 'Still'
    } }) ?? true`)
    const computers = await tab.evaluate(
      'matchMedia("(prefers-color-scheme: light)").matches')
    assert.is(await tab.evaluate(`${root}.theme`), computers ? 'light' : 'dark')
    assert.is(await tab.evaluate('localStorage.getItem("kit-theme")'), null)
    assert.deepEqual(await posted(tab), [])
  })
})

test('a store that holds nothing yet is brought what the page had', async (
  assert
) => {
  await onPage([], async (tab) => {
    await tab.evaluate('document.querySelector(".kit-theme").click() ?? true')
    await tab.evaluate('window.posted.length = 1')
    // The store opens after, with nothing in it.
    await tab.evaluate(
      'window.kit.receive({ type: "choices", values: {} }) ?? true')
    assert.deepEqual(await posted(tab), [
      { type: 'choice', key: 'theme', value: 'light' }
    ])
    // Told again once it has it: nothing more to say.
    await tab.evaluate('window.posted.length = 1')
    await tab.evaluate(`window.kit.receive({
      type: 'choices', values: { theme: 'light' }
    }) ?? true`)
    assert.deepEqual(await posted(tab), [])
  })
})

test('the page carries its own typeface', async (assert) => {
  await onPage([], async (tab) => {
    assert.true(await tab.evaluate(
      'document.fonts.check("13px \'Bricolage Grotesque\'")'
    ))
    assert.contains(
      await tab.evaluate('getComputedStyle(document.body).fontFamily'),
      'Bricolage Grotesque'
    )
  })
})

test('what the host says replaces what the page shows', async (assert) => {
  const state = {
    type: 'state',
    values: [1, 0.5, 0, 0, 0.5, 0],
    texts: ['36.0 dB', 'Hard', '200 Hz', '0 %', '-6.0 dB', 'Off']
  }
  const meters = {
    type: 'meters', levels: [0.5, 0.25], levelTexts: ['-30 dB', '-45 dB']
  }
  const fill = (n) => `getComputedStyle(document.querySelectorAll(
    '[data-key="input"] .kit-segment')[${n}]).getPropertyValue('--fill')`
  await onPage([['tell', state], ['tell', meters]], async (tab) => {
    assert.is(await text(tab, `${DRIVE} .kit-value`), '36.0 dB')
    assert.is(await text(tab, '.kit-option[aria-pressed="true"]'), 'Hard')
    assert.is(await text(tab, '[data-key="level"] .kit-value'), '-30 dB')
    // -45 dB is 15 of the first segment's 36 dB, and none of the next.
    assert.is(await tab.evaluate(fill(0)), '0.417')
    assert.is(await tab.evaluate(fill(1)), '0')
    // Automation is not the page's gesture: nothing goes back, and it
    // is not the page's to undo.
    assert.deepEqual(await posted(tab), [])
    assert.true(await tab.evaluate('document.querySelector(".kit-undo").disabled'))
  })
})

test('a setting held is purple, with its range, until it is let go', async (assert) => {
  const held = `document.querySelector('${DRIVE}').dataset.held ?? null`
  const shown = `getComputedStyle(
    document.querySelector('${DRIVE} .kit-range')).visibility`
  const colour = `getComputedStyle(
    document.querySelector('${DRIVE} .kit-number')).color`
  await onPage([], async (tab) => {
    const { STEPS } = await import('../../scripts/shots.js')
    const rest = await tab.evaluate(colour)
    assert.is(await tab.evaluate(shown), 'hidden')

    await STEPS.press(tab, [`${DRIVE} .kit-scrub`, 20])
    assert.is(await tab.evaluate(held), 'true')
    assert.is(await tab.evaluate(shown), 'visible')
    assert.not(await tab.evaluate(colour), rest)
    assert.is(await text(tab, `${DRIVE} .kit-range`), '0.0 dB36.0 dB')
    assert.is(await tab.evaluate('window.kit.touched()'), 'drive')
  })
})

test('a setting that rests inside its range fills from its default', async (assert) => {
  const fill = `document.querySelector('[data-key="output"] .kit-line-fill')
    .getBoundingClientRect().width`
  const state = {
    type: 'state',
    values: [0.33, 0, 0.7, 1, 0.75, 0],
    texts: ['12.0 dB', 'Soft', '6000 Hz', '100 %', '3.0 dB', 'Off']
  }
  await onPage([], async (tab) => {
    assert.is(await tab.evaluate(fill), 0)
    const { STEPS } = await import('../../scripts/shots.js')
    await STEPS.tell(tab, [state])
    assert.true(await tab.evaluate(fill) > 20)
  })
})

test('the picture is drawn again when the plugin\'s side says something', async (
  assert
) => {
  // It may be a picture of what the side says, and a plugin standing
  // still has no meter moving to have it drawn again.
  await onPage([], async (tab) => {
    const drawn = await tab.evaluate(`(async () => {
      const c = document.querySelector('.kit-picture canvas')
      const next = () => new Promise((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(resolve)))
      const blank = () => {
        c.getContext('2d').clearRect(0, 0, c.width, c.height)
        return c.toDataURL()
      }
      await next()
      const was = c.toDataURL()
      const empty = blank()
      await next()
      const left = c.toDataURL()
      window.kit.receive({ type: 'side', data: 1 })
      await next()
      return { left: left === empty, back: c.toDataURL() === was }
    })()`)
    assert.deepEqual(drawn, { left: true, back: true })
  })
})

test('the picture is itself dragged: up is more Drive, as one gesture', async (assert) => {
  await onPage([], async (tab) => {
    const { STEPS } = await import('../../scripts/shots.js')
    await STEPS.drag(tab, ['.kit-picture', 40])
    const sent = await posted(tab)

    assert.is(types(sent), 'begin set end')
    assert.is(sent[1].id, 0)
    assert.true(sent[1].value > 1 / 3)
    assert.is(await tab.evaluate('window.kit.touched()'), null)

    await STEPS.dblclick(tab, ['.kit-picture'])
    assert.is(await text(tab, `${DRIVE} .kit-value`), '12.0 dB')
  })
})

test('the picture keeps the last few seconds of level, and draws them', async (assert) => {
  const corner = `(() => {
    const c = document.querySelector('.kit-picture canvas')
    const scale = c.width / c.clientWidth
    const [x, y] = [c.width - 3 * scale, c.height - 3 * scale]
    return c.getContext('2d').getImageData(x, y, 1, 1).data[3]
  })()`
  const frame = 'new Promise((r) => requestAnimationFrame(() => r(true)))'
  const reading = (level) => ['tell', {
    type: 'meters', levels: [level, 0.5], levelTexts: ['-6 dB', '-30 dB']
  }]
  await onPage([], async (tab) => {
    const { STEPS } = await import('../../scripts/shots.js')
    assert.is(await tab.evaluate(corner), 0)
    for (const level of [0.5, 0.7, 0.9]) await STEPS.tell(tab, reading(level).slice(1))
    await tab.evaluate(frame)
    await tab.evaluate(frame)

    assert.deepEqual(await tab.evaluate('window.kit.trail.map((l) => l[0])'),
      [0.5, 0.7, 0.9])
    // The newest reading is a column at the right, standing on the foot.
    assert.true(await tab.evaluate(corner) > 0)
  })
})

test('the plugin\'s bypass is in the header, not among the settings', async (assert) => {
  await onPage([], async (tab) => {
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-power").length'), 1)
    assert.is(await tab.evaluate(
      'document.querySelectorAll(".kit-sheet [data-key=bypass]").length'), 0)
  })
})

test('a spectrum finds a tone in its band, at its level', (assert) => {
  const size = 1024
  const tone = (band, level) => Array.from({ length: size }, (_, i) =>
    level * Math.sin(2 * Math.PI * band * i / size))
  const loudest = (bands) => bands.indexOf(Math.max(...bands))
  const cases = [[32, 1, 0], [100, 0.5, -6.02], [7, 0.1, -20]]

  cases.forEach(([band, level, db]) => {
    const bands = spectrum(tone(band, level))
    assert.is(bands.length, size / 2)
    assert.is(loudest(bands), band)
    assert.true(Math.abs(bands[band] - db) < 0.1, `${level} is ${bands[band]} dB`)
    // Well away from the tone there is nothing.
    assert.true(bands[(band + 200) % 500] < -100)
  })
  // Silence is a floor, not an error, and a ragged length is cut down.
  assert.true(spectrum(new Array(1000).fill(0)).every((v) => v === -180))
  assert.is(spectrum(new Array(1000).fill(0)).length, 256)
})

test('a wave is drawn from where it climbs through zero, so it stands still', (assert) => {
  const wave = Array.from({ length: 200 }, (_, i) => Math.sin((i - 30) / 10))

  assert.is(steady(wave, 100), 31)
  // Not from a crossing too late to leave a whole span after it.
  assert.is(steady(wave, 190), 0)
  assert.is(steady(new Array(50).fill(0.5), 10), 0)
})

test('the store keeps the sound the host sends, at full scale', (assert) => {
  const told = reduce(EMPTY, {
    type: 'signal', rate: 48000, scale: 16384, input: [8192, -16384], output: [0, 32768]
  })

  assert.is(EMPTY.signal, null)
  assert.deepEqual(told.signal, { rate: 48000, input: [0.5, -1], output: [0, 2] })
})

const bands = (borders, mixes = borders.map(() => 1).concat(1)) =>
  ({ count: borders.length + 1, borders, mixes })

test('the latency of a mix by band follows its narrowest band', (assert) => {
  // As BandMix::latency_ms has them, case for case.
  const cases = [
    [[], 0],
    [[1000], 5],
    [[200], 5],
    [[199], 10],
    [[100, 1000], 10],
    [[1000, 1200, 5000], 10],
    [[90, 190], 20],
    [[50], 20],
    [[30, 80], 40]
  ]
  cases.forEach(([borders, ms]) =>
    assert.is(bandLatency(bands(borders)), ms, `${borders}`))
  // Told apart at once, none of them needs any.
  cases.forEach(([borders]) =>
    assert.is(bandLatency(bands(borders), true), 0, `${borders}`))
})

test('bands are kept in order, in what can be heard, and no narrower than they may be', (assert) => {
  const wild = bandsKept(
    { count: 4, borders: [5000, 10, 30000, 1, 1], mixes: [2, -1, 0.5, 0.5, 9, 9] })
  assert.deepEqual(wild.borders, [5000, 5050, 20000])
  assert.deepEqual(wild.mixes, [1, 0, 0.5, 0.5])
  assert.deepEqual(bandsKept(bands([30000, 30000])).borders, [19950, 20000])
  // One band has no borders, and a count is whole and at most six.
  assert.deepEqual(bandsKept({ count: 1, borders: [120], mixes: [0.4, 1] }),
    { count: 1, borders: [], mixes: [0.4] })
  assert.is(bandsKept({ count: 9.2, borders: [], mixes: [] }).count, 6)
})

test('a band is cut in two where it is pressed, and a border taken away', (assert) => {
  const one = { count: 1, borders: [], mixes: [0.4] }
  const two = bandSplit(one, 1000.4)
  assert.deepEqual(two, { count: 2, borders: [1000], mixes: [0.4, 0.4] })
  const three = bandSplit({ ...two, mixes: [0.2, 0.9] }, 5000)
  assert.deepEqual(three, { count: 3, borders: [1000, 5000], mixes: [0.2, 0.9, 0.9] })
  assert.is(bandOf(three, 999), 0)
  assert.is(bandOf(three, 1000), 1)
  assert.is(bandOf(three, 19000), 2)
  // No room: too near a border, too low, or six bands already.
  assert.is(bandSplit(three, 1040), null)
  assert.is(bandSplit(three, 20), null)
  assert.is(bandSplit(bands([100, 200, 400, 800, 1600]), 5000), null)
  // Taken away, the two bands either side are one, with the lower's mix.
  assert.deepEqual(bandMerge(three, 0),
    { count: 2, borders: [5000], mixes: [0.2, 0.9] })
  assert.deepEqual(bandMerge(two, 0), one)
})

test('bands come to one mix by the octaves each covers', (assert) => {
  assert.is(bandsMean({ count: 1, borders: [], mixes: [0.4] }), 0.4)
  // Two decades at nought and one at the whole of its mix.
  const third = bandsMean({ count: 2, borders: [2000], mixes: [0, 1] })
  assert.true(Math.abs(third - 1 / 3) < 1e-9, `${third}`)
})

test('the picture of the bands has octaves as wide as each other', (assert) => {
  assert.is(bandT(20), 0)
  assert.is(bandT(20000), 1)
  assert.true(Math.abs(bandT(200) - 1 / 3) < 1e-9)
  assert.true(Math.abs(bandHz(2 / 3) - 2000) < 1e-6)
  assert.is(bandT(5), 0)
})

test('the line across the bands is each mix, crossed as wide as the filter makes it', (assert) => {
  const four = { count: 4, borders: [120, 800, 5000], mixes: [0.2, 1, 0.6, 0] }
  // Well inside a band it is that band's mix.
  const middles = [[40, 0.2], [400, 1], [2500, 0.6], [12000, 0]]
  middles.forEach(([hz, mix]) =>
    assert.true(Math.abs(bandCurve(four, hz, 20) - mix) < 1e-9, `${hz}`))
  // On a border it is half way, and a longer filter crosses sooner.
  assert.true(Math.abs(bandCurve(four, 800, 20) - 0.8) < 1e-9)
  const [short, long] = [5, 40].map((ms) => bandCurve(four, 830, ms))
  assert.true(short > long && long === 0.6, `${short} ${long}`)
  // One band is one mix, everywhere.
  assert.is(bandCurve({ count: 1, borders: [], mixes: [0.4] }, 3000, 5), 0.4)
})

test('with no latency the line falls at 24 dB an octave either side of a border', (assert) => {
  const two = { count: 2, borders: [1000], mixes: [0, 1] }
  const near = (hz, want) => assert.true(
    Math.abs(bandSlopes(two, hz) - want) < 1e-9, `${hz}`)
  near(1000, 0.5)
  near(500, 1 / 17)
  near(2000, 16 / 17)
  // It is between the mixes either side of it, and that mix far inside.
  const four = { count: 4, borders: [120, 800, 5000], mixes: [0.2, 1, 0.6, 0] }
  ;[[20, 0.2], [310, 1], [2000, 0.6], [20000, 0]].forEach(([hz, mix]) =>
    assert.true(Math.abs(bandSlopes(four, hz) - mix) < 0.03, `${hz}`))
  assert.is(bandSlopes({ count: 1, borders: [], mixes: [0.4] }, 3000), 0.4)
})

test('the sound keeps its sides when the host sends them', (assert) => {
  const told = reduce(EMPTY, {
    type: 'signal', rate: 48000, scale: 16384, input: [0], output: [8192], side: [4096]
  })
  assert.deepEqual(told.signal.side, [0.25])
  assert.deepEqual(sidesOf(told.signal), { left: [0.75], right: [0.25] })
  // One channel out: no sides, and it is its own both.
  assert.deepEqual(sidesOf({ output: [0.5] }), { left: [0.5], right: [0.5] })
  assert.deepEqual(sidesOf(null), { left: [], right: [] })
})

test('alike runs from the same on both sides to opposite', (assert) => {
  const tone = (hz) => Array.from({ length: 2048 }, (_, i) =>
    Math.sin(2 * Math.PI * hz * i / 48000))
  const [a, b] = [tone(440), tone(1310)]
  const near = (got, want) => assert.true(Math.abs(got - want) < 0.03, `${got}`)
  // As kit_dsp::Correlation's own table has them.
  near(alikeOf(a, a), 1)
  near(alikeOf(a, a.map((v) => -v)), -1)
  near(alikeOf(a, b), 0)
  near(alikeOf(a, a.map((v) => v * 0.1)), 1)
  // A middle and sides as loud as each other: nothing in common.
  near(alikeOf(a.map((v, i) => v + b[i]), a.map((v, i) => v - b[i])), 0)
  // Silence, and one side alone, are nought.
  assert.is(alikeOf(a, a.map(() => 0)), 0)
  assert.is(alikeOf([], []), 0)
})

test('which way a sound leans is told by its louder side and how much', (assert) => {
  const tone = Array.from({ length: 2048 }, (_, i) => Math.sin(i * 0.2))
  const by = (gain) => tone.map((v) => v * gain)
  const cases = [
    // left, right, said
    [0.5, 0.5, '0.0'],
    [0.25, 0.5, 'R 6.0'],
    [0.5, 0.25, 'L 6.0'],
    [0.5, 0.05, 'L 20'],
    [0, 0.5, 'R only'],
    [0.5, 0, 'L only'],
    [0, 0, '0.0']
  ]
  cases.forEach(([left, right, want]) =>
    assert.is(leansSays(leansOf(by(left), by(right))), want))
  assert.is(leansSays(null), '')
  // Too little to be a tenth of anything leans neither way.
  assert.is(leansSays(-0.04), '0.0')
})

test('a level has clipped over full scale and not at it', (assert) => {
  // A ceiling at 0 dB holds to full scale itself, which is no clip.
  assert.false(clips(1 - 0.01 / 60))
  assert.false(clips(1))
  assert.true(clips(1 + 0.01 / 60))
  assert.true(clips(1.1))
})

test('what has clipped is counted from where it was last put back', (assert) => {
  const heard = (state, clipped) => reduce(state, {
    type: 'signal', rate: 48000, scale: 1, input: [0], output: [0], clipped
  })
  const one = heard(EMPTY, 12)
  assert.is(clippedSince(EMPTY), 0)
  assert.is(clippedSince(one), 12)
  const back = reduce(one, { type: 'unclip' })
  assert.is(clippedSince(back), 0)
  assert.is(clippedSince(heard(back, 15)), 3)
  // A count that has gone back is another run of sound.
  assert.is(clippedSince(heard(back, 2)), 2)
  // One who says nothing of it has clipped nothing.
  assert.is(clippedSince(heard(EMPTY, undefined)), 0)
  // What comes in is counted and put back apart from what goes out.
  const both = reduce(EMPTY, {
    type: 'signal', rate: 1, scale: 1, input: [], output: [], clipped: 4, clippedIn: 9
  })
  const put = reduce(both, { type: 'unclip', key: 'input' })
  assert.deepEqual([clippedSince(both, 'input'), clippedSince(put, 'input'),
    clippedSince(put)], [9, 0, 4])
})

test('the line round all the sound has done holds every bit of it', (assert) => {
  // The middle alone, then one side alone: from a line up and down to
  // the whole of the diamond.
  const up = furthest(null, [0, 0, 1, 0, 0], 0.8)
  assert.deepEqual(up, [0, 0, 0.8, 0, 0])
  const both = furthest(up, [4, 0, 0, 0, 1], 0.5)
  assert.deepEqual(both, [1, 0, 0.8, 0, 0.5])
  const line = roundOf(both)
  assert.is(line.length, 4)
  const has = (x, y) => line.some(([a, b]) =>
    Math.abs(a - x) < 1e-9 && Math.abs(b - y) < 1e-9)
  ;[[0, 0.8], [0, -0.8], [1, 0], [-1, 0]].forEach(([x, y]) =>
    assert.true(has(x, y), `${x}, ${y}`))
})

test('a theme is told from a preset by what its file says', (assert) => {
  const theme = { name: 'Night', base: 'dark', colours: {} }
  const cases = [
    [JSON.stringify(theme), theme],
    ['{"name":"Night","values":{}}', null],
    ['{"colours":{}}', null], ['[1]', null], ['not one', null], [null, null]
  ]
  cases.forEach(([text, want]) => assert.deepEqual(themeIn(text), want))
})

test('the furthest a band went is its least alike and its most to one side', (assert) => {
  const past = [
    { at: 0, bands: [[1, 0], [0.5, -3], null, null, [0.2, 1]] },
    { at: 1, bands: [[0.9, 0.2], [-0.4, 2], [0.1, -60], null, null] },
    { at: 2, bands: null }
  ]
  assert.deepEqual(furthestBands(past),
    [[0.9, 0.2], [-0.4, -3], [0.1, -60], null, [0.2, 1]])
  assert.deepEqual(furthestBands([]), [null, null, null, null, null])
})

test('a mark stands in the segment its level is in, and nowhere for silence', (assert) => {
  const at = (db) => zoneAt((db + 60) / 60)
  const cases = [
    [-42, [0, 0.5]], [-18, [1, 0.5]], [-9, [2, 0.5]], [-1.5, [4, 0.5]],
    [-60, null], [-80, null]
  ]
  cases.forEach(([db, want]) => {
    const got = at(db)
    if (!want) return assert.is(got, null, `${db} dB`)
    assert.is(got[0], want[0], `${db} dB`)
    assert.true(Math.abs(got[1] - want[1]) < 1e-3, `${db} dB: ${got[1]}`)
  })
  // Over the top it is at the end of the last, and never in the lamp.
  assert.is(zoneAt(1.2)[0], 4)
  assert.is(zoneAt(null), null)
})

test('a count of clipped samples is said in few letters however long it is', (assert) => {
  const cases = [
    [0, ''], [1, '1 clipped'], [9999, '9999 clipped'],
    [10000, '10k clipped'], [345678, '345k clipped'],
    [2345678, '2.3M clipped'], [123456789, '123M clipped']
  ]
  cases.forEach(([count, want]) => assert.is(clippedSays(count), want))
})

test('a ray of the fan is marked where a sample along it clipped', (assert) => {
  // The left alone over full scale, and the middle at it.
  const rays = fanClips([0.55, 1], [0.55, 0], 5)
  assert.deepEqual(rays, [false, true, false, false, false])
})

test('how alike the plugin measured the sides to be comes with the sound', (assert) => {
  const msg = {
    type: 'signal', rate: 48000, scale: 16384, input: [0], output: [8192], side: [0]
  }
  // Not said: the page works it out from what it was sent.
  assert.false('alike' in reduce(EMPTY, msg).signal)
  assert.false('at' in reduce(EMPTY, msg).signal)
  // Said: kept as it came, with how much sound has gone by.
  const told = reduce(EMPTY, { ...msg, alike: -0.25, at: 96000 })
  assert.is(told.signal.alike, -0.25)
  assert.is(reduce(EMPTY, { ...msg, leans: 1.5 }).signal.leans, 1.5)
  assert.is(told.signal.at, 96000)
})

test('the picture of left against right remembers a second of sound', (assert) => {
  const moment = (at, n = 2048) => ({
    rate: 48000, at, output: new Array(n).fill(0.1), side: new Array(n).fill(0)
  })
  // Each moment is kept with when it was, in seconds of sound.
  const one = stereoTrail([], moment(48000))
  assert.is(one.length, 1)
  assert.is(one[0].at, 1)
  assert.is(one[0].output.length, 2048)
  // The next came 1600 samples on, and of its 2048 only those 1600
  // are new: the rest were drawn with the moment before.
  const two = stereoTrail(one, moment(49600))
  assert.is(two.length, 2)
  assert.is(two[1].output.length, 1600)
  assert.is(two[1].side.length, 1600)
  // More went by than it was sent: all of it is new.
  assert.is(stereoTrail(one, moment(57600))[1].output.length, 2048)
  // What is older than it remembers is let go.
  const later = stereoTrail(two, moment(49600 + (STEREO_FADES + 0.01) * 48000))
  assert.deepEqual(later.map((m) => m.at > 1.5), [true])
  // A count that has gone back is another run of sound: nothing
  // before it is kept.
  assert.is(stereoTrail(two, moment(100)).length, 1)
  // A host that does not say how much sound has gone by: each is
  // taken to follow the last by a thirtieth of a second, whole.
  const blind = [1, 2, 3].reduce((trail) =>
    stereoTrail(trail, { rate: 48000, output: [0.1, 0.2], side: [0, 0] }), [])
  assert.deepEqual(blind.map((m) => Math.round(m.at * 30)), [0, 1, 2])
  assert.is(blind[2].output.length, 2)
  // One channel out has no sides.
  assert.deepEqual(stereoTrail([], { rate: 48000, output: [0.5] })[0].side, [])
})

test('a moment in the picture fades from all its ink to none', (assert) => {
  assert.is(trailInk(0), 1)
  assert.is(trailInk(STEREO_FADES), 0)
  assert.is(trailInk(STEREO_FADES * 2), 0)
  // Fastest at first: half way through, a quarter is left.
  assert.is(trailInk(STEREO_FADES / 2), 0.25)
  assert.true(trailInk(0.1) > trailInk(0.2))
})

test('how much of each pitch is on the sides comes now and then, and is kept', (assert) => {
  const msg = {
    type: 'signal', rate: 48000, scale: 16384, input: [0], output: [8192], side: [0]
  }
  assert.false('spread' in reduce(EMPTY, msg).signal)
  // In thousandths, and -1 where there is no sound to share out.
  const told = reduce(EMPTY, { ...msg, spread: [0, 250, 1000, -1] })
  assert.deepEqual(told.signal.spread, [0, 0.25, 1, null])
  // The sound comes thirty times a second and this only ten: what
  // was last said stands until the next.
  assert.deepEqual(reduce(told, msg).signal.spread, [0, 0.25, 1, null])
  assert.deepEqual(reduce(told, { ...msg, spread: [500] }).signal.spread, [0.5])
  // How alike the sides are in each band comes and stands with it.
  assert.false('bands' in told.signal)
  const bands = [[0.9, -1.5], null]
  const banded = reduce(told, { ...msg, spread: [500], bands })
  assert.deepEqual(banded.signal.bands, bands)
  assert.deepEqual(reduce(banded, msg).signal.bands, bands)
})

test('the number is remembered for ten seconds of sound', (assert) => {
  const one = alikeTrace([], 1, 0.5)
  assert.deepEqual(one, [{ at: 1, alike: 0.5 }])
  const two = alikeTrace(one, 1.5, -0.25)
  assert.deepEqual(two.map((m) => m.alike), [0.5, -0.25])
  // What is older than it remembers is let go.
  const later = alikeTrace(two, 1.2 + ALIKE_REMEMBERS, 0)
  assert.deepEqual(later.map((m) => m.at), [1.5, 1.2 + ALIKE_REMEMBERS])
  // A count that has gone back is another run of sound.
  assert.deepEqual(alikeTrace(two, 0.2, 1), [{ at: 0.2, alike: 1 }])
  // Nothing measured is nothing kept.
  assert.is(alikeTrace(two, 2, null), two)
  // Which way it leaned is kept with it, where that is said.
  assert.deepEqual(alikeTrace([], 1, 0.5, -3),
    [{ at: 1, alike: 0.5, leans: -3 }])
})

test('the bands of the Stereo sheet part where they were left, or as they come', (assert) => {
  const come = bordersFrom(null)
  assert.deepEqual(come.map(Math.round), [80, 317, 1262, 5024])
  const cases = [
    ['[60,200,2000,8000]', [60, 200, 2000, 8000]],
    // Too few, out of order, too near, or no list at all.
    ['[60,200,2000]', come],
    ['[200,60,2000,8000]', come],
    ['[60,80,2000,8000]', come],
    ['{"a":1}', come],
    ['not kept by us', come]
  ]
  cases.forEach(([kept, want]) =>
    assert.deepEqual(bordersFrom(kept), want, kept))
})

test('a border of the Stereo sheet stops an octave from the next', (assert) => {
  const from = [100, 400, 2000, 8000]
  const cases = [
    [1, spreadT(500), [100, 500, 2000, 8000]],
    [1, spreadT(90), [100, 200, 2000, 8000]],
    [1, spreadT(9000), [100, 1000, 2000, 8000]],
    [0, -1, [40, 400, 2000, 8000]],
    [3, 2, [100, 400, 2000, 10000]]
  ]
  cases.forEach(([k, t, want]) =>
    assert.deepEqual(borderAt(from, k, t), want, `${k} to ${t}`))
})

test('a band is said in words to two figures', (assert) => {
  const cases = [
    [20, 79.6, '20 to 80 hertz'],
    [317, 1262, '320 hertz to 1.3 kilohertz'],
    [5024, 20000, '5 to 20 kilohertz']
  ]
  cases.forEach(([lo, hi, want]) => assert.is(bandSaid(lo, hi), want))
})

test('a fan is how far the sound reaches each way', (assert) => {
  // Five rays: hard left, half left, the middle, half right, hard right.
  const reach = (output, side) => fanOf(output, side, 5)
    .map((r) => Math.round(r * 1000) / 1000)
  // The same on both: straight up, as far as it is loud.
  assert.deepEqual(reach([0.5, -0.25], [0, 0]), [0, 0, 0.5, 0, 0])
  // The left alone: its mean and its side are alike, so half way
  // over to the left, and the right alone half way to the right.
  assert.deepEqual(reach([0.3], [0.3]), [0, 0.424, 0, 0, 0])
  assert.deepEqual(reach([0.3], [-0.3]), [0, 0, 0, 0.424, 0])
  // The sides alone lie flat, and either sign is the same line.
  assert.deepEqual(reach([0, 0], [0.2, -0.4]), [0.2, 0, 0, 0, 0.4])
  // The furthest in each direction is what is kept.
  assert.deepEqual(reach([0.1, 0.6, -0.2], [0, 0, 0]), [0, 0, 0.6, 0, 0])
  assert.deepEqual(reach([], []), [0, 0, 0, 0, 0])
})

test('the strip under the picture runs from 20 Hz to 20 kHz by ratio', (assert) => {
  assert.is(spreadT(20), 0)
  assert.is(spreadT(20000), 1)
  assert.true(Math.abs(spreadT(200) - 1 / 3) < 1e-9)
  assert.true(Math.abs(spreadHz(2 / 3) - 2000) < 1e-6)
  assert.is(spreadT(5), 0)
  assert.is(spreadT(99999), 1)
})

test('the guard dragged on the strip lands on a step, or off', (assert) => {
  const row = { lo: 0, hi: 300, step: 5 }
  // Where 120 Hz is on the strip is 120 Hz.
  assert.is(guardAt(row, spreadT(120)), 120)
  assert.is(guardAt(row, spreadT(118.4)), 120)
  // Never past where the guard can go.
  assert.is(guardAt(row, spreadT(2000)), 300)
  // Left of the strip's start, and just inside it, is Off: there is
  // no guard from 20 Hz.
  assert.is(guardAt(row, -0.2), 0)
  assert.is(guardAt(row, 0), 0)
  assert.is(guardAt(row, spreadT(24)), 25)
})

test('a corner over where Sides from ends is kept in the setting past it', (assert) => {
  const cases = [
    [0, { from: 0, higher: 0 }],
    [118, { from: 120, higher: 0 }],
    [300, { from: 300, higher: 0 }],
    [306, { from: 300, higher: 310 }],
    [2003, { from: 300, higher: 2000 }],
    [20000, { from: 300, higher: 20000 }]
  ]
  cases.forEach(([hz, want]) => assert.deepEqual(cornerMoves(300, hz), want))
})

test('a level is its loudest sample in decibels, and silence is none', (assert) => {
  assert.is(peakDb([0.1, -1, 0.5]), 0)
  assert.true(Math.abs(peakDb([0.5, -0.25]) + 6.02) < 0.01)
  assert.is(peakDb([0, 0]), null)
  assert.is(peakDb([]), null)
})

test('a reading eases toward the newest and starts where it is', (assert) => {
  assert.is(eased(null, 0.8), 0.8)
  assert.is(eased(0, 1, 0.25), 0.25)
  assert.is(eased(1, 1), 1)
})

test('with audio running, the picture is the sound itself', async (assert) => {
  const row = `(() => {
    const c = document.querySelector('.kit-picture canvas')
    const d = c.getContext('2d').getImageData(0, 0, c.width, 6).data
    let sum = 0
    for (let i = 3; i < d.length; i += 4) sum += d[i]
    return sum
  })()`
  const frame = 'new Promise((r) => requestAnimationFrame(() => r(true)))'
  // A square wave at full scale: its top runs along the top of the
  // glass, where the model wave at its defaults never reaches.
  const square = Array.from({ length: 1024 }, (_, i) =>
    (Math.floor(i / 64) % 2 ? 16384 : -16384))
  const signal = {
    type: 'signal', rate: 48000, scale: 16384, input: square, output: square
  }
  await onPage([], async (tab) => {
    const { STEPS } = await import('../../scripts/shots.js')
    assert.is(await tab.evaluate(row), 0)

    await STEPS.tell(tab, [signal])
    await tab.evaluate(frame)
    await tab.evaluate(frame)
    assert.true(await tab.evaluate(row) > 0)
  })
})

test('a window of another shape is filled, not left with an empty band', (assert) => {
  const base = [820, 500]
  const cases = [
    // The design's own shape, and twice it: scaled, nothing to fill.
    [[820, 500], { zoom: 1, width: 820, height: 500 }],
    [[1640, 1000], { zoom: 2, width: 820, height: 500 }],
    // Taller than the design: no bigger, and the page is as tall.
    [[820, 900], { zoom: 1, width: 820, height: 900 }],
    // Wider: as tall as it can be, and the page is as wide.
    [[1640, 500], { zoom: 1, width: 1640, height: 500 }],
    // Smaller and squarer: shrunk to fit across, filled downwards.
    [[410, 500], { zoom: 0.5, width: 820, height: 1000 }]
  ]

  cases.forEach(([size, want]) => assert.deepEqual(fitted(size, base), want))
})

test('in a tall or a wide window the glass takes the room and nothing is cut', async (assert) => {
  const edges = `(() => {
    const sheet = document.querySelector('.kit-sheet').getBoundingClientRect()
    const glass = document.querySelector('.kit-glass').getBoundingClientRect()
    return {
      below: window.innerHeight - sheet.bottom,
      beside: window.innerWidth - glass.right,
      picture: document.querySelector('.kit-picture')
        .getBoundingClientRect().height
    }
  })()`
  const spills = `[...document.querySelectorAll('#app *')].filter((el) => {
    const r = el.getBoundingClientRect()
    return r.width && (r.right > innerWidth + 1 || r.bottom > innerHeight + 1)
  }).map((el) => el.className)`
  const shaped = (tab, width, height) => tab.send(
    'Emulation.setDeviceMetricsOverride',
    { width, height, deviceScaleFactor: 1, mobile: false })
  const frame = 'new Promise((r) => requestAnimationFrame(() => r(true)))'
  await onPage([], async (tab) => {
    const at = await tab.evaluate(edges)
    for (const [width, height] of [[820, 900], [1380, 500], [640, 700]]) {
      await shaped(tab, width, height)
      await tab.evaluate(frame)
      const now = await tab.evaluate(edges)
      const scale = Math.min(width / 820, height / 500)
      assert.true(now.below < 40 * scale, `${width}x${height} below: ${now.below}`)
      assert.true(now.beside < 40 * scale, `${width}x${height} beside: ${now.beside}`)
      assert.deepEqual(await tab.evaluate(spills), [])
    }
    await shaped(tab, 820, 900)
    await tab.evaluate(frame)
    assert.true((await tab.evaluate(edges)).picture > at.picture + 300)
  })
})

test('a frequency in whole hertz drags and nudges like a range, not a hertz at a time', (assert) => {
  // 30 to 1000 Hz, landing on whole hertz: 970 steps.
  const follow = { kind: 'range', lo: 30, hi: 1000, skew: 2.5, step: 1, steps: 970 }

  // The whole range in one span, as a setting with no steps has.
  assert.is(dragged(follow, 0, 160), 1)
  assert.is(dragged(follow, 0.25, 40), 0.5)
  // A notch of the wheel is a fiftieth of the range, rounded to a step.
  assert.is(nudged(follow, 0, 1), Math.round(0.02 * 970) / 970)
  assert.true(nudged(follow, 0.5, 1) - 0.5 > 0.019)
  // Fine is a five-hundredth, and never less than one step.
  assert.is(nudged(follow, 0, 1, true), Math.round(0.002 * 970) / 970)
  const coarse = { ...follow, steps: 100 }
  assert.is(nudged(coarse, 0, 1, true), 0.01)

  // A few steps are still felt one at a time.
  const count = { kind: 'range', steps: 8 }
  assert.is(nudged(count, 0, 1), 1 / 8)
  assert.is(dragged(count, 0, 24 * 8, false, 160), 1)
})

test('linked, one level goes as far down as the other goes up', (assert) => {
  const level = (lo, hi) => ({
    kind: 'range', lo, hi, skew: 1, step: 0, steps: 0,
    default: -lo / (hi - lo)
  })
  const [a, b] = [level(-24, 24), level(-24, 12)]
  const out = (fromA, fromB, toA) => plainOf(b, countered(a, b,
    normOf(a, fromA), normOf(b, fromB), normOf(a, toA)))
  const cases = [
    // input from, output from, input to, output to
    [0, 0, 6, -6],
    [0, 0, -6, 6],
    // The gap between them is kept, wherever they started.
    [3, -9, 9, -15],
    // And an end of the range is as far as it goes.
    [0, 0, -18, 12],
    [0, -20, 12, -24]
  ]
  cases.forEach(([fromA, fromB, toA, toB]) =>
    assert.truthy(Math.abs(out(fromA, fromB, toA) - toB) < 1e-9,
      `${fromA}, ${fromB}, ${toA}: ${out(fromA, fromB, toA)}`))
})

test('a ring fills from the top, by how far from rest', (assert) => {
  const row = {
    kind: 'range', lo: -24, hi: 12, skew: 1, step: 0, steps: 0, default: 2 / 3
  }
  const turn = (plain) => ringTurn(row, normOf(row, plain))
  assert.truthy(Math.abs(turn(0)) < 1e-9)
  // Each side of rest has the whole of its side of the ring.
  assert.truthy(Math.abs(turn(12) - 1) < 1e-9)
  assert.truthy(Math.abs(turn(-24) + 1) < 1e-9)
  assert.truthy(Math.abs(turn(-12) + 0.5) < 1e-9)
  // More runs clockwise from the top, less the other way, and either
  // is drawn in the one direction so the arc never takes the long way.
  assert.is(ringArc(80, 1 / 3), 'M100.00 20.00A80 80 0 0 1 156.57 43.43')
  assert.is(ringArc(80, -1 / 3), 'M43.43 43.43A80 80 0 0 1 100.00 20.00')
})

test('an edge of what is followed stops an octave short of the other', (assert) => {
  // The low edge dragged up toward a high one at 2 kHz.
  assert.deepEqual(followEdges(20, 2000, 'from', 300), { from: 300, to: 2000 })
  assert.deepEqual(followEdges(20, 2000, 'from', 5000), { from: 1000, to: 2000 })
  // The high edge dragged down toward a low one at 400 Hz.
  assert.deepEqual(followEdges(400, 20000, 'to', 3000), { from: 400, to: 3000 })
  assert.deepEqual(followEdges(400, 20000, 'to', 100), { from: 400, to: 800 })
  // Off either end of the strip an edge is at the end, which is off.
  assert.is(followEdges(300, 3000, 'from', 2).from, FOLLOW_FROM)
  assert.is(followEdges(300, 3000, 'to', 90000).to, FOLLOW_TO)
})

test('an edge lands on a pitch that reads, and the nearer one is taken', (assert) => {
  const cases = [[47.3, 47], [333, 330], [1234, 1200], [19990, 20000], [3, 20]]
  cases.forEach(([hz, want]) => assert.is(followSnap(hz), want))
  // With both off, a press in the low half takes the low edge.
  assert.is(followEdgeAt(20, 20000, 0.2), 'from')
  assert.is(followEdgeAt(20, 20000, 0.8), 'to')
  // 200 Hz is a third of the way along and 2 kHz two thirds.
  assert.is(followEdgeAt(200, 2000, 0.45), 'from')
  assert.is(followEdgeAt(200, 2000, 0.55), 'to')
})

test('what the edges of what is followed come to is said in words', (assert) => {
  const cases = [
    [20, 20000, false, 'Listens to every pitch'],
    [40, 20000, true, 'Listens from 40 Hz up'],
    [20, 3000, true, 'Listens up to 3 kHz'],
    [40, 300, true, 'Listens from 40 Hz to 300 Hz'],
    [1500, 12000, true, 'Listens from 1.5 kHz to 12 kHz']
  ]
  cases.forEach(([from, to, narrowed, says]) => {
    assert.is(followSays(from, to), says)
    assert.is(followNarrowed(from, to), narrowed)
  })
  // Full scale is the top of the strip, 72 dB under it the foot.
  assert.deepEqual([0, -36, -72, -100].map(followHeight), [1, 0.5, 0, 0])
})

test('what is followed comes with the sound and stands until it comes again', (assert) => {
  const signal = {
    type: 'signal', rate: 48000, scale: 16384, input: [0], output: [0]
  }
  const none = reduce(EMPTY, signal)
  assert.is(none.signal.followed, undefined)
  const told = reduce(none, { ...signal, followed: [-6, -120, -40] })
  // A step with nothing in it is nothing, not a level.
  assert.deepEqual(told.signal.followed, [-6, null, -40])
  const next = reduce(told, signal)
  assert.is(next.signal.followed, told.signal.followed)
})

test('what goes into an equaliser and what comes out come with the sound, in dB', (assert) => {
  const signal = {
    type: 'signal', rate: 48000, scale: 16384, input: [0], output: [0]
  }
  assert.false('around' in reduce(EMPTY, signal).signal)
  const told = reduce(EMPTY, {
    ...signal, around: { pre: [[-65, -1200], [0, -1199]] }
  })
  // In tenths, and a step with nothing in it is nothing, not a level.
  assert.deepEqual(told.signal.around,
    { pre: { before: [-6.5, null], after: [0, -119.9] } })
  // It comes with every sound while it is wanted, so what was said
  // last does not stand: an equaliser put away is told of no more.
  assert.false('around' in reduce(told, signal).signal)
})

test('a column of the sound is as tall as the loudest pitch in it', (assert) => {
  const near = (got, want) => assert.true(got.length === want.length &&
    got.every((v, i) => Math.abs(v - want[i]) < 1e-9), `${got}, not ${want}`)
  // Full scale is the top, 96 dB under it the foot, and nothing past
  // either.
  near(eqColumns([0, -48, -96, null, -120, 6], 6), [1, 0.5, 0, 0, 0, 1])
  // Two or more steps to a column, whole or not: every step is in one.
  near(eqColumns([-96, -48, -24, -72], 2), [0.5, 0.75])
  const one = (at) => Array.from({ length: 160 }, (_, i) => (i === at ? 0 : null))
  for (const count of [43, 100, 159]) {
    Array.from({ length: 160 }, (_, i) => i).forEach((i) => assert.is(
      eqColumns(one(i), count).filter((v) => v === 1).length, 1,
      `step ${i} in ${count} columns`))
  }
  // More columns than steps: between two, it is between the two.
  near(eqColumns([-96, 0], 4), [0, 0.25, 0.75, 1])
  // Drawn deeper or less deep, and with each octave lifted over the last:
  // a sound that falls as much an octave as it is lifted stands level.
  near(eqColumns([-30, -60, null], 3, { deep: 60 }), [0.5, 0, 0])
  const falls = Array.from({ length: 160 }, (_, i) =>
    -40 - 4.5 * Math.log2(20 * 1000 ** ((i + 0.5) / 160) / 1000))
  near(eqColumns(falls, 80, { deep: 80, leans: 4.5 }),
    Array.from({ length: 80 }, () => 0.5))
  // Nothing sent yet, and no room for a column.
  near(eqColumns(undefined, 3), [0, 0, 0])
  assert.deepEqual(eqColumns([0], 0), [])
})

test('two sounds clash where they are about as loud as each other and loud for themselves', (assert) => {
  const at = (db) => 1 + db / 96
  // Loud together, 4.5 dB apart, 9 apart, one far down for itself, and
  // both far down.
  const got = eqClash([-20, -20, -20, -20, -60].map(at),
    [-20, -24.5, -29, -70, -60].map(at))
  assert.deepEqual(got.map((v) => Math.round(v * 100) / 100),
    [1, 0.5, 0, 0, 0])
  // Silence hides nothing.
  assert.deepEqual(eqClash([0, 0], [0, 0]), [0, 0])
  // As far apart in dB however deep they are drawn.
  const deep = (db) => 1 + db / 60
  assert.is(Math.round(100 *
    eqClash([-20].map(deep), [-24.5].map(deep), 60)[0]), 50)
})

test('two bass notes ten Hz apart are two columns on a picture of any size we ship', (assert) => {
  // As the host works 40 and 50 Hz out at 44.1 kHz, from 38 Hz up.
  const read = [-8.5, -6, -6, -8.2, -15.8, -11.6, -6.1, -6]
  const levels = Array.from({ length: 160 }, (_, i) => read[i - 14] ?? -60)
  for (const width of [560, 640, 872, 1400]) {
    const columns = eqColumns(levels, Math.floor(width / 7))
    const tall = columns.map((v, i) => (v > 0.93 ? i : -1)).filter((i) => i >= 0)
    const [first, last] = [tall[0], tall[tall.length - 1]]
    assert.true(columns.slice(first, last).some((v) => v < 0.9), `${width}`)
  }
})

// The same numbers as kit_dsp::Stillness's tests.
const holdStill = (model, hz, seconds, rate = 48000) => {
  let still = 0
  for (let i = 0; i < Math.round(seconds * rate); i++) {
    still = model.next(hz, 1 / rate, 0.9)
  }
  return still
}

test('a held note grows still over settle and a new note lets go',
  (assert) => {
    const s = stillness({ settle: 500, letGo: 100, steady: 50, rests: 0 })
    const half = holdStill(s, 220, 0.25)
    assert.true(Math.abs(half - 0.5) < 0.02, `half way: ${half}`)
    const full = holdStill(s, 221, 0.3)
    assert.true(full > 0.999, `past Settle: ${full}`)
    const gone = holdStill(s, 247, 0.1)
    assert.true(gone < 0.25, `a new note: ${gone}`)
  })

test('a rest keeps, counts as held or counts as moving as asked',
  (assert) => {
    const cases = [[0, 0.5, 0.5], [1, 0.5, 1], [2, 0, 0.05]]
    cases.forEach(([rests, low, high]) => {
      const s = stillness({ settle: 1000, letGo: 100, steady: 50, rests })
      holdStill(s, 220, 0.5)
      const after = holdStill(s, null, 0.6)
      assert.true(after >= low - 0.02 && after <= high + 0.02,
        `${rests}: ${after}`)
    })
  })

// ---- the equaliser's curve, as the page draws it

const eqBand = (more = {}) => ({
  on: true, shape: 0, hz: 1000, gain: 0, q: 0.71, slope: 12, place: 0,
  follows: false, range: -6, ...more
})

test('a whole screen goes to the picture, unless everything is to be larger', (assert) => {
  const base = [800, 500]
  const cases = [
    // A large screen: somewhat larger than it was, and the rest is room.
    [[2560, 1600], 1, 'Picture', 1.92],
    [[2560, 1600], 1, 'Everything', 3.2],
    // Never smaller than it was in the window, nor too large to fit.
    [[1600, 1000], 1.5, 'Picture', 1.5],
    [[1600, 1000], 3, 'Picture', 2]
  ]
  cases.forEach(([size, before, goes, want]) =>
    assert.is(Number(screenScale(size, base, before, goes).toFixed(3)), want))
})

test('the curve drawn is the analog one the engine is fitted to', (assert) => {
  // The same bands and the same figures as the engine's own test
  // (the_analog_curve_is_the_one_the_page_draws in kit/dsp/src/eq.rs).
  const cases = [
    [0, 2400, 6, 1.2, 12, 2400, 6.0],
    [0, 2400, 6, 1.2, 12, 1200, 1.4593],
    [0, 220, -4, 1.4, 12, 300, -2.2446],
    [1, 120, 5, 0.71, 12, 60, 4.6923],
    [1, 120, 5, 0.71, 6, 120, 2.5],
    [2, 11000, 4, 0.71, 12, 14000, 2.8837],
    [2, 8000, -6, 0.71, 6, 4000, -1.2448],
    [3, 45, 0, 0.71, 24, 30, -14.2373],
    [3, 80, 0, 1.5, 18, 80, 3.5218],
    [4, 9000, 0, 0.71, 96, 10000, -14.7726],
    [5, 1000, 0, 4, 12, 1100, -4.3375],
    [7, 1000, 3, 0.71, 6, 4000, 1.3206],
    [6, 500, 0, 2, 12, 1000, -10.0],
    [4, 1000, 0, 0.71, EQ_WALL, 1000, -3.0103],
    [4, 1000, 0, 9, EQ_WALL, 1100, -50.8842],
    [3, 1000, 0, 0.71, EQ_WALL, 1000 / 1.05, -27.6394],
    [3, 1000, 0, 0.71, EQ_WALL, 500, -96.7309],
    // A tilt in a straight line, and shelves with a width of their own,
    // whose own Q says nothing to them.
    [7, 1000, 3, 0.71, EQ_STRAIGHT, 4000, 1.2],
    [7, 1000, -5, 0.71, EQ_STRAIGHT, 62.5, 4.0],
    [2, 1000, 9, 0.71, 12, 4000, 7.3349, 0.3],
    [2, 1000, 9, 0.71, 12, 700, -2.4167, 1.6],
    [1, 200, -6, 0.71, 12, 140, -7.8731, 1.6],
    [2, 1000, 9, 0.71, 12, 1000, 4.5],
    // Bells with a flat top: near the edge of one, down its side, and one
    // whose slope is held to the most it can have.
    [0, 1000, 6, 1, 12, 1500, 4.0127, undefined, true],
    [0, 1000, 6, 1, 24, 2400, 0.027, undefined, true],
    [0, 3000, -9, 0.71, 96, 1500, -2.5438, undefined, true],
    // Notches and band passes with steep sides.
    [5, 1000, 0, 1, 24, 1500, -7.2426, undefined, true],
    [6, 1000, 0, 1, 24, 1500, -0.9081, undefined, true],
    [6, 1000, 0, 2, 12, 800, -2.1909, undefined, true],
    // Shelves and a tilt steeper than 12, whatever their width says, and
    // one that is not to be.
    [2, 1000, 6, 0.71, 24, 1200, 4.8233, 1.6, false, true],
    [2, 3000, -9, 0.71, 48, 2400, -0.2884, undefined, false, true],
    [1, 200, 12, 0.71, 96, 210, 2.4144, undefined, false, true],
    [7, 1000, 5, 0.71, 18, 2000, 2.4190, undefined, false, true],
    [2, 1000, 6, 0.71, 24, 1200, 4.0127],
    // Between the sixes: cuts, one that rings, shelves, and a flat bell on
    // both sides of its middle.
    [3, 1000, 0, Math.SQRT1_2, 9, 500, -9.5424],
    [4, 1000, 0, Math.SQRT1_2, 27, 1100, -5.2607],
    [4, 1000, 0, 2, 27, 1100, 1.9924],
    [3, 1000, 0, 2, 27, 900, 1.4257],
    [2, 1000, 6, 0.71, 9, 1200, 3.7722],
    [1, 200, 12, 0.71, 29, 210, 4.7886, undefined, false, true],
    [0, 1000, 6, 1, 16, 1500, 4.3121, undefined, true],
    [0, 1000, 6, 1, 16, 600, 2.5076, undefined, true],
    // Shelves of old circuits, whatever their slope says.
    [1, 60, 6, 0.71, 24, 200, 4.9967, 0.71, false,
      true, EQ_PASSIVE],
    [1, 60, 12, 0.71, 24, 600, -3.9791, 1.4, false,
      true, EQ_PASSIVE],
    [1, 100, 24, 0.71, 24, 300, 4.7905, 2, false,
      true, EQ_PASSIVE],
    [1, 60, -9, 0.71, 24, 500, -5.878, 2, false,
      true, EQ_PASSIVE],
    [2, 10000, 6, 0.71, 24, 4000, 4.1044, 0.71, false,
      true, EQ_PASSIVE],
    [2, 10000, -26, 0.71, 24, 8000, -15.2657, 0.71, false,
      true, EQ_PASSIVE],
    [1, 200, 12, 0.71, 24, 200, 4.8594, 0.71, false,
      true, EQ_FEEDBACK],
    [1, 200, -4, 0.71, 24, 90, -3.2833, 0.71, false,
      true, EQ_FEEDBACK],
    [2, 2000, 9, 0.71, 24, 5000, 6.9876, 0.71, false,
      true, EQ_FEEDBACK],
    [2, 2000, -15, 0.71, 24, 1500, -2.9806, 0.71, false,
      true, EQ_FEEDBACK],
    [1, 60, 10, 0.71, 24, 40, 10.8848, 0.71, false,
      true, EQ_CONSOLE],
    [1, 60, 10, 0.71, 24, 640, -1.3017, 0.71, false,
      true, EQ_CONSOLE],
    [1, 150, -6, 0.71, 24, 300, -3.7956, 0.71, false,
      true, EQ_CONSOLE],
    [1, 500, 24, 0.71, 24, 900, 12.9941, 0.71, false,
      true, EQ_CONSOLE],
    [2, 12000, 15, 0.71, 24, 8000, 12.8194, 0.71, false,
      true, EQ_CONSOLE],
    [2, 12000, 15, 0.71, 24, 600, -1.4904, 0.71, false,
      true, EQ_CONSOLE],
    [2, 3000, -26, 0.71, 24, 2500, -17.9393, 0.71, false,
      true, EQ_CONSOLE],
    [0, 4800, 9, 0.71, 24, 3000, 7.2292, 0.71, false,
      true, EQ_CONSOLE],
    [0, 1000, -16, 0.71, 24, 1500, -13.2414, 0.71, false,
      true, EQ_CONSOLE],
    [0, 200, 24, 0.71, 24, 300, 20.0337, 0.71, false,
      true, EQ_CONSOLE],
    [3, 80, 0, 0.71, 24, 60, -4.4784, 0.71, false,
      true, EQ_CONSOLE],
    [3, 300, 0, 0.71, 24, 400, 0.2629, 0.71, false,
      true, EQ_CONSOLE],
    [3, 30, 0, 0.71, 24, 20, -5.5655, 0.71, false,
      true, EQ_CONSOLE],
    [3, 2000, 0, 0.71, 24, 700, -28.4929, 0.71, false,
      true, EQ_CONSOLE],
    [3, 120, 0, 0.71, 24, 90, -5.3449, 0.71, false,
      true, EQ_CONSOLE],
    [0, 5000, 6, 1, 24, 8000, 3.7379, 0.71, false,
      true, EQ_PASSIVE],
    [0, 5000, 1, 0.8, 24, 7000, 0.5053, 0.71, false,
      true, EQ_PASSIVE],
    [0, 16000, 19, 0.6, 24, 9000, 14.5754, 0.71, false,
      true, EQ_PASSIVE],
    [0, 500, 3, 1.2, 24, 700, 1.2512, 0.71, false,
      true, EQ_PASSIVE],
    [0, 200, 26, 0.4, 24, 500, 22.3981, 0.71, false,
      true, EQ_PASSIVE],
    [0, 1700, 9, 2, 24, 2300, 4.2616, 0.71, false,
      true, EQ_PASSIVE],
    [0, 700, -4, 0.9, 24, 1000, -3.3873, 0.71, false,
      true, EQ_PASSIVE],
    [0, 3000, -18, 1.5, 24, 2500, -8.2676, 0.71, false,
      true, EQ_PASSIVE],
    [0, 12000, 28, 3, 24, 9000, 13.6858, 0.71, false,
      true, EQ_PASSIVE],
    [0, 1000, 9, 2.5, 24, 1500, 5.6424, 0.71, false,
      true, EQ_STEADY],
    [0, 1000, -14, 1.2, 24, 600, -11.491, 0.71, false,
      true, EQ_STEADY],
    [0, 300, 28, 0.7, 24, 900, 21.5068, 0.71, false,
      true, EQ_STEADY],
    [0, 1000, 6, 2.5, 24, 1500, 5.3258, 0.71, false,
      true, EQ_BROAD],
    [0, 4000, -18, 2.5, 24, 2500, -12.2841, 0.71, false,
      true, EQ_BROAD],
    [1, 200, 8, 0.71, 24, 150, 7.2552, 0.71, false,
      true, EQ_STEADY],
    [2, 3000, -20, 0.71, 24, 2000, -15.0031, 0.71, false,
      true, EQ_STEADY],
    [1, 200, 12, 0.71, 24, 500, 2.2456, 0.71, false,
      true, EQ_BROAD],
    [2, 5000, 15, 0.71, 24, 900, -0.7315, 0.71, false,
      true, EQ_BROAD],
    [2, 1200, -26, 0.71, 24, 4000, -24.7025, 0.71, false,
      true, EQ_BROAD],
    [1, 112, 20.83, 0.71, 24, 60, 14.7533, 0.71, false,
      true, EQ_SLIDING],
    [1, 112, 13, 0.71, 24, 400, -0.8518, 0.71, false,
      true, EQ_SLIDING],
    [1, 200, -6, 0.71, 24, 500, 0.3975, 0.71, false,
      true, EQ_SLIDING],
    [1, 60, 28, 0.71, 24, 250, 3.8761, 0.71, false,
      true, EQ_SLIDING],
    [2, 15300, 20, 0.71, 24, 4000, 8.9522, 0.71, false,
      true, EQ_SLIDING],
    [2, 15300, 6, 0.71, 24, 7000, 2.3081, 0.71, false,
      true, EQ_SLIDING],
    [2, 8000, -3, 0.71, 24, 15000, -6.0002, 0.71, false,
      true, EQ_SLIDING],
    [2, 5000, 28, 0.71, 24, 1500, 17.6471, 0.71, false,
      true, EQ_SLIDING],
    [2, 1200, -12, 0.71, 24, 300, -3.6405, 0.71, false,
      true, EQ_SLIDING],
    [2, 20000, 9, 0.71, 24, 5000, 2.2271, 0.71, false,
      true, EQ_LIFTING],
    [2, 2500, 17, 0.71, 24, 900, 9.9587, 0.71, false,
      true, EQ_LIFTING],
    [2, 10000, -8, 0.71, 24, 6000, -3.7675, 0.71, false,
      true, EQ_LIFTING],
    [2, 40, 28, 0.71, 24, 30, 24.91, 0.71, false,
      true, EQ_LIFTING],
    [0, 160, 9, 1, 24, 500, 5.3189, 0.71, false,
      true, EQ_LIFTING],
    [0, 1000, -14, 1, 24, 700, -8.2871, 0.71, false,
      true, EQ_LIFTING],
    [1, 40, 12, 0.71, 24, 15, 11.9999, 0.71, false,
      true, EQ_OPENED],
    [1, 300, 6, 0.71, 24, 900, 1.3689, 0.71, false,
      true, EQ_OPENED],
    [1, 2000, -20, 0.71, 24, 6000, -11.2223, 0.71, false,
      true, EQ_OPENED],
    [2, 8000, 12, 0.71, 24, 20000, 11.7387, 0.71, false,
      true, EQ_OPENED],
    [2, 900, -5, 0.71, 24, 500, -2.5339, 0.71, false,
      true, EQ_OPENED],
    [2, 60, 26, 0.71, 24, 40, 22.5393, 0.71, false,
      true, EQ_OPENED],
    [0, 1000, 9, 2.5, 24, 1500, 3.6176, 0.71, false,
      true, EQ_OPENED],
    [0, 300, -12, 0.8, 24, 500, -9.8192, 0.71, false,
      true, EQ_OPENED],
    [1, 100, 12, 1, 24, 60, 11.1201, 0.71, false,
      true, EQ_CHANNEL],
    [1, 56, 6, 1, 24, 40, 5.2545, 2, false,
      true, EQ_CHANNEL],
    [1, 200, -9, 1, 24, 500, -3.5008, 1.2, false,
      true, EQ_CHANNEL],
    [1, 330, 28, 1, 24, 90, 9.5805, 2, false,
      true, EQ_CHANNEL],
    [2, 10000, 12, 1, 24, 6000, 10.5298, 0.71, false,
      true, EQ_CHANNEL],
    [2, 15000, 8, 1, 24, 12000, 7.6972, 2, false,
      true, EQ_CHANNEL],
    [2, 4000, -15, 1, 24, 9000, -14.7853, 1.4, false,
      true, EQ_CHANNEL],
    [2, 2000, 26, 1, 24, 500, 7.6485, 0.71, false,
      true, EQ_CHANNEL],
    [0, 1000, 9, 0.8, 24, 1500, 7.3723, 0.71, false,
      true, EQ_CHANNEL],
    [0, 300, -15, 0.4, 24, 500, -10.7143, 0.71, false,
      true, EQ_CHANNEL],
    [0, 5000, 4, 3, 24, 4000, 2.4753, 0.71, false,
      true, EQ_CHANNEL],
    [3, 47, 0, 0.71, 24, 40, -5.3369, 0.71, false,
      true, EQ_CHANNEL],
    [3, 120, 0, 0.71, 24, 150, -1.6341, 0.71, false,
      true, EQ_CHANNEL],
    [3, 300, 0, 0.71, 24, 100, -25.8697, 0.71, false,
      true, EQ_CHANNEL],
    [4, 3900, 0, 0.71, 24, 5000, -6.4802, 0.71, false,
      true, EQ_CHANNEL],
    [4, 10000, 0, 0.71, 24, 9000, -1.6821, 0.71, false,
      true, EQ_CHANNEL],
    [4, 18000, 0, 0.71, 24, 15000, -0.9848, 0.71, false,
      true, EQ_CHANNEL]
  ]

  cases.forEach(([
    shape, hz, gain, q, slope, at, db, bend, flat, steep, curve
  ]) => assert.true(
    Math.abs(eqDb(eqBand({
      shape, hz, gain, q, slope, bend, flat, steep, curve
    }), at) - db) < 0.001,
    `shape ${shape} at ${at}`
  ))
  assert.is(eqDb(eqBand({ on: false, gain: 12 }), 1000), 0)
  assert.is(eqDb(eqBand({ shape: 8 }), 500), 0)
})

test('a console\'s low shelf leans on the high one as the engine has it', (
  assert
) => {
  // The figures are a_consoles_low_shelf_leans_as_the_page_draws_it's in
  // kit/dsp/src/eq/old.rs.
  const cases = [
    [60, 10, 12000, 15, 800, -0.5647],
    [60, 10, 12000, 15, 150, 7.3665],
    [60, 0, 12000, 12, 1000, 1.4454],
    [220, -8, 12000, 15, 700, 0.3225],
    [220, 24, 5000, -20, 1500, 3.5268],
    [35, -18, 3000, -6, 90, -6.0876],
    [400, 6, 900, 9, 500, 1.0604],
    [110, -30, 15000, 30, 2500, -1.4486]
  ]
  const low = { shape: 1, curve: EQ_CONSOLE }
  const high = { shape: 2, curve: EQ_CONSOLE, hz: 9000, gain: 4 }
  cases.forEach(([hz, gain, other, over, at, want]) => {
    const [one, two] = eqLean([eqBand({ ...low, hz, gain }),
      eqBand({ ...high, hz: other, gain: over })])
    const got = eqDb(one, at)
    assert.true(Math.abs(got - want) < 0.001, `${got}, not ${want}`)
    assert.is(two.beside, undefined)
  })

  // Only on one part of the sound, both heard, and the first of each.
  const leans = (...bands) => eqLean(bands.map(eqBand))
    .map(({ beside }) => beside ? beside.hz : 0)
  const sets = [
    [[low, high], [9000, 0]],
    [[high, low], [0, 9000]],
    [[low, low, high, { ...high, hz: 5000 }], [9000, 0, 0, 0]],
    [[{ ...low, place: 4 }, high], [0, 0]],
    [[{ ...low, place: 4 }, { ...high, place: 4 }], [9000, 0]],
    [[low, { ...high, on: false }], [0, 0]],
    [[low, { ...high, bypass: true }], [0, 0]],
    [[{ ...low, bypass: true }, high], [0, 0]],
    [[low, { ...high, curve: EQ_FEEDBACK }], [0, 0]],
    [[{ ...low, curve: EQ_FEEDBACK }, high], [0, 0]]
  ]
  sets.forEach(([bands, want]) => assert.deepEqual(leans(...bands), want))

  // And so in what a plugin's settings are read as.
  const set = Object.fromEntries([[1, 1, 60, 0], [3, 2, 9e3, 4]]
    .flatMap(([n, shape, hz, gain]) =>
      Object.entries({ on: 1, shape, hz, gain, curve: EQ_CONSOLE })
        .map(([field, is]) => [`eq${n}_${field}`, is])))
  assert.deepEqual(bandsIn((key) => set[key]).map(({ beside }) => beside),
    [{ hz: 9e3, gain: 4 }, undefined])
})

test('a plugin\'s bands are drawn as whichever of the three settings says', (
  assert
) => {
  const cases = [
    // curve, unit, further, and whose it is
    [EQ_CONSOLE, 0, 0, EQ_CONSOLE],
    [EQ_CONSOLE, 3, 0, EQ_SLIDING],
    [0, 0, 1, EQ_LIFTING],
    [EQ_CONSOLE, 2, 3, EQ_CHANNEL],
    // One kept for later is none.
    [0, 2, 7, EQ_BROAD]
  ]
  cases.forEach(([curve, unit, further, want]) => {
    const set = {
      eq1_on: 1, eq1_shape: 2, eq1_hz: 8e3, eq1_gain: 6, eq1_q: 1,
      eq1_curve: curve, eq1_unit: unit, eq1_further: further
    }
    assert.is(bandsIn((key) => set[key])[0].curve, want)
  })
})

test('a bell that narrows with its gain is as narrow as the engine has it', (
  assert
) => {
  // The figures are a_bell_can_narrow_with_its_gain's in kit/dsp/src/eq.rs.
  const cases = [
    [0, 0, 0.5],
    [3, 0, 0.7381],
    [-6, 0, 1],
    [12, 0, 1.3973],
    [30, 0, 2.2017],
    [0, -12, 1.3973],
    [6, -6, 1]
  ]
  cases.forEach(([gain, range, want]) => assert.true(
    Math.abs(eqNarrowed(1, gain, range) - want) < 0.0005,
    `${gain} dB and ${range}: ${eqNarrowed(1, gain, range)}`))
  assert.is(eqNarrowed(40, 30), 40)
})

test('the gain that makes up for bands is the one the engine turns by', (assert) => {
  // The same bands and figures as the engine's own test
  // (the_gain_that_makes_up_for_bands_is_the_one_the_page_says in
  // kit/dsp/src/eq/make_up.rs).
  const cases = [
    [[], 0],
    [[{ gain: 6, q: 1 }], -1.3947],
    [[{ shape: 1, hz: 200, gain: -6 }], 1.5630],
    [[{ shape: 2, hz: 4000, gain: 9 }, { hz: 300, gain: 4, q: 0.7, place: 3 }],
      -3.4566],
    [[{ gain: 12, q: 0.5, place: 4 }], -1.7897],
    [[{ shape: 3, hz: 500, slope: EQ_WALL }], 3.4303],
    [[{ gain: 24, on: false }], 0]
  ]
  cases.forEach(([bands, want]) => {
    const got = eqMakeUp(bands.map(eqBand))
    assert.true(Math.abs(got - want) < 0.001, `${got}, not ${want}`)
  })
})

test('gains are made more or less of together by the one in hand', (assert) => {
  const row = { lo: -30, hi: 30, skew: 1 }
  const cases = [
    // Twice as much of the one in hand is twice as much of each.
    [[6, -3, 0], 6, 12, [12, -6, 0]],
    [[6, -3], -3, -1.5, [3, -1.5]],
    // Past nothing they are the other way about.
    [[6, -3], 6, -6, [-6, 3]],
    // The first to come to an end stops all.
    [[6, -20], 6, 12, [9, -30]],
    // One that does nothing is no measure of the rest.
    [[0, 10], 0, 5, [5 * 0, 15]],
    [[0, 0], 0, 5, [0, 0]]
  ]
  cases.forEach(([froms, from, to, want]) =>
    eqScaled(row, froms, from, to).forEach((v, i) =>
      assert.true(Math.abs(v - want[i]) < 1e-9, `${froms} to ${to}: ${v}`)))
})

test('told the sound it is on, the gain is right for that one', (assert) => {
  // The same as the engine's own test (kit/dsp/src/eq/make_up.rs).
  const more = [-60, 0, -60, -60, -60, -60, -60, 0, -60, -60]
  const middle = [1, 1, 1, 1, 1, 1, 1, 0, 1, 1]
  const cases = [
    [{ shape: 1, hz: 500, gain: 6 }, -4.3378],
    [{ shape: 2, hz: 500, gain: 6 }, -3.5496],
    [{ shape: 2, hz: 500, gain: 6, place: 4 }, -3.5490],
    [{ shape: 2, hz: 500, gain: 6, place: 3 }, -0.0014]
  ]
  cases.forEach(([band, want]) => {
    const got = eqMakeUp([eqBand(band)], { more, middle })
    assert.true(Math.abs(got - want) < 0.001, `${got}, not ${want}`)
  })
})

test('what was heard is told by the octave, against what music has', (assert) => {
  const slope = (k) => -15 * Math.max(0, Math.log2(1000 * 2 ** ((k - 16) / 3) / 100))
  const music = (up) => Array.from({ length: 30 }, (_, k) => slope(k) + up(k))
  const near = (got, want, text) => got.forEach((it, i) =>
    assert.true(Math.abs(it - want[i]) < 0.01, `${text} ${i}: ${it}`))
  // Music, four fifths of it in the middle, is no more and no less.
  const both = [music(() => 0), music(() => 100 * Math.log10(0.25))]
  const plain = eqHeardOf([both])
  near(plain.more, Array(10).fill(0), 'more')
  near(plain.middle, Array(10).fill(0.8), 'middle')
  // However loud, and a quiet stretch of anything counts for next to nothing.
  const loud = both.map((half) => half.map((db) => db + 200))
  const hiss = [Array(30).fill(-600), Array(30).fill(-600)]
  near(eqHeardOf([loud, hiss]).more, Array(10).fill(0), 'loud')
  // One octave alone is that one, and no sides are none.
  const bass = eqHeardOf([[music((k) => (k > 2 && k < 6 ? 0 : -1300)),
    Array(30).fill(-1400)]])
  assert.true(bass.more[1] > 5 && bass.more[1] < 20, `${bass.more[1]}`)
  assert.is(bass.more[5], -60)
  assert.true(bass.middle[1] > 0.9999)
})

test('a wall says how long it rings', (assert) => {
  assert.is(eqWallSays(60, false), 'Rings for 943 ms')
  assert.is(eqWallSays(40, false), 'Rings for 1.4 s')
  assert.is(eqWallSays(8000, false), 'Rings for 7.1 ms')
  assert.is(eqWallSays(1000, true), 'Rings before and after')
})

test('bands add up to one curve', (assert) => {
  const bands = [eqBand({ gain: 6 }), eqBand({ gain: -2 }), eqBand({ on: false })]

  assert.true(Math.abs(eqCurve(bands, 1000) - 4) < 1e-9)
})

test('a band in front of what is followed counts for as much of the part followed as it works on', (assert) => {
  const place = { both: 0, left: 1, right: 2, middle: 3, sides: 4 }
  const cut = (on) => ({
    on: true, shape: 0, hz: 1000, gain: -30, q: 1, slope: 12, place: place[on]
  })
  const at = (on, part) => followedDb([cut(on)], part)(1000)
  const cases = [
    // All of it, none of it, and half its power.
    ['both', 'Stereo', -30], ['both', 'Sides', -30],
    ['left', 'Left', -30], ['left', 'Right', 0], ['left', 'Stereo', -3],
    ['left', 'Middle', -3], ['right', 'Sides', -3],
    ['middle', 'Middle', -30], ['middle', 'Sides', 0],
    ['middle', 'Left', -3], ['sides', 'Stereo', -3], ['sides', 'Middle', 0]
  ]
  cases.forEach(([on, part, want]) => assert.true(
    Math.abs(at(on, part) - want) < 0.1, `${on}, ${part}: ${at(on, part)}`))
  assert.is(followedDb([], 'Stereo')(1000), 0)
})

test('each shape shows the numbers it is set by', (assert) => {
  const cases = [
    [0, ['hz', 'gain', 'q']], [1, ['hz', 'gain', 'slope']],
    [2, ['hz', 'gain', 'slope']], [3, ['hz', 'slope', 'ring']],
    [4, ['hz', 'slope', 'ring']], [5, ['hz', 'q']], [6, ['hz', 'q']],
    [7, ['hz', 'gain', 'slope']], [8, ['hz', 'q']]
  ]

  cases.forEach(([shape, want]) => assert.deepEqual(eqShows(shape), want))
  assert.deepEqual([0, 1, 2, 3, 4, 5, 6, 7, 8].filter(eqHasGain), [0, 1, 2, 7])
  // A cut that can be a wall offers it, and one that is has nothing
  // else to set.
  assert.deepEqual(eqShows(3, false), ['hz', 'slope', 'ring', 'wall'])
  assert.deepEqual(eqShows(4, true), ['hz', 'wall'])
  // A lean has no corner to ring at.
  assert.deepEqual(eqShows(3, false, { lean: true }), ['hz', 'slope', 'wall'])
  assert.deepEqual(eqShows(0, false), ['hz', 'gain', 'q'])
  // A tilt that is a straight line has no slope, and a shelf that can be
  // as wide as asked says so last.
  assert.deepEqual(eqShows(7, false, { straight: true }), ['hz', 'gain'])
  assert.deepEqual(eqShows(2, false, { bend: true }),
    ['hz', 'gain', 'slope', 'bend'])
  assert.deepEqual(eqShows(7, false, { bend: true }), ['hz', 'gain', 'slope'])
  // What has a gain can follow the level, whatever its slope is.
  assert.deepEqual([0, 1, 2, 3, 4, 5, 6, 7, 8]
    .filter((shape) => eqCanFollow({ shape })), [0, 1, 2, 7])
  // A bell with a flat top has a slope as well.
  assert.deepEqual(eqShows(0, false, { flat: true }),
    ['hz', 'gain', 'q', 'slope'])
  // So have a notch and a band pass with steep sides, and nothing else.
  assert.deepEqual([5, 6, 8].map((shape) => eqShows(shape, false,
    { flat: true })), [['hz', 'q', 'slope'], ['hz', 'q', 'slope'], ['hz', 'q']])
  // One of a circuit's says its own slope. Only a passive low one has a
  // width: its cut.
  const circuits = [
    [1, EQ_PASSIVE, ['hz', 'gain', 'bend']],
    [2, EQ_PASSIVE, ['hz', 'gain']],
    [1, EQ_FEEDBACK, ['hz', 'gain']],
    [1, EQ_CONSOLE, ['hz', 'gain']],
    [0, EQ_CONSOLE, ['hz', 'gain']],
    [0, EQ_STEADY, ['hz', 'gain', 'q']],
    [0, EQ_BROAD, ['hz', 'gain', 'q']],
    [2, EQ_BROAD, ['hz', 'gain']],
    [2, EQ_SLIDING, ['hz', 'gain']],
    [2, EQ_LIFTING, ['hz', 'gain']],
    [0, EQ_LIFTING, ['hz', 'gain']],
    // It has no low shelf, so that is a clean one.
    [1, EQ_LIFTING, ['hz', 'gain', 'slope', 'bend']],
    [1, EQ_OPENED, ['hz', 'gain']],
    [0, EQ_OPENED, ['hz', 'gain', 'q']],
    [3, EQ_CONSOLE, ['hz']],
    // Its shelves' width is how much of a peak each is, and it is the one
    // with a high cut.
    [1, EQ_CHANNEL, ['hz', 'gain', 'bend']],
    [2, EQ_CHANNEL, ['hz', 'gain', 'bend']],
    [0, EQ_CHANNEL, ['hz', 'gain', 'q']],
    [3, EQ_CHANNEL, ['hz']],
    [4, EQ_CHANNEL, ['hz']],
    [7, EQ_CHANNEL, ['hz', 'gain', 'slope']],
    [3, EQ_PASSIVE, ['hz', 'slope', 'ring', 'wall']],
    [4, EQ_CONSOLE, ['hz', 'slope', 'ring', 'wall']],
    [0, EQ_PASSIVE, ['hz', 'gain', 'q']],
    [7, EQ_PASSIVE, ['hz', 'gain', 'slope']],
    [1, 0, ['hz', 'gain', 'slope', 'bend']]
  ]
  circuits.forEach(([shape, curve, want]) => assert.deepEqual(
    eqShows(shape, false, { bend: true, curve }), want))
  assert.is(eqSays(eqBand({ shape: 1, gain: 3, curve: EQ_PASSIVE })),
    '+3.0 dB, passive')
  assert.is(eqSays(eqBand({ shape: 0, gain: 3, curve: EQ_STEADY })),
    '+3.0 dB, steady')
  assert.is(eqSays(eqBand({ shape: 2, gain: 3, curve: EQ_LIFTING })),
    '+3.0 dB, lifting')
  assert.is(eqSays(eqBand({ shape: 3, slope: 48, curve: EQ_STEADY })),
    '48 dB/oct')
  // A low cut can be the console's, and has nothing but a pitch to set then.
  assert.deepEqual(eqShows(3, true, { curve: EQ_CONSOLE }), ['hz'])
  assert.is(eqSays(eqBand({ shape: 3, slope: 48, curve: EQ_CONSOLE })),
    'console')
})

test('a cut is any slope to 96, a shelf 1 to 12, the rest 12', (assert) => {
  const cases = [
    [3, 96, 96], [4, 200, 96], [3, 20, 20], [1, 48, 12], [1, 9, 9],
    [3, 2, 2], [4, 0, 1], [7, 3, 3], [7, 6, 6], [0, 48, 12], [0, 3, 12],
    [3, EQ_WALL, EQ_WALL], [1, EQ_WALL, 12], [7, EQ_STRAIGHT, EQ_STRAIGHT],
    [1, EQ_STRAIGHT, 1]
  ]

  cases.forEach(([shape, slope, want]) =>
    assert.is(eqSlope(shape, slope), want))
  // A notch or a band pass with steep sides is at one of the sixes.
  assert.deepEqual([6, 20, 21, 96].map((slope) => eqSlope(5, slope, true)),
    [12, 18, 24, 48])
  // Or as steep as a cut, for one that is to be.
  assert.deepEqual([6, 12, 47, 200, EQ_STRAIGHT]
    .map((slope) => eqSlope(7, slope, false, true)),
  [6, 12, 47, 96, EQ_STRAIGHT])
})

test('a pitch and a gain have a place on the picture, and back', (assert) => {
  assert.is(eqAcross(20), 0)
  assert.true(Math.abs(eqAcross(20000) - 1) < 1e-12)
  assert.true(Math.abs(eqHz(eqAcross(2400)) - 2400) < 1e-6)
  assert.is(eqUp(0, 21), 0.5)
  assert.true(Math.abs(eqGain(eqUp(6, 21), 21) - 6) < 1e-12)
  // A cut's dot is at its corner, 3 dB down; a bell's at its gain.
  assert.deepEqual(eqSpot(eqBand({ shape: 3, hz: 20 }), 21), [0, eqUp(-3, 21)])
  assert.is(eqSpot(eqBand({ gain: 6 }), 21)[1], eqUp(6, 21))
  // One past either end of the picture is at its edge, and not out of it.
  assert.is(eqSpot(eqBand({ hz: 28000 }), 21)[0], 1)
  assert.is(eqSpot(eqBand({ hz: 12 }), 21)[0], 0)
})

test('a dragged pitch goes on from where it is, past the picture or in it', (assert) => {
  const cases = [
    // from, how far across, and where to
    [2000, 0, 2000],
    [2000, 1 / 3, 20000],
    [2000, 1, 20000],
    [2000, -1, 20],
    [28000, 0, 28000],
    [28000, 0.1, 28000],
    [28000, -1 / 3, 2800],
    [12, 0, 12],
    [12, 1 / 3, 120]
  ]
  cases.forEach(([hz, by, want]) => {
    const got = eqPulled(hz, by)
    assert.true(Math.abs(got / want - 1) < 1e-9, `${hz} by ${by}: ${got}`)
  })
})

test('the picture shows more once a band is set or can move far', (assert) => {
  assert.is(eqSpan([eqBand({ gain: 12 })]), 21)
  assert.is(eqSpan([eqBand({ gain: 20 })]), 33)
  assert.is(eqSpan([eqBand({ gain: -10, follows: true, range: -12 })]), 33)
  assert.is(eqSpan([eqBand({ gain: 24, on: false })]), 21)
  // Or by how close it is looked at, with no band out of it.
  const table = [
    [3, 0, 5.25], [3, 4.5, 5.25], [3, -5, 10.5], [6, 9, 10.5], [6, 10, 21],
    [3, 19, 33], [12, 3, 21], [24, 1, 33], [24, 30, 33]
  ]
  table.forEach(([least, gain, span]) =>
    assert.is(eqSpan([eqBand({ gain })], least), span, `${least} ${gain}`))
  assert.deepEqual([5.25, 10.5, 21, 33].map(eqLineDb), [3, 6, 12, 24])
})

test('bands are counted lowest first, and the first free one found', (assert) => {
  const bands = [
    eqBand({ hz: 900 }), eqBand({ on: false }), eqBand({ hz: 60 }),
    eqBand({ hz: 900 })
  ]

  assert.deepEqual(eqOrder(bands), [2, 0, 3])
  assert.is(eqFree(bands), 1)
  assert.is(eqFree([eqBand()]), -1)
})

test('two bands that go opposite ways and are otherwise one, are one', (assert) => {
  const band = (more) => eqBand({ follows: true, like: [0.5, 0.2], ...more })
  const over = band({ below: false })
  const under = band({ below: true })
  const plain = eqBand({ like: [0.5, 0.2] })
  // Each: the bands, then each one's other and whether it is the second.
  const cases = [
    [[over, under], [[1, false], [0, true]]],
    [[plain, under, over], [null, [2, false], [1, true]]],
    // The one with a gain is the first, wherever it is.
    [[under, { ...over, gain: 3 }], [[1, true], [0, false]]],
    [[{ ...under, gain: -2 }, { ...over, gain: 3 }], [null, null]],
    [[over, { ...over }], [null, null]],
    [[over, { ...under, like: [0.5, 0.21] }], [null, null]],
    [[over, { ...under, like: [0.5, 0.2 + 1e-7] }], [[1, false], [0, true]]],
    [[over, { ...under, on: false }], [null, null]],
    [[over, { ...under, stands: true }], [null, null]],
    [[over, { ...under, follows: false }], [null, null]],
    // A third that would do is one by itself.
    [[over, under, { ...under }], [[1, false], [0, true], null]]
  ]
  for (const [bands, want] of cases) {
    const got = eqPaired(bands)
    assert.deepEqual(got.map((one) =>
      (one.other === undefined ? null : [one.other, one.second])), want)
    const seconds = want.filter((one) => one?.[1]).length
    const on = bands.filter((one) => one.on).length
    assert.is(eqOrder(got).length, on - seconds)
  }
  assert.is(eqSays(eqPaired([over, under])[0]), 'both ways')
})

test('a band added at the edges is a cut, and elsewhere a bell', (assert) => {
  assert.deepEqual(eqNew(30, 4), { shape: 3, hz: 30, gain: 0 })
  assert.deepEqual(eqNew(18000, 4), { shape: 4, hz: 18000, gain: 0 })
  assert.deepEqual(eqNew(2400.4, 3.26), { shape: 0, hz: 2400, gain: 3.3 })
})

test('the dot nearest the pointer is found, within reach', (assert) => {
  const bands = [eqBand({ hz: 200 }), eqBand({ hz: 2000, gain: 6 })]
  const size = [800, 200]
  const at = (band) => {
    const [across, up] = eqSpot(band, 21)
    return [across * size[0], (1 - up) * size[1]]
  }
  const [x, y] = at(bands[1])

  assert.is(eqNearest(bands, 21, [x + 5, y - 5], size), 1)
  assert.is(eqNearest(bands, 21, [x + 40, y], size), -1)
  assert.is(eqNearest([eqBand({ on: false })], 21, at(eqBand()), size), -1)
})

test('a band says what it is in a few words', (assert) => {
  assert.is(eqSaysHz(220), '220 Hz')
  assert.is(eqSaysHz(1000), '1 kHz')
  assert.is(eqSaysHz(2400), '2.4 kHz')
  assert.is(eqSaysHz(11000), '11 kHz')
  assert.is(eqSaysDb(6), '+6.0 dB')
  assert.is(eqSaysDb(-4), '-4.0 dB')
  assert.is(eqSays(eqBand({ gain: 4 })), '+4.0 dB')
  assert.is(eqSays(eqBand({ follows: true })), 'follows level')
  assert.is(eqSays(eqBand({ shape: 3, slope: 24 })), '24 dB/oct')
  assert.is(eqSays(eqBand({ shape: 3, slope: EQ_WALL })), 'wall')
  assert.is(eqSays(eqBand({ shape: 5 })), 'notch')
  assert.is(eqSays(eqBand({ gain: 4, flat: true })), '+4.0 dB, flat')
  assert.is(eqSays(eqBand({ shape: 5, slope: 24, flat: true })),
    'notch, 24 dB/oct')
  assert.is(eqSays(eqBand({ shape: 7, gain: 3, slope: EQ_STRAIGHT })),
    '+3.0 dB, straight')
})

test('bands go to the clipboard as words and come back', (assert) => {
  const bands = [{ shape: 0, hz: 220, gain: -3 }, { shape: 5, hz: 60, q: 4 }]
  assert.deepEqual(eqBandsIn(eqWords(bands)), bands)
  // What is no number is let go, and what is no band.
  const mixed = JSON.stringify({
    bands: [{ shape: 0, hz: 90, gain: 'loud' }, null, { gain: 3 }, 7]
  })
  assert.deepEqual(eqBandsIn(mixed), [{ shape: 0, hz: 90 }])
  ;['', 'hello', '{}', '[]', '{"bands":[]}', '{"values":{}}', null]
    .forEach((text) => assert.is(eqBandsIn(text), null))
})

test('a bypassed band is on the glass and not in the curve', (assert) => {
  const bands = [
    eqBand({ hz: 200, gain: -4 }),
    eqBand({ hz: 2400, gain: 6, bypass: true }),
    eqBand({ on: false, hz: 5000, gain: 9 })
  ]
  const live = eqLive(bands)
  assert.deepEqual(live.map((band) => band.on), [true, false, false])
  // It keeps its numbers and its place among the bands.
  assert.is(live[1].gain, 6)
  assert.deepEqual(eqOrder(bands), [0, 1])
  assert.is(eqNearest(bands, 21, [eqAcross(2400) * 800, 100], [800, 280],
    400), 1)
  // The curve is the sound without it.
  assert.is(eqCurve(live, 2400), eqDb(bands[0], 2400))
  assert.is(eqSays(bands[1]), 'off')
})

test('what a band goes by is where it is, or where it is told to listen', (assert) => {
  const of = (band) => {
    const { shape, hz, q, place } = eqEar(eqBand({ hz: 3000, q: 2, ...band }))
    return [shape, hz, q, place]
  }
  assert.deepEqual(of({ hears: {} }), [0, 3000, 2, 0])
  assert.deepEqual(of({ hears: { place: 4 } }), [0, 3000, 2, 4])
  // A shelf hears its own side, and a tilt what is over it.
  assert.deepEqual(of({ shape: 1, hears: {} })[0], 1)
  assert.deepEqual(of({ shape: 7, hears: {} })[0], 2)
  // Elsewhere all of them hear what is round a pitch.
  for (const shape of [0, 1, 2, 7]) {
    assert.deepEqual(of({ shape, hears: { hz: 200, q: 5 } }), [0, 200, 5, 0])
  }
})

test('listening to a band is a window at its pitch', (assert) => {
  const near = (a, b, by = 0.05) => Math.abs(a - b) < by
  const bell = eqBand({ hz: 1000, q: 2 })
  assert.true(near(eqWindowDb(bell, 1000), 0))
  // A decade off, as `kit_dsp::Eq::hear` has it: 26 dB down.
  assert.true(near(eqWindowDb(bell, 100), -25.97))
  assert.true(near(eqWindowDb(bell, 10000), -25.97))
  // Narrower, less of what is beside it; and never narrower or wider
  // than the window goes.
  assert.true(eqWindowDb(eqBand({ hz: 1000, q: 8 }), 500) <
    eqWindowDb(bell, 500) - 8)
  assert.is(eqWindowDb(eqBand({ hz: 1000, q: 40 }), 500),
    eqWindowDb(eqBand({ hz: 1000, q: 12 }), 500))
  assert.is(eqWindowDb(eqBand({ hz: 1000, q: 0.1 }), 500),
    eqWindowDb(eqBand({ hz: 1000, q: 0.4 }), 500))
  // A shelf or a cut is heard on the side of its pitch it works on.
  ;[1, 3].forEach((shape) => {
    const low = eqBand({ shape, hz: 200 })
    assert.true(near(eqWindowDb(low, 20), 0))
    assert.true(near(eqWindowDb(low, 200), -3.01))
    assert.true(near(eqWindowDb(low, 2000), -40, 0.1))
  })
  ;[2, 4].forEach((shape) => {
    const high = eqBand({ shape, hz: 400 })
    assert.true(near(eqWindowDb(high, 20000), 0))
    assert.true(near(eqWindowDb(high, 40), -40, 0.1))
  })
  assert.is(eqHearSays(bell), 'Hearing round 1 kHz')
  assert.is(eqHearSays(eqBand({ shape: 3, hz: 45 })), 'Hearing under 45 Hz')
  assert.is(eqHearSays(eqBand({ shape: 2, hz: 11000 })),
    'Hearing over 11 kHz')
})

test('the pill stands by its dot, and stays on the picture', (assert) => {
  const size = [600, 250]
  // Over the dot, centred on it, a little clear of its ring.
  assert.deepEqual(eqPillAt([300, 120], 80, size), [260, 76])
  // No room above: under it.
  assert.deepEqual(eqPillAt([300, 30], 80, size), [260, 50])
  // At either edge it stays on the picture, and still by the dot.
  assert.deepEqual(eqPillAt([10, 120], 80, size), [4, 76])
  assert.deepEqual(eqPillAt([595, 120], 80, size), [516, 76])
  // Wherever the dot is, the pill is within 20 of it and all on.
  Array.from({ length: 200 }, (_, i) => [(i * 37) % 600, (i * 91) % 250])
    .forEach(([px, py]) => {
      const [left, top] = eqPillAt([px, py], 120, size)
      assert.true(left >= 4 && left + 120 <= 596)
      assert.true(top >= 4 && top + 24 <= 246)
      const gap = Math.min(Math.abs(py - (top + 24)), Math.abs(top - py))
      assert.true(gap <= 20, `${px} ${py}: ${gap}`)
    })
})

test('a band made by a coil moves up and widens as its core fills', (assert) => {
  const near = (a, b, by = 0.02) => Math.abs(a - b) < by
  const bell = { shape: 0, hz: 1000, gain: 6, q: 2 }
  // At rest it is the plain band: its gain at its pitch, nothing far
  // off, and a core at rest is as easy to magnetise as it gets.
  assert.is(coilHardAt(0), 1)
  assert.true(near(coilBandDb(bell, 1000), 6))
  assert.true(near(coilBandDb(bell, 20), 0, 0.05))
  assert.true(near(coilBandDb(bell, 20000), 0, 0.05))
  // Full, its inductance is down to the floor: the pitch is up by
  // the root of how much harder the core is.
  const hard = coilHardAt(1)
  assert.true(near(hard, 1 / 0.15, 1e-9))
  const hzs = Array.from({ length: 400 }, (_, i) => 500 * 2 ** (i / 80))
  const peak = hzs.reduce((best, hz) =>
    (coilBandDb(bell, hz, hard) > coilBandDb(bell, best, hard) ? hz : best))
  assert.true(Math.abs(peak / (1000 * Math.sqrt(hard)) - 1) < 0.03, `${peak}`)
  // As tall there as it was, and wider: an octave off its top it is
  // further from nothing than the band at rest is an octave off its.
  assert.true(near(coilBandDb(bell, peak, hard), 6, 0.01))
  assert.true(coilBandDb(bell, 2 * peak, hard) > coilBandDb(bell, 2000) + 1)
  // A shelf keeps its lift far from its corner, however full.
  const shelf = { shape: 1, hz: 200, gain: 6, q: 0.71 }
  assert.true(near(coilBandDb(shelf, 10), 6, 0.1))
  assert.true(near(coilBandDb(shelf, 10, hard), 6, 0.1))
  // The window is the three levers of the core and not how much of
  // it bands share, which is a plugin's own.
  assert.deepEqual(TONES.coil.only, ['drive', 'size', 'iron'])
  assert.true(TONES.coil.characters.length >= 4)
  TONES.coil.characters.forEach(({ values }) => assert.deepEqual(
    Object.keys(values).sort(), ['coil_drive', 'coil_iron', 'coil_size']))
})

// The cases and their levels are the coil's own test's, which runs
// them (kit/dsp/src/inductor.rs): change one and change the other.
test('a narrow lift catches a note over it and lets go lower down', (assert) => {
  const near = (a, b, by = 0.1) => Math.abs(a - b) < by
  ;[
    [73.4, 12, 4, 100, 98, -21.4, -24.7],
    [73.4, 12, 4, 100, 110, -17.5, -21.5],
    [73.4, 18, 2.5, 100, 110, -17.4, -20.6],
    [200, 9, 6, 100, 266, -13, -18],
    [1000, 12, 4, 300, 1330, -8.4, -11.7]
  ].forEach(([hz, gain, q, size, note, catches, letsGo]) => {
    const coil = { drive: 0.7, size, iron: 0 }
    const held = coilHold({ shape: 0, hz, gain, q }, coil, note)
    assert.true(near(held.catches, catches), `${note}: ${held.catches}`)
    assert.true(near(held.letsGo, letsGo), `${note}: ${held.letsGo}`)
    assert.true(held.after > held.before + 0.4 * gain)
  })
})

test('a band that holds nothing says so', (assert) => {
  const bell = { shape: 0, hz: 73.4, gain: 12, q: 4 }
  const coil = { drive: 0.7, size: 100, iron: 0 }
  ;[
    [{ ...bell, q: 1 }, coil, 98],
    [{ ...bell, gain: -12 }, coil, 98],
    [{ ...bell, gain: 0 }, coil, 98],
    [bell, coil, 65],
    [bell, { ...coil, drive: 0 }, 98]
  ].forEach(([band, on, note]) =>
    assert.is(coilHold(band, on, note), null, JSON.stringify([band, on])))
})

test('driving a coil harder moves both of its levels down alike', (assert) => {
  const bell = { shape: 0, hz: 73.4, gain: 12, q: 4 }
  const [soft, hard] = [0.5, 1].map((drive) =>
    coilHold(bell, { drive, size: 100, iron: 0 }, 98))
  // Twice the drive is four times the push.
  const by = 20 * Math.log10(4)
  assert.true(Math.abs(soft.catches - hard.catches - by) < 0.1)
  assert.true(Math.abs(soft.letsGo - hard.letsGo - by) < 0.1)
})

test('a button over the picture stands where nothing is drawn', (assert) => {
  const size = [600, 250]
  const dot = (x, y) => [x - 14, y - 14, x + 14, y + 14]
  // Nothing in the way: the top right.
  assert.deepEqual(eqClear([], size), [564, 0])
  assert.deepEqual(eqClear([dot(300, 120)], size), [564, 0])
  // A dot, or the pill, in that corner: the top left.
  assert.deepEqual(eqClear([dot(580, 20)], size), [0, 0])
  assert.deepEqual(eqClear([[470, 6, 596, 30]], size), [0, 0])
  // Both top corners taken: down the right, clear of the pitches
  // written along the bottom.
  assert.deepEqual(eqClear([dot(580, 20), dot(10, 12)], size), [564, 198])
  assert.deepEqual(
    eqClear([dot(580, 20), dot(10, 12), dot(590, 210)], size), [0, 198])
  // Wherever it lands, nothing given is under it: bands thrown
  // anywhere, a thousand times.
  let seed = 7
  const dice = () => {
    seed = (seed * 1103515245 + 12345) % 2147483648
    return seed / 2147483648
  }
  const under = ([x, y], [l, t, r, b]) =>
    x < r && x + 36 > l && y < b && y + 36 > t
  Array.from({ length: 1000 }).forEach(() => {
    const rects = Array.from({ length: 3 }, () =>
      dot(dice() * 600, dice() * 250))
    const at = eqClear(rects, size)
    assert.false(rects.some((rect) => under(at, rect)))
  })
  // With something in every corner it takes the one with least.
  const crowded = [dot(580, 20), dot(10, 12), dot(590, 210), [0, 200, 8, 230]]
  assert.deepEqual(eqClear(crowded, size), [0, 198])
})

test('the panel says how many following bands are linear', (assert) => {
  const where = ' Each is set on its own Level view.'
  assert.is(eqLinearSays(0, 0), 'No band follows the level.' + where)
  assert.is(eqLinearSays(1, 1), 'The one that does is linear.' + where)
  assert.is(eqLinearSays(0, 1), 'The one that does is not linear.' + where)
  assert.is(eqLinearSays(0, 3), 'None of 3 are linear.' + where)
  assert.is(eqLinearSays(1, 3), '1 of 3 is linear.' + where)
  assert.is(eqLinearSays(2, 3), '2 of 3 are linear.' + where)
})

test('what a page keeps is found again', (assert) => {
  const held = {}
  const store = {
    getItem: (key) => held[key] ?? null,
    setItem: (key, value) => { held[key] = value }
  }
  assert.is(kept('Kit EQ: column', store), undefined)
  keep('Kit EQ: column', 'away', store)
  keep('Other: column', 'shown', store)
  assert.is(kept('Kit EQ: column', store), 'away')
  assert.is(kept('Other: column', store), 'shown')
  // A store that throws, or holds what is not ours, is an empty one.
  const broken = {
    getItem: () => { throw new Error('no') },
    setItem: () => { throw new Error('no') }
  }
  assert.is(kept('x', broken), undefined)
  keep('x', 1, broken)
  assert.is(kept('x', { getItem: () => 'not json' }), undefined)
  assert.is(kept('x', null), undefined)
})

test('a dot is drawn as the part of the sound its band works on', (assert) => {
  // What is filled, by what was asked of the pen: the ground first,
  // then the part.
  const drawn = (place) => {
    const calls = []
    const ctx = {
      beginPath: () => calls.push('begin'),
      closePath: () => {},
      arc: (...args) => calls.push(['arc', ...args.map((v) =>
        (typeof v === 'number' ? Math.round(v * 100) / 100 : v))]),
      fill: () => calls.push(`fill ${ctx.fillStyle}`),
      stroke: () => calls.push(`stroke ${ctx.strokeStyle}`)
    }
    eqDot(ctx, place, [50, 40], 8, 'ink', 'ground')
    return calls
  }
  const fills = (place) =>
    drawn(place).filter((c) => typeof c === 'string' && c !== 'begin')
  // Both sides: a disc.
  assert.deepEqual(fills(0), ['fill ground', 'fill ink'])
  // The left and the right: an edge all round and half of it filled,
  // the halves meeting top and bottom and going opposite ways round.
  assert.deepEqual(fills(1), ['fill ground', 'stroke ink', 'fill ink'])
  const half = (place) => drawn(place).filter(Array.isArray).pop()
  assert.deepEqual(half(1), ['arc', 50, 40, 8, 1.57, -1.57, false])
  assert.deepEqual(half(2), ['arc', 50, 40, 8, 1.57, -1.57, true])
  // The middle: the lens, filled. The sides: the disc with the lens
  // taken out of it.
  assert.deepEqual(fills(3), ['fill ground', 'stroke ink', 'fill ink'])
  assert.deepEqual(fills(4), ['fill ground', 'fill ink', 'fill ground'])
  // The lens is two arcs that meet at the dot's top and bottom.
  const lens = drawn(3).filter(Array.isArray).slice(-2)
  assert.is(lens[0][3], 10)
  assert.is(lens[0][1] + lens[1][1], 100)
})

test('a band\'s meter says how far it has moved', (assert) => {
  assert.is(eqMoved(0.5), 0)
  assert.is(eqMoved(undefined), 0)
  assert.true(Math.abs(eqMoved(0.5 - 5.2 / 60) + 5.2) < 1e-9)
  assert.is(eqMoved(1), 30)
})

test('where bands work on different parts each part has its own whole curve', (assert) => {
  const hzs = [60, 300, 1000, 8000]
  const parts = (bands) => eqParts(bands, eqLines(bands, hzs))
  const said = (bands) => parts(bands).map(({ place }) => EQ_PLACES[place])
  const both = eqBand({ hz: 1000, gain: 6 })
  const mid = eqBand({ hz: 300, gain: -4, place: 3 })
  const side = eqBand({ hz: 60, gain: 5, place: 4 })
  const left = eqBand({ hz: 8000, gain: 3, place: 1 })
  const cases = [
    [[], ['Both']],
    [[both], ['Both']],
    [[both, mid], ['Mid', 'Side']],
    [[both, left], ['Left', 'Right']],
    [[left, side], ['Left', 'Right', 'Mid', 'Side']],
    // The same on each half is the same for all of it.
    [[mid, { ...mid, place: 4 }], ['Both']],
    [[left, { ...left, place: 2 }, side], ['Mid', 'Side']],
    // One that is off, or does nothing, parts nothing.
    [[both, { ...mid, on: false }], ['Both']],
    [[both, { ...mid, gain: 0 }], ['Both']]
  ]
  cases.forEach(([bands, want]) => assert.deepEqual(said(bands), want))

  // Each is the bands on that part with those on both, and no other's.
  const [middle, sides] = parts([both, mid, side])
  hzs.forEach((hz, i) => {
    const near = (a, b) => assert.true(Math.abs(a - b) < 1e-9, `${a} ${b}`)
    near(middle.db[i], eqDb(both, hz) + eqDb(mid, hz))
    near(sides.db[i], eqDb(both, hz) + eqDb(side, hz))
  })
  // What is the same on the left and the right is in the middle too.
  const [m] = parts([left, { ...left, place: 2 }, side])
  assert.true(Math.abs(m.db[3] - eqDb(left, 8000)) < 1e-9)
})

test('the name of a curve stands where it is furthest from the others', (assert) => {
  const flat = [0, 0, 0, 0, 0, 0]
  const bump = [0, 0, 0, 9, 2, 0]
  // Which column, and over its curve or under it.
  assert.deepEqual(eqNamesAt([flat, bump]), [[3, -1], [3, 1]])
  // Somewhere something else is drawn is passed over.
  assert.deepEqual(eqNamesAt([flat, bump], (k, i) => i !== 3),
    [[4, -1], [4, 1]])
  assert.deepEqual(eqNamesAt([flat, bump], () => false), [null, null])
})

test('bands moved together keep how far apart they are', (assert) => {
  const hz = { lo: 10, hi: 30000, skew: 4 }
  const gain = { lo: -30, hi: 30, skew: 1 }
  const cases = [
    // Pitches by the same ratio, so the distance heard is the same.
    ['up an octave', hz, [100, 1000], 100, 200, [200, 2000]],
    ['from one not among them', hz, [100, 1000], 50, 25, [50, 500]],
    // Gains by the same dB.
    ['up 3 dB', gain, [-2, 5], 5, 8, [1, 8]],
    // One at the end of its range stops them all.
    ['past the top', hz, [1000, 20000], 1000, 4000, [1500, 30000]],
    ['past the bottom', gain, [-28, 5], 5, -5, [-30, 3]],
    ['none', gain, [], 5, 8, []]
  ]
  cases.forEach(([said, row, froms, from, to, want]) =>
    eqShifted(row, froms, from, to).forEach((v, i) =>
      assert.true(Math.abs(v - want[i]) < 1e-6, `${said}: ${v}`)))
})

test('a box drawn on the picture holds the bands whose dots are in it', (assert) => {
  const bands = [
    eqBand({ hz: 200, gain: 6 }), eqBand({ hz: 2000, gain: -6 }),
    eqBand({ hz: 2000, gain: 6 }), eqBand({ hz: 2000, on: false })
  ]
  const inside = (from, to) => eqInBox(bands, 21, from, to, [300, 200])
  assert.deepEqual(inside([0, 0], [300, 200]), [0, 1, 2])
  // Drawn either way round.
  assert.deepEqual(inside([300, 100], [150, 0]), [2])
  assert.deepEqual(inside([0, 0], [20, 20]), [])
})

test('the sound in an equaliser goes as quickly as a person chose', (assert) => {
  // Quick: up at once, and down no faster than the eye follows.
  assert.is(eqGoes('Quick', 0.2, 0.8, 0.03), 0.8)
  assert.is(eqGoes('Quick', 0.8, 0.2, 0.03), 0.77)
  // The slower, the less of the way it goes in the same time.
  const by = (pace) => eqGoes(pace, 0, 1, 0.1)
  assert.true(by('Medium') > by('Slow') && by('Slow') > 0)
  // However many times it is drawn in that time.
  const twice = eqGoes('Slow', eqGoes('Slow', 0, 1, 0.05), 1, 0.05)
  assert.true(Math.abs(twice - by('Slow')) < 1e-9)
  // The first there is of it stands where it is.
  assert.is(eqGoes('Slow', undefined, 0.6, 0.1), 0.6)
})

test('a pitch is said as a note, which can be typed as it is said', (assert) => {
  const cases = [
    [440, 'A4'], [261.63, 'C4'], [41.2, 'E1'], [220, 'A3'],
    [2400, 'D7 +37'], [450, 'A4 +39'], [430, 'A4 -40'], [20, 'D#0 +49'],
    [415.3, 'G#4']
  ]
  cases.forEach(([hz, want]) => {
    assert.is(eqNote(hz), want)
    const back = noteHz(want.toLowerCase().replace(' ', ''))
    assert.true(Math.abs(1200 * Math.log2(back / hz)) < 2, want)
  })
})

test('the keys of the piano stand at their own pitches', (assert) => {
  const keys = eqKeys()
  const at = (hz) => keys.filter(({ from, to }) =>
    eqAcross(hz) >= from && eqAcross(hz) < to)
  // A black key lies over two white ones, which leave no gap.
  assert.deepEqual(at(440).map(({ black }) => black), [false])
  assert.is(at(440)[0].name, 'A4')
  assert.true(at(466.16).some(({ name }) => name === 'A#4'))
  const white = keys.filter(({ black }) => !black)
  white.slice(1).forEach(({ from }, i) =>
    assert.true(Math.abs(from - white[i].to) < 1e-9))
  assert.is(white[0].from, 0)
  assert.is(white.at(-1).to, 1)
  // Seven white and five black to an octave.
  assert.is(keys.filter(({ name }) => /4$/.test(name)).length, 12)
  assert.is(keys.filter(({ name, black }) => black && /4$/.test(name)).length,
    5)
})

test('a key of the piano is found where it is drawn, the black over the white', (assert) => {
  const keys = eqKeys()
  const across = (hz) => eqAcross(hz)
  // By how far down the keys it is: over A#4, and under it.
  assert.is(eqKeyAt(keys, across(466.16), 0.2), 70)
  assert.true([69, 71].includes(eqKeyAt(keys, across(466.16), 0.9)))
  assert.is(eqKeyAt(keys, across(440), 0.2), 69)
  assert.is(eqKeyAt(keys, across(440), 0.9), 69)
  assert.is(eqKeyAt(keys, 0, 0.9), keys.find(({ black }) => !black).midi)
  assert.is(eqKeyAt(keys, 1.2, 0.9), null)
})

test('what is gathered of a sound is the most it was at each pitch', (assert) => {
  assert.deepEqual(eqMost([-60, null, -20], [-40, -50, -30]), [-40, -50, -20])
  assert.deepEqual(eqMost([null, -9], [null, null]), [null, -9])
  // Nothing before it, or read another way: it begins with this.
  assert.deepEqual(eqMost(undefined, [-3]), [-3])
  assert.deepEqual(eqMost([-1, -2], [-3]), [-3])
})

test('a level set once is by all that was heard, the loud of it most', (assert) => {
  const heard = (...all) => all.map((both, at) => ({ at, both }))
  assert.is(onceDb([]), 0)
  assert.true(Math.abs(onceDb(heard([-20, -14], [-20, -14])) + 6) < 1e-9)
  const db = onceDb(heard([-10, -13], [-50, -30]))
  assert.true(Math.abs(db - 3) < 0.1, `${db} dB`)
})

test('the peaks of a sound are where it stands clear of what is round it', (assert) => {
  const step = (hz) => Math.round(eqAcross(hz) * 160 - 0.5)
  const levels = Array.from({ length: 160 }, () => -60)
  const note = (hz, db, beside = db - 10) => {
    levels[step(hz)] = db
    levels[step(hz) - 1] = levels[step(hz) + 1] = beside
  }
  note(110, -20)
  note(440, -30)
  note(3000, -57)
  const found = eqPeaks(levels)
  assert.is(found.length, 2, 'three dB is no peak')
  found.forEach(({ hz }, i) => {
    const off = 12 * Math.log2(hz / [110, 440][i])
    assert.true(Math.abs(off) < 0.5, `${off} semitones off`)
  })
  assert.is(found[0].db, -20)
  // A bell to take it down is as wide as it stands: broader, a lower Q.
  const narrow = found[1].q
  note(440, -20, -22)
  levels[step(440) + 2] = levels[step(440) - 2] = -34
  const broad = eqPeaks(levels)[1].q
  assert.true(narrow > broad && broad > 2 && narrow <= 12, `${narrow} ${broad}`)
  note(440, -30)
  levels[step(440) + 2] = levels[step(440) - 2] = -60
  // Louder on one side, it is toward that side.
  levels[step(440) + 1] = -33
  assert.true(eqPeaks(levels)[1].hz > found[1].hz)
  // The loudest are kept where there are many, and silence has none.
  assert.deepEqual(eqPeaks(levels, 1).map(({ db }) => db), [-20])
  assert.deepEqual(eqPeaks(levels.map(() => null)), [])
  assert.deepEqual(eqPeaks(undefined), [])
})

test('the phase pill says how the equaliser runs and what it costs', (assert) => {
  assert.is(eqPhaseSays(0, 85), 'As filters')
  assert.is(eqPhaseSays(2, 85), 'Linear, 85 ms')
  assert.is(eqPhaseSays(1, 85), 'Analog, 1 ms')
  assert.is(eqPhaseSays(2, 1500), 'Linear, 1.5 s')
  assert.is(eqPhaseSays(2, 1500, true), 'Linear, 1.6 s')
  assert.deepEqual(['85 ms', '1.5 s', '0'].map(eqLengthMs), [85, 1500, 0])
  // A render's length is heard only where a render is what is played, and
  // never makes it shorter.
  const lates = [
    [['170 ms', '1.5 s', false], 170],
    [['170 ms', '1.5 s', true], 1500],
    [['680 ms', '340 ms', true], 680],
    [['170 ms', 'As set', true], 170],
    [['170 ms', undefined, true], 170]
  ]
  lates.forEach(([given, want]) => assert.is(eqLateMs(...given), want))
  // Where only the bands from a pitch up are linear.
  assert.is(eqPhaseSays(2, 85, false, 1, 500), 'Mixed, 85 ms')
  assert.is(eqPhaseSays(0, 85, false, 1, 500), 'As filters')
  // By how far ahead a band hears, which linear phase has already.
  const ahead = (how, stands) => eqPhaseSays(how, 85, stands, 1, 0, 20)
  assert.is(ahead(0), 'As filters, 20 ms')
  assert.is(ahead(1), 'Analog, 20 ms')
  assert.is(ahead(2), 'Linear, 85 ms')
  assert.is(ahead(0, true), 'As filters, 120 ms')
  assert.is(eqPhaseSays(1, 85, true), 'Analog, 101 ms')
  assert.is(eqPhaseSays(0, 85, true), 'As filters, 100 ms')
  assert.is(eqPhaseSays(2, 85, true), 'Linear, 185 ms')
  assert.is(eqPhaseSays(0, 85, true, 0), 'As filters, 50 ms')
  assert.is(eqPhaseSays(2, 85, true, 2), 'Linear, 275 ms')
})

test('a plugin\'s page and its own side have words of their own', async (
  assert
) => {
  await onPage([], async (tab) => {
    await tab.evaluate(`(() => {
      window.heard = []
      window.stop = window.kit.onSide((said) => window.heard.push(said))
      window.kit.tellSide({ edit: [1, 2, 3] })
    })()`)
    // To the host as the plugin's own, whatever it holds.
    assert.deepEqual(await posted(tab), [
      { type: 'side', data: { edit: [1, 2, 3] } }
    ])
    // What the side says reaches whoever asked, and is no part of
    // the settings.
    const before = await tab.evaluate('JSON.stringify(window.kit.store.get())')
    await tab.evaluate(
      'window.kit.receive({ type: "side", data: { plan: "made" } }) ?? true')
    assert.deepEqual(
      await tab.evaluate('window.heard'), [{ plan: 'made' }])
    assert.is(
      await tab.evaluate('JSON.stringify(window.kit.store.get())'), before)
    // And no more once it has stopped listening.
    await tab.evaluate('window.stop() ?? true')
    await tab.evaluate(
      'window.kit.receive({ type: "side", data: 2 }) ?? true')
    assert.deepEqual(await tab.evaluate('window.heard'), [{ plan: 'made' }])
  })
})

test('a meter says the words the plugin\'s side gives it, then its number', async (
  assert
) => {
  const value = '.kit-meter[data-key="level"] .kit-value'
  const says = `document.querySelector('${value}').textContent`
  const tell = (msg) =>
    `window.kit.receive(${JSON.stringify(msg)}) ?? true`
  const reading = (level, text) =>
    ({ type: 'meters', levels: [level, 0.5], levelTexts: [text, '-30 dB'] })
  await onPage([], async (tab) => {
    await tab.evaluate(tell(reading(0.7, '-6 dB')))
    assert.is(await tab.evaluate(says), '-6 dB')
    // Named with no new reading: it shows at once, and only there.
    await tab.evaluate(tell({ type: 'says', texts: { level: 'A3 +12c' } }))
    assert.is(await tab.evaluate(says), 'A3 +12c')
    assert.is(await tab.evaluate(
      'document.querySelector(\'.kit-meter[data-key="input"] .kit-value\')' +
      '.textContent'), '-30 dB')
    // A quieter reading under a held peak does not bring the number
    // back, and a new name follows.
    await tab.evaluate(tell(reading(0.6, '-12 dB')))
    assert.is(await tab.evaluate(says), 'A3 +12c')
    await tab.evaluate(tell({ type: 'says', texts: { level: 'B3 -4c' } }))
    assert.is(await tab.evaluate(says), 'B3 -4c')
    // Given back its number, it says the one it has now.
    await tab.evaluate(tell({ type: 'says', texts: {} }))
    await tab.evaluate(tell(reading(0.9, '-3 dB')))
    assert.is(await tab.evaluate(says), '-3 dB')
    // A name for a meter there is not harms nothing.
    await tab.evaluate(tell({ type: 'says', texts: { nothing: 'x' } }))
    assert.is(await tab.evaluate(says), '-3 dB')
  })
})

test('only a theme of plain colours under names the page knows is taken', (
  assert
) => {
  const dusk = {
    name: 'Dusk',
    base: 'dark',
    vars: {
      '--chosen': '#C86BFF',
      '--glow': '0 0 18px rgba(200, 107, 255, 0.55)',
      '--ink': 'red',
      '--sheet': '#1D1813; background: url(x)',
      '--font': '#000000',
      '--glow-2': '0 0 1px rgba(0, 0, 0, 1)'
    }
  }
  const told = {
    themes: [
      dusk,
      { name: 'No base', vars: {} },
      { name: '', base: 'dark' },
      { name: 'x'.repeat(33), base: 'dark' },
      { name: 7, base: 'dark' },
      { name: 'Bare', base: 'light' },
      null
    ]
  }

  assert.deepEqual(themesFrom(told), [
    {
      name: 'Dusk',
      base: 'dark',
      vars: {
        '--chosen': '#C86BFF',
        '--glow': '0 0 18px rgba(200, 107, 255, 0.55)'
      }
    },
    { name: 'Bare', base: 'light', vars: {} }
  ])
  assert.deepEqual(themesFrom({}), [])
  assert.deepEqual(themesFrom({ themes: 'Dusk' }), [])
  const odd = ['0 0 18px red', '0 0 18px rgba(1, 2, 3, 0.5), 0 0 9px #fff',
    'inset 0 0 18px rgba(1, 2, 3, 0.5)', '0 0 18px rgba(1,2,3,.5) url(x)']
  odd.forEach((glow) => assert.deepEqual(themesFrom({
    themes: [{ name: 'G', base: 'dark', vars: { '--glow': glow } }]
  })[0].vars, {}, glow))
})

test('a theme chosen by name is drawn when there is one, else ours', (
  assert
) => {
  const dusk = { name: 'Dusk', base: 'dark', vars: { '--chosen': '#C86BFF' } }
  const ours = (base) => ({ name: null, base, vars: {} })

  assert.deepEqual(lookFor('Dusk', [dusk], true), dusk)
  assert.deepEqual(lookFor('Dusk', [], true), ours('light'))
  assert.deepEqual(lookFor('Dusk', [], false), ours('dark'))
  assert.deepEqual(lookFor('light', [dusk], false), ours('light'))
  assert.deepEqual(lookFor(null, [dusk], false), ours('dark'))
  // A product that ships Dusk as its own opens in it until told.
  assert.deepEqual(lookFor(null, [dusk], true, 'Dusk'), dusk)
  assert.deepEqual(lookFor('Gone', [dusk], true, 'Dusk'), dusk)
  assert.deepEqual(lookFor('dark', [dusk], true, 'Dusk'), ours('dark'))
  assert.deepEqual(lookFor(null, [], true, 'Dusk'), ours('light'))
})

test('a theme of a person\'s own is put on, followed and taken off', async (
  assert
) => {
  const root = 'document.documentElement'
  const chosen = `${root}.style.getPropertyValue('--chosen')`
  const dusk = {
    name: 'Dusk',
    base: 'dark',
    vars: { '--chosen': '#C86BFF', '--ink': 'url(x)' }
  }
  const tell = (msg) => `window.kit.receive(${JSON.stringify(msg)}) ?? true`
  await onPage([], async (tab) => {
    // Chosen in another editor before this page knows the theme.
    await tab.evaluate(tell({ type: 'choices', values: { theme: 'Dusk' } }))
    assert.is(await tab.evaluate(`${root}.dataset.look ?? null`), null)
    await tab.evaluate(tell({ type: 'themes', themes: [dusk], refused: [] }))
    assert.is(await tab.evaluate(`${root}.dataset.look`), 'Dusk')
    assert.is(await tab.evaluate(`${root}.dataset.theme`), 'dark')
    assert.is(await tab.evaluate(chosen), '#C86BFF')
    assert.is(await tab.evaluate(`${root}.style.getPropertyValue('--ink')`), '')
    // Its file taken away while the page is open.
    await tab.evaluate(tell({ type: 'themes', themes: [], refused: [] }))
    assert.is(await tab.evaluate(`${root}.dataset.look ?? null`), null)
    assert.is(await tab.evaluate(chosen), '')
    // And one of ours chosen over it leaves nothing of it behind.
    await tab.evaluate(tell({ type: 'themes', themes: [dusk], refused: [] }))
    await tab.evaluate(tell({ type: 'choices', values: { theme: 'light' } }))
    assert.is(await tab.evaluate(`${root}.dataset.theme`), 'light')
    assert.is(await tab.evaluate(chosen), '')
  })
})

test('what was left out is said in plain words of a size, or not at all', (
  assert
) => {
  const told = {
    refused: [
      { file: 'a.json', why: 'it is not JSON' },
      { file: 'x'.repeat(100), why: 'y'.repeat(300) },
      { file: 'no-why.json' },
      { file: 7, why: 'odd' },
      null
    ],
    folder: '/home/me/themes'
  }
  const { refused, folder } = leftFrom(told)

  assert.is(folder, '/home/me/themes')
  assert.deepEqual(refused[0], { file: 'a.json', why: 'it is not JSON' })
  assert.deepEqual(refused.map(({ file, why }) => [file.length, why.length]),
    [[6, 14], [64, 200]])
  assert.deepEqual(leftFrom({}), { refused: [], folder: '', standing: '' })
  assert.deepEqual(leftFrom({ refused: 'all', folder: 7, default: 7 }),
    { refused: [], folder: '', standing: '' })
  assert.is(leftFrom({ default: 'Dusk' }).standing, 'Dusk')
  assert.is(leftFrom({ default: 'x'.repeat(40) }).standing.length, 32)
})

test('a product opens in the theme it ships until a person chooses', async (
  assert
) => {
  const root = 'document.documentElement'
  const house = { name: 'House', base: 'dark', vars: { '--chosen': '#C86BFF' } }
  const tell = (msg) => `window.kit.receive(${JSON.stringify(msg)}) ?? true`
  const told = { type: 'themes', themes: [house], refused: [], default: 'House' }
  await onPage([], async (tab) => {
    // As on a machine where nothing has been chosen yet.
    await tab.evaluate('localStorage.removeItem("kit-theme") ?? true')
    await tab.evaluate(tell(told))
    assert.is(await tab.evaluate(`${root}.dataset.look`), 'House')
    // Chosen otherwise, here or in another editor, it is as chosen.
    await tab.evaluate(tell({ type: 'choices', values: { theme: 'light' } }))
    assert.is(await tab.evaluate(`${root}.dataset.look ?? null`), null)
    assert.is(await tab.evaluate(`${root}.dataset.theme`), 'light')
    // And told to follow again, it is the product's own once more.
    await tab.evaluate(tell({ type: 'choices', values: { theme: 'system' } }))
    assert.is(await tab.evaluate(`${root}.dataset.look`), 'House')
  })
})

test('the look is apart from the elements that wear it', (assert) => {
  const read = (name) =>
    readFileSync(join(import.meta.dirname, name), 'utf8')
  const [look, elements, page] = ['look.css', 'kit.css', 'index.html'].map(read)
  // What a rule is for, without what it sets or any comment.
  const rules = (css) => css.replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\{[^}]*\}/g, '\n').split('\n')
    .map((line) => line.trim()).filter(Boolean)
  // The look is said of the page as a whole, and of the glass where a
  // level's zones read as they do in the dark: no element is styled.
  const wide = /^:root(\[data-(theme|density)='\w+'\])?(, \.kit-glass)?$/
  rules(look).forEach((rule) => assert.true(wide.test(rule), rule))
  // Each name a theme may set, and what density changes, is set there
  // and nowhere at the root of the elements' sheet.
  const names = ['--font', '--ground', '--sheet', '--ink', '--soft',
    '--touch', '--glass', '--g-ink', '--chosen', '--glow', '--z-green',
    '--num', '--target', '--gap', '--pad']
  const roots = [...elements.matchAll(/^:root[^{]*\{([^}]*)\}/gm)]
    .map((m) => m[1]).join('\n')
  names.forEach((name) => {
    assert.true(look.includes(`  ${name}: `), `look.css sets ${name}`)
    assert.false(roots.includes(`${name}: `), `kit.css sets ${name}`)
  })
  // The kit's own page takes the look first, then its elements.
  const at = (href) => page.indexOf(`href="kit/${href}"`)
  assert.true(at('look.css') > 0 && at('look.css') < at('kit.css'))
})

test('readings that carry their time are swept across at a steady speed', (
  assert
) => {
  // Higher is nearer the top: a value of 1 is drawn at 0, 0 at 100.
  const y = (value) => 100 - value * 100
  const at = (opts) => ({ now: 10, head: 200, speed: 50, y, ...opts })
  const cases = [
    ['nothing heard', [], at(), { lines: [], tip: null }],
    ['the newest sits at the head, older ones run left',
      [{ at: 9, value: 0 }, { at: 10, value: 1 }], at(),
      { lines: [[[150, 100], [200, 0]]], tip: [200, 0] }],
    ['a reading that is no reading breaks the line',
      [{ at: 8, value: 0.5 }, { at: 9, value: null }, { at: 10, value: 0.5 }],
      at(), { lines: [[[100, 50]], [[200, 50]]], tip: [200, 50] }],
    ['with nothing at the last reading there is no tip',
      [{ at: 9, value: 0.5 }, { at: 10, value: null }], at(),
      { lines: [[[150, 50]]], tip: null }],
    ['what has run off the left edge is gone, and the line starts again',
      [{ at: 5, value: 0.5 }, { at: 9.5, value: 0.5 }], at(),
      { lines: [[[175, 50]]], tip: [175, 50] }],
    // Between two readings the clock still moves: the same readings a
    // moment later are all further left.
    ['drawn later, with nothing new, it has all moved on',
      [{ at: 9, value: 0 }, { at: 10, value: 1 }], at({ now: 10.5 }),
      { lines: [[[125, 100], [175, 0]]], tip: [175, 0] }]
  ]
  cases.forEach(([name, readings, opts, want]) =>
    assert.deepEqual(sweep(readings, opts), want, name))
})

test('a reading is placed at the moment it was read, not when it came', (
  assert
) => {
  const readings = makeReadings(4)
  // Read a thirtieth of a second apart by the host side's clock, and
  // come late by as much as another reading.
  const cases = [[1000, 51.02], [1033, 51.033], [1067, 51.1], [1100, 51.13]]
  cases.forEach(([told, now], i) => readings.hear([i / 4], told, now))
  const at = readings.all().slice(1).map((one) => one.at.toFixed(3))
  assert.deepEqual(at, ['51.033', '51.067', '51.100'])
  // Never back past the one before it.
  const all = readings.all()
  assert.true(all.every((one, i) => !i || one.at >= all[i - 1].at))
})

test('a level that stood holds, and sound that stopped is a break', (assert) => {
  const readings = makeReadings(4)
  readings.hear([0.2], 0, 10)
  readings.hear([0.8], 2000, 12)
  // Nothing was said for two seconds, as nothing moved: no slope.
  assert.deepEqual(readings.all().map(({ at, value }) =>
    [Number(at.toFixed(2)), value[0]]), [[10, 0.2], [11.97, 0.2], [12, 0.8]])

  readings.hear([0.5], 3000, 13, false)
  const { lines } = sweep(heardTo(readings.all(), 13.5, 4).map(
    ({ at, value }) => ({ at, value: value && value[0] })),
  { now: 13.5, head: 400, speed: 100, y: (v) => v })
  assert.is(lines.length, 2)
  // The last one holds until now.
  assert.deepEqual(lines.at(-1), [[350, 0.5], [400, 0.5]])
})

test('a picture has what it is wide enough for, and a little past its edge', (
  assert
) => {
  const readings = [1, 2, 3, 6].map((at) => ({ at, value: [at] }))
  assert.deepEqual(heardTo(readings, 6.2, 4).map((r) => r.at), [2, 3, 6, 6.2])
  assert.deepEqual(heardTo([], 6, 4), [])
})

test('other sounds are drawn one, some or none at a time, and never one twice', (
  assert) => {
  const all = (...peers) => peers.map((peer) => ({ peer }))
  const cases = [
    [all(), { peer: '1' }, all('1')],
    [all('1', '2'), { peer: '3' }, all('3')],
    [all('1'), { peer: '2', more: true }, all('1', '2')],
    [all('1'), { peer: '1', more: true }, all('1')],
    [all('1', '2', '3', '4'), { peer: '5', more: true },
      all('1', '2', '3', '4')],
    [all('1', '2', '3'), { less: 1 }, all('1', '3')],
    [all('1', '2'), { peer: null }, all()]
  ]
  cases.forEach(([was, msg, is]) =>
    assert.deepEqual(besideAsked(was, msg), is, JSON.stringify(msg)))
})

test('what a new one starts with is told beside what this one follows', (
  assert
) => {
  const ways = (map, starts, presses = []) =>
    startsWith({ map, starts, presses })?.ways.length ?? 0
  // [follows, starts with, those pressed, how many ways there are on]
  const cases = [
    [{}, {}, [], 0],
    [{ 4: 20 }, {}, [], 1],
    [{ 4: 20 }, { 4: [20, false] }, [], 1],
    [{ 4: 20 }, { 4: [20, true] }, [4], 1],
    [{ 4: 20 }, { 4: [20, true] }, [], 3],
    [{ 4: 21 }, { 4: [20, false] }, [], 3],
    [{ 5: 20 }, { 4: [20, false] }, [], 3],
    [{}, { 4: [20, false] }, [], 2]
  ]
  cases.forEach(([map, starts, presses, want]) =>
    assert.is(ways(map, starts, presses), want))
  // A host from before says nothing of it.
  assert.is(startsWith({ map: { 4: 20 } }), null)
  assert.is(startsWith(null), null)
})

test('steps are kept as plain data, a product\'s own by its name', (assert) => {
  const put = () => {}
  const lost = () => {}
  const names = new Map([[put, 'chain']])
  const nameOf = (fn) => names.get(fn)
  const putOf = (name) => name === 'chain' ? put : undefined
  const one = { index: 1, before: 0, after: 0.5 }
  const own = { before: { a: 1 }, after: { a: 2 }, put }
  const history = {
    past: [one, { batch: [{ ...one, index: 2 }, own] }, own],
    future: [{ before: 1, after: 2, put: lost }, one]
  }
  const back = (kept, from = putOf) =>
    unpacked(JSON.parse(JSON.stringify(kept)), from)
  // One with no name of its own cannot be brought back, and is not kept.
  assert.deepEqual(back(packed(history, nameOf)),
    { past: history.past, future: [one] })
  assert.deepEqual(back(packed(history, nameOf), () => undefined),
    { past: [one, { ...one, index: 2 }], future: [one] })
  assert.deepEqual(unpacked(undefined, putOf), { past: [], future: [] })

  // By their ids, for a build that has them in another order, or no
  // longer has one.
  const ids = [7, 8, 9]
  const byId = packed(history, nameOf, Infinity, (index) => ids[index])
  const later = [9, 6, 8]
  assert.deepEqual(unpacked(byId, putOf, (id) => later.indexOf(id)), {
    past: [{ ...one, index: 2 }, { batch: [{ ...one, index: 0 }, own] }, own],
    future: [{ ...one, index: 2 }]
  })
  assert.deepEqual(unpacked(byId, putOf, (id) => [9].indexOf(id)), {
    past: [{ batch: [{ ...one, index: 0 }, own] }, own],
    future: []
  })

  // The oldest go first where there is too much to keep.
  const many = {
    past: Array.from({ length: 100 }, (_, index) => ({ ...one, index })),
    future: []
  }
  const some = packed(many, nameOf, 1000)
  assert.true(JSON.stringify(some).length <= 1000)
  assert.deepEqual(some.past.at(-1), [{ ...one, index: 99 }])
  assert.deepEqual(packed({ past: [], future: many.past }, nameOf, 1000),
    NO_HISTORY)
})

test('a header folds by the fewest steps that make it fit', (assert) => {
  // [the fewest steps it fits at, how many there are, what is folded]
  const cases = [[0, 3, 0], [1, 3, 1], [3, 3, 3], [5, 3, 3], [0, 0, 0]]
  cases.forEach(([needs, count, want]) =>
    assert.is(foldsFor((n) => n >= needs, count), want, `${needs} of ${count}`))
  // Each step is tried once, in order, and no further than needed.
  const tried = []
  foldsFor((n) => tried.push(n) && n >= 2, 3)
  assert.deepEqual(tried, [0, 1, 2])
})

test('one menu stands for both lists of ways to make sides', (assert) => {
  const [smear, echo, turn, room] = [0, 2, 3, 4]
  const cases = [
    [[smear, 0], smear], [[echo, 0], echo], [[echo, 1], turn],
    [[smear, 2], room],
    // A place kept for later is whatever the first says.
    [[echo, 3], echo]
  ]
  cases.forEach(([[by, further], want]) =>
    assert.is(sidesChosen(3, by, further), want, `${by} ${further}`))
  assert.deepEqual(sidesMoves(3, echo, 0), { by: 2, further: 0 })
  assert.deepEqual(sidesMoves(3, turn, 1), { by: 1, further: 1 })
  assert.deepEqual(sidesMoves(3, room, 1), { by: 1, further: 2 })
})
