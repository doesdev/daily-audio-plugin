// A sound brought into an instrument, on the page: a file let go of
// anywhere on the editor or chosen from a dialog, read here into one
// channel at the rate the kit keeps, and handed to the plugin's side
// (`kit_sound::Sounds`), which says what it found. The page holds a
// name and an id, so a sound is undone, and A and B each have theirs,
// without either holding any of it.

import {
  choice, clamp, drawer, flag, h, helped, icon, isFine, normOf, onGiven,
  onSide, ownOptions, ownRow, ownValue, tellFile, tellSide, tipped
} from './kit.js'
import {
  packed, readSound, soundField, takesSounds
} from './sound-file.js'

// The most and the least of a sound that is played, and the most of a
// file that is held beside it to take another part of
// (`kit_sound::LONGEST_S`, `LEAST_S`, `FILE_S`).
export const LONGEST_S = 1.5
export const LEAST_S = 0.05
export const FILE_S = 60

// ---- the numbers

const energyOf = (x) => x.reduce((sum, v) => sum + v * v, 0)

// One channel of several. Two that are each other upside down would
// leave nothing, so where half of it goes that way the first is taken.
export const mixed = (channels) => {
  const [first, ...others] = channels
  if (!others.length) return first
  const all = first.map((v, i) =>
    others.reduce((sum, x) => sum + x[i], v) / channels.length)
  return energyOf(all) < 0.25 * energyOf(first) ? first : all
}

// A part of a file of `seconds` with `end` of it moved to `at`: `from`
// or `to`, which stop at each other and at the most that is played, or
// `both`, which keeps how long it is and stops at the file's ends.
export const partMoved = ({ from, long }, end, at, seconds) => {
  const most = Math.min(LONGEST_S, seconds)
  const least = Math.min(LEAST_S, seconds)
  const to = from + long
  if (end === 'both') return { from: clamp(at, 0, seconds - long), long }
  if (end === 'to') {
    const room = Math.min(most, seconds - from)
    return { from, long: clamp(at - from, least, room) }
  }
  const start = clamp(at, Math.max(0, to - most), to - least)
  return { from: start, long: to - start }
}

// What is looked at of a file of `seconds`, `times` as much of it as
// `from` and `long` say, with `at` staying where it stands in it.
export const lookedAt = ({ from, long }, times, at, seconds) => {
  const next = clamp(long * times, Math.min(LEAST_S, seconds), seconds)
  const start = at - (at - from) * next / long
  return { from: clamp(start, 0, seconds - next), long: next }
}

// Seconds from what a person types: 12.5, 0:12.5 or 250 ms.
export const partTyped = (text) => {
  const said = text.trim().replace(',', '.')
  const [, minutes = 0, number, unit] =
    /^(?:(\d+):)?(\d+\.?\d*|\.\d+)\s*(s|ms)?$/i.exec(said) ?? []
  if (number === undefined) return null
  return (minutes * 60 + Number(number)) / (/^ms$/i.test(unit) ? 1000 : 1)
}

const NOTES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B']

export const noteOf = (hz) => {
  const key = Math.round(69 + 12 * Math.log2(hz / 440))
  return `${NOTES[(key % 12 + 12) % 12]}${Math.floor(key / 12) - 1}`
}

// What was found in a sound, in a line.
export const soundSaid = ({ pitched, root, seconds, modes }) => [
  pitched ? `On ${noteOf(root)}` : 'On no one note',
  `${modes.length} mode${modes.length === 1 ? '' : 's'}`,
  `${seconds.toFixed(2)} s`
].join(', ')

// Where a mode stands in a picture of them, across from 60 Hz to 12
// kHz and up over 50 dB from the loudest: both 0 to 1.
export const modePlace = ([ratio, gain], root, loudest) => ({
  x: clamp(Math.log2(ratio * root / 60) / Math.log2(12000 / 60)),
  y: clamp(1 + 20 * Math.log10(gain / loudest) / 50)
})

