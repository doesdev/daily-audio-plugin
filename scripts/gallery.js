// `npm run gallery`: the kit's own pictures. The gallery
// (kit/ui/gallery) is the kit's page over a made-up plugin, with every
// control on it. Its scenes become docs/images/kit/NAME.png in both
// themes, so a change to the kit is looked at before it is committed.
// The kit's tests drive the same pages.

import {
  cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync
} from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { EQ_SHAPES } from '../kit/ui/kit.js'
import { eachAlone } from './lib/browser.js'
import { ROOT } from './lib/plugins.js'
import { crowded, openScene, unhelped, writeScene } from './shots.js'

const UI = join(ROOT, 'kit', 'ui')
export const SIZE = [820, 536]

// A setting's row as the host would send it.
const range = (id, key, title, [lo, hi, rest], unit, about, more = {}) => ({
  id,
  key,
  title,
  short: title,
  about,
  group: '',
  kind: 'range',
  lo,
  hi,
  skew: 1,
  step: 0,
  steps: 0,
  decimals: 0,
  unit,
  default: (rest - lo) / (hi - lo),
  ...more
})

const list = (id, key, title, choices, about) => ({
  id,
  key,
  title,
  short: title,
  about,
  group: '',
  kind: 'list',
  choices,
  steps: choices.length - 1,
  default: 0
})

export const PARAMS = [
  range(0, 'drive', 'Drive', [0, 36, 12], 'dB',
    'How hard the signal is pushed into the shaper', { decimals: 1 }),
  range(1, 'tone', 'Tone', [200, 16000, 6000], 'Hz',
    'Where the top rolls off: everything above this is turned down, ' +
    'gently at first and then more steeply, which takes the edge off ' +
    'what the shaper adds and is a good deal more to say than fits in ' +
    'two lines at the size the rest of the page is set in'),
  range(2, 'mix', 'Mix', [0, 100, 100], '%', 'How much of it is the effect'),
  range(3, 'output', 'Output', [-24, 12, 0], 'dB',
    'Level after everything else', { decimals: 1 }),
  list(4, 'shape', 'Shape', ['Soft', 'Hard', 'Fold'], 'The bend'),
  list(5, 'bypass', 'Bypass', ['Off', 'On'], 'Passes the sound unchanged'),
  range(6, 'mid', 'Mid', [0, 100, 50], '%', 'How much of the middle'),
  range(7, 'side', 'Side', [0, 100, 50], '%', 'How much of the sides'),
  range(8, 'low', 'Low', [20, 2020, 220], 'Hz', 'Where the band starts'),
  range(9, 'high', 'High', [20, 2020, 1220], 'Hz', 'Where the band ends'),
  range(10, 'left', 'Attack, left', [0, 100, 12], 'ms', 'Left attack'),
  range(11, 'right', 'Attack, right', [0, 100, 14], 'ms', 'Right attack'),
  range(12, 'cutoff', 'Cutoff', [0, 100, 60], '%', 'Where the filter closes'),
  range(13, 'resonance', 'Resonance', [0, 100, 35], '%', 'The bump there'),
  range(14, 'feed', 'Send', [-60, 0, -18], 'dB', 'How much goes to the echo'),
  list(15, 'mode', 'Mode', [
    'Ionian', 'Dorian', 'Phrygian', 'Lydian', 'Mixolydian', 'Aeolian'
  ], 'The scale notes are held to'),
  list(16, 'freeze', 'Freeze', ['Off', 'On'], 'Holds what is sounding'),
  list(28, 'key', 'Sidechain', ['Off', 'On'],
    'Follows the track routed to the sidechain'),
  // What goes with a sidechain, as kit::key_of and the three after
  // it have them.
  list(70, 'key_of', 'Part followed', ['Stereo', 'Middle', 'Sides'],
    'Which part of what it follows the effect listens to'),
  range(71, 'key_from', 'Followed from', [20, 20000, 20], 'Hz',
    'Under this the effect does not listen', { skew: 4 }),
  range(72, 'key_to', 'Followed to', [20, 20000, 20000], 'Hz',
    'Over this the effect does not listen', { skew: 4 }),
  list(73, 'key_hear', 'Hear followed', ['Off', 'On'],
    'Plays what the effect follows, in place of what it makes'),
  list(144, 'rests', 'In rests', ['Keep', 'Held', 'Moving'],
    'What a rest does to it'),
  list(94, 'hears', 'Hears', ['One note', 'Chords'],
    'What must stand still'),
  list(95, 'struck', 'Struck again', ['Holds on', '12 dB', '6 dB', '3 dB'],
    'How much louder a note must come to start again on its pitch'),
  list(17, 'match', 'Match', ['Off', 'On'],
    'Holds how loud it goes out to how loud it came in'),
  range(18, 'balance', 'Balance', [-100, 100, 0], '%',
    'Toward the middle or the sides: the other is turned down'),
  list(19, 'listen', 'Listen', ['Both', 'Mid', 'Side'],
    'Hear both, the middle alone, or the sides alone'),
range(20, 'tube_bias', 'Bias', [-100, 100, 0], '%',
    'Where on its curve the valve rests'),
  range(21, 'tube_grid', 'Grid', [0, 100, 0], '%',
    'How suddenly the top half gives out'),
  range(22, 'tube_sag', 'Sag', [0, 100, 0], '%',
    'How far a held loud sound eases back'),
  range(23, 'tube_glow', 'Glow', [0, 100, 0], '%',
    'How high the harmonics it adds sit'),
  {
    ...range(44, 'sides_from', 'Sides from', [0, 300, 0], 'Hz',
      'Below this the sides are taken away', { step: 5, steps: 60 }),
    floor: 'Off'
  },
  list(91, 'sides_slope', 'Sides slope', [
    '12 dB/oct', '24 dB/oct', '48 dB/oct'
  ], 'How fast the sides fall away below Sides from'),
  range(92, 'sides_makeup', 'Sides makeup', [0, 200, 0], '%',
    'How much of the bass taken from the sides goes into the middle'),
  range(923, 'sides_taken', 'Sides taken', [0, 100, 100], '%',
    'How much of the bass on the sides is taken', { step: 1, steps: 100 }),
  {
    ...range(924, 'sides_higher', 'Sides from, higher', [0, 20000, 0], 'Hz',
      'Sides from, for a corner over 300 Hz', { skew: 4, step: 10, steps: 2000 }),
    floor: 'Off'
  },
  // A mix by band: the count, five borders and six mixes, as
  // kit::band_count and the eleven after it have them.
  range(50, 'bands', 'Bands', [1, 6, 1], '', 'How many bands the Mix is set by',
    { step: 1, steps: 5 }),
  ...[120, 500, 2000, 6000, 12000].map((hz, k) => ({
    ...range(51 + k, `border_${k + 1}`, `Border ${k + 1}`, [25, 20000, 25], 'Hz',
      'Where one band of the Mix ends and the next begins', { skew: 3, step: 1 }),
    default: Math.pow((hz - 25) / 19975, 1 / 3)
  })),
  ...[1, 2, 3, 4, 5, 6].map((n) => range(55 + n, `mix_${n}`, `Band ${n} mix`,
    [0, 100, 100], '%', 'How much of this band is the effect')),
  list(925, 'band_split', 'Band split', ['Linear phase', 'No latency'],
    'How the bands of the Mix are told apart'),
  range(42, 'gain_in', 'Input', [-24, 24, 0], 'dB',
    'How hard the sound is pushed in', { decimals: 1 }),
  { ...list(43, 'level_link', 'Link levels', ['Off', 'On'],
    'Input and output move as one'), default: 1 },
  list(40, 'oversampling', 'Oversampling',
    ['Auto', 'Off', '2x', '4x', '8x', '16x'], 'The rate the bend runs at'),
  list(93, 'filters', 'Filters', ['In step', 'Least delay'],
    'What the bend runs between while playing'),
  list(90, 'played', 'When playing', ['Light', 'As rendered'],
    'What you hear while playing'),
  list(41, 'render', 'When rendering',
    ['Best', 'As playing', 'Off', '2x', '4x', '8x', '16x'],
    'What a render to a file gets'),
  { ...list(29, 'tube_stage', 'Stage', ['Triode', 'Strapped', 'Pentode'],
    'How the valve is wired'), default: 1 },
  range(30, 'tube_bloom', 'Bloom', [0, 100, 0], '%',
    'How far a loud sound pushes the valve off its rest'),
  range(31, 'tube_feedback', 'Feedback', [0, 100, 0], '%',
    'How much the stage holds itself straight'),
  range(140, 'coil_drive', 'Drive', [0, 100, 0], '%',
    'How hard the sound is pushed into the coil\'s core'),
  range(141, 'coil_size', 'Size', [20, 1000, 100], 'Hz',
    'The pitch at which a full level fills the coil'),
  range(142, 'coil_iron', 'Iron', [0, 100, 0], '%',
    'From nickel to steel'),
  range(143, 'coil_share', 'Share', [0, 100, 100], '%',
    'How much of one core the bands are wound on'),
  range(24, 'iron_drive', 'Drive', [0, 100, 0], '%',
    'How hard the sound is pushed into the core'),
  range(25, 'iron_size', 'Size', [20, 1000, 60], 'Hz',
    'The note at which a full level fills the core'),
  range(26, 'iron_material', 'Iron', [0, 100, 0], '%',
    'From nickel to steel'),
  range(32, 'iron_source', 'Source', [0, 100, 0], '%',
    'How much what feeds it resists'),
  range(27, 'iron_grip', 'Grip', [0, 100, 0], '%',
    'A standing current in a gapped core'),
  range(33, 'iron_top', 'Top', [0, 100, 0], '%',
    'How far down the windings\' resonance comes'),
  range(34, 'iron_ring', 'Ring', [0, 100, 20], '%',
    'How little the load damps that resonance')
]

