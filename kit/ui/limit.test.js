// The parts of a limiter's page: what is said of how a ceiling is held,
// playing and in a file, and of a ridden band.

import { readFileSync } from 'node:fs'
import test from 'mvt'
import {
  AIMS, DEPTHS, aimNamed, backSaid, bandSaid, columnAt, costSaid, dbOf, goAlong, goCloser,
  heldOf, laneAt, leanOf, learnSaid,
  leanSaid, leversOf, momentSaid, tookOf
} from './limit.js'
import {
  CLOSER, PASTS, columnsOf, makePast, makeWhole, pastShape, wholeOf
} from './kit.js'

const COSTS = [3, 5, 13]

const [LIGHT, FAIR, , PRISTINE] = DEPTHS.map((_, depth) => depth)

test('a file that follows is held as what is played', (assert) => {
  assert.deepEqual(heldOf(FAIR, true, PRISTINE),
    { playing: FAIR, file: FAIR, follows: true })
  assert.deepEqual(heldOf(FAIR, false, PRISTINE),
    { playing: FAIR, file: PRISTINE, follows: false })
})

test('it is news only where the file is not what is heard', (assert) => {
  const cases = [
    // playing, follows, file, news, how the file's words start
    [LIGHT, true, PRISTINE, false, 'The file is what you hear.'],
    [FAIR, false, FAIR, false, 'As you hear it.'],
    [LIGHT, false, PRISTINE, true, 'Not what you hear.'],
    [PRISTINE, false, LIGHT, true, 'Not what you hear.']
  ]

  cases.forEach(([playing, follows, file, news, starts]) => {
    const said = costSaid(heldOf(playing, follows, file), COSTS)
    assert.is(said.news, news, `${playing} ${follows} ${file}`)
    assert.true(said.file[0].startsWith(starts), said.file[0])
  })
})

test('each depth says what it costs, in full and in short', (assert) => {
  DEPTHS.forEach((_, depth) => {
    const [full, short] = costSaid(heldOf(depth, true, depth), COSTS).playing
    assert.true(full.length > short.length && short.length > 0, full)
    assert.true(full.endsWith(short) || depth === LIGHT, full)
  })
})

test('each line has its lever, and a file\'s only where it differs',
  (assert) => {
    const cases = [
      // playing, follows, file, the lever under each
      [LIGHT, true, PRISTINE, 'ahead', null],
      [FAIR, true, LIGHT, 'tones', null],
      [LIGHT, false, PRISTINE, 'ahead', 'tones'],
      [PRISTINE, false, LIGHT, 'tones', 'ahead'],
      [FAIR, false, PRISTINE, 'tones', null],
      [LIGHT, false, LIGHT, 'ahead', null]
    ]

    cases.forEach(([playing, follows, file, under, beside]) => {
      assert.deepEqual(leversOf(heldOf(playing, follows, file)),
        { playing: under, file: beside })
    })
  })

test('what a way costs is said in the plugin\'s own figures', (assert) => {
  const said = (costs) => costSaid(heldOf(2, true, 2), costs).playing[1]

  assert.is(said([3, 5, 13]), '32 ms later, 5 times the cost.')
  assert.is(said([4, 9, 30]), '32 ms later, 9 times the cost.')
})

test('a band says where it reaches and how hard it is pushed', (assert) => {
  const at = { lowTo: 250, middleTo: 3500 }

  assert.is(bandSaid(0, { ...at, push: 4.1 }), 'to 250 Hz, pushed 4.1 dB')
  assert.is(bandSaid(1, { ...at, push: 0 }), 'to 3.5 kHz, not pushed')
  assert.is(bandSaid(2, { ...at, push: -2 }), 'from 3.5 kHz, pulled 2.0 dB')
})

test('a band says where it now sits in the balance', (assert) => {
  const cases = [
    [0.5, 0, 'in its place'],
    [0.25, -6, '6.0 dB lower in the balance'],
    [0.625, 3, '3.0 dB higher in the balance']
  ]

  cases.forEach(([share, db, words]) => {
    assert.is(leanOf(share), db)
    assert.is(leanSaid(leanOf(share)), words)
  })
  assert.is(dbOf(1), 0)
  assert.is(dbOf(0.5), -30)
})

