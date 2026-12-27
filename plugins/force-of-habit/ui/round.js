// What Force of Habit's picture is worked out from, with nothing
// drawn: the round as the plugin's side sends it, one of the page's
// own to show before anything has been heard, and what is said of it.

export const COLUMNS = 96
export const FLOOR = -60
// How far from usual a hit may be and be the usual hit still, whole
// at the first and not at all at the second (kit/dsp/src/habit.rs).
export const STRANGE = [8, 13]

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

const smoothstep = ([from, to], x) => {
  const t = clamp((x - from) / (to - from), 0, 1)
  return t * t * (3 - 2 * t)
}

// The gain for a moment `off` dB from usual, as the plugin works it
// out (`gain_db` in kit/dsp/src/habit.rs; tests/sound.rs has the same
// numbers).
export const gainDb = (off, furthest, { tame, lift, range, newHits }) => {
  const far = Math.max(Math.abs(off), Math.abs(furthest))
  const same = 1 - smoothstep(STRANGE, far)
  const gain = off > 0
    ? -off * tame * (same + (1 - same) * newHits)
    : -off * lift * same
  return clamp(gain, -range, range) + 0
}

// The plugin's picture as the page draws it: each column's usual
// level (null if it is not known), its level now and what it was
// moved by, and how fresh it is: whether this time round has reached
// it yet, with the round `place` of the way gone.
export const columnsOf = (told, place) => told.columns.map(
  ([usual, now, moved], k) => ({
    usual, now, moved, reached: k <= Math.floor(place * COLUMNS)
  }))

// A bar of the page's own: an accent, ghosts and a hit between, with
// two of them not as usual and one where there usually is none.
const HITS = [
  [0, -8, 0], [2, -28, 5], [4, -11, 0], [7, -14, 0], [8, -9, -6],
  [10, -27, 0], [12, -11, 7], [15, -28, 0]
]
const STRANGER = [13.5, -60, 46]

const falling = (hits, at, level) => hits.reduce((loud, hit) => {
  const since = at - hit[0]
  return since < 0 ? loud : Math.max(loud, level(hit) - since * 9)
}, FLOOR)

export const modelled = (settings) =>
  Array.from({ length: COLUMNS }, (_, k) => {
    const at = k * 16 / COLUMNS
    const all = [...HITS, STRANGER]
    const usual = falling(HITS, at, ([, level]) => level)
    const now = falling(all, at, ([, level, off]) => level + off)
    const struck = all.filter((hit) => hit[0] <= at).at(-1)
    const off = now - usual
    return {
      usual,
      now,
      moved: Math.abs(off) < 0.5 ? 0 : gainDb(off, struck[2], settings),
      reached: true
    }
  })

const times = (n) => n === 1 ? 'once' : `${n} times`

// What it is doing, in words.
export const said = (told, kept) => {
  if (!told) return 'Nothing heard yet: a bar shown'
  if (told.stopped) return 'The song is stopped'
  if (told.waiting) return 'Kept for another Round: waiting'
  if (!told.rounds) return 'Listening: the first time round'
  if (kept) return 'Kept: learning no more'
  return `What is usual, heard ${times(told.rounds)}`
}

// How early or late a hit is told to be: under this it is as usual,
// in ms, which is about what is heard as a slip in a steady part.
export const SLIP = 3

// The hits of the round that have been before, each with where it
// usually is and how late it came, in ms, under nought for early; and
// whether that was this time round, with the round `place` of the way
// gone.
export const hitsOf = (told, place) => (told?.hits ?? [])
  .filter(([, late]) => late !== null)
  .map(([at, late]) => ({ at, late, reached: at <= place }))
  .sort((a, b) => a.at - b.at)

// The last hit there was, in words, where it slipped.
export const slipSaid = (hits) => {
  const last = hits.filter(({ reached }) => reached).at(-1)
  if (!last || Math.abs(last.late) < SLIP) return null
  return `${Math.round(Math.abs(last.late))} ms ${last.late < 0
    ? 'early'
    : 'late'}`
}

// How much is being done now, in words; nothing under a tenth of a dB.
export const movedSaid = (db, slip = null) => [
  Math.abs(db) < 0.1
    ? slip === null && 'As usual'
    : `${db < 0 ? 'Down' : 'Up'} ${Math.abs(db).toFixed(1)} dB`,
  slip
].filter(Boolean).join(', ')
