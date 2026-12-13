// Cleave's page works out what each side gives a harmonic of the note,
// and reads how loud each harmonic is in what comes out, to draw
// them. `sidesAt` and `noteFraction` are held to the same numbers as
// the sound (tests/sound.rs): change one and change the other.

// The notes listened for, as src/lib.rs has them.
export const LOWEST_HZ = 82.4
export const HIGHEST_HZ = 1200

// A pitch as a fraction from the lowest to the highest, in octaves:
// the Note meter's scale.
export const noteFraction = (hz) => Math.min(1, Math.max(0,
  Math.log2(hz / LOWEST_HZ) / Math.log2(HIGHEST_HZ / LOWEST_HZ)))

// The pitch a Note meter's fraction stands for.
export const hzOf = (fraction) =>
  LOWEST_HZ * Math.pow(HIGHEST_HZ / LOWEST_HZ, fraction)

// What each side gives a tone at `ratio` times the note, as
// `[left, right]`: the middle plus or less itself half a period late,
// as far as `split` and `parted` (each 0 to 1) reach.
export const sidesAt = (ratio, split, parted, evensLeft) => {
  const reach = split * parted * (evensLeft ? 1 : -1)
  const turn = Math.PI * ratio
  const [re, im] = [reach * Math.cos(turn), -reach * Math.sin(turn)]
  return [Math.hypot(1 + re, im), Math.hypot(1 - re, im)]
}

// The note drawn while nothing plays: every harmonic there, each as
// loud as one over its number to the 1.2, as the demos' notes are.
export const modelLevel = (k) => 1 / Math.pow(k, 1.2)

// How loud the tone at `hz` is in `samples` at `rate`, as an
// amplitude: one bin of a transform under a Hann window, so a
// harmonic is read apart from its neighbours.
export const amplitudeAt = (samples, rate, hz) => {
  const n = samples.length
  if (n < 2) return 0
  const [re, im, weight] = samples.reduce(([re, im, weight], x, i) => {
    const w = 0.5 - 0.5 * Math.cos(2 * Math.PI * i / (n - 1))
    const a = 2 * Math.PI * hz * i / rate
    return [re + x * w * Math.cos(a), im + x * w * Math.sin(a), weight + w]
  }, [0, 0, 0])
  return 2 * Math.hypot(re, im) / weight
}

// A gain in dB, never under `floor`.
export const dbOf = (gain, floor) =>
  Math.max(floor, 20 * Math.log10(Math.max(gain, 1e-9)))
