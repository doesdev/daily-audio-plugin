// What Kit Introspect's page makes of the numbers it is told, and then
// the page itself, worked in a browser.

import test from 'mvt'
import { keptBrowser } from '../../../scripts/lib/browser.js'
import {
  STEPS, openScene, readScenes, withSite, writeScene
} from '../../../scripts/shots.js'
import { isSound, loudest, longest, packed, stretchSaid } from './mine.js'
import {
  POINTS, acrossOf, alike, allHarmonics, canDiffer, clamp, costSaid, dbSaid,
  heightSaid, hzAt, hzSaid, msSaid, nearestOf, nth, pointAt, reachOf,
  hostSaid, shareSaid, standsSaid, stepOf, stepSaid, steps, summedDb,
  tookSaid
} from './read.js'
import { ALL, cut, lens, nearer, pitchTicks, slid, ticks } from './zoom.js'

test('a pitch is where it is read back from', (assert) => {
  assert.is(acrossOf(20), 0)
  assert.is(acrossOf(20000), 1)
  ;[31, 440, 1000, 12000].forEach((hz) =>
    assert.true(Math.abs(hzAt(acrossOf(hz)) / hz - 1) < 1e-9, `${hz} Hz`))
  assert.is(hzAt(-1), 20)
  assert.is(pointAt(0), 0)
  assert.is(pointAt(1), POINTS - 1)
  assert.is(pointAt(2), POINTS - 1)
})

test('readings are said in words a person uses', (assert) => {
  const cases = [
    [hzSaid(63.4), '63 Hz'], [hzSaid(1250), '1.3 kHz'],
    [hzSaid(12000), '12 kHz'],
    [dbSaid(3), '+3.0 dB'], [dbSaid(-0.25), '-0.3 dB'], [dbSaid(12, 0), '+12 dB'],
    [dbSaid(-Infinity), 'nothing'],
    [shareSaid(0.42), '42%'], [shareSaid(0.031), '3.1%'],
    [shareSaid(0.0024), '0.24%'],
    [msSaid(0.5), '0.50 ms'], [msSaid(12.34), '12.3 ms'],
    [msSaid(-250), '-250 ms'],
    [nth(0), '2nd'], [nth(5), '7th']
  ]
  cases.forEach(([is, want]) => assert.is(is, want))
})

test('what the host asked is said with who asked', (assert) => {
  const calls = []
  const cases = [
    [hostSaid({ host: 'A host 12', format: 'VST3', calls }),
      'What A host 12 has asked of this VST3, the latest first'],
    [hostSaid({ host: '', format: 'CLAP', calls }),
      'What your host has asked of this CLAP, the latest first'],
    [tookSaid({ took_ms: 2.14 }), 'took 2.14 ms'],
    [tookSaid({ took_ms: 0.01 }), ''],
    [tookSaid({ took_ms: null }), 'Not over yet'],
    [tookSaid({ blocks: true, took_ms: 61200 }), 'for 61 s'],
    [tookSaid({ blocks: true, took_ms: 12 }), 'for under 1 s']
  ]
  cases.forEach(([is, want]) => assert.is(is, want))
  assert.true(hostSaid({ calls: null }).startsWith('Nothing is known'))
})

test('a scale holds what is on it and does not jump back', (assert) => {
  assert.is(reachOf([]), 3)
  assert.is(reachOf([1, -2]), 3)
  assert.is(reachOf([1, -2.95]), 6)
  assert.is(reachOf([500]), 96)
  assert.is(reachOf([null, NaN, 5]), 6)
  // It was wider, and the line is still near the edge of the narrower.
  assert.is(reachOf([5.5], 12), 12)
  assert.is(reachOf([4], 12), 6)
})

test('levels are summed by their power', (assert) => {
  assert.true(Math.abs(summedDb([-20, -20]) + 16.99) < 0.01)
  const all = allHarmonics([[-20, -60], [-20, -200]])
  assert.true(Math.abs(all[0] + 16.99) < 0.01)
  assert.true(Math.abs(all[1] + 60) < 0.01)
  assert.deepEqual(allHarmonics([]), [])
})

test('a line drawn in steps loses none of its peaks', (assert) => {
  const line = Array.from({ length: 240 }, (_, i) => i === 77 ? 9 : 0)
  const drawn = steps(line, 60)
  assert.is(drawn.length, 60)
  assert.is(Math.max(...drawn), 9)
  assert.is(drawn[19], 9)
  assert.deepEqual(steps([1, 2], 4), [1, 1, 2, 2])
})

