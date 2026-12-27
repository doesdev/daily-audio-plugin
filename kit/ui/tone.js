// One sound's tone made like another's: how loud each is at each pitch
// over a while, what there is between the two once how loud they are
// has been taken out, and the bands that come nearest to it. An
// equaliser's page asks for it (`equaliser` in kit.js); nothing here
// draws or sets anything.
//
// A sound is `STEPS` levels in dB, the pitches of `kit-webui`'s
// `Pitches`: sixteen to an octave from 20 Hz to 20 kHz.

export const STEPS = 160
export const toneHz = Array.from({ length: STEPS }, (_, i) =>
  20 * 1000 ** ((i + 0.5) / STEPS))

// ---- hearing one

// How loud at every pitch a sound is on average, by power, as its
// loudest moments weigh most in how it sounds; and for how many
// seconds it has been heard. Silence is not heard.
const SILENT = -84
export const unheard = () => ({
  power: Array.from({ length: STEPS }, () => 0), seconds: 0
})
export const heardOn = (heard, levels, seconds) => {
  if (!levels?.some((db) => (db ?? -Infinity) > SILENT)) return heard
  return {
    power: heard.power.map((sum, i) => {
      const db = levels[Math.floor(i * levels.length / STEPS)]
      return sum + (db === null ? 0 : 10 ** (db / 10)) * seconds
    }),
    seconds: heard.seconds + seconds
  }
}
export const heardDb = ({ power, seconds }) => power.map((sum) =>
  10 * Math.log10(Math.max(1e-14, sum / Math.max(1e-9, seconds))))
// As few characters as keep it to a tenth of a dB, and back.
export const heardKept = (heard) => ({
  seconds: Math.round(heard.seconds),
  levels: heardDb(heard).map((db) => Math.round(db * 10))
})
export const heardFrom = (kept) => (Array.isArray(kept?.levels) &&
  kept.levels.length === STEPS && kept.levels.every(Number.isFinite) &&
  kept.seconds > 0
  ? {
      power: kept.levels.map((db) => 10 ** (db / 100) * kept.seconds),
      seconds: kept.seconds
    }
  : null)

// And one from levels measured at a few pitches, each [hz, dB], lowest
// first: straight lines over the octaves between them, and past the two
// ends what the end has.
export const heardAt = (rows) => ({
  power: toneHz.map((hz) => {
    const above = rows.findIndex(([at]) => at >= hz)
    if (above < 1) return 10 ** (rows.at(above)[1] / 10)
    const [[lo, a], [hi, b]] = rows.slice(above - 1, above + 1)
    const along = Math.log(hz / lo) / Math.log(hi / lo)
    return 10 ** ((a + (b - a) * along) / 10)
  }),
  seconds: 1
})

// ---- what there is between two

// A sound's power evened out over about half an octave, so that
// what is compared is its tone and not which notes were played.
const ROUND = 8
const NEAR = Array.from({ length: 2 * ROUND + 1 }, (_, k) =>
  0.5 + 0.5 * Math.cos(Math.PI * (k - ROUND) / (ROUND + 1)))
const evened = (power) => power.map((_, i) => {
  const [sum, all] = NEAR.reduce(([sum, all], near, k) => {
    const at = i + k - ROUND
    return at < 0 || at >= STEPS
      ? [sum, all]
      : [sum + near * power[at], all + near]
  }, [0, 0])
  return sum / all
})

// How much a pitch counts, 0 to 1: none where either sound has nothing
// to speak of there, with the fall every sound has toward the top
// allowed for. What a sound does not have cannot be turned up to match.
const FAINT = [80, 60]
// The two ends of hearing count for less and less, down to nothing: a
// record's rumble is no part of its tone, and turned up to match it is
// all a loudspeaker does.
const ends = toneHz.map((hz) => Math.max(0, Math.min(1,
  Math.log2(hz / 22) / Math.log2(40 / 22), 2 * Math.log2(20000 / hz))))