// The kit's equaliser as `kit::eq_bands` lists it, eight bands of it,
// and the four settings of the whole. It starts as the curve the
// boards were drawn with: a low cut on the sides, two bells, a bell
// in the middle that follows the level, and a high shelf.
const EQ_START = [
  { on: 1, shape: 3, hz: 45, slope: 18, place: 4 },
  { on: 1, hz: 220, gain: -4, q: 1.4 },
  { on: 1, hz: 2400, gain: 6, q: 1.2 },
  { on: 1, hz: 6200, gain: 0, q: 3, place: 3, follows: 1, range: -9 },
  { on: 1, shape: 2, hz: 11000, gain: 4 }
]
const onOff = ['Off', 'On']
const eqRows = (first, bands, set = 'eq') => Array.from({ length: bands }, (_, n) => {
  const start = (set === 'eq' ? EQ_START[n] : null) ?? {}
  const id = (k) => first + n * 20 + k
  const key = (field) => `${set}${n + 1}_${field}`
  const eq = (row, plain) => {
    const at = plain ?? row.rest
    const norm = row.kind === 'list'
      ? at / row.steps
      : Math.pow((at - row.lo) / (row.hi - row.lo), 1 / row.skew)
    return { ...row, group: 'Equaliser', default: norm }
  }
  const num = (k, field, short, span, unit, more = {}) => eq({
    ...range(id(k), key(field), `Band ${n + 1} ${short.toLowerCase()}`,
      span, unit, `The band's ${short.toLowerCase()}`, more),
    short,
    rest: span[2]
  }, start[field])
  const pick = (k, field, short, choices, rest = 0) => eq({
    ...list(id(k), key(field), `Band ${n + 1} ${short.toLowerCase()}`,
      choices, `The band's ${short.toLowerCase()}`),
    short,
    rest
  }, start[field])
  return [
    pick(0, 'on', 'Band', onOff),
    pick(1, 'shape', 'Shape', [
      'Bell', 'Low shelf', 'High shelf', 'Low cut', 'High cut', 'Notch',
      'Band pass', 'Tilt', 'All pass'
    ]),
    num(2, 'hz', 'Frequency', [10, 30000, 1000], 'Hz',
      { skew: 4, step: 0.1, steps: 299900 }),
    num(3, 'gain', 'Gain', [-30, 30, 0], 'dB',
      { decimals: 1, step: 0.1, steps: 600 }),
    num(4, 'q', 'Width', [0.1, 40, 0.71], 'Q',
      { skew: 3, decimals: 2, step: 0.01, steps: 3990 }),
    pick(5, 'slope', 'Slope', Array.from({ length: 91 }, (_, i) =>
      `${i + 6} dB/oct`), 6),
    pick(6, 'place', 'Part', ['Both', 'Left', 'Right', 'Mid', 'Side']),
    pick(7, 'follows', 'Follows level', onOff),
    num(8, 'threshold', 'Threshold', [-80, 12, -30], 'dB', { decimals: 1 }),
    num(9, 'range', 'Range', [-30, 30, -6], 'dB', { decimals: 1 }),
    num(10, 'reach', 'Reach', [1, 40, 12], 'dB', { decimals: 1 }),
    num(11, 'attack', 'Attack', [0.1, 500, 10], 'ms',
      { skew: 3, decimals: 1, step: 0.1, steps: 4999 }),
    num(12, 'release', 'Release', [1, 5000, 150], 'ms',
      { skew: 3, step: 1, steps: 4999 }),
    pick(13, 'below', 'Moves when', ['Over', 'Under']),
    pick(14, 'relative', 'Against the whole sound', onOff),
    pick(15, 'keyed', 'Key', onOff),
    pick(16, 'bypass', 'Bypass', onOff)
  ]
}).flat()

export // The octaves a sound is told in, by their keys' ends and their names.
const HEARD_IN = [['31', '31 Hz'], ['63', '63 Hz'], ['125', '125 Hz'],
  ['250', '250 Hz'], ['500', '500 Hz'], ['1k', '1 kHz'], ['2k', '2 kHz'],
  ['4k', '4 kHz'], ['8k', '8 kHz'], ['16k', '16 kHz']]
