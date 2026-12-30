// One tone made like another's: what is heard, what there is between
// two sounds once how loud they are is taken out, and the bands that
// come nearest to it.

import { readFileSync } from 'node:fs'
import test from 'mvt'
import {
  LONG, STEPS, countsOf, halvesOf, heardAt, heardDb, heardFrom, heardKept,
  heardOn, heardWhole, pitchReader, toneBands, toneBandsOf, toneCurve, toneHz,
  toneLine, toneTarget, unheard
} from './tone.js'
import { eqDb } from './kit.js'

const [BELL, LOW_SHELF, HIGH_SHELF] = [0, 1, 2]
const band = (shape, hz, gain, q = 0.71) =>
  ({ on: true, shape, hz, gain, q, slope: 12, place: 0 })
// A record's level at each pitch, more or less: flat to 90 Hz, falling
// from there, and little under 40.
const song = toneHz.map((hz) => -24 -
  4.5 * Math.max(0, Math.log2(hz / 90)) -
  9 * Math.max(0, Math.log2(40 / hz)))
const through = (levels, bands, gain = 0) => levels.map((db, i) =>
  db + gain + bands.reduce((sum, one) => sum + eqDb(one, toneHz[i]), 0))
const hear = (levels, seconds = 10) => heardOn(unheard(), levels, seconds)
const most = (values) => Math.max(...values.map(Math.abs))
// The same levels as they are read of real sound, each a little out.
const uneven = (levels, by) => {
  let seed = 7
  return levels.map((db) => {
    seed = seed * 16807 % 2147483647
    return db + (seed / 2147483647 - 0.5) * 2 * by
  })
}

test('what is heard is the average of its power, by how long each lasted', (assert) => {
  const flat = (db) => Array.from({ length: STEPS }, () => db)
  const heard = heardOn(heardOn(unheard(), flat(-20), 1), flat(-40), 3)
  assert.is(heard.seconds, 4)
  // A quarter of the time at a hundredth and more of the power.
  assert.true(Math.abs(heardDb(heard)[80] - -25.89) < 0.01)
})

test('silence is not heard, and what has no pitch in it is no part of it', (assert) => {
  const none = Array.from({ length: STEPS }, () => null)
  const heard = hear(song)
  assert.is(heardOn(heard, none, 1), heard)
  assert.is(heardOn(heard, undefined, 1), heard)
  assert.is(heardOn(heard, song.map(() => -110), 1), heard)
})

test('what was heard can be kept and taken up again, and nothing else can', (assert) => {
  const heard = hear(song, 12.4)
  const back = heardFrom(JSON.parse(JSON.stringify(heardKept(heard))))
  assert.is(back.seconds, 12)
  const [was, is] = [heardDb(heard), heardDb(back)]
  assert.true(most(was.map((db, i) => db - is[i])) < 0.051)
  const cases = [
    undefined, null, {}, { levels: [1], seconds: 3 },
    { levels: song.map(() => 'a'), seconds: 3 },
    { levels: song.map(() => 0), seconds: 0 }
  ]
  cases.forEach((kept) => assert.is(heardFrom(kept), null))
})

test('a sound that is only louder asks for nothing', (assert) => {
  for (const gain of [-18, 6, 24]) {
    const target = toneTarget(hear(through(song, [], gain)), hear(song))
    assert.true(most(target.db) < 1e-6, `${gain} dB`)
    assert.deepEqual(toneBands(target).bands, [])
  }
})

test('the curves it fits are the ones the equaliser draws', (assert) => {
  for (const shape of [BELL, LOW_SHELF, HIGH_SHELF]) {
    for (const gain of [-12, 3, 9]) {
      const one = band(shape, 900, gain, shape === BELL ? 1.7 : 0.71)
      const apart = toneHz.map((hz) => toneCurve(one, hz)[0] - eqDb(one, hz))
      assert.true(most(apart) < 1e-9, `shape ${shape} at ${gain} dB`)
    }
  }
})

