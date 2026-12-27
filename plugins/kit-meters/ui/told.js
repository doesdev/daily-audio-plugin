// What Kit Meters' picture says of its readings, in words.

// A meter's share back as the reading it was sent for; nought is
// nothing at all.
export const reading = (share, from, to) =>
  share <= 0 ? null : from + share * (to - from)

export const said = (value, unit, places = 1) =>
  value === null ? 'Nothing yet' : `${value.toFixed(places)} ${unit}`

// The highest a reading has been since the count began. Of none there
// is nothing to say: the reading beside it says so already.
export const highestSaid = (value) =>
  value === null ? '' : `highest ${value.toFixed(1)}`

// How far off the target a reading is, in words.
export const against = (value, target) => {
  if (value === null) return ''
  const off = value - target
  if (Math.abs(off) < 0.5) return 'on target'
  return `${Math.abs(off).toFixed(1)} ${off > 0 ? 'over' : 'under'}`
}

// How the loudness went, as the page has it: which count it is of, how
// many tenths of a second each stretch is, how many seconds in all,
// and how often each loudness was heard. `said` is what the plugin's
// side answered `have` with.
export const NOTHING = {
  count: 0, each: 0, seconds: 0, stretches: [], spread: []
}

export const taken = (went, said) => {
  const { from, stretches, ...rest } = said
  return { ...rest, stretches: [...went.stretches.slice(0, from), ...stretches] }
}

export const have = ({ count, each, stretches }) =>
  [count, each, stretches.length]

// Seconds as a clock says them.
export const clocked = (seconds) => {
  const all = Math.floor(seconds)
  const two = (n) => `${n}`.padStart(2, '0')
  const [hours, rest] = [Math.floor(all / 3600), Math.floor(all / 60) % 60]
  return hours
    ? `${hours}:${two(rest)}:${two(all % 60)}`
    : `${rest}:${two(all % 60)}`
}

// What there was a share of the way along the whole of it, in words.
export const wentAt = (went, share) => {
  const { each, seconds, stretches } = went
  const at = Math.max(0, Math.min(1, share)) * seconds
  const stretch = stretches[Math.min(stretches.length - 1,
    Math.floor(at * 10 / each))]
  if (!stretch) return ''
  const high = stretch[1]
  return high === null
    ? `${clocked(at)}, silence`
    : `${clocked(at)}, short term ${high.toFixed(1)}`
}

// The loudness units heard at all from `from` up to `to`, each with
// its share of the one heard most.
export const spreadIn = ({ spread }, from, to) => {
  const seen = spread
    .map((count, i) => ({ lufs: i - 70, count }))
    .filter(({ lufs }) => lufs >= from && lufs < to)
  const most = Math.max(1, ...seen.map(({ count }) => count))
  return seen.filter(({ count }) => count)
    .map(({ lufs, count }) => ({ lufs, share: count / most }))
}
