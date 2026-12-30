// What Party Line's page works out to draw its picture: the circuit's
// own sums, with the numbers it is made of. They are the plugin's
// (src/values.rs), and a test there holds these to them: change one
// and change the other.

// The point the bands meet at, in ohms: what feeds it, and the two
// things that load it to ground.
export const NODE = { fed: 3300, shunt: 620, next: 3000 }
// Each band's one coil and the four capacitors it is switched between.
export const COILS = [
  { henries: 2.06, farads: [13.7e-6, 3.3e-6, 0.854e-6, 0.22e-6] },
  { henries: 0.19, farads: [0.533e-6, 0.208e-6, 0.1e-6, 0.033e-6] },
  { henries: 0.0507, farads: [0.056e-6, 0.02e-6, 0.01e-6, 0.0047e-6] }
]
export const MOST = 16

// The pitches the picture runs between.
export const FROM = 20
export const TO = 20000

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))
const holds = 1 / NODE.fed + 1 / NODE.shunt + 1 / NODE.next
const flat = 1 / (NODE.fed * holds)

// What a band resists, all told, to be turned to a gain, or null where
// it is as good as not turned.
export const ohmsOf = (gain) => {
  if (Math.abs(gain) < 0.01) return null
  const by = Math.pow(10, Math.abs(gain) / 20)
  return gain > 0
    ? (1 / flat - by) / (holds * (by - 1))
    : 1 / (holds * (by - 1))
}

// The pitch a band rings at.
export const pitchOf = (n, at) =>
  1 / (2 * Math.PI * Math.sqrt(COILS[n].henries * COILS[n].farads[at]))

// What the bands do together at a pitch, in dB. A band is
// `{ n, at, gain }`, and `hard` how hard each one's core is to
// magnetise, one where it is empty: a fuller coil is a smaller one.
export const togetherDb = (bands, hz, hard = [1, 1, 1]) => {
  const w = 2 * Math.PI * hz
  const [re, im, up, down] = bands.reduce((sum, { n, at, gain }) => {
    const ohms = ohmsOf(gain)
    if (ohms === null) return sum
    const { henries, farads } = COILS[n]
    const across = w * henries / hard[n] - 1 / (w * farads[at])
    const size = ohms * ohms + across * across
    const [lets, turned] = [ohms / size, -across / size]
    const lifts = gain > 0 ? 1 : 0
    return [
      sum[0] + lifts * lets, sum[1] + lifts * turned,
      sum[2] + lets, sum[3] + turned
    ]
  }, [1 / NODE.fed, 0, holds, 0])
  return 10 * Math.log10(
    (re * re + im * im) / (up * up + down * down) / (flat * flat))
}

// What they would come to if each were alone and they were added.
export const addedDb = (bands, hz) =>
  bands.reduce((all, band) => all + togetherDb([band], hz), 0)

// A band alone as the kit's own band made by a coil, which is what the
// coil's window draws: they are the same curve, and this is its Q.
export const alone = ({ n, at, gain }) => {
  const hz = pitchOf(n, at)
  const ohms = ohmsOf(gain)
  const q = ohms === null
    ? 1
    : 2 * Math.PI * hz * COILS[n].henries /
      (Math.pow(10, gain / 40) * (ohms + 1 / holds))
  return { hz, gain, q }
}

// Where a pitch stands across the picture, 0 to 1, and back.
export const acrossOf = (hz) => Math.log(hz / FROM) / Math.log(TO / FROM)
export const hzAt = (across) =>
  FROM * Math.pow(TO / FROM, clamp(across, 0, 1))

// Which of a band's four pitches is nearest one.
export const nearestPitch = (n, hz) => [0, 1, 2, 3].reduce((best, at) =>
  Math.abs(Math.log(pitchOf(n, at) / hz)) <
    Math.abs(Math.log(pitchOf(n, best) / hz))
    ? at
    : best)

// The band whose dot is nearest a place, within `reach` pixels, or -1.
export const nearest = (spots, [x, y], reach = 18) => spots
  .map(([sx, sy], n) => [Math.hypot(sx - x, sy - y), n])
  .filter(([far]) => far <= reach)
  .reduce((best, one) => (one[0] < best[0] ? one : best), [Infinity, -1])[1]

// Where the bands sharing a line costs most: the pitch, and how much
// more they would come to if they added. Null where it is hardly any.
export const leansMost = (bands, steps = 120) => {
  const worst = Array.from({ length: steps + 1 }, (_, i) => hzAt(i / steps))
    .map((hz) => ({ hz, by: addedDb(bands, hz) - togetherDb(bands, hz) }))
    .reduce((a, b) => (Math.abs(b.by) > Math.abs(a.by) ? b : a))
  return Math.abs(worst.by) < 1 ? null : worst
}

// How the amplifiers stand, in words, from how far up its supply each
// is: which has run out, or how much is left to the nearer.
export const amplifiersSay = (first, last) => {
  const out = [first >= 0.98, last >= 0.98]
  if (out[0] && out[1]) return 'Both amplifiers have run out'
  if (out[0]) return 'The first amplifier has run out'
  if (out[1]) return 'The last amplifier has run out'
  const most = Math.max(first, last)
  if (most < 0.001) return 'Both amplifiers at rest'
  const which = last >= first ? 'last' : 'first'
  return `${Math.round(-20 * Math.log10(most))} dB left in the ${which} amplifier`
}
