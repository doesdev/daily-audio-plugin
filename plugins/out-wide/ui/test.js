// The page's own sums, with the same numbers as tests/sound.rs where
// the sound does them too.

import test from 'mvt'
import {
  COLUMNS, closedBy, columnsOf, modelled, said, strayShare, wideSaid,
  widthFor
} from './wide.js'

const near = (a, b, by = 1e-9) => Math.abs(a - b) <= by

test('the widths are where the plugin puts them', (assert) => {
  const shares = [[3, 4, 0], [7, 4, 0.5], [10, 4, 1], [5, 4, 0.0740741]]
  shares.forEach(([stray, margin, want]) =>
    assert.true(near(strayShare(stray, margin), want, 1e-4)))
  assert.true(near(widthFor(0, 80, 10, 4), 0.8, 1e-4))
  assert.true(near(widthFor(20, 80, 7, 4), 0.5, 1e-4))
  assert.true(near(widthFor(30, 90, 0, 4), 0.3, 1e-4))
  assert.true(near(closedBy(300, 300), 0.950213, 1e-4))
  assert.true(near(closedBy(0, 300), 0, 1e-6))
})

test('the page\'s own bar opens only where it strays', (assert) => {
  const cells = modelled({ usual: 0, strays: 80, margin: 6, close: 300 })
  assert.is(cells.length, COLUMNS)
  assert.true(near(cells[2].wide, 0), 'the downbeat stays in the middle')
  const fill = cells[Math.round(13.6 * COLUMNS / 16)]
  assert.true(near(fill.wide, 0.8, 1e-3), `the fill: ${fill.wide}`)
  const after = cells[Math.round(15.5 * COLUMNS / 16)]
  assert.true(after.wide < 0.8 && after.wide > 0, 'closing after it')
})

test('a slower close stays open longer', (assert) => {
  const of = (close) => modelled({ usual: 0, strays: 80, margin: 6, close })
  const k = Math.round(15.5 * COLUMNS / 16)
  assert.true(of(2000)[k].wide > of(50)[k].wide)
})

test('a picture from the plugin is read as columns', (assert) => {
  const told = {
    columns: Array.from({ length: COLUMNS }, () => [-12, -10, 0.5])
  }
  const cells = columnsOf(told, 0.5)
  assert.is(cells.length, COLUMNS)
  assert.is(cells[0].wide, 0.5)
  assert.true(cells[0].reached)
  assert.false(cells[COLUMNS - 1].reached)
})

test('what it says', (assert) => {
  assert.is(said(null), 'Nothing heard yet: a bar shown')
  assert.is(said({ stopped: true }), 'The song is stopped')
  assert.is(said({ rounds: 0 }), 'Listening: the first time round')
  assert.is(said({ rounds: 3 }), 'What is usual, heard 3 times')
  assert.is(wideSaid(0, 0), 'As usual, 0% wide')
  assert.is(wideSaid(0.8, 0), 'Opened to 80%')
})
