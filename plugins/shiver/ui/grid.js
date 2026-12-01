// What Shiver's page works out for itself, to draw: where each side's
// wire rings, what the loop gives back, and how long a ring lasts.
// Each is held to the sound by a test in tests/sound.rs with the same
// numbers as ui/test.js: change one and change the other.

// As src/lib.rs has it: the wire's three bends against the first, and
// how much of each the wire carries.
export const MODES = [[1, 1], [2.756, 0.5], [5.404, 0.25]]
export const MOST_SPREAD = 0.12
export const MOST_SHAKE = 400
export const MOST_PING = 0.00625

// The pitch of `mode` (0 to 2) of the wire on `side` (0 left, 1
// right) at Pitch `pitch` Hz and Spread `spread` (0 to 1).
export const modeHz = (pitch, spread, side, mode) =>
  pitch * (side === 1 ? 1 + MOST_SPREAD * spread : 1) * MODES[mode][0]

// What the loop gives back for what it takes at the wire's pitch, at
// Shake and Ping (each 0 to 1). At one or more the valve howls.
export const loopGain = (shake, ping) =>
  shake * MOST_SHAKE * ping * MOST_PING

// How long a ring of `ring` seconds lasts to fall 60 dB with the loop
// closed at `gain`: infinite at one or more.
export const ringsFor = (ring, gain) =>
  gain >= 1 ? Infinity : ring / (1 - gain)

// How far a ring has fallen, in dB, `seconds` after the hit.
export const fallen = (ring, gain, seconds) => {
  const lasts = ringsFor(ring, gain)
  return Number.isFinite(lasts) ? -60 * seconds / lasts : 0
}

// What the header says of a ring at these settings: how long it lasts,
// or that it holds itself up.
export const said = (ring, gain) => {
  const lasts = ringsFor(ring, gain)
  if (!Number.isFinite(lasts)) return 'The loop holds the ring up: it howls'
  const time = lasts < 1
    ? `${Math.round(lasts * 1000)} ms`
    : `${lasts.toFixed(1)} s`
  return `A hit rings for ${time}`
}