test('how each curve goes with its pitch, gain and width is as measured', (assert) => {
  const e = 1e-5
  for (const shape of [BELL, LOW_SHELF, HIGH_SHELF]) {
    const one = { shape, hz: 700, gain: -7, q: 1.3 }
    const moved = (more) => toneCurve({ ...one, ...more }, 1100)[0]
    const [, byHz, byGain, byQ] = toneCurve(one, 1100)
    const cases = [
      [byHz, (moved({ hz: 700 * Math.exp(e) }) -
        moved({ hz: 700 * Math.exp(-e) })) / (2 * e)],
      [byGain, (moved({ gain: -7 + e }) - moved({ gain: -7 - e })) / (2 * e)],
      [byQ, (moved({ q: 1.3 * Math.exp(e) }) -
        moved({ q: 1.3 * Math.exp(-e) })) / (2 * e)]
    ]
    cases.forEach(([says, is], k) =>
      assert.true(Math.abs(says - is) < 1e-4, `shape ${shape}, ${k}`))
  }
})

test('a sound put through bands is matched to within a third of a dB', (assert) => {
  const cases = [
    [band(BELL, 300, -5, 1.2)],
    [band(LOW_SHELF, 120, 4), band(BELL, 2800, -6, 1.5)],
    [band(HIGH_SHELF, 6000, -7), band(BELL, 90, 5, 1), band(BELL, 900, 3, 0.8)],
    [band(LOW_SHELF, 200, -4), band(HIGH_SHELF, 4000, 5),
      band(BELL, 700, -4, 2), band(BELL, 2500, 4, 2.5)]
  ]
  cases.forEach((bands, k) => {
    const like = hear(uneven(through(song, bands, 9), 1))
    const found = toneBands(toneTarget(like, hear(uneven(song, 1))))
    // Held to what was really done, and not to what was read of it:
    // both stand about their own average, so the level is let go.
    const off = toneLine(found.bands).map((db, i) =>
      db - bands.reduce((sum, one) => sum + eqDb(one, toneHz[i]), 0))
    const middle = off.reduce((sum, db) => sum + db, 0) / STEPS
    const rms = Math.sqrt(off.reduce((sum, db) =>
      sum + (db - middle) ** 2, 0) / STEPS)
    assert.true(rms < 0.34, `case ${k}: ${rms.toFixed(2)} dB out`)
    assert.true(found.bands.length <= 6)
  })
})

test('it uses no more bands than it may, and comes nearer with more', (assert) => {
  const bands = [80, 250, 800, 2500, 8000].map((hz, i) =>
    band(BELL, hz, i % 2 ? -6 : 6, 2))
  const target = toneTarget(hear(through(song, bands)), hear(song))
  const outs = [1, 2, 4, 6].map((count) => {
    const found = toneBands(target, { most: count })
    assert.true(found.bands.length <= count, `${count}`)
    return found.out
  })
  assert.true(outs.every((out, i) => !i || out < outs[i - 1]), String(outs))
})

test('the middle and the sides are matched apart, from one lot of bands', (assert) => {
  const wide = song.map((db) => db - 6)
  const [mid, side] = [
    [band(LOW_SHELF, 150, 4)],
    [band(HIGH_SHELF, 5000, 6), band(BELL, 700, -5, 1.2)]
  ]
  const likes = [hear(through(song, mid)), hear(through(wide, side, 5))]
  const nows = [hear(song), hear(wide)]
  const counts = countsOf(nows)
  assert.is(counts[0], 1)
  assert.true(Math.abs(counts[1] - 0.5) < 0.01, `${counts[1]}`)
  const parts = likes.map((like, i) =>
    ({ target: toneTarget(like, nows[i]), counts: counts[i] }))
  const found = toneBandsOf(parts, { most: 6 })
  const count = found.reduce((sum, { bands }) => sum + bands.length, 0)
  assert.true(count <= 6, `${count} bands`)
  found.forEach(({ out }, i) => assert.true(out < 0.3, `${i}: ${out} dB`))
  // With one band there is, it goes where it brings the most.
  const one = toneBandsOf(parts, { most: 1 }).map(({ bands }) => bands.length)
  assert.is(one[0] + one[1], 1)
  // Sides hardly there have none spent on them, and none at all is none.
  const faint = toneBandsOf([parts[0], { ...parts[1], counts: 0.005 }])
  assert.is(faint[1].bands.length, 0)
  assert.true(faint[0].bands.length > 0)
  assert.is(toneBandsOf([parts[0], { target: null, counts: 0 }])[1], null)
})

