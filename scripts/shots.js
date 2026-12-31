// `npm run shots -- PLUGIN [scene ...]`: a plugin's screenshots, from
// its page itself. The page is taken out of the plugin's own binary
// (its `spec` example), so what is shot is what a host would show, and
// opened in a headless browser over a stand-in host: a fake window.ipc
// that answers `ready` with the hello the code made for the scene's
// values. Each scene in plugins/PLUGIN/docs/scenes.json becomes
// docs/images/NAME.png at twice the window's pixels.
//
// A scene is { name, values, theme, steps, crop, width, height }:
// `values` sets settings and meters by key, in their own terms;
// `theme` is "dark" (the default) or "light"; `steps` are
// [verb, ...args] from STEPS below, run in order before the shot;
// `crop` names the element (or elements) to cut the shot down to.
//
// Motion is off for the shot, and a scene whose page throws or logs an
// error fails rather than being shot.

import { spawnSync } from 'node:child_process'
import {
  existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync
} from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { pathToFileURL } from 'node:url'
import {
  EQ_STRAIGHT, EQ_WALL, alikeOf, clips, eqCurve, eqDb, eqLive, eqMoved, eqNarrowed,
  leansOf, plainOf, sidesOf
} from '../kit/ui/kit.js'
import { eachAlone } from './lib/browser.js'
import { ROOT, exampleOf, pluginDir } from './lib/plugins.js'

const PAD = 8

const fail = (code, message) => Object.assign(new Error(message), { code })

export const readScenes = (plugin, root = ROOT) => {
  const file = join(pluginDir(plugin, root), 'docs', 'scenes.json')
  if (!existsSync(file)) throw fail('NOSCENES', `${file} is not there`)
  return JSON.parse(readFileSync(file, 'utf8'))
}

// Cargo where rustup puts it when it is not on PATH.
const cargo = () => process.env.CARGO || 'cargo'

// The program among what cargo says it built, a line of JSON to a thing.
export const programOf = (said, name) => said.split('\n')
  .filter((line) => line.startsWith('{'))
  .map((line) => JSON.parse(line))
  .find((one) => one.target?.name === name && one.executable)
  ?.executable ?? null

// The plugin's `spec` example, built, as a function: its stdout for
// `args`, given `input`. It is built once and then run by itself:
// cargo looks the whole workspace over each time it is asked, which a
// page of many files would pay for every one of.
const specOf = (plugin) => {
  const name = exampleOf(plugin, 'spec')
  const opts = { cwd: ROOT, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 }
  const built = spawnSync(
    cargo(),
    ['build', '-q', '-p', plugin, '--example', name, '--message-format',
      'json-render-diagnostics'],
    opts
  )
  if (built.error?.code === 'ENOENT') {
    throw fail('NOCARGO', 'cargo was not found: put it on PATH or set CARGO')
  }
  const program = built.status === 0 ? programOf(built.stdout, name) : null
  if (!program) {
    throw fail('SPEC', `${plugin}'s spec example did not build:\n` +
      built.stderr)
  }

  return (args, input = '') => {
    const run = spawnSync(program, args, { ...opts, input })
    if (run.status !== 0) {
      throw fail('SPEC', `${plugin}'s spec example failed:\n` +
        (run.stderr || run.error?.message))
    }
    return run.stdout
  }
}

// What the code says of the plugin: its hello, one per scene, the
// paths its page is made of and its window's size.
export const dump = (plugin, scenes, spec = specOf(plugin)) =>
  JSON.parse(spec(['--scenes'], JSON.stringify(scenes)))

// The page as the plugin's binary serves it, written under `site`.
const writeSite = (spec, paths, site) => paths.forEach((path) => {
  const file = join(site, path)
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, spec(['--asset', path]))
})

const STILL = `*, *::before, *::after {
  transition: none !important;
  animation: none !important;
  caret-color: transparent !important;
}`

// The host: answers `ready` with the scene's hello and keeps what the
// page posts, for tests to read. `find` is how steps and crops name an
// element: a selector, or { sel, text } for the one whose text starts
// with `text`.
const standIn = (hello, theme) => `
try { localStorage.setItem('kit-theme', ${JSON.stringify(theme)}) } catch {}
// Each scene starts at the plugin's own density and with the shortest
// past, whatever the last chose.
try { localStorage.removeItem('kit-density') } catch {}
try { localStorage.removeItem('kit-past') } catch {}
window.posted = []
window.find = (spec) => {
  if (typeof spec === 'string') return document.querySelector(spec)
  return [...document.querySelectorAll(spec.sel)]
    .find((el) => el.textContent.trim().startsWith(spec.text)) ?? null
}
window.ipc = { postMessage: (text) => {
  const msg = JSON.parse(text)
  window.posted.push(msg)
  if (msg.type === 'ready') window.kit.receive(${JSON.stringify(hello)})
} }
`