test('two lines that are one are known for it', (assert) => {
  assert.true(alike([1, 2], [1.1, 1.9]))
  assert.false(alike([1, 2], [1, 3]))
  assert.is(clamp(5, 0, 1), 1)
})

test('it says why there is nothing to see, and only then', (assert) => {
  const all = [
    'none', 'away', 'asking', 'instrument', 'no-end', 'apart', 'stopped',
    'quiet'
  ]
  all.forEach((stands) =>
    assert.is(standsSaid(stands, false).length, 2, stands))
  assert.is(standsSaid('on', false), null)
  // A test needs no music, and anything else is still in the way.
  assert.is(standsSaid('quiet', true), null)
  assert.is(standsSaid('stopped', true), null)
  assert.is(standsSaid('away', true)[0], 'It is not open')
})

test('a step says what it does and costs wherever it can be looked at',
  (assert) => {
    const cases = [
      [{ kind: 'ours', uid: '7', here: true, louder: -3, cost: 0.02 },
        '-3.0 dB, 2.0%'],
      [{ kind: 'other', uid: '7', here: true, louder: null, cost: 0.002 },
        'quiet, 0.20%'],
      [{ kind: 'other', uid: '7', here: false, maker: 'Somebody' },
        'Somebody'],
      [{ kind: 'ours', here: false }, 'Not open'],
      [{ kind: 'other', maker: '' }, 'Described by hand']
    ]
    cases.forEach(([step, want]) => assert.is(stepSaid(step), want))
  })

test('what it costs is all of it, unless some of it cannot be seen',
  (assert) => {
    const [ours, held, told] = [
      { kind: 'ours', uid: '1' }, { kind: 'other', uid: '2' },
      { kind: 'other' }
    ]
    const cases = [
      [undefined, 'Costs'],
      [{ whole: false, held: false, steps: [ours, told] }, 'Costs'],
      [{ whole: true, held: false, steps: [ours] }, 'Costs'],
      [{ whole: true, held: false, steps: [ours, told] }, 'Ours cost'],
      // One that holds it all has the time of all of it.
      [{ whole: true, held: true, steps: [ours, held, told] }, 'Costs']
    ]
    cases.forEach(([chain, want]) => assert.is(costSaid(chain), want))
  })

test('what is changed can be heard where there is one place to do it',
  (assert) => {
    const live = {}
    assert.false(canDiffer({ who: { whole: false } }))
    assert.true(canDiffer({ live, who: { whole: false } }))
    assert.false(canDiffer({
      live, who: { whole: true }, chain: { held: false }
    }))
    assert.true(canDiffer({
      live, who: { whole: true }, chain: { held: true }
    }))
  })

const near = (assert, is, want) => is.forEach((x, i) =>
  assert.true(Math.abs(x - want[i]) < 1e-9, `${is} for ${want}`))

test('a picture is seen closer about the place that is pointed at',
  (assert) => {
    near(assert, nearer(ALL, 0.5, 0.5), [0.25, 0.75])
    // What is under the pointer stays under it.
    near(assert, nearer(ALL, 0.2, 0.5), [0.1, 0.6])
    near(assert, nearer([0.1, 0.6], 0.2, 2), ALL)
    // Never past its ends, nor closer than there is anything to see.
    near(assert, nearer([0, 0.5], 1, 2), ALL)
    near(assert, nearer([0.5, 0.52], 0, 0.1), [0.5, 0.525])
    near(assert, cut([0.5, 1], 0.6, 0.2), [0.6, 0.8])
    near(assert, slid([0.2, 0.4], 0.5), [0.3, 0.5])
    near(assert, slid([0.7, 0.9], 5), [0.8, 1])
  })