test('a sound with more top asks for more top, and not for less of the rest', (assert) => {
  const cases = [[HIGH_SHELF, 5000, 9], [LOW_SHELF, 150, -9]]
  cases.forEach(([shape, hz, gain]) => {
    const like = through(song, [band(shape, hz, gain, 0.71)])
    const { bands, even } = toneBands(toneTarget(hear(like), hear(song)))
    const line = toneLine(bands)
    // The middle of it is where it was.
    assert.true(Math.abs(line[90]) < 1, `${line[90]} dB in the middle`)
    assert.true(Math.abs(even) < 4)
  })
})

test('half of the difference is half of it', (assert) => {
  const bands = [band(BELL, 1000, 8, 1)]
  const target = toneTarget(hear(through(song, bands)), hear(song))
  const [whole, half] = [1, 0.5].map((amount) =>
    toneLine(toneBands(target, { amount }).bands))
  const top = (line) => Math.max(...line) - Math.min(...line)
  assert.true(Math.abs(top(half) / top(whole) - 0.5) < 0.06)
  assert.deepEqual(toneBands(target, { amount: 0 }).bands, [])
})

test('where either sound has nothing, nothing is asked', (assert) => {
  // The one to be like has a low cut's worth of nothing under 150 Hz,
  // as a voice has beside a whole record.
  const voice = song.map((db, i) => (toneHz[i] < 150 ? null : db))
  const target = toneTarget(hear(voice), hear(song))
  target.heed.forEach((heed, i) => {
    if (toneHz[i] < 105) assert.is(heed, 0)
    if (toneHz[i] > 250 && toneHz[i] < 14000) assert.is(heed, 1)
  })
  const { bands } = toneBands(target)
  assert.true(most(toneLine(bands)
    .filter((_, i) => toneHz[i] > 250)) < 1, 'and what is there is left')
  // Two with next to nothing in common are not to be matched.
  const [low, high] = [song.map((db, i) => (toneHz[i] < 60 ? db : null)),
    song.map((db, i) => (toneHz[i] > 5000 ? db : null))]
  assert.is(toneTarget(hear(low), hear(high)), null)
})

test('the ends of hearing are heeded less, down to not at all', (assert) => {
  // A record with 20 dB more under 28 Hz has no more bass for it.
  const rumbles = song.map((db, i) => db + (toneHz[i] < 28 ? 20 : 0))
  const { heed } = toneTarget(hear(rumbles), hear(song))
  assert.is(heed[0], 0)
  assert.true(heed[STEPS - 1] < 0.1)
  assert.true(most(toneLine(toneBands(toneTarget(hear(rumbles), hear(song)))
    .bands).filter((_, i) => toneHz[i] > 60)) < 1)
})

test('no band is asked for more than can be set', (assert) => {
  const steep = song.map((db, i) => db - 40 * Math.log2(toneHz[i] / 600))
  const target = toneTarget(hear(steep), hear(song))
  assert.true(most(target.db) <= 18)
  toneBands(target, { most: 12 }).bands.forEach(({ shape, hz, gain, q }) => {
    assert.true(shape === BELL || q === 0.71)
    assert.true(hz >= 20 && hz <= 20000 && Math.abs(gain) <= 18)
    assert.true(q >= 0.3 && q <= 6)
  })
})

test('levels at a few pitches are a sound to match, straight between them',
  (assert) => {
    const heard = heardAt([[100, -10], [1000, 0], [10000, -20]])
    const at = (hz) => heardDb(heard)[toneHz.findIndex((one) => one >= hz)]
    const cases = [[25, -10], [100, -10], [320, -5], [1000, 0], [3200, -10],
      [10000, -20], [19000, -20]]

    cases.forEach(([hz, want]) =>
      assert.true(Math.abs(at(hz) - want) < 0.8, `${hz}: ${at(hz)}`))
    // Twice the top is what is asked for of one that has half as much.
    const dull = heardAt([[100, 0], [1000, 0], [10000, -12]])
    const flat = heardAt([[100, 0], [1000, 0], [10000, 0]])
    const { bands } = toneBands(toneTarget(flat, dull), { most: 4, amount: 1 })
    const top = bands.reduce((sum, band) => sum + toneCurve(band, 9000)[0] -
      toneCurve(band, 300)[0], 0)
    assert.true(Math.abs(top - 11.4) < 2, `${top}`)
  })

