// A sound of a person's own, for the tests: the file is read here, in
// the page, by whatever sounds the browser it runs in can read, at the
// rate the plugin runs at. It is not played, and goes nowhere but to
// the plugin's own side (src/mine.rs).

// How long a stretch of it is tried, in seconds, and the most frames.
const LONGEST = 10
const MOST = 900000
// As much of a file as is worth reading: an hour of a lossless one.
const LARGEST = 800e6
// How many frames go over at once.
const PIECE = 1 << 16

export const longest = (rate) => Math.min(MOST, Math.floor(LONGEST * rate))

// Where the loudest `long` frames of it begin, to half a second.
export const loudest = ([left, right], long, rate) => {
  const hop = Math.max(1, Math.round(rate / 2))
  if (left.length <= long) return 0
  const sums = Array.from({ length: Math.ceil(left.length / hop) }, (_, k) => {
    let sum = 0
    const to = Math.min(left.length, (k + 1) * hop)
    for (let i = k * hop; i < to; i++) sum += left[i] ** 2 + right[i] ** 2
    return sum
  })
  const hops = Math.ceil(long / hop)
  const last = Math.floor((left.length - long) / hop)
  let much = sums.slice(0, hops).reduce((all, x) => all + x, 0)
  let best = { at: 0, much }
  for (let k = 1; k <= last; k++) {
    much += (sums[k + hops - 1] ?? 0) - sums[k - 1]
    if (much > best.much * 1.0001) best = { at: k, much }
  }
  return best.at * hop
}

// Left and right in turn as 32 bit floats, in letters.
export const packed = ([left, right], from, to) => {
  const both = new Float32Array((to - from) * 2)
  for (let i = from; i < to; i++) {
    both[(i - from) * 2] = left[i]
    both[(i - from) * 2 + 1] = right[i]
  }
  const bytes = new Uint8Array(both.buffer)
  let text = ''
  for (let i = 0; i < bytes.length; i += 0x8000) {
    text += String.fromCharCode(...bytes.subarray(i, i + 0x8000))
  }
  return window.btoa(text)
}

export const isSound = ({ name = '', type = '' }) =>
  /^(audio|video)\//.test(type) ||
  /\.(wav|wave|aif|aiff|flac|mp3|m4a|aac|ogg|oga|opus|webm|mp4)$/i.test(name)

// Reads `file` and hands `tell` its loudest stretch. Gives back why not,
// in words, or nothing.
export const handOver = async (file, rate, tell) => {
  if (!rate) return 'Pick what to look at first'
  if (file.size > LARGEST) return `${file.name} is too long to read`
  let read
  try {
    const made = new window.OfflineAudioContext(2, 1, rate)
    read = await made.decodeAudioData(await file.arrayBuffer())
  } catch {
    return `${file.name} could not be read as a sound`
  }
  const left = read.getChannelData(0)
  const sides = [left,
    read.numberOfChannels > 1 ? read.getChannelData(1) : left]
  const frames = Math.min(left.length, longest(rate))
  if (!frames) return `There is nothing in ${file.name}`
  const from = loudest(sides, frames, rate)
  tell({
    mine: {
      name: file.name,
      rate,
      frames,
      from: from / rate,
      of: left.length / rate
    }
  })
  for (let at = from; at < from + frames; at += PIECE) {
    tell({ mine_part: packed(sides, at, Math.min(at + PIECE, from + frames)) })
  }
  return ''
}

const clock = (seconds) => `${Math.floor(seconds / 60)}:${
  String(Math.floor(seconds % 60)).padStart(2, '0')}`

// What was tried of it, for the line over the picture.
export const stretchSaid = ({ name, from, long, of }) =>
  of > long + 0.5
    ? `${name}, ${Math.round(long)} s from ${clock(from)}`
    : name
