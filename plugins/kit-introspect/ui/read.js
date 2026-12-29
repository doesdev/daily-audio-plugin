// What the page makes of the numbers it is told, without a page: where
// a pitch lies, how far a scale must reach, and readings in words.

export const [FROM_HZ, TO_HZ] = [20, 20000]
export const POINTS = 240

export const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// How far across a pitch lies, from 0 to 1, and which one lies there.
export const acrossOf = (hz) =>
  Math.log(hz / FROM_HZ) / Math.log(TO_HZ / FROM_HZ)
export const hzAt = (across) =>
  FROM_HZ * (TO_HZ / FROM_HZ) ** clamp(across, 0, 1)
export const pointAt = (across) =>
  Math.round(clamp(across, 0, 1) * (POINTS - 1))

export const hzSaid = (hz) => hz >= 9950
  ? `${Math.round(hz / 1000)} kHz`
  : hz >= 1000 ? `${(hz / 1000).toFixed(1)} kHz` : `${Math.round(hz)} Hz`

export const dbSaid = (db, places = 1) => Number.isFinite(db)
  ? `${db > 0 ? '+' : ''}${db.toFixed(places)} dB`
  : 'nothing'

export const shareSaid = (share) => share >= 0.1
  ? `${Math.round(share * 100)}%`
  : `${(share * 100).toFixed(share >= 0.01 ? 1 : 2)}%`

export const msSaid = (ms) => Math.abs(ms) >= 100
  ? `${Math.round(ms)} ms`
  : `${ms.toFixed(Math.abs(ms) >= 10 ? 1 : 2)} ms`

// The least of these a scale can reach to and hold all of `values`. It
// comes in only once there is room to spare, so that a line near the
// edge does not have it jump back and forth.
const REACHES = [3, 6, 12, 24, 48, 96]
export const reachOf = (values, was = 0) => {
  const most = values.reduce((most, x) =>
    Number.isFinite(x) ? Math.max(most, Math.abs(x)) : most, 0)
  const need = REACHES.find((r) => most <= r * 0.95) ?? REACHES.at(-1)
  return need < was && most > need * 0.8 ? was : need
}

// The powers of several levels together, as a level.
export const summedDb = (levels) => 10 * Math.log10(
  levels.reduce((sum, db) => sum + 10 ** (db / 10), 1e-20))

// All the harmonics of each pitch together.
export const allHarmonics = (harmonics) =>
  (harmonics[0] ?? []).map((_, k) => summedDb(harmonics.map((h) => h[k])))

// `line` in `count` steps, each the most there is of it.
export const steps = (line, count) => Array.from({ length: count }, (_, i) =>
  Math.max(...line.slice(
    Math.floor(i * line.length / count),
    Math.max(Math.floor((i + 1) * line.length / count),
      Math.floor(i * line.length / count) + 1))))

// Whether two lines are near enough one line to be drawn as one.
export const alike = (a, b, by = 0.3) =>
  a.every((x, k) => Math.abs(x - b[k]) <= by)

// What there is to say in place of a picture, for how things stand.
const STANDS = {
  none: ['Pick what to look at', 'Any of our plugins that is open, or a ' +
    'Kit Send at the head of a chain.'],
  away: ['It is not open', 'It will be looked at again once it is.'],
  asking: ['Asking it', 'One from before it could be looked at does not ' +
    'answer: it needs its newest version.'],
  instrument: ['It takes no sound in', 'There is nothing to hold what it ' +
    'makes against.'],
  'no-end': ['The chain has no end', 'The plugin it should end at is not ' +
    'open. Kit Send, at its head, says which that is.'],
  apart: ['The two ends run at different rates',
    'They cannot be held against each other.'],
  stopped: ['No sound is running through it',
    'Press play in the host. Some hosts rest a track with nothing on it.'],
  quiet: ['Nothing is playing', 'What the music tells needs some. The ' +
    'tests do not.']
}
// Tests are still there to be read while nothing plays.
export const standsSaid = (stands, tested) =>
  tested && ['stopped', 'quiet'].includes(stands)
    ? null
    : STANDS[stands] ?? null

// A step of a chain in a few words: what it does and costs where it can
// be looked at, and who made it where it cannot.
export const stepSaid = ({ kind, uid, here, maker, louder, cost }) => {
  if (uid && here) {
    return `${louder === null ? 'quiet' : dbSaid(louder)}, ${
      shareSaid(cost ?? 0)}`
  }
  return kind === 'ours' ? 'Not open' : maker || 'Described by hand'
}

// Of a chain with no one plugin round all of it, only what can be looked
// at is counted.
export const costSaid = (chain) =>
  chain?.whole && !chain.held && chain.steps.some(({ uid }) => !uid)
    ? 'Ours cost'
    : 'Costs'

// Whether there is one place where all that is looked at goes in and
// comes out, to take the one from the other.
export const canDiffer = ({ live, who, chain }) =>
  Boolean(live) && (!who?.whole || Boolean(chain?.held))

const NTH = ['2nd', '3rd', '4th', '5th', '6th', '7th']
export const nth = (i) => NTH[i]

// Which step of `from` a level has reached, the softest the first: -1
// for one under them all.
export const stepOf = (db, from) => from.findLastIndex((least) => db >= least)

// Which of `values` is the nearest to `to`.
export const nearestOf = (values, to) => values.reduce((best, v, i) =>
  Math.abs(v - to) < Math.abs(values[best] - to) ? i : best, 0)

// A height of the wave, of which full scale is one.
export const heightSaid = (v) => {
  const most = Math.abs(v)
  return `${+v.toFixed(most >= 0.1 ? 2 : most >= 0.01 ? 3 : 4)}`
}

// Over the list of what the host asked: who that is, or why there is
// no list.
export const hostSaid = (asked) => {
  if (!asked) return 'Finding what the host has asked of it'
  if (!asked.calls) {
    return 'Nothing is known of what the host asked: it is another ' +
      'maker\'s, or from before we kept it'
  }
  const who = asked.host || 'your host'
  return `What ${who} has asked of this ${asked.format}, the latest first`
}

// How long the host waited for one, where that is any time at all.
export const tookSaid = ({ blocks, took_ms: ms }) => {
  if (ms === null) return 'Not over yet'
  if (blocks) return `for ${ms < 1000 ? 'under 1' : Math.round(ms / 1000)} s`
  return ms < 0.1 ? '' : `took ${msSaid(ms)}`
}
