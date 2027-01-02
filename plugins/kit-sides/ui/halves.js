// What Kit Sides' picture says of the middle and the sides: how loud
// each came in, how loud it goes out, and which settings are why.

// The levels are drawn down to this.
const FLOOR = -60

// A meter's 0 to 1 as dB, the way the kit's meters run: -60 to 0.
export const dbOf = (fraction) => FLOOR * (1 - fraction)

export const said = (fraction) => {
  if (fraction <= 0) return 'silent'
  const db = dbOf(fraction)
  // Over full scale it is how far over that matters, as the kit's own
  // meters say it.
  return db >= 0.05 ? `+${db.toFixed(1)} dB` : `${Math.round(db) || 0} dB`
}

// How loud a half goes out, in words, or that it is not heard. Of a
// half that did not come in there is nothing to say.
export const outSaid = (came, goes) => {
  if (came <= 0) return ''
  return goes <= 0 ? 'not heard' : `${said(goes)} going out`
}

// Whether each half goes out at another level than it came in, by what
// is set. Told from the settings and not from the two levels: those
// are peaks, and a hair between them would have the words come and go.
export const changed = (set) => {
  const {
    balance, listen, sides_from: from, sides_taken: taken,
    sides_makeup: makeup, output, bypass
  } = set
  const on = bypass < 0.5
  const guarded = from > 0 && taken > 0
  const made = guarded && makeup > 0
  return {
    mid: on && (balance > 0 || listen === 2 || output !== 0 || made),
    side: on && (balance < 0 || listen === 1 || output !== 0 || guarded)
  }
}

// Which halves the setting being dragged shapes: those are purple.
export const heldBy = (key) => {
  const both = ['balance', 'listen', 'output'].includes(key)
  const guard = ['sides_from', 'sides_slope', 'sides_taken'].includes(key)
  return { mid: both || key === 'sides_makeup', side: both || guard }
}
