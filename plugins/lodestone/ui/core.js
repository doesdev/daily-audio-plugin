// What Lodestone's page works out for itself, to draw: what a hit
// leaves in the core, how the memory is written over, and how the
// memory meter reads. Each is held to the sound by a test in
// tests/sound.rs with the same numbers as ui/test.js.

// As src/lib.rs has it: the most a hit can lean the core, on the
// core's own scale.
export const MOST_SCAR = 1

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// What the core keeps when a hit that would leave `hit` lands on a
// core holding `was`: a harder hit writes over, a softer one the same
// way leaves it, a softer one the other way pulls it back.
export const written = (was, hit) => {
  if (Math.abs(hit) >= Math.abs(was)) return hit
  if (hit * was >= 0) return was
  return was + (hit - was) * Math.abs(hit) / Math.abs(was)
}

// What a hit that swung the core as far as `reach` leaves at Memory
// `memory`, 0 to 1.
export const leftBy = (reach, memory) =>
  Math.sign(reach) * Math.tanh(Math.abs(reach)) * memory * MOST_SCAR

// The memory meter's reading for a lean, and the lean for a reading.
export const scarFraction = (lean) => clamp(0.5 + 0.5 * lean / MOST_SCAR, 0, 1)
export const leanOf = (fraction) => (fraction - 0.5) * 2 * MOST_SCAR

// As src/lib.rs has it: how fast a full level sound wipes the memory
// at Wipe 100%, a second.
export const WIPE_RATE = 40

// What is left of a memory `kept` after `seconds` of a sound at level
// `body` (a gain), at Wipe `wipe` (0 to 1) and Hold `hold` seconds.
export const wipedAfter = (kept, seconds, wipe, body, hold) =>
  kept * Math.exp(-(wipe * wipe * WIPE_RATE * body + 1 / hold) * seconds)

// The story the picture tells with the settings as they are: a hard
// hit, a note that rings and dies, a rest, and a softer hit the other
// way. Each step is [seconds from the start, what is kept then], and
// `sound` is how loud the story is at each step, for drawing under it.
export const STORY = { seconds: 4, hit: 0.3, ring: 1.5, rest: 2.8 }

export const story = ({ memory, wipe, hold }, steps = 200) => {
  const { seconds, hit, ring, rest } = STORY
  const dt = seconds / steps
  const loud = (t) => {
    if (t >= hit && t < hit + ring) return 0.35 * Math.exp(-(t - hit) * 1.6)
    return 0
  }
  const walk = (i, kept, out) => {
    if (i > steps) return out
    const t = i * dt
    const struck = (at, reach) => t >= at && t - dt < at
      ? written(kept, leftBy(reach, memory))
      : null
    const now = struck(hit, 1.5) ?? struck(rest, -0.15) ??
      wipedAfter(kept, i ? dt : 0, wipe, loud(t), hold)
    return walk(i + 1, now, [...out, { t, kept: now, sound: loud(t) }])
  }
  return walk(0, 0, [])
}