// The page for one scene, in the site; its file URL.
export const writeScene = (site, name, hello, theme = 'dark') => {
  const html = readFileSync(join(site, 'index.html'), 'utf8')
  const main = '<script type="module" src="main.js"></script>'
  if (!html.includes(main)) {
    throw fail('NOMAIN', 'index.html no longer loads main.js as expected')
  }

  writeFileSync(join(site, `standin-${name}.js`), standIn(hello, theme))
  const page = html
    .replace('</head>', `<style>${STILL}</style>\n</head>`)
    .replace(main, `<script src="standin-${name}.js"></script>\n${main}`)
  const file = join(site, `scene-${name}.html`)
  writeFileSync(file, page)
  return pathToFileURL(file).href
}

// ---- in the page

const frames = `new Promise((r) =>
  requestAnimationFrame(() => requestAnimationFrame(() => r(true))))`

const named = (spec) =>
  typeof spec === 'string' ? spec : `${spec.sel} "${spec.text}"`

const centre = (spec) => `(() => {
  const el = window.find(${JSON.stringify(spec)})
  if (!el) return null
  el.scrollIntoView({ block: 'nearest' })
  const r = el.getBoundingClientRect()
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 }
})()`

const folded = (spec) => `(() => {
  const el = window.find(${JSON.stringify(spec)})
  if (!el?.closest('.kit-header[data-fold]')) return false
  if (el.getClientRects().length) return false
  el.click()
  return true
})()`

const at = async (tab, spec) => {
  const point = await tab.evaluate(centre(spec))
  if (!point) throw fail('NOELEMENT', `nothing matches ${named(spec)}`)
  return point
}

const settles = `new Promise((done) => requestAnimationFrame(() =>
  requestAnimationFrame(() => setTimeout(done, 20))))`

const mouse = (tab, type, point, button = 'left') =>
  tab.send('Input.dispatchMouseEvent', {
    type, ...point, button, buttons: button === 'left' ? 1 : 0, clickCount: 1
  })

// A stereo sound as the host sends it: a middle and sides of two
// tones each, `mid` and `side` loud. Made, not random, so a picture of
// it is the same every time.
export const sound = (mid, side, n = 1024, start = 0) => {
  // Two tones and a hiss, the hiss from a count so it never changes.
  const hiss = (i, a) => ((Math.sin(i * 12.9898 * a + 4) * 43758.5453) % 1)
  const tone = (i, a, b) =>
    0.5 * Math.sin(i * a) + 0.2 * Math.sin(i * b + 1) + 0.3 * hiss(i, a)
  const level = (of, i) => (typeof of === 'function' ? of(i) : of)
  const whole = (of, a, b) => Array.from({ length: n }, (_, k) =>
    Math.round(level(of, start + k) * tone(start + k, a, b) * 16384))
  return {
    type: 'signal',
    rate: 48000,
    scale: 16384,
    input: whole(mid, 0.031, 0.47),
    output: whole(mid, 0.031, 0.47),
    side: whole(side, 0.083, 0.29)
  }
}

// That sound with its right `db` louder than its left, or its left the
// louder for a `db` under nought, and as loud together as it was.
const leaning = (msg, db) => {
  const [l, r] = [Math.pow(10, -db / 40), Math.pow(10, db / 40)]
  const { left, right } = sidesOf(msg)
  const mixed = (by) => left.map((v, i) =>
    Math.round((v * l + by * right[i] * r) / 2))
  return db ? { ...msg, output: mixed(1), side: mixed(-1) } : msg
}

