// The faucet, for the picture: the same sums as src/faucet.rs, step
// for step, so the drops drawn are the drops heard. A test on each
// side (ui/test.js, tests/sound.rs) holds the two to the same numbers:
// change one and change the other.

export const G = 9.8
export const K = 6.6
export const DAMPING = 1.0
export const REACH = 2.4
export const BREAK = 0.4
export const SPRING_BACK = 4.0
export const LEAST = 0.2
export const FLOW_STEADY = 1.25
export const FLOW_UNREST = 0.35
export const STEP = 0.001
export const SETTLE = 150

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// Less water, more unrest.
export const flow = (unrest) =>
  FLOW_STEADY + (FLOW_UNREST - FLOW_STEADY) * clamp(unrest, 0, 1)

export const primed = () => ({ x: REACH, v: 0.5, m: 1 })

// One step of the faucet `f` at a flow of `q`: the faucet after it and
// the mass that fell, or 0.
export const step = (f, q, dt = STEP) => {
  const a = G - (DAMPING * f.v + K * f.x + q * f.v) / f.m
  const v = f.v + a * dt
  const x = f.x + v * dt
  const m = f.m + q * dt
  if (x >= REACH && v > 0) {
    const fell = clamp(BREAK * m * v, 0, m - LEAST)
    return { f: { x: x - SPRING_BACK * fell, v, m: m - fell }, fell }
  }
  return { f: { x, v, m }, fell: 0 }
}

// The drops from faucet `from` at `unrest` until `n` have fallen: when
// each fell, in the model's time from `from`, and how much, and the
// faucet as the last one went.
export const run = (from, unrest, n) => {
  const q = flow(unrest)
  const most = n * 40 / STEP
  const out = []
  let f = from
  let t = 0
  // A loop, not a fold: a few hundred thousand steps a call.
  for (let i = 0; i < most && out.length < n; i++) {
    const next = step(f, q)
    f = next.f
    t += STEP
    if (next.fell > 0) out.push({ at: t, mass: next.fell })
  }
  return { drops: out, faucet: f }
}

const gapsOf = (drops) => drops.slice(1).map((d, i) => d.at - drops[i].at)

// The times between drops, from the SETTLE th on, as the sound has
// them from a key struck at this Unrest.
export const intervals = (unrest, n) => {
  const settle = run(primed(), unrest, SETTLE)
  return gapsOf([{ at: 0 }].concat(run(settle.faucet, unrest, n).drops))
}

// The pattern at one Unrest: its gaps and drops, each gap as a share
// of their mean, as the plugin plays them on the Rate.
export const pattern = (unrest, n) => {
  const settle = run(primed(), unrest, SETTLE)
  const { drops } = run(settle.faucet, unrest, n + 1)
  const gaps = gapsOf([{ at: 0 }].concat(drops))
  const mean = gaps.reduce((a, g) => a + g, 0) / gaps.length
  const masses = drops.map((d) => d.mass)
  const typical = masses.reduce((a, m) => a + m, 0) / masses.length
  return {
    gaps: gaps.map((g) => g / mean),
    sizes: masses.map((m) => m / typical)
  }
}

// How many drops the pattern takes to come round, to within 2%, or
// null when it does not in eight.
export const period = (gaps) => {
  const back = (p) => gaps.slice(0, 12)
    .every((g, k) => Math.abs(g / gaps[k + p] - 1) < 0.02)
  return [1, 2, 3, 4, 5, 6, 7, 8].find(back) ?? null
}

// The whole tree: at each of `columns` Unrests from none to all, the
// gaps a key struck there falls into, each as a share of their mean.
export const tree = (columns, n) =>
  Array.from({ length: columns }, (_, c) => {
    const unrest = c / (columns - 1)
    return { unrest, gaps: pattern(unrest, n).gaps }
  })

// ---- a sound for the drops

// How far into a sound slices are taken from, and where in it the one
// for a drop of `size` starts, both as shares of the whole, as the
// plugin has them (src/cast.rs).
export const reachOf = (shape) =>
  Math.min(0.8, Math.max(0, shape.findLastIndex((x) => x > 0.125)) /
    Math.max(1, shape.length))

export const placeOf = (size, reach) => reach * clamp((size - 0.4) / 1.4, 0, 1)
