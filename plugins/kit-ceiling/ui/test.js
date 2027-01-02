// What Kit Ceiling's picture says was taken, held to what it was told.

import test from 'mvt'
import { keptBrowser } from '../../../scripts/lib/browser.js'
import {
  openScene, readScenes, withSite, writeScene
} from '../../../scripts/shots.js'

const { withBrowser, close } = keptBrowser()
test.after(close)

test('what is taken off a peak over full scale is counted whole', async (assert) => {
  const scene = readScenes('kit-ceiling').find(({ name }) => name === 'editor')
  await withSite('kit-ceiling', [scene], ({ site, dumped }) =>
    withBrowser(async (browser) => {
      const shown = dumped.scenes[scene.name]
      const url = writeScene(site, scene.name, shown)
      const tab = await openScene(browser, url, scene, dumped.size)
      const [came, went] = ['came', 'went'].map((key) =>
        shown.meters.findIndex((row) => row.key === key))
      const took = scene.steps
        .filter(([verb, msg]) => verb === 'tell' && msg.levels)
        .map(([, { levels }]) => 60 * (levels[came] - levels[went]))
      const most = Math.max(...took)
      assert.true(most > 3, 'the scene has peaks well over full scale')
      const said = await tab.evaluate(
        "document.querySelector('.kit-limit-most').textContent")
      assert.is(parseFloat(said).toFixed(1), most.toFixed(1))
      if (tab.errors.length) throw new Error(tab.errors.join('; '))
      await tab.close()
    }))
})