// A run of that sound as a host sends it while it plays: a message
// every thirtieth of a second, each the latest 2048 samples with how
// much sound has gone by and how alike the plugin has measured the
// two sides to be, and with every third how much of each pitch is on
// the sides. The sides swell from `from` to `side` over the run, so
// the picture of left against right has somewhere to have been.
//
// `more.seconds` is how long it plays, two fifths of a second unless
// said. Over five, the sides take over for a moment three quarters of
// the way through, as a patch of sound out of phase does, so the
// trace of the number has something under nought to remember.
// `more.guard` is where the plugin's guard for bass on the sides is
// set, in Hz: a stand-in has no sound to work the pitches out from,
// so they are made up, bass and all, and what is under the guard is
// taken off as the plugin would have taken it. `more.followed` is for
// a plugin with a sidechain: with the same messages goes how loud
// what it follows is at each pitch, made up as a drum would be, a
// thump low down, a body over it and a little air on top.
const drum = Array.from({ length: 48 }, (_, k) => {
  const hz = 20 * Math.pow(1000, (k + 0.5) / 48)
  const hump = (at, wide, top) =>
    top * Math.exp(-Math.pow(Math.log(hz / at) / wide, 2))
  const level = hump(62, 0.5, 1) + hump(240, 0.9, 0.35) +
    hump(3200, 0.8, 0.2) + hump(9000, 0.5, 0.12)
  return Math.max(-120, Math.round(20 * Math.log10(level + 1e-6) - 8))
})
//
// `more.leans` is how much louder the right is than the left, in dB:
// the made sound leans neither way by itself.
const TICK = 1600
const HEARD = 14400
export const soundRun = (mid, side, from = side, more = {}) => {
  const { seconds = 0.4, guard = 0, followed = false, leans = 0 } = more
  const count = Math.round(seconds * 30)
  const all = count * TICK + 2048
  const over = (i) => seconds > 5 && i > all * 0.7 && i < all * 0.77
  const swell = (i) => (over(i)
    ? mid * 4
    : from + (side - from) * Math.min(1, i / (all - 2048)))
  const whole = leaning(sound(mid, swell, all, 0), leans)
  // How many samples have clipped by each of them, as the plugin counts.
  const ends = sidesOf(whole)
  const counts = [0]
  ends.left.forEach((l, i) => counts.push(counts[i] +
    clips(l / whole.scale) + clips(ends.right[i] / whole.scale)))
  const clippedBy = (end) => counts[end]
  const spread = (end, cut = guard) => {
    const now = swell(end - 1)
    const share = now * now / (mid * mid + now * now || 1)
    return Array.from({ length: 48 }, (_, k) => {
      const hz = 20 * Math.pow(1000, (k + 0.5) / 48)
      const bass = 0.3 * Math.exp(-Math.pow(Math.log(hz / 70) / 0.45, 2))
      const shaped = share * (0.6 + 0.8 * k / 48) + bass
      return Math.round(1000 * Math.min(1, hz < cut ? 0.02 : shaped))
    })
  }
  // How alike the two are in each of the five bands and which way they
  // lean, as the plugin works it out from the same transforms: here
  // from the middle's share, with the lean of the whole.
  const bands = (end) => {
    const all = spread(end)
    return Array.from({ length: 5 }, (_, band) => {
      const steps = all.slice(Math.round(band * 9.6),
        Math.round((band + 1) * 9.6))
      const share = steps.reduce((sum, v) => sum + v, 0) /
        steps.length / 1000
      return [Math.round((1 - 2 * share) * 1000) / 1000,
        (leans ?? 0) * band / 2]
    })
  }
  return Array.from({ length: count }, (_, k) => {
    const end = (k + 1) * TICK + 2048
    // All of it for the last second and a bit, which is all the
    // picture remembers; before that a sliver, to keep the run light.
    const sent = count - k <= 36 ? 2048 : 64
    const cut = (samples) => samples.slice(end - sent, end)
    const heard = (samples) => samples.slice(Math.max(0, end - HEARD), end)
    // What the plugin would have measured by now: its sum looks back
    // a third of a second.
    const sides = sidesOf({
      output: heard(whole.output), side: heard(whole.side)
    })
    const told = (of) =>
      Math.round(of(sides.left, sides.right) * 1000) / 1000
    return {
      ...whole,
      input: cut(whole.input),
      output: cut(whole.output),
      side: cut(whole.side),
      at: end,
      alike: told(alikeOf),
      leans: told(leansOf),
      clipped: clippedBy(end),
      // How loud each is on average, in dB, as the plugin measures it.
      means: [
        [heard(whole.input), []], [heard(whole.output), heard(whole.side)]
      ].map(([both, apart]) => {
        const power = both.reduce((sum, v, i) =>
          sum + v * v + (apart[i] ?? 0) ** 2, 0) / (both.length || 1)
        const db = 10 * Math.log10(Math.max(power / whole.scale ** 2, 1e-12))
        return Math.round(db * 10) / 10
      }),
      ...(k % 3 === 2 || k === count - 1
        ? {
            spread: spread(end),
            // What was there before the guard, while there is one.
            ...(guard ? { before: spread(end, 0) } : {}),
            bands: bands(end),
            ...(followed ? { followed: drum } : {})
          }
        : {})
    }
  })
}

// How loud each step of pitch is going into an equaliser and coming
// out, for a page with one: `state` is the page's own, and what comes
// out is what went in with its bands' curve on it, which is what the
// picture is there to show. A stand-in has no plugin to work the two
// out from. What goes in is made up as a bass, its strings and the air
// over them would be, each note as wide as the kit's picture tells one:
// a few Hz at the bottom and wider from 200 Hz up.
const NOTES = [
  [41, -20], [49, -26], [82, -22], [98, -30], [147, -27], [196, -26],
  [294, -29], [392, -28], [588, -33], [784, -32], [1176, -37], [2350, -41]
]
const PITCHES = Array.from({ length: 160 }, (_, i) =>
  20 * Math.pow(1000, (i + 0.5) / 160))
const goesUnder = (hz) => -43 - 5 * Math.abs(Math.log2(hz / 70)) ** 0.9 +
  2.5 * Math.sin(hz ** 0.45 * 5) + 1.5 * Math.sin(hz ** 0.3 * 23)
