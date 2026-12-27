// Kit Introspect's editor. The glass shows what the plugin or chain
// that was picked does to the sound, one way of looking at a time,
// with what is worth knowing in words beside it. All of it is read by
// the plugin's own side (src/watch.rs), which tells it here and is
// told what to look at.

import {
  mount, glass, header, stage, picture, sheet, values, value, choice, menu,
  flag, foot, picker, starts, h, tellSide, onSide, helped
} from './kit/kit.js'
import { cost, dirt, level, tone, wave } from './draw.js'
import {
  canDiffer, costSaid, dbSaid, msSaid, shareSaid, standsSaid, stepSaid
} from './read.js'

const VIEWS = ['tone', 'level', 'dirt', 'wave', 'cost', 'changes']
const DRAWS = { tone, level, dirt, wave, cost }
// What can be drawn under the tone.
const WAYS = { added: 'What was added', phase: 'Phase', delay: 'Delay' }

const CAPTIONS = {
  tone: ['How much louder each pitch comes out, from the music',
    'How much louder each pitch comes out, from a glide'],
  level: ['The level out for the level in, and the gain as it moves',
    'The level out for the level in, and the gain round a loud stretch'],
  dirt: ['Each harmonic by the pitch that made it, from tests'],
  wave: ['The wave as it goes in and comes out'],
  cost: ['What it takes, of the time there is for each block of sound'],
  changes: ['Each setting that was moved, and what the tests say it did']
}

const pick = (seen, uid, of) => tellSide({ look: uid, of })

// What to look at: any other of ours that is open, those on this track
// first.
const lookPicker = (seen) => {
  const el = picker('What to look at', {
    about: 'Any other plugin of ours that is open, those on this track first.',
    said: () => seen.who?.picked?.label ?? 'Look at',
    items: () => {
      const all = seen.who?.all ?? []
      const now = seen.who?.picked?.uid
      return all.length
        ? all.map((one) => [one.label, one.uid === now,
          () => pick(seen, one.uid)])
        : [['No other of our plugins is open', false, () => {}]]
    }
  })
  el.classList.add('look-of')
  return el
}

const chainRow = (seen) => {
  const el = h('ol.look-chain', { 'aria-label': 'The chain', hidden: true })
  const button = (on, press, name, said) => helped(h('button.look-step', {
    type: 'button', 'aria-pressed': String(on), onclick: press
  }, name, h('small', {}, said)), name,
  'Press to look at what it does. All of it is the whole chain at once.')
  el.refresh = () => {
    const { chain, who } = seen
    el.hidden = !chain?.steps?.length
    if (el.hidden) return
    const now = who?.picked?.uid
    const steps = chain.steps.map((step) => h('li', {}, step.uid && step.here
      ? button(!chain.whole && step.uid === now,
        () => pick(seen, step.uid, chain.of), step.label, stepSaid(step))
      : h('div.look-step', { 'data-away': step.kind === 'ours' || null },
        step.label, h('small', {}, stepSaid(step)))))
    const at = document.activeElement?.closest?.('.look-chain li')
    const place = at ? [...el.children].indexOf(at) : -1
    el.replaceChildren(
      h('li', {}, button(chain.whole, () => pick(seen, chain.of),
        'All of it', `${chain.steps.length} in a row`)),
      ...steps,
      h('li', {}, h('span.look-end', {},
        chain.ended ? `to ${chain.end}` : `${chain.end} is not open`)))
    if (place >= 0) el.children[place]?.querySelector('button')?.focus()
  }
  return el
}

const facts = (seen) => {
  const rows = ['Louder by', 'Peak out', 'Late', 'Costs'].map((name) =>
    [h('dt', {}, name), h('dd', {}, '')])
  const el = h('dl.look-facts', { hidden: true },
    rows.map((row) => h('div', {}, row)))
  const put = (i, words, wrong = false) => {
    rows[i][1].textContent = words
    rows[i][1].toggleAttribute('data-wrong', wrong)
  }
  el.refresh = () => {
    const { live, chain } = seen
    el.hidden = !live
    if (!live) return
    rows[3][0].textContent = costSaid(chain)
    const [before, after] = live.loudness
    const loud = before > -70 && after > -70
    const by = after - before
    put(0, loud ? `${by > 0 ? '+' : ''}${by.toFixed(1)} LU` : 'Quiet')
    const peak = live.true_peaks[1]
    put(1, peak > -90 ? dbSaid(peak) : 'Quiet', peak > 0)
    put(2, msSaid(live.said_late_ms + live.late_ms))
    put(3, shareSaid(live.cost[0]), live.cost[1] > 0.7)
  }
  return el
}

const foundList = (seen) => {
  const el = h('ul.look-found', { 'aria-label': 'What was found' })
  el.refresh = () => {
    const found = seen.found?.found ?? []
    const trouble = seen.test?.trouble
    const said = [
      ...(trouble ? [{ wrong: true, said: trouble }] : []), ...found
    ]
    el.replaceChildren(...said.map((one) =>
      h('li', { 'data-wrong': one.wrong || null }, one.said)))
  }
  return el
}