const EQ_PARAMS = [
  ...eqRows(200, 8),
  // As kit::auto_gain_of has them, for the two after these.
  list(1331, 'pre_auto_gain', 'Before, auto gain', ['Off', 'On'],
    'Turns what this equaliser gives by as much as its bands make it ' +
    'louder or quieter'),
  list(1332, 'post_auto_gain', 'After, auto gain', ['Off', 'On'],
    'Turns what this equaliser gives by as much as its bands make it ' +
    'louder or quieter'),
  // Two more, either side of the made-up plugin, as kit::EqSet's
  // Before and After have them.
  ...eqRows(600, 2, 'pre'),
  ...eqRows(700, 2, 'post'),
  // The kit's own in front of what is followed, which follows no
  // level itself (`kit::KEY_BANDS`).
  ...eqRows(1000, 6, 'key').filter(({ key }) =>
    /_(on|shape|hz|gain|q|slope|place)$/.test(key)),
  // And what came after them: one side alone, and a wall for each.
  list(1200, 'key_side', 'Side followed', ['Both', 'Left', 'Right'],
    'The left or the right alone is followed, in place of the part chosen'),
  ...Array.from({ length: 6 }, (_, n) => ({
    ...list(1201 + n, `key${n + 1}_wall`, `Followed, band ${n + 1} wall`,
      ['Off', 'On'], 'A cut falls as steeply as can be'),
    short: 'Wall'
  })),
  { ...list(400, 'eq_phase', 'Phase', ['As filters', 'Analog', 'Linear'],
    'As filters there is no latency, unless bands hear ahead. Analog, the ' +
    'top is turned in time as well as in level as an analog equaliser ' +
    'would, 64 samples late. ' +
    'Linear, every pitch is equally late'), default: 1 },
  { ...list(401, 'eq_length', 'Linear length',
    ['40 ms', '85 ms', '170 ms', '340 ms', '680 ms'],
    'How late it is. Longer, and narrow bands are right further down'), short: 'Length', default: 0.25 },
  list(1458, 'eq_longest', 'Longest linear length', ['Off', 'On'],
    'Linear phase is 1.5 seconds late, whatever Linear length says, and ' +
    'right for the lowest and narrowest bands'),
  list(1460, 'eq_mixed_length', 'Mixed length',
    ['As linear', '1 ms', '2 ms', '5 ms', '10 ms', '20 ms'],
    'How late a mixed phase is. The higher Linear from is, the shorter it ' +
    'can be'),
  list(1440, 'eq_linear_from', 'Linear from',
    ['All', '250 Hz', '500 Hz', '1 kHz', '2 kHz', '4 kHz', '8 kHz'],
    'Which bands it is for. One an octave lower turns time as an analog ' +
    'equaliser would, with nothing before its sound'),
  // Each band says for itself whether it is linear as it follows
  // the level, as kit::eq_linears has them.
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(410 + n, `eq${n + 1}_linear`, `Band ${n + 1} linear`,
      ['Off', 'On'], 'In linear phase, this band is linear too as it ' +
      'follows the level'),
    short: 'Linear',
    default: n === 3 ? 1 : 0
  })),
  // And what came after them, as kit::eq_mores and kit::auto_gain have
  // it.
  ...Array.from({ length: 8 }, (_, n) => [
    {
      ...list(1300 + n * 3, `eq${n + 1}_wall`, `Band ${n + 1} wall`,
        ['Off', 'On'], 'A cut falls as steeply as can be'),
      short: 'Wall'
    },
    {
      ...list(1301 + n * 3, `eq${n + 1}_straight`,
        `Band ${n + 1} straight line`, ['Off', 'On'],
        'A tilt is one straight line across the whole range'),
      short: 'Straight'
    },
    {
      ...range(1302 + n * 3, `eq${n + 1}_shelf`,
        `Band ${n + 1} shelf width`, [0.2, 2, 0.71], 'Q',
        'How narrow the bend of a 12 dB an octave shelf is',
        { skew: 2, decimals: 2, step: 0.01, steps: 180, group: 'Equaliser' }),
      default: Math.sqrt(0.51 / 1.8),
      short: 'Width'
    }
  ]).flat(),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(1340 + n, `eq${n + 1}_stands`, `Band ${n + 1} stands out`,
      ['Off', 'On'], 'This band turns only the pitches in it that stand ' +
      'out from what is round them'),
    short: 'Stands out'
  })),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...range(1350 + n, `eq${n + 1}_spread`, `Band ${n + 1} spread`,
      [0, 2, 0], 'oct', 'How much of what is round a pitch that stands out ' +
      'is turned with it',
      { decimals: 2, step: 0.05, steps: 40, group: 'Equaliser' }),
    short: 'Spread'
  })),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(1360 + n, `eq${n + 1}_lean`, `Band ${n + 1} highs sooner`,
      ['Off', 'On'], 'The threshold falls 3 dB an octave'),
    short: 'Highs sooner'
  })),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...range(1490 + n, `eq${n + 1}_sudden`, `Band ${n + 1} only hits`,
      [0, 100, 0], '%', 'How much it goes by what has just begun'),
    short: 'Only hits'
  })),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(1450 + n, `eq${n + 1}_finds`, `Band ${n + 1} finds its threshold`,
      ['Off', 'On'], 'The threshold follows what this band hears'),
    short: 'Keeps finding'
  })),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(1370 + n, `eq${n + 1}_stands_key`,
      `Band ${n + 1} stands out by the key`,
      ['Off', 'On'], 'Goes by the sidechain'),
    short: 'Key'
  })),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(1380 + n, `eq${n + 1}_flat`, `Band ${n + 1} flat top`,
      ['Off', 'On'], 'A bell is level across its top'),
    short: 'Flat top'
  })),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(1390 + n, `eq${n + 1}_narrows`, `Band ${n + 1} narrows with gain`,
      ['Off', 'On'], 'A bell is wide for a little gain and narrow for a lot'),
    short: 'Narrows'
  })),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(1410 + n, `eq${n + 1}_curve`, `Band ${n + 1} curve`,
      ['Clean', 'Passive', 'Feedback', 'Console'],
      'Whose circuit a shelf is. Passive: an old passive equaliser\'s, ' +
      'reaching further the less it is turned, and Width turns up its cut ' +
      'for a dip past a lift. A bell of one is broadest turned some of the ' +
      'way. Feedback: an old tone control\'s. Console: an old desk\'s, for ' +
      'a bell too, which narrows as it goes further, and for a low cut. ' +
      'Each has its own slope'),
    short: 'Curve'
  })),
  ...Array.from({ length: 8 }, (_, n) => {
    const [id, key, said] = [1600 + n * 5, `eq${n + 1}_ear`, `Band ${n + 1}`]
    return [
      {
        ...list(id, key, `${said} listens elsewhere`,
          ['Where it is', 'Elsewhere'],
          'The band goes by how loud the sound is at another pitch'),
        short: 'Listens'
      },
      {
        ...range(id + 1, `${key}_hz`, `${said} listens at`,
          [10, 30000, 1000], 'Hz', 'The pitch it listens round'),
        skew: 4,
        default: (990 / 29990) ** (1 / 4),
        short: 'Listens at'
      },
      {
        ...range(id + 2, `${key}_q`, `${said} listening width`,
          [0.1, 40, 1], 'Q', 'How narrow what it hears there is'),
        skew: 3,
        default: (0.9 / 39.9) ** (1 / 3),
        decimals: 2,
        short: 'Width'
      },
      {
        ...list(id + 3, `${key}_place`, `${said} listens to`,
          ['As the band', 'Both', 'Left', 'Right', 'Mid', 'Side'],
          'The part of the sound it goes by'),
        short: 'Listens to'
      },
      {
        ...range(id + 4, `${key}_share`, `${said} share of the whole sound`,
          [0, 100, 100], '%', 'How much of the whole sound is taken off'),
        short: 'Whole sound'
      }
    ]
  }).flat(),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(1470 + n, `eq${n + 1}_unit`, `Band ${n + 1} other unit`,
      ['As its curve', 'Steady', 'Broad', 'Sliding'],
      'Another old unit\'s curve for a shelf or a bell, in place of the ' +
      'one Curve says'),
    short: 'Unit'
  })),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(1430 + n, `eq${n + 1}_further`, `Band ${n + 1} further unit`,
      ['As its unit', 'Lifting', 'Opened', 'Channel',
        ...[1, 2, 3, 4].map((k) => `Kept for later ${k}`)],
      'A further old unit\'s curve, in place of those Curve and Unit say'),
    short: 'Further unit'
  })),
  ...Array.from({ length: 8 }, (_, n) => ({
    ...list(1420 + n, `eq${n + 1}_gentle`, `Band ${n + 1} gentler slope`,
      ['As its slope', '5 dB/oct', '4 dB/oct', '3 dB/oct', '2 dB/oct',
        '1 dB/oct'],
      'A slope under 6 dB an octave, for a cut, a shelf or a tilt, in ' +
      'place of the one Slope says'),
    short: 'Gentler'
  })),
  {
    ...list(1400, 'eq_steep', 'Steep shelves', ['Off', 'On'],
      'Shelves are as steep as their slopes say'),
    short: 'Steep'
  },
  list(1330, 'auto_gain', 'Auto gain', ['Off', 'On'],
    'Turns the sound by as much as the bands make it louder or quieter, ' +
    'worked out from the bands as they are set'),
  // As kit::auto_gain_heard has them.
  ...HEARD_IN.map((at, k) => range(1800 + k, `heard_${at[0]}`,
    `Sound at ${at[1]}`, [-60, 20, 0], 'dB',
    'How much more there is here than music has on average, in the sound ' +
    'Auto gain goes by. By this sound sets it', { decimals: 1 })),
  ...HEARD_IN.map((at, k) => range(1810 + k, `heard_mid_${at[0]}`,
    `Middle at ${at[1]}`, [0, 100, 80], '%',
    'How much of what is here is in the middle, in the sound Auto gain ' +
    'goes by. By this sound sets it')),
  {
    ...range(1461, 'eq_scale', 'Gain scale', [-100, 200, 100], '%',
      'Turns the gain of every band up or down at once: at 50% each does ' +
      'half of what it is set to, at 0 nothing, and under 0 the opposite'),
    short: 'Scale'
  },
  range(1462, 'pan', 'Pan', [-100, 100, 0], '%',
    'Toward the left or the right: the other side is turned down'),
  list(1463, 'polarity', 'Invert', ['Off', 'On'],
    'Turns what goes out upside down'),
  { ...list(404, 'eq_render', 'When rendering', ['Best', 'As playing'],
    'What a render to a file gets. Best: in linear phase every band ' +
    'that follows the level is linear too, where the parts allow, and ' +
    'it is no later; as filters, at 44.1 and 48 kHz, the bands run at ' +
    'twice the rate, where their curves are truer at the top, 53 ' +
    'samples late'), default: 0 },
  { ...list(1459, 'eq_render_length', 'Linear length when rendering',
    ['As set', '170 ms', '340 ms', '680 ms', '1.5 s'],
    'How late it is in a render at Best, where Length is shorter. The ' +
    'bass of the file can differ from what you hear'),
  short: 'Length of a render' },
  { ...list(405, 'eq_resolution', 'Stands out resolution',
    ['Quick', 'Even', 'Fine'],
    'How finely bands that turn what stands out take the sound apart. ' +
    'Fine tells close notes apart and is later. Quick is sooner and ' +
    'catches short low notes'), short: 'What stands out', default: 0.5 },
  { ...list(403, 'eq_ahead', 'Hears ahead',
    ['Nothing', '5 ms', '10 ms', '20 ms'],
    'How far ahead bands that follow the level listen, so they have moved by ' +
    'the time a hit is heard. As filters, the sound is later by as much'), short: 'They hear ahead by', default: 2 / 3 }
]
PARAMS.push(...EQ_PARAMS)

// What the kit puts after every plugin's own settings (`kit::send`).
PARAMS.push(
  list(900, 'send', 'Send', ['Off', 'On'],
    'Sends this plugin\'s sound for any other of ours to take as its sidechain'),
  range(901, 'send_level', 'Send level', [-24, 24, 0], 'dB',
    'How loud it is sent. What you hear is not changed', { decimals: 1 }),
  range(902, 'send_mix', 'Send mix', [0, 100, 100], '%',
    'What is sent: the sound that came in, what the plugin makes of it, ' +
    'or between'),
  ...PARAMS.filter(({ key }) => /^(bands|border_\d|mix_\d)$/.test(key))
    .map((row, k) => ({
      ...row, id: 903 + k, key: `send_${row.key}`, title: `Send ${row.title}`
    })),
  list(920, 'key_sent', 'Sidechain source', ['Routed', 'Sent'],
    'Whether the sidechain is the track the host routes or one sent by ' +
    'another of our plugins'),
  list(921, 'key_wait', 'Wait for a sent sidechain',
    ['Never', 'In a render', 'Always'],
    'Holds the sound back until what is sent is there, so the two are on ' +
    'time whichever the host runs first. The host is told how long'),
  range(922, 'key_taken', 'Sidechain level', [-24, 24, 0], 'dB',
    'How loud the sidechain is taken, wherever it comes from. What you ' +
    'hear is not changed, but for the sidechain itself while you listen ' +
    'to it', { decimals: 1 })
)

// Whose sound goes where, as `bridge::sends` tells it.
export const SENDS = {
  type: 'sends',
  called: '',
  track: 'Drum Bus',
  sending: true,
  shut: false,
  takers: [
    { called: '', track: 'Bass', name: 'Undertow' },
    { called: '', track: 'Keys', name: 'Stillroom' }
  ],
  taken: [{
    called: '', track: '', name: '', uid: '0', id: '0', stands: 'unset', late: 0
  }],
  offered: [
    { uid: '11', id: '501', called: 'The kick', track: 'Kick', name: 'Kit Send' },
    { uid: '12', id: '502', called: '', track: 'Snare', name: 'Kit Send' },
    { uid: '13', id: '0', called: '', track: 'Bass', name: 'Kit Iron' }
  ],
  made: {
    notes: '1',
    lengths: Array.from({ length: 9 }, (_, i) => `${10 + 10 * i}%`),
    pulses: ['1 bar', '1/2', '1/4D', '1/4', '1/4, off the beat', '1/4T', '1/8D',
      '1/8', '1/8T', '1/16', '1/16T'].map((name, i) => (
      { name, ids: Array.from({ length: 9 }, (_, l) => `${16 + 11 * l + i}`) }))
  }
}
export const TAKEN = {
  ...SENDS,
  taken: [{
    called: 'The kick',
    track: 'Kick',
    name: 'Kit Send',
    uid: '11',
    id: '501',
    stands: 'taking',
    late: 1.3
  }]
}

