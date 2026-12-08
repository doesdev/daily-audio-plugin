// Second Wind's sums for its picture: when a hit comes again, by the
// rule src/lib.rs plays it by. Held to the sound by the same numbers in
// tests/sound.rs: a ring falling 20 dB a second with Depth at 6 dB comes
// again every 0.3 s, at 12 dB every 0.6 s. Change one and change the
// other.

// How much time the glass shows, and the quietest level it draws.
export const SECONDS = 4
export const FLOOR_DB = -60

// What the event meter reads for a hit heard and one played again.
export const HEARD = 1
export const AGAIN = 0.5

// The time between hits again: how long the ring takes to fall Depth.
// A ring that does not fall never brings its hit back.
export const paceOf = (depthDb, dbPerSecond) =>
  dbPerSecond > 0 ? depthDb / dbPerSecond : Infinity

// A meter's fraction as decibels, or null under the glass's floor.
export const dbOf = (fraction) =>
  fraction > 0 ? FLOOR_DB + Math.min(1, fraction) * -FLOOR_DB : null

// A ring struck at `hitAt` seconds and falling from `fromDb` at
// `dbPerSecond`, at `n` moments over the glass: where it stands, the
// line it must fall to for the next hit again (null when none is
// waiting) and the hits, heard and again.
export const modelled = ({
  depth, repeats, fromDb, dbPerSecond, hitAt, n = 120
}) => {
  const step = SECONDS / n
  const pace = paceOf(depth, dbPerSecond)
  const due = Array.from({ length: repeats }, (_, k) => hitAt + (k + 1) * pace)
    .filter((t) => fromDb - (t - hitAt) * dbPerSecond > FLOOR_DB)
  const standAt = (t) => t < hitAt ? null : fromDb - (t - hitAt) * dbPerSecond
  return Array.from({ length: n }, (_, i) => {
    const t = i * step
    const ring = standAt(t)
    const passed = due.filter((d) => d <= t).length
    const waiting = ring !== null && ring > FLOOR_DB && passed < due.length
    const next = waiting ? fromDb - (passed + 1) * depth : null
    const hit = t >= hitAt && t - step < hitAt
    const again = due.some((d) => d <= t && d > t - step)
    return {
      ring: ring !== null && ring > FLOOR_DB ? ring : null,
      next,
      event: hit ? HEARD : again ? AGAIN : 0
    }
  })
}

// The same from the meters' last few seconds.
export const heard = (rings, nexts, events) => rings.map((ring, i) => ({
  ring: dbOf(ring),
  next: dbOf(nexts[i] ?? 0),
  event: events[i] ?? 0
}))

// How fast the ring is falling, in dB a second, read from the latest
// stretch between hits heard that is long enough to read: at least
// `least` moments once the first few after the hit are passed, and no
// more than the last `span`. Null while none is.
export const fallingAt = (moments, span = 18, least = 4) => {
  const hits = moments
    .map((m, i) => (m.event === HEARD ? i : -1))
    .filter((i) => i >= 0)
  const starts = [-3, ...hits]
  const stretches = starts.map((from, k) => {
    const to = k + 1 < starts.length ? starts[k + 1] : moments.length
    return [Math.max(from + 3, to - span), to]
  })
  const read = stretches.reverse()
    .map(([from, to]) => moments.slice(from, to)
      .map((m, i) => [i, m.ring])
      .filter(([, db]) => db !== null))
    .find((seen) => seen.length >= least)
  if (!read) return null
  const mean = (xs) => xs.reduce((a, b) => a + b, 0) / xs.length
  const mx = mean(read.map(([i]) => i))
  const my = mean(read.map(([, db]) => db))
  const top = read.reduce((s, [i, db]) => s + (i - mx) * (db - my), 0)
  const under = read.reduce((s, [i]) => s + (i - mx) ** 2, 0)
  return -(top / under) * moments.length / SECONDS
}

// What the picture says of the pace, in words.
export const saidOf = (depthDb, dbPerSecond) => {
  if (dbPerSecond === null) return 'Waiting for a hit'
  if (dbPerSecond < 0.5) return 'The ring is not falling: nothing comes again'
  const pace = paceOf(depthDb, dbPerSecond)
  const at = pace >= 1 ? `${pace.toFixed(1)} s` : `${Math.round(pace * 1000)} ms`
  return `Falling ${Math.round(dbPerSecond)} dB a second: again every ${at}`
}