const heeded = (levels) => {
  const level = levels.map((db, i) =>
    db + 3 * Math.max(0, Math.log2(toneHz[i] / 100)))
  const most = Math.max(...level)
  return level.map((db, i) => (levels[i] < SILENT - 24
    ? 0
    : Math.min(1, Math.max(0,
      (db - most + FAINT[0]) / (FAINT[0] - FAINT[1])))))
}
// The most that is asked for at any pitch, in dB either way.
const MOST_ASKED = 18

// What would make `now` stand as `like` does: `db` at each pitch, and
// how much each counts. How loud the two are is taken out, so that a
// louder record asks for nothing.
export const toneTarget = (like, now) => {
  const [a, b] = [like, now].map(({ power, seconds }) =>
    evened(power).map((sum) =>
      10 * Math.log10(Math.max(1e-14, sum / Math.max(1e-9, seconds)))))
  const [heedA, heedB] = [heeded(a), heeded(b)]
  const heed = heedA.map((of, i) => Math.min(of, heedB[i]) * ends[i])
  const all = heed.reduce((sum, of) => sum + of, 0)
  if (all < STEPS / 20) return null
  const apart = a.map((db, i) => db - b[i])
  // Taken out twice: once to know which pitches ask for too much.
  const level = [0, 1].reduce((level) => heed.reduce((sum, of, i) =>
    sum + of * Math.max(level - MOST_ASKED,
      Math.min(level + MOST_ASKED, apart[i])), 0) / all,
  heed.reduce((sum, of, i) => sum + of * apart[i], 0) / all)
  return {
    db: apart.map((db) =>
      Math.max(-MOST_ASKED, Math.min(MOST_ASKED, db - level))),
    heed
  }
}

// ---- the bands that come nearest

// The shapes it uses, by their places in the kit's list.
const [BELL, LOW_SHELF, HIGH_SHELF] = [0, 1, 2]
const TEN = 10 / Math.LN10
const LEAST_HZ = 25
const MOST_HZ = 18000
const WIDTHS = [0.35, 6]
// Bands this small are not worth having, in dB, and nor is one more
// that brings the whole no nearer than this.
const LEAST_GAIN = 0.4
const LEAST_BETTER = 0.05
// What a dB of a band's own gain costs against a dB of being out at
// one pitch in all of them: enough that two bands do not pull against
// each other to save a hundredth.
const DEAR = 0.0008

// What one band does at `hz`, in dB, and how that goes with its pitch
// and its width (both as logarithms) and its gain. The curves are the
// ones the kit draws (`eqDb`), and a test holds them to that.
export const toneCurve = ({ shape, hz, gain, q }, at, out = [0, 0, 0, 0]) => {
  const x2 = (at / hz) ** 2
  const lift = 10 ** (gain / 20)
  if (shape === BELL) {
    const u = (1 - x2) ** 2
    const v = x2 / (q * q)
    const [top, under] = [u + v * lift, u + v / lift]
    const du = 4 * x2 * (1 - x2)
    out[0] = TEN * Math.log(top / under)
    out[1] = TEN * ((du - 2 * v * lift) / top - (du - 2 * v / lift) / under)
    out[2] = 0.5 * (v * lift / top + v / lift / under)
    out[3] = TEN * -2 * v * (lift / top - 1 / lift / under)
    return out
  }
  const y = x2 * x2
  const [near, far] = [1 + lift * y, lift + y]
  const up = shape === HIGH_SHELF ? 1 : -1
  out[0] = TEN * (Math.log(lift) + up * Math.log(near / far))
  out[1] = TEN * -4 * y * up * (lift / near - 1 / far)
  out[2] = 0.5 * (1 + up * (lift * y / near - lift / far))
  out[3] = 0
  return out
}

