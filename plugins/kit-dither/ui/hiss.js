// How loud the dither's hiss is at each pitch and what the ear can hear
// there, for the glass: the sums of `kit_dsp::Dither` again, and held
// to what it makes by `test.js` and `tests/sound.rs`.

// Taps, points and bounds as `kit/dsp/src/dither.rs` has them.
const ORDER = 12
const GRID = 2048
const LOWEST_HZ = 1000
export const SHAPES = ['Flat', 'Gentle', 'Strong']
const CURVES = [[0, 0], [0.5, 30], [1, 40]]

// The threshold of hearing in quiet, in dB (Terhardt, 1979).
export const hearingDb = (hz) => {
  const k = Math.max(20, hz) / 1000
  return 3.64 * k ** -0.8 - 6.5 * Math.exp(-0.6 * (k - 3.3) ** 2) +
    1e-3 * k ** 4
}

// The filter each rounding's error is fed back through.
export const tapsFor = (rate, shape) => {
  const [share, most] = CURVES[shape]
  if (!share) return []
  const turns = Array.from({ length: GRID }, (_, i) =>
    (i + 0.5) / GRID * Math.PI)
  const ear = turns.map((w) =>
    hearingDb(Math.max(LOWEST_HZ, w / (2 * Math.PI) * rate)))
  const lowest = Math.min(...ear)
  const power = ear.map((db) =>
    10 ** (-share * Math.min(most, Math.max(0, db - lowest)) / 10))
  const alike = Array.from({ length: ORDER + 1 }, (_, k) =>
    turns.reduce((sum, w, i) => sum + power[i] * Math.cos(k * w), 0))
  let filter = [1]
  let left = alike[0]
  for (let i = 1; i <= ORDER; i++) {
    const ahead = filter.reduce((sum, t, j) => sum + t * alike[i - j], 0)
    const turn = -ahead / left
    const before = [...filter, 0]
    filter = before.map((t, j) => t + turn * before[i - j])
    left *= 1 - turn * turn
  }
  return filter.slice(1)
}

// How wide a band the ear hears together round a pitch, in Hz (Glasberg
// and Moore, 1990).
export const earWidth = (hz) => 24.7 * (4.37 * hz / 1000 + 1)

// How loud the hiss of `bits` is at `hz`, in dB against a sine at full
// scale, over as wide a band as the ear hears together there.
export const hissDb = (bits, taps, rate, hz) => {
  const step = 2 ** (1 - bits)
  const [re, im] = taps.reduce(([re, im], tap, k) => {
    const w = 2 * Math.PI * hz / rate * (k + 1)
    return [re + tap * Math.cos(w), im - tap * Math.sin(w)]
  }, [1, 0])
  const all = step * step / 4 * (re * re + im * im)
  return 10 * Math.log10(all * earWidth(hz) / (rate / 2) / 0.5)
}

// How loud full scale is taken to be played, in dB: a loud room.
export const PLAYED_AT = 105

// The pitch the hiss comes nearest to being heard at, and how far over
// what can be heard it is there: under nought it is not heard at all.
export const nearest = (bits, taps, rate) => {
  const top = Math.min(16000, rate / 2)
  return Array.from({ length: 200 }, (_, i) => 100 * (top / 100) ** (i / 199))
    .map((hz) =>
      ({ hz, over: hissDb(bits, taps, rate, hz) + PLAYED_AT - hearingDb(hz) }))
    .reduce((most, one) => (one.over > most.over ? one : most))
}

export const nearSaid = ({ over }) => {
  const size = Math.round(Math.abs(over))
  if (size === 0) return 'the hiss is just at what can be heard'
  return over < 0
    ? `the hiss is ${size} dB under what can be heard`
    : `the hiss is ${size} dB over what can be heard`
}

// The word length a meter's share stands for (`MOST_BITS`), in words.
export const bitsOf = (share) => Math.round(share * 32)
export const bitsSaid = (bits) => bits === 0
  ? 'silent'
  : bits > 24 ? 'floating point' : `${bits} bits`

// What the two together mean, where it is news: a sound already as
// short as the file has been rounded before.
export const already = (came, bits) =>
  bits !== null && came > 0 && came <= bits