const goesIn = (hz) => {
  const wide = 3.5 * Math.max(1, hz / 200)
  return Math.max(goesUnder(hz), ...NOTES.map(([at, db]) =>
    db - 6 * ((hz - at) / wide) ** 2))
}
// What bands that go by what stands out take from it at a pitch: as much
// as each has moved by, where a note is clear of what is under it.
const standsBy = (bands, hz) => {
  const clear = Math.min(1, Math.max(0, (goesIn(hz) - goesUnder(hz)) / 6))
  return bands.reduce((all, { stands, moved, ...band }) => all + (stands
    ? clear * (eqDb({ ...band, gain: band.gain + moved }, hz) -
        eqDb(band, hz))
    : 0), 0)
}
// What is on the sidechain, where there is something: another take of
// it, louder, with more under it and over it and less between.
const goesOver = (hz) => goesIn(hz) + 3 +
  4 * Math.exp(-((Math.log2(hz / 60) / 0.8) ** 2)) -
  4 * Math.exp(-((Math.log2(hz / 420) / 1.1) ** 2)) +
  7 * Math.exp(-((Math.log2(hz / 9000) / 1.6) ** 2))
// Another plugin's sound, for a picture that has one beside its own: a
// bass, loud at the bottom with little over it.
// Each after the first is a sound two octaves and more over the last.
export const soundBeside = (peer, parted, over = 0) => {
  const levels = Array.from({ length: 160 }, (_, i) => {
    const hz = 20 * 1000 ** ((i + 0.5) / 160) / 5 ** over
    const notes = [55, 110, 165, 220, 330, 440, 660, 880]
      .map((note, k) => -17 - 4.5 * k -
        9 * (Math.log2(hz / note) / 0.11) ** 2)
    const body = -30 - 20 * Math.max(0, Math.log2(hz / 180)) -
      40 * Math.max(0, Math.log2(45 / hz))
    return Math.max(-1200, Math.round(10 * Math.max(body, ...notes)))
  })
  return { peer, levels, ...(parted ? { parted: twoOf(levels) } : {}) }
}
// The two parts of a sound, for a picture that has them apart: the middle
// nearly all of it, and the sides thin in the lows and wide at the top.
const twoOf = (levels) => [
  levels.map((v) => Math.max(-1200, v - 10)),
  levels.map((v, i) => Math.max(-1200, Math.round(v - 60 -
    240 / (1 + Math.exp((i - 55) / 9)) + 25 * Math.sin(i / 5))))
]
export const soundParted = (around) => Object.fromEntries(
  Object.entries(around).map(([set, ways]) => [set, ways.flatMap(twoOf)]))
export const soundAround = ({ params, meters, values, levels }, keyed) => {
  const plain = (key) => {
    const i = params.findIndex((row) => row.key === key)
    return i < 0 ? undefined : plainOf(params[i], values[i])
  }
  const bandsOf = (set) => Array.from({ length: 24 }, (_, n) =>
    `${set}${n + 1}_`)
    .filter((key) => plain(`${key}on`) !== undefined)
    .map((key) => {
      const follows = plain(`${key}follows`) === 1
      const at = meters.findIndex((row) => row.key === `${key}moved`)
      const shape = plain(`${key}shape`)
      const stands = follows && plain(`${key}stands`) === 1
      const moved = follows ? eqMoved(levels[at]) : 0
      return {
        stands,
        moved,
        on: plain(`${key}on`) === 1,
        shape,
        hz: plain(`${key}hz`),
        gain: plain(`${key}gain`) + (stands ? 0 : moved),
        q: plain(`${key}narrows`) === 1 && shape === 0 &&
          !plain(`${key}curve`) && !plain(`${key}unit`)
          ? eqNarrowed(plain(`${key}q`), plain(`${key}gain`))
          : plain(`${key}q`),
        slope: plain(`${key}wall`) === 1 && [3, 4].includes(shape)
          ? EQ_WALL
          : plain(`${key}straight`) === 1 && shape === 7
            ? EQ_STRAIGHT
            : plain(`${key}gentle`) > 0 && [1, 2, 3, 4, 7].includes(shape)
              ? 6 - plain(`${key}gentle`)
              : plain(`${key}slope`) + 6,
        bend: plain(`${key}shelf`),
        flat: plain(`${key}flat`) === 1 && shape === 0,
        steep: key.startsWith('eq') && plain('eq_steep') === 1 && [1, 2, 7].includes(shape),
        curve: plain(`${key}unit`) > 0
          ? 3 + plain(`${key}unit`)
          : plain(`${key}curve`),
        bypass: plain(`${key}bypass`) === 1
      }
    })
  const tenths = (db) => Math.max(-1200, Math.round(db * 10))
  const sets = ['eq', 'pre', 'post'].map((set) => [set, bandsOf(set)])
    .filter(([, bands]) => bands.length)
  return Object.fromEntries(sets.map(([set, bands]) => [set, [
    PITCHES.map((hz) => tenths(goesIn(hz))),
    PITCHES.map((hz) => tenths(goesIn(hz) + eqCurve(eqLive(bands), hz) +
      standsBy(eqLive(bands), hz))),
    ...(keyed && set === 'eq'
      ? [PITCHES.map((hz) => tenths(goesOver(hz)))]
      : [])
  ]]))
}

