// What Slide Rule's page works out to draw its picture: the circuit as
// its two slides wire it, and what a core makes of a swing. The parts
// are the plugin's (src/values.rs) and the metals the kit's
// (kit/dsp/src/metal.rs). A test holds these to the sound's own
// figures: change one and change the other.

export const LIFTS = 12
export const CUTS = 16
export const NOTCH = 2
export const FROM = 20
export const TO = 20000
export const LOW_HZ = [40, 100]
export const HIGH_HZ = [3000, 5000, 10000, 15000]

const LINE = 600
const SIDE = 560
const HIGH_CUT = [910, 1000, 1500, 1800, 3000, 4300, 9100]
const LOW_CUT = [1000, 1000, 1500, 1800, 3000, 4300, 9100]
const DOWN_CUT = [39, 27, 20, 15, 13, 10, 10, 15]
const HIGH_OVER = [160, 240, 390, 680, 1300, 4300]
const HIGH_DOWN = [75, 75, 120, 200, 430, 1300]
const LOW_OVER = [680, 560, 390, 330, 270, 220]
const LOW_DOWN = [56, 91, 150, 300, 910]
const LOW_LIFT = {
  coil: [[1.3, 233], [0.525, 130]],
  cap: [3.6e-6, 1.5e-6]
}
const LOW_DROP = { coil: [0.0288, 5.37], cap: 0.089e-6 }
const HIGH_DROP = { coil: [0.2763, 51.7], cap: 0.83e-6 }
const HIGH_TOP = {
  coil: [[0.0321, 6.61], [0.0208, 5.05], [0.0101, 3.5], [0.0061, 2.75]],
  cap: [0.088e-6, 0.056e-6, 0.026e-6, 0.017e-6]
}
const HIGH_FOOT = {
  coil: [[0.0281, 6.6], [0.0186, 4.93], [0.0091, 3.39], [0.0057, 2.71]],
  cap: [0.087e-6, 0.055e-6, 0.025e-6, 0.017e-6]
}
// What each henry has beside it, on dust, nickel and steel.
const BESIDE = [2.4e7, 5.4e5, 9.2e5]

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))
const sum = (all) => all.reduce((a, b) => a + b, 0)
const upto = (all, to) => {
  const whole = Math.min(Math.floor(Math.max(0, to)), all.length)
  const part = whole < all.length ? all[whole] * (to - whole) : 0
  return sum(all.slice(0, whole)) + part
}
const opens = (all, to) => (to > all.length
  ? sum(all) / Math.max(0, 1 - (to - all.length))
  : upto(all, to))

// Everything joined up as the slides stand: from one point to another,
// a resistor `r`, a coil `[henries, ohms]` in series with it or a
// capacitor `c`. Ground is 0, the way in 1, the way out 2. `hard` is
// how hard each coil's core is to magnetise, one where it is empty:
// the low slide's, the high one's and that one's answer.
export const wiresOf = (slides, hard = [1, 1, 1]) => {
  const low = clamp(slides.low, -CUTS, LIFTS) / NOTCH
  const high = clamp(slides.high, -CUTS, LIFTS) / NOTCH
  const { lowAt = 0, highAt = 0, core = 0 } = slides
  let last = 3
  const point = () => ++last
  const wires = [
    { from: 1, to: 0, r: LINE }, { from: 2, to: 0, r: LINE },
    { from: 1, to: 3, r: SIDE }, { from: 3, to: 2, r: SIDE }
  ]
  const join = (from, to, part) => {
    if (from === to || part.r === Infinity) return
    wires.push({ from, to, ...part })
  }
  const wound = ([henries, ohms], full, r = 0) =>
    ({ l: henries / full, r: ohms + r, beside: BESIDE[core] * henries })

  let over = 1
  if (high < 0) {
    const to = point()
    join(over, to, wound(HIGH_DROP.coil, hard[1]))
    join(over, to, { r: opens(HIGH_CUT, -high) })
    over = to
  }
  if (low < 0) {
    const to = point()
    join(over, to, { c: LOW_DROP.cap })
    join(over, to, { r: opens(LOW_CUT, -low) })
    over = to
  }
  const all = sum(LOW_OVER)
  if (low > 0) {
    const across = upto(LOW_OVER, low)
    const tap = across < all ? point() : 2
    join(2, tap, { r: all - across })
    join(tap, over, { r: across })
    join(tap, over, wound(LOW_LIFT.coil[lowAt], hard[0]))
  } else {
    join(2, over, { r: all })
  }
  let down = 3
  if (high > 0) {
    const more = high < 1 ? sum(HIGH_OVER) / high : upto(HIGH_OVER, 7 - high)
    const between = point()
    join(2, between, wound(HIGH_TOP.coil[highAt], hard[1], more))
    join(between, over, { c: HIGH_TOP.cap[highAt] })
    down = point()
    join(3, down, { r: upto(HIGH_DOWN, high) })
    join(3, down, wound(HIGH_FOOT.coil[highAt], hard[2]))
    join(3, down, { c: HIGH_FOOT.cap[highAt] })
  }
  const foot = low > 0 ? point() : 0
  const whole = sum(DOWN_CUT)
  const cuts = [upto(DOWN_CUT, -low), upto(DOWN_CUT, -high)]
  const taps = [...new Set([...cuts, whole])].filter((at) => at > 0)
    .sort((a, b) => a - b)
  const ends = [down, down]
  taps.reduce(([at, from], next) => {
    const to = next < whole ? point() : foot
    join(from, to, { r: next - at })
    cuts.forEach((cut, n) => { if (cut === next) ends[n] = to })
    return [next, to]
  }, [0, down])
  if (high < 0) join(down, ends[1], { c: HIGH_DROP.cap })
  if (low < 0) join(down, ends[0], wound(LOW_DROP.coil, hard[0]))
  if (low > 0) {
    join(foot, 0, { r: opens(LOW_DOWN, low) })
    join(foot, 0, { c: LOW_LIFT.cap[lowAt] })
  }
  return { wires, points: last + 1 }
}

