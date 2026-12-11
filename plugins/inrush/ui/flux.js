// What Inrush's page works out to draw its notes: how a key, the
// centre of a note's flux and how far it swings are read from the
// meters, and which stretches of the last few seconds each note
// sounded for. The meters are written in src/lib.rs (`SPAN`, `KEYS`):
// change one and change the other.

// The flux meters' span either way, on the core's own scale (one is
// where the core is full), and the key meters'.
export const SPAN = 2.5
export const KEYS = 128

// Where the core is full, either way, on the same scale.
export const FULL = 1

const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#',
  'B']

// A key meter's fraction as the key, or null for a silent voice.
export const keyOf = (fraction) =>
  fraction > 0 ? Math.round(fraction * KEYS) : null

// An offset meter's fraction as where the swing is centred.
export const offsetOf = (fraction) => (fraction - 0.5) * 2 * SPAN

// A swing meter's fraction as how far the flux swings either way.
export const swingOf = (fraction) => fraction * SPAN

// A key's name, C4 being middle C.
export const nameOf = (key) =>
  `${NAMES[key % 12]}${Math.floor(key / 12) - 1}`

// Each voice's stretches over the trail: where it sounded on one key,
// as points of { at, offset, swing }, `at` being the reading's place
// in the trail, oldest first. A new key, or silence, starts a new
// stretch.
export const stretchesOf = (keys, offsets, swings) =>
  keys.flatMap((trail, voice) => trail.reduce((runs, fraction, at) => {
    const key = keyOf(fraction)
    if (key === null) return [...runs, null]
    const last = runs[runs.length - 1]
    const point = {
      at,
      offset: offsetOf(offsets[voice][at] ?? 0.5),
      swing: swingOf(swings[voice][at] ?? 0)
    }
    return last && last.key === key
      ? [...runs.slice(0, -1), { ...last, points: [...last.points, point] }]
      : [...runs, { voice, key, points: [point] }]
  }, []).filter(Boolean))

// How far past full a point's swing reaches, either way: nought for a
// swing the core holds.
export const pastFull = ({ offset, swing }) =>
  Math.max(0, Math.abs(offset) + swing - FULL)

// What the picture says under the notes: how full the fullest core is,
// and how far off centre the newest note started; shorter where there
// is less room.
export const said = (full, newest) => {
  const core = `Fullest core ${Math.round(full * 100)}%`
  if (!newest) return core
  const off = newest.points[0].offset
  const swings = newest.points[0].swing > 0
    ? Math.abs(off) / newest.points[0].swing
    : 0
  if (swings < 0.05) return `${core}, ${nameOf(newest.key)} started centred`
  return `${core}, ${nameOf(newest.key)} started ` +
    `${swings.toFixed(1)} swings off centre`
}
export const saidShort = (full) => `${Math.round(full * 100)}% full`