// Sums in as many unknowns, by elimination; null where there is no
// telling.
const solved = (m) => {
  const n = m.length
  for (let col = 0; col < n; col++) {
    let pivot = col
    for (let row = col + 1; row < n; row++) {
      if (Math.abs(m[row][col]) > Math.abs(m[pivot][col])) pivot = row
    }
    ;[m[col], m[pivot]] = [m[pivot], m[col]]
    const lead = m[col][col]
    if (Math.abs(lead) < 1e-12) return null
    for (let row = col + 1; row < n; row++) {
      const by = m[row][col] / lead
      if (by) for (let k = col; k <= n; k++) m[row][k] -= by * m[col][k]
    }
  }
  const x = new Array(n).fill(0)
  for (let row = n - 1; row >= 0; row--) {
    let sum = m[row][n]
    for (let k = row + 1; k < n; k++) sum -= m[row][k] * x[k]
    x[row] = sum / m[row][row]
  }
  return x
}

const held = (v, lo, hi) => Math.min(hi, Math.max(lo, v))

// The average of what is out, or of anything else a value a pitch, by
// how much each counts. It is taken off wherever two curves are held
// together: the same amount at every pitch is how loud and not tone, and
// a band spent on it would be a band wasted.
const evenOf = (values, { heed, all }) =>
  values.reduce((sum, v, i) => sum + v * heed[i], 0) / all
const level = (values, asked) => {
  const even = evenOf(values, asked)
  return values.map((v) => v - even)
}

// Every band moved together to come nearer, a few goes at it, each
// kept only if it does (Levenberg and Marquardt's way). `asked` is
// `{ at, db, heed, all }`.
const settled = (bands, asked, goes) => {
  const one = [0, 0, 0, 0]
  const leftOf = (all) => level(asked.at.map((hz, i) => {
    let off = asked.db[i]
    for (const band of all) off -= toneCurve(band, hz, one)[0]
    return off
  }), asked)
  const cost = (all) => evenOf(leftOf(all).map((off) => off * off), asked) +
    DEAR * all.reduce((sum, { gain }) => sum + gain * gain, 0)
  const n = bands.length * 3
  let best = bands
  let least = cost(best)
  let slow = 1e-2
  for (let go = 0; go < goes; go++) {
    const m = Array.from({ length: n }, () => new Float64Array(n + 1))
    const left = leftOf(best)
    // How the curve goes with each number of each band, a row for each.
    const ways = Array.from({ length: n }, () => [])
    best.forEach((band, k) => asked.at.forEach((hz) => {
      toneCurve(band, hz, one)
      for (let j = 0; j < 3; j++) ways[k * 3 + j].push(one[j + 1])
    }))
    const rows = ways.map((row) => level(row, asked))
    for (let i = 0; i < asked.at.length; i++) {
      const heed = asked.heed[i] / asked.all
      if (!heed) continue
      for (let a = 0; a < n; a++) {
        const by = rows[a][i] * heed
        if (!by) continue
        for (let b = 0; b < n; b++) m[a][b] += by * rows[b][i]
        m[a][n] += by * left[i]
      }
    }
    best.forEach(({ gain }, k) => {
      m[k * 3 + 1][k * 3 + 1] += DEAR
      m[k * 3 + 1][n] -= DEAR * gain
    })
    for (let a = 0; a < n; a++) m[a][a] += slow * m[a][a] + 1e-7
    const by = solved(m)
    if (!by) break
    const next = best.map((band, k) => ({
      ...band,
      hz: held(band.hz * Math.exp(held(by[k * 3], -0.7, 0.7)),
        LEAST_HZ, MOST_HZ),
      gain: held(band.gain + by[k * 3 + 1], -MOST_ASKED, MOST_ASKED),
      q: held(band.q * Math.exp(held(by[k * 3 + 2], -0.7, 0.7)), ...WIDTHS)
    }))
    const now = cost(next)
    if (now < least) {
      const enough = least - now < 1e-5
      ;[best, least, slow] = [next, now, slow * 0.3]
      if (enough) break
    } else {
      slow *= 5
      if (slow > 1e4) break
    }
  }
  return { bands: best, cost: least }
}

