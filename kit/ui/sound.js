// A sound brought into an instrument, on the page: a file let go of
// anywhere on the editor or chosen from a dialog, read here into one
// channel at the rate the kit keeps, and handed to the plugin's side
// (`kit_sound::Sounds`), which says what it found. The page holds a
// name and an id, so a sound is undone, and A and B each have theirs,
// without either holding any of it.

import {
  choice, clamp, drawer, flag, h, isFine, normOf, onSide, ownOptions, ownRow,
  ownValue, tellSide
} from './kit.js'

// What the kit keeps, the least of a sound that is played, and the most
// of a file that is held beside it to take another part of
// (`kit_sound::RATE`, `LONGEST_S`, `LEAST_S`, `FILE_S`).
export const RATE = 48000
export const LONGEST_S = 1.5
export const LEAST_S = 0.05
export const FILE_S = 60
// Past this a file is a recording of something else, and would be
// unpacked whole to have a second and a half of it played.
const MOST_BYTES = 200e6
// How loud a sound is where it starts, against its loudest.
const STARTS = 0.05

const TOO_LARGE = 'That file is too large: a short sound is what it takes'
const NOT_ONE = 'That file is not a sound this can read'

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

// As much of a file as is held: all of it, or a minute of one that is
// longer, from where it starts.
export const wholeOf = (x) => {
  const most = FILE_S * RATE
  if (x.length <= most) return x
  const peak = x.reduce((most, v) => Math.max(most, Math.abs(v)), 0)
  const at = x.findIndex((v) => Math.abs(v) > STARTS * peak)
  const from = Math.max(0, at - Math.round(0.002 * RATE))
  return x.slice(from, from + most)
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

// Seconds from what a person types: 12.5, 0:12.5 or 250 ms.
export const partTyped = (text) => {
  const said = text.trim().replace(',', '.')
  const [, minutes = 0, number, unit] =
    /^(?:(\d+):)?(\d+\.?\d*|\.\d+)\s*(s|ms)?$/i.exec(said) ?? []
  if (number === undefined) return null
  return (minutes * 60 + Number(number)) / (/^ms$/i.test(unit) ? 1000 : 1)
}

// As the side reads it: 16 bits a sample, as tall as they go, in
// base64.
export const packed = (x) => {
  const peak = x.reduce((most, v) => Math.max(most, Math.abs(v)), 1e-9)
  const bytes = new Uint8Array(2 * x.length)
  const view = new DataView(bytes.buffer)
  x.forEach((v, i) => view.setInt16(2 * i, Math.round(v / peak * 32767), true))
  const run = 0x8000
  const runs = Math.ceil(bytes.length / run)
  return btoa(Array.from({ length: runs }, (_, k) =>
    String.fromCharCode(...bytes.subarray(k * run, (k + 1) * run))).join(''))
}

// Ten bytes of a number as AIFF has its rate.
const longFloat = (view, at) => {
  const power = (view.getUint16(at) & 0x7fff) - 16383
  return view.getUint32(at + 2) * 2 ** (power - 31)
}

const SAMPLES = {
  8: (view, at) => view.getInt8(at) / 128,
  16: (view, at) => view.getInt16(at) / 32768,
  24: (view, at) => (view.getInt16(at) * 256 + view.getUint8(at + 2)) / 8388608,
  32: (view, at) => view.getInt32(at) / 2147483648
}

// An AIFF, which a webview does not read and half of all sample packs
// are: { rate, channels }, or null for what is not one or is packed.
export const readAiff = (buffer) => {
  const view = new DataView(buffer)
  const word = (at) => String.fromCharCode(...[0, 1, 2, 3].map((k) =>
    view.getUint8(at + k)))
  if (buffer.byteLength < 12 || word(0) !== 'FORM') return null
  const kind = word(8)
  if (kind !== 'AIFF' && kind !== 'AIFC') return null
  const found = {}
  for (let at = 12; at + 8 <= buffer.byteLength;) {
    const long = view.getUint32(at + 4)
    found[word(at)] = { at: at + 8, long }
    at += 8 + long + long % 2
  }
  const { COMM: form, SSND: data } = found
  if (!form || !data || form.at + 18 > buffer.byteLength) return null
  // The other way round, as Logic writes them, is the one packing that
  // is no packing.
  const packing = kind === 'AIFC' ? word(form.at + 18) : 'NONE'
  const little = packing === 'sowt'
  const many = view.getUint16(form.at)
  const bits = view.getUint16(form.at + 6)
  const read = SAMPLES[bits]
  if (!many || !read || !(little || packing === 'NONE')) return null
  const size = bits / 8
  const from = data.at + 8 + view.getUint32(data.at)
  const frames = Math.min(view.getUint32(form.at + 2),
    Math.floor((buffer.byteLength - from) / size / many))
  if (frames < 1) return null
  const one = little
    ? (at) => {
        const turned = new DataView(new ArrayBuffer(size))
        for (let k = 0; k < size; k++) {
          turned.setUint8(size - 1 - k, view.getUint8(at + k))
        }
        return read(turned, 0)
      }
    : (at) => read(view, at)
  return {
    rate: longFloat(view, form.at + 8),
    channels: Array.from({ length: many }, (_, ch) =>
      Float32Array.from({ length: frames }, (_, i) =>
        one(from + (i * many + ch) * size)))
  }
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

// A file's name with its ending off, which says nothing of the sound.
export const nameOf = (file) => file.replace(/\.[a-z0-9]{2,5}$/i, '')

// Where a mode stands in a picture of them, across from 60 Hz to 12
// kHz and up over 50 dB from the loudest: both 0 to 1.
export const modePlace = ([ratio, gain], root, loudest) => ({
  x: clamp(Math.log2(ratio * root / 60) / Math.log2(12000 / 60)),
  y: clamp(1 + 20 * Math.log10(gain / loudest) / 50)
})

// ---- the DOM

const decoded = async (buffer) => {
  const own = readAiff(buffer)
  if (!own) {
    const heard = await new window.OfflineAudioContext(1, 1, RATE)
      .decodeAudioData(buffer)
    return Array.from({ length: heard.numberOfChannels }, (_, ch) =>
      heard.getChannelData(ch))
  }
  if (own.rate === RATE) return own.channels
  // Played through once at the kit's rate, which is the webview's own
  // way from one rate to another.
  const one = mixed(own.channels)
  const long = Math.ceil(one.length / own.rate * RATE)
  const line = new window.OfflineAudioContext(1, long, RATE)
  const sound = line.createBuffer(1, one.length, own.rate)
  sound.copyToChannel(one, 0)
  const player = line.createBufferSource()
  player.buffer = sound
  player.connect(line.destination)
  player.start()
  return [(await line.startRendering()).getChannelData(0)]
}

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
// longer here, and `part({ from, long })` plays another part of it.
export const soundOf = (ui, opts = {}) => {
  const listeners = new Set()
  let ref = null
  let card = null
  let starters = []
  let busy = false
  let trouble = ''
  // The part asked for, until it is there to be played.
  let asked = null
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
    if (told.given) {
      return ui.presets.given({ before: ref, after: told.given, put })
    }
    starters = told.starters
    busy = told.busy
    trouble = told.trouble ?? ''
    card = told.now
    const now = card && { id: card.id, name: card.name }
    if (!busy) asked = null
    // Another part of the same is no reason to move a setting again.
    if (told.took) told.part ? change(now, []) : change(now)
    else if (!busy) ref = now
    tell()
  }
  const take = async (file) => {
    if (!file) return
    busy = true
    trouble = ''
    asked = null
    tell()
    try {
      if (file.size > MOST_BYTES) throw new Error(TOO_LARGE)
      const channels = await decoded(await file.arrayBuffer())
        .catch(() => { throw new Error(NOT_ONE) })
      const data = packed(wholeOf(mixed(channels)))
      tellSide({ sound: { take: { name: nameOf(file.name), data } } })
    } catch (ex) {
      busy = false
      trouble = ex.message
      tell()
    }
  }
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
  ui.presets.files(take)
  drops()
  tellSide({ sound: {} })
  return {
    card: () => card,
    name: () => ref?.name ?? null,
    starters: () => starters,
    busy: () => busy,
    trouble: () => trouble,
    file: () => card?.file ? { ...card.file, ...asked } : null,
    parting: () => asked !== null,
    part,
    take,
    use: (to) => change(to),
    on: (fn) => {
      listeners.add(fn)
      return () => listeners.delete(fn)
    }
  }
}

const isFile = (event) =>
  [...event.dataTransfer?.types ?? []].includes('Files')

// A file over any part of the editor is over the whole of it: where to
// let go is not something to aim at.
const drops = () => {
  const over = h('div.kit-drop', { hidden: '' },
    h('b', {}, 'Let go to play it'))
  document.body.append(over)
  // Moving from one part to another is a leave and an enter, so what
  // is over is what has come and not gone.
  let within = 0
  const show = (now) => {
    within = Math.max(0, now)
    over.hidden = within === 0
  }
  window.addEventListener('dragenter', (event) => {
    if (isFile(event)) show(within + 1)
  })
  window.addEventListener('dragleave', (event) => {
    if (isFile(event)) show(within - 1)
  })
  window.addEventListener('drop', () => show(0))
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
  const wave = h('path')
  const strip = h('div.kit-sound-file', {
    role: 'group', 'aria-label': 'The file, and the part that is played'
  },
  h('svg', {
    viewBox: '0 0 960 100', preserveAspectRatio: 'none', 'aria-hidden': 'true'
  }, wave), Object.values(ends))
  const where = h('div.kit-sound-where')
  let part = null
  let seconds = 1
  let shape = null
  let drag = null
  let resting = null

  const show = () => {
    const to = part.from + part.long
    strip.style.setProperty('--from', part.from / seconds)
    strip.style.setProperty('--to', to / seconds)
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
    send()
  }
  const numbers = () => [...where.querySelectorAll('output')]
  // Gives the keyboard back the place it has here now, once what is
  // drawn has been drawn again.
  const holding = () => {
    const on = document.activeElement
    const at = numbers().findIndex((el) => el.contains(on))
    const to = () => strip.contains(on) ? on : numbers()[at]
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
    seconds = file.seconds
    if (shape !== file.shape) {
      shape = file.shape
      const step = 960 / shape.length
      wave.setAttribute('d', shape.map((tall, i) => {
        const half = Math.max(0.6, tall * 47)
        return `M${(i + 0.5) * step} ${50 - half}V${50 + half}`
      }).join(''))
    }
    show()
    words()
  }

  strip.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    const { left, width } = strip.getBoundingClientRect()
    const x = event.clientX - left
    const [lo, hi] = [part.from, part.from + part.long]
      .map((at) => at / seconds * width)
    // A narrow part is nearly all middle, its ends held from outside.
    const inner = hi - lo < 3 * HOLD ? Math.min(2, (hi - lo) / 3) : HOLD
    const end = x > lo - HOLD && x < lo + inner
      ? 'from'
      : x > hi - inner && x < hi + HOLD ? 'to' : 'both'
    if (end === 'both' && (x < lo || x > hi)) {
      part = partMoved(part, 'both', x / width * seconds, seconds)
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
    const by = (event.clientX - last) / width * seconds
    drag.at += isFine(event) ? by / 10 : by
    drag.last = event.clientX
    part = partMoved(was, end, drag.at, seconds)
    show()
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
  // Once the typing is over, and not in the middle of its ending.
  where.addEventListener('focusout', () => setTimeout(() => {
    if (!engaged()) done()
  }))
  Object.entries(ends).forEach(([end, el]) => {
    el.addEventListener('keydown', (event) => {
      const way = WAYS[event.key]
      const far = { Home: 0, End: seconds }[event.key]
      if (!way && far === undefined) return
      event.preventDefault()
      const now = end === 'to' ? part.from + part.long : part.from
      const by = isFine(event) ? FINE_S : KEY_S
      part = partMoved(part, end, far ?? now + way * by, seconds)
      show()
      words()
      clearTimeout(resting)
      resting = setTimeout(send, RESTS_MS)
    })
  })
  const el = h('div.kit-sound-from', {}, strip, where)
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
  const file = h('input', {
    type: 'file',
    accept: 'audio/*,.wav,.aif,.aiff,.aifc,.flac,.mp3,.ogg,.opus,.m4a',
    hidden: '',
    'aria-hidden': 'true',
    tabindex: -1,
    onchange: () => {
      sound.take(file.files[0])
      file.value = ''
    }
  })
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
    return [
      card?.file ? whole.el : null,
      card ? soundCard(card) : null,
      ownRow(now ?? 'No sound', about(), h('div.kit-options', {}, ownOptions([
        ['Choose a file', false, () => file.click()],
        ...(now ? [['Take it out', false, () => sound.use(null)]] : [])
      ]))),
      h('div.kit-sound-own', { role: 'group', 'aria-label': 'Sounds it has' },
        h('small', {}, 'Or one it has'),
        ...ownOptions(sound.starters().map(({ id, name }) =>
          [name, name === now, () => sound.use({ id, name })])))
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
  const button = h('button.kit-option.kit-open-sound', {
    type: 'button', 'aria-haspopup': 'dialog', onclick: open
  }, 'Sound', said)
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
  return h('span.kit-sound-pick', {}, button, file)
}
