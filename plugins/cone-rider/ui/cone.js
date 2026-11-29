// What Cone Rider's page works out for itself, to draw: how much the
// cone rings, where it is for each sample of the sound, how far each
// note moves it, and how far that bends what rides it. Each is held
// to the sound by a test in tests/sound.rs with the same numbers as
// ui/test.js.

// As src/lib.rs has it: the speed of sound, and the most throw.
export const SOUND = 343
export const MOST_THROW = 16

// The cone's ring as a Q, for Damping as a part from nought to one.
export const qOf = (damping) =>
  0.5 * 10 ** (1 - Math.min(Math.max(damping, 0), 1))

// Where the cone is for each of `samples` (the middle that pushes
// it), from -1 back to 1 out: the same state variable filter as
// kit_dsp::Svf's low output, then the suspension.
export const travel = (samples, rate, hz, q, push) => {
  const cut = Math.min(Math.max(hz, 10), rate * 0.49)
  const g = Math.tan(Math.PI * cut / rate)
  const k = 1 / Math.max(q, 0.05)
  const a1 = 1 / (1 + g * (g + k))
  const a2 = g * a1
  const a3 = g * a2
  const step = ([ic1, ic2], x) => {
    const v3 = x - ic2
    const v1 = a1 * ic1 + a2 * v3
    const v2 = ic2 + a2 * ic1 + a3 * v3
    return [[2 * v1 - ic1, 2 * v2 - ic2], Math.tanh(v2 * push)]
  }
  return samples.reduce(([state, out], x) => {
    const [next, at] = step(state, x)
    out.push(at)
    return [next, out]
  }, [[0, 0], []])[1]
}

// How far a steady note at `hz` of size `size` moves the cone, from
// nought to one: a mass on a spring at `cone` hertz, then the
// suspension.
export const reachAt = (hz, size, cone, q, push) => {
  const r = hz / cone
  const gain = 1 / Math.sqrt((1 - r * r) ** 2 + (r / q) ** 2)
  return Math.tanh(size * gain * push)
}

// How far, in cents either way, a note at `hz` moving the cone `reach`
// of a `throw` in centimetres bends what rides it.
export const centsAt = (hz, throw_, reach) => {
  const speed = 2 * Math.PI * hz * throw_ * 0.01 * reach
  return 1200 * Math.log2(1 + speed / SOUND)
}
