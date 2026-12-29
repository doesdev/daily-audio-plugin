// A sound brought in by the page (`sound.js`): what is worked out of a
// file, and the way from a file let go of to the plugin's side, driven
// on the gallery.

import test from 'mvt'
import {
  lookedAt, mixed, modePlace, noteOf, partMoved, partTyped, soundSaid
} from './sound.js'
import { nameOf } from './sound-file.js'
import { keptBrowser } from '../../scripts/lib/browser.js'
import {
  FILED, GLASS, openGallery, soundTold, withGallery
} from '../../scripts/gallery.js'
import { STEPS, unhelped } from '../../scripts/shots.js'

const { withBrowser, close } = keptBrowser()
test.after(close)

test('two channels are one, and two upside down are not nothing', (assert) => {
  const x = Float32Array.from([0.5, -0.25, 1])
  const flat = Float32Array.from([0, 0, 0])
  const down = x.map((v) => -v)

  assert.deepEqual([...mixed([x])], [...x])
  assert.deepEqual([...mixed([x, x])], [...x])
  assert.deepEqual([...mixed([x, flat])], [0.25, -0.125, 0.5])
  assert.deepEqual([...mixed([x, down])], [...x])
})

test('a part moves along its file, and either end by itself', (assert) => {
  const part = { from: 2, long: 1 }
  const cases = [
    ['along', 'both', 4, [4, 1]],
    ['past the start', 'both', -1, [0, 1]],
    ['past the end', 'both', 9.8, [9, 1]],
    ['its start', 'from', 2.4, [2.4, 0.6]],
    ['its start, too far back', 'from', 0.5, [1.5, 1.5]],
    ['its start, onto its end', 'from', 3.5, [2.95, 0.05]],
    ['its end', 'to', 2.5, [2, 0.5]],
    ['its end, too far on', 'to', 9, [2, 1.5]],
    ['its end, onto its start', 'to', 1, [2, 0.05]]
  ]
  const near = (a, b) => Math.abs(a - b) < 1e-9
  cases.forEach(([name, end, at, [from, long]]) => {
    const to = partMoved(part, end, at, 10)
    assert.true(near(to.from, from) && near(to.long, long),
      `${name}: ${JSON.stringify(to)}`)
  })
  // A file shorter than the most that is played.
  const { from, long } = partMoved({ from: 0, long: 0.4 }, 'to', 3, 0.4)
  assert.deepEqual([from, long], [0, 0.4])
})

test('a place in a file is typed in seconds or as a clock has it', (assert) => {
  const cases = [
    ['12.5', 12.5], ['12.5 s', 12.5], ['0:12.5', 12.5], ['1:02', 62],
    ['250 ms', 0.25], ['12,5', 12.5], ['', null], ['soon', null], ['-1', null]
  ]
  cases.forEach(([text, want]) => assert.is(partTyped(text), want, text))
})

test('what was found is said in a line', (assert) => {
  assert.is(soundSaid(GLASS), 'On G#5, 6 modes, 1.50 s')
  assert.is(soundSaid({ ...GLASS, pitched: false, modes: [[1, 1, 1]] }),
    'On no one note, 1 mode, 1.50 s')
  assert.deepEqual([440, 261.63, 32.7].map(noteOf), ['A4', 'C4', 'C1'])
  assert.deepEqual(['Kick 01.wav', 'v1.2 tap.aiff', 'plain'].map(nameOf),
    ['Kick 01', 'v1.2 tap', 'plain'])
  const { x, y } = modePlace([1, 1], 60, 1)
  assert.deepEqual([x, y], [0, 1])
})

// ---- the page

const told = "window.posted.filter(({ type }) => type !== 'steps')"
const sounds = `${told}.filter(({ type }) => type === 'side')
  .map(({ data }) => data.sound)`
const text = (tab, sel) => tab.evaluate(
  `document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`)

const onSound = (steps, fn, page = 'sound') => withGallery((site) =>
  withBrowser(async (browser) => {
    const scene = { name: 'test', page, steps }
    const tab = await openGallery(browser, site, scene)
    try {
      await fn(tab)
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
    } finally {
      await tab.close()
    }
  }))

