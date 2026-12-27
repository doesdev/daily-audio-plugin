// What Brimful's picture says in words: how loud it is, and the ceiling.

// A share of a span back as its reading; nought is nothing at all.
export const readingOf = (share, [from, to]) =>
  share > 0 ? from + share * (to - from) : null

// A target as it is set: whole, or to the half.
const aim = (target) =>
  Number.isInteger(target) ? `${target}` : target.toFixed(1)

// The integrated loudness against the target, in words.
export const against = (integrated, target) => {
  const off = integrated - target
  if (Math.abs(off) < 0.05) return `on ${aim(target)}`
  return `${Math.abs(off).toFixed(1)} ${off > 0 ? 'over' : 'under'} ` +
    aim(target)
}

// The loudness lane's words on the right, longest first: a reader
// takes the longest that fits.
export const loudSaid = ({ integrated, range, peak }, target) => {
  if (integrated === null) return ['Nothing counted yet']
  const said = `${integrated.toFixed(1)} integrated, ` +
    `${against(integrated, target)}, range ${(range ?? 0).toFixed(1)} LU`
  const least = `${integrated.toFixed(1)} integrated`
  if (peak === null) return [said, least]
  const peaked = `${said}, true peak ${peak.toFixed(1)}`
  // The peak to loudness ratio: how far the one stands over the other.
  const plr = `PLR ${(peak - integrated).toFixed(1)}`
  return [`${peaked}, ${plr}`, peaked, said, least]
}

// The words on the ceiling before how it is held, longest first: what
// it takes now, where it is, what it holds by and the word length. The
// first that leaves room is the one said, and room is counted as if it
// always took something, so they do not change as it does.
export const ceilingSaid = ({ now, db, truePeak, bits }) => {
  const taking = now === null ? '' : `${now.toFixed(1)} dB off now; `
  const at = `${db.toFixed(1)} dB`
  const by = `${at}, ${truePeak ? 'true peak' : 'by the sample'}`
  return [
    ...(bits ? [`${taking}${by}, dithered to ${bits}`] : []),
    ...(bits ? [`${taking}${by}, ${bits}`] : []),
    `${taking}${by}`, `${taking}${at}`, at
  ].map((words) => `${words}; `)
}
