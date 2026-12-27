// A sound brought in by the page (`sound.js`): what is worked out of a
// file, and the way from a file let go of to the plugin's side, driven
// on the gallery.

import test from 'mvt'
import {
  LONGEST_S, RATE, mixed, modePlace, nameOf, noteOf, packed, readAiff,
  soundSaid, startOf
} from './sound.js'
import { keptBrowser } from '../../scripts/lib/browser.js'
import {
  GLASS, openGallery, soundTold, withGallery
} from '../../scripts/gallery.js'
import { STEPS } from '../../scripts/shots.js'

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

test('a second and a half is sent, from where it starts', (assert) => {
  const long = new Float32Array(60 * RATE)
  long.fill(0.4, 5 * RATE)
  const sent = startOf(long)

  assert.is(sent.length, LONGEST_S * RATE)
  const at = sent.findIndex((v) => v > 0)
  assert.true(at > 0 && at < 0.003 * RATE, `it starts at ${at}`)
  assert.is(startOf(new Float32Array(100)).length, 100)
})

test('what is sent is 16 bits a sample, as tall as they go', (assert) => {
  const few = Float32Array.from([0, 0.25, -0.5])
  const bytes = Buffer.from(packed(few), 'base64')

  assert.deepEqual([0, 2, 4].map((at) => bytes.readInt16LE(at)),
    [0, 16384, -32767])
  const long = Float32Array.from({ length: 72000 }, (_, i) => Math.sin(i))
  assert.is(Buffer.from(packed(long), 'base64').length, 144000)
})

// An AIFF of two channels, 16 bits a sample, at `rate` in whole hertz.
const aiff = (rows, { kind = 'AIFF', packing, rate = 44100 } = {}) => {
  const data = Buffer.alloc(8 + rows.length * 4)
  const put = packing === 'sowt' ? 'writeInt16LE' : 'writeInt16BE'
  rows.forEach(([l, r], i) => {
    data[put](l, 8 + 4 * i)
    data[put](r, 10 + 4 * i)
  })
  const form = Buffer.alloc(packing ? 24 : 18)
  form.writeUInt16BE(2, 0)
  form.writeUInt32BE(rows.length, 2)
  form.writeUInt16BE(16, 6)
  const power = Math.floor(Math.log2(rate))
  form.writeUInt16BE(16383 + power, 8)
  form.writeUInt32BE(rate * 2 ** (31 - power), 10)
  if (packing) form.write(packing, 18, 'latin1')
  const chunk = (name, body) => {
    const head = Buffer.alloc(8)
    head.write(name, 0, 'latin1')
    head.writeUInt32BE(body.length, 4)
    return Buffer.concat([head, body])
  }
  const whole = Buffer.concat([
    Buffer.from(kind, 'latin1'), chunk('COMM', form), chunk('SSND', data)
  ])
  return new Uint8Array(chunk('FORM', whole)).buffer
}

test('an AIFF is read, either way round, and one packed is left', (assert) => {
  const rows = [[16384, -16384], [8192, 0]]
  const want = [[0.5, 0.25], [-0.5, 0]]
  const cases = [
    ['as it is', {}], ['as Logic writes it', { kind: 'AIFC', packing: 'sowt' }],
    ['at 96 kHz', { rate: 96000 }]
  ]

  cases.forEach(([name, how]) => {
    const { rate, channels } = readAiff(aiff(rows, how))
    assert.is(rate, how.rate ?? 44100, name)
    assert.deepEqual(channels.map((x) => [...x]), want, name)
  })
  assert.is(readAiff(aiff(rows, { kind: 'AIFC', packing: 'ima4' })), null)
  assert.is(readAiff(new ArrayBuffer(4)), null)
  assert.is(readAiff(new Uint8Array(200).buffer), null)
  // Cut short, it is what there is of it.
  const cut = aiff(rows).slice(0, -4)
  assert.is(readAiff(cut).channels[0].length, 1)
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
    await letGo(tab, 'notes.txt', "'not a sound'")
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
      assert.is(await tab.evaluate(changed), 'true')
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