const say = (tab, more) => STEPS.tell(tab, soundTold(more).slice(1))

// Lets go of a file over the glass: `body` makes its bytes in the page.
const letGo = (tab, name, body) => tab.evaluate(`(() => {
  const dataTransfer = new DataTransfer()
  dataTransfer.items.add(new File([${body}], ${JSON.stringify(name)}))
  const on = document.querySelector('.kit-glass')
  const event = (kind) => new DragEvent(kind,
    { bubbles: true, cancelable: true, dataTransfer })
  on.dispatchEvent(event('dragenter'))
  window.held = !document.querySelector('.kit-drop').hidden
  on.dispatchEvent(event('dragover'))
  return on.dispatchEvent(event('drop'))
})()`)

const until = async (tab, js) => {
  for (let i = 0; i < 100; i++) {
    const got = await tab.evaluate(js)
    if (got) return got
    await new Promise((resolve) => setTimeout(resolve, 50))
  }
  throw new Error(`never: ${js}`)
}

const TONE = `(() => {
  const n = 22050
  const view = new DataView(new ArrayBuffer(44 + 2 * n))
  const word = (at, s) => [...s].forEach((c, k) =>
    view.setUint8(at + k, c.charCodeAt(0)))
  word(0, 'RIFF'); view.setUint32(4, 36 + 2 * n, true); word(8, 'WAVEfmt ')
  view.setUint32(16, 16, true); view.setUint16(20, 1, true)
  view.setUint16(22, 1, true); view.setUint32(24, 44100, true)
  view.setUint32(28, 88200, true); view.setUint16(32, 2, true)
  view.setUint16(34, 16, true); word(36, 'data')
  view.setUint32(40, 2 * n, true)
  for (let i = 0; i < n; i++) {
    view.setInt16(44 + 2 * i, 9000 * Math.sin(i / 10), true)
  }
  return view.buffer
})()`

test('a file let go of anywhere on the editor is read and handed to the side',
  async (assert) => {
    await onSound([soundTold()], async (tab) => {
      // Refused to the webview, which would open it in place of the page.
      assert.false(await letGo(tab, 'A tap.wav', TONE))
      assert.true(await tab.evaluate('window.held'))
      assert.true(await tab.evaluate(
        "document.querySelector('.kit-drop').hidden"))
      const sent = await until(tab, `${sounds}.find(({ take }) => take)`)
      assert.is(sent.take.name, 'A tap')
      const samples = Buffer.from(sent.take.data, 'base64').length / 2
      assert.true(Math.abs(samples - 24000) < 60, `half a second: ${samples}`)
      assert.is(await text(tab, '.kit-open-sound span'), 'Listening')
      // It is no preset, and nothing says it was tried as one.
      assert.false((await text(tab, '.kit-foot')).includes('Not pasted'))
    })
  })

test('a sound brought in is one step to undo, with what it moves',
  async (assert) => {
    await onSound([soundTold()], async (tab) => {
      const shape = 'window.kit.store.get().values[4]'
      const was = await tab.evaluate(shape)
      await say(tab, { now: GLASS, took: true })
      assert.is(await text(tab, '.kit-open-sound span'), 'Glass')
      assert.not(await tab.evaluate(shape), was)

      await STEPS.key(tab, ['z', { ctrl: true }])
      assert.is(await tab.evaluate(shape), was)
      assert.is(await text(tab, '.kit-open-sound span'), 'None')
      assert.deepEqual((await tab.evaluate(sounds)).at(-1), { use: null })
      assert.true(await tab.evaluate(
        "document.querySelector('.kit-undo').disabled"))

      await STEPS.key(tab, ['z', { ctrl: true, shift: true }])
      assert.deepEqual((await tab.evaluate(sounds)).at(-1), { use: 'glass' })
    })
  })

