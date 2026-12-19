// Slow Clap's page works out when every clap falls by the rule the
// sound does, held to it by the same numbers in tests/sound.rs
// (`the_crowd_is_where_the_page_draws_it`). Everything here is sums
// and words; main.js draws them.

const TAU = Math.PI * 2
const [STARTS, PACES, PLACES] = [0.6180339887, 0.7548776662, 0.5698402909]
// Claps nearer than this add up as one sound does.
const TOGETHER_MS = 0.3
export const SLOWEST_MS = 2000

const upTo = (n) => Array.from({ length: n }, (_, i) => i)
const sum = (xs) => xs.reduce((a, b) => a + b, 0)

// One scattered number a voice, -1 to 1, evened out to nothing.
const evened = (voices, by) => {
  const spread = upTo(voices).map((v) => ((v + 1) * by) % 1)
  const mean = sum(spread) / voices
  return spread.map((s) => 2 * (s - mean))
}

// Where each voice stands from left to right, -1 to 1.
export const places = (voices) => evened(voices, PLACES)
  .map((x) => Math.min(1, Math.max(-1, x)))

// Every round, in order: how late each voice's clap is, in beats, and
// how far in step the round is, 0 to 1.
export const crowd = (rule) => {
  const { voices, rounds, scatter, pull, pace, lead, camps } = rule
  const turn = TAU * camps
  const own = evened(voices, PACES).map((x) => pace * x)
  const start = evened(voices, STARTS).map((x) => 0.5 * scatter * x)
  const agreed = (off) => {
    const s = sum(off.map((x) => Math.sin(turn * x))) / voices
    const c = sum(off.map((x) => Math.cos(turn * x))) / voices
    return { s, c, step: Math.hypot(s, c) }
  }
  const moved = (off, { s, c }) => off.map((x, v) => {
    const [sin, cos] = [Math.sin(turn * x), Math.cos(turn * x)]
    const drawn = (1 - lead) * (s * cos - c * sin) - lead * sin
    return x + own[v] + pull * drawn / turn
  })
  return upTo(rounds).reduce((made, _, k) => {
    const last = made[k - 1]
    const off = last ? moved(last.off, agreed(last.off)) : start
    return [...made, { off, step: agreed(off).step }]
  }, [])
}

// How loud each of a round's voices is, so that the round is about as
// loud scattered as it is in step.
export const share = (off, beatMs) => {
  const together = sum(off.flatMap((a) => off.map((b) =>
    Math.exp(-Math.abs(a - b) * beatMs / TOGETHER_MS))))
  return 1 / Math.sqrt(Math.max(together, off.length))
}

// Every clap as it is heard: when, in beats after the sound that set
// it off, and how loud on either side, 1 being as loud as that sound.
export const heard = (rounds, { beatMs, first, fall, width, gather }) =>
  rounds.flatMap(({ off, step }, k) => {
    const loud = 10 ** ((first + k * fall) / 20) * share(off, beatMs)
    const wide = width * (1 - gather * step)
    return places(off.length).map((place, voice) => {
      const lean = (place * wide + 1) * Math.PI / 4
      return {
        voice,
        round: k,
        at: k + 1 + off[voice],
        left: loud * Math.SQRT2 * Math.cos(lean),
        right: loud * Math.SQRT2 * Math.sin(lean)
      }
    })
  })

// The claps that fall within `by` beats of each other taken as one,
// as loud as all of them, so a round in step stands as tall as it is.
export const massed = (claps, by) => Object.values(
  claps.reduce((bins, clap) => {
    const bin = Math.round(clap.at / by)
    const was = bins[bin] ?? { at: bin * by, left: 0, right: 0 }
    return {
      ...bins,
      [bin]: {
        ...was, left: was.left + clap.left, right: was.right + clap.right
      }
    }
  }, {}))

const ORDINALS = ['1st', '2nd', '3rd']
export const ordinal = (n) => ORDINALS[n - 1] ?? `${n}th`

// In words, how it goes: whether they agree, and by which round.
const AGREED = 0.95
export const said = (rounds, camps) => {
  const steps = rounds.map((round) => round.step)
  const lastOut = steps.findLastIndex((step) => step < AGREED)
  const how = camps > 1 ? `in ${camps} camps` : 'in step'
  const [first, last] = [steps[0], steps.at(-1)]
  if (lastOut < 0) return `All ${how} from the start`
  if (lastOut < steps.length - 1) {
    return `All ${how} by the ${ordinal(lastOut + 2)}`
  }
  if (last < first - 0.05) return 'Falling out of step'
  return last > first + 0.1 ? 'Closing up, not yet in step' : 'Never in step'
}

// How loud the sound was `ago` ms before `now`, from what the page
// has seen of it: `[{ at, level }]`, oldest first.
export const levelAgo = (seen, now, ago) =>
  seen.findLast(({ at }) => at <= now - ago)?.level ?? 0