// ---- the past the picture is drawn from

// The past after readings of one meter as [ms, level, ran].
const pastOf = (readings, most) => {
  const past = makePast(most)
  readings.forEach(([at, level, ran]) => past.hear([level], at, ran))
  return past.all()
}
const levelsIn = ({ slots }) => slots.map((slot) => slot && slot[0])

test('each length holds as long as it says, in columns of whole slots',
  (assert) => {
    PASTS.forEach((choice) => {
      const { seconds, per, columns } = pastShape(choice)
      assert.is(`${seconds} s`, choice)
      assert.is(per * columns, seconds * 30, choice)
      assert.true(Number.isInteger(per), choice)
    })
    assert.deepEqual(pastShape('a week'), pastShape('4 s'))
  })

test('the past goes by the clock, however often the meters are said',
  (assert) => {
    // Every 47 ms, which is what a timer asked for 33 gives on Windows,
    // and as it was asked: ten seconds is ten seconds in both.
    [47, 33, 20].forEach((every) => {
      const count = Math.floor(10000 / every)
      const said = Array.from({ length: count + 1 }, (_, i) => [i * every, 0.5])
      const { count: slots } = pastOf(said)
      // Said oftener than it is kept, each has a slot of its own.
      const want = Math.max(300, every < 33 ? count : 0)
      assert.true(Math.abs(slots - want) <= 4, `${every} ms: ${slots}`)
    })
  })

test('one that does not say when is taken as the next', (assert) => {
  assert.deepEqual(levelsIn(pastOf([[null, 0.1], [null, 0.2], [null, 0.3]])),
    [0.1, 0.2, 0.3])
})

test('while no meter moved it stands, and while nothing ran there is nothing',
  (assert) => {
    const rest = levelsIn(pastOf([[0, 0.5], [200, 0.9, true]]))
    const stop = levelsIn(pastOf([[0, 0.5], [200, 0.9, false]]))

    assert.deepEqual(rest, [0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.9])
    assert.deepEqual(stop, [0.5, null, null, null, null, null, 0.9])
  })

test('the past is let go of from its far end', (assert) => {
  const past = pastOf([1, 2, 3, 4, 5].map((v) => [null, v / 10]), 3)

  assert.deepEqual(levelsIn(past), [0.3, 0.4, 0.5])
  assert.is(past.count, 5)
})

test('a column is the most of its slots, and keeps them as it slides',
  (assert) => {
    const levels = [0.1, 0.9, 0.2, 0.3, 0.8, 0.4, 0.5]
    const shape = { per: 2, columns: 3 }
    const read = ([level]) => level
    const upTo = (n) =>
      pastOf(levels.slice(0, n).map((level) => [null, level]))

    assert.deepEqual(columnsOf(upTo(6), shape, read), [0.9, 0.3, 0.8])
    // One more reading opens a column. No other is divided anew.
    assert.deepEqual(columnsOf(upTo(7), shape, read), [0.3, 0.8, 0.5])
    assert.deepEqual(columnsOf(upTo(6), shape, read, Math.min),
      [0.1, 0.2, 0.4])
    assert.deepEqual(
      columnsOf(pastOf([[0, 0.5], [200, 0.9, false]]), shape, read),
      [null, null, 0.9])
  })

test('all of it keeps every peak and dip, twice as long a column when full',
  (assert) => {
    const whole = makeWhole(4)
    const at = (pick) => wholeOf(whole.all(), ([level]) => level, pick)
    ;[0.1, 0.9, 0.2].forEach((level) => whole.hear([level]))
    assert.deepEqual(at(), [0.1, 0.9, 0.2])
    assert.is(whole.all().per, 1)

    whole.hear([0.3])
    assert.is(whole.all().per, 2)
    assert.deepEqual(at(), [0.9, 0.3])
    assert.deepEqual(at(Math.min), [0.1, 0.2])
    // The one being filled is there while it is.
    whole.hear([0.7])
    assert.deepEqual(at(), [0.9, 0.3, 0.7])
    // Never more than there is room for, and never without its peak.
    for (let i = 0; i < 500; i++) {
      whole.hear([0.05])
      assert.true(at().length <= 4 && Math.max(...at()) === 0.9, `${i}`)
    }
  })

