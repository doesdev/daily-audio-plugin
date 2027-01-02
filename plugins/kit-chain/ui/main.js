// Kit Chain's editor. The glass is the sound on its way through every
// plugin in the chain, drawn as a river by pitch, and it is worked
// there: a stretch of it is a step, to be pressed, moved along, or
// pulled down to rest. The sheet has the step that is picked, and the
// whole chain where none is.

import {
  mount, glass, header, stage, picture, sheet, value, flag, levelled, foot,
  h, starts, picker, meter, ownHandle, plainOf, choice, senderPick, tellSide,
  onSide, helped
} from './kit/kit.js'
import {
  EMPTY, MOST, MOST_LANES, MOST_SPLITS, PARTED, WIDE, added, before, besides,
  broughtSaid, byOutput, changed, followed, isSplit, itemOf, joined, laneSaid,
  moved, nameOf, nudged, outsApart, parted, placeOf, sendersOf, since,
  splitName, splitsOf, stepsOf, taken, wordsOf
} from './chain.js'
import {
  LEAST, NAMES, WHOLE, alongTo, at, bars, between, flow, flowed, inWords, laid,
  louder, louderSaid, missedSaid, muchOf, nearest, wideFor
} from './river.js'
import { adder, inner, outputs } from './panels.js'
import { wholeOf } from './whole.js'

// How long the page's own word on the chain stands before the side's.
const MINE_MS = 700
// How far a stretch is dragged before it moves, and pulled down before
// it rests.
const [ACROSS, DOWN] = [8, 46]
// How soon a second press in the same place opens a step, in ms.
const TWICE = 500
// How near the end of the glass one in hand has the road go by, and how
// fast.
const [NEAR, GOES] = [40, 9]
const NUMBERS_MS = 250
// How wide a step in a lane of many is for its number to be beside its
// name.
const WITH_NUMBER = 160

// As much of `text` as there is `room` for.
const cut = (text, room, widthOf) => {
  if (widthOf(text) <= room) return text
  const most = [...text].findIndex((_, i) =>
    widthOf(`${text.slice(0, i + 1)}...`) > room)
  return `${text.slice(0, Math.max(1, most)).trimEnd()}...`
}

const fontOf = () => window.getComputedStyle(document.body).fontFamily

// The chain as the page has it: told to the side as it changes, a few
// times a second at most, and every change a step to undo.
const chainOf = (session) => {
  const listeners = new Set()
  let chain = EMPTY
  let titles = []
  let said = -Infinity
  let late = null
  const send = () => {
    late = null
    said = window.performance.now()
    tellSide({ chain })
  }
  const put = (to) => {
    chain = since(to, chain)
    said = window.performance.now()
    late ??= window.setTimeout(send, 40)
    listeners.forEach((fn) => fn())
  }
  const change = (to) => {
    if (to === chain) return
    const before = chain
    put(to)
    session.record({ before, after: chain, put })
  }
  session.also({ key: 'chain', now: () => chain, put })
  return {
    now: () => chain,
    titles: () => titles,
    put,
    change,
    on: (fn) => {
      listeners.add(fn)
      return () => listeners.delete(fn)
    },
    hear: (told) => {
      titles = told.titles
      const mine = window.performance.now() - said < MINE_MS
      if (!mine) chain = told.chain
      listeners.forEach((fn) => fn())
    }
  }
}

// What help says of each thing that can be pressed.
const HELP = {
  step: 'Press to pick it, drag it along to move it, pull it down to rest ' +
    'it. Double-click to open it.',
  add: 'Any CLAP or VST3 effect or instrument on this computer, or all ' +
    'that a channel of one of your songs had. It goes after the last step.',
  gap: 'The plugin you choose goes in at this place in the chain.',
  split: 'The sound parts here, and each lane has steps of its own. Press ' +
    'to change how it parts, or how many lanes there are.',
  hears: 'What it listens to beside its own sound: the track\'s sidechain, ' +
    'what comes into the chain, or what comes out of a step before it.',
  gives: 'It plays notes of its own. Those after it can hear them along ' +
    'with what is played to the chain, or in its place, or not at all.',
  apart: 'What each output it has plays, and which lane that goes down.',
  outs: 'It has more than one output. Every one can be heard, each as ' +
    'loud as you like and down a lane of its own if you like, or its ' +
    'first alone.',
  more: 'Part the sound here, keep a second copy of it from running or ' +
    'the notes from it, or take it out.',
  added: 'How much of what it plays is added to the sound that comes to it.',
  solo: 'Hears this step alone, with every other one resting. Press again ' +
    'for them all.',
  again: 'It could not be opened. Press once what is said beside it has ' +
    'been put right.',
  editor: 'Opens its own window.',
  settings: 'Every setting it has as rows, whether or not it has a window ' +
    'of its own.',
  whole: 'Picks no step, and has what is of the whole chain here again.',
  joined: 'The sound is one again, through every step of the first lane and then ' +
    'those of the next. Undo has the lanes back.',
  missed: 'Plays the last two seconds again without each step in turn, and ' +
    'says how far that is from the whole once both are as loud',
  hands: 'Sixteen knobs of the chain\'s own that your host can move. Each ' +
    'moves any settings of any steps, as far as you say.'
}

