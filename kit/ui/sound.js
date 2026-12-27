// A sound brought into an instrument, on the page: a file let go of
// anywhere on the editor or chosen from a dialog, read here into one
// channel at the rate the kit keeps, and handed to the plugin's side
// (`kit_sound::Sounds`), which says what it found. The page holds a
// name and an id, so a sound is undone, and A and B each have theirs,
// without either holding any of it.

import {
  choice, clamp, drawer, flag, h, normOf, onSide, ownOptions, ownRow, tellSide
} from './kit.js'

// What the kit keeps (`kit_sound::RATE`, `LONGEST_S`).
export const RATE = 48000
export const LONGEST_S = 1.5
// Past this a file is a recording of something else, and would be
// unpacked whole to have a second and a half of it taken.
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

// From where it starts, as much as is kept. The side trims it again,
// finely: this is what spares sending a minute of it.
export const startOf = (x) => {
  const peak = x.reduce((most, v) => Math.max(most, Math.abs(v)), 0)
  const at = x.findIndex((v) => Math.abs(v) > STARTS * peak)
  const from = Math.max(0, at - Math.round(0.002 * RATE))
  return x.slice(from, from + Math.round(LONGEST_S * RATE))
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
export const soundOf = (ui, opts = {}) => {
  const listeners = new Set()
  let ref = null
  let card = null
  let starters = []
  let busy = false
  let trouble = ''
  const tell = () => {
    listeners.forEach((fn) => fn())
    ui.presets.moved()
  }
  const put = (to) => {
    ref = to
    trouble = ''
    busy = to !== null && card?.id !== to.id
    if (to === null) card = null
    tellSide({ sound: { use: to?.id ?? null } })
    tell()
  }
  const change = (to) => {
    const values = [...ui.store.get().values]
    const moves = to ? opts.takes?.() ?? [] : []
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
    if (told.took) change(now)
    else if (!busy) ref = now
    tell()
  }
  const take = async (file) => {
    if (!file) return
    busy = true
    trouble = ''
    tell()
    try {
      if (file.size > MOST_BYTES) throw new Error(TOO_LARGE)
      const channels = await decoded(await file.arrayBuffer())
        .catch(() => { throw new Error(NOT_ONE) })
      const data = packed(startOf(mixed(channels)))
      tellSide({ sound: { take: { name: nameOf(file.name), data } } })
    } catch (ex) {
      busy = false
      trouble = ex.message
      tell()
    }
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
    take,
    use: change,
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
    const card = sound.busy() ? null : sound.card()
    const now = sound.name()
    return [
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
    if (document.querySelector('.kit-drawer[data-panel="sound"]')) again()
  }
  sound.on(show)
  show()
  return h('span.kit-sound-pick', {}, button, file)
}
