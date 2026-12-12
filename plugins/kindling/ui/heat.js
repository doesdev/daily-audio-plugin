// What Kindling's page works out to draw its keys: how a key and its
// heat are read from the meters, which stretches of the last few
// seconds each key sounded for, and what is said under them. The
// meters are written in src/lib.rs (`SHOWN_HEAT`, the key meters):
// change one and change the other.

// The heat meters' span: nought is cold and 1 a cathode at its
// working heat, as the heater at 100% brings it.
export const SHOWN_HEAT = 1.4
export const KEYS = 128

const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#',
  'B']

// A key meter's fraction as the key, or null for a silent voice.
export const keyOf = (fraction) =>
  fraction > 0 ? Math.round(fraction * KEYS) : null

// A heat meter's fraction, or the edge meter's, as a heat.
export const heatOf = (fraction) => fraction * SHOWN_HEAT

// A key's name, C4 being middle C.
export const nameOf = (key) =>
  `${NAMES[key % 12]}${Math.floor(key / 12) - 1}`

// Each voice's stretches over the trail: where it sounded on one key,
// as points of { at, heat }, `at` being the reading's place in the
// trail, oldest first. A new key, or silence, starts a new stretch.
export const stretchesOf = (keys, heats) =>
  keys.flatMap((trail, voice) => trail.reduce((runs, fraction, at) => {
    const key = keyOf(fraction)
    if (key === null) return [...runs, null]
    const last = runs[runs.length - 1]
    const point = { at, heat: heatOf(heats[voice][at] ?? 0) }
    return last && last.key === key
      ? [...runs.slice(0, -1), { ...last, points: [...last.points, point] }]
      : [...runs, { voice, key, points: [point] }]
  }, []).filter(Boolean))

// Whether a key's heat is rising, falling or steady between its last
// two readings.
const goingOf = (points) => {
  if (points.length < 2) return 'warming'
  const [a, b] = points.slice(-2).map((p) => p.heat)
  if (b > a + 1e-4) return 'warming'
  if (b < a - 1e-4) return 'cooling'
  return 'at its heat'
}

// What the picture says under the keys: the newest key, whether it is
// warming or cooling and how warm it is, and the heat its valve holds
// a note up at; shorter where there is less room.
export const said = (edge, newest) => {
  const holds = Number.isFinite(edge) && edge < SHOWN_HEAT
    ? `holds a note over ${Math.round(edge * 100)}%`
    : 'never holds a note'
  if (!newest) return `The valve ${holds}`
  const now = newest.points[newest.points.length - 1].heat
  return `${nameOf(newest.key)} ${goingOf(newest.points)}, ` +
    `${Math.round(now * 100)}% hot; the valve ${holds}`
}
export const saidShort = (edge) =>
  Number.isFinite(edge) && edge < SHOWN_HEAT
    ? `Holds over ${Math.round(edge * 100)}%`
    : 'Never holds'