const ago = (ms) => ms < 60000
  ? `${Math.max(1, Math.round(ms / 1000))} s ago`
  : `${Math.round(ms / 60000)} min ago`

const movesList = (seen) => {
  const el = h('ol.look-moves', { hidden: true })
  el.refresh = () => {
    const moves = seen.moves?.moves ?? []
    el.replaceChildren(...moves.map((one) => h('li', {},
      h('span', {}, h('b', {}, one.title),
        ` ${one.from_text} to ${one.to_text}`, h('small', {}, one.who)),
      h('span', {}, one.did?.said ?? 'Not tested'),
      h('time', {}, ago(one.ago_ms)))))
  }
  return el
}

// One setting of what is looked at, tried at five places.
const fanPicker = (seen) => picker('One setting, five ways', {
  about: 'Tests it with one of its settings at five places from lowest to ' +
    'highest, all drawn at once. The one you hear does not move.',
  said: () => {
    const row = seen.test?.fan?.row
    const one = seen.who?.picked?.settings?.find((set) => set.row === row)
    return one ? `${one.title}, five ways` : 'One setting, five ways'
  },
  items: () => {
    const now = seen.test?.fan?.row
    const own = (seen.who?.picked?.settings ?? []).filter((set) => set.own)
    return [
      ['None', now === undefined, () => tellSide({ do: 'fan' })],
      ...own.map((set) => [set.title, set.row === now,
        () => tellSide({ do: 'fan', row: set.row }), set.text])
    ]
  }
})

// A setting's place in words, as near as the page can tell: its own
// text where it stands there now.
const fanSaid = (seen) => (row, at) => {
  const set = seen.who?.picked?.settings?.find((one) => one.row === row)
  if (set && Math.abs(set.norm - at) < 1e-6) return `Now, ${set.text}`
  return ['Lowest', 'A quarter', 'Half', 'Three quarters', 'Highest'][
    Math.round(at * 4)]
}

const captureParts = (seen) => {
  const note = h('input.look-note', {
    type: 'text',
    maxlength: 2000,
    placeholder: 'A word on it',
    'aria-label': 'A word on what is captured'
  })
  note.addEventListener('keydown', (event) => event.stopPropagation())
  const show = starts('Show it', () => tellSide({ show: true }),
    'Opens the folder the capture is in.')
  show.hidden = true
  const take = starts('Capture', () => {
    tellSide({ do: 'capture', note: note.value })
    note.value = ''
  }, 'Keeps all that is known here in a file, with your words beside it, to ' +
    'look at later or to hand to somebody.')
  show.refresh = () => { show.hidden = !seen.captured?.name }
  return { note, show, take }
}

const PRESETS = [
  {
    name: 'What an equaliser does',
    tags: ['Tone'],
    values: { view: 'Tone', from: 'The music', look_back: 3 }
  },
  {
    name: 'What a compressor does',
    tags: ['Dynamics'],
    values: { view: 'Level', from: 'Tests', test_level: -18 }
  },
  {
    name: 'What a drive adds',
    tags: ['Drive'],
    values: { view: 'Distortion', test_level: -12 }
  },
  {
    name: 'What I just changed',
    tags: ['Changes'],
    values: { view: 'Changes', follow: 1 }
  }
]