const shown = "document.querySelector('.kit-sound-file')"
const partAt = (tab) => tab.evaluate(`(() => {
  const box = ${shown}.getBoundingClientRect()
  const [lo, hi] = ['lo', 'hi'].map((end) => {
    const { left, width } =
      ${shown}.querySelector('.kit-sound-' + end).getBoundingClientRect()
    return (left + width / 2 - box.left) / box.width
  })
  return { lo, hi, left: box.left, width: box.width, y: box.top + 20 }
})()`)
// Takes hold at `from` and lets go at `to`, both parts of the way along.
const dragFile = (tab, from, to, how = {}) => tab.evaluate(`(() => {
  const box = ${shown}.getBoundingClientRect()
  const at = (kind, part) => ${shown}.dispatchEvent(new PointerEvent(kind, {
    bubbles: true, button: 0, pointerId: 1, clientY: box.top + 20,
    clientX: box.left + part * box.width, ...${JSON.stringify(how)}
  }))
  ${shown}.setPointerCapture = () => {}
  at('pointerdown', ${from}); at('pointermove', ${to}); at('pointerup', ${to})
})()`)
const parts = `${sounds}.filter(({ part }) => part).map(({ part }) => part)`
const about = (a, b) => Math.abs(a - b) < 0.02

test('a file is drawn whole, and the part of it that is played is dragged',
  async (assert) => {
    const steps = [soundTold({ now: FILED }), ['click', '.kit-open-sound']]
    await onSound(steps, async (tab) => {
      const { lo, hi } = await partAt(tab)
      assert.true(about(lo, 0.2) && about(hi, 0.35), `${lo} to ${hi}`)

      // Ten seconds of it: along, by either end, and to where it is put.
      const cases = [
        ['along', [0.27, 0.47], {}, [4, 1.5]],
        ['its end', [0.548, 0.5], {}, [4, 1.02]],
        ['its start', [0.402, 0.45], {}, [4.48, 0.54]],
        ['where it is put', [0.8, 0.8], {}, [8, 0.54]],
        ['finely', [0.827, 0.927], { shiftKey: true }, [8.1, 0.54]]
      ]
      for (const [name, [from, to], how, [at, long]] of cases) {
        await dragFile(tab, from, to, how)
        const sent = (await tab.evaluate(parts)).at(-1)
        assert.true(about(sent.from, at) && about(sent.long, long),
          `${name}: ${JSON.stringify(sent)}`)
      }
      assert.is((await tab.evaluate(parts)).length, cases.length)
      // It stays where it was put while it is listened to.
      assert.true(about((await partAt(tab)).lo, 0.81))
      assert.is(await text(tab, '.kit-open-sound span'), 'Listening')
    })
  })

test('a part of a whole minute can still be taken hold of by its middle',
  async (assert) => {
    const now = { ...FILED, file: { ...FILED.file, seconds: 60, from: 30 } }
    const steps = [soundTold({ now }), ['click', '.kit-open-sound']]
    await onSound(steps, async (tab) => {
      const { width } = await partAt(tab)
      // A few pixels to either side of its middle, and past its ends.
      const cases = [
        ['its middle', 30.75, 0, 'both'],
        ['left of it', 30.75, -2.5, 'both'],
        ['right of it', 30.75, 2.5, 'both'],
        ['its start, from outside', 30, -4, 'from'],
        ['its end, from outside', 31.5, 4, 'to']
      ]
      for (const [name, at, by, end] of cases) {
        const held = await tab.evaluate(`(() => {
          const box = ${shown}.getBoundingClientRect()
          const tell = (kind) => ${shown}.dispatchEvent(new PointerEvent(kind, {
            bubbles: true, button: 0, pointerId: 1,
            clientX: box.left + ${at / 60 * width + by}
          }))
          ${shown}.setPointerCapture = () => {}
          tell('pointerdown')
          const { held } = ${shown}.dataset
          tell('pointerup')
          return held
        })()`)
        assert.is(held, end, name)
      }
      // Taken hold of and let go of where it was, it is left alone.
      assert.is((await tab.evaluate(parts)).length, 0)
    })
  })

