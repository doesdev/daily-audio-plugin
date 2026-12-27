// A sound file read by the page: let go of on an editor or chosen from a
// dialog, whatever kind it is, into numbers at the rate the kit keeps.
// A webview reads every kind but AIFF, and that is read here. What
// becomes of it is the plugin's own: nothing is played or kept.

import { h } from './kit.js'

export const RATE = 48000
// Past this a file is a recording of something else, and would be
// unpacked whole to have a little of it used.
const MOST_BYTES = 200e6
// How loud a sound is where it starts, against its loudest.
const STARTS = 0.05

const TOO_LARGE = 'That file is too large'
const NOT_ONE = 'That file is not a sound this can read'

// ---- the numbers

// As much of one as is wanted: all of it, or `seconds` of one that is
// longer, from where it starts.
export const startOf = (channels, seconds) => {
  const most = Math.round(seconds * RATE)
  if (channels[0].length <= most) return channels
  const tall = channels.reduce((peak, x) =>
    x.reduce((most, v) => Math.max(most, Math.abs(v)), peak), 0)
  const at = Math.min(...channels.map((x) => {
    const first = x.findIndex((v) => Math.abs(v) > STARTS * tall)
    return first < 0 ? x.length : first
  }))
  const from = Math.max(0, at - Math.round(0.002 * RATE))
  return channels.map((x) => x.slice(from, from + most))
}

// As a side reads it: 16 bits a sample, as tall as they go, a sample of
// each channel in turn, in base64.
export const packed = (channels) => {
  const peak = channels.reduce((peak, x) =>
    x.reduce((most, v) => Math.max(most, Math.abs(v)), peak), 1e-9)
  const many = channels.length
  const bytes = new Uint8Array(2 * many * channels[0].length)
  const view = new DataView(bytes.buffer)
  channels.forEach((x, ch) => x.forEach((v, i) =>
    view.setInt16(2 * (i * many + ch), Math.round(v / peak * 32767), true)))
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

export const nameOf = (file) => file.replace(/\.[a-z0-9]{2,5}$/i, '')

export const isSound = ({ name = '', type = '' }) => type.startsWith('audio/') ||
  /\.(wav|wave|aif|aiff|aifc|flac|mp3|m4a|ogg|oga|opus)$/i.test(name)

// ---- the page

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
  const many = own.channels.length
  const [{ length }] = own.channels
  const long = Math.ceil(length / own.rate * RATE)
  const line = new window.OfflineAudioContext(many, long, RATE)
  const sound = line.createBuffer(many, length, own.rate)
  own.channels.forEach((x, ch) => sound.copyToChannel(x, ch))
  const player = line.createBufferSource()
  player.buffer = sound
  player.connect(line.destination)
  player.start()
  const heard = await line.startRendering()
  return own.channels.map((_, ch) => heard.getChannelData(ch))
}

// `file` as { name, channels }: at `RATE`, its first `seconds` from where
// it starts. What cannot be read throws why, in words.
export const readSound = async (file, seconds) => {
  if (file.size > MOST_BYTES) throw new Error(TOO_LARGE)
  const channels = await decoded(await file.arrayBuffer())
    .catch(() => { throw new Error(NOT_ONE) })
  if (!channels[0]?.length) throw new Error(NOT_ONE)
  return { name: nameOf(file.name), channels: startOf(channels, seconds) }
}

// The dialog to choose one by: `open()` shows it, and `el` goes on the
// page, where it is not seen.
export const soundField = (take) => {
  const el = h('input', {
    type: 'file',
    accept: 'audio/*,.wav,.aif,.aiff,.aifc,.flac,.mp3,.ogg,.opus,.m4a',
    hidden: ''
  })
  el.addEventListener('change', () => {
    const [file] = el.files
    el.value = ''
    if (file) take(file)
  })
  return { el, open: () => el.click() }
}

// What kind a file is, is all that is told of one until it is let go of,
// and not even that of a kind the computer has no name for.
const maySound = (event) => [...event.dataTransfer?.items ?? []].some(
  ({ kind, type }) => kind === 'file' && (!type || type.startsWith('audio/')))

// A sound let go of anywhere on the editor is given to `take`, and any
// other file is left to the kit. While one is over it, `words` say what
// letting go does: where to let go is not something to aim at.
export const takesSounds = (words, take) => {
  const over = h('div.kit-drop', { hidden: '' }, h('b', {}, words))
  document.body.append(over)
  // Moving from one part to another is a leave and an enter, so what
  // is over is what has come and not gone.
  let within = 0
  const show = (now) => {
    within = Math.max(0, now)
    over.hidden = within === 0
  }
  window.addEventListener('dragenter', (event) => {
    if (maySound(event)) show(within + 1)
  })
  window.addEventListener('dragleave', (event) => {
    if (maySound(event)) show(within - 1)
  })
  // Before the kit's own, which would look for a preset in it.
  window.addEventListener('drop', (event) => {
    show(0)
    const [file] = event.dataTransfer?.files ?? []
    if (!file || !isSound(file)) return
    event.preventDefault()
    event.stopImmediatePropagation()
    take(file)
  }, true)
}