// ---- a file

// The sound `kit/webui`'s own test makes: a hiss and two tones on the
// left, and on the right a quieter hiss and another two.
const HISS = (seed) => () => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0
  return seed / 2 ** 32 - 0.5
}
const made = (count) => {
  const [one, two] = [HISS(1), HISS(2)]
  const at = (hz, i) => Math.sin(2 * Math.PI * hz * i / 48000)
  return [
    Float32Array.from({ length: count }, (_, i) =>
      0.2 * one() + 0.3 * at(55, i) + 0.1 * at(987, i)),
    Float32Array.from({ length: count }, (_, i) =>
      0.05 * two() + 0.3 * at(55, i) + 0.02 * at(6000, i))
  ]
}

test('a file is read as the plugin reads what goes through it', (assert) => {
  const want = readFileSync(
    new URL('../webui/tests/levels.txt', import.meta.url), 'utf8')
    .split('\n').filter((row) => row && !row.startsWith('#'))
    .flatMap((row) => row.split(' ').map(Number))
  const is = pitchReader(48000)(made(LONG), LONG)

  assert.is(want.length, STEPS)
  is.forEach((db, i) => assert.true(Math.abs(db - want[i] / 10) < 0.15,
    `${toneHz[i]} Hz: ${db}, not ${want[i] / 10}`))
})

test('all of a file is heard, but not its silence, and it can be stopped', async (assert) => {
  const seconds = 6
  const [left, right] = made(seconds * 48000)
  // Its last two seconds are silent.
  const quiet = (x) => x.map((v, i) => (i < 4 * 48000 ? v : 0))
  let rests = 0
  const heard = await heardWhole([quiet(left), quiet(right)], 48000,
    () => ++rests)
  assert.true(Math.abs(heard.seconds - 4) < 0.4, `${heard.seconds} s`)
  assert.true(rests > 0)
  // As the same sound is, heard as it plays.
  const levels = pitchReader(48000)([left, right], LONG)
  const [a, b] = [heardDb(heard), levels]
  assert.true(Math.abs(a[23] - b[23]) < 0.5, `${a[23]}, not ${b[23]}`)

  assert.is(await heardWhole([left], 48000, () => false), null)
})

test('a file is parted into its middle and its sides', async (assert) => {
  const [low, high] = [55, 6000].map((hz) => Float32Array.from(
    { length: 2 * LONG },
    (_, i) => 0.25 * Math.sin(2 * Math.PI * hz * i / 48000)))
  const sum = low.map((v, i) => v + high[i])
  const less = low.map((v, i) => v - high[i])
  const [mid, side] = await Promise.all(halvesOf([sum, less]).map((half) =>
    heardWhole([half], 48000, () => true)))
  const at = (heard, hz) =>
    heardDb(heard)[toneHz.findIndex((step) => step > hz * 0.98)]
  assert.true(at(mid, 55) - at(side, 55) > 60)
  assert.true(at(side, 6000) - at(mid, 6000) > 60)
  // One channel is all middle.
  assert.is(most(halvesOf([low])[1]), 0)
})

test('a file at another rate has what that rate can carry', (assert) => {
  const tone = Float32Array.from({ length: LONG }, (_, i) =>
    0.5 * Math.sin(2 * Math.PI * 1000 * i / 22050))
  const levels = pitchReader(22050)([tone], LONG)
  const top = levels.indexOf(Math.max(...levels))
  assert.true(Math.abs(Math.log2(toneHz[top] / 1000)) < 1 / 16)
  assert.true(Math.abs(levels[top] - -6) < 0.1, `${levels[top]} dB`)
  assert.is(levels.at(-1), -120)
})