// ---- the DOM

// The sound an instrument plays with. `opts.takes()` gives settings to
// move with one a person brings in, each [handle, value in its own
// terms], so that what was let go of is heard and not only loaded: one
// step to undo with it.
//
// `card()` is what is known of it (its name, `modes`, `root`, `shape`)
// or null, `busy()` whether one is on its way, `trouble()` what went
// wrong with the last, and `on(fn)` is told when any of that changes.
// `file()` is the file it was cut from (`seconds`, `shape`, and `from`
// and `long` of the part that is played), or null where that is no
// longer here. `part({ from, long })` plays another part of it, and
// `look({ from, long }, fn)` gives `fn` how a part goes, drawn closer.
// `among()` is where it is among the sounds in its folder, `at` of
// `many` with the names of the `last` and the `next`, or null where
// nobody can say, and `step(1)` or `step(-1)` brings in the one beside
// it. `bringBack()` has the file read again where a project was closed
// since, if it is still where it was.
export const soundOf = (ui, opts = {}) => {
  const listeners = new Set()
  let ref = null
  let card = null
  let starters = []
  let busy = false
  let trouble = ''
  // The part asked for, until it is there to be played.
  let asked = null
  // Which file is being read, so that one asked for since is the one
  // that is taken; whether that is one beside it, and where among them
  // the last one tried is, sound or not; the sound whose own file is
  // being read again; and who is looking closer.
  let turn = 0
  let stepping = false
  let stood = null
  let back = null
  let looking = () => {}
  const tell = () => {
    listeners.forEach((fn) => fn())
    ui.presets.moved()
  }
  const put = (to) => {
    ref = to
    trouble = ''
    asked = null
    busy = to !== null && card?.id !== to.id
    if (to === null) card = null
    tellSide({ sound: { use: to?.id ?? null } })
    tell()
  }
  const change = (to, moves = to ? opts.takes?.() ?? [] : []) => {
    const values = [...ui.store.get().values]
    moves.forEach(([handle, plain]) => {
      values[handle.index] = normOf(handle.row, plain)
    })
    ui.session.apply(values, [{ before: ref, after: to, put }])
  }
  const nameFor = (id) => starters.find((one) => one.id === id)?.name ?? id
  const hear = (told) => {
    if (told.look) return looking(told.look)
    if (told.given) {
      return ui.presets.given({ before: ref, after: told.given, put })
    }
    starters = told.starters
    busy = told.busy
    trouble = told.trouble ?? ''
    if (told.took || told.now?.id !== card?.id) stood = null
    card = told.now
    const now = card && { id: card.id, name: card.name }
    if (!busy) {
      asked = null
      stepping = false
    }
    // Another part of the same is no reason to move a setting again.
    if (told.took) told.part ? change(now, []) : change(now)
    else if (!busy) ref = now
    tell()
  }
  // `file()` read and handed over, unless another is asked for first.
  // One nobody asked for is read with nothing said.
  const read = async (file, quiet) => {
    const mine = ++turn
    if (!quiet) {
      busy = true
      trouble = ''
      asked = null
      tell()
    }
    try {
      const { name, channels } = await readSound(await file(), FILE_S)
      if (mine !== turn) return
      const data = packed([mixed(channels)])
      const again = Boolean(quiet)
      tellSide({ sound: { take: { name, data, again } } })
    } catch (ex) {
      if (mine !== turn || quiet) return
      busy = false
      stepping = false
      trouble = ex.message
      tell()
    }
  }
  const take = async (file) => {
    if (!file) return
    back = null
    stepping = false
    tellFile(file)
    await read(async () => file)
  }
  // Where it is in its folder, or where the last one tried there is.
  const among = () => {
    const beside = card?.file?.beside
    if (!beside) return null
    // The two on either side are known of what is played alone.
    return stood === null || stood === beside.at
      ? beside
      : { at: stood, many: beside.many }
  }
  const step = (by) => {
    const { at, many } = among() ?? {}
    if (!(at + by >= 1 && at + by <= many)) return
    back = null
    stepping = true
    stood = at + by
    trouble = ''
    tellSide({ sound: { step: stood } })
    tell()
  }
  const bringBack = () => {
    if (!card?.was || back === card.id) return
    back = card.id
    tellSide({ sound: { again: true } })
  }
  onGiven(({ name, blob }) => read(
    async () => new window.File([await blob()], name), !stepping && back))
  const part = ({ from, long }) => {
    if (!card?.file) return
    const whole = (x) => Math.round(x * 1000) / 1000
    asked = { from: whole(from), long: whole(long) }
    busy = true
    trouble = ''
    tellSide({ sound: { part: asked } })
    tell()
  }
  ui.session.also({ key: 'sound', now: () => ref, put })
  ui.presets.carries(() => ref?.name ?? '')
  ui.presets.brings((id) => [
    { before: ref, after: { id, name: nameFor(id) }, put }
  ])
  onSide((said) => { if (said?.sound) hear(said.sound) })
  takesSounds('Let go to play it', take)
  tellSide({ sound: {} })
  return {
    card: () => card,
    name: () => ref?.name ?? null,
    starters: () => starters,
    busy: () => busy,
    trouble: () => trouble,
    file: () => card?.file ? { ...card.file, ...asked } : null,
    // Whether what is on its way is out of the same file or folder, so
    // that what is shown can stay until it is here.
    parting: () => asked !== null || stepping,
    part,
    take,
    among,
    step,
    bringBack,
    look: ({ from, long }, fn) => {
      looking = fn
      tellSide({ sound: { look: { from, long } } })
    },
    use: (to) => change(to),
    on: (fn) => {
      listeners.add(fn)
      return () => listeners.delete(fn)
    }
  }
}