export const STEPS = {
  // A file held over the middle of the window and not let go of.
  holdFile: (tab) => tab.evaluate(`(() => {
    const dataTransfer = new DataTransfer()
    dataTransfer.items.add(new File([], 'a.wav'))
    document.elementFromPoint(innerWidth / 2, innerHeight / 2)
      .dispatchEvent(new DragEvent('dragenter',
        { bubbles: true, dataTransfer }))
  })()`),
  click: async (tab, [spec]) => {
    // A tool the header has folded away is still what a scene asks for:
    // what it does is in Settings too.
    if (await tab.evaluate(folded(spec))) return
    const point = await at(tab, spec)
    await mouse(tab, 'mouseMoved', point, 'none')
    await mouse(tab, 'mousePressed', point)
    await mouse(tab, 'mouseReleased', point)
    // The page's own header is back, and fits its tools again a frame
    // later: what is pressed next is found where it then is.
    if (spec === '.kit-back') await tab.evaluate(settles)
  },
  // Press on an element, move `dy` pixels up, and let go.
  drag: async (tab, [spec, dy]) => {
    const point = await at(tab, spec)
    await mouse(tab, 'mouseMoved', point, 'none')
    await mouse(tab, 'mousePressed', point)
    await mouse(tab, 'mouseMoved', { x: point.x, y: point.y - dy })
    await mouse(tab, 'mouseReleased', { x: point.x, y: point.y - dy })
  },
  // The same from a point of the window, for a control whose parts
  // are told apart by where on it the press lands.
  dragAt: async (tab, [point, dy]) => {
    await mouse(tab, 'mouseMoved', point, 'none')
    await mouse(tab, 'mousePressed', point)
    await mouse(tab, 'mouseMoved', { x: point.x, y: point.y - dy })
    await mouse(tab, 'mouseReleased', { x: point.x, y: point.y - dy })
  },
  // Press on an element, move `dx` pixels to the right, and let go.
  slide: async (tab, [spec, dx]) => {
    const point = await at(tab, spec)
    await mouse(tab, 'mouseMoved', point, 'none')
    await mouse(tab, 'mousePressed', point)
    await mouse(tab, 'mouseMoved', { x: point.x + dx, y: point.y })
    await mouse(tab, 'mouseReleased', { x: point.x + dx, y: point.y })
  },
  // Press on an element, move `dx` pixels to the right, and keep hold:
  // the shot shows the control as it is while being dragged.
  press: async (tab, [spec, dx]) => {
    const point = await at(tab, spec)
    await mouse(tab, 'mouseMoved', point, 'none')
    await mouse(tab, 'mousePressed', point)
    await mouse(tab, 'mouseMoved', { x: point.x + dx, y: point.y })
  },
  // Press at a share of an element's box, across and down, move by
  // `dx` and `dy` pixels, and keep hold: for a picture whose parts are
  // told apart by where the press lands.
  pressAt: async (tab, [spec, [fx, fy], dx = 0, dy = 0]) => {
    const box = await tab.evaluate(`(() => {
      const r = window.find(${JSON.stringify(spec)}).getBoundingClientRect()
      return { x: r.left, y: r.top, w: r.width, h: r.height }
    })()`)
    const point = { x: box.x + fx * box.w, y: box.y + fy * box.h }
    await mouse(tab, 'mouseMoved', point, 'none')
    await mouse(tab, 'mousePressed', point)
    await mouse(tab, 'mouseMoved', { x: point.x + dx, y: point.y + dy })
  },
  // Press at the first of some shares of an element's box, go through the
  // rest and keep hold: a stroke while it is drawn.
  stroke: async (tab, [spec, points]) => {
    const [x, y, w, h] = await tab.evaluate(`(() => {
      const r = window.find(${JSON.stringify(spec)}).getBoundingClientRect()
      return [r.left, r.top, r.width, r.height]
    })()`)
    const [first, ...rest] = points.map(([fx, fy]) =>
      ({ x: x + fx * w, y: y + fy * h }))
    await mouse(tab, 'mouseMoved', first, 'none')
    await mouse(tab, 'mousePressed', first)
    for (const point of rest) await mouse(tab, 'mouseMoved', point)
  },
  // The same, and let go: a box drawn on a picture.
  boxAt: async (tab, args) => {
    const [spec, [fx, fy], dx, dy] = args
    await STEPS.pressAt(tab, args)
    const [x, y] = await tab.evaluate(`(() => {
      const r = window.find(${JSON.stringify(spec)}).getBoundingClientRect()
      return [r.left + ${fx} * r.width, r.top + ${fy} * r.height]
    })()`)
    await mouse(tab, 'mouseReleased', { x: x + dx, y: y + dy })
  },
  // The pointer over a share of an element's box, for what is read by
  // pointing. It is told and not moved: taking the shot moves the
  // browser's own pointer, which would leave again.
  pointAt: async (tab, [spec, [fx, fy]]) => {
    await STEPS.away(tab)
    await tab.evaluate(`(() => {
      const r = window.find(${JSON.stringify(spec)}).getBoundingClientRect()
      const [x, y] = [r.left + ${fx} * r.width, r.top + ${fy} * r.height]
      return document.elementFromPoint(x, y).dispatchEvent(
        new PointerEvent('pointermove', {
          bubbles: true, clientX: x, clientY: y
        }))
    })()`)
  },
  // The same, and let go.
  clickAt: async (tab, [spec, [fx, fy]]) => {
    const box = await tab.evaluate(`(() => {
      const r = window.find(${JSON.stringify(spec)}).getBoundingClientRect()
      return { x: r.left, y: r.top, w: r.width, h: r.height }
    })()`)
    const point = { x: box.x + fx * box.w, y: box.y + fy * box.h }
    await mouse(tab, 'mouseMoved', point, 'none')
    await mouse(tab, 'mousePressed', point)
    await mouse(tab, 'mouseReleased', point)
  },
  // Lets a moment pass: for what only shows after one.
  wait: (tab, [ms]) => new Promise((resolve) => setTimeout(resolve, ms)),
  // A right-click: what opens a control's menu.
  menu: async (tab, [spec]) => {
    const point = await at(tab, spec)
    await tab.evaluate(`window.find(${JSON.stringify(spec)}).dispatchEvent(
      new MouseEvent('contextmenu', {
        bubbles: true, cancelable: true, clientX: ${point.x}, clientY: ${point.y}
      })) ?? true`)
  },
  dblclick: (tab, [spec]) => tab.evaluate(
    `window.find(${JSON.stringify(spec)}).dispatchEvent(
      new MouseEvent('dblclick', { bubbles: true })) ?? true`
  ),
  // Types into whatever has the keyboard, then presses `then` if given.
  type: async (tab, [text, then]) => {
    await tab.evaluate('document.activeElement.select?.() ?? true')
    await tab.send('Input.insertText', { text })
    if (then) await STEPS.key(tab, [then])
  },
  hover: async (tab, [spec]) => {
    const point = await at(tab, spec)
    await mouse(tab, 'mouseMoved', { x: point.x - 2, y: point.y - 1 }, 'none')
    await mouse(tab, 'mouseMoved', point, 'none')
  },
  // The pointer moved off everything, so no hover lingers in the shot.
  away: (tab) => mouse(tab, 'mouseMoved', { x: 1, y: 1 }, 'none'),
  focus: (tab, [spec]) => tab.evaluate(
    `window.find(${JSON.stringify(spec)}).focus() ?? true`
  ),
  // `count` notches of the wheel over an element: up for more than
  // nought, with Shift held if asked.
  wheel: async (tab, [spec, count, held = {}]) => {
    const point = await at(tab, spec)
    for (let i = 0; i < Math.abs(count); i++) {
      await tab.send('Input.dispatchMouseEvent', {
        type: 'mouseWheel',
        ...point,
        ...(held.shift
          ? { deltaX: -120 * Math.sign(count), deltaY: 0, modifiers: 8 }
          : { deltaX: 0, deltaY: -120 * Math.sign(count) })
      })
    }
  },
  // A key by name; `ctrl` and `shift` held with it if asked.
  key: async (tab, [key, held = {}]) => {
    const modifiers = (held.ctrl ? 2 : 0) + (held.shift ? 8 : 0)
    const code = key.length === 1 ? `Key${key.toUpperCase()}` : key
    const windowsVirtualKeyCode = { Enter: 13, Escape: 27 }[key] ??
      (key.length === 1 ? key.toUpperCase().charCodeAt(0) : 0)
    const event = { key, code, modifiers, windowsVirtualKeyCode }
    await tab.send('Input.dispatchKeyEvent', { type: 'keyDown', ...event })
    await tab.send('Input.dispatchKeyEvent', { type: 'keyUp', ...event })
  },
  // The host playing a stereo sound, its middle `mid` loud and its
  // sides `side`, swelling from `from` if that is given; `more` is
  // how long and where the guard is (`soundRun`).
  sound: async (tab, [mid, side, from, more]) => {
    const around = soundAround(await tab.evaluate(`(() => {
      const { params, meters, values, levels } = window.kit.store.get()
      return { params, meters, values, levels }
    })()`), more?.followed)
    const run = soundRun(mid, side, from ?? side, more)
      .map((msg) => ({
        ...msg,
        ...(Object.keys(around).length ? { around } : {}),
        ...(more?.beside
          ? {
              beside: [more.beside].flat().map((peer, k) =>
                soundBeside(peer, more.parted, k))
            }
          : {}),
        ...(more?.parted ? { parted: soundParted(around) } : {}),
        ...(more?.level ? { level: more.level } : {})
      }))
    return tab.evaluate(`${JSON.stringify(run)}.forEach((msg) =>
      window.kit.receive(msg)) ?? true`)
  },
  // A setting put at `plain`, in its own terms, where the page keeps
  // its settings: for one with no control on the page to slide.
  set: (tab, [key, plain]) => tab.evaluate(`(() => {
    const { store } = window.kit
    const { params } = store.get()
    const index = params.findIndex((p) => p.key === ${JSON.stringify(key)})
    const row = params[index]
    const value = row.kind === 'list'
      ? ${plain} / row.steps
      : Math.pow((${plain} - row.lo) / (row.hi - row.lo), 1 / (row.skew || 1))
    store.receive({ type: 'local', index, value })
    return true
  })()`),
  // The open panel given the whole window, or put back.
  widen: (tab) => tab.evaluate(
    'document.querySelector(".kit-panel .kit-widen").click() ?? true'),
  // A mix by band, set where the page keeps its settings: borders in
  // Hz, one fewer than the bands' mixes, which are in percent.
  bands: (tab, [borders, mixes]) => tab.evaluate(`(() => {
    const { store } = window.kit
    const { params } = store.get()
    const set = (key, plain) => {
      const index = params.findIndex((p) => p.key === key)
      const row = params[index]
      const part = (plain - row.lo) / (row.hi - row.lo)
      const value = Math.pow(part, 1 / (row.skew || 1))
      store.receive({ type: 'local', index, value })
    }
    const borders = ${JSON.stringify(borders)}
    const mixes = ${JSON.stringify(mixes)}
    set('bands', mixes.length)
    borders.forEach((hz, k) => set('border_' + (k + 1), hz))
    mixes.forEach((m, k) => set('mix_' + (k + 1), m))
    return true
  })()`),
  // What the host would say next: a state or meters message.
  tell: (tab, [msg]) => tab.evaluate(
    `window.kit.receive(${JSON.stringify(msg)}) ?? true`
  ),
  // Many of them, one after the other.
  told: (tab, [msgs]) => tab.evaluate(
    `${JSON.stringify(msgs)}.forEach((msg) => window.kit.receive(msg)) ?? true`
  )
}