test('a part taken is one step to undo, and moves no setting',
  async (assert) => {
    const steps = [soundTold(), ['click', '.kit-open-sound']]
    await onSound(steps, async (tab) => {
      const shape = 'window.kit.store.get().values[4]'
      const other = { ...FILED, id: 'other' }
      other.file = { ...FILED.file, from: 5 }
      await say(tab, { now: FILED })
      const was = await tab.evaluate(shape)
      await dragFile(tab, 0.27, 0.57)
      await say(tab, { now: other, took: true, part: true })
      assert.is(await tab.evaluate(shape), was)
      assert.true(about((await partAt(tab)).lo, 0.5))

      await STEPS.key(tab, ['z', { ctrl: true }])
      assert.deepEqual((await tab.evaluate(sounds)).at(-1), { use: FILED.id })
      await say(tab, { now: FILED })
      assert.true(about((await partAt(tab)).lo, 0.2))
    })
  })

test('the keys move a part, and send it once they rest', async (assert) => {
  const steps = [soundTold({ now: FILED }), ['click', '.kit-open-sound']]
  await onSound(steps, async (tab) => {
    const press = (key, end, more = {}) => tab.evaluate(`(() => {
      const el = ${shown}.querySelector('.kit-sound-${end}')
      el.focus()
      el.dispatchEvent(new KeyboardEvent('keydown', {
        key: ${JSON.stringify(key)}, bubbles: true, cancelable: true,
        ...${JSON.stringify(more)}
      }))
      return el.getAttribute('aria-valuetext')
    })()`)
    await press('ArrowRight', 'part')
    assert.is(await press('ArrowRight', 'part'), '2.02 s to 3.52 s')
    assert.is(await press('ArrowLeft', 'hi', { shiftKey: true }), '3.519 s')
    assert.is((await tab.evaluate(parts)).length, 0)
    const [sent, ...more] = await until(tab, `((all) => all.length && all)(
      ${parts})`)
    assert.is(more.length, 0)
    assert.true(about(sent.from, 2.02) && about(sent.long, 1.499))
    // The keyboard stays where it was through what is told.
    await say(tab, { now: FILED })
    assert.true(await tab.evaluate(
      "document.activeElement.matches('.kit-sound-hi')"))
  })
})

test('where a part begins and how long it is are typed', async (assert) => {
  const steps = [soundTold({ now: FILED }), ['click', '.kit-open-sound']]
  await onSound(steps, async (tab) => {
    const type = async (k, words) => {
      await tab.evaluate(`(() => {
        const out = document.querySelectorAll(
          '.kit-drawer .kit-sound-where output')[${k}]
        out.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
        const input = out.querySelector('input')
        input.value = ${JSON.stringify(words)}
        input.dispatchEvent(new KeyboardEvent('keydown',
          { key: 'Enter', bubbles: true }))
      })()`)
      return (await tab.evaluate(parts)).at(-1)
    }
    assert.deepEqual(await type(0, '7.25'), { from: 7.25, long: 1.5 })
    assert.deepEqual(await type(1, '300 ms'), { from: 7.25, long: 0.3 })
    assert.true(await tab.evaluate(`document.activeElement ===
      document.querySelectorAll('.kit-sound-where output')[1]`))
    // What is no place changes nothing.
    await type(0, 'soon')
    assert.is((await tab.evaluate(parts)).length, 2)
  })
})

test('a drag and words half typed are left alone by what is told, and it is ' +
  'drawn once they are done', async (assert) => {
  const steps = [soundTold({ now: FILED }), ['click', '.kit-open-sound']]
  await onSound(steps, async (tab) => {
    const input = "document.querySelector('.kit-sound-where input')"
    await tab.evaluate(`document.querySelector('.kit-sound-where output')
      .dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))`)
    await tab.evaluate(`${input}.value = '3.2'`)
    await say(tab, { now: FILED })
    assert.is(await tab.evaluate(`${input}?.value`), '3.2')
    const name = '.kit-drawer .kit-prefs-name'
    await say(tab, { now: { ...FILED, name: 'Another' } })
    assert.true((await text(tab, name)).startsWith('Taps'))
    await tab.evaluate(`${input}.dispatchEvent(
      new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`)
    await until(tab, `document.querySelector('${name}').textContent
      .startsWith('Another')`)
    assert.is((await tab.evaluate(parts)).length, 0)

    // Taken hold of, told something, and let go of.
    const at = (kind, part) => tab.evaluate(`(() => {
      const box = ${shown}.getBoundingClientRect()
      ${shown}.setPointerCapture = () => {}
      ${shown}.dispatchEvent(new PointerEvent('${kind}', {
        bubbles: true, button: 0, pointerId: 1,
        clientX: box.left + ${part} * box.width
      }))
    })()`)
    await at('pointerdown', 0.27)
    await at('pointermove', 0.37)
    await say(tab, { now: FILED })
    await at('pointermove', 0.47)
    await at('pointerup', 0.47)
    const [sent] = await tab.evaluate(parts)
    assert.true(about(sent.from, 4), JSON.stringify(sent))
    await until(tab, `document.querySelector('${name}').textContent
      .startsWith('Taps')`)
  })
})