const WIDE = 320
const TALL = 80

// The sound and what is in it: how it goes, and under that each mode
// where its pitch is, as tall as it is loud and as solid as it is long.
export const soundCard = (card) => {
  const wave = 42
  const step = WIDE / card.shape.length
  const mid = wave / 2
  const line = card.shape.map((tall, i) => {
    const half = Math.max(0.5, tall * (mid - 2))
    return `M${(i + 0.5) * step} ${mid - half}V${mid + half}`
  }).join('')
  const loudest = Math.max(...card.modes.map(([, gain]) => gain))
  const floor = TALL - 1
  const modes = card.modes.map((mode) => {
    const { x, y } = modePlace(mode, card.root, loudest)
    const at = 2 + x * (WIDE - 4)
    return h('path', {
      d: `M${at} ${floor}V${floor - 4 - y * (floor - wave - 8)}`,
      opacity: String(clamp(0.35 + 0.65 * mode[2]))
    })
  })
  return h('svg.kit-sound-card', {
    viewBox: `0 0 ${WIDE} ${TALL}`,
    role: 'img',
    'aria-label': `${card.name}: ${soundSaid(card)}`
  },
  h('path.kit-sound-wave', { d: line }),
  h('path.kit-sound-floor', { d: `M0 ${floor}H${WIDE}` }),
  h('g.kit-sound-modes', {}, modes))
}

// How far from an end a press still takes hold of it, in pixels, how
// far a key moves one, in seconds, and how long the keys rest before
// what they did is listened to.
const HOLD = 10
const KEY_S = 0.01
const FINE_S = 0.001
const RESTS_MS = 400
const WAYS = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }

// How much closer a notch of the wheel looks, and a press; how long
// the wheel rests before it is drawn finely.
const NOTCH = 1.25
const PRESS = 2
const LOOKS_MS = 60

const inSeconds = (x, fine = false) => `${x.toFixed(fine ? 3 : 2)} s`
// To the millisecond where it is not on a hundredth.
const place = (x) =>
  inSeconds(x, Math.abs(x * 100 - Math.round(x * 100)) > 0.05)