// The box to capture: the union of what `crop` names, padded, inside
// the window; or the whole window.
const clipOf = (crop) => `(() => {
  const specs = ${JSON.stringify([crop].flat())}
  const boxes = specs.map((s) => window.find(s))
    .filter((el) => el && el.getClientRects().length)
    .map((el) => el.getBoundingClientRect())
  if (boxes.length !== specs.length) return null
  const left = Math.max(0, Math.min(...boxes.map((b) => b.left)) - ${PAD})
  const top = Math.max(0, Math.min(...boxes.map((b) => b.top)) - ${PAD})
  const right = Math.min(innerWidth,
    Math.max(...boxes.map((b) => b.right)) + ${PAD})
  const bottom = Math.min(innerHeight,
    Math.max(...boxes.map((b) => b.bottom)) + ${PAD})
  return { x: left, y: top, width: right - left, height: bottom - top,
    scale: 1 }
})()`

const waitFor = async (tab, expression, ms, what) => {
  const until = Date.now() + ms
  while (Date.now() < until) {
    if (await tab.evaluate(expression)) return
    await new Promise((resolve) => setTimeout(resolve, 50))
  }
  const said = tab.errors.length ? `; the page said: ${tab.errors[0]}` : ''
  throw fail('PAGETIMEOUT', `the page did not ${what} within ${ms} ms${said}`)
}