// The wheel over the strip, `part` of the way along it.
const wheel = (tab, part, how) => tab.evaluate(`(() => {
  const box = ${shown}.getBoundingClientRect()
  return ${shown}.dispatchEvent(new WheelEvent('wheel', {
    bubbles: true, cancelable: true, clientY: box.top + 20,
    clientX: box.left + ${part} * box.width, ...${JSON.stringify(how)}
  }))
})()`)
const said = (tab, key) => tab.evaluate(
  `${sounds}.filter((one) => '${key}' in one).map((one) => one.${key})`)

test('what is looked at of a file keeps in place what it is looked at by',
  (assert) => {
    const cases = [
      ['half of it, by a quarter', [0, 60], 0.5, 15, [7.5, 30]],
      ['by its start', [0, 60], 0.5, 0, [0, 30]],
      ['all of it, from anywhere', [10, 2], Infinity, 11, [0, 60]],
      ['out past its end', [50, 10], 2, 50, [40, 20]],
      ['no closer than the least that is played', [0, 60], 1e-9, 30,
        [29.975, 0.05]]
    ]
    cases.forEach(([name, [from, long], times, at, want]) => {
      const got = lookedAt({ from, long }, times, at, 60)
      assert.true(Math.abs(got.from - want[0]) < 1e-6 &&
        Math.abs(got.long - want[1]) < 1e-6, `${name}: ${JSON.stringify(got)}`)
    })
  })

test('the wheel looks closer at a file, which is drawn finely once it rests',
  async (assert) => {
    const steps = [soundTold({ now: FILED }), ['click', '.kit-open-sound']]
    await onSound(steps, async (tab) => {
      const whole = await partAt(tab)
      // By where the part begins, which so stays where it is. The drawer
      // does not roll meanwhile.
      for (let k = 0; k < 5; k++) {
        assert.false(await wheel(tab, 0.2, { deltaY: -100 }))
      }
      const close = await partAt(tab)
      assert.true(Math.abs(close.lo - whole.lo) < 0.01, `${close.lo}`)
      const long = 10 / 1.25 ** 5
      assert.true(Math.abs(close.hi - close.lo - 1.5 / long) < 0.01)

      // Asked for once, for what it came to.
      await until(tab, `${sounds}.some(({ look }) => look)`)
      const [look, ...more] = await said(tab, 'look')
      assert.is(more.length, 0)
      assert.true(about(look.long, long) && about(look.from, 2 - 0.2 * long))
      await tab.evaluate(`window.kit.receive({ type: 'side', data: { sound: {
        look: { ...${JSON.stringify(look)}, shape: Array(960).fill(0.5) }
      } } })`)
      assert.is(await tab.evaluate(`${shown}.dataset.closer`), 'true')

      // A hand moves it by what is shown.
      await dragFile(tab, 0.3, 0.4)
      const [sent] = await tab.evaluate(parts)
      assert.true(about(sent.from, 2 + 0.1 * long), JSON.stringify(sent))

      // Along it with Shift, and out to all of it.
      const { lo } = await partAt(tab)
      await wheel(tab, 0.5, { deltaX: 100, shiftKey: true })
      assert.true(Math.abs((await partAt(tab)).lo - (lo - 1 / 8)) < 0.01)
      for (let k = 0; k < 9; k++) await wheel(tab, 0.5, { deltaY: 100 })
      assert.is(await tab.evaluate(`${shown}.dataset.whole`), 'true')
      assert.is(await tab.evaluate(`${shown}.dataset.closer`), 'false')
    })
  })