// The file a sound was cut from, drawn whole, with the part that is
// played over it: drag that along, or either end of it, finely with
// Shift, or press where it is to begin. It is listened to once it is let
// go of. `again()` draws it as the sound now has it, `holding()` gives
// what puts the keyboard back where it was on it, and `engaged()` is
// whether it is being dragged or typed in, when it is not to be taken
// out of the page: `done` is told once it no longer is.
export const soundFile = (sound, done = () => {}) => {
  const grip = (name, label) => h(`i.kit-sound-${name}`, {
    tabindex: 0,
    role: 'slider',
    'aria-orientation': 'horizontal',
    'aria-label': label
  })
  const ends = {
    both: grip('part', 'The part that is played'),
    from: grip('lo', 'Where it begins'),
    to: grip('hi', 'Where it ends')
  }
  // Drawn whole, and over that as much as is looked at, once it is
  // here: both along the file's own length, of which some is shown.
  const wave = h('path')
  const closer = h('path')
  const picture = h('svg', {
    viewBox: '0 0 960 100', preserveAspectRatio: 'none', 'aria-hidden': 'true'
  }, wave, closer)
  const strip = h('div.kit-sound-file', {
    role: 'group', 'aria-label': 'The file, and the part that is played'
  },
  picture, Object.values(ends), h('b.kit-sound-view'))
  const where = h('div.kit-sound-where')
  let part = null
  let seconds = 1
  let shape = null
  let drag = null
  let resting = null
  // What is looked at of it, what is drawn of that, and what waits to be.
  let view = null
  let drawn = null
  let waiting = null

  const lines = (shape, from, long) => {
    const step = 960 * long / seconds / shape.length
    const at = 960 * from / seconds
    return shape.map((tall, i) => {
      const half = Math.max(0.6, tall * 47)
      return `M${at + (i + 0.5) * step} ${50 - half}V${50 + half}`
    }).join('')
  }
  const isWhole = () => view.long > seconds * 0.999
  const drawView = () => {
    const [from, long] = [view.from, view.long].map((x) => 960 * x / seconds)
    picture.setAttribute('viewBox', `${from} 0 ${long} 100`)
    strip.style.setProperty('--view-from', view.from / seconds)
    strip.style.setProperty('--view-long', view.long / seconds)
    strip.dataset.whole = String(isWhole())
    // What was drawn finely does for as long as it is no coarser than
    // what is looked at, and reaches some of it.
    const fine = !isWhole() && drawn && drawn.long >= view.long * 0.99 &&
      drawn.from < view.from + view.long && drawn.from + drawn.long > view.from
    strip.dataset.closer = String(Boolean(fine))
  }
  const looks = (next) => {
    if (next.from === view.from && next.long === view.long) return
    view = next
    drawView()
    show()
    clearTimeout(waiting)
    if (isWhole()) return
    waiting = setTimeout(() => sound.look(view, (look) => {
      drawn = look
      closer.setAttribute('d', lines(look.shape, look.from, look.long))
      drawView()
    }), LOOKS_MS)
  }
  // Closer or further by the middle of what is played, for a press.
  const press = (times) => {
    const middle = part.from + part.long / 2
    const { from, long } = lookedAt(view, times, middle, seconds)
    // Where that was out of sight it is brought in.
    const out = middle < from || middle > from + long
    looks(out
      ? { from: clamp(middle - long / 2, 0, seconds - long), long }
      : { from, long })
  }
  // Brings what was moved back into what is looked at: where it begins,
  // if both ends of it do not fit.
  const follow = (end) => {
    const to = part.from + part.long
    const { from, long } = view
    const [lo, hi] = { from: [part.from, part.from], to: [to, to] }[end] ??
      [part.from, to]
    const next = Math.min(Math.max(from, hi - long), lo)
    looks({ from: clamp(next, 0, seconds - long), long })
  }

  const show = () => {
    const to = part.from + part.long
    const along = (at) => (at - view.from) / view.long
    strip.style.setProperty('--from', along(part.from))
    strip.style.setProperty('--to', along(to))
    const said = {
      both: [part.from, `${place(part.from)} to ${place(to)}`],
      from: [part.from, place(part.from)],
      to: [to, place(to)]
    }
    Object.entries(said).forEach(([end, [now, words]]) => {
      ends[end].setAttribute('aria-valuemin', 0)
      ends[end].setAttribute('aria-valuemax', seconds)
      ends[end].setAttribute('aria-valuenow', now)
      ends[end].setAttribute('aria-valuetext', words)
    })
  }
  const send = () => {
    clearTimeout(resting)
    resting = null
    const now = sound.file()
    if (now && (now.from !== part.from || now.long !== part.long)) {
      sound.part(part)
    }
  }
  const typed = (end) => (text) => {
    const to = partTyped(text)
    if (to === null) return
    part = partMoved(part, end, end === 'to' ? part.from + to : to, seconds)
    show()
    follow(end)
    send()
  }
  const numbers = () => [...where.querySelectorAll('output')]
  // Gives the keyboard back the place it has here now, once what is
  // drawn has been drawn again.
  const holding = () => {
    const on = document.activeElement
    const at = numbers().findIndex((el) => el.contains(on))
    const to = () => el.contains(on) ? on : numbers()[at]
    return () => to()?.focus({ preventScroll: true })
  }
  const words = () => {
    const back = holding()
    where.replaceChildren(
      h('small', {}, 'From'),
      ownValue(place(part.from), { label: 'From', typed: typed('both') }),
      h('small', {}, 'for'),
      ownValue(place(part.long), { label: 'For', typed: typed('to') }),
      h('small', {}, `of ${inSeconds(seconds)}`))
    back()
  }
  const engaged = () =>
    drag !== null || where.querySelector('[data-editing]') !== null
  const again = () => {
    const file = sound.file()
    if (!file || engaged() || resting) return
    part = { from: file.from, long: file.long }
    // Another part of the same file is looked at as it was.
    const now = `${file.seconds} ${file.shape}`
    if (shape !== now) {
      shape = now
      seconds = file.seconds
      view = { from: 0, long: seconds }
      drawn = null
      clearTimeout(waiting)
      wave.setAttribute('d', lines(file.shape, 0, seconds))
      drawView()
    }
    show()
    words()
    placed()
  }

  strip.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    const { left, width } = strip.getBoundingClientRect()
    const x = event.clientX - left
    const [lo, hi] = [part.from, part.from + part.long]
      .map((at) => (at - view.from) / view.long * width)
    // A narrow part is nearly all middle, its ends held from outside.
    const inner = hi - lo < 3 * HOLD ? Math.min(2, (hi - lo) / 3) : HOLD
    const end = x > lo - HOLD && x < lo + inner
      ? 'from'
      : x > hi - inner && x < hi + HOLD ? 'to' : 'both'
    if (end === 'both' && (x < lo || x > hi)) {
      const to = view.from + x / width * view.long
      part = partMoved(part, 'both', to, seconds)
    }
    const at = end === 'to' ? part.from + part.long : part.from
    // From where it stood when it was taken hold of, or it would creep.
    drag = { end, at, last: event.clientX, width, was: part }
    strip.setPointerCapture(event.pointerId)
    strip.dataset.held = end
    show()
  })
  strip.addEventListener('pointermove', (event) => {
    if (!drag) return
    const { end, last, width, was } = drag
    const by = (event.clientX - last) / width * view.long
    drag.at += isFine(event) ? by / 10 : by
    drag.last = event.clientX
    part = partMoved(was, end, drag.at, seconds)
    show()
    follow(end)
    words()
  })
  const stop = () => {
    if (!drag) return
    const { end } = drag
    drag = null
    delete strip.dataset.held
    ends[end].focus({ preventScroll: true })
    send()
    done()
  }
  strip.addEventListener('pointerup', stop)
  strip.addEventListener('pointercancel', stop)
  strip.addEventListener('wheel', (event) => {
    event.preventDefault()
    // On its side, or with Shift, it goes along the file.
    const { deltaX, deltaY } = event
    if (event.shiftKey || Math.abs(deltaX) > Math.abs(deltaY)) {
      const from = view.from + Math.sign(deltaX || deltaY) * view.long / 8
      looks({ ...view, from: clamp(from, 0, seconds - view.long) })
      return
    }
    if (!deltaY) return
    const { left, width } = strip.getBoundingClientRect()
    const at = view.from + (event.clientX - left) / width * view.long
    const times = deltaY < 0 ? 1 / NOTCH : NOTCH
    looks(lookedAt(view, times, at, seconds))
  }, { passive: false })
  // Once the typing is over, and not in the middle of its ending.
  where.addEventListener('focusout', () => setTimeout(() => {
    if (!engaged()) done()
  }))
  const CLOSER = { '+': 1 / PRESS, '=': 1 / PRESS, '-': PRESS, 0: Infinity }
  Object.entries(ends).forEach(([end, el]) => {
    el.addEventListener('keydown', (event) => {
      const times = CLOSER[event.key]
      if (times && !event.ctrlKey && !event.metaKey) {
        event.preventDefault()
        return press(times)
      }
      const way = WAYS[event.key]
      const far = { Home: 0, End: seconds }[event.key]
      if (!way && far === undefined) return
      event.preventDefault()
      const now = end === 'to' ? part.from + part.long : part.from
      const by = isFine(event) ? FINE_S : KEY_S
      part = partMoved(part, end, far ?? now + way * by, seconds)
      show()
      follow(end)
      words()
      clearTimeout(resting)
      resting = setTimeout(send, RESTS_MS)
    })
  })
  // `name` gives what it is called on hover, which for one beside it is
  // the file.
  const button = (sign, label, press, about, name = () => label) => tipped(
    h('button.kit-option', {
      type: 'button', 'aria-label': label, onclick: press
    }, icon(sign)),
    (help) => ({ title: name() ?? label, text: help ? about : '' }))
  const count = h('small')
  const [last, next] = [
    button('prev', 'The one before it in its folder', () => sound.step(-1),
      'Plays the sound before this one in the folder it came from. One step ' +
      'to undo.', () => sound.among()?.last),
    button('next', 'The one after it in its folder', () => sound.step(1),
      'Plays the sound after this one in the folder it came from. One step ' +
      'to undo.', () => sound.among()?.next)
  ]
  const folder = h('span.kit-sound-folder', {
    role: 'group', 'aria-label': 'Its folder'
  }, h('small', {}, 'In its folder'), last, count, next)
  const placed = () => {
    const among = sound.among()
    folder.hidden = !among || among.many < 2
    if (folder.hidden) return
    const { at, many } = among
    count.textContent = `${at} of ${many}`
    // Kept to be pressed by whoever is stepping through with the keys:
    // one that is disabled loses the keyboard.
    last.setAttribute('aria-disabled', at <= 1)
    next.setAttribute('aria-disabled', at >= many)
  }
  const el = helped(h('div.kit-sound-from', {}, strip,
    h('div.kit-sound-under', {}, where, h('span.kit-sound-looks', {
      role: 'group', 'aria-label': 'How close it is looked at'
    },
    button('minus', 'Look from further away', () => press(PRESS),
      'Shows more of the file. The wheel over it does the same.'),
    button('plus', 'Look closer', () => press(1 / PRESS), 'Shows less of the ' +
      'file, and that more finely. The wheel over it does the same.')),
    folder)),
  'The part that is played', 'The file from end to end, or the first ' +
    'minute of it. Drag the part along it, or either end, or press where it ' +
    'is to begin: Shift goes finely. The wheel looks closer, and with Shift ' +
    'goes along. The arrow keys move the part, + and - look closer and ' +
    'further, 0 at all of it, and a double click on a number has it typed. ' +
    'Each part is one step to undo.')
  return { el, again, holding, engaged }
}

