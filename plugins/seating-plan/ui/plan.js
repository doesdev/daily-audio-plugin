// What Seating Plan's page works out for itself: where a note of a
// chord sits, how a pitch is sent in a meter, a pitch's name, and the
// chord drawn when no sound is playing. `seatOf` and `pitchFraction`
// are the sums the plugin uses (src/seats.rs, src/lib.rs), held to
// the same numbers by a test on each side.

export const MOST_SEATS = 8
export const LOW_TO_HIGH = 0
export const HIGH_TO_LOW = 1
export const FROM_THE_MIDDLE = 2

// A meter's pitch runs from 40 Hz over seven octaves.
export const PITCH_LOW = 40
export const PITCH_OCTAVES = 7

// Where the note of `rank` (the lowest is nought) of `count` sits,
// from -1 (left) to 1 (right).
export const seatOf = (rank, count, order) => {
  if (count < 2) return 0
  const at = Math.min(rank, count - 1)
  const last = count - 1
  if (order === HIGH_TO_LOW) return 1 - 2 * at / last
  if (order === FROM_THE_MIDDLE) {
    if (at === 0) return 0
    const step = Math.ceil(at / 2) / Math.ceil(last / 2)
    return at % 2 === 1 ? -step : step
  }
  return -1 + 2 * at / last
}

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

export const pitchFraction = (hz) =>
  clamp(Math.log2(Math.max(hz, 1e-9) / PITCH_LOW) / PITCH_OCTAVES, 0, 1)

export const hzOf = (fraction) => PITCH_LOW * 2 ** (fraction * PITCH_OCTAVES)

const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#',
  'B']

// The nearest note's name, with its octave: A4 is 440 Hz.
export const nameOf = (hz) => {
  const key = Math.round(69 + 12 * Math.log2(hz / 440))
  return `${NAMES[((key % 12) + 12) % 12]}${Math.floor(key / 12) - 1}`
}

// The seated notes the plugin sends, lowest first: those whose size
// says a note is there.
export const heardSeats = (meters) => meters
  .filter(({ size }) => size > 0)
  .map(({ place, pitch, size }) => ({
    hz: hzOf(pitch), across: place * 2 - 1, size, seated: true
  }))

// What is drawn with no sound: a chord of four, C3 E3 G3 B3, seated
// as set. `across` is where each is drawn, Spread and all.
const EXAMPLE = [130.81, 164.81, 196.0, 246.94]

export const exampleSeats = ({ spread, order, seats }) => {
  const seated = Math.min(EXAMPLE.length, seats)
  // Past the seats there are, the last stand in the middle.
  return EXAMPLE.map((hz, i) => ({
    hz,
    across: i < seated ? seatOf(i, seated, order) * spread : 0,
    size: i < seated ? 0.8 : 0.4,
    seated: i < seated
  }))
}