test('the keys look closer too, and what they move is kept in sight',
  async (assert) => {
    const steps = [soundTold({ now: FILED }), ['click', '.kit-open-sound']]
    await onSound(steps, async (tab) => {
      const press = (el, key) => tab.evaluate(`(() => {
        const el = document.querySelector('${el}')
        el.focus()
        return el.dispatchEvent(new KeyboardEvent('keydown',
          { key: '${key}', bubbles: true, cancelable: true }))
      })()`)
      for (let k = 0; k < 2; k++) assert.false(await press('.kit-sound-lo', '+'))
      const { lo, hi } = await partAt(tab)
      assert.true(about(hi - lo, 0.6), `${lo} to ${hi}`)
      await press('.kit-sound-part', 'End')
      const end = await partAt(tab)
      assert.true(end.lo >= -0.001 && end.hi <= 1.001, JSON.stringify(end))
      await press('.kit-sound-lo', '0')
      assert.is(await tab.evaluate(`${shown}.dataset.whole`), 'true')
      // And two buttons, for a hand.
      const looks = '.kit-sound-looks button'
      await STEPS.click(tab, [`${looks}:last-child`])
      assert.is(await tab.evaluate(`${shown}.dataset.whole`), 'false')
      await STEPS.click(tab, [`${looks}:first-child`])
      assert.is(await tab.evaluate(`${shown}.dataset.whole`), 'true')
    })
  })

// The window giving the page a file, as it does one the side asked for.
const given = (name, body) => `window.kit.receive({
  type: 'given',
  name: ${JSON.stringify(name)},
  at: URL.createObjectURL(new Blob([${body}]))
})`
const give = (tab, name, body) => tab.evaluate(given(name, body))
const folder = '.kit-sound-folder'
const count = `${folder} button + small`

test('the next sound in its folder is a press away, and one step to undo',
  async (assert) => {
    const steps = [soundTold({ now: FILED }), ['click', '.kit-open-sound']]
    await onSound(steps, async (tab) => {
      assert.is(await text(tab, count), '3 of 41')
      const next = `${folder} button:last-child`
      await STEPS.click(tab, [next])
      await STEPS.click(tab, [next])
      assert.deepEqual(await said(tab, 'step'), [4, 5])
      assert.is(await text(tab, count), '5 of 41')

      // The one before it, which came first, is let go of. Both in one
      // go: given apart, a slow machine has read the first by then.
      const both = ['Taps on a tin.wav', 'Taps on a tray.wav']
      await tab.evaluate(both.map((name) => given(name, TONE)).join('\n'))
      await until(tab, `${sounds}.some(({ take }) => take)`)
      const takes = await said(tab, 'take')
      assert.deepEqual(takes.map(({ name, again }) => [name, again]),
        [['Taps on a tray', false]])
      // What is played stays to be seen, with the button still held.
      assert.is(await text(tab, '.kit-open-sound span'), 'Listening')
      assert.true(await tab.evaluate(`document.activeElement ===
        document.querySelector('${next}') && ${shown} !== null`))

      const beside = { at: 41, many: 41, last: 'Taps on a tin.wav', next: null }
      const now = {
        ...FILED,
        id: 'tray',
        name: 'Taps on a tray',
        file: { ...FILED.file, beside }
      }
      await say(tab, { now, took: true })
      assert.is(await text(tab, count), '41 of 41')
      // There is none after the last.
      await STEPS.click(tab, [next])
      assert.is((await said(tab, 'step')).length, 2)
      await STEPS.key(tab, ['z', { ctrl: true }])
      assert.deepEqual((await said(tab, 'use')).at(-1), 'taps')
    })
  })

test('one in the folder that is no sound after all is said and stepped over',
  async (assert) => {
    const steps = [soundTold({ now: FILED }), ['click', '.kit-open-sound']]
    await onSound(steps, async (tab) => {
      const next = `${folder} button:last-child`
      await STEPS.click(tab, [next])
      await give(tab, 'Torn.wav', "'not a sound'")
      await until(tab,
        "document.querySelector('.kit-open-sound').dataset.trouble === 'true'")
      assert.is(await text(tab, '.kit-open-sound span'), 'Taps on a glass')
      assert.is(await text(tab, count), '4 of 41')
      await STEPS.click(tab, [next])
      assert.deepEqual(await said(tab, 'step'), [4, 5])
    })
  })

