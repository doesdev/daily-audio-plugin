// Kit EQ's own presets: a place to start from, each made for one job.

// A band of a preset: its settings by name, for band `n` from 1.
const band = (n, settings) => Object.fromEntries(
  Object.entries({ on: 'On', ...settings })
    .map(([field, value]) => [`eq${n}_${field}`, value]))

// The bands given, numbered in their order.
const bands = (...all) =>
  Object.assign({}, ...all.map((settings, i) => band(i + 1, settings)))

const lowCut = (hz, slope, more) =>
  ({ shape: 'Low cut', hz, slope: `${slope} dB/oct`, ...more })
const highCut = (hz, slope, more) =>
  ({ shape: 'High cut', hz, slope: `${slope} dB/oct`, ...more })
const bell = (hz, gain, q, more) => ({ hz, gain, q, ...more })
const lowShelf = (hz, gain, more) =>
  ({ shape: 'Low shelf', hz, gain, ...more })
const highShelf = (hz, gain, more) =>
  ({ shape: 'High shelf', hz, gain, ...more })
// One that turns down as it gets loud there, wherever loud is: its
// threshold finds itself, and is this once a person takes hold of it.
const follows = (threshold, range, more) =>
  ({ follows: 'On', finds: 'On', threshold, range, ...more })

