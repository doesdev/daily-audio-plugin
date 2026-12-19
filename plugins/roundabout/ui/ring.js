// The sums the page shares with the sound (src/ring.rs), and a chord
// made up to draw with them while nothing plays. Each is held to the
// same numbers on both sides: change one and change the other.

// What each choice of Parts is.
export const PARTS = [6, 12, 24]

const LOWEST_HZ = 40
const HIGHEST_HZ = 16000
const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// A pitch on the scale the ear spaces its own bands by.
export const stepsOf = (hz) => 21.4 * Math.log10(1 + 0.00437 * hz)
export const hzOf = (steps) => (10 ** (steps / 21.4) - 1) / 0.00437

const [LOW, HIGH] = [LOWEST_HZ, HIGHEST_HZ].map(stepsOf)

// The pitch a part is centred on, and where a pitch is among the
// parts: 0 at the bottom of the lowest, 1 at the top of the highest.
export const centreOf = (index, parts) =>
  hzOf(LOW + (HIGH - LOW) * (index + 0.5) / parts)
export const heightOf = (hz) =>
  clamp((stepsOf(hz) - LOW) / (HIGH - LOW), 0, 1)

// How much of the way a beat `deep` dB from loudest to quietest is
// carried, where one `reach` dB deep goes half of it.
export const carried = (deep, reach) => {
  const r = (deep / Math.max(reach, 0.01)) ** 4
  return r / (1 + r)
}

// Where a part stands, -1 (left) to 1 (right).
export const place = (climbing, standing, loudest, turn) => {
  const angle = clamp(loudest, -1, 1) * Math.PI / 2
  return clamp(-climbing * turn * Math.cos(angle) +
    standing * Math.sin(angle), -1, 1)
}

// How much of a beat of `hz` is left by what smooths the level and
// what takes its slow drift off.
export const passed = (hz, slowest, fastest) => {
  const quick = (hz / (fastest * 1.5)) ** 2
  const slow = (slowest * 0.5 / hz) ** 2
  return 1 / ((1 + quick) * (1 + slow))
}

// The chord drawn at rest: every part has two notes seven cents apart
// in it, so the higher it is the quicker it beats.
const CENTS = 7
const DEEP_DB = 11
export const beatOf = (hz) => hz * (2 ** (CENTS / 1200) - 1)

// Whether a part is between Moves from and Moves to, 0 to 1.
export const inside = (hz, from, to) => {
  const at = stepsOf(hz)
  return clamp(at - stepsOf(from) + 0.5, 0, 1) *
    clamp(stepsOf(Math.max(from, to)) - at + 0.5, 0, 1)
}

// The rings of that chord with these settings, lowest first: each the
// path of its part as `[across, front]`, oldest first and where it is
// now last. `across` is -1 (left) to 1 (right) and `front` -1 (quiet,
// behind) to 1 (loud, in front).
const POINTS = 40
export const rings = ({
  parts, swing, loudest, other, slowest, fastest, reach, from, to
}) => Array.from({ length: PARTS[parts] }, (_, i) => {
  const hz = centreOf(i, PARTS[parts])
  const beat = beatOf(hz)
  const share = inside(hz, from, to) *
    carried(DEEP_DB * passed(beat, slowest, fastest), reach)
  const turn = other && i % 2 ? -1 : 1
  // Where in its beat it is: each a little on from the one under it,
  // so the dots can be told apart.
  const now = i * 0.381966
  return Array.from({ length: POINTS }, (_, k) => {
    const at = 2 * Math.PI * (now + 0.8 * k / (POINTS - 1))
    const [climbing, standing] = [Math.cos(at) * share, Math.sin(at) * share]
    return [swing * place(climbing, standing, loudest, turn), standing]
  })
})

// The same from what the plugin said of two of its meters over the
// last second or so: nought in `stands` is a part with nothing in it.
export const heardRing = (places, stands) => places
  .map((x, k) => [x * 2 - 1, (stands[k] - 0.1) / 0.45 - 1, stands[k]])
  .filter(([, , stand]) => stand > 0)
  .map(([across, front]) => [across, clamp(front, -1, 1)])