// The same with a pulse chosen, which no plugin sends.
const PULSED = {
  ...SENDS,
  taken: [{
    called: 'Pulse, 1/4',
    track: '',
    name: '',
    uid: '30',
    id: '30',
    stands: 'taking',
    late: 0,
    made: true
  }]
}

const text = (row, norm) => row.kind === 'list'
  ? row.choices[Math.round(norm * row.steps)]
  : row.floor && norm <= 0
    ? row.floor
    : `${(row.lo + Math.pow(norm, row.group === 'Equaliser' ? row.skew : 1) *
      (row.hi - row.lo)).toFixed(row.decimals)} ${row.unit}`

// How far each of the eight bands has moved: the fourth, which
// follows the level, is 5.2 dB down.
const EQ_MOVED = Array.from({ length: 8 }, (_, n) =>
  [`eq${n + 1}_moved`, n === 3 ? 0.5 - 5.2 / 60 : 0.5])

// What songs used, as `songs::list` tells it: this plugin's own with
// their settings, another's in words.
const NOW = Date.now() / 1000
const HOUR = 60 * 60
const used = (song, channel, name, hours, moved, values, plugin = 'Gallery') => ({
  id: `${song}/${channel}/${name}.vstpreset`,
  song,
  channel,
  name,
  plugin,
  moved,
  at: NOW - hours * HOUR,
  values: values || null
})
// Four other instances as the host tells of them: who they are, and
// then what each has to set and where it stands. The last has not
// answered.
const ranged = (key, title, lo, hi, unit, more = {}) => ({
  key,
  title,
  group: '',
  kind: 'range',
  lo,
  hi,
  step: 0,
  skew: 1,
  decimals: 1,
  unit,
  default: 0,
  floor: '',
  ...more
})
const KITS_OWN = [
  ranged('mix', 'Mix', 0, 100, '%', { group: 'Mix', decimals: 0, default: 100 }),
  ranged('output', 'Output', -24, 24, 'dB', { group: 'Output' }),
  {
    key: 'bypass',
    title: 'Bypass',
    group: 'Output',
    kind: 'list',
    choices: ['Off', 'On'],
    default: 0,
    floor: ''
  }
]
const OUT = [{ key: 'level', title: 'Level', group: '', kind: 'level' }]
const wearing = (list) => ({
  own: list.length, rows: [...list, ...KITS_OWN], meters: OUT
})
export const OTHERS = {
  links: {
    type: 'links',
    me: '9',
    groups: {},
    peers: [
      {
        uid: '1',
        name: 'Undertow',
        track: 'Bass',
        order: 3,
        colour: '#4f8fd8',
        keys: {}
      },
      {
        uid: '2',
        name: 'Undertow',
        track: 'Drum Bus',
        order: 1,
        colour: '#d8864f',
        keys: {}
      },
      { uid: '3', name: 'Aftersound', track: 'Keys', order: 6, keys: {} },
      { uid: '4', name: 'Kit Limiter', keys: {} }
    ]
  },
  told: {
    type: 'others',
    list: [
      {
        uid: '1',
        ...wearing([
          ranged('drive', 'Drive', 0, 24, 'dB'),
          ranged('tone', 'Tone', -100, 100, '%', { decimals: 0 }),
          ranged('sub', 'Sub', 0, 100, '%', { decimals: 0 })
        ]),
        values: [0.5, 0.35, 0.8, 1, 0.5, 0],
        levels: [0.42]
      },
      {
        uid: '2',
        ...wearing([
          ranged('drive', 'Drive', 0, 24, 'dB'),
          ranged('tone', 'Tone', -100, 100, '%', { decimals: 0 }),
          ranged('sub', 'Sub', 0, 100, '%', { decimals: 0 })
        ]),
        values: [0.25, 0.6, 0.1, 0.7, 0.5, 1],
        levels: [0.8]
      },
      {
        uid: '3',
        ...wearing([
          ranged('time', 'Time', 0, 2000, 'ms', { decimals: 0 }),
          ranged('feedback', 'Feedback', 0, 100, '%', { decimals: 0 }),
          ranged('low', 'Low cut', 20, 2000, 'Hz', { decimals: 0, skew: 3 }),
          ranged('width', 'Width', 0, 200, '%', { decimals: 0 }),
          {
            key: 'kind',
            title: 'Kind',
            group: '',
            kind: 'list',
            choices: ['Tape', 'Clean', 'Dirt'],
            default: 0,
            floor: ''
          }
        ]),
        values: [0.2, 0.45, 0.4, 0.5, 0.5, 0.3, 0.5, 0],
        levels: [0.2]
      }
    ]
  }
}

// The same with how each sounds, an equaliser among them.
const glance = (lift, tilt) => Array.from({ length: 30 }, (_, i) =>
  Math.round(lift - tilt * i - 9 * Math.abs(Math.sin(i * 1.7))))
const listed = (key, choices) =>
  ({ key, title: key, group: '', kind: 'list', choices, default: 0, floor: '' })
const bandRows = (n) => [
  listed(`eq${n}_on`, ['Off', 'On']),
  listed(`eq${n}_shape`, EQ_SHAPES),
  ranged(`eq${n}_hz`, `Band ${n}`, 10, 30000, 'Hz', { decimals: 0, skew: 4 }),
  ranged(`eq${n}_gain`, 'Gain', -30, 30, 'dB'),
  ranged(`eq${n}_q`, 'Width', 0.1, 40, 'Q', { skew: 3 }),
  listed(`eq${n}_slope`,
    Array.from({ length: 91 }, (_, i) => `${i + 6} dB/oct`))
]
export const HEARD = {
  links: {
    ...OTHERS.links,
    peers: [
      ...OTHERS.links.peers.slice(0, 3),
      {
        uid: '5',
        name: 'Kit EQ',
        track: 'Voice',
        order: 4,
        colour: '#d8864f',
        keys: {}
      }
    ]
  },
  told: {
    type: 'others',
    list: [
      ...OTHERS.told.list.map((one, i) => ({
        ...one, heard: [glance(-14 - 9 * i, 1.6), glance(-10 - 9 * i, 1.4)]
      })),
      {
        uid: '5',
        ...wearing([...bandRows(1), ...bandRows(2)]),
        values: [
          1, 3 / (EQ_SHAPES.length - 1), 0.29, 0.5, 0.26, 2 / 15,
          1, 0, 0.577, 0.66, 0.3, 1 / 15,
          1, 0.5, 0
        ],
        levels: [0.6],
        heard: [glance(-20, 0.8), glance(-17, 0.6)]
      }
    ]
  }
}

export const SONGS = {
  type: 'songs',
  dir: 'C:/Songs',
  back: false,
  list: [
    used('Slow Water', 'Bass', 'Gallery', 3, 'Drive 27 dB, Tone 40%',
      { drive: 0.75, tone: 0.4 }),
    used('Slow Water', 'Bass', 'Kit EQ', 3, 'Low cut 40 Hz, Bell 2.1 dB', null,
      'Kit EQ'),
    used('Slow Water', 'Drums', 'Gallery', 3, 'Mix 35%', { mix: 0.35 }),
    used('Slow Water', 'Drums', 'Gallery 2', 3, '', {}),
    used('Slow Water', 'Old Pad', 'Gallery', 90, 'Drive 9 dB', { drive: 0.25 }),
    used('Glass Hour', 'Master', 'Gallery', 24 * 40, 'Drive 3 dB, Output 1 dB',
      { drive: 0.08, output: 0.54 }),
    used('Glass Hour', 'Master', 'Kit Limiter', 24 * 40,
      'Gain 4.5 dB, Ceiling -1 dB', null, 'Kit Limiter')
  ]
}
// Where a person's own presets are files, which is where songs are
// kept too.
export const FILES = { type: 'presets', list: [], dir: 'C:/Presets' }

export const hello = (levels = [0.8, 0.6]) => ({
  type: 'hello',
  version: 1,
  name: 'Gallery',
  vendor: 'Daily Audio Plugin',
  build: '0.0.0',
  size: SIZE,
  params: PARAMS,
  meters: [
    { key: 'level', title: 'Level', short: 'Out', meter: 'level' },
    { key: 'input', title: 'Input', short: 'In', meter: 'level' },
    ...EQ_MOVED.map(([key]) =>
      ({ key, title: 'Moved', short: 'Moved', meter: 'fraction' }))
  ],
  values: PARAMS.map((row) => row.default),
  texts: PARAMS.map((row) => text(row, row.default)),
  levels: [...levels, ...EQ_MOVED.map(([, level]) => level)],
  levelTexts: [
    ...levels.map((level) => `${Math.round(level * 60 - 60)} dB`),
    ...EQ_MOVED.map(() => '')
  ]
})

// Runs `fn` with the gallery on disk as a plugin's page would be.
export const withGallery = async (fn) => {
  const site = mkdtempSync(join(tmpdir(), 'kit-gallery-'))
  try {
    mkdirSync(join(site, 'kit'))
    const files = [
      'kit.js', 'limit.js', 'sound-file.js', 'sound.js', 'tone.js', 'page.css', 'kit.css',
      'look.css', 'fonts.css'
    ]
    files.forEach((file) =>
      cpSync(join(UI, file), join(site, 'kit', file)))
    cpSync(join(UI, 'index.html'), join(site, 'index.html'))
    cpSync(join(UI, 'gallery', 'main.js'), join(site, 'main.js'))
    writeFileSync(join(site, 'style.css'), '')
    return await fn(site)
  } finally {
    rmSync(site, { recursive: true, force: true })
  }
}

