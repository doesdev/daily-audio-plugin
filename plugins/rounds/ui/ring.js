// The methods as src/ring.rs works them out, for the picture: which
// places swap at each change and the rows they make. A test on each
// side holds the two to the same rows.

export const LEAST_BELLS = 4
export const MOST_BELLS = 8
export const LONGEST_COURSE = 2 * MOST_BELLS * (MOST_BELLS - 1)
export const HUNT = 0
export const BOB = 1
export const HELD = 2

// How many changes before the method comes back round.
export const course = (method, bells) =>
  method === HUNT
    ? 2 * bells
    : method === BOB ? 2 * bells * (bells - 1) : 1

// Where the swaps of change `j` begin, or null for none.
export const change = (method, bells, j) => {
  if (method === HUNT) return j % 2
  if (method !== BOB) return null
  const lead = 2 * bells
  const k = j % lead
  return k === lead - 1 ? 2 : k % 2
}

// The place whose sound comes to `place` at a change from `from`.
export const cameFrom = (from, bells, place) => {
  if (from === null || place < from) return place
  if ((place - from) % 2 === 1) return place - 1
  return place + 1 < bells ? place + 1 : place
}

const clampBells = (bells) =>
  Math.min(MOST_BELLS, Math.max(LEAST_BELLS, Math.round(bells)))

// Row `r` of the course: which of the places as played sounds at each
// place now.
export const row = (method, rung, r) => {
  const bells = clampBells(rung)
  const changes = r % course(method, bells)
  const start = Array.from({ length: bells }, (_, k) => k)
  return Array.from({ length: changes }).reduce((now, _, j) => {
    const from = change(method, bells, j)
    return now.map((_, place) => now[cameFrom(from, bells, place)])
  }, start)
}

// Where each of the places as played stands in a row.
export const placesOf = (rowNow) =>
  rowNow.reduce((at, bell, place) => {
    at[bell] = place
    return at
  }, [])

// The rows to draw when `fits` columns fit: the whole course if it
// can, or else a window with the row now a third of the way in.
export const shown = (length, now, fits) => {
  const count = Math.max(2, Math.min(length + 1, fits))
  const first = length + 1 <= fits ? 0 : now - Math.floor(count / 3)
  return Array.from({ length: count }, (_, k) => first + k)
}

const ordinal = (n) => {
  const tens = n % 100
  const end = tens > 10 && tens < 14
    ? 'th'
    : ['th', 'st', 'nd', 'rd'][n % 10] ?? 'th'
  return `${n}${end}`
}

// In words: where in the course the ringing is.
export const said = (method, bells, now) => {
  const length = course(method, bells)
  if (length === 1) return 'Held: each time round as it was played'
  const left = (length - now) % length
  const where = now === 0
    ? 'In rounds, the order as played'
    : `The ${ordinal(now)} change of ${length}`
  return left === 0 ? where : `${where}, back in rounds in ${left}`
}
