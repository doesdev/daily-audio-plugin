// What At Odds' page works out for itself: how a pitch and a partner
// are sent in a meter, how roughly two partials beat, how far out a
// rub takes a partial, and the partials drawn when no sound is
// playing. `pitchFraction`, `partnerOf`, `spacedRub` and `outFor` are
// the sums the plugin uses (src/lib.rs, src/odds.rs), held to the
// same numbers by a test on each side.

export const MOST_SHOWN = 12

// A meter's pitch runs from 40 Hz over seven octaves.
export const PITCH_LOW = 40
export const PITCH_OCTAVES = 7

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

export const pitchFraction = (hz) =>
  clamp(Math.log2(Math.max(hz, 1e-9) / PITCH_LOW) / PITCH_OCTAVES, 0, 1)

export const hzOf = (fraction) => PITCH_LOW * 2 ** (fraction * PITCH_OCTAVES)

// A partner is sent as (index + 1) / MOST_SHOWN, and none as nought.
export const partnerOf = (fraction) => {
  const index = Math.round(fraction * MOST_SHOWN) - 1
  return index >= 0 ? index : null
}

// Sethares' fit of Plomp and Levelt's curve, as the kit has it.
const [B1, B2, S1, S2, DSTAR] = [3.5, 5.75, 0.0207, 18.96, 0.24]
const WORST = 0.09038726

// How roughly two partials as loud as each other beat at `f1` and
// `f2` Hz, from nought to one at the spacing where they rub most.
export const spacedRub = (f1, f2) => {
  const low = Math.min(f1, f2)
  const apart = Math.abs(f2 - f1)
  const s = DSTAR / (S1 * low + S2)
  const pair = Math.exp(-B1 * s * apart) - Math.exp(-B2 * s * apart)
  return clamp(pair / (2 * WORST), 0, 1)
}

// How far out a rub takes a partial, nought to one.
export const outFor = (rub, from, to) => {
  if (to <= from) return rub >= from && rub > 0 ? 1 : 0
  return clamp((rub - from) / (to - from), 0, 1)
}

// The partials the plugin sends, lowest first: those whose size says
// one is there, each with where it stands (-1 left to 1 right), and
// the index of the one it rubs with most, among those heard.
export const heardPartials = (meters) => {
  const heard = meters
    .map((m, index) => ({ ...m, index }))
    .filter(({ size }) => size > 0)
  const at = new Map(heard.map(({ index }, i) => [index, i]))
  return heard.map(({ place, pitch, size, with: partner }) => {
    const index = partnerOf(partner)
    return {
      hz: hzOf(pitch),
      across: place * 2 - 1,
      size,
      partner: index === null || !at.has(index) ? null : at.get(index)
    }
  })
}

// What is drawn with no sound: a minor second and the tone over it at
// A4, a fifth below them and an octave above, each with nothing to
// rub against but its neighbour, put where the settings would put
// them. `across` is where each is drawn, Apart and all.
const EXAMPLE = [293.66, 440, 466.16, 493.88, 880]

export const examplePartials = ({ apart, from, to }) => {
  const rubs = EXAMPLE.map((hz, i) => EXAMPLE
    .map((other, j) => (i === j ? [-1, 0] : [j, spacedRub(hz, other)]))
    .reduce((best, next) => (next[1] > best[1] ? next : best), [-1, 0]))
  // The lower of each pair to the left, the next to the right, and so
  // on up, as the plugin would choose them one after another.
  return EXAMPLE.map((hz, i) => {
    const [partner, rub] = rubs[i]
    const out = outFor(rub, from, to)
    const side = i % 2 === 1 ? -1 : 1
    return {
      hz,
      across: side * out * apart,
      size: 0.7,
      partner: rub >= from && rub > 0 ? partner : null
    }
  })
}
