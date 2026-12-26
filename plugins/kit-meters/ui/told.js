// What Kit Meters' picture says of its readings, in words.

// A meter's share back as the reading it was sent for; nought is
// nothing at all.
export const reading = (share, from, to) =>
  share <= 0 ? null : from + share * (to - from)

export const said = (value, unit, places = 1) =>
  value === null ? 'Nothing yet' : `${value.toFixed(places)} ${unit}`

// The highest a reading has been since the count began. Of none there
// is nothing to say: the reading beside it says so already.
export const highestSaid = (value) =>
  value === null ? '' : `highest ${value.toFixed(1)}`

// How far off the target a reading is, in words.
export const against = (value, target) => {
  if (value === null) return ''
  const off = value - target
  if (Math.abs(off) < 0.5) return 'on target'
  return `${Math.abs(off).toFixed(1)} ${off > 0 ? 'over' : 'under'}`
}
