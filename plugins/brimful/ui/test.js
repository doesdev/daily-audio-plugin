// What Brimful's picture says of how loud it is, and Learn on its own
// page: what it asks of the side, and what it puts.

import test from 'mvt'
import { keptBrowser } from '../../../scripts/lib/browser.js'
import {
  STEPS, openScene, readScenes, withSite, writeScene
} from '../../../scripts/shots.js'
import { against, loudSaid, readingOf } from './told.js'

test('a reading comes back from the share it was sent as', (assert) => {
  assert.is(readingOf(0, [-70, 5]), null)
  assert.is(readingOf(0.8, [-70, 5]), -10)
})

test('it says how far the loudness is from the target', (assert) => {
  assert.is(against(-9.2, -14), '4.8 over -14')
  assert.is(against(-14.5, -13.5), '1.0 under -13.5')
  assert.is(against(-14.01, -14), 'on -14')
})

test('the loudness is said longest first, PLR the first to go', (assert) => {
  const now = { integrated: -9.2, range: 4.1, peak: -1 }
  const least = '-9.2 integrated'
  const said = `${least}, 4.8 over -14, range 4.1 LU`
  assert.deepEqual(loudSaid(now, -14), [
    `${said}, true peak -1.0, PLR 8.2`, `${said}, true peak -1.0`, said, least
  ])
  assert.deepEqual(loudSaid({ ...now, peak: null }, -14), [said, least])
  assert.deepEqual(loudSaid({ ...now, integrated: null }, -14),
    ['Nothing counted yet'])
})

const { withBrowser, close } = keptBrowser()
test.after(close)

test('Learn listens, sets and can be undone in one step', async (assert) => {
  const scene = readScenes('brimful').find(({ name }) => name === 'resting')
  await withSite('brimful', [scene], ({ site, dumped }) =>
    withBrowser(async (browser) => {
      const url = writeScene(site, scene.name, dumped.scenes[scene.name])
      const tab = await openScene(browser, url, scene, dumped.size)
      const { params } = dumped.scenes[scene.name]
      const at = (key) => params.findIndex((row) => row.key === key)
      const learn = '.kit-learn-go'
      const reads = (sel) => tab.evaluate(
        `document.querySelector('${sel}').textContent`)
      const says = async (learn) => {
        await STEPS.tell(tab, [{ type: 'side', data: { learn } }])
        await STEPS.wait(tab, [60])
      }
      const does = async (verb, ...args) => {
        await STEPS[verb](tab, args)
        await STEPS.wait(tab, [60])
      }
      const asked = () => tab.evaluate(`window.posted
        .filter(({ type, data }) => type === 'side' && data.learn)
        .at(-1).data.learn`)
      const last = (key) => tab.evaluate(`window.posted
        .filter((msg) => msg.type === 'set' && msg.id === ${params[at(key)].id})
        .at(-1)?.value ?? null`)
      await does('click', '.kit-tab:nth-child(1)')
      assert.is(await asked(), 'how')

      // A mark by its name moves the number.
      await does('click', '.kit-learn-row .kit-option:nth-child(4)')
      assert.is(await last('aim'), 0.25)
      assert.true(/^Loud: -6\.5 LUFS/.test(await reads('.kit-learn-said')))

      await does('click', learn)
      assert.is(await asked(), 'start')
      await says({ is: 'listening', secs: 1, loud: -120 })
      assert.true(await tab.evaluate(
        `document.querySelector('${learn}').disabled`))
      await says({ is: 'listening', secs: 9.5, loud: -12.3 })
      assert.is(await reads(learn), 'Set it')
      await does('click', learn)
      assert.is(await asked(), 'enough')
      await says({ is: 'working', open: true })
      assert.is(await reads(learn), 'Stop')

      // What it found is put, and one undo takes all of it back.
      await says({
        is: 'found',
        sets: [[at('gain_in'), 0.7], [at('push_low'), 0.6], [at('hold'), 1]],
        says: ['Rides the low end by itself, and keeps its place'],
        loud: -7.5,
        asked: -7.5,
        harm: 0.9,
        plain: 1,
        fronts: 0
      })
      assert.is(await last('gain_in'), 0.7)
      assert.is(await last('hold'), 1)
      assert.true(/10% less damage/.test(await reads('.kit-learn-said')))
      await does('key', 'z', { ctrl: true })
      assert.is(await last('gain_in'), 0.5)
      assert.is(await last('hold'), 0)

      // A record that plays can give the mark, which goes only so far.
      await does('click', '.kit-learn-row > .kit-option:nth-child(3)')
      assert.is(await asked(), 'mark')
      await says({ is: 'listening', secs: 9, loud: -9, mark: true })
      assert.is(await reads(learn), 'Use it')
      await says({ is: 'mark', open: 9 })
      assert.is(await last('aim'), 0.5)
      await says({ is: 'mark', open: 22 })
      assert.is(await last('aim'), 1)
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
      await tab.close()
    }))
})
