// One sound's tone made like another's: how loud each is at each pitch
// over a while, what there is between the two once how loud they are
// has been taken out, and the bands that come nearest to it. An
// equaliser's page asks for it (`equaliser` in kit.js); nothing here
// draws or sets anything.
//
// A sound is `STEPS` levels in dB, the pitches of `kit-webui`'s
// `Pitches`: sixteen to an octave from 20 Hz to 20 kHz. One is heard as
// it plays, from what the plugin says of it, or read from a file.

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

// ---- hearing a file

// How loud a sound is at each pitch, read as the plugin reads what goes
// through it (`kit-webui`'s `Pitches`, where the reasons are), or a file
// and a sound could not be set beside each other: a hiss reads lower the
// longer the stretch it is read from. Four stretches, each twice as long
// as the one before and put through a transform of the same size, as
// every other sample of it is left out. One reader is for one rate.
const SIZE = 2048
const LENGTHS = 4
const QUICK_HZ = 1600
const FLOOR = 1e-14
const SOFTEN = [1, 6, 15, 20].map((of) => of / 64)
export const LONG = SIZE << (LENGTHS - 1)

const TURNS = Array.from({ length: Math.log2(SIZE) }, (_, bit) =>
  Array.from({ length: 1 << bit }, (_, k) => Math.PI * k / (1 << bit))).flat()
const COS = Float64Array.from(TURNS, Math.cos)
const SIN = Float64Array.from(TURNS, (turn) => -Math.sin(turn))
const PLACE = Uint16Array.from({ length: SIZE }, (_, k) =>
  Array.from({ length: Math.log2(SIZE) }).reduce((at, _, bit) =>
    at * 2 + (k >> bit & 1), 0))
const WINDOW = Float64Array.from({ length: SIZE }, (_, i) =>
  0.5 - 0.5 * Math.cos(2 * Math.PI * i / SIZE))

// The transform of what `PLACE` has laid out, in place.
const turned = (re, im) => {
  for (let half = 1; half < SIZE; half *= 2) {
    for (let from = 0; from < SIZE; from += 2 * half) {
      for (let k = 0; k < half; k++) {
        const [a, b, at] = [from + k, from + k + half, half - 1 + k]
        const x = re[b] * COS[at] - im[b] * SIN[at]
        const y = re[b] * SIN[at] + im[b] * COS[at]
        re[b] = re[a] - x
        im[b] = im[a] - y
        re[a] += x
        im[a] += y
      }
    }
  }
}

// Half as many samples of the same sound, its top taken off first,
// written behind what is still to be read.
const halve = (sound, count) => {
  for (let m = 0; m < count / 2; m++) {
    const at = 2 * m + 1
    sound[m] = m > 1 && at + 3 < count
      ? (sound[at - 3] + sound[at + 3]) * SOFTEN[0] +
        (sound[at - 2] + sound[at + 2]) * SOFTEN[1] +
        (sound[at - 1] + sound[at + 1]) * SOFTEN[2] + sound[at] * SOFTEN[3]
      : sound[at]
  }
}

// How loud, in dB, `read` is at its loudest between two places on it,
// either of which may be between two of its steps. It holds the eighth
// roots of the powers, through which a curve finds a tone's own level.
const loudest = (read, from, to) => {
  const last = read.length - 2
  const within = (k) => Math.max(1, Math.min(last, Math.round(k)))
  let most = 1e-38
  for (let k = within(from); k <= within(to); k++) {
    const [a, b, c] = [read[k - 1], read[k], read[k + 1]]
    const [lean, bend] = [(c - a) / 2, (a + c) / 2 - b]
    const [lo, hi] = [from - k, to - k]
      .map((x) => Math.max(-0.5, Math.min(0.5, x)))
    const on = (x) => b + lean * x + bend * x * x
    const top = bend < 0
      ? Math.max(lo, Math.min(hi, -lean / (2 * bend)))
      : lo
    most = Math.max(most, on(top), on(hi))
  }
  return 80 * Math.log10(most)
}

