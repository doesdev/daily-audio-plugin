// What Hindsight's page works out from the plugin's meters: how late
// a bus is, how much more the chain takes off its hits, whether it
// strikes or holds, and what each lane says. The sums are the
// sound's, held to it by the same numbers in tests/sound.rs
// (`the_lag_and_the_squeeze_are_told_to_the_page_as_it_reads_them`,
// and `READS_AS_STRIKES` in src/lib.rs): change one and change the
// other.

// A bus whose strikes are this much of it, as a power, strikes.
export const READS_AS_STRIKES = 0.02

// The lowest a meter's fraction stands for, in dB.
export const FLOOR_DB = -60

export const lagRead = (told) => Math.round((told - 0.5) * 2048)

export const moreRead = (told) => (told - 0.5) * 48

export const dbOf = (fraction) => FLOOR_DB + fraction * -FLOOR_DB

const ordinal = ['first', 'second']

// How a bus stands against the mix, in words. `lag` is samples ahead.
export const timing = (lag) => {
  if (lag === 0) return 'in time'
  const n = Math.abs(lag)
  const samples = `${n} sample${n === 1 ? '' : 's'}`
  return lag > 0
    ? `${samples} ahead of the mix, kept back`
    : `${samples} behind the mix, not made up for`
}

const decibels = (db) => `${db.toFixed(1)} dB`

// What one lane says, on its left and its right. `key` counts from
// nought; `of` is what the meters read of it: `reads`, `lag` and
// `more` as fractions, `sent` and `there` the loudest of their
// trails, and `playing` whether anything comes in at all. `beside`
// is the other bus's `sent` and `reads`: a bus that strikes was found
// on its own hits, pulled down as they were, so what the chain takes
// off them is read from a bus that holds, and without one it is not
// known.
export const saidOf = (key, of) => {
  const name = `Key ${key + 1}`
  const other = `key ${2 - key}`
  if (!of.playing) {
    return {
      name,
      reads: 'shown: nothing is playing',
      note: `send a bus to the ${ordinal[key]} side input`
    }
  }
  if (of.sent <= 0) {
    return {
      name,
      reads: '',
      empty: `Nothing is on the ${ordinal[key]} side input.`
    }
  }
  const strikes = of.reads >= READS_AS_STRIKES
  const reads = `${strikes ? 'strikes' : 'holds'}, ${timing(lagRead(of.lag))}`
  if (of.there < 0.5) {
    return { name, reads, note: 'next to nothing of it is found in the mix' }
  }
  const more = moreRead(of.more)
  const held = of.beside && of.beside.sent > 0 &&
    of.beside.reads < READS_AS_STRIKES
  if (strikes && !held) {
    return {
      name,
      reads,
      note: 'what the chain takes shows beside a bus that holds'
    }
  }
  if (strikes) {
    const note = more >= 0.5
      ? `the chain takes ${decibels(more)} more off its hits than off the rest`
      : 'the chain takes no more off its hits than off the rest'
    return { name, reads, note }
  }
  const note = more >= 0.5
    ? `dips ${decibels(more)} under each of ${other}'s hits`
    : `does not dip under ${other}'s hits`
  return { name, reads, note }
}

// What is drawn when nothing is playing: a bus that strikes on the
// first lane and one that holds on the second, as a chain leaves
// them, over 120 moments, in dB. `sent` is each as it went in and
// `found` as the chain left it; each strike is marked.
export const shown = (key, n = 120) => Array.from({ length: n }, (_, i) => {
  const beat = i % 12
  if (key === 0) {
    // Each beat's level as sent and what the chain takes off it.
    const shape = [
      [-3, 3.4], [-10, 1.6], [-17, 0.8], [-21, 0.5], null, null,
      [-6, 2.6], [-13, 1.2], [-20, 0.6], [-21, 0.5], null, null
    ][beat] ?? [-32, 0.3]
    const wobble = ((i * 7919) % 13) / 13 - 0.5
    const sent = shape[0] + (beat === 0 || beat === 6 ? 0 : wobble)
    return { sent, found: sent - shape[1], struck: beat === 0 || beat === 6 }
  }
  const sent = -9 + 1.5 * Math.sin(i / 9)
  const dip = [5.5, 4.2, 2.6, 1.4, null, null, 3, 2, 1][beat] ?? 0.5
  return { sent, found: sent - dip, struck: false }
})

// Where Back puts a bus: as found, given `back` (1 is all) of what
// the chain took, at most 12 dB, then trimmed by `level` dB.
export const givenDb = (sentDb, foundDb, back, level) =>
  foundDb + Math.min(12, (sentDb - foundDb) * back) + level