test('all of it is of the sound: a stop is one gap, however long',
  (assert) => {
    const whole = makeWhole(10)
    whole.hear([0.5], 2)
    ;[1, 2, 3].forEach(() => whole.hear(null))
    whole.hear([0.6])
    assert.deepEqual(wholeOf(whole.all(), ([level]) => level),
      [0.5, 0.5, null, 0.6])
  })

test('what is worked out from two meters is of one moment, the most taken',
  (assert) => {
    const whole = makeWhole(2)
    const took = ([came, went]) => came - went
    whole.scored(took)
    // The loudest in and the loudest out are not the same moment.
    ;[[0.9, 0.9], [0.8, 0.3], [0.5, 0.5], [0.4, 0.4]]
      .forEach((levels) => whole.hear(levels))
    const all = wholeOf(whole.all(), took, Math.max, false)
    assert.true(Math.abs(Math.max(...all) - 0.5) < 1e-9, `${all}`)
  })

test('what was before the page was there goes in ahead of what it heard',
  (assert) => {
    const past = makePast()
    past.hear([0.9], 1000)
    past.before([[900, [0.1]], [933, [0.2]], [967, [0.3]]])
    assert.deepEqual(levelsIn(past.all()), [0.1, 0.2, 0.3, 0.9])

    // A while with no sound in it is a gap, here as anywhere.
    const stopped = makePast()
    stopped.before([[0, [0.1]], [200, [0.2]]])
    assert.deepEqual(levelsIn(stopped.all()),
      [0.1, null, null, null, null, null, 0.2])
  })

// ---- going closer to a moment

test('going closer keeps the moment under the pointer, and stops at the ends',
  (assert) => {
    const chosen = pastShape('30 s')
    const start = { close: null, end: 0, back: 100 }
    // A hundred columns of six slots back is slot 600.
    const slot = (at) => at.end + at.back * CLOSER[at.close].per
    const once = goCloser(start, chosen, 1, 3600)
    assert.is(once.close, 2)
    assert.true(Math.abs(slot(once) - 600) < 2, JSON.stringify(once))
    const nearest = [1, 2, 3].reduce((at) =>
      goCloser(at, CLOSER[at.close], 1, 3600), once)
    assert.is(nearest.close, 0)
    assert.true(Math.abs(slot(nearest) - 600) < 3, JSON.stringify(nearest))

    const far = goCloser(start, chosen, -1, 3600)
    assert.is(far.close, CLOSER.length - 1)
    assert.deepEqual(goCloser(far, CLOSER.at(-1), -1, 3600), far)
    // All there is has nothing further, and what is closer is the last
    // two minutes.
    const all = { all: true, per: 16, columns: 200 }
    assert.deepEqual(goCloser(start, all, -1, 3600), start)
    assert.is(goCloser(start, all, 1, 3600).close, CLOSER.length - 1)
  })

test('past its edge the picture goes along, as far as there is any',
  (assert) => {
    const shape = pastShape('4 s')
    const at = (end, back) => ({ close: null, end, back })
    const cases = [
      [at(0, 5), 10, 300, at(0, 15)],
      [at(0, 115), 10, 300, at(6, 119)],
      [at(178, 119), 10, 300, at(180, 119)],
      [at(6, 3), -10, 300, at(0, 0)],
      [at(0, 115), 10, 60, at(0, 119)]
    ]
    cases.forEach(([from, far, kept, want]) =>
      assert.deepEqual(goAlong(from, shape, far, kept), want))
    assert.is(backSaid(59.94), '59.9 s back')
    assert.is(backSaid(83.2), '1 min 23 s back')
  })

// ---- reading a moment

test('pointing finds the column under it, counted back from the newest',
  (assert) => {
    const cases = [[600, 0], [596, 0], [594, 1], [0, 119], [-20, 119]]

    cases.forEach(([x, back]) => assert.is(columnAt(x, 600, 120), back, `${x}`))
  })