export const PRESETS = [
  {
    name: 'A low cut and some air',
    tags: ['Voice', 'Bright'],
    values: bands(lowCut(80, 24), highShelf(9000, 3))
  },
  {
    name: 'Less mud, more presence',
    tags: ['Mix'],
    values: bands(bell(280, -3, 1.2), bell(3200, 2.5, 0.9))
  },
  {
    name: 'The sides have no bass',
    tags: ['Wide', 'Mix'],
    values: bands(lowCut(160, 12, { place: 'Side' }))
  },
  {
    name: 'Tames a harsh top when it is loud',
    tags: ['Bright', 'Follows'],
    values: bands(bell(4500, 0, 2, follows(-32, -6)))
  },
  {
    name: 'A tilt toward the top',
    tags: ['Bright', 'Gentle'],
    values: bands({ shape: 'Tilt', hz: 1000, gain: 2 })
  },
  {
    name: 'Telephone',
    tags: ['Effect'],
    values: bands(lowCut(400, 36), highCut(3200, 36), bell(1500, 5, 1.5))
  },
  {
    name: 'A voice close up, not boomy',
    tags: ['Voice', 'Follows'],
    values: bands(
      lowCut(75, 18),
      lowShelf(190, 0, follows(-30, -6)),
      bell(420, -2, 1.4),
      bell(3600, 2, 0.8))
  },
  {
    name: 'Esses held down',
    tags: ['Voice', 'Follows'],
    values: bands(bell(7000, 0, 1.6, follows(-36, -9)))
  },
  {
    name: 'A kick with weight and a beater',
    tags: ['Drums', 'Bass'],
    values: bands(
      lowCut(28, 24), bell(62, 4, 1.4), bell(340, -5, 1.1), bell(4200, 3.5, 1))
  },
  {
    name: 'A snare with body and crack',
    tags: ['Drums'],
    values: bands(
      lowCut(90, 24), bell(195, 3, 1.6), bell(560, -3, 1.6), bell(5200, 3, 0.9))
  },
  {
    name: 'Overheads that are cymbals',
    tags: ['Drums', 'Bright'],
    values: bands(lowCut(260, 7), bell(1100, -2, 0.8), highShelf(10000, 2))
  },
  {
    name: 'A bass that is heard on small speakers',
    tags: ['Bass'],
    values: bands(lowCut(32, 18), bell(210, -2, 1.2), bell(850, 3.5, 0.9))
  },
  {
    name: 'A bass whose low notes are even',
    tags: ['Bass', 'Follows'],
    values: bands(bell(70, 0, 0.8, follows(-24, -6)))
  },
  {
    name: 'An acoustic guitar out of the way',
    tags: ['Guitar'],
    values: bands(lowCut(110, 12), bell(210, -3, 1.2), highShelf(8000, 2))
  },
  {
    name: 'A loud guitar kept in its place',
    tags: ['Guitar'],
    values: bands(lowCut(95, 18), bell(2600, 2, 0.9), highCut(9000, 12))
  },
  {
    name: 'A lean and no edge',
    tags: ['Gentle'],
    values: bands(lowCut(300, 6, { gentle: '3 dB/oct' }))
  },
  {
    name: 'What rings is held down',
    tags: ['Mix', 'Follows'],
    values: bands(
      bell(2200, 0, 0.4, follows(-30, -6, { stands: 'On', lean: 'On' })))
  },
  {
    name: 'An old passive box: up and cut at once',
    tags: ['Old units', 'Bass'],
    values: bands(
      lowShelf(60, 6, { curve: 'Passive', shelf: 1.2 }),
      highShelf(10000, 3, { curve: 'Passive' }))
  },
  {
    name: 'Two old passive boxes, one over the other',
    tags: ['Old units', 'Voice'],
    values: bands(
      bell(300, -3, 1, { curve: 'Passive' }),
      bell(5000, 4, 0.8, { curve: 'Passive' }),
      highShelf(12000, 2, { curve: 'Passive' }))
  },
  {
    name: 'A desk\'s channel, pushed',
    tags: ['Old units', 'Mix'],
    values: bands(
      lowCut(50, 18, { curve: 'Console' }),
      lowShelf(110, 4, { curve: 'Console' }),
      bell(3200, 3, 1, { curve: 'Console' }),
      highShelf(12000, 3, { curve: 'Console' }))
  },
  {
    name: 'Tone knobs, both up a little',
    tags: ['Old units', 'Gentle'],
    values: bands(
      lowShelf(100, 2.5, { curve: 'Feedback' }),
      highShelf(8000, 2.5, { curve: 'Feedback' }))
  },
  {
    name: 'A later desk, broad at both ends',
    tags: ['Old units', 'Mix'],
    values: bands(
      lowShelf(90, 3, { unit: 'Broad' }),
      bell(380, -3, 1.6, { unit: 'Steady' }),
      bell(3600, 2.5, 1.2, { unit: 'Steady' }),
      highShelf(9000, 3, { unit: 'Broad' }))
  },
  {
    name: 'Air that goes on rising',
    tags: ['Old units', 'Bright'],
    values: bands(highShelf(15000, 4, { unit: 'Sliding' }))
  },
  {
    name: 'Air that only lifts',
    tags: ['Old units', 'Bright'],
    values: bands(highShelf(20000, 7, { further: 'Lifting' }))
  },
  {
    name: 'A little at both ends, never steep',
    tags: ['Old units', 'Mix'],
    values: bands(
      lowShelf(70, 2.5, { further: 'Opened' }),
      bell(420, -2, 0.9, { further: 'Opened' }),
      highShelf(12000, 2.5, { further: 'Opened' }))
  },
  {
    name: 'A desk channel, on a mix',
    tags: ['Old units', 'Mix'],
    values: bands(
      lowCut(27, 18, { further: 'Channel' }),
      lowShelf(56, 2.5, { further: 'Channel' }),
      bell(330, -2, 0.5, { further: 'Channel' }),
      highShelf(10000, 2.5, { further: 'Channel' }),
      highCut(18000, 18, { further: 'Channel' }))
  },
  {
    name: 'A desk channel\'s peaks, on a drum bus',
    tags: ['Old units', 'Drums'],
    values: bands(
      lowCut(27, 18, { further: 'Channel' }),
      lowShelf(56, 5, { further: 'Channel', shelf: 2 }),
      bell(390, -4, 0.79, { further: 'Channel' }),
      bell(4700, 3, 0.6, { further: 'Channel' }),
      highShelf(10000, 4, { further: 'Channel', shelf: 2 }))
  },
  {
    name: 'Two broad shelves for a master',
    tags: ['Mix', 'Gentle'],
    values: bands(
      lowCut(18, 12),
      lowShelf(210, 1, { slope: '6 dB/oct' }),
      highShelf(3300, 1, { slope: '6 dB/oct' }))
  },
  {
    name: 'A master, the top linear and the bottom not',
    tags: ['Mix', 'Gentle'],
    values: {
      ...bands(lowCut(24, 24), lowShelf(90, 1), highShelf(11000, 1.5)),
      eq_phase: 'Linear',
      eq_length: '40 ms',
      eq_linear_from: '1 kHz'
    }
  },
  {
    name: 'Nothing over 16 kHz',
    tags: ['Effect'],
    values: bands(highCut(16000, 96, { wall: 'On' }))
  },
  {
    name: 'Next door',
    tags: ['Effect'],
    values: bands(highCut(380, 18), bell(110, 4, 1.4), lowCut(45, 12))
  },
  {
    name: 'A pocket radio',
    tags: ['Effect'],
    values: bands(
      lowCut(520, 24), bell(1900, 6, 2.2), bell(950, -4, 2), highCut(4800, 24))
  }
]
