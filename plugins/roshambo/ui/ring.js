// What Roshambo's page works out to draw the game: who each hand of the
// ring is, where the hands stand, where the point they pull between
// them is, and what is said of it. The meters are written in
// src/lib.rs (`REST_HAND`, `show`): change one and change the other.

// What a hand meter at its most is: a hand that plays silence. Under
// it, a hand is the key it was struck on.
export const REST = 129

const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#',
  'B']

// A hand meter's fraction as a key or a rest, or null for nobody.
export const handOf = (fraction) =>
  fraction > 0 ? Math.round(fraction * REST) : null

// A hand's name, C4 being middle C.
export const nameOf = (hand) => hand === REST
  ? 'rest'
  : `${NAMES[hand % 12]}${Math.floor(hand / 12) - 1}`

// The hands of one reading, in the order they beat each other, from
// the trails of the hand meters and of how each stood.
export const handsAt = (hands, stands, at) => {
  const there = hands.map((trail) => handOf(trail[at] ?? 0))
  const end = there.indexOf(null)
  return there.slice(0, end < 0 ? there.length : end)
    .map((hand, i) => ({ hand, stands: stands[i][at] ?? 0 }))
}

// Where `n` hands stand, on a circle of one: round to the right from
// the top, two of them side by side and one in the middle.
export const placesOf = (n) => {
  if (n === 1) return [{ x: 0, y: 0 }]
  const from = n === 2 ? Math.PI : -Math.PI / 2
  return Array.from({ length: n }, (_, i) => {
    const angle = from + i * 2 * Math.PI / n
    return { x: Math.cos(angle), y: Math.sin(angle) }
  })
}

// The point the hands pull between them, each by how it stands: at a
// hand that leads alone, in the middle when all stand level.
export const middleOf = (hands) => {
  const all = hands.reduce((sum, { stands }) => sum + stands, 0)
  if (!(all > 1e-6)) return null
  const places = placesOf(hands.length)
  return hands.reduce(({ x, y }, { stands }, i) => ({
    x: x + places[i].x * stands / all,
    y: y + places[i].y * stands / all
  }), { x: 0, y: 0 })
}

// The paths the point took over the trail, as points of { at, x, y },
// oldest first. A hand joining or leaving moves every place, so the
// path ends there and another begins.
export const pathsOf = (hands, stands) => {
  const length = Math.max(0, ...hands.map((trail) => trail.length))
  const readings = Array.from({ length }, (_, at) => handsAt(hands, stands, at))
  return readings.reduce((runs, there, at) => {
    const point = middleOf(there)
    const who = there.map(({ hand }) => hand).join()
    const last = runs[runs.length - 1]
    if (!point) return last && !last.who ? runs : [...runs, { who: '' }]
    const here = { at, ...point }
    return last && last.who === who
      ? [...runs.slice(0, -1), { who, points: [...last.points, here] }]
      : [...runs, { who, points: [here] }]
  }, []).filter(({ who }) => who).map(({ points }) => points)
}

// How one hand stood at each reading of the trail, nought where it was
// not in the ring. Rests share a name, so which of them is told by
// `nth`, counted from nought.
export const standingOf = (hands, stands, hand, nth = 0) => {
  const length = Math.max(0, ...hands.map((trail) => trail.length))
  return Array.from({ length }, (_, at) =>
    handsAt(hands, stands, at)
      .filter((h) => h.hand === hand)[nth]?.stands ?? 0)
}

// Who leads. The next in the ring is the only one who can overthrow
// them, though one struck softly enough never does.
export const leaderOf = (hands) => hands.reduce((most, { stands }, i) =>
  stands > hands[most].stands ? i : most, 0)

const calls = (hand) => hand === REST ? 'a rest' : nameOf(hand)
const begun = (text) => text[0].toUpperCase() + text.slice(1)

export const said = (hands) => {
  if (!hands.length) return 'Hold three keys or more'
  if (hands.length === 1) {
    return `${nameOf(hands[0].hand)} alone, with nobody to lose to`
  }
  const lead = leaderOf(hands)
  const next = hands[(lead + 1) % hands.length]
  return `${begun(calls(hands[lead].hand))} leads, ` +
    `${calls(next.hand)} is next`
}
