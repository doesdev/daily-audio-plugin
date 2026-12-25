// What Off Script's picture is worked out from, with nothing drawn:
// the round as the plugin's side sends it, one of the page's own to
// show before anything has been heard, where the echoes of what was
// sent land, and what is said of it. The sums the sound does too are
// held to it by tests/sound.rs, with the same numbers as ui/test.js.

export const COLUMNS = 96
export const FLOOR = -60
// What each choice of Time is, in quarter notes (src/echo.rs).
export const NOTES = [0.25, 1 / 3, 0.5, 0.75, 1, 1.5, 2]
// How far past Margin a moment goes before the whole of it is sent.
export const SPREAD = 6
// The longest an echo can be, in seconds.
export const LONGEST = 3

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// How much of a moment `stray` dB over its habit is sent, 0 to 1.
export const sentShare = (stray, margin) => {
  const t = clamp((stray - margin) / SPREAD, 0, 1)
  return t * t * (3 - 2 * t)
}

// How loud the `n`th echo is against what was sent, in dB.
export const repeatDb = (feedback, n) =>
  20 * Math.log10(Math.max(feedback / 100, 1e-6)) * (n - 1)

// How long the echo is for a choice of Time, in samples.
export const echoSamples = (choice, tempo, rate) => {
  const note = NOTES[clamp(choice, 0, NOTES.length - 1)]
  const bpm = clamp(tempo, 10, 1000)
  return Math.min(note * 60 / bpm * rate, LONGEST * rate)
}

// The plugin's picture as the page draws it: each column's usual
// level (null if it is not known), its level this time, how far over
// its habit it went, and whether this time round has reached it yet,
// with the round `place` of the way gone.
export const columnsOf = (told, place) => told.columns.map(
  ([usual, now, over], k) => ({
    usual, now, over, reached: k <= Math.floor(place * COLUMNS)
  }))

// A bar of the page's own, as if heard four times: an accent, ghosts
// and hits between, one hit harder than usual, and a fill where there
// usually is none.
const HITS = [
  [0, -8], [2, -28], [4, -14], [7, -20], [8, -10], [10, -27],
  [12, -14], [15, -28]
]
const STRAYS = [[8, -10, 9], [13.5, -60, 46]]

const falling = (hits, at) => hits.reduce((loud, [when, level]) => {
  const since = at - when
  return since < 0 ? loud : Math.max(loud, level - since * 9)
}, FLOOR)

export const modelled = () =>
  Array.from({ length: COLUMNS }, (_, k) => {
    const at = k * 16 / COLUMNS
    const usual = falling(HITS, at)
    const strays = STRAYS.map(([when, level, off]) => [when, level + off])
    const now = Math.max(usual, falling(strays, at))
    return { usual, now, over: Math.max(0, now - usual), reached: true }
  })

// Where each run of what was sent is echoed: its loudest column, and
// each echo's column (round the round) and level, while it is over
// the floor. `columns` is how far one echo goes, in columns.
export const echoesOf = (cells, { margin, feedback, columns, most = 8 }) =>
  cells.reduce((runs, cell, k) => {
    const share = sentShare(cell.over, margin)
    if (share < 0.05) return runs
    const level = cell.now + 20 * Math.log10(share)
    const last = runs.at(-1)
    if (last && last.until === k - 1) {
      last.until = k
      if (level > last.level) Object.assign(last, { at: k, level })
      return runs
    }
    return [...runs, { at: k, until: k, level }]
  }, []).map(({ at, level }) => ({
    at,
    level,
    echoes: Array.from({ length: most }, (_, n) => ({
      at: (at + (n + 1) * columns) % COLUMNS,
      level: level + repeatDb(feedback, n + 1)
    })).filter((echo) => echo.level > FLOOR)
  }))

// How many columns one echo goes, for a choice of Time in a round of
// `beats` quarter notes.
export const echoColumns = (time, beats) =>
  NOTES[clamp(time, 0, NOTES.length - 1)] / Math.max(beats, 0.25) * COLUMNS

const times = (n) => n === 1 ? 'once' : `${n} times`

// What it is doing, in words.
export const said = (told) => {
  if (!told) return 'Nothing heard yet: a bar shown'
  if (told.stopped) return 'The song is stopped'
  if (!told.rounds) return 'Listening: the first time round'
  return `What is usual, heard ${times(told.rounds)}`
}

// What is being sent now, in words.
export const sentSaid = (share) => share < 0.05
  ? 'Passing dry'
  : `Sending ${Math.round(share * 100)}%`