test('two frames over one another are looked at closer together', (assert) => {
  const eye = lens()
  const top = { left: 50, right: 150, top: 0, bottom: 100 }
  const low = { left: 50, right: 150, top: 120, bottom: 160 }
  const drawn = () => {
    eye.begin()
    return [eye.look(top, 'pitch', 'level'), eye.look(low, 'pitch', null)]
  }
  drawn()
  assert.false(eye.closer())
  assert.is(eye.boxed({ x: 10, y: 50 }, { x: 90, y: 90 }), null)
  eye.into(eye.boxed({ x: 100, y: 50 }, { x: 900, y: 100 }))
  const [one, two] = drawn()
  assert.true(eye.closer() && one.closerAcross && one.closerUp)
  assert.false(two.closerUp)
  near(assert, [one.left, one.right, two.left], [-50, 150, -50])
  near(assert, [one.top, one.bottom, two.top], [-100, 100, 120])

  // Beside a frame only the scale that is there is meant.
  eye.whole()
  drawn()
  assert.true(eye.zoom({ x: 40, y: 50 }, 0.5))
  assert.false(drawn()[0].closerAcross)
  assert.true(drawn()[0].closerUp)
  assert.false(eye.zoom({ x: 400, y: 50 }, 0.5))
})

test('the marks beside a picture are round and few', (assert) => {
  assert.deepEqual(ticks(-3.2, 2.9), [-2, 0, 2])
  assert.deepEqual(ticks(0.11, 0.19, 4), [0.12, 0.14, 0.16, 0.18])
  assert.deepEqual(ticks(1, 1), [])
  assert.deepEqual(pitchTicks(20, 20000),
    [20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000])
  assert.deepEqual(pitchTicks(900, 2100),
    [900, 1000, 1200, 1400, 1600, 1800, 2000])
  assert.true(pitchTicks(1000, 1100).length > 3)
})

test('a level falls in the step it has reached', (assert) => {
  const cases = [[-100, -1], [-80, 0], [-51, 1], [-5, 2]]
  cases.forEach(([db, want]) =>
    assert.is(stepOf(db, [-80, -60, -40]), want))
  assert.is(nearestOf([1, 4, 9], 5), 1)
  assert.deepEqual([0.5, -0.0123, 0.00123].map(heightSaid),
    ['0.5', '-0.012', '0.0012'])
})

test('the loudest stretch of a sound is what is tried of it', (assert) => {
  const rate = 1000
  const long = longest(rate)
  assert.is(long, 10000)
  const quiet = new Float32Array(60000).fill(0.01)
  const loud = quiet.map((x, i) => i >= 30000 && i < 40000 ? 0.5 : x)
  assert.is(loudest([quiet, loud], long, rate), 30000)
  assert.is(loudest([quiet, quiet], long, rate), 0)
  assert.is(loudest([quiet.slice(0, 50), quiet], long, rate), 0)
  assert.true(isSound({ name: 'Take 3.WAV' }) && isSound({ type: 'audio/x' }))
  assert.false(isSound({ name: 'Warm.dap-preset' }))
  assert.is(stretchSaid({ name: 'a.wav', from: 65, long: 10, of: 200 }),
    'a.wav, 10 s from 1:05')
  assert.is(stretchSaid({ name: 'a.wav', from: 0, long: 2, of: 2 }), 'a.wav')
})

test('a sound goes over whole and in order', (assert) => {
  globalThis.window ??= { btoa: globalThis.btoa }
  const letters = packed([[1, 0.5, 3], [-1, 0.25, 4]], 0, 2)
  const bytes = Buffer.from(letters, 'base64')
  const floats = [0, 4, 8, 12].map((at) => bytes.readFloatLE(at))
  assert.deepEqual(floats, [1, -1, 0.5, 0.25])
})

// ---- the page

const { withBrowser, close } = keptBrowser()
test.after(close)

const PICTURE = '.look-seen .kit-picture'
// The page as a scene of the manual left it. `words()` is all that is
// written on the picture, drawn once more.
const onPage = (name, fn) => {
  const scene = readScenes('kit-introspect').find((one) => one.name === name)
  return withSite('kit-introspect', [scene], ({ site, dumped }) =>
    withBrowser(async (browser) => {
      const url = writeScene(site, name, dumped.scenes[name])
      const tab = await openScene(browser, url, scene, dumped.size)
      await tab.evaluate(`(() => {
        const { prototype } = window.CanvasRenderingContext2D
        const { fillText, clearRect } = prototype
        prototype.fillText = function (...args) {
          (this.canvas.words ??= []).push(String(args[0]))
          return fillText.apply(this, args)
        }
        prototype.clearRect = function (...args) {
          this.canvas.words = []
          return clearRect.apply(this, args)
        }
        return true
      })()`)
      const does = async (verb, ...args) => {
        await STEPS[verb](tab, args)
        await STEPS.wait(tab, [90])
      }
      const words = async () => {
        await tab.evaluate(`document.querySelector('${PICTURE}').refresh() ??
          true`)
        await STEPS.wait(tab, [60])
        return tab.evaluate(`(() => {
          const el = document.querySelector('${PICTURE}')
          return (el.words ?? el.querySelector('canvas')?.words ?? [])
        })()`)
      }
      const told = (what) => tab.evaluate(`window.posted
        .filter(({ type, data }) => type === 'side' && '${what}' in data)
        .map(({ data }) => data.${what})`)
      await fn({ tab, does, words, told })
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
      await tab.close()
    }))
}

