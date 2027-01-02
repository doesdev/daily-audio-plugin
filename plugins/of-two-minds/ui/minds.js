// The two crowds' rule, as `src/minds.rs` has it, so the page can say
// where they go from where the plugin says they are. `ui/test.js` and
// the plugin's own tests hold the two to the same numbers.

const TAU = Math.PI * 2
const LEFT_STARTS = 0.6180339887
const RIGHT_STARTS = 0.7548776662
const LEFT_BUNCH = 0.3
const RIGHT_UNEVEN = 0.15
const WEIGHT = 8

export const MOST_A_SIDE = 6

const spread = (voice, by) => ((voice + 1) * by) % 1

const wrap = (x) => ((x + Math.PI) % TAU + TAU) % TAU - Math.PI

// Where a phase stands as a share of a turn, -0.5 to 0.5.
export const place = (phase) => ((phase / TAU + 0.5) % 1 + 1) % 1 - 0.5

const middle = (side) => {
  const n = side.length
  return side.reduce(([c, s], x) => [c + Math.cos(x) / n, s + Math.sin(x) / n],
    [0, 0])
}

const centre = (at) => {
  const weighed = at.map((side) => {
    const [c, s] = middle(side)
    const w = Math.hypot(c, s) ** WEIGHT
    return [c * w, s * w]
  })
  const c = weighed[0][0] + weighed[1][0]
  const s = weighed[0][1] + weighed[1][1]
  if (Math.hypot(c, s) < 1e-6) return at
  const by = Math.atan2(s, c)
  return at.map((side) => side.map((x) => wrap(x - by)))
}

// Both crowds as they begin: phases in radians, a list a side.
export const start = (voices) => {
  const n = Math.min(Math.max(Math.round(voices), 1), MOST_A_SIDE)
  const each = [...Array(n).keys()]
  return centre([
    each.map((v) => TAU * LEFT_BUNCH * (spread(v, LEFT_STARTS) - 0.5)),
    each.map((v) =>
      TAU * (v / n + RIGHT_UNEVEN * (spread(v, RIGHT_STARTS) - 0.5)))
  ])
}

// One beat on, by the rule { pull, across, lag } (shares and degrees).
export const step = (at, { pull, across, lag }) => {
  const own = 1 / (1 + across)
  const other = across / (1 + across)
  const by = lag * Math.PI / 180
  const middles = at.map(middle)
  const moved = at.map((side, k) => {
    const [mc, ms] = middles[k]
    const [oc, os] = middles[1 - k]
    const c = own * mc + other * oc
    const s = own * ms + other * os
    return side.map((x) =>
      x + pull * (s * Math.cos(x + by) - c * Math.sin(x + by)))
  })
  return centre(moved)
}

// How far each crowd is in step, 0 to 1.
export const agreed = (at) => at.map((side) => Math.hypot(...middle(side)))

// How agreed each will be for the next `beats`, from `at`.
export const ahead = (at, rule, beats) => {
  const out = []
  let now = at
  for (let k = 0; k < beats; k++) {
    now = step(now, rule)
    out.push(agreed(now))
  }
  return out
}

// What the plugin's meters say: where each voice claps, from a half
// early (0) to a half late (1), made phases again.
export const fromPlaces = (places, voices) =>
  [0, 1].map((side) => places
    .slice(side * MOST_A_SIDE, side * MOST_A_SIDE + voices)
    .map((p) => (p - 0.5) * TAU))

// In words, which of them agrees.
export const said = ([left, right]) => {
  const held = (a) => a > 0.95
  if (held(left) && held(right)) return 'Both sides clap as one'
  if (held(left)) return 'The left claps as one; the right is of many minds'
  if (held(right)) return 'The right claps as one; the left is of many minds'
  return 'Neither side agrees'
}