test('pointing between two lanes reads the nearer', (assert) => {
  const lanes = [{ top: 0, bottom: 40 }, { top: 60, bottom: 100 }]

  ;[[-5, 0], [20, 0], [48, 0], [52, 1], [90, 1], [300, 1]].forEach(
    ([y, lane]) => assert.is(laneAt(lanes, y), lane, `${y}`))
})

test('a moment says what came in, what went on and what was taken',
  (assert) => {
    const cases = [
      [{ came: 0.9, went: 0.85 }, ['in -6.0 dB', 'out -9.0 dB', '3.0 dB taken']],
      [{ came: 0.9, went: 0.9 }, ['in -6.0 dB', 'out -6.0 dB', 'nothing taken']],
      [{ came: 0.85, went: 0.9 },
        ['in -9.0 dB', 'out -6.0 dB', '3.0 dB given back']],
      // The most taken in a column is not the one peak less the other.
      [{ came: 0.9, went: 0.9, took: 4.2 },
        ['in -6.0 dB', 'out -6.0 dB', '4.2 dB taken']],
      [{ came: 0, went: 0 }, ['in silent', 'out silent', 'nothing taken']],
      [{ came: null, went: null }, ['nothing heard']]
    ]

    cases.forEach(([moment, said]) =>
      assert.deepEqual(momentSaid(moment), said))
  })

test('what a gain took is in dB, and a meter never told is nothing taken',
  (assert) => {
    assert.is(tookOf(1), 0)
    assert.true(Math.abs(tookOf(0.9) - 6) < 1e-9)
    assert.is(tookOf(0), 0)
    assert.is(tookOf(null), 0)
  })

test('a mark is called by its name, or by the two it is between', (assert) => {
  AIMS.forEach(([name, db]) => assert.is(aimNamed(db), name))
  assert.is(aimNamed(14), 'Open')
  assert.is(aimNamed(9), 'between Gentle and Even')
  assert.is(aimNamed(4), 'past Slammed')
})

test('the marks are the ones the finding goes by', (assert) => {
  const rust = readFileSync(
    new URL('../core/src/aim.rs', import.meta.url), 'utf8')
  const theirs = [...rust.matchAll(
    /name: "(\w+)",\s*open_db: ([\d.]+),/g)]
    .map(([, name, db]) => [name, Number(db)])
  assert.deepEqual(theirs, AIMS.map(([name, db]) => [name, db]))
})

test('what was learned is said, with why and what it is worth', (assert) => {
  const found = {
    is: 'found',
    says: ['Rides the low end by itself'],
    loud: -9,
    asked: -9,
    harm: 0.9,
    plain: 1,
    fronts: 0.4
  }
  const none = { says: [], harm: 1, plain: 1, fronts: 0 }
  const cases = [
    [{ is: 'nothing' }, /^Even: -9\.0 LUFS at its loudest\. Press Learn/],
    [{ is: 'listening', secs: 2, loud: -120 }, /^Listening\. Play the/],
    [{ is: 'listening', secs: 12.4, loud: -14.2 }, /12 s.* -14\.2 LUFS/],
    [{ is: 'listening', secs: 2, loud: -120, mark: true }, /of the record\.$/],
    [{ is: 'listening', secs: 9, loud: -9, mark: true }, /Press Use it/],
    [{ is: 'mark', open: 8 }, /stand 8\.0 dB over .* the mark now\. Even/],
    [{ is: 'mark', open: 15 }, /more open than Aim goes/],
    [{ is: 'mark', open: 3.5 }, /denser than Aim goes/],
    [{ is: 'failed', why: 'Too short' }, /^Too short\.$/],
    [found, /^Set for -9\.0 LUFS.*by itself\. 10% less .* 0\.4 dB more/],
    [{ ...found, ...none }, /only Input has moved\.$/],
    [{ ...found, loud: -9.8 }, /^Stopped at -9\.8 LUFS, 0\.8 short: louder/]
  ]
  cases.forEach(([state, says]) =>
    assert.true(says.test(learnSaid(state, -1, 8)), learnSaid(state, -1, 8)))
})
