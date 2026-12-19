// What Well Timed's page works out to draw the beating: where two keys
// meet, how often equal temperament would have had them beat, how
// loud a swell is at each moment, and what a row says. The meters and
// the list of ratios are the sound's (`src/lib.rs`, `src/tuning.rs`):
// change one and change the other.

export const MOST = { key: 127, tempo: 999, count: 256, cents: 50 }
export const ROWS = 6

const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#',
  'B']
const RATIOS = [[1, 1], [16, 15], [9, 8], [6, 5], [5, 4], [4, 3], [7, 5],
  [3, 2], [8, 5], [5, 3], [9, 5], [15, 8]]
const VALUES = new Map([[1, '1/1'], [2, '1/2'], [4, '1/4'], [6, '1/4T'],
  [8, '1/8'], [12, '1/8T'], [16, '1/16'], [24, '1/16T'],
  [32, '1/32']])

// A key's name, C4 being middle C.
export const nameOf = (key) =>
  `${NAMES[key % 12]}${Math.floor(key / 12) - 1}`

export const hzOf = (key) => 440 * 2 ** ((key - 69) / 12)

// Which overtone of the lower key lies beside which of the upper. A
// key and its own second string meet at every one, so at the first.
export const meetingOf = (semis) => {
  const [over, under] = RATIOS[semis % 12]
  return Array.from({ length: Math.floor(semis / 12) }).reduce(([p, q]) =>
    q % 2 ? [p * 2, q] : [p, q / 2], [over, under])
}

// How often the two would swell in four beats if they were left where
// they were played, under nought where the upper is flat of pure.
export const temperedCount = (key, low, tempo) => {
  const [p, q] = meetingOf(key - low)
  return (q * hzOf(key) - p * hzOf(low)) / (tempo / 240)
}

// How loud a swell is, 0 to 1, `at` of the way through four beats:
// what two tones as loud as each other come to.
export const swell = (count, at, late = 0) =>
  Math.abs(Math.cos(Math.PI * (Math.abs(count) * at - late)))

// The rows the meters tell of, lowest first.
export const rowsOf = (read) =>
  Array.from({ length: ROWS }, (_, i) => ({
    key: Math.round(read(`key${i + 1}`) * MOST.key),
    low: Math.round(read(`low${i + 1}`) * MOST.key),
    count: Math.round(read(`count${i + 1}`) * MOST.count),
    moved: (read(`moved${i + 1}`) - 0.5) * 2 * MOST.cents
  })).filter(({ key }) => key > 0)

// How often, as a note value where it is one.
export const oftenOf = (count) =>
  VALUES.get(count) ?? `${count} in 4 beats`

export const movedOf = (cents) => {
  const tenths = Math.round(cents * 10) / 10
  return `${tenths > 0 ? '+' : ''}${tenths.toFixed(1)} ct`
}

export const said = (rows) => {
  if (!rows.length) return 'Hold two keys or more'
  if (rows.length === 1 && !rows[0].count) {
    return `${nameOf(rows[0].key)} alone has nothing to beat against`
  }
  const most = rows.filter(({ key, low }) => key !== low)
    .reduce((far, { moved }) => Math.max(far, Math.abs(moved)), 0)
  return most > 0
    ? `No note moved more than ${most.toFixed(1)} cents`
    : `${nameOf(rows[0].key)} against its own second string`
}