const over = ([re, im]) => {
  const size = re * re + im * im
  return [re / size, -im / size]
}

// How much one part lets through at a pitch, as a real and an imaginary
// part.
const letsOf = ({ r = 0, l, c, beside }, w) => {
  if (c) return [0, w * c]
  if (!l) return [1 / Math.max(r, 1e-3), 0]
  const [re, im] = over([1 / beside, -1 / (w * l)])
  return over([re + Math.max(r, 1e-3), im])
}

// What comes out at a pitch of one that goes in.
const throughOf = ({ wires, points }, hz) => {
  const w = 2 * Math.PI * hz
  const n = points
  const re = Array.from({ length: n }, () => new Float64Array(n + 1))
  const im = Array.from({ length: n }, () => new Float64Array(n + 1))
  wires.forEach((wire) => {
    const { from: a, to: b } = wire
    const [g, s] = letsOf(wire, w)
    re[a][a] += g
    re[b][b] += g
    re[a][b] -= g
    re[b][a] -= g
    im[a][a] += s
    im[b][b] += s
    im[a][b] -= s
    im[b][a] -= s
  })
  re[1][n] = 1 / LINE
  // Gauss, with the way out left to the last so nothing need be turned
  // back.
  const order = [...Array(n).keys()].slice(1).filter((p) => p !== 2)
  order.push(2)
  order.forEach((p, i) => {
    const [dr, di] = over([re[p][p], im[p][p]])
    order.slice(i + 1).forEach((q) => {
      const br = re[q][p] * dr - im[q][p] * di
      const bi = re[q][p] * di + im[q][p] * dr
      if (br === 0 && bi === 0) return
      for (let col = 1; col <= n; col++) {
        re[q][col] -= br * re[p][col] - bi * im[p][col]
        im[q][col] -= br * im[p][col] + bi * re[p][col]
      }
    })
  })
  return Math.hypot(re[2][n], im[2][n]) / Math.hypot(re[2][2], im[2][2])
}

const FLAT = throughOf(wiresOf({ low: 0, high: 0 }), 1000)

// What the slides do at each of these pitches, in dB.
export const curveOf = (slides, pitches, hard) => {
  const wired = wiresOf(slides, hard)
  return pitches.map((hz) => 20 * Math.log10(throughOf(wired, hz) / FLAT))
}

// The three metals, as `kit/dsp/src/metal.rs` has them.
const METALS = [
  { full: 125, knee: 3.7, sharp: 2, gives: 0.106, within: 0.0943 },
  { full: 1000, knee: 1, sharp: 8, gives: 0.04, within: 0.2 },
  { full: 500, knee: 1, sharp: 5, gives: 0.4375, within: 0.047 }
]
const PLAYS = METALS.map(({ gives, within }) => {
  const edges = Array.from({ length: 12 }, (_, n) =>
    within * Math.pow(1.5, n - 11))
  return edges.map((to, n) => {
    const from = n ? edges[n - 1] : 0
    return { play: (from + to) / 2, gives: gives * (to - from) / within }
  })
})

// Once round, for a core swung to `flux` either way: what current it
// takes at each moment, `[current, flux]`, in shares of a full core.
export const loopOf = (core, flux, steps = 64) => {
  const { full, knee, sharp } = METALS[core]
  const stood = new Float64Array(12)
  const round = []
  for (let i = 0; i < steps * 2; i++) {
    const at = flux * Math.sin(2 * Math.PI * i / steps)
    const up = Math.pow(at / knee, 2 * sharp)
    let took = at + (full - 1) * at * up / (1 + up)
    PLAYS[core].forEach(({ play, gives }, n) => {
      stood[n] = clamp(stood[n], at - play, at + play)
      took -= gives * stood[n]
    })
    if (i >= steps) round.push([took, at])
  }
  return round
}

// How hard a core is to magnetise when it is swung that far, one where
// it is empty: how much of the current keeps time with the flux.
export const hardOf = (core, flux) => {
  if (flux < 0.001) return 1
  const round = loopOf(core, flux)
  return 2 * sum(round.map(([took, at]) => took * at)) /
    (round.length * flux * flux)
}

// Where a pitch stands across the picture, 0 to 1, and back.
export const acrossOf = (hz) => Math.log(hz / FROM) / Math.log(TO / FROM)
export const hzAt = (across) =>
  FROM * Math.pow(TO / FROM, clamp(across, 0, 1))

// Every place a slide stops, from its top down.
export const NOTCHES = Array.from(
  { length: (LIFTS + CUTS) / NOTCH + 1 }, (_, n) => LIFTS - n * NOTCH)

// What each slide has in use, in the sound's way and down to ground:
// a coil, a capacitor, or both, and nothing in the middle. `full` is
// which of the three coils it is.
export const partsOf = ({ low, high }) => {
  const at = (gain, lift, cut) =>
    (Math.abs(gain) < 0.05 ? [null, null] : gain > 0 ? lift : cut)
  return [
    at(low, [{ full: 0 }, { cap: true }], [{ cap: true }, { full: 0 }]),
    at(high, [{ full: 1, cap: true }, { full: 2, cap: true }],
      [{ full: 1 }, { cap: true }])
  ]
}

// How full a coil is, in words.
export const fullSays = (full) => {
  if (full < 0.005) return 'at rest'
  if (full >= 1) return 'full'
  return `${full < 0.1 ? (full * 100).toFixed(1) : Math.round(full * 100)}% full`
}