const wholeShown = (tab) => tab.evaluate(`(() => {
  const all = [...document.querySelectorAll('.look-over button')]
  return !all.find((el) => el.textContent === 'Whole picture').hidden
})()`)

test('there is nothing to put back where there is no picture',
  async (assert) => {
    for (const name of ['start', 'changes', 'cost']) {
      await onPage(name, async ({ tab }) =>
        assert.false(await wholeShown(tab), name))
    }
  })

test('any picture is seen closer by a box, by the wheel and by the keys',
  async (assert) => {
    await onPage('closer', async ({ tab, does, words }) => {
      // The scene is halfway through a box, which is let go of here.
      assert.false(await wholeShown(tab))
      const before = await words()
      assert.true(before.includes('50 Hz'))
      // The picture is drawn again on the next frame, and says then
      // whether it is seen closer.
      await tab.evaluate(`document.querySelector('${PICTURE}').dispatchEvent(
        new PointerEvent('pointerup', { bubbles: true })) &&
        new Promise((resolve) => requestAnimationFrame(() =>
          requestAnimationFrame(() => resolve(true))))`)
      assert.true(await wholeShown(tab))
      const closer = await words()
      assert.false(closer.includes('50 Hz') || closer.includes('10 kHz'))
      assert.true(closer.includes('500 Hz') && closer.includes('1 kHz'))
      await does('dblclick', PICTURE)
      assert.false(await wholeShown(tab))
      assert.true((await words()).includes('50 Hz'))

      await does('wheel', PICTURE, 6)
      assert.true(await wholeShown(tab))
      assert.false((await words()).includes('50 Hz'))
      await does('click', { sel: '.look-over button', text: 'Whole picture' })
      assert.false(await wholeShown(tab))

      await does('focus', PICTURE)
      await does('key', '+')
      await does('key', '+')
      await does('key', '+')
      assert.true(await wholeShown(tab))
      await does('key', 'ArrowLeft')
      await does('key', '0')
      assert.false(await wholeShown(tab))
    })
  })

const picks = async (does, was, is) => {
  await does('click', { sel: '.look-over .kit-picker', text: was })
  await does('click', { sel: '.kit-pop button', text: is })
  await does('away')
}

test('a bend is drawn five ways and each is marked as what it is',
  async (assert) => {
    await onPage('map', async ({ does, words, told }) => {
      assert.true((await words()).includes('-60 dB in'))
      await does('wait', 1100)
      assert.is((await told('deep')).at(-1), 'map')
      await picks(does, 'All harmonics', 'The 3rd')
      assert.true((await words()).includes('-60 dB in'))
      await does('pointAt', PICTURE, [0.5, 0.2])
      assert.true((await words()).some((said) => / at -\d+ dB: /.test(said)))

      await picks(does, 'By pitch and level', 'All that comes out')
      assert.is((await told('deep')).at(-1), 'scan')
      const all = await words()
      assert.true(['Goes in', 'Comes out', 'Folded']
        .every((said) => all.includes(said)))

      await picks(does, 'All that comes out', 'Two notes together')
      assert.is((await told('deep')).at(-1), null)
      const two = await words()
      assert.true(two.includes('7.0 kHz') && two.includes('All of it'))

      await picks(does, 'Two notes together', 'Each harmonic')
      assert.true((await words()).includes('Folded back'))
    })
    await onPage('powers', async ({ words }) => {
      assert.true((await words()).includes('Cubed'))
    })
  })

test('the shape of a wave is read off a steady note of any pitch',
  async (assert) => {
    await onPage('shape', async ({ does, words }) => {
      const said = await words()
      assert.true(said.includes('In') && said.includes('Out'))
      await does('pointAt', PICTURE, [0.3, 0.4])
      assert.true((await words()).some((said) => / in, .* out$/.test(said)))
      await picks(does, 'At 1.0 kHz', 'At 53 Hz')
      assert.true((await words()).includes('In'))
    })
  })