mount((ui) => {
  const seen = {}
  const place = { at: null, was: { reach: 0 }, way: 'added' }
  const view = () => VIEWS[Math.round(ui.p.view.plain)]
  const music = () => ui.p.from.value < 0.5
  const tested = () => Boolean(seen.test?.swept)

  const looks = lookPicker(seen)
  const chain = chainRow(seen)
  const read = facts(seen)
  const found = foundList(seen)
  const moves = movesList(seen)
  const fan = fanPicker(seen)
  const { note, show, take } = captureParts(seen)
  const recount = h('button.look-again', {
    type: 'button',
    hidden: true,
    onclick: () => tellSide({ do: 'recount' })
  }, 'Count the peak again')
  helped(recount, 'Count the peak again',
    'Forgets the most it has taken, and counts from now.')
  const caption = h('span.look-caption')
  const from = choice(ui.p.from, { ui })
  const none = h('div.look-none', { role: 'status' })
  const way = picker('What is drawn under it', {
    about: 'What stands under the curve: what was added, how the phase is ' +
      'turned, or how late each pitch comes out.',
    said: () => WAYS[place.way],
    items: () => Object.entries(WAYS).map(([key, name]) =>
      [name, key === place.way, () => {
        place.way = key
        glassPicture.refresh()
      }])
  })
  const again = starts('Test', () => tellSide({ do: 'test' }),
    'Runs test tones through a copy of it. You hear nothing of them.')
  const aloud = starts('Test out loud', () =>
    tellSide({ do: seen.test?.now ? 'stop' : 'aloud' }),
  'Plays the tones through the track itself, for what cannot be copied. You ' +
    'hear them.')
  // Heard where it stands, for as long as this says so. Another picked,
  // or this shut, and it is whole again.
  let differs = false
  let asLoud = true
  const tellDiffers = () => tellSide({ differs, as_loud: asLoud })
  const differ = h('button.kit-option.look-differs', {
    type: 'button',
    onclick: () => {
      differs = !differs
      tellDiffers()
      refresh()
    }
  }, 'Hear what it changes')
  helped(differ, 'Hear what it changes', 'Only what it adds or takes away, ' +
    'without the sound it was given. Press again for the whole.')
  // A change of level is most of what would be heard, and hides the
  // rest.
  const matched = h('button.kit-option.look-as-loud', {
    type: 'button',
    onclick: () => {
      asLoud = !asLoud
      tellDiffers()
      refresh()
    }
  }, 'Level matched')
  helped(matched, 'Level matched', 'Brings the two to one level first, so ' +
    'that a change of level is not most of what you hear.')
  const hold = starts('Hold these lines', () =>
    tellSide({ do: seen.held?.held ? 'let-go' : 'hold' }),
  'Leaves them standing, to see what comes next against them.')

  const glassPicture = picture(ui, (pen) => {
    const draw = DRAWS[view()]
    if (!draw || !none.hidden) return
    draw(pen, {
      live: seen.live,
      test: seen.test,
      held: seen.held?.held,
      music: music(),
      way: place.way,
      at: place.at,
      was: place.was,
      says: fanSaid(seen),
      names: ui.p.halves.value < 0.5 || !music()
        ? ['Left', 'Right']
        : ['Middle', 'Sides']
    })
  }, {
    label: 'What is done to the sound: louder and softer by pitch, by ' +
      'level, what is added, the wave, or what it costs'
  })
  glassPicture.addEventListener('pointermove', (event) => {
    const box = glassPicture.getBoundingClientRect()
    const scale = glassPicture.clientWidth / box.width
    place.at = { x: (event.clientX - box.left) * scale }
    glassPicture.refresh()
  })
  glassPicture.addEventListener('pointerleave', () => {
    place.at = null
    glassPicture.refresh()
  })

  const refresh = () => {
    const now = view()
    const { who, test, held } = seen
    const said = CAPTIONS[now]
    const running = test?.now ? `Testing: ${test.now.toLowerCase()}` : ''
    caption.textContent = running ||
      (now === 'changes' && !seen.moves?.moves?.length
        ? 'Move a setting of what is looked at, and what it did is said here'
        : said[music() ? 0 : said.length - 1])
    const empty = standsSaid(who?.stands ?? 'none',
      tested() && !(music() && ['tone', 'wave'].includes(now)))
    none.hidden = !empty
    none.replaceChildren(...(empty
      ? [h('b', {}, empty[0]), h('span', {}, empty[1])]
      : []))
    moves.hidden = now !== 'changes' || Boolean(empty)
    glassPicture.hidden = now === 'changes' || Boolean(empty)
    if (empty && !running) caption.textContent = ''
    way.hidden = now !== 'tone' || Boolean(empty)
    fan.hidden = way.hidden || music() || !who?.silent || who?.whole
    from.style.visibility = ['tone', 'level'].includes(now) ? '' : 'hidden'
    again.hidden = ui.p.follow.value > 0.5 || !who?.silent
    aloud.hidden = !who?.aloud || who?.silent
    differ.hidden = !canDiffer(seen)
    if (differ.hidden && differs) {
      differs = false
      tellDiffers()
    }
    differ.setAttribute('aria-pressed', String(differs))
    matched.hidden = !differs
    matched.setAttribute('aria-pressed', String(asLoud))
    aloud.textContent = test?.now ? 'Stop the test' : 'Test out loud'
    hold.textContent = held?.held ? 'Let them go' : 'Hold these lines'
    ;[looks, chain, read, found, moves, fan, way, show]
      .forEach((el) => el.refresh())
    recount.hidden = read.hidden
    glassPicture.refresh()
  }

  onSide((said) => {
    if (!said?.kind) return
    seen[said.kind] = said
    // Another is looked at: what was read of the last is not of it.
    if (said.kind === 'who' && said.picked?.uid !== seen.of) {
      seen.of = said.picked?.uid
      ;['live', 'test', 'moves', 'found'].forEach((kind) => delete seen[kind])
      place.was.reach = 0
      differs = false
      tellDiffers()
    }
    refresh()
  })
  ;[ui.p.view, ui.p.from, ui.p.halves, ui.p.follow].forEach((handle) =>
    handle.on(refresh))
  tellSide({ open: true })
  window.setInterval(tellDiffers, 1000)
  window.requestAnimationFrame(refresh)

  return [
    glass(
      header(ui, {
        note: 'What a plugin or a chain does to the sound', extra: looks
      }),
      chain,
      h('div.look-over', {}, caption, differ, matched, again, aloud, fan, way),
      stage(
        h('div.look-seen', {}, glassPicture, moves, none),
        h('div.look-side', {}, read, recount, found))),
    sheet(
      h('div.look-choices', {},
        choice(ui.p.view, { ui }), from),
      values(
        value(ui.p.look_back, { ui }),
        value(ui.p.test_level, { ui }),
        menu(ui.p.halves, { ui })),
      foot(ui, flag(ui.p.follow, { ui }), hold, take, note, show))
  ]
}, { presets: PRESETS })
