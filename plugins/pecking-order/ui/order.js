// Pecking Order's page works out who stands where by the rule the
// sound does, held to it by the same numbers in tests/sound.rs
// (`the_line_is_by_height_and_ties_stay_as_played` and
// `the_places_last_as_the_rhythm_says`). Everything here is sums and
// words; main.js draws them.

export const MOST_NOTES = 8
export const [PITCH, BRIGHT, LOUD, LENGTH] = [0, 1, 2, 3]
export const [UP, DOWN, TURN] = [0, 1, 2]
export const [PLAYED, EVEN, OWN] = [0, 1, 2]

// The notes in line, as indexes into them as played: the lowest
// first, or with `down` the highest. Ties stay as they were played.
export const linedUp = (heights, down) => heights
  .map((_, i) => i)
  .sort((a, b) => (down ? heights[b] - heights[a] : heights[a] - heights[b]) ||
    a - b)

// How long each place in the answer lasts.
export const slots = (rhythm, gaps, longs, line) => {
  const whole = gaps.reduce((a, b) => a + b, 0)
  return line.map((played, place) => {
    if (rhythm === EVEN) return whole / gaps.length
    return rhythm === OWN ? longs[played] : gaps[place]
  })
}

const startsOf = (widths) => widths.map((_, i) =>
  widths.slice(0, i).reduce((a, b) => a + b, 0))

// The phrase as played and as answered, each note with when it starts
// and how long it sounds as shares of the phrase, and how high it
// stands among the others, 0 to 1.
export const laidOut = (phrase, { direction, rhythm, keep, fan }) => {
  const { heights, gaps, longs, turned } = phrase
  const n = heights.length
  const down = direction === DOWN || (direction === TURN && turned)
  const [low, high] = [Math.min(...heights), Math.max(...heights)]
  const up = (h) => (high - low < 1e-6 ? 0.5 : (h - low) / (high - low))
  const line = linedUp(heights, down)
  const places = slots(rhythm, gaps, longs, line)
  const [from, to] = [startsOf(gaps), startsOf(places)]
  return {
    played: heights.map((h, i) =>
      ({ note: i, at: from[i], long: longs[i], up: up(h) })),
    answered: line.map((note, place) => ({
      note,
      at: to[place],
      long: Math.min(longs[note], places[place] * keep),
      up: up(heights[note]),
      // Where it stands across the field, -1 to 1.
      lean: n < 2
        ? 0
        : fan * (2 * (down ? n - 1 - place : place) / (n - 1) - 1)
    }))
  }
}

// The phrase last answered, from the meters, or null before there has
// been one. `of` reads a meter by its key.
export const phraseOf = (of) => {
  const count = Math.round(of('count') * MOST_NOTES)
  if (!count) return null
  const row = (letter) => Array.from({ length: count }, (_, i) =>
    of(`${letter}${i + 1}`))
  return {
    heights: row('h'),
    gaps: row('g'),
    longs: row('l'),
    turned: of('turned') > 0.5,
    sounding: Math.round(of('sounding') * (MOST_NOTES + 1)) - 1
  }
}

const hzOf = (height) => 20 * Math.pow(1000, height)
const heightOf = (hz) => Math.log(hz / 20) / Math.log(1000)
const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B']

export const noteName = (hz) => {
  const key = Math.round(69 + 12 * Math.log2(hz / 440))
  return `${NAMES[((key % 12) + 12) % 12]}${Math.floor(key / 12) - 1}`
}

const saysHz = (hz) => (hz < 1000
  ? `${Math.round(hz)} Hz`
  : `${(hz / 1000).toFixed(1)} kHz`)

// What a note measures, in words: the inverse of `height` in
// src/phrase.rs. Over 1.5 kHz no pitch is read, so what is there is
// the middle of a spectrum and no note.
export const measured = (order, height) => {
  if (order === LOUD) return `${Math.round(height * 60 - 60)} dB`
  if (order === LENGTH) {
    const ms = 10 * Math.pow(800, height)
    return ms < 1000 ? `${Math.round(ms)} ms` : `${(ms / 1000).toFixed(1)} s`
  }
  const hz = hzOf(height)
  return order === PITCH && hz < 1500 ? noteName(hz) : saysHz(hz)
}

const ENDS = [
  ['Lowest', 'highest'], ['Dullest', 'brightest'],
  ['Softest', 'loudest'], ['Shortest', 'longest']
]

// The order in words.
export const said = (order, direction) => {
  const [low, high] = ENDS[order]
  const flip = (a, b) =>
    `${b[0].toUpperCase()}${b.slice(1)} to ${a.toLowerCase()}`
  if (direction === DOWN) return flip(low, high)
  return `${low} to ${high}${direction === TURN ? ', then back' : ''}`
}

// A phrase to show while nothing has been played, by each order: five
// notes of a tune, each with a pitch, a brightness, a loudness and a
// length of its own, as many of them as Notes asks for.
const TUNE = [
  [329.6, 900, -14, 0.34], [220, 1500, -9, 0.2], [440, 700, -20, 0.5],
  [261.6, 2600, -12, 0.16], [523.3, 1200, -24, 0.4], [196, 500, -16, 0.28],
  [392, 2000, -11, 0.22], [293.7, 1000, -18, 0.6]
]
const BEATS = [1, 1, 2, 1, 1, 2, 1, 1]

export const modelled = (order, count) => {
  const notes = TUNE.slice(0, count)
  const beats = BEATS.slice(0, count)
  const whole = beats.reduce((a, b) => a + b, 0)
  const gaps = beats.map((b) => b / whole)
  // A beat is 0.3 s.
  const longs = notes.map((n, i) =>
    Math.min(gaps[i] * 0.92, n[3] / (0.3 * whole)))
  const heights = notes.map(([hz, bright, db, secs]) => [
    heightOf(hz), heightOf(bright), 1 + db / 60,
    Math.log(secs / 0.01) / Math.log(800)
  ][order])
  return { heights, gaps, longs, turned: false, sounding: -1 }
}