// By what is done with the notes a step plays: what the pill says, and
// what it is called where it is picked.
const GIVEN = {
  nothing: ['Its notes are not heard', 'Nobody',
    'Those after it hear only what they did'],
  too: ['Its notes go on too', 'Those after it, with what is played',
    'Both are heard: a harmony, or a part doubled'],
  instead: ['Only its notes go on', 'Those after it, and only them',
    'What it was played is heard no further']
}

mount((ui) => {
  const chain = chainOf(ui.session)
  ui.presets.carries(() => wordsOf(chain.now()))
  chain.on(ui.presets.moved)
  const seen = {
    picked: null,
    not: {},
    keyed: [],
    edited: [],
    // Which make a sound of what is played, and which can be played to.
    instruments: [],
    noted: [],
    // What is heard of the notes each plays, where nobody has said.
    players: {},
    // What the outputs of each are called, where it has several.
    outputs: {},
    // What went wrong with opening a step's own editor, if it did.
    shut: '',
    // What came of bringing a channel in, until the chain changes.
    brought: null,
    // What each step is worth, once it has been asked for, of which
    // chain, and whether it is being found.
    missed: null,
    of: '',
    finds: false,
    waits: false,
    shown: {},
    // What is in hand: which, how far it has gone, and where it would
    // be put.
    held: null,
    to: null,
    // How far along the road the glass begins, where it is the longer.
    along: 0
  }
  const pickedItem = () => itemOf(chain.now(), seen.picked)
  const isPlayed = (key) => seen.instruments.includes(key)
  // Whether it is there for the notes it makes of those it hears.
  const isNotes = (key) => seen.players[key] === 'instead'
  // The outputs of those that can have a lane for each.
  const outsOf = (key) => isPlayed(key) ? seen.outputs[key] : undefined
  const named = () => Object.fromEntries(seen.instruments
    .map((key) => [key, outsOf(key)]))
  const nameIn = (split, lane) => laneSaid(chain.now(), split, lane, named())
  const isOff = (key) => itemOf(chain.now(), key)?.on === false ||
    Boolean(seen.not[key])

  const add = adder(ui, (one) => {
    const { last } = chain.now()
    // All of a new instrument is heard. One from before there was more
    // than its first to hear stays as it was.
    const outs = one.instrument ? { outs: [] } : {}
    chain.change(added(chain.now(), room(),
      { ...one, ...outs, on: true, match: true }))
    pick(last + 1)
  }, ({ id }) => bring(id))
  // A channel comes numbered past what this chain has had, which may
  // be more by the time it is here.
  const bring = (id) =>
    tellSide({ channel: id, past: chain.now().last })
  // Where the next one goes: the gap that was pressed, or the end.
  let into = null
  const room = () => into ?? { at: chain.now().steps.length }
  const addAt = (place) => {
    into = place
    add.open()
  }
  const inside = inner(ui, chain)

  // ---- the glass

  const road = h('div.chain-road')
  const over = h('div.chain-over', {}, road)
  const wide = () => wideFor(chain.now(), over.clientWidth)
  const box = () => [wide(), over.clientHeight]
  const isLong = () => wide() > over.clientWidth + 1

  const draw = (pen) => {
    const lay = laid(chain.now(), wide(),
      pen.height - (isLong() ? WHOLE : 0), nameIn)
    const { ctx } = pen
    ctx.translate(-seen.along, 0)
    flow(pen, lay, seen.shown,
      { rests: isOff, held: seen.held?.key, along: seen.along })
    ctx.font = `12px ${fontOf()}`
    ctx.fillStyle = pen.soft
    lay.splits.flatMap(({ lanes }) => lanes)
      .forEach(({ x, y, under, name, room }) =>
        ctx.fillText(cut(name, room - 6, (text) => ctx.measureText(text).width),
          x + 2, y - (under ? 7 : 5)))
    if (!seen.to) return
    ctx.fillStyle = pen.accent
    ctx.fillRect(seen.to.x - 1.5, seen.to.y, 3, seen.to.h)
  }
  const river = picture(ui, draw, { label: 'The river' })
  const whole = wholeOf(ui,
    (part) => goTo(part * wide() - over.clientWidth / 2),
    (by) => goTo(seen.along + by * LEAST))
  river.append(over, whole.el)

  // Has the glass begin `along` the road, as near as that can be.
  const goTo = (along) => {
    const most = wide() - over.clientWidth
    seen.along = Math.min(most, Math.max(0, along))
    road.style.translate = `${-seen.along}px`
    whole.at(seen.along / wide(), over.clientWidth / wide())
    river.refresh()
  }
  const reveal = (box) =>
    goTo(alongTo(seen.along, box, over.clientWidth, wide()))
  const show = (key) => {
    const one = laid(chain.now(), ...box()).steps.find((one) => one.key === key)
    if (one) reveal(one)
  }
  over.addEventListener('focusin', ({ target }) => {
    if (!target.matches(':focus-visible')) return
    reveal({ x: target.offsetLeft, w: target.offsetWidth })
  })
  river.addEventListener('wheel', (event) => {
    if (!isLong()) return
    event.preventDefault()
    goTo(seen.along + (event.deltaX || event.deltaY))
  }, { passive: false })

  // A step's own editor, in a window of its own, or its settings here
  // where it has none.
  const edit = (key) => seen.edited.includes(key)
    ? tellSide({ edit: key })
    : inside.settings(key)
  const pick = (key) => {
    seen.picked = key
    refresh()
    show(key)
  }

  // The last press that only picked: another there soon after opens the
  // step. The browser's own double-click never comes, for the river is
  // drawn afresh at the first press and the click is lost with it.
  let pressed = null
  const press = (key, { timeStamp: at, clientX: x, clientY: y }) => {
    const was = pressed
    pressed = null
    if (was && at - was.at < TWICE &&
      Math.hypot(x - was.x, y - was.y) < ACROSS) {
      seen.picked = was.key
      refresh()
      return edit(was.key)
    }
    pressed = { key, at, x, y }
    pick(seen.picked === key ? null : key)
  }

  const holds = (el, key) => {
    let from = null
    el.addEventListener('pointerdown', (event) => {
      if (event.button !== 0) return
      from = { x: event.clientX, y: event.clientY, along: seen.along }
      el.setPointerCapture(event.pointerId)
    })
    // One held near an end of the glass has the road go by under it.
    const goesBy = () => {
      if (!from || !seen.held || seen.held.pulled) return
      const view = over.getBoundingClientRect()
      const by = from.last.clientX > view.right - NEAR
        ? GOES
        : from.last.clientX < view.left + NEAR ? -GOES : 0
      const was = seen.along
      if (by) goTo(was + by)
      if (seen.along !== was) moves(from.last)
      window.requestAnimationFrame(goesBy)
    }
    const moves = (event) => {
      if (!from) return
      from.last = event
      const zoom = over.getBoundingClientRect().width / over.clientWidth || 1
      const dx = (event.clientX - from.x) / zoom + seen.along - from.along
      const dy = (event.clientY - from.y) / zoom
      if (!seen.held && Math.hypot(dx, dy) < ACROSS) return
      const pulled = dy > DOWN && dy > Math.abs(dx) * 1.5
      const isNew = !seen.held || seen.held.pulled
      seen.held = { key, dx, dy, pulled }
      if (isNew && isLong()) window.requestAnimationFrame(goesBy)
      const frame = road.getBoundingClientRect()
      const lay = laid(chain.now(), ...box())
      seen.to = pulled || Math.abs(dx) < Math.abs(dy) / 1.5
        ? null
        : nearest(lay.gaps, (event.clientX - frame.left) / zoom,
          (event.clientY - frame.top) / zoom)
      el.dataset.held = 'true'
      el.style.translate = `${dx}px ${Math.max(0, dy)}px`
      tellHint(pulled
        ? isOff(key) ? 'Let go to have it play' : 'Let go to rest it'
        : seen.to ? 'Let go to put it here' : 'Along to move it, down to rest it')
      river.refresh()
    }
    el.addEventListener('pointermove', moves)
    const stop = (event) => {
      if (!from) return
      const { held, to } = seen
      from = null
      Object.assign(seen, { held: null, to: null })
      delete el.dataset.held
      el.style.translate = ''
      tellHint()
      river.refresh()
      if (event.type === 'pointercancel') return
      if (!held) return press(key, event)
      pressed = null
      if (held.pulled) {
        const { on } = itemOf(chain.now(), key)
        chain.change(changed(chain.now(), key, { on: !on }))
      } else if (to) chain.change(moved(chain.now(), key, to.place))
    }
    el.addEventListener('pointerup', stop)
    el.addEventListener('pointercancel', stop)
  }
  const tellHint = (words) => words
    ? ui.hint(nameOf(itemOf(chain.now(), seen.held.key)), words)
    : ui.hint()

  // What each key does to the step that has the keyboard.
  const KEYS = {
    ArrowLeft: (key) => nudged(chain.now(), key, -1),
    ArrowRight: (key) => nudged(chain.now(), key, 1),
    Delete: (key) => taken(chain.now(), key),
    Backspace: (key) => taken(chain.now(), key),
    ArrowDown: (key) => changed(chain.now(), key, { on: false }),
    ArrowUp: (key) => changed(chain.now(), key, { on: true })
  }
  const stretch = (key) => {
    const [name, by] = [h('b'), h('small')]
    const el = h('button.chain-stretch', {
      type: 'button',
      'data-step': key,
      onclick: (event) => { if (!event.detail) pick(key) },
      onkeydown: (event) => {
        if (!KEYS[event.key]) return
        event.preventDefault()
        chain.change(KEYS[event.key](key))
        over.querySelector(`[data-step="${key}"]`)?.focus()
        show(key)
      }
    }, h('span.chain-name', {}, name, by))
    // One with no room for its number says it here.
    const saidOf = () => el.hasAttribute('data-narrow') && by.textContent
      ? `${name.textContent}, ${by.textContent}`
      : name.textContent
    const say = () => ui.hint(saidOf(),
      'Press to pick it, drag it along to move it, pull it down to rest it. ' +
      'Double-click to open it.')
    el.addEventListener('pointerenter', say)
    el.addEventListener('focus', say)
    el.addEventListener('pointerleave', () => { if (!seen.held) ui.hint() })
    helped(el, 'A step', HELP.step)
    holds(el, key)
    return { el, name, by }
  }

  const stretches = new Map()
  const lies = (el, { x, y, w, h }, more = 0) => Object.assign(el.style, {
    left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h + more}px`
  })
  const none = h('div.chain-none', {},
    h('b', {}, 'Nothing is in the chain yet'),
    h('span', {}, 'Put in any CLAP or VST3 effect or instrument you have. ' +
      'Each can be moved, rested or taken out as it plays.'),
    starts('Add a plugin', () => addAt(null), HELP.add))
  // The boxes over the river are kept from one drawing to the next, so
  // that one in hand stays in hand and the keyboard keeps its place.
  const refreshOver = () => {
    river.toggleAttribute('data-long', isLong())
    const [width, height] = box()
    if (!width || !height) return
    const now = chain.now()
    const lay = laid(now, width, height)
    const full = stepsOf(now).length >= MOST
    const boxes = lay.steps.map((one) => {
      const made = stretches.get(one.key) ?? stretch(one.key)
      stretches.set(one.key, made)
      const { el, name } = made
      const step = itemOf(now, one.key)
      const isTight = !one.under
      lies(el, isTight ? { ...one, y: one.y - one.over } : one,
        isTight ? one.over : one.under)
      el.toggleAttribute('data-short', one.under < NAMES)
      el.toggleAttribute('data-tight', isTight)
      el.toggleAttribute('data-narrow', isTight && one.w < WITH_NUMBER)
      name.textContent = nameOf(step)
      el.setAttribute('aria-pressed', String(seen.picked === one.key))
      const solo = now.solo !== null && now.solo !== one.key
      el.toggleAttribute('data-rests', isOff(one.key) || solo)
      el.toggleAttribute('data-news', Boolean(seen.not[one.key]))
      return el
    })
    const gaps = full || !now.steps.length
      ? []
      : lay.gaps.map(({ x, y, h: tall, over, under, place }) => {
        const el = h('button.chain-gap', {
          type: 'button',
          'aria-label': 'Put a plugin here',
          onclick: () => addAt(place)
        }, h('i'))
        helped(el, 'Put a plugin here', HELP.gap)
        el.style.left = `${Math.min(width - 12, Math.max(12, x))}px`
        el.toggleAttribute('data-tight', !under)
        el.toggleAttribute('data-short', under > 0 && under < NAMES)
        el.style.top = under
          ? `${y + tall + (under < NAMES ? 0 : 4)}px`
          : `${y - over}px`
        return el
      })
    const splits = lay.splits.map((one) => {
      const el = h('button.chain-split', {
        type: 'button',
        'aria-pressed': String(seen.picked === one.key),
        onclick: () => pick(seen.picked === one.key ? null : one.key)
      }, one.name)
      helped(el, one.name, HELP.split)
      Object.assign(el.style, { left: `${one.x}px`, width: `${one.w}px` })
      return el
    })
    const focused = document.activeElement
    road.style.width = `${width}px`
    road.replaceChildren(...splits, ...boxes, ...gaps,
      ...(now.steps.length ? [] : [none]))
    whole.of(lay, width, height, (key) => ({
      picked: seen.picked === key, rests: isOff(key), news: seen.not[key]
    }))
    goTo(seen.along)
    if (stretches.get(Number(focused?.dataset?.step))?.el === focused) {
      focused?.focus()
    }
    river.setAttribute('aria-label', inWords(now, nameOf))
    numbers()
  }
  new window.ResizeObserver(() => refreshOver()).observe(over)

  // What goes into each step and what comes out: a lane starts from
  // what went into it, and a step nobody plays passes on what came.
  const eachStep = (fn) => {
    const now = chain.now()
    const read = (after, lane, or) => at(seen.shown, { after, lane }, or)
    let from = read(0, null, null)
    let lane = null
    stepsOf(now).forEach((step) => {
      const place = placeOf(now, step.key)
      const road = `${place.split}:${place.lane}`
      if (place.split && road !== lane) from = read(place.split, place.lane, from)
      if (!place.split && place.at) {
        from = read(now.steps[place.at - 1].key, null, from)
      }
      lane = road
      const to = read(step.key, null, null)
      fn(step, from, to)
      from = to ?? from
    })
  }

  // What each is worth is so of one chain, and of no other.
  const stepsNow = () => JSON.stringify(chain.now().steps)
  const findMissed = () => {
    if (seen.finds) return
    if (seen.missed) seen.missed = null
    else {
      Object.assign(seen, { finds: true, of: stepsNow() })
      tellSide({ missed: true })
    }
    refresh()
  }

  // How much louder each makes it, slowly enough to be read.
  let read = -Infinity
  const numbers = () => eachStep((step, from, to) => {
    const { by: said } = stretches.get(step.key) ?? {}
    const by = isOff(step.key) ? null : louder(step, from, to)
    whole.does(step.key, muchOf(from, to))
    if (said) {
      const worth = seen.missed?.[step.key]
      said.textContent = seen.not[step.key]
        ? 'Not here'
        : step.on === false
          ? 'Resting'
          : worth === undefined ? louderSaid(by) : missedSaid(worth)
    }
  })

  // What the step that is picked does to each pitch, or the chain.
  const doing = () => {
    const now = chain.now()
    const last = now.steps.at(-1)
    const picked = pickedItem()
    let [from, to] = [at(seen.shown, { after: 0, lane: null }, null), null]
    if (!picked || isSplit(picked)) {
      const upTo = picked ?? last
      if (upTo) to = at(seen.shown, { after: upTo.key, lane: null }, null)
    }
    eachStep((step, came, went) => {
      if (step.key === picked?.key) [from, to] = [came, went]
      if (!picked && !isSplit(last)) to = went ?? came
    })
    return from && to ? between(from, to) : null
  }
  const curve = picture(ui, (pen) => {
    const by = doing()
    const style = window.getComputedStyle(document.documentElement)
    const [ink, soft, line] = ['--ink', '--soft', '--track']
      .map((name) => style.getPropertyValue(name).trim())
    bars({ ...pen, ink, soft, line }, by ?? [0], fontOf())
  }, { label: 'What it does to each pitch' })

  // ---- the sheet

  const body = h('div.chain-sheet')
  const chart = h('div.chain-curve', {},
    h('span.kit-title', {}, 'What it does by pitch'), curve)
  const does = h('div.chain-does')

  // A handle on one thing a step has round it, as a row in plain words.
  const on = (row, now, put) => ownHandle(ui.session, row, {
    now, put, on: (fn) => chain.on(fn)
  })
  const own = (key, field, row, to = (x) => x ?? 0, from = (x) => x) => on(row,
    () => to(itemOf(chain.now(), key)?.[field]),
    (plain) => chain.put(changed(chain.now(), key, { [field]: from(plain) })))
  const onOff = (key, field, title, about) => own(key, field, {
    key: `step_${field}`, title, about, kind: 'list', choices: ['Off', 'On'], default: 1
  }, (is) => Number(is ?? true), Boolean)

  // The kit's Mix by band, standing on a step's own mix.
  const BORDERS = [1, 2, 3, 4, 5]
  const MIXES = [1, 2, 3, 4, 5, 6]
  const fresh = {
    bands: 1, at: BORDERS.map(() => 1000), much: MIXES.map(() => 1)
  }
  const mixUi = (key) => {
    const mixNow = () => ({ ...fresh, ...itemOf(chain.now(), key)?.mix })
    const put = (to) => chain.put(changed(chain.now(), key, {
      mix: { ...mixNow(), ...to }
    }))
    const of = (name, now, to) => {
      const { row } = ui.p[name]
      const about = name === 'mix' && isPlayed(key) ? HELP.added : row.about
      return [name, on({ ...row, about, default: plainOf(row, row.default) }, now,
        (plain) => put(to(plain)))]
    }
    const one = (list, k, x) => list.map((was, i) => i === k ? x : was)
    const much = (name, k) => of(name, () => mixNow().much[k] * 100,
      (x) => ({ much: one(mixNow().much, k, x / 100) }))
    // The kit counts bands from nought in a list and from one in a range.
    const least = ui.p.bands.row.kind === 'list' ? 1 : 0
    const p = Object.fromEntries([
      of('bands', () => mixNow().bands - least, (x) => ({ bands: x + least })),
      much('mix', 0),
      ...BORDERS.map((n) => of(`border_${n}`, () => mixNow().at[n - 1],
        (x) => ({ at: one(mixNow().at, n - 1, x) }))),
      ...MIXES.map((n) => much(`mix_${n}`, n - 1)),
      of('band_split', () => Number(mixNow().now ?? false),
        (x) => ({ now: x > 0 }))
    ])
    return Object.create(ui, { p: { value: { ...ui.p, ...p } } })
  }

  const hearsPick = (key) => {
    const step = () => itemOf(chain.now(), key)
    const hear = (hears) => () =>
      chain.change(changed(chain.now(), key, { hears }))
    const said = () => {
      const { hears } = step() ?? {}
      if (hears === 'in') return 'Hears the input'
      const other = hears && itemOf(chain.now(), hears)
      return other ? `Hears ${nameOf(other)}` : 'Hears the track'
    }
    return picker('What its sidechain hears', {
      about: HELP.hears,
      said,
      items: () => [
        ['The track\'s sidechain', !step().hears, hear(0)],
        ['What comes into the chain', step().hears === 'in', hear('in')],
        ...before(chain.now(), key).map((one) => [
          `What comes out of ${nameOf(one)}`, step().hears === one.key,
          hear(one.key)
        ])
      ]
    })
  }

  // What those after it hear of the notes it plays, said only where it
  // is not as it is with one of its kind.
  const givesPick = (key) => {
    const usual = seen.players[key]
    const now = () => itemOf(chain.now(), key)?.gives ?? usual
    const give = (gives) => () => chain.change(changed(chain.now(), key,
      { gives: gives === usual ? undefined : gives }))
    return picker('Who hears the notes it plays', {
      about: HELP.gives,
      said: () => GIVEN[now()][0],
      items: () => Object.entries(GIVEN).map(([gives, [, name, about]]) =>
        [name, now() === gives, give(gives), about])
    })
  }

  const more = (key) => picker('What else can be done to it', {
    about: HELP.more,
    said: () => 'More',
    items: () => {
      const now = chain.now()
      const step = itemOf(now, key)
      const free = !placeOf(now, key)?.split
      return [
        ...(free && outsOf(key) && splitsOf(now).length < MOST_SPLITS
          ? [['Give each output a lane', false, () => {
              const next = outsApart(now, key, named())
              chain.change(next)
              pick(next.last)
            }, 'For what is there alone to be done to it']]
          : []),
        ...(free
          ? PARTED.filter(([how]) => how !== 'outputs').map(([how, name]) => [`Part the sound here: ${
              name.toLowerCase()}`, false, () => {
            const next = besides(now, key, how)
            chain.change(next)
            if (next !== now) pick(next.last)
          }])
          : []),
        ['Never run a copy of it', step.alone === true, () =>
          chain.change(changed(now, key, { alone: !step.alone })),
        'It fades when it is moved'],
        ...(seen.noted.includes(key) && !isPlayed(key) && !isNotes(key)
          ? [['Keep the notes from it', step.notes === false, () =>
              chain.change(changed(now, key, { notes: step.notes === false })),
            'No key or controller moves it']]
          : []),
        ['Take it out', false, () => {
          chain.change(taken(now, key))
          pick(null)
        }]
      ]
    }
  })

  const stepSheet = (key) => {
    const step = pickedItem()
    const why = seen.not[key]
    const kind = isPlayed(key) ? 'Instrument' : isNotes(key) && 'Plays notes'
    const under = [kind, step.maker, step.version, step.vst3 && 'VST3']
      .filter(Boolean).join(', ')
    const solo = starts('Solo', () => chain.change({
      ...chain.now(), solo: chain.now().solo === key ? null : key
    }), HELP.solo)
    solo.setAttribute('aria-pressed', String(chain.now().solo === key))
    return [
      h('div.chain-head', {},
        h('b', {}, nameOf(step)),
        h('span', { 'data-news': why ? 'true' : null }, why ?? under),
        h('div.chain-flags', {},
          why
            ? starts('Try it again', () => tellSide({ again: key }), HELP.again)
            : flag(onOff(key, 'on', 'Plays',
              'Off, the sound goes by it as it came'), { ui }),
          why
            ? null
            : isPlayed(key) || isNotes(key)
              ? flag(onOff(key, 'notes', 'Hears the notes',
                'Off, what is played to the chain is not played to it, and ' +
                'what it holds is let go'), { ui })
              : flag(onOff(key, 'match', 'Matched',
                'Brought to as loud as what went into it, so that it is ' +
                'judged by what it does'), { ui }))),
      h('div.kit-values.chain-numbers', {},
        value(mixUi(key).p.mix, { ui: mixUi(key) }),
        value(own(key, 'trim', {
          key: 'step_trim',
          title: 'Trim',
          about: 'Turns what comes out of it up or down, after the matching',
          lo: -24,
          hi: 24,
          unit: 'dB',
          decimals: 1,
          default: 0
        }), { ui, bipolar: true })),
      [
        ...(why
          ? []
          : [
              seen.edited.includes(key)
                ? starts('Its editor', () => edit(key), HELP.editor)
                : null,
              starts('Its settings', () => inside.settings(key), HELP.settings),
              solo
            ]),
        seen.keyed.includes(key) ? hearsPick(key) : null,
        // The chain has one sidechain, for every step that hears it.
        seen.keyed.includes(key) && !step.hears
          ? senderPick(ui, 0, { routed: true, title: 'The track\'s sidechain' })
          : null,
        !why && seen.players[key] ? givesPick(key) : null,
        !why && seen.outputs[key]
          ? starts(step.outs ? 'Every output' : 'Its first output', () =>
            outputs(ui, chain, key, seen.outputs[key]), HELP.outs)
          : null,
        more(key), starts('Whole chain', () => pick(null), HELP.whole)
      ]
    ]
  }

  const splitSheet = (key) => {
    const now = pickedItem()
    const senders = sendersOf(chain.now(), key)
      .filter((one) => one.outs && outsOf(one.key))
    // There is nothing to part by output where nothing has several.
    const ways = PARTED.filter(([how]) =>
      how !== 'outputs' || senders.length || now.split === how)
    const kinds = ways.map(([how]) => how)
    const kind = on({
      key: 'split_kind',
      title: 'How it parts',
      about: 'What each lane is given of the sound',
      kind: 'list',
      choices: ways.map(([, name]) => name)
    }, () => kinds.indexOf(itemOf(chain.now(), key)?.split),
    (k) => chain.put(kinds[k] === 'outputs'
      ? byOutput(chain.now(), key, named())
      : parted(chain.now(), key, kinds[k],
        itemOf(chain.now(), key).lanes.length)))
    const wide = WIDE.includes(now.split)
    const count = on({
      key: 'split_lanes',
      title: 'Lanes',
      about: 'How many ways it goes',
      lo: 2,
      hi: MOST_LANES,
      step: 1,
      default: 2
    }, () => itemOf(chain.now(), key)?.lanes.length ?? 2,
    (n) => chain.put(parted(chain.now(), key,
      itemOf(chain.now(), key).split, n)))
    const { row } = ui.p.border_1
    const border = (_, k) => on({
      ...row,
      key: `split_at_${k + 1}`,
      title: `Border ${k + 1}`,
      short: `Border ${k + 1}`,
      about: 'Where one lane ends and the next begins',
      default: 1000
    }, () => itemOf(chain.now(), key)?.at[k] ?? 1000,
    (hz) => chain.put(changed(chain.now(), key, {
      at: itemOf(chain.now(), key).at.map((was, i) => i === k ? hz : was)
    })))
    const isMany = now.at.length > 1 ? 'true' : null
    return [
      h('div.chain-head.chain-wide', { 'data-ways': ways.length > 4 ? '' : null },
        h('b', {}, `The sound parts here: ${splitName(now).toLowerCase()}`),
        choice(kind, { ui })),
      h('div.kit-values.chain-numbers', { 'data-many': isMany },
        wide ? value(count, { ui }) : null,
        ...now.at.map(border).map((one) => value(one, { ui }))),
      [
        ...(now.split === 'outputs'
          ? senders.map((one) => starts(`Outputs of ${nameOf(one)}`, () =>
            outputs(ui, chain, one.key, outsOf(one.key)), HELP.apart))
          : []),
        starts('One road again', () => {
          chain.change(joined(chain.now(), key))
          pick(null)
        }, HELP.joined),
        starts('Whole chain', () => pick(null), HELP.whole)
      ]
    ]
  }

  const knob = levelled(ui, meter(ui.m.input), meter(ui.m.level))
  const mix = value(ui.p.mix, { ui })
  const match = flag(ui.p.match, { ui })
  const worths = starts('What would be missed', findMissed, HELP.missed)
  const sayWorths = () => ui.hint('What would be missed', HELP.missed)
  worths.addEventListener('pointerenter', sayWorths)
  worths.addEventListener('focus', sayWorths)
  worths.addEventListener('pointerleave', () => ui.hint())
  const HANDY = 2
  const chainSheet = () => {
    const { hands } = chain.now()
    const used = [...new Set(hands.map(({ hand }) => hand))]
      .sort((a, b) => a - b).slice(0, HANDY)
    const title = (hand) => {
      const mine = hands.map((one, i) => ({ ...one, i }))
        .filter((one) => one.hand === hand)
      const name = chain.titles()[mine[0].i] || `Hand ${hand + 1}`
      return mine.length > 1 ? `${name} and ${mine.length - 1} more` : name
    }
    return [
      knob,
      h('div.kit-values.chain-numbers', { style: '--count: 3' }, mix,
        ...used.map((hand) =>
          value(ui.p[`hand_${hand + 1}`], { ui, title: title(hand) }))),
      [
        starts('Add a plugin', () => addAt(null), HELP.add),
        chain.now().steps.length ? worths : null,
        match, starts('Hands', inside.hands, HELP.hands)
      ]
    ]
  }

  // The sheet is made again only when what it is of changes, so that a
  // number in hand is not taken away from under it.
  let drawn = ''
  const refreshSheet = () => {
    const now = chain.now()
    const item = pickedItem()
    if (!item) seen.picked = null
    const { hands } = now
    const what = JSON.stringify(item
      ? [item.key, item.split, item.lanes?.length, seen.not[item.key],
          isSplit(item)
            ? sendersOf(now, item.key).map(({ key, outs }) => [key, Boolean(outs)])
            : [Boolean(item.outs), seen.outputs[item.key]],
          now.solo, seen.keyed.includes(item.key), item.hears,
          seen.edited.includes(item.key), isPlayed(item.key),
          placeOf(now, item.key)]
      : ['chain', Boolean(now.steps.length), chain.titles(),
          hands.map(({ hand, step, id }) => [hand, step, id])])
    if (what === drawn) return
    drawn = what
    const make = !item ? chainSheet : isSplit(item) ? splitSheet : stepSheet
    const [head, numbers, foot] = make(seen.picked)
    body.replaceChildren(head, numbers, ...(isSplit(item ?? {}) ? [] : [chart]))
    does.replaceChildren(...foot.flat().filter(Boolean))
  }

  const note = h('span', { role: 'status' })
  // The note is read out and not seen: what is new in it is said at
  // the foot as well.
  const notes = (words) => {
    if (words === note.textContent) return
    note.textContent = words
    if (words) ui.hint(ui.name, words)
  }
  const refresh = () => {
    if (seen.of !== stepsNow()) seen.missed = null
    if (seen.brought?.of !== wordsOf(chain.now())) seen.brought = null
    worths.setAttribute('aria-pressed', String(Boolean(seen.missed)))
    refreshSheet()
    refreshOver()
    river.refresh()
    curve.refresh()
    const waits = inside.waiting()
    notes(waits !== null
      ? `Hand ${waits + 1} waits: move a setting of a step`
      : seen.finds
        ? 'Playing it again without each'
        : seen.shut || seen.brought?.words ||
          (seen.waits ? 'It changes when the host next starts it' : ''))
  }
  chain.on(refresh)
  inside.on(refresh)

  const HEARD = {
    ...add.hear,
    ...inside.hear,
    chain: (told) => {
      Object.assign(seen, {
        not: told.not,
        keyed: told.keyed,
        edited: told.edited ?? [],
        instruments: told.instruments ?? [],
        noted: told.noted ?? [],
        players: told.players ?? {},
        outputs: told.outputs ?? {},
        waits: told.waits
      })
      add.marks(stepsOf(told.chain)
        .filter(({ key }) => seen.instruments.includes(key))
        .map(({ file }) => file))
      chain.hear(told)
    },
    // A preset's chain, ready to take the place of this one.
    laid: (told) => ui.presets.given({
      before: chain.now(), after: told.chain, put: chain.put
    }),
    brought: (told) => {
      if (told.past < chain.now().last) return bring(told.id)
      const { chain: next, over } = followed(chain.now(), told.chain)
      const count = stepsOf(next).length - stepsOf(chain.now()).length
      if (count) {
        const first = stepsOf(next)[stepsOf(chain.now()).length]
        chain.change(next)
        show(first.key)
      }
      const words = broughtSaid({ ...told, count, over })
      seen.brought = { words, of: wordsOf(chain.now()) }
      add.came(words)
      refresh()
    },
    opened: ({ trouble }) => {
      seen.shut = trouble ?? ''
      refresh()
    },
    missed: ({ steps, trouble }) => {
      seen.finds = false
      seen.shut = trouble ?? ''
      seen.missed = trouble
        ? null
        : Object.fromEntries(steps.map(({ step, by }) => [step, by]))
      refresh()
    },
    river: ({ joints }) => {
      seen.shown = flowed(seen.shown, joints)
      river.refresh()
      curve.refresh()
      const now = window.performance.now()
      if (now - read < NUMBERS_MS) return
      read = now
      numbers()
    }
  }
  // A setting moved inside a step makes it worth something else.
  const MOVES = ['said', 'moved']
  onSide((said) => {
    if (seen.missed && MOVES.includes(said?.kind)) {
      seen.missed = null
      refresh()
    }
    HEARD[said?.kind]?.(said)
  })
  tellSide({ open: true })
  window.setInterval(() => tellSide({}), 1000)

  const page = [
    glass(header(ui, { note }), stage(river)),
    sheet(body, foot(ui, does))
  ]
  refreshSheet()
  return page
})
