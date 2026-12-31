// Kit EQ's page is the kit's equaliser, which the gallery tests. What is
// only here is the column beside it, worked in a browser.

import test from 'mvt'
import { keptBrowser } from '../../../scripts/lib/browser.js'
import {
  STEPS, openScene, readScenes, withSite, writeScene
} from '../../../scripts/shots.js'

const { withBrowser, close } = keptBrowser()
test.after(close)

const onPage = (values, fn) => {
  const editor = readScenes('kit-eq').find(({ name }) => name === 'editor')
  const scene = { ...editor, values: { ...editor.values, ...values }, steps: [] }
  return withSite('kit-eq', [scene], ({ site, dumped }) =>
    withBrowser(async (browser) => {
      const url = writeScene(site, scene.name, dumped.scenes[scene.name])
      return fn(await openScene(browser, url, scene, dumped.size))
    }))
}

test('the line over the column fits it, however much Auto gain comes to', async (assert) => {
  // Nearly all of the sound down by a good deal.
  const loud = { eq3_shape: 'High shelf', eq3_hz: 100, eq3_gain: -24 }
  const cases = [
    [{ auto_gain: 'Off' }, /^Auto gain$/],
    [{ auto_gain: 'On' }, /^Auto gain [+-]\d\.\d dB$/],
    [{ auto_gain: 'On', ...loud }, /^Auto gain [+-]\d\d\.\d dB$/]
  ]
  for (const [values, says] of cases) {
    await onPage(values, async (tab) => {
      const [text, over, apart] = await tab.evaluate(`(() => {
        const row = document.querySelector('.eq-top')
        const edge = (el) => el.getBoundingClientRect()
        const seen = [...row.children].map(edge)
        return [
          row.querySelector('.kit-option').textContent,
          Math.max(...seen.map((r) => r.right)) - edge(row).right,
          Math.min(...seen.slice(1).map((r, i) => r.left - seen[i].right))
        ]
      })()`)
      assert.true(says.test(text), text)
      assert.true(over < 0.5, `${text}: ${over} px past the column`)
      assert.true(apart >= 3.5, `${text}: ${apart} px apart`)
      await STEPS.away(tab)
    })
  }
})