// Where one more band could start: a bell in each of three widths, and
// either shelf, at pitches a third of an octave apart.
const STARTS = Array.from({ length: 29 }, (_, k) => 28 * 2 ** (k / 3))
  .flatMap((hz) => [
    ...[0.6, 1.4, 3.2].map((q) => ({ shape: BELL, hz, q })),
    { shape: LOW_SHELF, hz, q: Math.SQRT1_2 },
    { shape: HIGH_SHELF, hz, q: Math.SQRT1_2 }
  ])
// The start that takes most of what is left, its gain worked out as if
// a band twice as high were twice the band, which is near enough to
// start from.
const started = (left, asked) => STARTS.reduce((best, start) => {
  let [with_, of] = [0, 0]
  level(asked.at.map((hz) => toneCurve({ ...start, gain: 6 }, hz)[0]), asked)
    .forEach((own, i) => {
      with_ += asked.heed[i] * own * left[i]
      of += asked.heed[i] * own * own
    })
  const takes = of > 0 ? with_ * with_ / of : 0
  return takes > best.takes
    ? {
        takes,
        band: {
          ...start,
          gain: held(6 * with_ / of, -MOST_ASKED, MOST_ASKED)
        }
      }
    : best
}, { takes: 0, band: null }).band

// The bands, `most` of them or fewer, that together come nearest to
// `amount` (0 to 1) of what a target asks for: `{ bands, out, even }`, the
// bands lowest first, each `{ shape, hz, gain, q }` in the terms and to
// the steps they are set in, how far they are out on average, in dB, and
// `even`, how much louder or quieter than the target the whole of them
// is, which is no part of how far out they are. None where it asks for
// nothing.
export const toneBands = (target, { most = 6, amount = 1 } = {}) => {
  // Every other pitch: the target is smooth over more than that.
  const every = toneHz.map((_, i) => i).filter((i) => i % 2)
  const heed = every.map((i) => target.heed[i])
  const asked = {
    at: every.map((i) => toneHz[i]),
    db: every.map((i) => target.db[i] * amount),
    heed,
    all: Math.max(1e-9, heed.reduce((sum, of) => sum + of, 0))
  }
  const offOf = (bands) => asked.at.map((hz, i) => asked.db[i] -
    bands.reduce((sum, band) => sum + toneCurve(band, hz)[0], 0))
  const outOf = (bands) => level(offOf(bands), asked)
  const outBy = (bands) =>
    Math.sqrt(evenOf(outOf(bands).map((off) => off * off), asked))
  let bands = []
  let out = outBy(bands)
  while (bands.length < most) {
    const start = started(outOf(bands), asked)
    if (!start) break
    const next = settled([...bands, start], asked, 14).bands
    const now = outBy(next)
    if (out - now < LEAST_BETTER) break
    ;[bands, out] = [next, now]
  }
  const worth = bands.filter(({ gain }) => Math.abs(gain) >= LEAST_GAIN)
  if (worth.length < bands.length && worth.length) {
    bands = settled(worth, asked, 14).bands
  } else bands = worth
  // A low shelf down and a high shelf up at one pitch are the same tone,
  // one as loud as it was at the top and the other at the bottom: each is
  // the one that has the whole come out nearest to as loud as asked.
  bands.forEach((band, k) => {
    if (band.shape === BELL) return
    const other = bands.map((was, at) => (at === k
      ? {
          ...was,
          shape: LOW_SHELF + HIGH_SHELF - was.shape,
          gain: -was.gain
        }
      : was))
    const [was, now] = [bands, other].map((some) =>
      Math.abs(evenOf(offOf(some), asked)))
    if (now < was) bands = other
  })
  const set = bands.map(({ shape, hz, gain, q }) => ({
    shape,
    hz: Math.round(hz),
    gain: Math.round(gain * 10) / 10,
    q: shape === BELL ? Math.round(q * 100) / 100 : 0.71
  })).sort((a, b) => a.hz - b.hz)
  return { bands: set, out: outBy(set), even: -evenOf(offOf(set), asked) }
}

// What a set of them does at every pitch, in dB.
export const toneLine = (bands) => toneHz.map((hz) =>
  bands.reduce((sum, band) => sum + toneCurve(band, hz)[0], 0))
