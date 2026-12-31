// What Elbow Room's page works out to draw: how rough partials are
// together (Rough Patch's sums, the kit's Ear), how wide a reading
// puts the sound, and a made-up phrase to draw before any sound comes.
// The same sums as kit/dsp/src/rub.rs and src/lib.rs, held to the
// same numbers by a test on each side.

// Sethares' fit of Plomp and Levelt's curve.
const [B1, B2, S1, S2, DSTAR] = [3.5, 5.75, 0.0207, 18.96, 0.24]

// Two pure tones as loud as each other where they rub most, against
// their power: a reading of one.
export const WORST = 0.09038726

// The top of From, To and the Rough meter, in percent.
export const RUB_TOP = 300

// How rough two pure tones are together.
export const pair = (f1, a1, f2, a2) => {
  const low = Math.min(f1, f2)
  const apart = Math.abs(f2 - f1)
  const s = DSTAR / (S1 * low + S2)
  return a1 * a2 * (Math.exp(-B1 * s * apart) - Math.exp(-B2 * s * apart))
}

const powerOf = (partials) =>
  partials.reduce((sum, [, a]) => sum + a * a, 0)

// Every pair of partials, each a pitch in Hz and an amplitude, with
// how much of the reading it makes, in percent.
export const pairs = (partials) => {
  const power = powerOf(partials)
  if (power <= 0) return []
  return partials.flatMap(([f1, a1], i) => partials.slice(i + 1)
    .map(([f2, a2], k) => ({
      one: i,
      other: i + 1 + k,
      rough: pair(f1, a1, f2, a2) / power / WORST * 100
    })))
}

// How rough a set of partials is, in percent of the worst pair.
export const roughness = (partials) =>
  pairs(partials).reduce((sum, { rough }) => sum + rough, 0)

// The partials as the page is told them, [hz, dB], as [hz, amplitude].
export const amplitudes = (told) =>
  told.map(([hz, db]) => [hz, Math.pow(10, db / 20)])

// How far from Smooth toward Rough a reading puts the sound, and how
// wide that is, from nought to one: as in src/lib.rs.
export const shareAt = (rub, from, to) => to > from
  ? Math.min(1, Math.max(0, (rub - from) / (to - from)))
  : (rub >= from ? 1 : 0)

export const widthAt = (smooth, rough, from, to, rub) => Math.min(1,
  Math.max(0, (smooth + (rough - smooth) * shareAt(rub, from, to)) / 100))

// A note of four harmonics, falling off as an organ's do, as [hz, dB].
const note = (midi) => [1, 2, 3, 4].map((k) =>
  [440 * Math.pow(2, (midi - 69) / 12) * k, -6 - 20 * Math.log10(k)])

// The phrase drawn with no sound: a lone note, a cluster, a fifth, then a
// semitone it ends on. Each is its notes and how long, in seconds.
export const PHRASE = [
  { notes: [60], secs: 1.0 },
  { notes: [60, 61, 62], secs: 1.1 },
  { notes: [60, 67], secs: 0.9 },
  { notes: [59, 60], secs: 1.0 }
]
export const PHRASE_SECS = PHRASE.reduce((sum, { secs }) => sum + secs, 0)

// The partials of one chord of the phrase, as [hz, dB].
export const chordOf = ({ notes }) => notes.flatMap(note)

// How often the phrase is read, a second.
export const STEPS = 30

// The phrase read as the plugin would read it, `STEPS` times a
// second: each moment's reading, eased by Rise and Fall, and how wide
// that puts the sound.
export const modelled = ({ smooth, rough, from, to, rise, fall }) => {
  const step = (ms) => Math.exp(-1000 / (Math.max(ms, 1) * STEPS))
  const nows = PHRASE.flatMap((chord) => {
    const rub = roughness(amplitudes(chordOf(chord)))
    return Array.from({ length: Math.round(chord.secs * STEPS) }, () => rub)
  })
  return nows.reduce((all, now) => {
    const was = all.at(-1)?.rub ?? 0
    const pole = step(now > was ? rise : fall)
    const rub = now + (was - now) * pole
    return [...all, { rub, width: widthAt(smooth, rough, from, to, rub) }]
  }, [])
}

// In words, how rough the sound reads.
export const roughSaid = (rub, from, to) => {
  const share = shareAt(rub, from, to)
  if (rub < 1) return 'Nothing rubs'
  if (share <= 0) return `The notes agree, ${Math.round(rub)}% rough`
  if (share >= 1) return `The notes rub hard, ${Math.round(rub)}% rough`
  return `The notes rub, ${Math.round(rub)}% rough`
}