// Gives `(channels, end)`, the levels in dB of the `LONG` samples that
// come before `end`, as many as there are pitches in `toneHz`. Before a
// sound begins there is silence.
export const pitchReader = (rate) => {
  const edge = (step) => 20 * 1000 ** (step / STEPS)
  const steps = toneHz.map((hz, i) => {
    if (edge(i + 1) >= rate / 2) return null
    const down = Math.max(0, Math.min(LENGTHS - 1, Math.log2(QUICK_HZ / hz)))
    const from = Math.min(Math.floor(down), LENGTHS - 2)
    return {
      from,
      longer: down - from,
      at: [from, from + 1].map((halved) => {
        const per = rate / 2 ** halved / SIZE
        const took = Array.from({ length: halved }, (_, m) =>
          120 * Math.log10(Math.max(0.1,
            Math.abs(Math.cos(Math.PI * hz * 2 ** m / rate)))))
          .reduce((sum, db) => sum + db, 0)
        return [edge(i) / per, edge(i + 1) / per, took]
      })
    }
  })
  const sides = [0, 1].map(() => new Float64Array(LONG))
  const reads = Array.from({ length: LENGTHS }, () =>
    new Float64Array(SIZE / 2 + 1))
  const [re, im] = [new Float64Array(SIZE), new Float64Array(SIZE)]
  return (channels, end) => {
    sides.forEach((side, ch) => {
      const x = channels[Math.min(ch, channels.length - 1)]
      for (let i = 0; i < LONG; i++) side[i] = x[end - LONG + i] ?? 0
    })
    const [left, right] = sides
    reads.forEach((read, halved) => {
      const count = LONG >> halved
      if (halved) sides.forEach((side) => halve(side, count * 2))
      for (let k = 0; k < SIZE; k++) {
        re[PLACE[k]] = left[count - SIZE + k] * WINDOW[k]
        im[PLACE[k]] = right[count - SIZE + k] * WINDOW[k]
      }
      turned(re, im)
      for (let k = 0; k < read.length; k++) {
        const b = (SIZE - k) % SIZE
        const power = re[k] ** 2 + im[k] ** 2 + re[b] ** 2 + im[b] ** 2
        read[k] = Math.max(FLOOR, power / (SIZE / 2) ** 2) ** 0.125
      }
    })
    return steps.map((step) => {
      if (!step) return -120
      const [short, long] = step.at.map(([from, to, took], k) =>
        loudest(reads[step.from + k], from, to) - took)
      return Math.max(-120, short + (long - short) * step.longer)
    })
  }
}

// A whole sound heard, as it would be were it played: `channels` at
// `rate`, looked at as each half of a stretch has gone by. A song of
// some minutes is a second or two of work, so the page is let go on with
// its own every so often: `goOn` waits for it, and one that gives back
// false ends it with nothing.
export const heardWhole = async (channels, rate, goOn) => {
  const levels = pitchReader(rate)
  const hop = LONG / 2
  const [{ length }] = channels
  let heard = unheard()
  for (let from = 0, k = 1; from < length; from += hop, k++) {
    const end = Math.min(length, from + hop)
    heard = heardOn(heard, levels(channels, end), (end - from) / rate)
    if (k % 24 === 0 && !(await goOn())) return null
  }
  // Many small parts of a second do not quite add up to one.
  return { ...heard, seconds: Math.round(heard.seconds * 1000) / 1000 }
}

// What the two sides share and what differs between them, each as a sound
// of its own and at half of their sum, as `Pitches` has them.
export const halvesOf = ([left, right = left]) => [1, -1].map((way) =>
  left.map((l, i) => 0.5 * (l + way * right[i])))
// How much a dB of each of several sounds weighs beside a dB of the
// loudest of them: as loud as it is, so that bands are not spent on
// sides that are hardly there.
export const countsOf = (sounds) => {
  const loud = sounds.map((heard) => Math.sqrt(heard.power
    .reduce((sum, power) => sum + power, 0) / Math.max(1e-9, heard.seconds)))
  const most = Math.max(...loud, 1e-9)
  return loud.map((of) => of / most)
}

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
// And of a curve drawn by hand: all a band has.
const MOST_DRAWN = 30

// What would make `now` stand as `like` does: `db` at each pitch, and
// how much each counts. How loud the two are is taken out, so that a
// louder record asks for nothing, and is `level`, in dB: how much louder
// `like` is.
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
    heed,
    level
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
// Where a level is asked for outright it is left in.
const level = (values, asked) => {
  if (asked.outright) return values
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
      gain: held(band.gain + by[k * 3 + 1], -asked.tall, asked.tall),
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
          gain: held(6 * with_ / of, -asked.tall, asked.tall)
        }
      }
    : best
}, { takes: 0, band: null }).band

