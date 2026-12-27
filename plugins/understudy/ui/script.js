// What Understudy's picture is worked out from, with nothing drawn:
// the round as the plugin's side sends it, one of the page's own to
// show before anything has been heard, and what is said of it. The
// sum the sound does too is held to it by tests/sound.rs, with the
// same numbers as ui/test.js.

export const COLUMNS = 96
export const FLOOR = -60
// How far past Missing a moment falls before the whole of the stand-in
// plays (src/take.rs).
export const SPREAD = 3

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// How much of the stand-in plays for a moment `under` dB under what
// is usual at its place, 0 to 1.
export const standShare = (under, missing) => {
  const t = clamp((under - missing) / SPREAD, 0, 1)
  return t * t * (3 - 2 * t)
}

// The plugin's picture as the page draws it: each column's usual
// level (null if it is not known), its level this time, how loud the
// stand-in played there (null if it did not), and whether this time
// round has reached it yet, with the round `place` of the way gone.
export const columnsOf = (told, place) => told.columns.map(
  ([usual, now, stood], k) => ({
    usual, now, stood, reached: k <= Math.floor(place * COLUMNS)
  }))

// A bar of the page's own, as if heard four times: an accent, ghosts
// and hits between, and the backbeat on four left out this time and
// stood in for.
const HITS = [
  [0, -8], [2, -28], [4, -14], [7, -20], [8, -10], [10, -27],
  [12, -14], [15, -28]
]
const LEFT_OUT = 12

const falling = (hits, at) => hits.reduce((loud, [when, level]) => {
  const since = at - when
  return since < 0 ? loud : Math.max(loud, level - since * 9)
}, FLOOR)

export const modelled = () => {
  const played = HITS.filter(([when]) => when !== LEFT_OUT)
  const gone = HITS.filter(([when]) => when === LEFT_OUT)
  return Array.from({ length: COLUMNS }, (_, k) => {
    const at = k * 16 / COLUMNS
    const usual = falling(HITS, at)
    const now = falling(played, at)
    const missing = falling(gone, at)
    const stood = at >= LEFT_OUT && missing > now + 3 ? missing : null
    return { usual, now, stood, reached: true }
  })
}

// The runs of columns stood in for: where each begins and ends, and
// how loud it played at its loudest.
export const standsOf = (cells) => cells.reduce((runs, { stood }, k) => {
  if (stood === null) return runs
  const last = runs.at(-1)
  if (last && last.until === k - 1) {
    return [...runs.slice(0, -1), {
      from: last.from, until: k, level: Math.max(last.level, stood)
    }]
  }
  return [...runs, { from: k, until: k, level: stood }]
}, [])

const times = (n) => n === 1 ? 'once' : `${n} times`

// What it is doing, in words.
export const said = (told) => {
  if (!told) return 'Nothing heard yet: a bar shown'
  if (told.stopped) return 'The song is stopped'
  if (!told.rounds) return 'Listening: the first time round'
  return `What is usual, heard ${times(told.rounds)}`
}

// What is played now, in words.
export const standingSaid = (share) => share < 0.05
  ? 'Playing as it was'
  : 'Standing in'

// What is said of how many were stood in for this time round.
export const standsSaid = (runs) => runs.length
  ? `Stood in ${times(runs.length)} this time round`
  : 'Nothing left out this time round'