test('a sound with no folder that is known has nothing to step through',
  async (assert) => {
    const now = { ...FILED, file: { ...FILED.file, beside: null } }
    const steps = [soundTold({ now }), ['click', '.kit-open-sound']]
    await onSound(steps, async (tab) => {
      assert.true(await tab.evaluate(
        `document.querySelector('${folder}').hidden`))
    })
  })

test('the file of a sound in a project opened again is read again, unasked',
  async (assert) => {
    const now = { ...FILED, file: null, was: true }
    await onSound([soundTold({ now })], async (tab) => {
      // Not until somebody looks.
      assert.is((await said(tab, 'again')).length, 0)
      await STEPS.click(tab, ['.kit-open-sound'])
      await say(tab, { now })
      assert.deepEqual(await said(tab, 'again'), [true])
      await give(tab, 'Taps on a glass.wav', TONE)
      await until(tab, `${sounds}.some(({ take }) => take)`)
      assert.true((await said(tab, 'take'))[0].again)
      assert.is(await text(tab, '.kit-open-sound span'), 'Taps on a glass')
      await say(tab, { now: FILED })
      assert.true(await tab.evaluate(`${shown} !== null`))
      assert.true(await tab.evaluate(
        "document.querySelector('.kit-undo').disabled"))
    })
  })

test('a sound whose file is not here is shown with nothing to drag',
  async (assert) => {
    const steps = [soundTold({ now: GLASS }), ['click', '.kit-open-sound']]
    await onSound(steps, async (tab) => {
      assert.true(await tab.evaluate(`${shown} === null`))
      assert.true(await tab.evaluate(
        "document.querySelector('.kit-sound-card') !== null"))
    })
  })

test('all there is to press says what it does with help on', async (assert) => {
  const steps = [soundTold({ now: FILED }), ['click', '.kit-open-sound']]
  await onSound(steps, async (tab) => {
    const mute = await tab.evaluate(unhelped)
    assert.deepEqual(mute.filter((one) => /sound|option/.test(one)), [])
    const said = (sel) => tab.evaluate(`import('./kit/kit.js').then(
      ({ tipFor }) => tipFor(document.querySelector('${sel}')))`)
    assert.true((await said('.kit-sound-lo')).includes('Shift'))
  })
})

test('A and B each have a sound of their own', async (assert) => {
  await onSound([soundTold()], async (tab) => {
    await STEPS.click(tab, ['.kit-compare'])
    await say(tab, { now: GLASS, took: true })
    await STEPS.click(tab, ['.kit-compare'])
    assert.deepEqual((await tab.evaluate(sounds)).at(-1), { use: null })
    await STEPS.click(tab, ['.kit-compare'])
    assert.deepEqual((await tab.evaluate(sounds)).at(-1), { use: 'glass' })
  })
})

test('one the kit has is a press away and says which it is', async (assert) => {
  const steps = [soundTold(), ['click', '.kit-open-sound']]
  await onSound(steps, async (tab) => {
    await STEPS.click(tab, [{ sel: '.kit-sound-own button', text: 'Wood' }])
    assert.deepEqual((await tab.evaluate(sounds)).at(-1), { use: 'wood' })
    assert.is(await text(tab, '.kit-drawer .kit-prefs-name'),
      'WoodListening to it')
    await say(tab, { now: { ...GLASS, id: 'wood', name: 'Wood' } })
    assert.is(await text(tab, '.kit-drawer .kit-prefs-name'),
      'WoodOn G#5, 6 modes, 1.50 s')
    assert.is(await tab.evaluate(
      "document.querySelectorAll('.kit-sound-modes path').length"), 6)
    assert.is(await text(tab, '.kit-sound-own [aria-pressed="true"]'), 'Wood')

    await STEPS.click(tab, [{ sel: '.kit-drawer button', text: 'Take it out' }])
    assert.deepEqual((await tab.evaluate(sounds)).at(-1), { use: null })
  })
})