// Whether a sound is what is played: there is one, and `own`, the
// switch that puts it in place of something else, is on.
export const isStruck = (sound, own) =>
  own.value > 0.5 && sound.card() !== null

// For an instrument with a list of things to strike, `list`, and a
// sound in place of them by the switch `own`: the two as one choice, for
// a foot. While the sound is struck none of the list is, and pressing
// one of those goes back to it.
export const soundOr = (ui, sound, list, own) => {
  const pills = choice(list, { ui })
  const options = [...pills.querySelectorAll('.kit-option')]
  const show = () => options.forEach((pill, i) => pill.setAttribute(
    'aria-pressed', !isStruck(sound, own) && i === Math.round(list.plain)))
  options.forEach((pill) => pill.addEventListener('click', () => {
    if (own.value > 0.5) own.set(0)
  }))
  list.on(show)
  own.on(show)
  sound.on(show)
  show()
  return [pills, flag(own, { ui })]
}

// The button that says which sound it is, for a foot, and the drawer
// it opens: the sound, a way to choose a file, and the kit's own.
export const soundPick = (ui, sound) => {
  let again = () => {}
  const whole = soundFile(sound, () => show())
  const file = soundField(sound.take)
  const about = () => {
    if (sound.trouble()) return sound.trouble()
    if (sound.busy()) return 'Listening to it'
    const card = sound.card()
    return card ? soundSaid(card) : 'Drop a file anywhere on this window'
  }
  const own = () => {
    // Another part of it is on its way: what is played is still this.
    const card = sound.busy() && !sound.parting() ? null : sound.card()
    const now = sound.name()
    if (card?.file) whole.again()
    else if (card) sound.bringBack()
    return [
      card?.file ? whole.el : null,
      card ? soundCard(card) : null,
      ownRow(now ?? 'No sound', about(), h('div.kit-options', {}, ownOptions([
        ['Choose a file', false, () => file.open(),
          'Plays a sound of your own, from where it starts. Letting go of a ' +
          'file anywhere on the window does the same.'],
        ...(now
          ? [['Take it out', false, () => sound.use(null),
              'Leaves it with no sound of yours, as it was before one. Undo ' +
              'has it back.']]
          : [])
      ]))),
      h('div.kit-sound-own', { role: 'group', 'aria-label': 'Sounds it has' },
        h('small', {}, 'Or one it has'),
        ...ownOptions(sound.starters().map(({ id, name }) =>
          [name, name === now, () => sound.use({ id, name }),
            'One it has already, played as one of your own would be.'])))
    ].filter(Boolean)
  }
  const open = drawer(ui, 'Sound', [{
    name: 'What is in it',
    own: (redraw) => {
      again = redraw
      return own()
    }
  }])
  const said = h('span')
  const button = helped(h('button.kit-option.kit-open-sound', {
    type: 'button', 'aria-haspopup': 'dialog', onclick: open
  }, 'Sound', said), 'Sound', 'Which sound of yours it plays. Opens what is ' +
    'in it, which part of the file is played, and the sounds it has already.')
  const show = () => {
    said.textContent = sound.busy()
      ? 'Listening'
      : sound.name() ?? 'None'
    button.dataset.trouble = String(Boolean(sound.trouble()))
    button.setAttribute('aria-label', `Sound: ${said.textContent}`)
    if (!document.querySelector('.kit-drawer[data-panel="sound"]')) return
    // The strip is the same one, taken out and put back, which the
    // keyboard would lose its place by.
    if (whole.engaged()) return
    const back = whole.holding()
    again()
    back()
  }
  sound.on(show)
  show()
  return h('span.kit-sound-pick', {}, button, file.el)
}
