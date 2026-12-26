// The hiss the glass draws, and what is said of the words.

import test from 'mvt'
import {
  already, bitsOf, bitsSaid, earWidth, hearingDb, hissDb, nearSaid, nearest,
  tapsFor
} from './hiss.js'

const PITCHES = [1000, 3500, 12000]

// The same table `tests/sound.rs` holds the sound itself to.
const HISS = [
  // rate, shape, 16 bits' hiss at each pitch
  [44100, 0, [-115.5, -110.7, -105.5]],
  [44100, 1, [-120.9, -120.0, -101.8]],
  [44100, 2, [-130.3, -133.3, -100.5]],
  [48000, 2, [-132.1, -134.9, -102.5]],
  [96000, 1, [-127.8, -125.8, -109.1]],
  [96000, 2, [-143.9, -145.8, -113.5]]
]

test('the hiss is drawn as loud as the sound\'s own', (assert) => {
  HISS.forEach(([rate, shape, want]) => {
    const taps = tapsFor(rate, shape)
    PITCHES.forEach((hz, i) => {
      const got = hissDb(16, taps, rate, hz)
      assert.true(Math.abs(got - want[i]) < 0.06, `${rate} ${shape} ${hz}`)
    })
  })
})

test('each bit less is 6 dB more hiss, at every pitch', (assert) => {
  const taps = tapsFor(48000, 2)
  PITCHES.forEach((hz) => {
    const more = hissDb(16, taps, 48000, hz) - hissDb(24, taps, 48000, hz)
    assert.is(more.toFixed(1), '48.2')
  })
})

test('the ear hears best near 3.5 kHz, and in wider bands higher up',
  (assert) => {
    assert.true(hearingDb(3500) < hearingDb(1000))
    assert.true(hearingDb(3500) < hearingDb(12000))
    assert.is(Math.round(earWidth(1000)), 133)
  })

test('it says how far the hiss is from being heard', (assert) => {
  const said = (bits, shape) =>
    nearSaid(nearest(bits, tapsFor(44100, shape), 44100))

  assert.is(said(16, 0), 'the hiss is 1 dB under what can be heard')
  assert.is(said(16, 2), 'the hiss is 17 dB under what can be heard')
  assert.is(nearSaid({ over: 3.2 }), 'the hiss is 3 dB over what can be heard')
  assert.is(nearSaid({ over: 0.2 }), 'the hiss is just at what can be heard')
})

test('it says how long the words are, and when that is news', (assert) => {
  const cases = [
    // share of 32, the file's bits, said, rounded before
    [0, 16, 'silent', false],
    [16 / 32, 16, '16 bits', true],
    [16 / 32, 24, '16 bits', true],
    [24 / 32, 16, '24 bits', false],
    [1, 24, 'floating point', false],
    [16 / 32, null, '16 bits', false]
  ]

  cases.forEach(([share, bits, words, news]) => {
    assert.is(bitsSaid(bitsOf(share)), words)
    assert.is(already(bitsOf(share), bits), news)
  })
})