// A tab on one page of the gallery, its steps run.
export const openGallery = (browser, site, scene) => {
  // A page laid out for a size of its own says so with `size`.
  const size = scene.size ?? SIZE
  const said = { ...hello(scene.levels), size }
  const url = writeScene(site, scene.name, said, scene.theme)
  return openScene(browser, `${url}?page=${scene.page ?? 'main'}`, scene, size)
}

// A sound as the side says it (`kit_sound::Sounds`): a struck glass,
// and the kit's own.
export const GLASS = {
  id: 'glass',
  name: 'Glass',
  seconds: 1.5,
  pitched: true,
  root: 812,
  ring: 1.8,
  explained: 0.999,
  modes: [
    [1, 1, 1], [1.004, 0.6, 0.95], [2.331, 0.6, 0.61], [4.144, 0.4, 0.39],
    [6.392, 0.25, 0.22], [9.004, 0.15, 0.14]
  ],
  shape: Array.from({ length: 160 }, (_, i) =>
    Math.exp(-i / 42) * (0.86 + 0.14 * Math.cos(i / 4.5)))
}
// One cut out of a file of ten seconds: eight taps of a glass, the
// second of them played.
export const FILED = {
  ...GLASS,
  id: 'taps',
  name: 'Taps on a glass',
  file: {
    seconds: 10,
    from: 2,
    long: 1.5,
    beside: {
      at: 3, many: 41, last: 'Taps on a cup.wav', next: 'Taps on a tin.wav'
    },
    shape: Array.from({ length: 960 }, (_, i) => {
      const at = (i / 96 + 0.55) % 1.27
      return Math.exp(-at * 4) * (0.55 + 0.4 * Math.sin(i / 130) ** 2)
    })
  }
}
// Its second tap looked at four times as close, as the side draws it.
export const CLOSER = {
  type: 'side',
  data: {
    sound: {
      look: {
        from: 2.0625,
        long: 2.5,
        shape: Array.from({ length: 960 }, (_, i) => {
          const seconds = 2.0625 + i / 384
          const at = (seconds + 0.55) % 1.27
          return Math.exp(-at * 4) * (0.55 + 0.4 * Math.sin(seconds) ** 2) *
            (0.7 + 0.3 * Math.abs(Math.sin(i / 3)))
        })
      }
    }
  }
}
export const soundTold = (more = {}) => ['tell', {
  type: 'side',
  data: {
    sound: {
      now: null,
      busy: false,
      starters: ['Glass', 'Gong', 'Wood', 'String', 'Voice', 'Snare']
        .map((name) => ({ id: name.toLowerCase(), name })),
      ...more
    }
  }
}]

// Ten seconds of a loud drum into a limiter, as a host says them, a
// reading every 47 ms: what comes in on the input's meter and what goes
// on, held at -6 dB, on the level's.
export const LIMITED = [['told', Array.from({ length: 214 }, (_, i) => {
  const hit = 0.98 - (i % 11) * 0.028 - (i % 44 > 32 ? 0.05 : 0)
  const levels = [Math.min(hit, 0.9), hit]
  const levelTexts = levels.map((level) => `${Math.round(level * 60 - 60)} dB`)
  return { type: 'meters', at: i * 47, levels, levelTexts }
})]]

const DRIVE = '[data-key="drive"]'
// The equaliser's page is laid out larger, as its boards are.
const EQ_SIZE = [960, 640]

const KEY_BANDED = [
  ['set', 'key1_shape', 3], ['set', 'key1_hz', 90], ['set', 'key1_slope', 90],
  ['set', 'key1_on', 1],
  ['set', 'key2_hz', 2600], ['set', 'key2_gain', 9], ['set', 'key2_q', 1.4],
  ['set', 'key2_on', 1]
]
const KEY_WALLED = [
  ['set', 'key1_on', 1],
  ['set', 'key1_shape', 3],
  ['set', 'key1_hz', 60],
  ['set', 'key1_wall', 1]
]

