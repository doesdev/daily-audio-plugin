// What Wound Bells' page works out to draw its notes: how a key and a
// bend are read from the meters, how far up the glass a bend stands,
// and which stretches of the last few seconds each note rang for.
// The meters are written in src/lib.rs (`BEND_SPAN`, `KEYS`): change
// one and change the other.

// The bend meters' span either way, in cents, and the key meters'.
export const BEND_SPAN = 1200
export const KEYS = 128

// How far the glass reaches, flat and sharp, in cents.
export const FLATTEST = -100
export const SHARPEST = 1200

const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#',
  'B']

// A key meter's fraction as the key, or null for a silent voice.
export const keyOf = (fraction) =>
  fraction > 0 ? Math.round(fraction * KEYS) : null

// A bend meter's fraction as cents off the key.
export const bendOf = (fraction) => (fraction - 0.5) * 2 * BEND_SPAN

// A key's name, C4 being middle C.
export const nameOf = (key) =>
  `${NAMES[key % 12]}${Math.floor(key / 12) - 1}`

// How far up the glass a bend stands, 0 at the flattest and 1 at the
// sharpest: by the root of the cents either side of the key, so a few
// cents can be seen and an octave still fits.
const rooted = (cents) => Math.sign(cents) * Math.sqrt(Math.abs(cents))
export const heightOf = (cents) => {
  const [low, high] = [rooted(FLATTEST), rooted(SHARPEST)]
  const at = rooted(Math.max(FLATTEST, Math.min(SHARPEST, cents)))
  return (at - low) / (high - low)
}

// Each voice's stretches over the trail: where it rang on one key, as
// points of { at, cents, ring }, `at` being the reading's place in the
// trail, oldest first. A new key, or silence, starts a new stretch.
export const stretchesOf = (keys, bends, rings) =>
  keys.flatMap((trail, voice) => trail.reduce((runs, fraction, at) => {
    const key = keyOf(fraction)
    const ring = rings[voice][at] ?? 0
    if (key === null || ring <= 0) return [...runs, null]
    const last = runs[runs.length - 1]
    const point = { at, cents: bendOf(bends[voice][at] ?? 0.5), ring }
    return last && last.key === key
      ? [...runs.slice(0, -1), { ...last, points: [...last.points, point] }]
      : [...runs, { voice, key, points: [point] }]
  }, []).filter(Boolean))

// What the picture says under the notes: how full the core is and
// which note it has bent furthest, and shorter where there is less
// room.
export const said = (full, furthest) => {
  const core = `Core ${Math.round(full * 100)}% full`
  if (!furthest || Math.abs(furthest.cents) < 1) return core
  const cents = Math.round(furthest.cents)
  const sign = cents > 0 ? '+' : ''
  return `${core}, ${nameOf(furthest.key)} ${sign}${cents} cents`
}
export const saidShort = (full) => `${Math.round(full * 100)}% full`