// A tab on a scene's page, built and settled, its steps run.
export const openScene = async (browser, url, scene, size) => {
  const [width, height] = [scene.width ?? size[0], scene.height ?? size[1]]
  const tab = await browser.open()
  await tab.send('Emulation.setDeviceMetricsOverride', {
    width, height, deviceScaleFactor: 2, mobile: false
  })
  await tab.send('Emulation.setEmulatedMedia', {
    features: [{ name: 'prefers-reduced-motion', value: 'reduce' }]
  })
  await tab.goto(url)
  const ready = 'document.getElementById("app")?.dataset.ready === "true"'
  await waitFor(tab, ready, 10000, 'build itself from its hello')
  await tab.evaluate(frames)
  for (const [name, ...args] of scene.steps ?? []) {
    if (!STEPS[name]) throw fail('NOSTEP', `${scene.name}: no step "${name}"`)
    await STEPS[name](tab, args)
    await tab.evaluate(frames)
  }
  return tab
}

// What on the stage does not fit in it, by class: nothing, where the
// glass has room, or while a panel lies over the whole editor.
export const crowded = `(() => {
  const stage = document.querySelector('.kit-stage')
  if (!stage || document.querySelector('.kit-sheet[data-wide]')) return []
  const room = stage.getBoundingClientRect()
  // What lies past the end of a list is reached by scrolling it: the
  // list has to fit, and not all that is in it.
  const scrolled = (el) => el !== stage && el.parentElement !== stage &&
    (/auto|scroll/.test(getComputedStyle(el.parentElement).overflowY) ||
      scrolled(el.parentElement))
  return [...stage.querySelectorAll('*')].filter((el) => {
    const r = el.getBoundingClientRect()
    return r.height && !scrolled(el) && (r.top < room.top - 1 || r.bottom > room.bottom + 1)
  }).map((el) => el.className)
})()`