test('a sound stands in for a list, and pressing one of those goes back',
  async (assert) => {
    await onSound([soundTold()], async (tab) => {
      const pressed = (kind) => tab.evaluate(`[...document.querySelectorAll(
        '.kit-foot .kit-${kind} [aria-pressed="true"]')]
        .map((el) => el.textContent)`)
      const own = '.kit-foot .kit-flag button'
      const [first] = await pressed('choice')

      // With none in, the switch puts nothing in the list's place.
      await STEPS.click(tab, [own])
      assert.deepEqual(await pressed('choice'), [first])
      assert.is((await pressed('flag')).length, 1)
      await say(tab, { now: GLASS })
      assert.deepEqual(await pressed('choice'), [])
      await STEPS.click(tab, ['.kit-foot .kit-choice button'])
      assert.is((await pressed('choice')).length, 1)
      assert.deepEqual(await pressed('flag'), [])
      await STEPS.click(tab, [own])
      assert.deepEqual(await pressed('choice'), [])
    }, 'struck')
  })

test('what is no sound is said in words, for nothing', async (assert) => {
  const steps = [soundTold({ now: GLASS }), ['click', '.kit-open-sound']]
  await onSound(steps, async (tab) => {
    await letGo(tab, 'notes.wav', "'not a sound'")
    const said = "document.querySelector('.kit-drawer small').textContent"
    await until(tab, `${said}.startsWith('That file is not')`)
    assert.is(await text(tab, '.kit-open-sound span'), 'Glass')
    assert.is((await tab.evaluate(sounds)).some(({ take }) => take), false)

    await say(tab, { now: GLASS, trouble: 'There is nothing to hear in it' })
    assert.is(await tab.evaluate(said), 'There is nothing to hear in it')
  })
})

test('a preset of the plugin\'s own brings its sound, as one step',
  async (assert) => {
    const steps = [soundTold(), ['click', '.kit-preset']]
    await onSound(steps, async (tab) => {
      await tab.evaluate(`[...document.querySelectorAll('.kit-preset-pick')]
        .find((el) => el.textContent.includes('Of glass')).click() ?? true`)
      assert.deepEqual((await tab.evaluate(sounds)).at(-1), { use: 'glass' })
      assert.is(await text(tab, '.kit-preset-at'), 'Of glass')
      await say(tab, { now: GLASS })
      const changed = 'document.querySelector(".kit-preset").dataset.changed'
      assert.is(await tab.evaluate(changed), 'false')
      await STEPS.click(tab, ['.kit-done'])
      await STEPS.key(tab, ['z', { ctrl: true }])
      assert.deepEqual((await tab.evaluate(sounds)).at(-1), { use: null })
      assert.is(await text(tab, '.kit-preset-at'), 'Init')
      assert.is(await tab.evaluate(changed), 'false')
    })
  })

test('a preset let go of on an editor that takes a sound is still a preset',
  async (assert) => {
    await onSound([soundTold()], async (tab) => {
      const preset = await tab.evaluate(`(() => {
        window.words = window.kit.store.get().values[0]
        return JSON.stringify({
          plugin: 'Gallery', name: 'From a friend', values: { drive: 0.75 }
        })
      })()`)
      await letGo(tab, 'one.json', JSON.stringify(preset))
      await until(tab, `document.querySelector('.kit-preset-at').textContent ===
        'From a friend'`)
      assert.false(await tab.evaluate(`${sounds}.some(({ take }) => take)`))
      assert.is(await text(tab, '.kit-open-sound span'), 'None')
    })
  })

test('a file let go of on an editor that takes none does nothing',
  async (assert) => {
    await withGallery((site) => withBrowser(async (browser) => {
      const tab = await openGallery(browser, site,
        { name: 'test', page: 'main', steps: [] })
      const left = await tab.evaluate(`(() => {
        const dataTransfer = new DataTransfer()
        dataTransfer.items.add(new File(['x'], 'a.wav'))
        return document.querySelector('.kit-glass').dispatchEvent(
          new DragEvent('drop', {
            bubbles: true, cancelable: true, dataTransfer
          }))
      })()`)
      assert.false(left)
      await tab.close()
    }))
  })