export const SCENES = [
  { name: 'main' },
  // A wordmark and a transport beside the kit's own tools want a
  // wider window than a daily plugin's.
  { name: 'product', page: 'product', size: EQ_SIZE },
  // The kit's tools on a page a product brings, and what they open.
  { name: 'placed', page: 'placed', size: EQ_SIZE },
  {
    name: 'placed-settings',
    page: 'placed',
    size: EQ_SIZE,
    steps: [['click', '.kit-settings'], ['away']]
  },
  {
    name: 'placed-presets',
    page: 'placed',
    size: EQ_SIZE,
    steps: [['click', '.kit-preset'], ['away']]
  },
  // Two tasks a tab apart, and a slider with its number out.
  {
    name: 'tasks',
    page: 'product',
    size: EQ_SIZE,
    steps: [
      ['click', { sel: '.kit-starts', text: 'Go through it' }],
      ['wait', 400],
      ['away']
    ]
  },
  {
    name: 'slider',
    page: 'lists',
    steps: [['hover', '.kit-slider-track']]
  },
  {
    name: 'task',
    page: 'product',
    size: EQ_SIZE,
    steps: [['click', { sel: '.kit-starts', text: 'Edit notes' }], ['away']]
  },
  {
    name: 'rows',
    page: 'product',
    size: EQ_SIZE,
    steps: [['click', { sel: '.kit-starts', text: 'More' }], ['away']]
  },
  // Two of them moved since the preset, each with its way back.
  {
    name: 'rows-changed',
    page: 'product',
    size: EQ_SIZE,
    steps: [
      ['click', { sel: '.kit-starts', text: 'More' }],
      ['slide', '.kit-drawer [data-key="resonance"] .kit-slider-track', 40],
      ['slide', '.kit-drawer [data-key="low"] .kit-slider-track', -10],
      ['away']
    ]
  },
  {
    name: 'own-rows',
    page: 'product',
    size: EQ_SIZE,
    steps: [
      ['click', { sel: '.kit-starts', text: 'More' }],
      ['click', { sel: '.kit-drawer-tab', text: 'Takes' }],
      ['away']
    ]
  },
  {
    name: 'own-more',
    page: 'product',
    size: EQ_SIZE,
    steps: [
      ['click', { sel: '.kit-starts', text: 'More' }],
      ['click', { sel: '.kit-drawer-tab', text: 'Takes' }],
      ['click', '.kit-own-line:nth-child(2) .kit-own-more'],
      ['away']
    ]
  },
  {
    name: 'eq',
    page: 'eq',
    size: EQ_SIZE,
    steps: [['sound', 0.3, 0.13], ['away']]
  },
  {
    // The picture as large as the window, its numbers small under it.
    name: 'eq-full',
    page: 'eq',
    size: EQ_SIZE,
    steps: [['sound', 0.3, 0.13], ['click', '.kit-eq-grow'], ['away']]
  },
  {
    name: 'eq-held',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['sound', 0.3, 0.13],
      ['pressAt', '.kit-eq-picture', [0.693, 0.357], 0, 0]
    ]
  },
  {
    name: 'eq-level',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['sound', 0.3, 0.13],
      ['clickAt', '.kit-eq-picture', [0.83, 0.5]],
      ['click', { sel: '.kit-eq-row .kit-option', text: 'Level' }],
      ['away']
    ]
  },
  {
    name: 'eq-bands',
    page: 'eq',
    size: EQ_SIZE,
    steps: [['click', '.kit-eq-row .kit-eq-select'], ['away']]
  },
  {
    name: 'eq-part',
    page: 'eq',
    size: EQ_SIZE,
    steps: [['click', '.kit-eq-row .kit-eq-select:last-child'], ['away']]
  },
  // A box being drawn round some of the bands.
  {
    name: 'eq-box',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['sound', 0.3, 0.13],
      ['pressAt', '.kit-eq-picture', [0.25, 0.12], 490, 170]
    ]
  },
  // And those in it moved together.
  {
    name: 'eq-several',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['sound', 0.3, 0.13],
      ['boxAt', '.kit-eq-picture', [0.25, 0.12], 490, 170],
      ['pressAt', '.kit-eq-picture', [0.693, 0.357], 24, -24]
    ]
  },
  // Its peaks marked, to put a band on one, with the sound held still.
  {
    name: 'eq-peaks',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['sound', 0.3, 0.13],
      ['click', { sel: '.kit-eq-words button', text: 'Grab a peak' }],
      ['away']
    ]
  },
  // A band that goes by the sidechain, with the sound of that as a line.
  {
    name: 'eq-key',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['set', 'eq4_keyed', 1],
      ['sound', 0.3, 0.13, undefined, { followed: true }],
      ['clickAt', '.kit-eq-picture', [0.83, 0.5]],
      ['click', { sel: '.kit-eq-words button', text: 'Freeze' }],
      ['away']
    ]
  },
  // Another plugin's sound over this one, and lit where the two are
  // about as loud; and the list it is chosen from.
  {
    name: 'eq-beside',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['tell', OTHERS.links],
      ['sound', 0.3, 0.13, undefined, { beside: '1' }],
      ['away']
    ]
  },
  {
    name: 'eq-besides',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['tell', OTHERS.links],
      ['sound', 0.3, 0.13, undefined, { beside: ['1', '2', '3'] }],
      ['away']
    ]
  },
  {
    name: 'eq-beside-list',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['tell', OTHERS.links],
      ['sound', 0.3, 0.13, undefined, { beside: '1' }],
      ['click', { sel: '.kit-eq-words button', text: 'Another track' }]
    ]
  },
  // A tone being matched to what is on the sidechain: what is asked, and
  // the bands that come nearest, before they are placed. And then placed.
  ...['eq-tone', 'eq-toned'].map((name) => ({
    name,
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['click', { sel: '.kit-eq-words button', text: 'Match tone' }],
      ['click', { sel: '.kit-eq-heard .kit-option', text: 'Sidechain' }],
      ['sound', 0.3, 0.13, undefined, { seconds: 4.5, followed: true }],
      ['click', { sel: '.kit-eq-heard .kit-option', text: 'Sidechain' }],
      ...(name === 'eq-toned' ? [['click', '.kit-eq-place']] : []),
      ['away']
    ]
  })),
  // A bell with a flat top, whose slope is steeper than it can have.
  {
    name: 'eq-flat',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['set', 'eq2_flat', 1],
      ['set', 'eq2_slope', 90],
      ['set', 'eq2_gain', -8],
      ['set', 'eq2_q', 0.9],
      ['click', '.kit-eq-round[aria-label="The band after"]'],
      ['sound', 0.3, 0.13],
      ['away']
    ]
  },
  // A cut that is a wall, a tilt in a straight line, and a shelf with a
  // width of its own, each with what is said of it.
  ...[['eq-wall', 1], ['eq-straight', 2], ['eq-shelf', 5]].map(([name, n]) => ({
    name,
    page: 'gained',
    size: EQ_SIZE,
    steps: [
      ['set', 'auto_gain', 1],
      ['set', 'eq1_wall', 1],
      ['set', 'eq2_shape', 7],
      ['set', 'eq2_hz', 1000],
      ['set', 'eq2_straight', 1],
      ['set', 'eq5_hz', 5000],
      ['set', 'eq5_shelf', 1.6],
      ['click', '.kit-eq-row .kit-eq-select'],
      ['click', {
        sel: '.kit-eq-list button[role=option]',
        text: { 1: '1', 2: '2', 5: '4' }[n]
      }],
      ['sound', 0.3, 0.13],
      ['away']
    ]
  })),
  {
    // One that turns only what stands out in it: its curve stays, and the
    // pitches it has turned stand under their dashes.
    name: 'eq-stands',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['set', 'eq4_hz', 900],
      ['set', 'eq4_q', 0.5],
      ['set', 'eq4_place', 0],
      ['set', 'eq4_stands', 1],
      ['click', '.kit-eq-row .kit-eq-select'],
      ['click', { sel: '.kit-eq-list button[role=option]', text: '3' }],
      ['click', { sel: '.kit-eq-row .kit-option', text: 'Level' }],
      ['sound', 0.3, 0.13],
      ['away']
    ]
  },
  {
    name: 'eq-settings',
    page: 'eq',
    size: EQ_SIZE,
    steps: [['click', '.kit-settings'], ['away'], ['wait', 200]]
  },
  // Broader columns and no piano, as it can be set.
  {
    name: 'eq-broad',
    page: 'eq',
    size: EQ_SIZE,
    steps: [
      ['tell', {
        type: 'choices', values: { grain: 'Medium', piano: 'Away' }
      }],
      ['sound', 0.3, 0.13],
      ['away']
    ]
  },
  {
    name: 'eq-sides',
    page: 'sides',
    steps: [
      ['click', { sel: '.kit-eq-side', text: 'After the room' }],
      // A band that adds and one that takes, so the sound going in is
      // seen under the one coming out and over it.
      ['set', 'post1_on', 1],
      ['set', 'post1_hz', 160],
      ['set', 'post1_gain', 9],
      ['set', 'post2_on', 1],
      ['set', 'post2_hz', 2500],
      ['set', 'post2_gain', -9],
      ['sound', 0.3, 0.13],
      ['away']
    ]
  },
  {
    name: 'eq-phase',
    page: 'eq',
    size: EQ_SIZE,
    steps: [['click', '.kit-eq-phase'], ['away']]
  },
  { name: 'presets', steps: [['click', '.kit-preset'], ['away']] },
  {
    name: 'presets-songs',
    steps: [
      ['tell', FILES],
      ['click', '.kit-preset'],
      ['click', { sel: '.kit-option', text: 'Songs' }],
      ['tell', SONGS],
      ['away']
    ]
  },
  {
    name: 'presets-songs-every',
    steps: [
      ['tell', FILES],
      ['click', '.kit-preset'],
      ['click', { sel: '.kit-option', text: 'Songs' }],
      ['tell', SONGS],
      ['click', '.kit-every'],
      ['away']
    ]
  },
  {
    name: 'settings-songs',
    steps: [
      ['tell', FILES],
      ['click', '.kit-settings'],
      ['click', { sel: '.kit-drawer-tab', text: 'Songs' }],
      ['away'],
      ['wait', 200]
    ]
  },
  {
    name: 'presets-tidy',
    steps: [
      ['tell', FILES],
      ['click', '.kit-preset'],
      ['click', { sel: '.kit-option', text: 'Songs' }],
      ['tell', { ...SONGS, back: true }],
      ['click', '.kit-tidy'],
      ['away']
    ]
  },
  { name: 'settings', steps: [['click', '.kit-settings'], ['away']] },
  // A person's word on quality, over what this one is set to.
  {
    name: 'settings-quality',
    steps: [
      ['tell', {
        type: 'links',
        me: '9',
        everywhere: { 'renders-best': true, 'plays-light': false }
      }],
      ['click', '.kit-settings'],
      ['click', { sel: '.kit-drawer-tab', text: 'Gallery' }],
      ['away']
    ]
  },
  // A theme being made, with what it says when words cannot be read.
  {
    name: 'theme-making',
    steps: [
      ['tell', { type: 'themes', themes: [], folder: 'x' }],
      ['click', '.kit-settings'],
      ['click', { sel: '.kit-themes-left .kit-option', text: 'Make a theme' }],
      ['told', [{
        type: 'theme-tried',
        base: 'dark',
        vars: {
          '--sheet': '#1D1813',
          '--chosen': '#C86BFF',
          '--g-chosen': '#C86BFF',
          '--on-chosen': '#1D1813',
          '--on-g-chosen': '#101117',
          '--touch': '#C86BFF',
          '--glow': '0 0 12px rgba(200, 107, 255, 0.35)'
        }
      }, {
        type: 'theme-tried', why: 'its soft cannot be read on its sheet (2.1 to 1)'
      }]],
      ['away'],
      ['wait', 200]
    ]
  },
  // A list of a product's own, one of it a favourite.
  {
    name: 'list-favourites',
    page: 'product',
    size: [960, 640],
    steps: [
      ['tell', {
        type: 'presets', list: [], dir: 'x', favourites: { takes: ['Take 1'] }
      }],
      ['click', { sel: '.kit-starts', text: 'More' }],
      ['click', { sel: '.kit-drawer-tab', text: 'Takes' }],
      ['hover', '.kit-own-line:nth-child(3)'],
      ['wait', 200]
    ]
  },
  // With a person's own themes, one left out, and where they go.
  {
    name: 'settings-themes',
    steps: [
      ['tell', {
        type: 'themes',
        themes: [
          { name: 'Dusk', base: 'dark', vars: { '--chosen': '#C86BFF' } },
          { name: 'Harbour', base: 'dark', vars: { '--ink': '#ECE8F0' } }
        ],
        refused: [
          { file: 'pale.json', why: 'its ink cannot be read on its sheet' }
        ],
        folder: 'C:\\Users\\me\\AppData\\Local\\doesdev\\themes'
      }],
      ['click', '.kit-settings'],
      ['away']
    ]
  },
  {
    name: 'presets-starred',
    steps: [
      ['tell', {
        ...FILES,
        list: ['Night drive', 'Old one'].map((name, at) =>
          ({ name, values: { drive: 0.3 + 0.4 * at, tone: 0.6 } })),
        starred: ['Warm tape', 'Night drive'],
        tags: { 'Warm tape': ['drums', 'dark'], 'Night drive': ['bass'] },
        opens: 'Broken radio'
      }],
      ['click', '.kit-preset'],
      ['click', '.kit-preset-drop[aria-label*="Old one"]'],
      // Back to the top, which reaching the last of them scrolled off.
      ['wheel', '.kit-preset-list', 3],
      ['away']
    ]
  },
  {
    name: 'presets-tagging',
    steps: [
      ['tell', {
        ...FILES,
        list: [{ name: 'Night drive', values: { drive: 0.3, tone: 0.6 } }],
        tags: { 'Warm tape': ['drums', 'dark'], 'Night drive': ['bass'] }
      }],
      ['click', '.kit-preset'],
      ['click', '[aria-label="Tag Warm tape"]']
    ]
  },
  {
    name: 'presets-wide',
    steps: [['click', '.kit-preset'], ['click', '.kit-widen'], ['away']]
  },
  {
    name: 'tube-dense',
    page: 'tone',
    steps: [
      ['click', '.kit-density'],
      ['click', '.kit-density'],
      ['click', '.kit-open-tube'],
      ['away']
    ]
  },
  { name: 'menu', steps: [['menu', `${DRIVE} .kit-scrub`]] },
  {
    name: 'menu-hosted',
    steps: [
      ['menu', `${DRIVE} .kit-scrub`],
      ['tell', {
        type: 'host-menu',
        id: 0,
        items: [
          { name: 'Show the automation of Drive', can: true, on: false },
          { name: 'Quick control: slot 1', can: true, on: true },
          { name: 'Remove from quick controls', can: false, on: false },
          ...['LFO 1', 'LFO 2', 'Envelope'].map((name, at) => ({
            name, can: true, on: at === 1, in: ['Modulate with']
          })),
          { name: 'CC 1', can: true, on: false, in: ['Controllers', '1'] }
        ]
      }],
      ['click', { sel: '.kit-pop button', text: 'Modulate with' }]
    ]
  },
  // What a setting says of itself: a list bound to a controller, a
  // number waiting for one, and the header's own two.
  {
    name: 'bound',
    steps: [['tell', {
      type: 'learn', waiting: 0, map: { 4: 21, 5: 20, 17: 22 }
    }]]
  },
  {
    name: 'bound-levels',
    page: 'levels',
    steps: [['tell', {
      type: 'learn', waiting: null, map: { 4: 21, 19: 2, 42: 3, 43: 9, 3: 8 }
    }]]
  },
  {
    name: 'controllers',
    steps: [
      ['tell', {
        type: 'learn', waiting: null, map: { 4: 21, 5: 20 },
        presses: [4],
        starts: { 4: [21, false] }
      }],
      ['click', '.kit-settings'],
      ['click', { sel: '.kit-drawer-tab', text: 'Controllers' }],
      ['away']
    ]
  },
  {
    name: 'full',
    size: [1600, 1000],
    steps: [['tell', { type: 'full', on: true }]]
  },
  {
    name: 'help',
    steps: [['click', '.kit-help'], ['hover', `${DRIVE} .kit-scrub`]]
  },
  {
    name: 'tip',
    steps: [['click', '.kit-help'], ['hover', '.kit-match'], ['wait', 400]]
  },
  { name: 'bypassed', steps: [['click', '.kit-power'], ['away']] },
  { name: 'groups', page: 'groups' },
  {
    name: 'stands',
    page: 'stands',
    steps: [['click', '.kit-stands'],
      ['click', '.kit-stands-panel .kit-option:nth-child(2)']]
  },
  { name: 'levels', page: 'levels', steps: [['drag', '.kit-rings', 40]] },
  {
    name: 'levels-apart',
    page: 'levels',
    steps: [
      ['drag', '.kit-rings', 40],
      ['click', '.kit-rings-link'],
      ['away']
    ]
  },
  {
    name: 'tube',
    page: 'tone',
    steps: [
      ['click', '.kit-open-tube'],
      ['click', '.kit-character'],
      ['click', { sel: '.kit-pop button', text: '12AX7 stage' }],
      ['away']
    ]
  },
  {
    name: 'transformer',
    page: 'tone',
    steps: [
      ['click', '.kit-open-transformer'],
      ['click', '.kit-character'],
      ['click', { sel: '.kit-pop button', text: 'Gapped output, LO1166 kind' }],
      ['away']
    ]
  },
  {
    name: 'learn',
    steps: [
      ['tell', { type: 'learn', waiting: 1, map: { 0: 74 } }],
      ['menu', '[data-key="drive"] .kit-scrub']
    ]
  },
  {
    name: 'mix-bands',
    steps: [
      ['click', '.kit-bands-open'],
      ['bands', [120, 800, 5000], [20, 100, 60, 0]],
      ['away']
    ]
  },
  {
    name: 'mix-at-once',
    steps: [
      ['click', '.kit-bands-open'],
      ['bands', [120, 800, 5000], [20, 100, 60, 0]],
      ['click', '.kit-bands-how'],
      ['away']
    ]
  },
  {
    name: 'mix-heard',
    steps: [
      ['click', '.kit-bands-open'],
      ['bands', [120, 800, 5000], [20, 100, 60, 0]],
      ['click', '[data-hear="1"]'],
      ['away']
    ]
  },
  {
    name: 'mix-banded',
    steps: [
      ['click', '.kit-bands-open'],
      ['bands', [120, 800, 5000], [20, 100, 60, 0]],
      ['click', '.kit-done'],
      ['away']
    ]
  },
  {
    name: 'mix-held',
    steps: [
      ['click', '.kit-bands-open'],
      ['bands', [120, 800, 5000], [20, 100, 60, 0]],
      ['press', '[data-band="1"]', 0]
    ]
  },
  {
    name: 'alike',
    page: 'tone',
    steps: [['sound', 0.3, 0.13], ['away']]
  },
  {
    name: 'alike-under',
    page: 'tone',
    steps: [['sound', 0.1, 0.3], ['away']]
  },
  {
    // Leaning left, with some samples over full scale: counted beside
    // the lamp and red in the picture, among the dots where they were.
    name: 'stereo-clipped',
    page: 'tone',
    steps: [
      ['click', '.kit-stereo-open'],
      ['sound', 1.25, 0.35, 0.05, { leans: -2.4 }],
      ['away']
    ]
  },
  {
    name: 'stereo',
    page: 'tone',
    steps: [
      ['click', '.kit-stereo-open'],
      ['slide', '[data-key="sides_from"] .kit-scrub', 33],
      // The sides swell as it plays, so the picture shows where the
      // sound has been, fainter, inside where it is.
      ['sound', 0.3, 0.13, 0.02],
      ['away']
    ]
  },
  {
    // The same sheet given the whole window: the number over the last
    // ten seconds, with the moment the sides took over still in it,
    // and how much of each pitch is on the sides, the guard on it.
    name: 'stereo-wide',
    page: 'tone',
    steps: [
      ['click', '.kit-stereo-open'],
      ['widen'],
      ['slide', '[data-key="sides_from"] .kit-scrub', 25],
      ['sound', 0.3, 0.13, 0.02, { seconds: 10, guard: 160, leans: 1.2 }],
      ['away']
    ]
  },
  {
    // And its picture drawn the other way: a fan.
    name: 'stereo-fan',
    page: 'tone',
    steps: [
      ['click', '.kit-stereo-open'],
      ['widen'],
      ['click', '.kit-stereo-views .kit-option:last-child'],
      ['slide', '[data-key="sides_from"] .kit-scrub', 25],
      ['sound', 0.3, 0.13, 0.02, { seconds: 10, guard: 160, leans: 1.2 }],
      ['away']
    ]
  },
  {
    // The Sidechain switch on, with what it follows narrowed: the
    // button set inside it is filled, with the sheet shut.
    name: 'sidechain',
    page: 'tone',
    steps: [
      ['click', '.kit-follow-switch'],
      ['set', 'key_from', 40],
      ['set', 'key_to', 300],
      ['sound', 0.3, 0.13],
      ['away']
    ]
  },
  {
    // Its sheet: the track routed to it, its middle, from 40 to
    // 300 Hz, over how loud that track is at each pitch.
    name: 'sidechain-sheet',
    page: 'tone',
    steps: [
      ['click', '.kit-follow-switch'],
      ['click', '.kit-follow-open'],
      ['set', 'key_of', 1],
      ['set', 'key_from', 40],
      ['set', 'key_to', 300],
      ['sound', 0.3, 0.13, 0.13, { followed: true }],
      ['away']
    ]
  },
  {
    // Worked by a pulse at the tempo, with its list open.
    name: 'sidechain-pulse',
    page: 'tone',
    steps: [
      ['tell', PULSED],
      ['set', 'key', 1],
      ['set', 'key_sent', 1],
      ['click', '.kit-follow-open'],
      ['sound', 0.3, 0.13, 0.13, { followed: true }],
      ['click', '.kit-sender-pick'],
      ['click', { sel: '.kit-pop button', text: 'A pulse at the tempo' }]
    ]
  },
  {
    // How loud what is sent is taken, opened from its list.
    name: 'sidechain-level',
    page: 'tone',
    steps: [
      ['tell', PULSED],
      ['set', 'key', 1],
      ['set', 'key_sent', 1],
      ['set', 'key_taken', 4.5],
      ['click', '.kit-follow-open'],
      ['sound', 0.3, 0.13, 0.13, { followed: true }],
      ['click', '.kit-sender-pick'],
      ['click', { sel: '.kit-pop button', text: 'How loud it is taken' }]
    ]
  },
  {
    // The same with a steep cut and a lift in front of it.
    name: 'sidechain-sheet-banded',
    page: 'tone',
    steps: [
      ['click', '.kit-follow-switch'],
      ['click', '.kit-follow-open'],
      ...KEY_BANDED,
      ['sound', 0.3, 0.13, 0.13, { followed: true }],
      ['away']
    ]
  },
  {
    // The left alone followed, past a wall at 60 Hz.
    name: 'sidechain-sheet-left',
    page: 'tone',
    steps: [
      ['click', '.kit-follow-switch'],
      ['click', '.kit-follow-open'],
      ['set', 'key_side', 1],
      ...KEY_WALLED,
      ['sound', 0.3, 0.13, 0.13, { followed: true }],
      ['away']
    ]
  },
  {
    // That wall, over the whole window.
    name: 'sidechain-bands-wall',
    page: 'tone',
    steps: [
      ['click', '.kit-follow-switch'],
      ['click', '.kit-follow-open'],
      ['set', 'key_side', 1],
      ...KEY_WALLED,
      ['click', '.kit-follow-to-bands'],
      ['sound', 0.3, 0.13, 0.13, { followed: true }],
      ['away']
    ]
  },
  {
    // Those bands, over the whole window.
    name: 'sidechain-bands',
    page: 'tone',
    steps: [
      ['click', '.kit-follow-switch'],
      ['click', '.kit-follow-open'],
      ...KEY_BANDED,
      ['click', '.kit-follow-to-bands'],
      ['sound', 0.3, 0.13, 0.13, { followed: true }],
      ['away']
    ]
  },
  {
    // The same given the whole window, and being heard.
    name: 'sidechain-sheet-wide',
    page: 'tone',
    steps: [
      ['click', '.kit-follow-switch'],
      ['click', '.kit-follow-open'],
      ['widen'],
      ['set', 'key_from', 40],
      ['set', 'key_to', 300],
      ['set', 'key_hear', 1],
      ['sound', 0.3, 0.13, 0.13, { followed: true }],
      ['away']
    ]
  },
  {
    name: 'send',
    page: 'tone',
    steps: [
      ['tell', SENDS],
      ['click', '.kit-send'],
      ['click', '.kit-send-on'],
      ['away']
    ]
  },
  {
    name: 'send-by-band',
    page: 'tone',
    steps: [
      ['tell', SENDS],
      ['click', '.kit-send'],
      ['click', '.kit-send-on'],
      ['set', 'send_bands', 3],
      ['set', 'send_border_1', 150],
      ['set', 'send_border_2', 4000],
      ['set', 'send_mix_2', 35],
      ['set', 'send_mix_3', 0],
      ['away']
    ]
  },
  {
    name: 'sidechain-sent',
    page: 'tone',
    steps: [
      ['tell', TAKEN],
      ['set', 'key', 1],
      ['set', 'key_sent', 1],
      ['click', '.kit-follow-open'],
      ['sound', 0.3, 0.13, 0.13, { followed: true }],
      ['click', '.kit-sender-pick'],
      ['away']
    ]
  },
  {
    name: 'link',
    page: 'tone',
    steps: [
      ['tell', {
        type: 'links',
        me: '9',
        groups: { 0: '700' },
        keeps: [0],
        peers: [
          {
            uid: '1',
            name: 'Undertow',
            track: 'Drum Bus',
            keeps: true,
            keys: { drive: '700', bypass: '0' }
          },
          {
            uid: '2',
            name: 'Undertow',
            track: 'Bass',
            keeps: true,
            keys: { drive: '0', bypass: '0' }
          },
          {
            uid: '3',
            name: 'Aftersound',
            track: 'Keys',
            keeps: true,
            keys: { bypass: '0', mix: '0' }
          },
          { uid: '4', name: 'Gallery', keeps: true, keys: { drive: '700' } },
          { uid: '5', name: 'Older', keys: { drive: '0' } }
        ]
      }],
      ['menu', '[data-key="drive"] .kit-scrub'],
      ['click', { sel: '.kit-pop button', text: 'Link Drive with other instances' }],
      ['away']
    ]
  },
  // Every instance there is, one of them chosen.
  {
    name: 'others',
    page: 'tone',
    steps: [
      ['tell', OTHERS.links],
      ['click', '.kit-tool.kit-others'],
      ['tell', OTHERS.told],
      ['click', '[data-uid="3"] .kit-other-name'],
      ['away']
    ]
  },
  // How each sounds, and two of them pinned.
  {
    name: 'others-heard',
    page: 'tone',
    steps: [
      ['tell', HEARD.links],
      ['click', '.kit-tool.kit-others'],
      ['tell', HEARD.told],
      ['click', '[data-uid="5"] .kit-other-pin'],
      ['click', '[data-uid="1"] .kit-other-pin'],
      ['away']
    ]
  },
  // A linked setting that is moved without the others.
  {
    name: 'link-alone',
    page: 'tone',
    steps: [
      ['tell', {
        type: 'links',
        me: '9',
        groups: { 0: '700' },
        keeps: [0],
        alone: [0],
        peers: [
          { uid: '1', name: 'Undertow', keeps: true, keys: { drive: '700' } }
        ]
      }]
    ]
  },
  // A sound brought in: none yet, one with what is in it, and one held
  // over the editor.
  {
    name: 'sound-none',
    page: 'sound',
    steps: [soundTold(), ['click', '.kit-open-sound'], ['away']]
  },
  {
    name: 'sound',
    page: 'sound',
    steps: [
      soundTold({ now: GLASS }), ['click', '.kit-open-sound'], ['away']
    ]
  },
  // One cut out of a longer file, which is drawn whole over it.
  {
    name: 'sound-file',
    page: 'sound',
    steps: [
      soundTold({ now: FILED }), ['click', '.kit-open-sound'], ['away']
    ]
  },
  // The same looked at four times as close.
  {
    name: 'sound-file-closer',
    page: 'sound',
    steps: [
      soundTold({ now: FILED }), ['click', '.kit-open-sound'],
      ['click', '.kit-sound-looks button:last-child'],
      ['click', '.kit-sound-looks button:last-child'],
      ['wait', 150], ['tell', CLOSER], ['away']
    ]
  },
  // Its end with a hand on it.
  {
    name: 'sound-file-held',
    page: 'sound',
    steps: [
      soundTold({ now: FILED }), ['click', '.kit-open-sound'],
      ['pressAt', '.kit-sound-file', [0.35, 0.5], -30]
    ]
  },
  {
    name: 'sound-held',
    page: 'sound',
    steps: [soundTold({ now: GLASS }), ['holdFile']]
  },
  // A limiter's picture: as it opens, ten seconds long, and read at a
  // moment by pointing at it.
  { name: 'limit', page: 'limit', steps: LIMITED },
  {
    name: 'limit-read',
    page: 'limit',
    steps: [
      ...LIMITED,
      ['click', { sel: '.kit-limit-lengths button', text: '10 s' }],
      ['pointAt', '.kit-limit', [0.62, 0.4]]
    ]
  },
  {
    name: 'limit-zoom',
    page: 'limit',
    steps: [...LIMITED, ['click', '.kit-limit-zoom']]
  },
  // All there has been, and of it only what was taken.
  {
    name: 'limit-all',
    page: 'limit',
    steps: [
      ...LIMITED,
      ['tell', { type: 'choices', values: { shown: 'Taken' } }],
      ['click', { sel: '.kit-limit-lengths button', text: 'All' }],
      ['away']
    ]
  },
  // A clock beside play and record, with the host going.
  ...[['song', [1400, 640]], ['song-narrow', [960, 640]]].map(([name, size]) => ({
    name,
    page: 'song',
    size,
    steps: [['set', 'freeze', 1], ['tell', {
      type: 'song',
      playing: true,
      recording: false,
      looping: false,
      tempo: 96.5,
      beats: 13.5,
      bar: 12,
      bars: 4,
      signature: [3, 4]
    }], ['wait', 100], ['away']]
  })),
  // A list of thousands: narrowed, three picked, and one being named.
  {
    name: 'list-long',
    page: 'loops',
    size: [960, 640],
    steps: [
      ['click', { sel: '.kit-starts', text: 'Loops' }],
      ['click', { sel: '.kit-own-tags .kit-option', text: 'Drums' }],
      ['focus', '.kit-own-item'],
      ['key', 'Home'],
      ['key', 'ArrowDown', { shift: true }],
      ['key', 'ArrowDown', { shift: true }],
      ['key', 'ArrowDown'],
      ['key', 'F2'],
      ['away']
    ]
  },
  // Presets as a plugin tags its own, one of a person's in a folder, and
  // that one being named.
  {
    name: 'presets-tagged',
    page: 'tagged',
    steps: [
      ['tell', {
        type: 'presets',
        list: [{ name: 'A late one', folder: 'Tuesday', values: { drive: 0.4 } }],
        tags: { 'A late one': ['Slow'] },
        dir: 'C:/Presets'
      }],
      ['click', '.kit-preset'],
      ['click', { sel: '.kit-tags .kit-option', text: 'Tuesday' }],
      ['click', '[aria-label="Tag A late one"]'],
      ['away']
    ]
  },
  { name: 'lists', page: 'lists', steps: [['click', '.kit-chooser']] },
  {
    name: 'unknown',
    steps: [
      ['click', '.kit-preset'],
      ['click', { sel: '.kit-preset-pick', text: 'From the future' }],
      ['away']
    ]
  },
  { name: 'pairs', page: 'pairs', levels: [0.92, 0.6] },
  {
    name: 'pairs-held',
    page: 'pairs',
    steps: [['press', '[data-key="mid"] .kit-oppose', 30]]
  },
  // One end of a span typed over, with the keyboard on it.
  {
    name: 'span-typed',
    page: 'pairs',
    steps: [
      ['focus', '.kit-span-hi'],
      ['key', '1'],
      ['type', 'A5'],
      ['away']
    ]
  }
]