// What can be pressed or moved and says nothing of itself with help on,
// by its words: nothing, in an editor that is finished. A menu's items
// and what puts a thing away say what they are.
export const unhelped = `import('./kit/kit.js').then(({ tipFor }) =>
  [...document.querySelectorAll('#app button, #app [role=slider]')]
    .filter((el) => el.checkVisibility({ visibilityProperty: true }) &&
      !el.closest('.kit-pop') &&
      !el.matches('.kit-done, .kit-back, .kit-widen, .kit-follow-back, ' +
        '.kit-eq-done') && !tipFor(el))
    .map((el) => (el.getAttribute('aria-label') || el.textContent).trim() +
      ' (' + el.className + ')'))`

const shoot = async (browser, url, scene, size) => {
  const tab = await openScene(browser, url, scene, size)
  try {
    await tab.evaluate('document.fonts.ready.then(() => true)')
    await tab.evaluate(frames)
    if (tab.errors.length) {
      throw fail('PAGEERROR', `${scene.name}: ${tab.errors.join('; ')}`)
    }

    // No picture is taken of a glass too full for what is on it: a
    // plugin given more than its window holds is given a taller one.
    const out = await tab.evaluate(crowded)
    if (out.length) {
      throw fail('CROWDED', `${scene.name}: the glass has no room for ` +
        `${out.join(', ')}: its window is too short for what it holds`)
    }

    // Nor of anything to press that help has no word on.
    const mute = await tab.evaluate(unhelped)
    if (mute.length) {
      throw fail('UNHELPED', `${scene.name}: help says nothing of ` +
        `${mute.join(', ')}: give it its words (helped, or the last ` +
        'argument of starts and picker)')
    }

    const clip = scene.crop ? await tab.evaluate(clipOf(scene.crop)) : null
    if (scene.crop && !clip) {
      const what = [scene.crop].flat().map(named).join(', ')
      throw fail('NOCROP', `${scene.name}: nothing shown matches ${what}`)
    }
    const { data } = await tab.send('Page.captureScreenshot', {
      format: 'png', ...(clip ? { clip } : {})
    })
    return Buffer.from(data, 'base64')
  } finally {
    await tab.close()
  }
}

// Runs `fn` with the plugin's page on disk: ({ site, dumped }).
export const withSite = async (plugin, scenes, fn) => {
  const work = mkdtempSync(join(tmpdir(), `kit-shots-${plugin}-`))
  try {
    const spec = specOf(plugin)
    const dumped = dump(plugin, scenes, spec)
    writeSite(spec, dumped.paths, work)
    return await fn({ site: work, dumped })
  } finally {
    // SHOTS_KEEP keeps the stand-in pages, to open one by hand.
    if (process.env.SHOTS_KEEP) console.log(`shots: the pages are in ${work}`)
    else rmSync(work, { recursive: true, force: true })
  }
}

// Every scene of `plugin` (or those named) into `out`; their names.
export const takeShots = async (plugin, names = [], out = null) => {
  const scenes = readScenes(plugin)
  const unknown = names.filter((n) => !scenes.some((s) => s.name === n))
  if (unknown.length) {
    throw fail('NOSCENE', `${plugin} has no scene named ${unknown.join(', ')}`)
  }
  const chosen = scenes.filter((s) => !names.length || names.includes(s.name))
  const images = out ?? join(pluginDir(plugin), 'docs', 'images')
  mkdirSync(images, { recursive: true })

  return withSite(plugin, chosen, ({ site, dumped }) =>
    eachAlone(chosen, async (browser, scene) => {
      const url = writeScene(
        site, scene.name, dumped.scenes[scene.name], scene.theme
      )
      const png = await shoot(browser, url, scene, dumped.size)
      writeFileSync(join(images, `${scene.name}.png`), png)
      return scene.name
    }))
}

const main = async ([plugin, ...names]) => {
  if (!plugin) {
    console.error('shots: say which plugin: npm run shots -- PLUGIN [scene]')
    return 1
  }
  try {
    const taken = await takeShots(plugin, names, process.env.SHOTS_OUT)
    console.log(`shots: ${taken.length} of ${plugin}: ${taken.join(', ')}`)
    return 0
  } catch (err) {
    console.error(`shots: ${err.message}${err.code ? ` (${err.code})` : ''}`)
    return 1
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exitCode = await main(process.argv.slice(2))
}
