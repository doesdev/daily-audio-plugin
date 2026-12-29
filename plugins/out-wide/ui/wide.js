// What Out Wide's picture is worked out from, with nothing drawn: the
// round as the plugin's side sends it, one of the page's own to show
// before anything has been heard, and what is said of it. The sums the
// sound does too are held to it by tests/sound.rs, with the same
// numbers as ui/test.js.

export const COLUMNS = 96
export const FLOOR = -60
// How far past Margin a moment goes before it is put the whole way to
// Strays, in dB.
export const SPREAD = 6

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// How much of the way from Usual to Strays a moment `stray` dB over
// its habit is put, 0 to 1.
export const strayShare = (stray, margin) => {
  const t = clamp((stray - margin) / SPREAD, 0, 1)
  return t * t * (3 - 2 * t)
}

// How wide a moment `stray` dB over its habit is put, 0 to 1, for
// Usual and Strays in percent.
export const widthFor = (usual, strays, stray, margin) =>
  clamp((usual + (strays - usual) * strayShare(stray, margin)) / 100, 0, 1)

// How much of the way back to Usual the width has come `ms` after a
// stray, for a Close of `close` ms.
export const closedBy = (ms, close) =>
  1 - Math.exp(-3 * ms / Math.max(close, 1))

// The plugin's picture as the page draws it: each column's usual level
// (null if it is not known), its level this time, how wide it was put,
// and whether this time round has reached it yet, with the round
// `place` of the way gone.
export const columnsOf = (told, place) => told.columns.map(
  ([usual, now, wide], k) => ({
    usual, now, wide, reached: k <= Math.floor(place * COLUMNS)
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

// That bar, each column put as wide as these settings would put it,
// closing over Close from one column to the next of a bar of `ms`.
export const modelled = ({ usual, strays, margin, close, ms = 2000 }) => {
  const step = ms / COLUMNS
  const back = closedBy(step, close)
  const levels = Array.from({ length: COLUMNS }, (_, k) => {
    const at = k * 16 / COLUMNS
    const was = falling(HITS, at)
    const odd = STRAYS.map(([when, level, off]) => [when, level + off])
    const now = Math.max(was, falling(odd, at))
    return { usual: was, now, over: Math.max(0, now - was) }
  })
  return levels.reduce((cells, cell) => {
    const wanted = widthFor(usual, strays, cell.over, margin)
    const last = cells.at(-1)?.wide ?? usual / 100
    const wide = wanted >= last ? wanted : last + (wanted - last) * back
    return [...cells, { ...cell, wide, reached: true }]
  }, [])
}

const times = (n) => n === 1 ? 'once' : `${n} times`

// What it is doing, in words.
export const said = (told) => {
  if (!told) return 'Nothing heard yet: a bar shown'
  if (told.stopped) return 'The song is stopped'
  if (!told.rounds) return 'Listening: the first time round'
  return `What is usual, heard ${times(told.rounds)}`
}

// How wide it is now, in words.
export const wideSaid = (width, usual) => width <= usual / 100 + 0.02
  ? `As usual, ${Math.round(width * 100)}% wide`
  : `Opened to ${Math.round(width * 100)}%`