// A second of a note as a file, dropped on the picture.
const drops = (name, words) => `(() => {
  const [rate, count] = [8000, 8000]
  const view = new DataView(new ArrayBuffer(44 + count * 2))
  const says = (at, text) => [...text].forEach((c, i) =>
    view.setUint8(at + i, c.charCodeAt(0)))
  says(0, '${words}')
  view.setUint32(4, 36 + count * 2, true)
  says(8, 'WAVEfmt ')
  view.setUint32(16, 16, true)
  view.setUint16(20, 1, true)
  view.setUint16(22, 1, true)
  view.setUint32(24, rate, true)
  view.setUint32(28, rate * 2, true)
  view.setUint16(32, 2, true)
  view.setUint16(34, 16, true)
  says(36, 'data')
  view.setUint32(40, count * 2, true)
  for (let i = 0; i < count; i++) {
    view.setInt16(44 + i * 2, Math.sin(i / 3) * 16000, true)
  }
  const dataTransfer = new DataTransfer()
  dataTransfer.items.add(new File([view.buffer], '${name}'))
  document.querySelector('${PICTURE}').dispatchEvent(new DragEvent('drop',
    { bubbles: true, cancelable: true, dataTransfer }))
  return true
})()`

test('a sound of ones own is read in the page and handed to the plugin',
  async (assert) => {
    await onPage('level', async ({ tab, does, told }) => {
      const mine = (msg) => does('tell', {
        type: 'side',
        data: { kind: 'mine', mine: null, read: false, rate: 48000, ...msg }
      })
      await mine({})
      await tab.evaluate(drops('verse.wav', 'RIFF'))
      await does('wait', 700)
      const { name, rate, frames, from, of } = (await told('mine')).at(-1)
      assert.deepEqual([name, rate, from, of], ['verse.wav', 48000, 0, 1])
      // Read at the plugin's rate, whatever the file's.
      assert.is(frames, 48000)
      const bytes = (await told('mine_part'))
        .map((part) => Buffer.from(part, 'base64').length)
        .reduce((all, x) => all + x, 0)
      assert.is(bytes, frames * 8)
      assert.is((await told('reads_mine')).at(-1), true)
      await mine({ mine: { name, from, of, long: 1 }, read: true })
      const said = await tab.evaluate(
        "document.querySelector('.look-caption').textContent")
      assert.true(said.endsWith('from verse.wav'), said)

      await does('click', '.look-mine')
      await does('click', { sel: '.kit-pop button', text: 'Let it go' })
      assert.is((await told('mine')).at(-1), null)
      assert.is((await told('reads_mine')).at(-1), false)
    })
  })

test('a file that is no sound says so and is not handed over',
  async (assert) => {
    await onPage('level', async ({ tab, does, told }) => {
      await does('tell', {
        type: 'side',
        data: { kind: 'mine', mine: null, read: false, rate: 48000 }
      })
      await tab.evaluate(drops('broken.wav', 'NOPE'))
      await does('wait', 500)
      assert.deepEqual(await told('mine'), [])
      const said = await tab.evaluate(
        "document.querySelector('.look-side').textContent")
      assert.true(said.includes('broken.wav could not be read as a sound'))
    })
  })

test('what the host asked is a list of its own beside what was moved',
  async (assert) => {
    await onPage('changes', async ({ tab, does }) => {
      const shown = () => tab.evaluate(`[...document
        .querySelectorAll('.look-moves')].filter((el) => !el.hidden)
        .map((el) => el.className)`)
      assert.deepEqual(await shown(), ['look-moves'])
      await picks(does, 'Settings moved', 'What the host asked')
      assert.deepEqual(await shown(), ['look-moves look-asked'])
    })
    await onPage('asked', async ({ tab, does }) => {
      const text = await tab.evaluate(
        'document.querySelector(\'.look-asked\').textContent')
      assert.true(text.includes('to write a file at 48 kHz'), text)
      assert.true(/Played \d+ blocks of \d+/.test(text), text)
      const over = await tab.evaluate(
        'document.querySelector(\'.look-caption\').textContent')
      assert.true(over.startsWith('What your host has asked'), over)
      // One of another maker's says nothing of its host.
      await does('tell', {
        type: 'side', data: { kind: 'asked', calls: null }
      })
      const none = await tab.evaluate(
        'document.querySelector(\'.look-caption\').textContent')
      assert.true(none.startsWith('Nothing is known'), none)
    })
  })
