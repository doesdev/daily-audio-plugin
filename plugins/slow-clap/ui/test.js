// The page's own sums, with the same numbers as tests/sound.rs where
// the sound does them too.

import test from 'mvt'
import {
  crowd, heard, levelAgo, massed, ordinal, places, said, share
} from './crowd.js'

const near = (a, b, by = 1e-6) => Math.abs(a - b) <= by
const RULE = {
  voices: 8,
  rounds: 12,
  scatter: 0.7,
  pull: 0.6,
  pace: 0.02,
  lead: 0.2,
  camps: 1
}

test('the crowd is where the sound puts it', (assert) => {
  const made = crowd({ ...RULE, voices: 5, pull: 0.5, camps: 2 })
  const first = [0.1147524, -0.1526238, 0.28, 0.0126238, -0.2547524]
  const last = [0.2450454, -0.1465, 0.2771612, -0.1554143, -0.1464027]
  assert.true(first.every((x, v) => near(x, made[0].off[v])))
  assert.true(last.every((x, v) => near(x, made[7].off[v])))
  assert.true(near(made[7].step, 0.8458059))
  assert.true(near(places(5)[0], 0.1206388))
})

test('a round is shared out as the sound shares it', (assert) => {
  const apart = Array.from({ length: 8 }, (_, v) => v * 0.1)
  assert.true(near(share(Array(8).fill(0), 400), 1 / 8))
  assert.true(near(share(apart, 1000), 1 / Math.sqrt(8)))
})

test('claps are heard when and where the crowd says', (assert) => {
  const rounds = crowd({ ...RULE, scatter: 0, pace: 0, rounds: 3 })
  const asked = { beatMs: 400, first: -6, fall: -6, width: 0, gather: 0 }
  const all = heard(rounds, asked)
  assert.is(all.length, 24)
  const one = massed(all, 0.01)
  assert.deepEqual(one.map((c) => Math.round(c.at)), [1, 2, 3])
  assert.true(near(one[0].left, 10 ** (-6 / 20), 1e-9))
  assert.true(near(one[1].right, 10 ** (-12 / 20), 1e-9))
})

test('gathering brings a round in step to the middle', (assert) => {
  const rounds = crowd(RULE)
  const asked = { beatMs: 400, first: 0, fall: 0, width: 1, gather: 1 }
  const apart = (k) => heard(rounds, asked).filter((c) => c.round === k)
    .reduce((most, c) => Math.max(most, Math.abs(c.left - c.right)), 0)
  assert.true(apart(0) > 0.2)
  assert.true(apart(11) < 0.02)
})

test('it says how the crowd gets on', (assert) => {
  const cases = [
    [{}, 'All in step by the 5th'],
    [{ scatter: 0, pace: 0 }, 'All in step from the start'],
    [{ camps: 4, pull: 1, pace: 0, scatter: 1 }, /^All in 4 camps by the /],
    [{ scatter: 0.08, pull: -0.8, lead: 0 }, 'Falling out of step'],
    [{ pull: 0, pace: 0 }, 'Never in step'],
    [{ pull: 0.3, rounds: 4 }, 'Closing up, not yet in step']
  ]
  cases.forEach(([rule, want]) => {
    const all = { ...RULE, ...rule }
    const got = said(crowd(all), all.camps)
    assert.true(want instanceof RegExp ? want.test(got) : got === want,
      `${JSON.stringify(rule)}: ${got}`)
  })
  assert.deepEqual([1, 2, 3, 4, 11].map(ordinal),
    ['1st', '2nd', '3rd', '4th', '11th'])
})

test('a clap is lit by the sound it repeats', (assert) => {
  const seen = [{ at: 0, level: 0.1 }, { at: 100, level: 0.9 }]
  assert.is(levelAgo(seen, 500, 400), 0.9)
  assert.is(levelAgo(seen, 500, 450), 0.1)
  assert.is(levelAgo(seen, 500, 600), 0)
})