// The bands that come nearest to `amount` (0 to 1) of what a target asks
// for, found one at a time: `next()` is how it would be with one more,
// `{ bands, out }`, or null where there is no place for one, `take()` has
// it so, and `done()` is what is said of those taken.
const finder = (target, amount) => {
  // Every other pitch: the target is smooth over more than that.
  const every = toneHz.map((_, i) => i).filter((i) => i % 2)
  const heed = every.map((i) => target.heed[i])
  const asked = {
    at: every.map((i) => toneHz[i]),
    db: every.map((i) => target.db[i] * amount),
    heed,
    all: Math.max(1e-9, heed.reduce((sum, of) => sum + of, 0)),
    outright: Boolean(target.outright),
    tall: target.outright ? MOST_DRAWN : MOST_ASKED
  }
  const offOf = (bands) => asked.at.map((hz, i) => asked.db[i] -
    bands.reduce((sum, band) => sum + toneCurve(band, hz)[0], 0))
  const outOf = (bands) => level(offOf(bands), asked)
  const outBy = (bands) =>
    Math.sqrt(evenOf(outOf(bands).map((off) => off * off), asked))
  const more = (bands) => {
    const start = started(outOf(bands), asked)
    if (!start) return null
    const next = settled([...bands, start], asked, 14).bands
    return { bands: next, out: outBy(next) }
  }
  let is = { bands: [], out: outBy([]) }
  let then
  const next = () => {
    if (then === undefined) then = more(is.bands)
    return then
  }
  const done = () => {
    let { bands } = is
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
  return {
    next,
    done,
    // How much nearer one more brings it, in dB.
    gains: () => (next() ? is.out - next().out : 0),
    take: () => { [is, then] = [next(), undefined] }
  }
}

// The bands, `most` of them or fewer, that together come nearest to
// `amount` (0 to 1) of what a target asks for: `{ bands, out, even }`, the
// bands lowest first, each `{ shape, hz, gain, q }` in the terms and to
// the steps they are set in, how far they are out on average, in dB, and
// `even`, how much louder or quieter than the target the whole of them
// is, which is no part of how far out they are. None where it asks for
// nothing.
export const toneBands = (target, { most = 6, amount = 1 } = {}) =>
  toneBandsOf([{ target, counts: 1 }], { most, amount })[0]

// How much louder than the first of two the second is to be made, in dB,
// for one to stand by the other as in the sound to match, `amount` of the
// way: what is left of how loud each is once its bands are there, which
// come out a little louder or quieter themselves. `targets` and what
// `toneBandsOf` gave for them. Null where either has none.
const MOST_APART = 18
export const toneApart = (targets, each, amount = 1) => {
  if (targets.length !== 2 || !targets.every(Boolean)) return null
  const [first, second] = targets.map(({ level }, i) =>
    level * amount - each[i].even)
  return held(second - first, -MOST_APART, MOST_APART)
}

// What has the second of two stand `db` over the first where only one is
// ever turned down, -1 to 1: as `mid_side_gains` has it for the middle and
// the sides, by the square, and `sides_out` for the left and the right.
export const apartOf = (db, squared) => {
  const down = 1 - 10 ** (-Math.abs(db) / (squared ? 40 : 20))
  return Math.sign(db) * down
}
// And how far apart, in dB, the two stand at `by`.
export const apartAt = (by, squared) => {
  const left = Math.max(1e-3, 1 - Math.abs(by))
  return -Math.sign(by) * (squared ? 40 : 20) * Math.log10(left)
}

// ---- a curve drawn by hand

// Draws a line onto a curve, from one place to another, each `{ hz, db }`:
// a value at every pitch it goes over, over whatever was there.
export const drawnOn = (drawn, from, to) => {
  const at = ({ hz }) => STEPS * Math.log(hz / 20) / Math.log(1000) - 0.5
  const [a, b] = at(from) <= at(to) ? [from, to] : [to, from]
  const [left, right] = [at(a), at(b)]
  return drawn.map((was, i) => {
    if (i < Math.round(left) || i > Math.round(right)) return was
    const along = right > left ? held((i - left) / (right - left), 0, 1) : 1
    return a.db + (b.db - a.db) * along
  })
}

// How far down a stroke ends for that end of it to be a cut, and the two
// levels its steepness is read between.
const DIVES = -15
const [CORNER, DEEP] = [-3, -12]
const [LOW_CUT, HIGH_CUT] = [3, 4]
// A pitch past the end of a stroke is asked to stay as the end was left, and
// counts for less than one drawn.
const HOLDS = 0.25
// How much nearer a band has to bring it to be worth having. A hand is not
// steady, and what it did not mean is not a band.
const DRAWN_BETTER = 0.2

// The cut a stroke ends in, if it dives at that end, from what is asked at
// each pitch and the pitches it was drawn over, the end first.
const cutAt = (asks, along, shape) => {
  if (!(asks[along[0]] <= DIVES)) return null
  const corner = along.findIndex((i) => asks[i] >= CORNER)
  if (corner < 1) return null
  const before = along.slice(0, corner)
  // Between the steps on either side of a level, where it was gone through.
  const pitch = (k, db) => {
    const [i, j] = [along[k - 1], along[k]]
    const share = (db - asks[i]) / (asks[j] - asks[i])
    return toneHz[i] * (toneHz[j] / toneHz[i]) ** share
  }
  const hz = pitch(corner, CORNER)
  const deep = pitch(before.findLastIndex((i) => asks[i] <= DEEP) + 1, DEEP)
  // A Butterworth's power is one over one and a power of how far off it is:
  // so many octaves to be 12 dB down is so many dB an octave.
  const order = Math.log2(10 ** (-DEEP / 10) - 1) /
    (2 * Math.max(1e-3, Math.abs(Math.log2(hz / deep))))
  const slope = held(Math.round(order), 1, 16) * 6
  const way = shape === LOW_CUT ? 1 : -1
  return {
    band: { shape, hz: Math.round(hz), gain: 0, q: 0.71, slope },
    db: toneHz.map((at) =>
      -TEN * Math.log(1 + (hz / at) ** (way * slope / 3))),
    past: (at) => (at < hz) === (way > 0)
  }
}

// The bands that come to a curve drawn by hand, lowest first, for an
// equaliser that does `now` already: `drawn` is what the whole is to come to
// at each pitch, in dB, and null where nothing was drawn. A stroke that ends
// off the bottom is a cut there, as steep as it was drawn. Beyond an end that
// is not one it is asked to go on as it was left. None for less than a mark.
export const drawnBands = (drawn, now, { most = 8 } = {}) => {
  const along = drawn.flatMap((db, i) => (db === null ? [] : [i]))
  if (along.length < 4 || most < 1) return []
  const asks = drawn.map((db, i) => (db === null ? null : db - now[i]))
  const cuts = [cutAt(asks, along, LOW_CUT),
    cutAt(asks, along.toReversed(), HIGH_CUT)].filter(Boolean).slice(0, most)
  const near = asks.map((_, i) => {
    const some = asks.slice(Math.max(0, i - 2), i + 3)
      .filter((db) => db !== null)
    return some.length ? some.reduce((sum, db) => sum + db, 0) / some.length : 0
  })
  const [first, last] = [along[0], along.at(-1)]
  const left = toneHz.map((hz, i) => {
    const at = held(i, first, last)
    return near[at] - cuts.reduce((sum, { db }) => sum + db[at], 0)
  })
  const heed = toneHz.map((hz, i) => (cuts.some(({ past }) => past(hz))
    ? 0
    : (i < first || i > last ? HOLDS : 1)))
  const rest = finder({ db: left, heed, outright: true }, 1)
  for (let n = cuts.length; n < most; n++) {
    if (rest.gains() < DRAWN_BETTER) break
    rest.take()
  }
  return [...cuts.map(({ band }) => band), ...rest.done().bands]
    .sort((a, b) => a.hz - b.hz)
}

// The same for several sounds matched apart, the middle and the sides,
// from one lot of bands: each `{ target, counts }`, `counts` how much a dB
// of it weighs, 0 to 1. The next band goes to whichever it brings nearest.
// One with no target has none, and is null.
export const toneBandsOf = (parts, { most = 6, amount = 1 } = {}) => {
  const each = parts.map(({ target, counts }) =>
    target && { of: finder(target, amount), counts })
  const open = each.filter(Boolean)
  for (let n = 0; n < most; n++) {
    const [best] = open.map(({ of, counts }) => [of, of.gains() * counts])
      .sort((a, b) => b[1] - a[1])
    if (!best || best[1] < LEAST_BETTER) break
    best[0].take()
  }
  return each.map((one) => one && one.of.done())
}

// What a set of them does at every pitch, in dB.
export const toneLine = (bands) => toneHz.map((hz) =>
  bands.reduce((sum, band) => sum + toneCurve(band, hz)[0], 0))