const THEMES = ['light', 'dark']

// Every scene in both themes, or only those named.
export const takeGallery = (out, only = []) => {
  mkdirSync(out, { recursive: true })
  const wanted = SCENES
    .filter(({ name }) => !only.length || only.includes(name))
    .flatMap((scene) => THEMES.map((theme) =>
      ({ ...scene, name: `${scene.name}-${theme}`, theme })))
  return withGallery((site) => eachAlone(wanted, async (browser, scene) => {
    const { name } = scene
    const tab = await openGallery(browser, site, scene)
    try {
      await tab.evaluate('document.fonts.ready.then(() => true)')
      if (tab.errors.length) throw new Error(`${name}: ${tab.errors[0]}`)
      const tight = await tab.evaluate(crowded)
      if (tight.length) {
        throw new Error(`${name}: the glass has no room for ${tight[0]}`)
      }
      const mute = await tab.evaluate(unhelped)
      if (mute.length) {
        throw new Error(`${name}: help says nothing of ${mute[0]}`)
      }
      const { data } = await tab.send('Page.captureScreenshot', {
        format: 'png'
      })
      writeFileSync(join(out, `${name}.png`), Buffer.from(data, 'base64'))
      return name
    } finally {
      await tab.close()
    }
  }))
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const out = process.env.GALLERY_OUT ?? join(ROOT, 'docs', 'images', 'kit')
  const taken = await takeGallery(out, process.argv.slice(2))
  console.log(`gallery: ${taken.length} pictures in ${out}`)
}
