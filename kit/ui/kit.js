// The editor's side of every plugin: the bridge to the host, a store of
// what the host last said, and the controls a page is composed from.
// Plain ES modules, no framework and no build step. docs/design.md says
// why each thing looks and behaves as it does.
//
// A plugin's main.js composes its page:
//
//   import {
//     mount, glass, header, picture, sheet, values, value, foot
//   } from './kit/kit.js'
//   mount((ui) => [
//     glass(header(ui), picture(ui, (pen) => { /* what it is doing */ })),
//     sheet(
//       values(value(ui.p.drive, { ui }), value(ui.p.tone, { ui })),
//       foot(ui))
//   ])
//
// `ui.p` holds a handle for each setting by its key and `ui.m` one for
// each meter. `mount(auto)` lays every setting out with no more said.

import {
  RATE, readSound, soundField, takesSounds
} from './sound-file.js'
import {
  apartAt, apartOf, countsOf, drawnBands, drawnOn, halvesOf, heardFrom,
  heardKept, heardOn, heardWhole, toneApart, toneBandsOf, toneHz, toneLine,
  toneTarget, unheard
} from './tone.js'

export const VERSION = 2

// ---- values: pure, so they run under node as well

export const clamp = (v, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v))

// A normalized value snapped to the steps a setting has, if any.
export const snap = (row, norm) => {
  const v = clamp(norm)
  return row.steps > 0 ? Math.round(v * row.steps) / row.steps : v
}

// A setting with a few steps, each worth feeling: a choice, a count.
// One with hundreds (a frequency that lands on whole hertz) is a range
// that happens to round, and moves like any other range.
const NOTCHED = 24
const notched = (row) => row.steps > 0 && row.steps <= NOTCHED

// Whether a list is numbers, and too many to be told one by one: it is
// told and typed as a range is.
const isRun = (row) => row.kind === 'list' && row.choices.length > NOTCHED &&
  row.choices.every((name) => Number.isFinite(parseFloat(name)))

// Where a drag of `by` pixels from `from` lands on a control `span`
// pixels long: the whole range in one span, or 24 pixels a step where
// the steps are few. A fine drag (shift) moves a tenth as far.
export const dragged = (row, from, by, fine = false, span = 160) => {
  const length = notched(row) ? Math.max(span, row.steps * 24) : span
  return clamp(from + by / (fine ? length * 10 : length))
}

// A drag from `value`, taken hold of with the pointer at `start`: given
// where the pointer is now, where that puts the control. Shift pressed
// or let go part way changes how far the next pixel goes and nothing
// before it, so the value never jumps.
export const dragFrom = (value, start) => {
  let last = start
  let slow = null
  return (row, at, fine = false, span) => {
    if (slow !== null && fine !== slow) {
      value = dragged(row, value, last - start, slow, span)
      start = last
    }
    slow = fine
    last = at
    const to = dragged(row, value, at - start, fine, span)
    if (!row.coarse || fine) return to
    // By round numbers, once it is half way to the next: until then it
    // is where it was, on one or not.
    const { steps, coarse } = row
    if (to * steps < (row.close ?? 0)) return Math.round(to * steps) / steps
    return Math.abs(to - value) * steps < coarse / 2
      ? value
      : clamp(Math.round(to * steps / coarse) * coarse / steps)
  }
}

// One notch of the wheel or an arrow key: a step where the steps are
// few, else a fiftieth of the range (a five-hundredth when fine), and
// never less than one step. One with round numbers among its steps, each
// `coarse` of them, goes to the next of those, and by a step when fine or
// where it is among the first of them, `close` together.
export const nudged = (row, from, by, fine = false) => {
  const near = Boolean(row.close) &&
    Math.round(from * row.steps) + (by < 0 ? -1 : 0) < row.close
  if (row.coarse && !fine && !near) {
    const at = Math.round(from * row.steps) / row.coarse
    const next = by > 0 ? Math.floor(at) + by : Math.ceil(at) + by
    return snap(row, next * row.coarse / row.steps)
  }
  const least = row.steps > 0 ? 1 / row.steps : 0
  const unit = notched(row) || near ? least : Math.max(least, fine ? 0.002 : 0.02)
  return snap(row, from + by * unit)
}

// A value's text as the number to draw large and the unit to draw
// small beside it: split at the first space.
export const parts = (text) => {
  const at = text.indexOf(' ')
  return at < 0 ? [text, ''] : [text.slice(0, at), text.slice(at + 1)]
}

// A setting's value in its own terms, as the host would work it out.
export const plainOf = (row, norm) => {
  const v = clamp(norm)
  if (row.kind === 'list') return Math.round(v * (row.choices.length - 1))
  const plain = row.lo + Math.pow(v, row.skew) * (row.hi - row.lo)
  return row.step > 0
    ? row.lo + Math.round((plain - row.lo) / row.step) * row.step
    : plain
}

export const normOf = (row, plain) => {
  if (row.kind === 'list') return plain / Math.max(1, row.choices.length - 1)
  const part = clamp((plain - row.lo) / (row.hi - row.lo))
  return Math.pow(part, 1 / row.skew)
}

// The text for a value the host has not yet described, as near as the
// page can tell; the host's own text replaces it within a tick.
export const describe = (row, norm) => {
  if (row.kind === 'list') return row.choices[plainOf(row, norm)]
  if (row.kind !== 'range') return ''
  const text = plainOf(row, norm).toFixed(row.decimals)
  return row.unit ? `${text} ${row.unit}` : text
}

// Two levels held as one (`levels`): `a` has gone from `fromA` to
// `toA`, and `b`, which stood at `fromB`, goes the same count of its
// own units the other way, as far as its range lets it. So pushing
// harder into a valve leaves what comes out no louder.
export const countered = (a, b, fromA, fromB, toA) => {
  const moved = plainOf(a, toA) - plainOf(a, fromA)
  return normOf(b, clamp(plainOf(b, fromB) - moved, b.lo, b.hi))
}

// The arc of a ring: from the top of a circle of radius `r` round
// (100, 100) to `turn` of the way round, where 1 is the 135 degrees
// either side that a ring runs to. Clockwise for more, the other way
// for less.
export const ringArc = (r, turn) => {
  const at = (t) => {
    const a = t * 0.75 * Math.PI
    return `${(100 + r * Math.sin(a)).toFixed(2)} ` +
      `${(100 - r * Math.cos(a)).toFixed(2)}`
  }
  const [from, to] = turn < 0 ? [turn, 0] : [0, turn]
  return `M${at(from)}A${r} ${r} 0 0 1 ${at(to)}`
}

// How far round its ring a level sits, from -1 to 1: nothing at the
// level it rests at, the top of the ring.
export const ringTurn = (row, norm) => {
  const rest = plainOf(row, row.default)
  const plain = plainOf(row, norm)
  const room = plain < rest ? rest - row.lo : row.hi - rest
  return room > 0 ? clamp((plain - rest) / room, -1, 1) : 0
}

// What may come after a number typed for a setting, and what it makes
// of it. This, the note and the share are read as the host reads them
// (kit/core/src/typed.rs), and kit/core/tests/typed.txt holds both to
// it.
const scalesOf = (unit) => {
  const own = unit.toLowerCase()
  const more = {
    kHz: [['k', 1], ['hz', 0.001]], ms: [['s', 1000]], s: [['ms', 0.001]]
  }
  return [
    ['', 1], [own, 1], ...(more[unit] ?? []), ['k', 1000], [`k${own}`, 1000]
  ]
}

const bareOf = (said) =>
  (/^[+-]?(\d+\.?\d*|\.\d+)$/.test(said) ? Number(said) : null)

const amountOf = (scales, said) => scales.reduce((found, [suffix, by]) => {
  if (found !== null || !said.endsWith(suffix)) return found
  const number = bareOf(said.slice(0, said.length - suffix.length))
  return number === null ? null : number * by
}, null)

const NOTE =
  /^([a-g])([#\u266fb\u266d]?)(-?\d+)(?:([+-][\d.]+)(?:c|ct|cents)?)?$/
const FROM_C = { c: 0, d: 2, e: 4, f: 5, g: 7, a: 9, b: 11 }

// A note as its pitch in hertz: A4 is 440, and cents may follow it.
export const noteHz = (said) => {
  const [, name, bent, octave, more = '0'] = said.match(NOTE) ?? []
  const cents = bareOf(more)
  if (!name || cents === null || Math.abs(octave) > 10) return null
  const by = !bent ? 0 : '#\u266f'.includes(bent) ? 1 : -1
  const fromA4 = (Number(octave) - 4) * 12 + FROM_C[name] + by - 9
  return 440 * 2 ** ((fromA4 + cents / 100) / 12)
}

// A number in the setting's own units, without regard to its range: as
// a person writes one, a share where the setting has a natural whole,
// a note where it is a pitch.
const numberOf = (row, said) => {
  const share = !row.unit && row.hi === 1 && (row.lo === 0 || row.lo === -1)
  const scales = scalesOf(row.unit)
  const number = amountOf(
    share || row.unit === 'x' ? [...scales, ['%', 0.01]] : scales, said)
  if (number !== null) return number
  const hz = /^k?Hz$/.test(row.unit) ? noteHz(said) : null
  return hz === null ? null : row.unit === 'kHz' ? hz / 1000 : hz
}

// A multiple or a sum of `is`, the number there now: "x2", "2x" and
// "/2", and "++3" and "--3" for so much more or less. One sign alone is
// always the value's own, as it is to a host: "-3" is three under
// nought, whatever was there. After a number a sign adds to it or takes
// away, so "3" can be typed on to "6 dB" as "6 dB-3".
const workedOut = (row, said, is) => {
  const times = (text) => bareOf(text ?? '')
  const amount = (text) => amountOf(scalesOf(row.unit), text)
  const apply = (from, sign, text) => {
    const by = '+-'.includes(sign) ? amount(text) : times(text)
    if (from === null || by === null) return null
    if (sign === '+') return from + by
    if (sign === '-') return from - by
    if (sign !== '/') return from * by
    return by === 0 ? null : from / by
  }
  const more = said.match(/^(\+\+|--|[x*/])([\d.].*)$/)
  if (more) return is === null ? null : apply(is, more[1][0], more[2])
  const fold = said.match(/^([\d.]+)x$/)
  if (fold) return is === null ? null : apply(is, 'x', fold[1])
  // A share of what is there, for a setting that is no share itself.
  const share = said.match(/^([\d.]+)%$/)
  if (share) {
    const by = bareOf(share[1])
    return is === null || by === null ? null : is * by / 100
  }
  const both = said.match(/^(.+?)([+\-x*/])([\d.].*)$/)
  return both ? apply(numberOf(row, both[1]), both[2], both[3]) : null
}

// Which of `numbers` is nearest to one, or -1 where that is none.
const nearestOf = (numbers, to) => numbers.reduce((best, one, i) =>
  (Math.abs(one - to) < Math.abs((numbers[best] ?? Infinity) - to)
    ? i
    : best), -1)

// The normalized value for text a person typed, or null. A number may
// carry the setting's unit or not, and a k for thousands ("8k", "1.2k
// Hz"); a pitch may be a note ("A4", "Bb3+20"); a list is chosen by
// name, or by the start of one. `now` is where the setting is, for a
// multiple or a sum of it. A number out of range stops at the end of
// it.
export const parseValue = (row, text, now = null) => {
  const typed = text.trim().toLowerCase()
  if (!typed) return null
  if (row.kind === 'list') {
    const names = row.choices.map((name) => name.toLowerCase())
    const exact = names.indexOf(typed)
    const at = exact >= 0
      ? exact
      : isRun(row)
        ? nearestOf(names.map(parseFloat), parseFloat(typed.replace(',', '.')))
        : names.findIndex((name) => name.startsWith(typed))
    return at < 0 ? null : normOf(row, at)
  }
  if (row.kind !== 'range') return null
  if (row.floor && typed === row.floor.toLowerCase()) return 0
  const said = typed.replace(/\s/g, '').replace(/,/g, '.')
    .replace(/\u00d7/g, 'x')
  const plain = numberOf(row, said) ??
    workedOut(row, said, now === null ? null : plainOf(row, now))
  if (plain === null) return null
  return snap(row, normOf(row, clamp(plain, row.lo, row.hi)))
}

// The theme to start in: the one chosen before, else the system's.
export const themeFor = (saved, prefersLight) => {
  if (saved === 'light' || saved === 'dark') return saved
  return prefersLight ? 'light' : 'dark'
}

export const otherTheme = (theme) => (theme === 'light' ? 'dark' : 'light')

// A person's own themes (docs/themes.md). The host side reads and
// checks the files; the page still takes only the names it knows and
// only a plain colour for each, since what it is told becomes style.
export const THEME_NAMES = [
  '--ground', '--glass', '--sheet', '--ink', '--soft', '--chosen',
  '--g-chosen', '--on-chosen', '--on-g-chosen', '--touch', '--g-touch',
  '--live', '--alert', '--track', '--edge', '--g-ink', '--g-soft',
  '--g-line', '--g-pill', '--glow'
]
const A_COLOUR = /^#[0-9A-F]{6}$/i
const A_GLOW = /^0 0 \d+(\.\d+)?px rgba\(\d+, \d+, \d+, (1|0|0?\.\d+)\)$/
const LONGEST_THEME = 32
const aTheme = (theme) => typeof theme?.name === 'string' &&
  theme.name.length > 0 && theme.name.length <= LONGEST_THEME &&
  ['dark', 'light'].includes(theme.base)
const plainVars = (vars) => Object.fromEntries(
  Object.entries(vars ?? {}).filter(([name, value]) =>
    THEME_NAMES.includes(name) &&
    (name === '--glow' ? A_GLOW : A_COLOUR).test(value)))

export const themesFrom = (msg) => (
  Array.isArray(msg?.themes) ? msg.themes : []
).filter(aTheme).map(({ name, base, vars, made }) => ({
  name, base, vars: plainVars(vars), ...(made ? { made: madeOf(made) } : {})
}))

// A theme's colours by job and its glow as its writer put them, for a
// person to go on from.
export const THEME_JOBS = {
  sheet: ['Sheet', 'Under the settings', '--sheet'],
  ink: ['Ink', 'Words and numbers', '--ink'],
  soft: ['Soft', 'Labels and help', '--soft'],
  glass: ['Glass', 'Under the picture', '--glass'],
  'glass-ink': ['Glass ink', 'Words and lines on it', '--g-ink'],
  'glass-soft': ['Glass soft', 'Labels on it', '--g-soft'],
  ground: ['Ground', 'Behind the window', '--ground'],
  chosen: ['Chosen', 'The picked option', '--chosen'],
  touch: ['Touch', 'What is being moved', '--touch'],
  alert: ['Alert', 'A level over', '--alert'],
  track: ['Track', 'A line under a value', '--track'],
  edge: ['Edge', 'Round a button', '--edge'],
  'glass-line': ['Glass line', 'A grid on the glass', '--g-line'],
  'glass-pill': ['Glass pill', 'A button on the glass', '--g-pill']
}
const madeOf = (made) => {
  const { size = 0, strength = 0 } = made?.glow ?? {}
  return {
    colours: Object.fromEntries(Object.entries(made?.colours ?? {})
      .filter(([, colour]) => A_COLOUR.test(colour))),
    glow: { size: Number(size) || 0, strength: Number(strength) || 0 }
  }
}

// A colour as a person may type it, as a theme's file has it: with its
// # or without, and three digits for six. Nothing for what is none.
export const colourFrom = (text) => {
  const said = String(text).trim().replace(/^#/, '')
  const all = /^[0-9a-f]{3}$/i.test(said)
    ? said.replace(/./g, (digit) => digit + digit)
    : said
  return A_COLOUR.test(`#${all}`) ? `#${all.toUpperCase()}` : null
}

// What to draw for the theme a person chose: one there is by its
// name, or ours where they chose light or dark. With nothing chosen,
// or a name that no theme has (its file gone, or not read yet), it is
// the theme the product ships as its own, `standing`, and with none
// of those ours as the computer has it.
export const lookFor = (saved, themes, prefersLight, standing = '') => {
  const named = (name) => themes.find((theme) => theme.name === name)
  const ours = { name: null, base: themeFor(saved, prefersLight), vars: {} }
  return named(saved) ??
    (saved === 'light' || saved === 'dark' ? ours : named(standing) ?? ours)
}

// How much to scale a page designed at `base` to fill a window, kept
// in proportion and never under half size.
export const fitScale = ([width, height], [baseW, baseH]) =>
  Math.max(0.5, Math.min(width / baseW, height / baseH))

// The same for a whole screen. Scaled to fill one, every number would be
// as large as a hand: unless a person wants that, things are drawn
// somewhat larger than they were in the window and the picture has the
// rest.
const SCREEN = 0.6
export const screenScale = (size, base, before, goes) => {
  const most = fitScale(size, base)
  return goes === 'Everything'
    ? most
    : Math.min(most, Math.max(before, most * SCREEN))
}

// ---- history: what the page's own gestures changed, to step back
// through and forward again

export const NO_HISTORY = { past: [], future: [] }

const movesOf = (change) => change.batch ?? [change]

// A finished gesture: `index` went from `before` to `after`. Several
// settings moved as one (a preset loaded) are a `batch` of those, and
// step back and forward as one. One that `joins` was under way while
// the last was, a pad's other half, and is the same step as it.
export const recorded = (history, change, joins = false) => {
  const nothing = change.batch
    ? !change.batch.length
    : change.before === change.after
  if (nothing) return history
  const last = joins && history.past.at(-1)
  const [past, step] = last
    ? [history.past.slice(0, -1), { batch: [last, change].flatMap(movesOf) }]
    : [history.past, change]
  return { past: [...past, step].slice(-100), future: [] }
}

// [the history after stepping back, the change undone] or null.
export const undone = ({ past, future }) => past.length
  ? [{ past: past.slice(0, -1), future: [past.at(-1), ...future] }, past.at(-1)]
  : null

export const redone = ({ past, future }) => future.length
  ? [{ past: [...past, future[0]], future: future.slice(1) }, future[0]]
  : null

// The same history for the plugin to keep while no page is open, and
// back again. What is no setting's (`put`) is kept by the name it was
// given, where it has one: `nameOf(put)`, and `putOf(name)` back. The
// oldest steps go first where there are more than `most` characters.
// A setting is kept by its id where `idOf(index)` says it, and found
// by `indexOf(id)`: a later build may have it in another place.
const packedMoves = (history, nameOf, idOf) => {
  const byId = ({ index, ...move }) => ({ id: idOf(index), ...move })
  const pack = (change) => movesOf(change).flatMap(({ put, ...move }) => {
    const own = put && nameOf(put)
    if (put) return own ? [{ ...move, own }] : []
    return [idOf ? byId(move) : move]
  })
  const steps = (all) => all.map(pack).filter((moves) => moves.length)
  return { past: steps(history.past), future: steps(history.future) }
}

export const packed = (history, nameOf, most = Infinity, idOf = null) => {
  const all = packedMoves(history, nameOf, idOf)
  while (all.past.length && JSON.stringify(all).length > most) {
    all.past = all.past.slice(Math.ceil(all.past.length / 2))
  }
  return JSON.stringify(all).length > most ? NO_HISTORY : all
}

export const unpacked = (kept, putOf, indexOf = () => -1) => {
  const setting = ({ id, ...move }) => {
    if (id === undefined) return [move]
    const index = indexOf(id)
    return index < 0 ? [] : [{ index, ...move }]
  }
  const step = (moves) => {
    const batch = moves.flatMap(({ own, ...move }) => {
      const put = own && putOf(own)
      return own ? (put ? [{ ...move, put }] : []) : setting(move)
    })
    return batch.length === 1 ? batch[0] : { batch }
  }
  const steps = (all) => (all ?? []).map(step)
    .filter((one) => movesOf(one).length)
  return { past: steps(kept?.past), future: steps(kept?.future) }
}

// The settings that differ between two sets of values: [index, to].
export const differences = (from, to) => to
  .map((value, index) => [index, value])
  .filter(([index, value]) => from[index] !== value)

// ---- density: how much the page shows at once

export const DENSITIES = ['roomy', 'regular', 'dense']

// The densities a plugin offers: those it asked for that there are,
// in the kit's order, and all of them when it asked for none. One
// with more on its page than a roomy page holds leaves roomy out.
export const densitiesFor = (asked) => {
  const kept = DENSITIES.filter((density) => (asked ?? []).includes(density))
  return kept.length ? kept : DENSITIES
}

// The density to show: the one chosen before, else the plugin's own,
// and where the plugin does not offer that, the nearest closer one it
// does (or its closest, when it offers nothing closer).
export const densityFor = (saved, preferred = 'roomy', offered = DENSITIES) => {
  const wanted = [saved, preferred, 'roomy']
    .find((density) => DENSITIES.includes(density))
  const from = DENSITIES.indexOf(wanted)
  return offered.find((density) => DENSITIES.indexOf(density) >= from) ??
    offered.at(-1)
}

export const nextDensity = (density, offered = DENSITIES) =>
  offered[(offered.indexOf(density) + 1) % offered.length]

// ---- meters: six segments, and a peak that holds for a moment

// A level is a fraction of the 60 dB under full scale. Each zone ends
// at `to` dB; the last is the clip lamp, lit only over that. One
// over full scale comes as more than 1 (`kit::level`), which only a
// number is made of: to whatever draws a level it is full.
export const ZONES = [
  { name: 'ink', to: -24 },
  { name: 'green', to: -12 },
  { name: 'yellow', to: -6 },
  { name: 'orange', to: -3 },
  { name: 'red', to: 0 },
  { name: 'lamp', to: 0 }
]

// Whether a level, or a sample, is over full scale: the one thing the
// kit calls a clip, as `level::clips` in Rust has it.
export const clips = (level) => Math.abs(level) > 1

// How full each of the six segments is, 0 to 1, for a level.
export const zoneFills = (level) => {
  const db = clamp(level) * 60 - 60
  return ZONES.map(({ name, to }, i) => {
    if (name === 'lamp') return db >= 0 ? 1 : 0
    const from = i ? ZONES[i - 1].to : -60
    return clamp((db - from) / (to - from))
  })
}

// Where along them a level stands: which one, and how far through it, or
// null at the foot, where a mark would say nothing.
export const zoneAt = (level) => {
  if (level === null || level <= 0) return null
  const fills = zoneFills(Math.min(level, 1 - 1e-6))
  const i = fills.findLastIndex((fill) => fill > 0)
  return [i, fills[i]]
}

// The name of the segment a level has reached.
export const zoneOf = (level) => {
  const db = clamp(level) * 60 - 60
  return ZONES.find(({ to }) => db < to)?.name ?? 'red'
}

// Levels as they came, and as they are drawn.
const levelsOf = (peaks = []) =>
  ({ peaks, levels: peaks.map((peak) => clamp(peak)) })

export const HOLD_MS = 2000

// How many readings of the meters are kept: about four seconds' worth
// at the 30 a second the host sends.
export const TRAIL = 120

// ---- the past: the meters by the clock, for a picture of any length

// `TRAIL` counts readings, and the timer that sends them is as slow as
// 21 a second where it was asked for 30, so how long ago one was
// cannot be told from it. The past is kept in slots of a thirtieth of
// a second instead, filled by when the host says each reading was.
const PAST_RATE = 30

// How long a picture of the past may be, as it is chosen: so many
// seconds, or everything since the editor opened and the two minutes
// before.
export const PASTS = ['4 s', '10 s', '30 s']
export const ALL_PAST = 'All'
export const LENGTHS = [...PASTS, ALL_PAST]

// A picture is so many columns, each of so many whole slots, so that
// one that slides is never divided anew and nothing in it shimmers.
const PAST_SHAPES = {
  '4 s': { seconds: 4, per: 1, columns: 120 },
  '10 s': { seconds: 10, per: 2, columns: 150 },
  '30 s': { seconds: 30, per: 6, columns: 150 }
}
export const pastShape = (choice) =>
  PAST_SHAPES[choice] ?? PAST_SHAPES[PASTS[0]]

// The shapes a picture that stands still is looked through, from the
// closest: a second of it, slot by slot, to all that is kept so.
export const CLOSER = [
  { seconds: 1, per: 1, columns: 30 },
  ...PASTS.map(pastShape),
  { seconds: 120, per: 24, columns: 150 }
]

// The longest, and a column more, so its oldest is whole.
const PAST_MOST = 120 * PAST_RATE + 24

// Everything there has been, in no more columns than a picture has:
// each is so many slots, `per`, and when there is no more room every
// two become one and the next are twice as long. A column keeps the
// highest and the least of each meter in it, and its levels as they
// stood in the slot that scored most (`score`), for what is worked out
// from several at once. It is null where the sound had stopped, however
// long for: this is a picture of the sound.
export const WHOLE = 200
const eachOf = (pick, a, b) => a.map((v, i) => pick(v, b[i]))
const joined = (a, b) => (a && b
  ? {
      hi: eachOf(Math.max, a.hi, b.hi),
      lo: eachOf(Math.min, a.lo, b.lo),
      ...(b.score > a.score
        ? { at: b.at, score: b.score }
        : { at: a.at, score: a.score })
    }
  : a ?? b)
export const makeWhole = (most = WHOLE) => {
  let columns = []
  let per = 1
  let part = null
  let slots = 0
  let score = () => 0
  const put = (column) => {
    columns = [...columns, column]
    // One short of full, so the one being filled has a place.
    if (columns.length < most) return
    columns = Array.from({ length: Math.ceil(columns.length / 2) },
      (_, i) => joined(columns[2 * i], columns[2 * i + 1] ?? null))
    per *= 2
  }
  const end = () => {
    if (part) put(part)
    ;[part, slots] = [null, 0]
  }
  const hear = (levels, count = 1) => {
    if (levels === null) {
      end()
      if (columns.at(-1)) put(null)
      return
    }
    const one = { hi: levels, lo: levels, at: levels, score: score(levels) }
    for (let i = 0; i < count; i++) {
      part = joined(part, one)
      slots += 1
      if (slots >= per) end()
    }
  }
  return {
    hear,
    scored: (by) => { score = by },
    clear: () => { [columns, per, part, slots] = [[], 1, null, 0] },
    // With the column that is being filled, so the newest is there.
    all: () => ({
      columns: part ? [...columns, part] : columns, per
    })
  }
}

// The past as a picture draws all of it: a value a column, oldest
// first. `read` makes one of a slot's levels; with `alone` it is of
// one meter and `pick` has the highest or the least of it.
export const wholeOf = ({ columns }, read, pick = Math.max, alone = true) =>
  columns.map((column) => {
    if (!column) return null
    if (!alone) return read(column.at)
    return read(pick === Math.min ? column.lo : column.hi)
  })

// What the meters were, slot by slot, oldest first, and how many slots
// there have ever been. `hear` takes the levels, when they were read in
// ms (one that does not say is the slot after the last), and whether
// sound ran since the one before. The host says nothing while no meter
// moves: while sound ran they stood as they were, and while none did
// there was nothing, which is a slot of null.
export const makePast = (most = PAST_MOST) => {
  let past = { slots: [], count: 0 }
  const whole = makeWhole()
  let last = null
  let owed = 0
  const hear = (levels, at = null, ran = true) => {
    const timed = at !== null && last !== null
    const due = timed ? owed + (at - last) * PAST_RATE / 1000 : 1
    const count = Math.max(1, Math.round(due))
    if (timed) owed = clamp(due - count, -1, 1)
    if (at !== null) last = at
    // A slot or two between is the timer being late, and no stop.
    const before = ran || count < 4 ? past.slots.at(-1) ?? null : null
    const between = Array(Math.min(count, most) - 1).fill(before)
    if (between.length) whole.hear(before, between.length)
    whole.hear(levels)
    past = {
      slots: [...past.slots, ...between, levels].slice(-most),
      count: past.count + count
    }
  }
  // What was before the first of these, as [when, levels] oldest first:
  // put in ahead of whatever has been heard already.
  const before = (rows) => {
    const [since, then] = [past, last]
    past = { slots: [], count: 0 }
    whole.clear()
    last = null
    owed = 0
    const near = ([at], i) =>
      !i || (at - rows[i - 1][0]) * PAST_RATE / 1000 < 4
    rows.forEach((row, i) => hear(row[1], row[0], near(row, i)))
    since.slots.forEach((levels, i) => {
      const at = then === null ? null
        : then - (since.slots.length - 1 - i) * 1000 / PAST_RATE
      if (levels) hear(levels, at, i > 0)
    })
  }
  return { hear, before, all: () => past, whole: whole.all, scored: whole.scored }
}

// The past as columns, oldest first and no more than there is room
// for: `read` makes a number of a slot's levels, or null for none, and
// `pick` the one to show of a column's.
export const columnsOf = (
  { slots: kept, count }, { per, columns }, read, pick = Math.max
) => {
  // No further back than is drawn.
  const slots = kept.slice(-per * (columns + 1))
  const first = count - slots.length
  const from = Math.max(Math.floor(first / per),
    Math.floor((count - 1) / per) - columns + 1)
  return slots.reduce((shown, slot, i) => {
    const at = Math.floor((first + i) / per) - from
    if (at < 0) return shown
    const value = slot === null ? null : read(slot)
    const was = shown[at] ?? null
    shown[at] = was === null || value === null
      ? was ?? value
      : pick(was, value)
    return shown
  }, [])
}

// The past as it stood `end` slots ago.
export const pastTo = ({ slots, count }, end) => (end
  ? { slots: slots.slice(0, -end), count: count - end }
  : { slots, count })

// The held peak after a reading of `level` at time `now`.
export const held = (hold, level, now, ms = HOLD_MS) =>
  level >= hold.level || now - hold.at > ms ? { level, at: now } : hold

// ---- two settings that move as one

// Where the other of a pair goes when its lead has moved from where
// the two were taken hold of: alongside it, against it, or to
// whatever the lead leaves of the whole.
export const TIES = {
  linked: (start, lead) => clamp(start.other + lead - start.lead),
  mirrored: (start, lead) => clamp(start.other - (lead - start.lead)),
  opposed: (start, lead) => clamp(1 - lead)
}

// ---- presets: named sets of settings

// Which of a list's choices a preset means: by its name or its place, or a
// switch by true or false. -1 for one it has not got.
const chosenBy = ({ choices }, given) => {
  const at = {
    number: () => given,
    boolean: () => choices.length === 2 ? Number(given) : -1
  }[typeof given]?.() ?? choices.indexOf(given)
  return choices[at] == null ? -1 : at
}

// A preset's settings, given by key in their own terms (a number, a
// choice's name), as a value for every setting: one it does not name
// stays at its default.
export const presetValues = (params, values = {}) => params.map((row) => {
  const given = values[row.key]
  if (given == null) return row.default
  if (row.kind !== 'list') return snap(row, normOf(row, given))
  const at = chosenBy(row, given)
  return at < 0 ? row.default : normOf(row, at)
})

// What a plugin's own preset says that no setting of it has: a key it does
// not know, a choice a list has not got, a number out of reach. Such a one
// would only be left at its default, and nobody would hear of it. One that
// is `newer` says so on purpose.
export const presetFaults = (params, { name, values = {} }) =>
  Object.entries(values).flatMap(([key, given]) => {
    const row = params.find((row) => row.key === key)
    const known = row && (row.kind === 'list'
      ? chosenBy(row, given) >= 0
      : given >= row.lo && given <= row.hi)
    if (known) return []
    return [`the preset "${name}" sets ${key} to ${given}, ` +
      (row ? 'which it cannot be' : 'and there is no such setting')]
  })

// Every setting from what was saved, `of` saying what that has of one,
// from 0 to 1. What it does not say is as it was before there was such a
// setting.
export const savedValues = (params, of) =>
  params.map((row) => of(row) ?? row.unsaid ?? row.default)

// A preset as words that can be sent to someone: what its file on disk
// is, each setting from 0 to 1 and in its own terms.
export const presetWords = (plugin, params, name, values) => {
  const rows = params.map((row, i) => [row, values[i]])
  const meant = rows.filter(([row]) => ['list', 'range'].includes(row.kind))
    .map(([row, norm]) => {
      const is = plainOf(row, norm)
      return [row.key, row.kind === 'list'
        ? { is, name: row.choices[is] }
        : { is }]
    })
  return JSON.stringify({
    plugin,
    name,
    meant: Object.fromEntries(meant),
    values: Object.fromEntries(rows.map(([row, norm]) => [row.key, norm]))
  }, null, 2)
}

// The preset in `text`, or null where it is none of ours: its settings
// from 0 to 1, each as it was meant where it says.
export const presetIn = (text, params) => {
  const said = (() => { try { return JSON.parse(text) } catch { return null } })()
  if (typeof said?.name !== 'string' || typeof said.values !== 'object' ||
    !said.values) return null
  const meantBy = (row, { is, name }) => {
    if (row.kind !== 'list') return Number.isFinite(is) ? normOf(row, is) : null
    const at = row.choices.indexOf(name)
    return at < 0 ? null : normOf(row, at)
  }
  const values = Object.entries(said.values)
    .filter(([, norm]) => Number.isFinite(norm))
    .map(([key, norm]) => {
      const row = params.find((one) => one.key === key)
      const meant = row && meantBy(row, said.meant?.[key] ?? {})
      return [key, clamp(meant ?? norm)]
    })
  return {
    name: said.name.trim().slice(0, 80) || 'Pasted',
    plugin: said.plugin,
    carries: Boolean(said.parts),
    values: Object.fromEntries(values)
  }
}

// What a preset looks like at a glance: its first four numbers.
export const fingerprint = (params, values) => params
  .map((row, i) => [row, values[i]])
  .filter(([row]) => row.kind !== 'list')
  .slice(0, 4)
  .map(([, value]) => value)

// Which presets a view of them shows, and the one `by` steps on from
// `name` among those shown: round at either end, and from one that is
// not among them to the first or the last.
export const presetsIn = (list, view, starred = []) => list.filter((one) =>
  ({ Mine: one.by === 'Mine', Starred: starred.includes(one.name) })[view] ??
    true)

// The tags in what was typed, commas between: each once however it is
// written, and as one of `known` is written where it is one of them.
// No more, nor longer, than the files keep.
export const tagsFrom = (typed, known = []) => {
  const same = (one) => (other) => one.toLowerCase() === other.toLowerCase()
  return typed.split(',')
    .map((one) => one.replace(/\s+/g, ' ').trim().slice(0, 24).trim())
    .filter(Boolean)
    .map((one) => known.find(same(one)) ?? one)
    .filter((one, at, all) => all.findIndex(same(one)) === at)
    .slice(0, 8)
}

// Those of `list` that have every one of `wanted`, by what `tags` says
// each name is tagged with.
export const presetsTagged = (list, tags, wanted) => list.filter(({ name }) =>
  wanted.every((one) => tags[name]?.includes(one)))

export const presetBy = (list, name, by) => {
  const at = list.findIndex((one) => one.name === name)
  if (at < 0) return list[by > 0 ? 0 : list.length - 1]
  return list[(at + by + list.length) % list.length]
}

// Whether a setting is about where sound is sent and where it is
// taken from (`kit::send`). That is how a plugin sits in a project
// and no part of its sound, so no preset says it: only a plugin that
// is a sender and nothing else has presets of it.
export const aboutSending = ({ key }) =>
  /^(send(_|$)|key_(sent|wait))/.test(key)

// The settings a preset would move from where they are now, leaving
// the locked ones alone: [index, before, after].
export const presetMoves = (now, to, locked = []) => to
  .map((after, index) => [index, now[index], after])
  .filter(([index, before, after]) =>
    before !== after && !locked.includes(index))

// ---- what each song used (docs/decisions/0022)

const DAY = 24 * 60 * 60

// How long ago `at` was, in seconds both, as a person would say it.
export const ago = (at, now) => {
  const days = Math.floor(Math.max(0, now - at) / DAY)
  if (days < 1) return 'today'
  if (days < 2) return 'yesterday'
  const [n, unit] = days < 14
    ? [days, 'day']
    : days < 60
      ? [Math.floor(days / 7), 'week']
      : days < 365
        ? [Math.floor(days / 30), 'month']
        : [Math.floor(days / 365), 'year']
  return `${n} ${unit}${n === 1 ? '' : 's'} ago`
}

// Those kept, by song and then by channel, the song saved last first.
// `typed` is looked for in every word there is about one, so "bass
// water" finds the bass in Slow Water; with `every` the other plugins
// on those channels are there too.
export const songsBy = (list, plugin, { typed = '', every = false } = {}) => {
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean)
  const shown = list
    .filter((one) => every || one.plugin === plugin)
    .filter((one) => {
      const said = [one.song, one.channel, one.name, one.plugin, one.moved]
        .join(' ').toLowerCase()
      return words.every((word) => said.includes(word))
    })
  const songs = [...new Set(shown.map((one) => one.song))].map((song) => {
    const items = shown.filter((one) => one.song === song)
    const channels = [...new Set(items.map((one) => one.channel))]
      .sort((a, b) => a.localeCompare(b, undefined, { numeric: true }))
      .map((channel) => ({
        channel, items: items.filter((one) => one.channel === channel)
      }))
    return { song, at: Math.max(...items.map((one) => one.at)), channels }
  })
  return songs.sort((a, b) => b.at - a.at)
}

// What could go, each with why and which, the surest first. One that
// fits two reasons is under the first alone, so that the counts add up
// and nothing is asked about twice.
const LATE = 10 * 60
const YEAR = 365 * DAY
export const tidyOf = (list, now) => {
  const last = {}
  list.forEach((one) => {
    last[one.song] = Math.max(last[one.song] ?? 0, one.at)
  })
  const same = new Set()
  const twice = new Set([...list].sort((a, b) => b.at - a.at)
    .filter((one) => {
      const said = JSON.stringify([one.plugin, one.moved, one.values, one.more])
      if (same.has(said)) return true
      same.add(said)
      return false
    }).map((one) => one.id))
  const why = [
    ['As it starts, with nothing moved', (one) => !one.moved && !one.more],
    ['The same as a newer one', (one) => twice.has(one.id)],
    ['Not in its song\'s last save', (one) => last[one.song] - one.at > LATE],
    ['Not saved for a year', (one) => now - one.at > YEAR]
  ]
  const gone = new Set()
  return why.map(([what, fits]) => {
    const ids = list.filter((one) => !gone.has(one.id) && fits(one))
      .map((one) => one.id)
    ids.forEach((id) => gone.add(id))
    return { what, ids }
  }).filter(({ ids }) => ids.length)
}

// A person's own presets that say what another of them says already:
// all but the first by name.
export const twiceOf = (presets) => {
  const said = new Set()
  return presets.filter(({ values, more }) => {
    const rows = Object.entries(values).sort(([a], [b]) => a < b ? -1 : 1)
    const one = JSON.stringify([rows, more])
    return said.has(one) || !said.add(one)
  }).map(({ name }) => name)
}

// ---- what the person has chosen for every editor of ours

export const PREFS = {
  hold: ['Off', '2 s', 'Until pressed'],
  motion: ['Full', 'Still'],
  fine: ['With Shift', 'Always'],
  fall: ['Fast', 'Medium', 'Slow'],
  // Whether what goes into an equaliser is drawn behind what comes
  // out of it.
  before: ['Shown', 'Away'],
  // How wide the columns of that sound are, and how quickly they go to
  // where it is; and the keys along the bottom of it.
  grain: ['Fine', 'Medium', 'Broad'],
  pace: ['Quick', 'Medium', 'Slow'],
  // How much each octave of it is lifted over the one under it, as most
  // music falls toward the top; and how far down it is drawn.
  leans: ['As it is', '3 dB', '4.5 dB', '6 dB'],
  deep: ['60 dB', '96 dB', '120 dB'],
  // Whether its lowest notes are told apart, for a longer wait.
  lows: ['Quick', 'Fine'],
  // Whether what comes out of an equaliser is drawn as one sound, or as
  // two: the middle and the sides, or the left and the right.
  parts: ['Together', 'Middle, sides', 'Left, right'],
  piano: ['Shown', 'Away'],
  // How many dB either way its picture has a line at, where the bands
  // on it go no further.
  reach: ['3 dB', '6 dB', '12 dB', '24 dB'],
  // Whether how much there is of every band goes by quarters.
  snap: ['In quarters', 'Free'],
  // How close a limiter's picture is looked at (`limit.js`).
  zoom: ['1x', '2x', '4x'],
  // Which of the levels in it are drawn: both, one of them, or what
  // was taken from the one to make the other.
  shown: ['In and out', 'In', 'Out', 'Taken'],
  // Whether what hangs from its ceiling is, and where it has one, the
  // loudness under it: away, the rest has its room.
  taken: ['Shown', 'Away'],
  loud: ['Shown', 'Away'],
  // How far back the two stereo readings look.
  back: ['0.1 s', '0.3 s', '1 s', '3 s'],
  // What the room of a full screen goes to.
  screen: ['Picture', 'Everything']
}

export const PREF_DEFAULTS = {
  hold: '2 s',
  motion: 'Full',
  fine: 'With Shift',
  fall: 'Medium',
  before: 'Shown',
  grain: 'Fine',
  pace: 'Quick',
  leans: 'As it is',
  deep: '96 dB',
  lows: 'Quick',
  parts: 'Together',
  piano: 'Shown',
  reach: '12 dB',
  snap: 'In quarters',
  zoom: '1x',
  shown: 'In and out',
  taken: 'Shown',
  loud: 'Shown',
  back: '0.3 s',
  screen: 'Picture'
}

// Saved choices over the defaults, dropping any no longer offered.
export const prefsFor = (saved) => Object.fromEntries(
  Object.entries(PREF_DEFAULTS).map(([key, standard]) =>
    [key, PREFS[key].includes(saved?.[key]) ? saved[key] : standard])
)

// These, the theme, the density and how long a picture of the past is
// are kept by the page, which one
// host's editors share. The host side keeps them too, each under its
// own name in one small file, so they hold in every host and an
// editor open somewhere else follows at once: the page says each as
// it is chosen and is told what is kept. "The store" below is that.
const CHOSEN = {
  theme: ['light', 'dark', 'system'],
  density: DENSITIES,
  past: LENGTHS,
  ...PREFS
}
// What the store calls having chosen nothing, where that has a name.
const UNCHOSEN = { theme: 'system' }

// What to do about what the store holds. `told` is its choices by
// name and `mine` the page's own, with nothing for one never made.
// One the store has, that this page offers and does not already
// have, is taken. One the store has never been told and this page
// has is sent, so the first editor to open after a store arrives
// brings a person's choices with it.
// A theme may be one of a person's own, by its name, which the page
// may not have been told of yet.
const offered = (name, value) => CHOSEN[name].includes(value) ||
  (name === 'theme' && aTheme({ name: value, base: 'dark' }))

export const choicesFor = (told, mine) => {
  const names = Object.keys(CHOSEN)
  const pick = (keep, from) => Object.fromEntries(
    names.filter(keep).map((name) => [name, from[name]]))
  return {
    take: pick((name) => offered(name, told[name]) &&
      told[name] !== (mine[name] ?? UNCHOSEN[name]), told),
    send: pick((name) => told[name] == null && mine[name] != null, mine)
  }
}

// Something small a page wants to find as it was left, such as a
// part of it put away: kept by `key` in `store` (the browser's own,
// unless a test gives another), beside the choices above. A store
// that cannot be read or written is one where nothing was kept.
const KEPT_KEY = 'kit-kept'
const ownStore = () => {
  try { return window.localStorage } catch { return null }
}
export const kept = (key, store = ownStore()) => {
  try { return JSON.parse(store.getItem(KEPT_KEY) ?? '{}')[key] } catch {}
}
export const keep = (key, value, store = ownStore()) => {
  try {
    const all = JSON.parse(store.getItem(KEPT_KEY) ?? '{}')
    store.setItem(KEPT_KEY, JSON.stringify({ ...all, [key]: value }))
  } catch {}
}

// How long a meter holds its peak, in milliseconds.
export const holdFor = (choice) =>
  ({ Off: 0, 'Until pressed': Infinity })[choice] ?? HOLD_MS

// ---- the sound itself, for a picture to draw

// Where to start drawing `samples` so a steady wave stands still: the
// first place it climbs through zero that leaves `span` samples after
// it, or the start if it never does.
export const steady = (samples, span) => {
  const last = samples.length - span
  const at = samples.findIndex((v, i) =>
    i > 0 && i <= last && samples[i - 1] <= 0 && v > 0)
  return at < 0 ? 0 : at
}

// The spectrum of `samples`: how loud each band is, in dB against a
// full-scale sine, for the first half of as many bands as the largest
// power of two of samples. Band `k` is at `k * rate / size` Hz.
export const spectrum = (samples) => {
  const size = 2 ** Math.floor(Math.log2(Math.max(2, samples.length)))
  const from = samples.length - size
  // A Hann window, so a tone between two bands does not smear.
  const re = Float64Array.from({ length: size }, (_, i) =>
    (samples[from + i] ?? 0) * (0.5 - 0.5 * Math.cos(2 * Math.PI * i / size)))
  const im = new Float64Array(size)
  // In place, as the transform is always written: bit-reversed order
  // first, then butterflies of doubling width.
  for (let i = 1, j = 0; i < size; i++) {
    let bit = size >> 1
    for (; j & bit; bit >>= 1) j ^= bit
    j ^= bit
    if (i < j) [re[i], re[j]] = [re[j], re[i]]
  }
  for (let width = 2; width <= size; width *= 2) {
    const turn = -2 * Math.PI / width
    for (let start = 0; start < size; start += width) {
      for (let k = 0; k < width / 2; k++) {
        const [cos, sin] = [Math.cos(turn * k), Math.sin(turn * k)]
        const [a, b] = [start + k, start + k + width / 2]
        const [xr, xi] = [re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos]
        ;[re[b], im[b]] = [re[a] - xr, im[a] - xi]
        ;[re[a], im[a]] = [re[a] + xr, im[a] + xi]
      }
    }
  }
  // A full-scale sine through a Hann window peaks at a quarter of the
  // size; that is 0 dB.
  return Array.from({ length: size / 2 }, (_, k) =>
    20 * Math.log10(Math.max(1e-9, Math.hypot(re[k], im[k]) / (size / 4))))
}

// What a setting says of itself beside its name: the controller it has
// learned, that it is waiting for one, that presets leave it alone.
export const tagFor = (id, learn, locked, alone = false) => {
  const cc = learn?.map[id]
  const said = [
    learn?.waiting === id ? 'move a controller' : null,
    cc == null
      ? null
      : `CC ${cc}${learn.presses?.includes(id) ? ', by press' : ''}`,
    locked ? 'locked' : null,
    alone ? 'alone' : null
  ].filter(Boolean)
  return said.length ? ` (${said.join(', ')})` : ''
}

// How fast a meter's bar falls, as a share of its 60 dB a second: it
// rises at once and comes down at this pace, so it can be read.
export const fallFor = (choice) =>
  ({ Fast: 40, Slow: 10 }[choice] ?? 20) / 60

// Where a falling bar is `seconds` later: never under the level now.
export const fallen = (shown, level, seconds, rate) =>
  Math.max(level, shown - rate * Math.max(0, seconds))

const LEAST_FIT = 0.6

// The size, as a share of its full size, at which text `wide` across
// fits in `room`: never under `least`, where it is cut short instead.
export const textFit = (wide, room, least = LEAST_FIT) =>
  wide <= room || wide <= 0 ? 1 : Math.max(least, room / wide)

// ---- the store: what the host last said, folded message by message

// ---- a mix set band by band (docs/multiband.md)

// The same numbers as kit_dsp::bands has them: the page draws and
// keeps to what the plugin does.
export const MOST_BANDS = 6
export const NARROWEST_HZ = 50
export const LOWEST_HZ = 25
export const BAND_LATENCIES = [5, 10, 20, 40]
const BAND_REACH = 2000
const BAND_TOP = 20000
const BAND_FLOOR = 20

// Bands as the plugin keeps them: borders in order, no band narrower
// than it may be, none outside what can be heard, mixes from nought
// to one. `{ count, borders, mixes }`, borders in Hz.
export const bandsKept = ({ count, borders, mixes }) => {
  const n = clamp(Math.round(count), 1, MOST_BANDS)
  const kept = borders.slice(0, n - 1).reduce((done, hz, k) => {
    const floor = k ? done[k - 1] + NARROWEST_HZ : LOWEST_HZ
    const room = (n - 2 - k) * NARROWEST_HZ
    return [...done, clamp(hz, floor, Math.max(BAND_TOP - room, floor))]
  }, [])
  return {
    count: n,
    borders: kept,
    mixes: mixes.slice(0, n).map((m) => clamp(m, 0, 1))
  }
}

// The latency these bands need, in milliseconds: none for one band,
// and otherwise the shortest filter that still finishes the narrowest
// of them. The lowest band counts as twice as wide as its border is
// high. Told apart at once they need none. As BandMix::latency_ms, case
// for case.
export const bandLatency = (bands, atOnce = false) => {
  const { count, borders } = bandsKept(bands)
  if (count < 2 || atOnce) return 0
  const narrowest = borders.reduce(
    (least, hz, k) => (k ? Math.min(least, hz - borders[k - 1]) : least),
    2 * borders[0])
  return BAND_LATENCIES.find((ms) => BAND_REACH / ms <= narrowest) ??
    BAND_LATENCIES[BAND_LATENCIES.length - 1]
}

// Where along the picture a frequency is, 0 to 1, and back: octaves
// are as wide as each other.
export const bandT = (hz) =>
  clamp(Math.log(hz / BAND_FLOOR) / Math.log(BAND_TOP / BAND_FLOOR), 0, 1)
export const bandHz = (t) =>
  BAND_FLOOR * Math.pow(BAND_TOP / BAND_FLOOR, clamp(t, 0, 1))

// The band a frequency is in, counted from nought.
export const bandOf = (bands, hz) =>
  bands.borders.filter((border) => border <= hz).length

// The band at `hz` cut in two there, each half with its mix, or null
// where there is no room: six bands already, or a half too narrow.
export const bandSplit = (bands, hz) => {
  const k = bandOf(bands, hz)
  const [below, above] = [bands.borders[k - 1] ?? 0, bands.borders[k] ?? BAND_TOP + NARROWEST_HZ]
  const fits = hz - below >= (k ? NARROWEST_HZ : LOWEST_HZ) &&
    above - hz >= NARROWEST_HZ
  if (bands.count >= MOST_BANDS || !fits) return null
  return {
    count: bands.count + 1,
    borders: [...bands.borders.slice(0, k), Math.round(hz), ...bands.borders.slice(k)],
    mixes: [...bands.mixes.slice(0, k + 1), ...bands.mixes.slice(k)]
  }
}

// Border `k` taken away: the bands either side become one, with the
// mix of the lower.
export const bandMerge = (bands, k) => ({
  count: bands.count - 1,
  borders: bands.borders.filter((_, i) => i !== k),
  mixes: bands.mixes.filter((_, i) => i !== k + 1)
})

// The bands' mixes as one number, for a picture that has room for
// one: each weighed by how many octaves it covers.
export const bandsMean = (bands) => {
  const edges = [BAND_FLOOR, ...bands.borders, BAND_TOP].map(bandT)
  return bands.mixes.reduce(
    (sum, mix, k) => sum + mix * (edges[k + 1] - edges[k]), 0)
}

// The mix at a frequency as the filter makes it: each border is
// crossed over as many Hz as a filter `ms` long needs, the same count
// of Hz wherever it is, so wide down low and a hair up high.
export const bandCurve = (bands, hz, ms) => {
  const wide = 0.85 * BAND_REACH / Math.max(ms, BAND_LATENCIES[0])
  return bands.borders.reduce((mix, border, k) => {
    const t = clamp((hz - border) / wide + 0.5, 0, 1)
    const over = t * t * (3 - 2 * t)
    return mix + (bands.mixes[k + 1] - bands.mixes[k]) * over
  }, bands.mixes[0])
}

// The same with no latency (kit_dsp's `Split`): each border falls at 24 dB
// an octave either way, built up from the lowest.
export const bandSlopes = (bands, hz) =>
  bands.borders.reduce((mix, border, k) => {
    const over = (hz / border) ** 4
    return (mix + bands.mixes[k + 1] * over) / (1 + over)
  }, bands.mixes[0])

// ---- the stereo picture: how alike the left and the right are

// The left and the right of what is heard, from the sound as the host
// sends it: `output` is their mean and `side` half their difference.
// A plugin with one channel out sends no sides, and is its own both.
export const sidesOf = (signal) => {
  const side = signal?.side ?? []
  const mid = signal?.output ?? []
  return {
    left: mid.map((m, i) => m + (side[i] ?? 0)),
    right: mid.map((m, i) => m - (side[i] ?? 0))
  }
}

// How alike two sides are, as kit_dsp::Correlation has it: one for
// the same sound on both, nought for nothing in common, minus one for
// the same sound upside down on one. Silence, and one side alone, are
// nought: there is nothing there to disagree about.
export const alikeOf = (left, right) => {
  const sum = (f) => left.reduce((acc, l, i) => acc + f(l, right[i] ?? 0), 0)
  const size = Math.sqrt(sum((l) => l * l) * sum((l, r) => r * r))
  return size > 1e-10 ? clamp(sum((l, r) => l * r) / size, -1, 1) : 0
}

// How much louder the right is than the left in dB, under nought where
// the left is the louder, as `Scope::leans` has it: silence leans
// neither way, and one side alone goes as far as is told.
const LEANS_MOST = 60
export const leansOf = (left, right) => {
  const power = (side) => Math.max(1e-10,
    side.reduce((sum, v) => sum + v * v, 0) / Math.max(1, side.length))
  return clamp(10 * Math.log10(power(right) / power(left)),
    -LEANS_MOST, LEANS_MOST)
}

// That in words: the louder side, and by how much. A tenth at a time
// up to ten, where a tenth still says something.
const leansBy = (db) => {
  const far = Math.abs(db)
  return far.toFixed(far < 9.95 ? 1 : 0)
}
export const leansSays = (db) => {
  if (db === null) return ''
  const by = leansBy(db)
  if (by === '0.0') return by
  const side = db < 0 ? 'L' : 'R'
  return Math.abs(db) >= LEANS_MOST ? `${side} only` : `${side} ${by}`
}

// The loudest of some samples in decibels, or null for silence.
export const peakDb = (samples) => {
  const peak = samples.reduce((top, v) => Math.max(top, Math.abs(v)), 0)
  return peak > 1e-5 ? 20 * Math.log10(peak) : null
}

// How long the picture of left against right remembers, in seconds
// of sound, and the most moments it keeps.
export const STEREO_FADES = 1
const TRAIL_MOST = 48

// The picture's memory with the newest sound added: each moment is
// when it was, in seconds of sound, and the samples that are new
// since the moment before, as the host sends the latest two thousand
// each time and some of them it has sent already. What is older than
// the picture remembers is let go. A host that does not say how much
// sound has gone by is taken to send a thirtieth of a second each
// time, all of it new.
export const stereoTrail = (trail, signal) => {
  const last = trail[trail.length - 1]
  const told = signal.at !== undefined
  const at = told ? signal.at / signal.rate : (last ? last.at + 1 / 30 : 0)
  // A count that has gone back is another run of sound.
  const before = last && at < last.at ? [] : trail
  const prior = before[before.length - 1]
  const fresh = told && prior
    ? Math.round((at - prior.at) * signal.rate)
    : signal.output.length
  const newest = (samples) => samples.slice(-Math.max(1, fresh))
  return [
    ...before.filter((moment) => at - moment.at < STEREO_FADES),
    { at, output: newest(signal.output), side: newest(signal.side ?? []) }
  ].slice(-TRAIL_MOST)
}

// How far a header folds: the fewest steps, tried in order from none,
// at which it fits, and every step when it fits at none. `fits(n)`
// lays it out with the first `n` steps folded and says whether it
// holds. Taken from the first product that brings its own page, whose
// bar keeps to one line this way.
export const foldsFor = (fits, count) =>
  Array.from({ length: count + 1 }, (_, n) => n)
    .find((n) => fits(n)) ?? count

// Readings that carry their time, as lines across a picture drawn
// against the clock: `readings` are { at, value } oldest first, `at`
// in seconds, a null value a break in the line. The newest sits
// `head` px from the left and older ones run left at `speed` px a
// second, falling off the edge; `y` says how high a value is drawn.
// Because where a reading is depends on `now` and not on when one
// last came, a picture drawn every frame moves evenly however
// unevenly it is told. `tip` is where the line ends, or null when the
// last reading is a break.
export const sweep = (readings, { now, head, speed, y }) => {
  const placed = readings.map(({ at, value }) => {
    const x = head - (now - at) * speed
    return value === null || x < 0 ? null : [x, y(value)]
  })
  const lines = placed.reduce((all, point, i) => {
    if (!point) return all
    return placed[i - 1]
      ? [...all.slice(0, -1), [...all.at(-1), point]]
      : [...all, [point]]
  }, [])
  const tip = placed.at(-1) ? lines.at(-1).at(-1) : null
  return { lines, tip }
}

// The page's own clock, in seconds.
const pageClock = () => window.performance.now() / 1000

// Readings of the meters by the page's clock, each at the moment it
// was read. The host side says when that was by a clock of its own, and
// each comes a little late, some later than others: the least late of
// them says how the two clocks stand. One that says no time is taken as
// read when it came. `ran` says whether sound ran since the one before:
// where it had stopped there is a break. Meters are not said while none
// has moved, so where a while went by with nothing said the last one
// held until just before the next.
const READ_EVERY = 1 / 30
export const makeReadings = (seconds = PAST_MOST / PAST_RATE) => {
  let all = []
  let apart = Infinity
  const hear = (value, told, now, ran = true) => {
    if (told !== null) apart = Math.min(apart, now - told / 1000)
    const last = all.at(-1)
    const at = Math.max(last?.at ?? -Infinity,
      told === null ? now : told / 1000 + apart)
    const held = last && at - last.at > READ_EVERY * 2
      ? [{ at: at - READ_EVERY, value: ran ? last.value : null }]
      : []
    all = [...all.filter((one) => one.at >= at - seconds - 0.5),
      ...(ran || !last ? [] : [{ at: last.at, value: null }]),
      ...held, { at, value }]
  }
  // What was before them, as [seconds ago, value] oldest first.
  const before = (rows, now) => {
    const since = all
    all = []
    const upTo = since[0]?.at ?? Infinity
    rows.map(([ago, value]) => [now - ago, value])
      .filter(([at]) => at < upTo)
      .forEach(([at, value], i, of) => {
        const ran = !i || at - of[i - 1][0] < READ_EVERY * 4
        hear(value, null, at, ran)
      })
    all = [...all, ...since]
  }
  return { hear, before, all: () => all }
}

// Those of `readings` that a picture `seconds` wide shows at `now`:
// half a second past its edge is kept, so a line runs off the edge and
// does not stop short of it, and the last one holds until now.
export const heardTo = (readings, now, seconds) => {
  const shown = readings.filter(({ at }) => at >= now - seconds - 0.5)
  const last = readings.at(-1)
  return last && last.at < now ? [...shown, { at: now, value: last.value }] : shown
}

// How much of its ink a moment that many seconds old still has: all
// of it now and none once the picture has forgotten it, going fastest
// at first, as the eye expects of something fading.
export const trailInk = (age) => (1 - clamp(age / STEREO_FADES, 0, 1)) ** 2

// How long the trace of the number remembers, in seconds of sound.
export const ALIKE_REMEMBERS = 10

// The trace with the newest reading added, `at` seconds into the
// sound, and what is older than it remembers let go. A time that has
// gone back is another run of sound; nothing measured adds nothing.
export const alikeTrace = (trace, at, alike, leans) => {
  if (alike === null || alike === undefined) return trace
  const last = trace[trace.length - 1]
  const before = last && at < last.at ? [] : trace
  return [
    ...before.filter((moment) => at - moment.at < ALIKE_REMEMBERS),
    { at, alike, ...(leans === undefined ? {} : { leans }) }
  ]
}

// The furthest each band went over the same ten seconds: the least alike
// its sides were, and the most either was the louder by. `past` is
// `{ at, bands }`, and a band that said nothing throughout is null.
export const furthestBands = (past) => [0, 1, 2, 3, 4].map((i) => {
  const said = past.map(({ bands }) => bands?.[i]).filter(Boolean)
  return said.length
    ? [Math.min(...said.map(([alike]) => alike)),
        said.map(([, leans]) => leans)
          .reduce((a, b) => (Math.abs(b) > Math.abs(a) ? b : a))]
    : null
})

// The other way to draw left against right: how far the sound reaches
// in each of `rays` directions, from hard left through straight up,
// the middle, to hard right. A sample and its opposite lie on one
// line through the middle, so they are one direction. It is read at a
// glance and it loses the shape, which is what the dots are for.
// A record of the furthest it has reached that way in all, kept as the
// picture was drawn at the time: `by` is how much it was drawn up by.
export const furthest = (record, reach, by) =>
  reach.map((far, ray) => Math.max(record?.[ray] ?? 0, Math.min(1, far * by)))
// The line drawn round all of that, as across and up: nothing the sound
// did lies outside it, and one stray sample is a corner and no spike.
export const roundOf = (record) => {
  const half = record.map((far, ray) => {
    const a = (ray / (record.length - 1) - 0.5) * Math.PI
    return [Math.sin(a) * far, Math.cos(a) * far]
  })
  const points = [...half, ...half.map(([x, y]) => [-x, -y])]
    .sort((a, b) => a[0] - b[0] || a[1] - b[1])
  // Turns right, or not at all, at the last but one: it is inside.
  const inside = ([a, b], [c, d], [e, f]) =>
    (c - a) * (f - b) - (d - b) * (e - a) <= 1e-12
  const side = (all) => all.reduce((line, point) => {
    const kept = [...line]
    while (kept.length > 1 && inside(kept.at(-2), kept.at(-1), point)) {
      kept.pop()
    }
    return [...kept, point]
  }, []).slice(0, -1)
  return [...side(points), ...side([...points].reverse())]
}
export const fanOf = (output, side, rays = 61) => {
  const reach = new Array(rays).fill(0)
  output.forEach((m, i) => {
    const s = side[i] ?? 0
    const far = Math.hypot(m, s)
    if (!far) return
    const ray = rayOf(m, s, rays)
    reach[ray] = Math.max(reach[ray], far)
  })
  return reach
}
const rayOf = (m, s, rays) => {
  const [x, y] = m >= 0 ? [-s, m] : [s, -m]
  return Math.round((Math.atan2(x, y) / Math.PI + 0.5) * (rays - 1))
}

// Whether the left or the right clipped at a sample told as their
// middle and side, and which rays of the fan have one that did.
const clippedAt = (m, s) => clips(m + s) || clips(m - s)
export const fanClips = (output, side, rays = 61) => {
  const marked = new Array(rays).fill(false)
  output.forEach((m, i) => {
    const s = side[i] ?? 0
    if (clippedAt(m, s)) marked[rayOf(m, s, rays)] = true
  })
  return marked
}

// Where a pitch is along the strip of the sides by pitch, from 20 Hz
// at 0 to 20 kHz at 1, each tenfold a third of the way, and back.
export const spreadT = (hz) =>
  clamp(Math.log(Math.max(hz, 1e-9) / 20) / Math.log(1000), 0, 1)
export const spreadHz = (t) => 20 * Math.pow(1000, clamp(t, 0, 1))

// Where the guard lands when it is dragged to `t` along that strip:
// on one of its own steps, never past where it can go, and off the
// strip's start it is Off.
export const guardAt = (row, t) => (t <= 0
  ? row.lo
  : clamp(Math.round(spreadHz(t) / row.step) * row.step,
    row.lo + row.step, row.hi))

// A reading eased toward the newest, so a number can be read: `by` of
// the way each time, and all the way from nothing.
export const eased = (shown, next, by = 0.35) =>
  (shown === null ? next : shown + (next - shown) * by)

// ---- the equaliser: its curve as the page draws it. A band is
// `{ on, shape, hz, gain, q, slope, place, follows, range }`, each in
// its own terms: `shape` and `place` as their place in the lists
// below, `slope` in dB an octave. The curve is the analog one, as
// `kit_dsp::Eq` is fitted to it (`docs/eq.md`), so what is drawn is
// what is heard.

export const EQ_SHAPES = [
  'Bell', 'Low shelf', 'High shelf', 'Low cut', 'High cut', 'Notch',
  'Band pass', 'Tilt', 'All pass'
]
export const EQ_PLACES = ['Both', 'Left', 'Right', 'Mid', 'Side']
// What each part is, for the list the part is chosen from.
export const EQ_PLACE_NOTES = [
  'left and right alike', 'the left alone', 'the right alone',
  'what the two sides share', 'what differs between them'
]
// The settings of one band, in the order the kit lists them.
export const EQ_FIELDS = [
  'on', 'shape', 'hz', 'gain', 'q', 'slope', 'place', 'follows', 'threshold',
  'range', 'reach', 'attack', 'release', 'below', 'relative', 'keyed'
]
// The pitches the picture runs between.
export const EQ_FROM = 20
export const EQ_TO = 20000
const EQ_FLAT = Math.SQRT1_2
const [BELL, LOW_SHELF, HIGH_SHELF, LOW_CUT, HIGH_CUT, NOTCH, BAND_PASS, TILT] =
  [0, 1, 2, 3, 4, 5, 6, 7]

// A cut's slope past all those: a wall, for a band that has it.
export const EQ_WALL = Infinity
// And a tilt's: one straight line, a fifth of its gain an octave.
export const EQ_STRAIGHT = -1
const STRAIGHT_FROM = 10
const isCut = (shape) => shape === LOW_CUT || shape === HIGH_CUT
const isShelf = (shape) =>
  shape === LOW_SHELF || shape === HIGH_SHELF || shape === TILT

// Whose circuit a shelf is (`kit::EQ_CURVES`): nobody's, a passive
// equaliser's, a tone control's or a console's; or one of `kit::EQ_UNITS`,
// which go on from there: a later console's two and the first tone
// control's; or of `kit::EQ_FURTHER`, which go on again: one that only lifts,
// the first parametric's and a whole console channel's. `hasCurve` is which
// shapes each has.
export const EQ_PASSIVE = 1
export const EQ_FEEDBACK = 2
export const EQ_CONSOLE = 3
export const EQ_STEADY = 4
export const EQ_BROAD = 5
export const EQ_SLIDING = 6
export const EQ_LIFTING = 7
export const EQ_OPENED = 8
export const EQ_CHANNEL = 9
const EQ_CURVES = [
  'clean', 'passive', 'feedback', 'console', 'steady', 'broad', 'sliding',
  'lifting', 'opened', 'channel'
]
const isDesk = (curve) => curve === EQ_STEADY || curve === EQ_BROAD
// Whether an old unit's bell has a width to set.
const hasWidth = (curve) =>
  curve === EQ_PASSIVE || curve === EQ_OPENED || curve === EQ_CHANNEL ||
  isDesk(curve)
// Not said, it is whether any has one: the channel has all that any has.
const hasCurve = (shape, curve = EQ_CHANNEL) =>
  (shape === LOW_SHELF && curve !== EQ_LIFTING) || shape === HIGH_SHELF ||
  ((shape === BELL || shape === LOW_CUT) && curve === EQ_CONSOLE) ||
  (isCut(shape) && curve === EQ_CHANNEL) ||
  (shape === BELL && (hasWidth(curve) || curve === EQ_LIFTING))
// Which of those three settings come to, the last going first where it says
// one (`EqCurve::chosen`). A place it keeps for a later one is none.
const curveBy = (curve, unit, further = 0) => {
  if (further > 0 && EQ_CURVES[EQ_SLIDING + further]) {
    return EQ_SLIDING + further
  }
  return unit > 0 ? EQ_CONSOLE + unit : curve
}
// What each of `EQ_CURVES` is, for the pill that chooses one.
const CURVES_SAY = [
  'Clean, or an old unit\'s, with the shape its parts give it.',
  'An old passive one\'s. Width makes a dip past a lift.',
  'An old tone control\'s, starting at one pitch at any gain.',
  'An old desk\'s. Its low cut has a slope and a rise of its own.',
  'A later desk\'s. Its bell keeps its width as you turn it.',
  'That desk switched over. Its bell is broad until turned far.',
  'The first tone control\'s. Less of its highs is higher ones.',
  'One whose top only lifts. More of it reaches further down.',
  'The first parametric\'s: a bell opened out on one side.',
  'A whole desk channel\'s. Width turns its shelves into peaks.'
]
// The passive one's bell is a unit's own, with nothing of the shelf's in it.
const BELL_SAYS =
  'Old passive ones\'. A little is narrow, some broad, all narrow.'
const curveOf = ({ shape, curve }) => (hasCurve(shape, curve) ? curve || 0 : 0)

// How narrow a bell is that narrows with its gain, by the Q it is set to:
// as `EqBand::narrowing` in kit/dsp/src/eq.rs, which says why.
export const eqNarrowed = (q, gain, range = 0) => {
  const far = Math.max(Math.abs(gain),
    Math.abs(clamp(gain + range, -30, 30)))
  return clamp(q * ((far ** 2 + 2.4) / 38.4) ** 0.25, 0.1, 40)
}

// Whether a band can follow the level: it has a gain.
export const eqCanFollow = ({ shape }) => eqHasGain(shape)

// Whether a shape has a gain to set.
export const eqHasGain = (shape) => shape === BELL || isShelf(shape)

// The numbers a band of this shape is set by, in the order the sheet
// shows them: a bell has a gain and a width, a shelf a gain and a
// slope, a cut a slope and how much it rings, and the rest a width.
// Where a cut can be a wall it says so last, and one that is has
// neither slope nor ring; and a tilt that is a straight line has no
// slope to choose. `bend` is whether a shelf has a width of its own, and
// `flat` whether a bell is level on top, which gives it a slope as well. A
// shelf of a circuit's, `curve`, has the circuit's slope, and a width only
// where that is its cut turned up, a passive low one, or how much of a peak
// it is, a channel's. A console's cut has all but its pitch from its circuit. A cut of 6 dB an octave or under,
// `lean`, has no corner to ring at.
export const eqShows = (shape, wall, how = {}) => {
  const { straight, bend, flat, curve, lean } = how
  if (isCut(shape)) {
    if (curveOf({ shape, curve })) return ['hz']
    return wall === true
      ? ['hz', 'wall']
      : ['hz', 'slope', ...(lean ? [] : ['ring']),
          ...(wall === false ? ['wall'] : [])]
  }
  if (shape === TILT && straight) return ['hz', 'gain']
  if (curveOf({ shape, curve })) {
    const bends = bend && isShelf(shape) && (curve === EQ_CHANNEL ||
      (curve === EQ_PASSIVE && shape === LOW_SHELF))
    return ['hz', 'gain', ...(bends ? ['bend'] : []),
      ...(shape === BELL && hasWidth(curve) ? ['q'] : [])]
  }
  if (isShelf(shape)) {
    return ['hz', 'gain', 'slope', ...(bend && shape !== TILT ? ['bend'] : [])]
  }
  return shape === BELL
    ? ['hz', 'gain', 'q', ...(flat ? ['slope'] : [])]
    : ['hz', 'q', ...(flat && hasFlat(shape) ? ['slope'] : [])]
}

// Whether a shape can have a flat top: a bell, and a notch or a band pass,
// which has steep sides then.
const hasFlat = (shape) =>
  shape === BELL || shape === NOTCH || shape === BAND_PASS

// The slope a band of this shape really has: a cut 1 to 96 or a wall, a
// shelf or a tilt 1 to 12, or to 96 where it is to be `steep`, a `flat`
// bell 12 to 48, such a notch or band pass one of the sixes there, and the
// rest what they are.
export const eqSlope = (shape, slope, flat, steep) => {
  if (shape === TILT && slope === EQ_STRAIGHT) return slope
  if (isCut(shape) && slope === EQ_WALL) return slope
  const whole = Math.round(slope)
  if (isCut(shape)) return clamp(whole, 1, 96)
  if (shape === BELL && flat) return clamp(whole, 12, 48)
  if (hasFlat(shape) && flat) return Math.round(clamp(whole, 12, 48) / 6) * 6
  return isShelf(shape) ? clamp(whole, 1, steep ? 96 : 12) : 12
}

// The slope a band's setting for it says, by its place in the list, and
// the place of one.
const eqSlopeOf = (at) => at + 6
const slopeAt = (slope) => slope - 6
// The slope of a band whose setting for it says `slope` and whose setting
// for one gentler says `gentle`, by how much under 6 it is.
const eqGentle = (shape, slope, gentle) =>
  gentle > 0 && (isCut(shape) || isShelf(shape)) ? 6 - gentle : slope

// The power of a top or bottom of any order, (1, s, s squared and so on), at
// `x` times its own pitch.
const eqPowerOf = (x) => (side) => {
  const every = (from) => side.reduceRight((sum, part, k) =>
    k % 2 === from ? part - x * x * sum : sum, 0)
  return every(0) ** 2 + (x * every(1)) ** 2
}

// The power of a second order top or bottom, (1, s, s squared), at
// `x` times its own pitch.
const eqPower2 = (x) => ([a, b, c]) => (a - c * x * x) ** 2 + (b * x) ** 2

const butterworth = (order, pair) =>
  1 / (2 * Math.sin((2 * pair + 1) * Math.PI / (2 * order)))

// A cut of `order`: pairs of poles, the sharpest scaled by `q`, and
// one pole alone when the order is odd. One whose order is no whole number
// goes by what they all come to (kit/dsp/src/eq/between.rs says why).
const cutPower = (low, order, q, x) => {
  const power = eqPower2(x)
  if (order % 1) {
    const own = butterworth(order, 0)
    const past = clamp(low ? 1 / x : x, 1e-9, 1e9)
    return power([1, 1 / own, 1]) / power([1, EQ_FLAT / (own * q), 1]) /
      (1 + past ** (2 * order))
  }
  const pairs = Array.from({ length: Math.floor(order / 2) }, (_, pair) =>
    (low ? x ** 4 : 1) / power([1, 1 / (pair
      ? butterworth(order, pair)
      : butterworth(order, 0) * q / EQ_FLAT), 1]))
  const odd = order % 2 ? (low ? x * x : 1) / (1 + x * x) : 1
  return pairs.reduce((all, one) => all * one, odd)
}

// A wall: where each pair of poles rings, how sharply, and where its
// zeros are, against the corner of a high cut. The numbers are the
// engine's own (`WALL` in kit/dsp/src/eq.rs, which says what they are).
const WALL = [
  [0.996747316, 25.733308045, 1.167641035],
  [0.969269508, 7.521872418, 1.213662970],
  [0.906118468, 3.532631435, 1.333335881],
  [0.793269558, 1.809181312, 1.616004625],
  [0.624819184, 0.952025605, 2.401390739],
  [0.454504258, 0.553038879, 6.751763967]
]
const wallPower = (low, x) => {
  const past = low ? 1 / x : x
  return WALL.reduce((all, [ring, q, zero]) => all *
    (1 - (past / zero) ** 2) ** 2 /
    eqPower2(past / ring)([1, 1 / q, 1]), 1)
}

// A shelf as a circuit has it, as what is over what: each so much without
// s, with it and with its square. It is the engine's own `ratio` in
// kit/dsp/src/eq/old.rs, which says what every number is.
const circuitShelf = (low, gain, pitch) => {
  const root = Math.sqrt(gain)
  const at = clamp(pitch, 1 / 200, 200)
  return low
    ? [[root * at, 1, 0], [at / root, 1, 0]]
    : [[at, root, 0], [at, 1 / root, 0]]
}
const passiveLift = (gain, cut) => {
  const before = Math.max(10, (14 * gain - 11) / 12)
  const level = gain * 10 / (12 * before + 11)
  const across = (cut + 11) / (cut + 12)
  const lift = (level * (before + across) - 10 / (cut + 12)) / (1 - level)
  const [b, c] = [0.206 * lift, 0.0066 * cut]
  const rest = level / gain
  const turns = before * 12 + 11
  return [
    [lift * (cut + 12) + 10, lift * 12 * c + 10 * (b + c), 10 * b * c]
      .map((part) => part / rest),
    [
      (before + 1) * cut + turns + lift * (cut + 12),
      (before + 1) * cut * b + turns * (b + c) + lift * 12 * c,
      turns * b * c
    ]
  ]
}
const passiveCut = (gain) => {
  const cut = 131 * (gain - 1) / 11
  return circuitShelf(true, gain, Math.sqrt(gain) / (0.0066 * cut))
}
const passiveHigh = (gain) => {
  const left = 110 / (gain * 131 - 21)
  const gone = 1 - left
  const turned = 0.5 * (gone + Math.sqrt(gone * gone + 0.3 * gone))
  const [knob, least] = turned <= 1 ? [turned, 0.075] : [1, left / gone]
  const pole = 131 / (8.44 *
    (110 * (knob + least) + 21 * (knob - knob * knob + least)))
  return circuitShelf(false, gain, pole * Math.sqrt(gain))
}
// How narrow its bell is, by what it is with the knob all the way round:
// `narrow` in kit/dsp/src/eq/coils.rs, which says what every number is.
const PASSIVE_HOLDS = [
  [3026, 2.926], [4005, 2.219], [5015, 3.268], [8130, 2.72],
  [10143, 1.83], [12266, 2.696], [16368, 5.943]
]
const overNought = (a, b, c) => (b + Math.sqrt(b * b + 4 * a * c)) / (2 * a)
const liftNarrows = ([knob, round], r, gain) => {
  const over = gain - 1
  const turned = overNought(gain / (knob + round), over, over * r)
  const now = turned <= knob
    ? turned
    : overNought(1, over * (r + round), over * r * round)
  return Math.sqrt((knob + r) * (r + knob * round / (knob + round)) * gain) /
    (r + now)
}
const cutNarrows = (gain) => {
  const [across, through, always, over] = [2.5, 1.152, 0.365, gain - 1]
  const rest = across * through / (across + through)
  const turned = overNought(gain / across - 1 / (across + through),
    over, over * always)
  const foot = turned <= across
    ? gain * (always + turned * (1 - turned / across))
    : gain * rest / over
  return Math.sqrt(always * (always + rest) * gain) / foot
}
const passiveQ = (hz, q, gain, up) => {
  if (!up) return q * cutNarrows(gain)
  const [knob, round] = [10, 11 / 12]
  const rest = knob * round / (knob + round)
  const whole = betweenPlaces(PASSIVE_HOLDS, hz) / q
  const r = clamp((Math.sqrt((knob - rest) ** 2 + 4 * whole ** 2) -
    knob - rest) / 2, 0.215, 2.76)
  const first = clamp(Math.log(hz / 1000) / Math.log(3.026), 0, 1)
  const second = liftNarrows([2.5, 1.032], 0.089, gain)
  return q * second * (liftNarrows([knob, round], r, gain) / second) ** first
}
const feedbackHigh = (gain) => {
  const b = gain * 1.86 + 0.14
  const knob = 2 / (b + Math.sqrt(b * b - 3.44 * (gain - 1)))
  return circuitShelf(false, gain,
    0.715 / ((1 - knob) * (1 + 0.86 * knob)) * Math.sqrt(gain))
}

// The value at `hz` of what a switch has at each of its `places`.
const betweenPlaces = (places, hz) => {
  const k = places.findIndex(([at]) => hz <= at)
  if (k < 1) return places[k === 0 ? 0 : places.length - 1][1]
  const [[from, was], [at, is]] = places.slice(k - 1, k + 1)
  return was * (is / was) ** (Math.log(hz / from) / Math.log(at / from))
}
const knobAt = (a, b, c) =>
  clamp(2 * c / (b + Math.sqrt(Math.max(b * b - 4 * a * c, 0))), 0, 0.5)
const highKnob = (gain) => {
  const [r, beside, over] = [10, 36.4, gain - 1]
  const half = (beside + r) / 2
  const ends = Math.min(0.62, Math.sqrt(half ** 2 + r * beside / over) - half)
  const turned = knobAt(over * r * r,
    r * (over * r + beside * (gain + 1)),
    beside * (ends + r - gain * ends) - over * ends * (ends + r))
  return [ends + r * turned, ends + r * (1 - turned)]
}
const HIGH_CAPS = [1 / 22, 1 / 15]
const consoleHigh = (gain) => {
  const [[near, far], [each, slider], beside] =
    [highKnob(gain), HIGH_CAPS, 36.4]
  const per = 2 * Math.PI * 0.012
  const side = (other) => [
    1.2 * each * (each + 2 * slider),
    per * ((near + far) * (each + slider) + beside * each),
    per * per * (near * far + beside * other)
  ]
  return [side(far), side(near)]
}

// Sums and products of what goes by s and its powers.
const product = (a, b) => a.reduce((out, one, i) => {
  b.forEach((two, j) => { out[i + j] = (out[i + j] || 0) + one * two })
  return out
}, [])
const total = (...parts) => parts.reduce((out, [by, part]) => {
  part.forEach((one, k) => { out[k] = (out[k] || 0) + by * one })
  return out
}, [])
const LOW_CAPS = [[35, 200], [60, 100], [110, 47], [220, 15]]
// `beside` is the high one on the same amplifier, whose knob is in the
// middle where there is none: `eqLean` says which.
// What the low one's parts are to come to for a gain once its amplifier has
// lost its share, and that share: `low_from` says why.
const LOW_SHORT = 0.084
const lowFrom = (gain) => {
  const most = 56.2 / 6.2
  const end = (1 + 2 * LOW_SHORT) * most / (1 + LOW_SHORT * (1 + most))
  if (gain <= end) {
    return [gain * (1 + LOW_SHORT) / (1 + LOW_SHORT * (2 - gain)), LOW_SHORT]
  }
  const parts = gain * most / end
  return [parts, (parts - gain) / (gain * (1 + parts) - 2 * parts)]
}
const consoleLow = (asked, hz, beside) => {
  const [parts, short] = lowFrom(asked)
  const gain = Math.max(parts, 1 / parts, 1 + 1e-5)
  const ends = Math.min(6.2, 50 / (gain - 1))
  const turned = clamp(
    (ends + 50 - gain * ends) / (50 * (1 + gain)), 1e-5, 0.5)
  const [near, far] = [50 * turned, 50 * (1 - turned)]
  const cap = betweenPlaces(LOW_CAPS, hz)
  const x = [1 / ends, cap]
  const slider = [1 / 12, 10]
  const under = [1 / 12, 2 * cap + 10]
  const [yy, qq, qy] = [cap * cap, 100, 10 * cap].map((by) => [0, 0, by])
  const u = total([1, product(x, under)], [-1, yy])
  const v = product(x, total([1, product(x, under)], [-2, yy]))
  // Past the third power there is nothing left.
  const whole = total(
    [2, u], [1, product(slider, under)], [-1, qq], [-2, yy], [-4, qy],
    [50, v], [50, product(slider, u)], [-50, product(qq, x)],
    [-100, product(qy, x)],
    [near * far, product(slider, v)],
    [-near * far, product(qq, product(x, x))]).slice(0, 4)
  const side = (a, b) => {
    const end = [1 + b / ends, b * cap]
    const sent = total([1, product(end, under)], [a - b, yy],
      [a, product(qy, end)])
    return sent.map((part) => part / (ends * 12))
  }
  const per = 2 * Math.PI * 1e-6 * clamp(hz, 35, 220)
  const [into, out] = parts >= 1
    ? [side(near, far), side(far, near)]
    : [side(far, near), side(near, far)]
  // The amplifier's share, as much of it at both ends when it does nothing.
  const [lifts, cuts] = [into.map((part) => part * (1 + 2 * short)),
    total([1 + short, out], [short, into])]
  const both = (low, high, below) =>
    total([1, product(low, below)], [1, product(high, whole)])
  const inUnits = (sides) =>
    sides.map((one) => one.map((part, k) => part * per ** k))
  if (!beside) {
    return inUnits([lifts, cuts].map((low) =>
      both(low, [0, 1], [1 / 22 + 2 / 15, 5.62])))
  }
  // And without what the high one does by itself, which is its own.
  const other = 10 ** (clamp(beside.gain, -30, 30) / 20)
  const most = Math.max(other, 1 / other, 1 + 1e-5)
  const turn = (two) => other >= 1 ? two : [two[1], two[0]]
  const [close, away] = turn(highKnob(most))
  const moved = 0.024 * Math.PI * hz / Math.max(beside.hz, 10) / per
  const [each, between] = HIGH_CAPS
  const below = [each * (each + 2 * between),
    moved * (close + away) * (each + between), moved ** 2 * close * away]
  const sends = (to) => [0, moved * each, moved ** 2 * to]
  const own = turn(consoleHigh(most)).map((one) =>
    one.map((part, k) => part * (moved / (0.024 * Math.PI)) ** k))
  return inUnits([
    product(both(lifts, sends(away), below), own[1]),
    product(both(cuts, sends(close), below), own[0])
  ])
}

// By the pitch its switch says: how much its coil holds back where it
// rings, and the coil's own wire.
const COILS = [
  [360, 4.42, 0.3], [700, 4.838, 0.225], [1600, 4.523, 0.144],
  [3200, 4.149, 0.04], [4800, 6.684, 0.04], [7200, 9.315, 0.04]
]
const consoleQ = (hz, gain) => {
  const rings = betweenPlaces(COILS, hz)
  const still = 2.7 + betweenPlaces(COILS.map(([at, , wire]) => [at, wire]), hz)
  const over = gain - 1
  const flat = Math.max(23.2, still * over)
  const turned = knobAt(over * 10, over * 10 + flat * (gain + 1),
    flat - over * still)
  return rings / ((still + 10 * turned * (1 - turned) + turned * flat) *
    Math.sqrt(gain))
}
// Its low cut: by the pitch its switch says, the capacitor either side of
// the coil and how much of the coil there is. `console_low_cut` in
// kit/dsp/src/eq/old.rs says what the rest are.
const LOW_CUTS = [[50, 1000, 10], [80, 470, 7], [160, 220, 3], [300, 122, 1.3]]
const consoleLowCut = (hz) => {
  const [fed, loaded, wire] = [1.44, 4.62, 0.27]
  const cap = betweenPlaces(LOW_CUTS, hz)
  const coil = betweenPlaces(LOW_CUTS.map(([at, , is]) => [at, is]), hz)
  const [before, after] = [[1, fed * cap], [1, loaded * cap]]
  const through = product([0, cap], [wire * Math.sqrt(coil), 1e3 * coil])
  const under = total([1, product(before, through)],
    [1, product(before, after)], [1, product(after, through)])
  const per = 2 * Math.PI * 1e-6 * clamp(hz, 50, 300)
  return [product([0, cap * (fed + loaded)], through), under]
    .map((side) => side.map((part, k) => part * per ** k))
}
// A later console's: `sends`, `narrow` and `shelf` in
// kit/dsp/src/eq/desk.rs, which says what every number is.
const deskSends = (gain, most, loaded) => {
  const over = gain - 1
  const knob = Math.max(most, over)
  const [a, c] = [over * loaded, knob - over]
  const left = knobAt(a, a + knob * (gain + 1), c)
  const held = 1 + loaded * left * (1 - left)
  return [knob * (1 - left) / held, knob * left / held]
}
const DESK_LOADED = 11.9
const deskParts = ({ shape, curve, q }, far) => {
  if (shape === BELL) {
    return deskSends(far, 10.8, curve === EQ_STEADY ? DESK_LOADED : 0)
      .map((sent) => [1, (1 + sent) / q, 1])
  }
  const [quick, slow] = [1.96, 0.103]
  return deskSends(far, 9.1, DESK_LOADED).map((sent) => {
    const side = curve === EQ_BROAD
      ? [quick * slow, quick + slow, 1 + sent]
      : [1, 1 + sent, 0]
    if (shape === HIGH_SHELF) return side
    // The same one the other way up.
    return curve === EQ_BROAD ? [...side].reverse() : [1 + sent, 1, 0]
  })
}
// The first tone control's: `low` and `high` in kit/dsp/src/eq/tone.rs,
// which says what every number is.
const toneLow = (gain) => {
  const ends = Math.min(0.1, 1 / Math.max(gain - 1, 1e-9))
  const near = Math.max((1 + ends - ends * gain) / (1 + gain), 0)
  const at = Math.sqrt((1 + ends) / ends)
  const side = (one, other) => [ends + one,
    at * (ends * one + (ends + one) * other), at ** 2 * ends * one * other]
  return [side(1 - near, near), side(near, 1 - near)]
}
const toneHigh = (gain) => {
  const over = 10
  const held = (knob) => 0.0096 + knob * (1 - knob) / 4.16
  const through = (knob) => {
    const turns = over * held(knob)
    return [over * turns / (1 + turns ** 2), over / (1 + turns ** 2)]
  }
  const gives = (knob) => {
    const [still, turns] = through(knob)
    return Math.hypot(1 + knob * still, knob * turns)
  }
  let [least, most] = [0, 1]
  for (let k = 0; k < 48; k++) {
    const mid = (least + most) / 2
    if (gives(mid) < gain) least = mid
    else most = mid
  }
  const further = () => {
    const [still, turns] = through(1)
    const size = still ** 2 + turns ** 2
    return (Math.sqrt(still ** 2 + size * (gain ** 2 - 1)) - still) / size
  }
  const more = gives(1) < gain ? further() : most
  return [[1, over * (held(most) + more), 0], [1, over * held(most), 0]]
}
// One that only lifts, and the first parametric's: `shelf` and `narrow` in
// kit/dsp/src/eq/lifting.rs and opened.rs, which say what every number
// is.
const liftingShelf = (far, up) => {
  const at = up ? 0.765 : 1.012
  return [[1, far / at, 0], [1, 1 / at, 0]]
}
const openedShelf = (low, hz, far) => {
  const [across, earth, row, broad] = low
    ? [3300e-12, 3.567e-6, 1600, 0.0345]
    : [100e-12, 0.1587e-6, 1500, 0.0345]
  const w = 2 * Math.PI * hz
  const both = 1 / (w * Math.sqrt(across * earth))
  const [near, away] = low
    ? [both + 220e3, both]
    : [both, Math.min(row, both)]
  const loses = across * (near + away)
  const turns = w * (loses + broad * (loses + earth * near)) / (1 + broad)
  const twice = w * w * near * away * across * earth
  return [[1, far * turns, twice], [1, turns, twice]]
}
// A whole channel's: `turned`, `high_shelf`, `low_shelf`, `narrow` and
// `Cut` in kit/dsp/src/eq/channel.rs, which says what every number is.
const channelTurned = (gain) => {
  const [level, ends, knob] = [15, 0.62, 10]
  const over = Math.max(gain - 1, 1e-9)
  const all = knob + 2 * ends
  const b = all * over + level * (gain + 1)
  const near = 2 * all * level /
    (b + Math.sqrt(Math.max(b * b - 4 * over * all * level, 0)))
  if (near >= ends) return [near, all - near, ends]
  const half = (knob + level) / 2
  const less = Math.sqrt(half ** 2 + knob * level / over) - half
  return [less, knob + less, less]
}
const CHANNEL_HIGHS = [[3300, 72, 7.18], [4700, 50, 4.98], [6800, 35, 3.48],
  [10000, 25, 2.48], [15000, 15, 1.8]]
const CHANNEL_LOWS = [[33, 775, 3200], [56, 445, 1700], [100, 225, 1020],
  [180, 125, 550], [330, 68, 330]]
// What each part of a switch's places turns through at `hz`.
const channelTurns = (places, hz) => places[0].slice(1).map((_, k) =>
  2 * Math.PI * 1e-6 * betweenPlaces(
    places.map((place) => [place[0], place[0] * place[k + 1]]), hz))
const channelHigh = (hz, far, peak) => {
  const [near, away, ends] = channelTurned(far)
  const [turns, more] = channelTurns(CHANNEL_HIGHS, hz)
  const across = peak * more / turns * ends
  const row = (k) => [1, k * turns]
  const [one, other] = [row(near), row(away)]
  const [knobOne, knobOther] = [row(near - ends), row(away - ends)]
  const shared = total([1, product(one, other)], [across, product([0, turns],
    total([1, product(one, knobOther)], [1, product(other, knobOne)]))])
  const crosses = product([0, 0, turns ** 2],
    total([1, knobOne], [1, knobOther]))
  return [other, one].map((own) => total([1 / 15, shared],
    [1, product([0, turns], own)], [across, crosses]))
}
const channelLow = (hz, far, peak) => {
  const [near, away, ends] = channelTurned(far)
  const [turns, more] = channelTurns(CHANNEL_LOWS, hz)
  const [lets, letsOther] = [near, away].map((all) =>
    [1, (all - ends) * turns])
  const [holds, holdsOther] = [near, away].map((all) =>
    [all, ends * (all - ends) * turns])
  const own = [product(lets, holdsOther), product(letsOther, holds)]
  const both = product(holds, holdsOther)
  if (peak <= 0) return own.map((each) => total([1 / 15, both], [1, each]))
  const slider = [0, more]
  const through = total([1, product(slider, both)],
    [peak, own[0]], [peak, own[1]])
  return own.map((each) =>
    total([1 / 15, through], [1, product(slider, each)]))
}
const channelQ = (q, gain) => {
  const [level, rings] = [30, 9.54]
  const over = Math.max(gain - 1, 1e-9)
  const asked = clamp(
    Math.sqrt((level / 2) ** 2 + (rings / q) ** 2) - level / 2, 4.3, 10.5)
  const held = q * Math.sqrt(asked * (asked + level))
  const still = Math.min(asked, level / over)
  const turned = knobAt(10 * over, 10 * over + level * (gain + 1),
    level - over * still)
  const all = still + 10 * turned * (1 - turned)
  return held /
    Math.sqrt((all + level * turned) * (all + level * (1 - turned)))
}
const CHANNEL_LOW_CUTS = [[27, 27.6, 76.7, 43.7], [47, 15.6, 43.7, 25.7],
  [82, 8.8, 25.7, 14.7], [150, 4.9, 13.7, 7.9], [270, 2.7, 7.5, 4.3]]
  .map(([hz, one, ...rest]) =>
    [hz, one, ...rest.map((is) => is / (1 + is / 1000))])
const CHANNEL_HIGH_CUTS = [[3900, 5.79, 8.67, 7.94], [5600, 3.99, 5.97, 5.54],
  [8200, 2.69, 3.97, 3.74], [12000, 1.87, 2.77, 2.54],
  [18000, 1.25, 1.67, 1.72]]
const channelCut = ({ shape, hz }) => {
  const low = shape === LOW_CUT
  const [one, two, last] = channelTurns(
    low ? CHANNEL_LOW_CUTS : CHANNEL_HIGH_CUTS, hz)
  // The capacitors: three alike, or the pair's two and the pole's.
  const under = low
    ? product([1 / (150 ** 2 * one * two), 2 / (150 * two), 1],
      [1 / (150 * last), 1])
    : product([1, 3.3 * (one + two), 33 * one * two], [1, 3.3 * last])
  return [low ? [0, 0, 0, 1] : [1], under]
}
const bellParts = (q, far) => {
  const root = Math.sqrt(far)
  return [[1, root / q, 1], [1, 1 / (root * q), 1]]
}
const consoleParts = ({ shape, hz }, far) => shape === HIGH_SHELF
  ? consoleHigh(far)
  : bellParts(consoleQ(hz, far), far)
// A band's is worked out once and not at every pitch it is drawn at.
const circuits = new WeakMap()
const circuitOf = (band) => {
  if (!circuits.has(band)) circuits.set(band, circuitParts(band))
  return circuits.get(band)
}
const circuitParts = (band) => {
  if (isCut(band.shape)) {
    return band.curve === EQ_CHANNEL
      ? channelCut(band)
      : consoleLowCut(band.hz)
  }
  const gain = clamp(band.gain, -30, 30)
  const far = 10 ** (Math.max(Math.abs(gain), 1e-4) / 20)
  // Its amplifier is not the same both ways.
  if (band.shape === LOW_SHELF && band.curve === EQ_CONSOLE) {
    return consoleLow(gain < 0 ? 1 / far : far, band.hz, band.beside)
  }
  const low = band.shape === LOW_SHELF
  const turned = clamp(((band.bend ?? 0) - 0.712) / (2 - 0.712), 0, 1)
  const lifted = () => {
    if (band.curve === EQ_CONSOLE) return consoleParts(band, far)
    if (band.curve === EQ_LIFTING) {
      return band.shape === BELL
        ? bellParts(0.49 / Math.sqrt(gain < 0 ? 1 / far : far), far)
        : liftingShelf(far, gain >= 0)
    }
    if (band.curve === EQ_OPENED) {
      return band.shape === BELL
        ? bellParts(band.q / Math.sqrt(far), far)
        : openedShelf(low, band.hz, far)
    }
    if (band.curve === EQ_CHANNEL) {
      if (band.shape === BELL) return bellParts(channelQ(band.q, far), far)
      return low
        ? channelLow(band.hz, far, turned ** 2)
        : channelHigh(band.hz, far, turned ** 2)
    }
    if (isDesk(band.curve)) return deskParts(band, far)
    if (band.curve === EQ_SLIDING) return low ? toneLow(far) : toneHigh(far)
    if (band.curve === EQ_FEEDBACK) {
      return low
        ? circuitShelf(true, far, 2 * Math.sqrt(far) / (1 + far))
        : feedbackHigh(far)
    }
    if (band.shape === BELL) {
      return bellParts(passiveQ(band.hz, band.q, far, gain >= 0), far)
    }
    if (!low) return passiveHigh(far)
    return gain < 0
      ? passiveCut(far)
      : passiveLift(far, 100 * turned ** 2 * gain / 16)
  }
  const [top, under] = lifted()
  return gain < 0 ? [under, top] : [top, under]
}
const circuitPower = (band, x) => {
  const [top, under] = circuitOf(band).map(eqPowerOf(x))
  return top / under
}

// What one band does at a pitch, as a ratio of powers.
const eqPower = (band, hz) => {
  const x = hz / band.hz
  if (curveOf(band)) return circuitPower(band, x)
  const q = clamp(band.q, 0.1, 40)
  const root = 10 ** (clamp(band.gain, -30, 30) / 40)
  const power = eqPower2(x)
  const slope = eqSlope(band.shape, band.slope, band.flat, band.steep)
  const tilt = band.shape === TILT ? root * root : 1
  // A 12 dB an octave shelf's bend, as wide as every one was before it
  // could be set.
  const steep = Math.sqrt(root) / (band.bend ?? EQ_FLAT)
  if (band.shape === TILT && slope === EQ_STRAIGHT) {
    return 10 ** (clamp(band.gain, -30, 30) *
      Math.log2(Math.max(hz, STRAIGHT_FROM) / band.hz) / 50)
  }
  if (isShelf(band.shape) && slope !== 6 && slope !== 12) {
    // As `steep_shelf` in kit/dsp/src/eq.rs says.
    const past = band.shape === LOW_SHELF ? 1 / x : x
    const v = clamp(past, 1e-9, 1e9) ** (slope / 3)
    return (1 + root ** 2 * v) / (1 + v / root ** 2) / tilt
  }
  switch (band.shape) {
    case BELL:
      if (band.flat) {
        // `flat_parts` in kit/dsp/src/eq.rs says why it is this.
        const v = Math.min(Math.abs(q * (x - 1 / x)), 1e9) ** (slope / 3)
        return (v + root ** 2) / (v + 1 / root ** 2)
      }
      return power([1, root / q, 1]) / power([1, 1 / (root * q), 1])
    case HIGH_SHELF:
    case TILT:
      return (slope === 12
        ? root ** 2 * power([1, steep, root]) / power([root, steep, 1])
        : (1 + (root * x) ** 2) / (1 + (x / root) ** 2)) / tilt
    case LOW_SHELF:
      return slope === 12
        ? root ** 2 * power([root, steep, 1]) / power([1, steep, root])
        : (root ** 2 + x * x) / (1 / root ** 2 + x * x)
    case LOW_CUT:
    case HIGH_CUT:
      return slope === EQ_WALL
        ? wallPower(band.shape === LOW_CUT, x)
        : cutPower(band.shape === LOW_CUT, slope / 6, q, x)
    case NOTCH:
    case BAND_PASS: {
      if (!band.flat) {
        return (band.shape === NOTCH ? power([1, 0, 1]) : (x / q) ** 2) /
          power([1, 1 / q, 1])
      }
      // The same measure as a flat bell's.
      const v = clamp(Math.abs(q * (x - 1 / x)), 1e-9, 1e9) ** (slope / 3)
      return (band.shape === NOTCH ? v : 1) / (1 + v)
    }
    default:
      return 1
  }
}

// What one band does at a pitch, in dB. A band that is off does
// nothing.
export const eqDb = (band, hz) => (band.on
  ? 10 * Math.log10(Math.max(1e-30, eqPower(band, hz)))
  : 0)

// What turns the sound back down by as much as a set of bands turn it up,
// in dB, worked out from them: `kit_dsp::EqMakeUp`, whose numbers these
// are and which says what they stand for.
const MAKE_UP = [
  0.0071, 0.0129, 0.0213, 0.0315, 0.0424, 0.0524, 0.0606, 0.0597, 0.0567,
  0.0527, 0.0482, 0.0437, 0.0395, 0.0357, 0.0325, 0.0302, 0.0294, 0.0305,
  0.0334, 0.0358, 0.0359, 0.0340, 0.0311, 0.0280, 0.0250, 0.0223, 0.0198,
  0.0178, 0.0158, 0.0141
]
const MIDDLE = 0.8
const thirdHz = (k) => 1000 * 2 ** ((k - 16) / 3)
// The octaves a sound is told in for it to go by that one and not by
// music's average, three of those thirds each, by the ends of their
// settings' keys (`kit::auto_gain_heard`): in each `more` is how many dB
// more there is of it than of music, and `middle` how much of that its two
// sides share.
const HEARD_AT = ['31', '63', '125', '250', '500', '1k', '2k', '4k', '8k',
  '16k']
const HEARD_KEYS = [
  ...HEARD_AT.map((at) => `heard_${at}`),
  ...HEARD_AT.map((at) => `heard_mid_${at}`)
]
const HEARD_MORE = [-60, 20]
const ON_AVERAGE = {
  more: HEARD_AT.map(() => 0),
  middle: HEARD_AT.map(() => MIDDLE)
}
export const eqMakeUp = (bands, { more, middle } = ON_AVERAGE) => {
  const there = MAKE_UP.map((counts, k) =>
    counts * 10 ** (more[Math.floor(k / 3)] / 10))
  const all = there.reduce((sum, counts) => sum + counts, 0)
  const louder = there.reduce((sum, counts, k) => {
    const hz = thirdHz(k)
    const shared = middle[Math.floor(k / 3)]
    const [both, left, right, mid, side] = EQ_PLACES.map((_, place) =>
      10 ** (eqCurve(bands.filter((band) => band.place === place), hz) / 10))
    return sum + counts / all * both * 0.5 * (left + right) *
      (shared * mid + (1 - shared) * side)
  }, 0)
  return clamp(-10 * Math.log10(Math.max(1e-12, louder)), -30, 30)
}

// The sound that was heard, for `eqMakeUp`: each of `heard` is how much
// there was of its middle and of its sides in each third of an octave, in
// tenths of a dB. They are summed as power, so the loud of a passage counts
// for most, and what music has there is taken out. As loud as music on the
// whole, so that what each octave says can be read.
export const eqHeardOf = (heard) => {
  const sums = [0, 1].map((half) => MAKE_UP.map((counts, k) =>
    heard.reduce((sum, thirds) => sum + 10 ** (thirds[half][k] / 100), 0) *
      counts * 10 ** (0.15 * Math.max(0, Math.log2(thirdHz(k) / 100)))))
  const octave = (thirds, i) => thirds.slice(3 * i, 3 * i + 3)
    .reduce((sum, power) => sum + power, 0)
  const all = [...sums[0], ...sums[1]].reduce((sum, power) => sum + power, 0)
  const parts = HEARD_AT.map((_, i) => {
    const [mid, side] = sums.map((thirds) => octave(thirds, i) / all)
    return { there: mid + side, mid }
  })
  return {
    more: parts.map(({ there }, i) => clamp(
      10 * Math.log10(Math.max(1e-12, there / octave(MAKE_UP, i))),
      ...HEARD_MORE)),
    middle: parts.map(({ there, mid }) => (there > 0 ? mid / there : MIDDLE))
  }
}

// How long a wall at `hz` rings on for, in ms, until it is 60 dB down.
export const eqWallRings = (hz) => 56600 / hz

// What every band does together at a pitch.
export const eqCurve = (bands, hz) =>
  bands.reduce((all, band) => all + eqDb(band, hz), 0)

// What each band does at each of `hzs`, in dB: worked out once, and
// everything the picture draws is sums of these.
export const eqLines = (bands, hzs) =>
  bands.map((band) => hzs.map((hz) => eqDb(band, hz)))

// The bands on any of `places` together, from their `lines`.
export const eqSum = (bands, lines, places) => (lines[0] ?? []).map((_, i) =>
  bands.reduce((all, { place }, n) =>
    (places.includes(place) ? all + lines[n][i] : all), 0))

// The curves there are to draw: one where every part of the sound is
// done the same to, and else one for each part, left and right, middle
// and sides, or all four: `{ place, of, db }`, the part as its place in
// `EQ_PLACES`, the places whose bands are in it, and the curve. A part's
// own is what the bands on it do with those on both, as the engine's
// `response` has it.
const EQ_APART = 0.05
export const eqParts = (bands, lines) => {
  const sums = EQ_PLACES.map((_, place) => eqSum(bands, lines, [place]))
  const alike = ([a, b]) =>
    sums[a].every((db, i) => Math.abs(db - sums[b][i]) < EQ_APART)
  const pairs = [[1, 2], [3, 4]]
  // What is the same on both of a pair is so for all of the sound.
  const shared = [0, ...pairs.filter(alike).map(([a]) => a)]
  const apart = pairs.filter((pair) => !alike(pair)).flat()
  return (apart.length ? apart : [0]).map((place) => {
    const of = [...new Set([...shared, place])]
    return { place, of, db: eqSum(bands, lines, of) }
  })
}

// Where the name of each of `curves` stands: at which of its columns,
// where it is furthest from every other, and over it (1) or under (-1),
// whichever is away from them. `free(k, i, over)` says whether curve
// `k`'s name has room there; null where it has none anywhere.
export const eqNamesAt = (curves, free = () => true) =>
  curves.map((curve, k) => {
    const others = curves.filter((_, j) => j !== k)
    return curve.reduce((best, db, i) => {
      const off = others.map((other) => db - other[i])
      const near = Math.min(...off.map(Math.abs))
      const over = off.reduce((all, by) => all + by, 0) > 0 ? 1 : -1
      return near > (best?.[2] ?? -1) && free(k, i, over)
        ? [i, over, near]
        : best
    }, null)?.slice(0, 2) ?? null
  })

// Where a pitch stands across the picture, 0 to 1, and back.
export const eqAcross = (hz) =>
  Math.log(hz / EQ_FROM) / Math.log(EQ_TO / EQ_FROM)
export const eqHz = (across) =>
  EQ_FROM * (EQ_TO / EQ_FROM) ** clamp(across, 0, 1)

// Where a drag takes a pitch, by how far across the picture it goes: to
// its edges, or as far out as the pitch already was, so that taking hold
// of one past the edge does not bring it in.
export const eqPulled = (hz, by) => {
  const from = eqAcross(hz)
  const to = clamp(from + by, Math.min(0, from), Math.max(1, from))
  return EQ_FROM * (EQ_TO / EQ_FROM) ** to
}

// How many dB the picture shows either side of nothing, by the dB its two
// lines are at: 21 for 12 unless another is chosen, and more where a band is
// set or can move half as far again, so that none is ever out of it.
const EQ_SHOWS = { 3: 5.25, 6: 10.5, 12: 21, 24: 33 }
export const eqSpan = (bands, least = parseInt(prefs.reach)) => {
  const far = Math.max(0, ...bands.filter((band) =>
    band.on && eqHasGain(band.shape)).map((band) => Math.max(
    Math.abs(band.gain), Math.abs(band.gain + (band.follows ? band.range : 0)))))
  const at = Object.keys(EQ_SHOWS).find((db) => db >= least && far <= db * 1.5)
  return EQ_SHOWS[at ?? 24]
}
// Where those lines are.
export const eqLineDb = (span) =>
  Number(Object.keys(EQ_SHOWS).find((db) => EQ_SHOWS[db] === span))

// How far up the picture a gain stands, 0 to 1, and back.
export const eqUp = (db, span) => 0.5 + db / (2 * span)
export const eqGain = (up, span) => (up - 0.5) * 2 * span

// How a person has the sound drawn: over how many dB, and with each octave
// lifted how many over the one under it, turning about 1 kHz.
const SOUND_DB = 96
const eqView = () =>
  ({ deep: parseInt(prefs.deep), leans: parseFloat(prefs.leans) || 0 })
// How far up what is drawn of it a level at a pitch stands, 0 to 1.
export const eqSoundUp = (db, hz, { deep = SOUND_DB, leans = 0 } = {}) =>
  clamp(1 + (db + leans * Math.log2(hz / 1000)) / deep)

// How tall each of `count` columns across the picture stands, 0 to 1
// over the dB they show, from `levels`: the sound's dB at steps of
// pitch an equal ratio apart, with null for nothing (kit-webui's
// `Pitches`). A column is as tall as the loudest step whose middle is
// in it, or where there are more columns than steps, as tall as the
// sound is between the two steps it stands between.
export const eqColumns = (levels, count, view) => {
  if (!levels?.length) return Array.from({ length: count }, () => 0)
  const at = (i) => {
    const step = clamp(i, 0, levels.length - 1)
    const db = levels[step]
    return db === null
      ? 0
      : eqSoundUp(db, eqHz((step + 0.5) / levels.length), view)
  }
  const per = levels.length / count
  return Array.from({ length: count }, (_, i) => {
    if (per < 1) {
      const middle = (i + 0.5) * per - 0.5
      const low = Math.floor(middle)
      return at(low) + (at(low + 1) - at(low)) * (middle - low)
    }
    const from = Math.ceil(i * per - 0.5)
    const to = Math.ceil((i + 1) * per - 0.5)
    return Math.max(...levels.slice(from, to).map((_, k) => at(from + k)))
  })
}

// Where two sounds are about as loud as each other, 0 to 1 for each
// column as `eqColumns` has them: there one can hide the other. All of
// it where they are the same, nothing by 9 dB apart, and nothing where
// either is over 36 dB under its own loudest column.
const CLASH_APART = 9
const CLASH_UNDER = 36
// Where a band's threshold goes for what it was heard to hear, `levels` in
// dB with null for nothing: so that the loudest of it moves the band all
// of its range and what is usual moves it not at all. For one that moves
// for what is quiet it is the quietest. Null when it heard too little.
const FOUND_LEAST = 15
const FOUND_EDGE = 0.05
export const eqFound = (levels, { reach, below }) => {
  const heard = levels.filter((db) => db !== null).sort((a, b) => a - b)
  if (heard.length < FOUND_LEAST) return null
  const at = (part) => heard[Math.round(part * (heard.length - 1))]
  const found = below
    ? Math.min(at(0.5), at(FOUND_EDGE) + reach)
    : Math.max(at(0.5), at(1 - FOUND_EDGE) - reach)
  return Math.round(found * 10) / 10
}

export const eqClash = (ours, theirs, deep = SOUND_DB) => {
  const [least, most] = [ours, theirs].map((columns) =>
    Math.max(0, ...columns) - CLASH_UNDER / deep)
  return ours.map((own, i) => own > Math.max(0, least) &&
    theirs[i] > Math.max(0, most)
    ? clamp(1 - Math.abs(own - theirs[i]) * deep / CLASH_APART)
    : 0)
}

// Where a column that stands at `was` is `secs` later when the sound is
// at `to`. Quick, it goes up at once and comes down no faster than can
// be followed; slower, it goes most of the way in the time said here,
// which is as good as what is heard over that long.
const EQ_PACES = { Medium: 0.25, Slow: 1.2 }
export const eqGoes = (pace, was, to, secs) => {
  if (was === undefined) return to
  const over = EQ_PACES[pace]
  if (!over) return Math.max(to, was - secs)
  return was + (to - was) * (1 - Math.exp(-secs / over))
}

// The keys of a piano across the picture, each at its own pitch: `from`
// and `to` across it, white ones side by side as they are on a piano,
// and black ones over where two meet.
const NOTES = [
  'C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'
]
const midiOf = (hz) => 69 + 12 * Math.log2(hz / 440)
const noteNamed = (midi) =>
  `${NOTES[midi % 12]}${Math.floor(midi / 12) - 1}`
export const eqKeys = () => {
  const [low, high] = [midiOf(EQ_FROM), midiOf(EQ_TO)]
  const across = (midi) => clamp((midi - low) / (high - low))
  const black = (midi) => NOTES[midi % 12].length > 1
  return Array.from({ length: Math.ceil(high) - Math.floor(low) + 1 },
    (_, i) => Math.floor(low) + i)
    .map((midi) => ({
      midi,
      name: noteNamed(midi),
      black: black(midi),
      // A white key goes half way under the black one beside it.
      from: across(midi - (!black(midi) && black(midi - 1) ? 1 : 0.5)),
      to: across(midi + (!black(midi) && black(midi + 1) ? 1 : 0.5))
    }))
    .filter(({ from, to }) => to > from)
}

// The key at a place on them, from 0 to 1 `across` and `down`, as its note's
// number: a black one as far down as it goes, and the white one under it.
const BLACK_DOWN = 0.62
export const eqKeyAt = (keys, across, down) => {
  const on = ({ from, to }) => across >= from && across < to
  const black = down < BLACK_DOWN &&
    keys.find((key) => key.black && on(key))
  return (black || keys.find((key) => !key.black && on(key)))?.midi ?? null
}
const hzOf = (midi) => 440 * 2 ** ((midi - 69) / 12)

// A pitch as the note nearest it and how many cents off that it is, as
// it can be typed: "D7 +37".
export const eqNote = (hz) => {
  const midi = Math.round(midiOf(hz))
  const cents = Math.round((midiOf(hz) - midi) * 100)
  return [noteNamed(midi), cents && `${cents > 0 ? '+' : ''}${cents}`]
    .filter(Boolean).join(' ')
}

// The most of two readings of a sound at each pitch: what it has been while
// it is watched.
export const eqMost = (was, now) => {
  if (was?.length !== now?.length) return now ?? was
  const most = (a, b) => (a === null || b === null ? a ?? b : Math.max(a, b))
  return now?.map((db, i) => most(db, was[i]))
}

// How wide a bell is that is half of `over` where the sound has come half of
// that down from its peak in step `i`, either side: over a peak it leaves
// what is round it as it was. No narrower or broader than is of use, as a
// low note is read more broadly than it is.
const PEAK_QS = [1, 12]
const peakQ = (at, i, over, steps) => {
  const half = at(i) - over / 2
  const far = (way) => {
    let n = 1
    while (n < PEAK_ROUND && at(i + way * n) > half) n++
    const [near, next] = [at(i + way * (n - 1)), at(i + way * n)]
    return n - 1 + clamp((near - half) / Math.max(near - next, 1e-9))
  }
  const octaves = (far(1) + far(-1)) / steps * Math.log2(EQ_TO / EQ_FROM)
  const by = 2 ** octaves
  return clamp(Math.sqrt(by) / (by - 1), ...PEAK_QS)
}

// Where the sound stands clear of what is round it: the pitches of
// `levels` (as `eqColumns` has them) that are over both beside them and
// well over the middle of those within a few notes, lowest first and no
// more than `most`, those that stand out furthest. A peak between two
// steps is put between them, by how loud each side of it is. `q` is the
// width of a bell that fits it.
const PEAK_OVER = 6
const PEAK_ROUND = 10
const PEAK_LEAST = -78
export const eqPeaks = (levels, most = 8) => {
  const all = (levels ?? []).map((db) => db ?? -SOUND_DB)
  const at = (i) => all[clamp(i, 0, all.length - 1)]
  return all.flatMap((db, i) => {
    if (db < PEAK_LEAST || db < at(i - 1) || db <= at(i + 1)) return []
    const round = all.slice(Math.max(0, i - PEAK_ROUND), i + PEAK_ROUND + 1)
      .sort((a, b) => a - b)
    const over = db - round[Math.floor(round.length / 2)]
    if (over < PEAK_OVER) return []
    const [left, right] = [at(i - 1), at(i + 1)]
    const bend = left - 2 * db + right
    const by = bend < 0 ? clamp((left - right) / (2 * bend), -0.5, 0.5) : 0
    const q = peakQ(at, i, over, all.length)
    return [{ hz: eqHz((i + 0.5 + by) / all.length), db, over, q }]
  }).sort((a, b) => b.over - a.over).slice(0, most)
    .sort((a, b) => a.hz - b.hz)
}

// Where a band's dot stands, across and up: at its pitch and its
// gain, or for a shape with no gain at its corner, 3 dB down for a
// cut and on the line for the rest. One past the picture is at its edge.
export const eqSpot = (band, span) => [
  clamp(eqAcross(band.hz), 0, 1),
  eqUp(eqHasGain(band.shape) ? band.gain : (isCut(band.shape) ? -3 : 0), span)
]

// The bands that are on, lowest first: the order they are counted
// and listed in.
export const eqOrder = (bands) => bands
  .map((band, index) => [band, index])
  .filter(([band]) => band.on && !band.second)
  .sort(([a, i], [b, j]) => a.hz - b.hz || i - j)
  .map(([, index]) => index)

// Two bands that differ only in which way they follow the level, one over
// its threshold and one under, and of which one has no gain of its own,
// are one band that goes both ways. Each is told of the `other`, and the
// one with no gain that it is the `second`: it has no dot and no place in
// the order, and goes where the first does.
export const eqPaired = (bands) => {
  const other = bands.map(() => -1)
  const alike = (one, two) =>
    one.like.every((v, k) => Math.abs(v - two.like[k]) < 1e-4)
  const can = (band) => band.on && band.follows && !band.stands &&
    eqCanFollow(band)
  bands.forEach((one, i) => {
    if (other[i] >= 0 || !can(one)) return
    const j = bands.findIndex((two, k) => k > i && other[k] < 0 && can(two) &&
      alike(one, two) && two.below !== one.below &&
      (!one.gain || !two.gain))
    if (j >= 0) [other[i], other[j]] = [j, i]
  })
  return bands.map((band, i) => other[i] < 0
    ? band
    : {
        ...band,
        other: other[i],
        second: band.gain ? false : i > other[i] || bands[other[i]].gain !== 0
      })
}

// Bands as words for the clipboard, each as what its settings say in their
// own terms, and those in some words, or null where there are none. A band
// goes from any equaliser of ours into any other, which takes the settings
// it has.
export const eqWords = (bands) => JSON.stringify({ bands }, null, 2)
export const eqBandsIn = (text) => {
  const said = (() => { try { return JSON.parse(text) } catch { return null } })()
  if (!Array.isArray(said?.bands)) return null
  const bands = said.bands.slice(0, 24)
    .filter((band) => band && typeof band === 'object')
    .map((band) => Object.fromEntries(Object.entries(band)
      .filter(([, plain]) => Number.isFinite(plain))))
    .filter(({ shape, hz }) => shape !== undefined && hz !== undefined)
  return bands.length ? bands : null
}

// The first band that is not in use, or -1 when every one is.
export const eqFree = (bands) => bands.findIndex((band) => !band.on)

// What a band added at a place on the picture is: a bell there, but
// at the very bottom a low cut and at the very top a high cut, since
// that is what is wanted there nine times in ten.
export const eqNew = (hz, db) => {
  const shape = hz < 40 ? LOW_CUT : (hz > 16000 ? HIGH_CUT : BELL)
  return {
    shape,
    hz: Math.round(hz),
    gain: shape === BELL ? Math.round(db * 10) / 10 : 0
  }
}

// The band whose dot is nearest a place, within `reach` pixels of
// it, or -1. `size` is the picture's width and height.
export const eqNearest = (bands, span, [x, y], [width, height], reach = 18) =>
  bands
    .map((band, index) => {
      const [across, up] = eqSpot(band, span)
      const far = Math.hypot(across * width - x, (1 - up) * height - y)
      return [band.on && !band.second ? far : Infinity, index]
    })
    .filter(([far]) => far <= reach)
    .reduce((best, one) => (one[0] < best[0] ? one : best), [Infinity, -1])[1]

// The bands whose dots are in the box between two places on the
// picture, whichever way round it was drawn.
export const eqInBox = (bands, span, from, to, [width, height]) =>
  bands.flatMap((band, n) => {
    const [across, up] = eqSpot(band, span)
    const within = [across * width, (1 - up) * height].every((v, i) =>
      v >= Math.min(from[i], to[i]) && v <= Math.max(from[i], to[i]))
    return band.on && !band.second && within ? [n] : []
  })

// Where settings that stand at `froms`, all of the kind `row` is, are
// put when one that was at `from` goes to `to`: each by as much, so
// that how far apart they are is kept. As much is as many times where a
// setting is read so (a pitch, a width, a time), and the same amount
// where it is not. One that comes to an end of its range stops all.
export const eqShifted = ({ lo, hi, skew }, froms, from, to) => {
  const times = skew > 1 && lo > 0
  const [into, back] = times ? [Math.log, Math.exp] : [(v) => v, (v) => v]
  const at = froms.map(into)
  const by = clamp(into(to) - into(from),
    into(lo) - Math.min(...at), into(hi) - Math.max(...at))
  return at.map((v) => back(v + by))
}

// The same of gains made more or less of and not moved: all are times what
// takes the one in hand from `from` to `to`, so a boost goes further up and
// a cut further down, and past nothing each is the other way about. One that
// is next to nothing is no measure, and the largest is it instead. The first
// to come to an end stops all.
const LEAST_LEAD = 0.5
export const eqScaled = ({ lo, hi }, froms, from, to) => {
  const largest = froms.reduce((most, v) =>
    (Math.abs(v) > Math.abs(most) ? v : most), 0)
  const lead = Math.abs(from) < LEAST_LEAD ? largest : from
  if (!lead) return froms
  const most = Math.min(-lo, hi) / Math.abs(largest)
  const by = clamp(1 + (to - from) / lead, -most, most)
  return froms.map((v) => v * by)
}

// Bands by their places in the order they are counted, as they are
// said: "Bands 2, 3 and 5".
export const eqNamed = (places) => (places.length < 2
  ? `Band ${places[0]}`
  : `Bands ${places.slice(0, -1).join(', ')} and ${places.at(-1)}`)

// A pitch and a gain as they are said.
export const eqSaysHz = (hz) => (hz < 1000
  ? `${Math.round(hz)} Hz`
  : `${Number((hz / 1000).toFixed(hz < 10000 ? 1 : 0))} kHz`)
export const eqSaysDb = (db) => `${db > 0 ? '+' : ''}${db.toFixed(1)} dB`

// The bands as they are heard: one that is bypassed keeps its place
// and its numbers, and does nothing to the sound.
export const eqLive = (bands) =>
  bands.map((band) => ({ ...band, on: band.on && !band.bypass }))

// A console's low shelf leans on the high one on the same amplifier, the
// first of each that is heard on each part of the sound: `kit_dsp::eq_lean`,
// which says how. What it does then is on the low one.
export const eqLean = (bands) => {
  const first = (shape, place) => bands.findIndex((band) =>
    band.on && !band.bypass && band.shape === shape &&
    band.curve === EQ_CONSOLE && band.place === place)
  return bands.map((band, n) => {
    if (band.shape !== LOW_SHELF || band.curve !== EQ_CONSOLE) return band
    const { beside, ...alone } = band
    const high = bands[first(HIGH_SHELF, band.place)]
    return high && first(LOW_SHELF, band.place) === n
      ? { ...alone, beside: { hz: high.hz, gain: high.gain } }
      : alone
  })
}

// Listening to one band alone: the window the sound is heard through,
// in dB at a pitch, as `kit_dsp::Eq::hear` makes it. Round the pitch
// of a bell and as wide as it, within what a window can be; under
// the pitch of a low shelf or a low cut, and over a high one's.
const WINDOW_Q = [0.4, 12]
export const eqWindowDb = (band, hz) => {
  const x = hz / band.hz
  const low = band.shape === LOW_SHELF || band.shape === LOW_CUT
  const high = band.shape === HIGH_SHELF || band.shape === HIGH_CUT
  const k = low || high
    ? Math.SQRT2
    : 1 / clamp(band.q, WINDOW_Q[0], WINDOW_Q[1])
  const under = (1 - x * x) ** 2 + (k * x) ** 2
  const over = low ? 1 : (high ? x ** 4 : (k * x) ** 2)
  return 10 * Math.log10(Math.max(1e-30, over / under))
}

// What a band that follows the level goes by, as a band of its own to draw
// and to hear: what it hears where it is, or round the pitch it listens at.
export const eqEar = (band) => {
  const place = band.hears?.place ?? band.place
  if (band.hears?.hz) {
    const { hz, q } = band.hears
    return { ...band, shape: BELL, hz, q, place }
  }
  return { ...band, place, ...(band.shape === TILT ? { shape: HIGH_SHELF } : {}) }
}

// What the glass says while a band is listened to.
export const eqHearSays = (band) => {
  const side = band.shape === LOW_SHELF || band.shape === LOW_CUT
    ? 'under'
    : (band.shape === HIGH_SHELF || band.shape === HIGH_CUT ? 'over' : 'round')
  return `Hearing ${side} ${eqSaysHz(band.hz)}`
}

// A band's dot, drawn as the part of the sound the band works on,
// the way the part selector draws it: a disc for both sides, half a
// disc for the left or the right, the lens two rings share for the
// middle, and the two crescents either side of it for the sides.
// `ground` is what is behind the dot.
export const eqDot = (ctx, place, [x, y], r, ink, ground) => {
  const disc = (fill, radius = r) => {
    ctx.fillStyle = fill
    ctx.beginPath()
    ctx.arc(x, y, radius, 0, Math.PI * 2)
    ctx.fill()
  }
  // The lens: two arcs of a larger circle, meeting top and bottom.
  const lens = (fill) => {
    const far = r * 1.25
    const off = Math.sqrt(far * far - r * r)
    const turn = Math.asin(r / far)
    ctx.fillStyle = fill
    ctx.beginPath()
    ctx.arc(x - off, y, far, -turn, turn)
    ctx.arc(x + off, y, far, Math.PI - turn, Math.PI + turn)
    ctx.closePath()
    ctx.fill()
  }
  disc(ground, r + 1.5)
  if (place === 0) return disc(ink)
  if (place === 4) {
    disc(ink)
    return lens(ground)
  }
  // An edge all the way round, and the part that is worked on filled.
  ctx.strokeStyle = ink
  ctx.lineWidth = 1.5
  ctx.beginPath()
  ctx.arc(x, y, r - 0.75, 0, Math.PI * 2)
  ctx.stroke()
  if (place === 3) return lens(ink)
  ctx.fillStyle = ink
  ctx.beginPath()
  ctx.arc(x, y, r, Math.PI / 2, -Math.PI / 2, place === 2)
  ctx.closePath()
  ctx.fill()
}

// Where the pill that names the chosen band stands: by its dot, just
// over it, so the two are read together; under it where there is no
// room above; and never off the picture. `spot` is the dot's centre,
// `wide` the pill's width and `size` the picture's. Returns its left
// and its top.
const PILL_TALL = 24
const PILL_OFF = 20
export const eqPillAt = ([px, py], wide, [width, height], words = [0, 0]) => {
  const left = clamp(px - wide / 2, 4, Math.max(4, width - wide - 4))
  const over = py - PILL_OFF - PILL_TALL
  const least = left < words[0] ? Math.max(4, words[1]) : 4
  const top = over >= least ? over : py + PILL_OFF
  return [left, clamp(top, 4, Math.max(4, height - PILL_TALL - 4))]
}

// Where a button laid over the picture can stand with nothing drawn
// under it: the first of the picture's corners that none of `rects`
// (each `[left, top, right, bottom]`, with `room` to spare) reaches
// into, top right first; and if every corner has something, the one
// with the least in it. `size` is the picture's width and height,
// `box` the button's side, and the bottom corners stand `lift` clear
// of the pitches written along the bottom.
export const eqClear = (rects, [width, height], box = 36, opts = {}) => {
  const { room = 6, lift = 16 } = opts
  const corners = [
    [width - box, 0], [0, 0],
    [width - box, height - box - lift], [0, height - box - lift]
  ]
  const overlap = ([x, y]) => rects.reduce((all, [l, t, r, b]) => all +
    Math.max(0, Math.min(x + box + room, r) - Math.max(x - room, l)) *
    Math.max(0, Math.min(y + box + room, b) - Math.max(y - room, t)), 0)
  const scored = corners.map((corner) => [overlap(corner), corner])
  return (scored.find(([over]) => over === 0) ??
    scored.reduce((best, one) => (one[0] < best[0] ? one : best)))[1]
}

// What the list of bands says of one beside its pitch.
export const eqSays = (band) => {
  if (band.bypass) return 'off'
  if (band.other >= 0) return 'both ways'
  if (band.follows && eqCanFollow(band)) return 'follows level'
  const slope = eqSlope(band.shape, band.slope)
  if (curveOf(band)) {
    const whose = EQ_CURVES[band.curve]
    return eqHasGain(band.shape) ? `${eqSaysDb(band.gain)}, ${whose}` : whose
  }
  if (slope === EQ_STRAIGHT) return `${eqSaysDb(band.gain)}, straight`
  if (band.flat && eqHasGain(band.shape)) return `${eqSaysDb(band.gain)}, flat`
  if (band.flat && hasFlat(band.shape)) {
    const steep = eqSlope(band.shape, band.slope, true)
    return `${EQ_SHAPES[band.shape].toLowerCase()}, ${steep} dB/oct`
  }
  if (eqHasGain(band.shape)) return eqSaysDb(band.gain)
  return isCut(band.shape)
    ? slope === EQ_WALL ? 'wall' : `${slope} dB/oct`
    : EQ_SHAPES[band.shape].toLowerCase()
}

// How far a band has moved, in dB, from its meter: half way is not at
// all, and either end is 30 dB.
export const eqMoved = (level) => (clamp(level ?? 0.5) - 0.5) * 60

// What the phase panel says of the bands that follow the level: how
// many of them are linear too.
export const eqLinearSays = (linear, following) => {
  const where = 'Each is set on its own Level view.'
  if (!following) return `No band follows the level. ${where}`
  if (following === 1) {
    return `The one that does is ${linear ? '' : 'not '}linear. ${where}`
  }
  const [some, is] = [linear || 'None', linear === 1 ? 'is' : 'are']
  return `${some} of ${following} ${is} linear. ${where}`
}

// What a wall at `hz` costs, in words: how long it rings on for, or in
// linear phase that some of it is before the sound.
export const eqWallSays = (hz, linear) => {
  if (linear) return 'Rings before and after'
  const ms = eqWallRings(hz)
  const long = ms >= 1000
    ? `${(ms / 1000).toFixed(1)} s`
    : `${ms < 10 ? ms.toFixed(1) : Math.round(ms)} ms`
  return `Rings for ${long}`
}

// What the phase pill says: how the equaliser runs and what it costs.
// Bands that go by what stands out are later by about one of
// `EQ_STANDS_MS`, by how finely they find it, however it runs.
export const EQ_STANDS_MS = [50, 100, 190]
// `how` is which of `EQ_PHASES`, the ways `kit::eq_phase` lists. With an
// analog one's phase it is 64 samples late, which is a millisecond or so.
// `from` is the pitch bands are linear from, where not every one is, and
// `ahead` how far ahead of the sound a band that follows the level hears, in
// ms, which is all that filters are late by.
export const EQ_PHASES = ['As filters', 'Analog', 'Linear']
const EQ_LINEAR = 2
export const EQ_LINEAR_FROMS = [0, 250, 500, 1000, 2000, 4000, 8000]
export const eqPhaseSays = (how, ms, stands, finely = 1, from = 0, ahead = 0) => {
  const own = [ahead, ahead || 1, ms][how]
  const late = own + (stands ? EQ_STANDS_MS[finely] : 0)
  const is = how === EQ_LINEAR && from ? 'Mixed' : EQ_PHASES[how]
  const says = late < 1000 ? `${late} ms` : `${(late / 1000).toFixed(1)} s`
  return `${is}${late ? `, ${says}` : ''}`
}
// What a length says, in ms.
export const eqLengthMs = (text) =>
  parseFloat(text) * (text.endsWith(' s') ? 1000 : 1)
// How late linear phase is as it plays: its length, or a render's where
// that is longer and is what is played (kit::eq_render_ms).
export const eqLateMs = (length, render, played) => {
  const set = eqLengthMs(length)
  const asked = played ? eqLengthMs(render || '') : 0
  return Math.max(set, asked || 0)
}

// ---- what an effect with a sidechain follows (kit_dsp::Follow)

// The ends of what can be followed, where each edge is off, and how
// near the two edges may come: an octave.
export const FOLLOW_FROM = 20
export const FOLLOW_TO = 20000
export const FOLLOW_GAP = 2

// A pitch an edge can sit on: whole hertz low down, tens and then
// hundreds higher up, and the ends themselves.
export const followSnap = (hz) => {
  const step = hz < 100 ? 1 : hz < 1000 ? 10 : 100
  return clamp(Math.round(hz / step) * step, FOLLOW_FROM, FOLLOW_TO)
}

// Which edge a press at `t` along the strip takes hold of: the one
// nearer in pitch, and between two that are off, the nearer end.
export const followEdgeAt = (from, to, t) =>
  (Math.abs(t - spreadT(from)) <= Math.abs(t - spreadT(to)) ? 'from' : 'to')

// The two edges with `edge` moved to `hz`: it stops an octave short
// of the other, which stays where it is.
export const followEdges = (from, to, edge, hz) => (edge === 'from'
  ? { from: followSnap(Math.min(hz, to / FOLLOW_GAP)), to }
  : { from, to: followSnap(Math.max(hz, from * FOLLOW_GAP)) })

export const followNarrowed = (from, to) =>
  from > FOLLOW_FROM || to < FOLLOW_TO

const pitchText = (hz) => (hz < 1000
  ? `${Math.round(hz)} Hz`
  : `${Number((hz / 1000).toFixed(hz < 10000 ? 2 : 1))} kHz`)

// What the edges come to, in words.
export const followSays = (from, to) => {
  const [low, high] = [from > FOLLOW_FROM, to < FOLLOW_TO]
  if (low && high) return `Listens from ${pitchText(from)} to ${pitchText(to)}`
  if (low) return `Listens from ${pitchText(from)} up`
  if (high) return `Listens up to ${pitchText(to)}`
  return 'Listens to every pitch'
}

// How high on the strip a level stands, from 72 dB under full scale
// at the foot to full scale at the top.
const FOLLOW_DB = 72
export const followHeight = (db) => clamp((db + FOLLOW_DB) / FOLLOW_DB)

export const EMPTY = {
  ready: false,
  name: '',
  build: '',
  size: [640, 400],
  params: [],
  meters: [],
  values: [],
  texts: [],
  levels: [],
  // When they were read, in ms from when the editor opened, or null
  // from a host that does not say.
  readAt: null,
  // The levels with how far over full scale they are still in them.
  peaks: [],
  levelTexts: [],
  // What the plugin's own side has a meter say in place of its
  // number, by the meter's key.
  says: {},
  // The person's own presets as the host keeps them, in files; null
  // until it says, and for a host that keeps none.
  files: null,
  // The names of those starred, the plugin's own among them.
  starred: [],
  // A person's favourites in a product's own lists, by the list.
  favourites: {},
  // What each preset is tagged with, by its name.
  tags: {},
  // The preset a new instance opens with, where one was chosen.
  opens: null,
  // The sound itself, while audio runs: { rate, input, output }, the
  // latest samples each way, oldest first. Null until the host sends.
  signal: null,
  // How many samples had clipped when the count was last put back: the
  // host counts them all from when the editor opened.
  clippedFrom: 0,
  // The same of what comes in.
  clippedInFrom: 0,
  // MIDI learn, where the host side has it: { waiting, map }, the id
  // of the setting waiting for a controller and each setting's
  // controller by its id. Null until the host says.
  learn: null,
  // Whether the editor has the whole screen, or null where the host
  // side has no screen to give.
  full: null,
  // Linking, where the host side has it: { me, groups, peers }. This
  // instance's number, the group of each linked setting by its id,
  // and every other instance as { uid, name, track, keys: { key:
  // group } }, its track being its host's name for where it sits.
  links: null,
  // The other instances as they are shown here, by their numbers, while
  // they are: { own, rows, meters, values, levels }, as each has told.
  others: {},
  // Whose sound goes where, where the host side has it: what this
  // instance is called and whether it is sending, `takers` that have
  // its sound, `taken`, the sender of each of its sidechains and how
  // that stands, and `offered`, every instance it could take from.
  // Each is { called, track, name }, with more beside it.
  sends: null,
  // The other plugins chosen to be drawn beside the sound, each { peer },
  // with its `levels` at each step of pitch in dB once it has answered, or
  // `away`, what it went by, where the project had one that is not here.
  beside: []
}

// The levels either side of each equaliser as the host sends them, in
// tenths of a dB and a floor for nothing, in dB with null for nothing.
// With them each of two parts of what went in, then of what comes out and
// then of the sidechain, where that was asked, and the middle, the sides, the
// left and the right of each while a tone is matched.
const aroundOf = (told, parted = {}, halves = null) => {
  const inDb = (levels) => levels.map((v) => (v <= -1200 ? null : v / 10))
  return Object.fromEntries(Object.entries(told).map(([set, ways]) => {
    const [before, after, key] = ways.map(inDb)
    const parts = parted[set]?.map(inDb)
    return [set, {
      before,
      after,
      ...(key ? { key } : {}),
      ...(parts
        ? { partsIn: parts.slice(0, 2), parts: parts.slice(2, 4) }
        : {}),
      ...(parts?.length > 4 ? { keyParts: parts.slice(4) } : {}),
      ...(halves && set === 'eq'
        ? { halves: halves.map((two) => two.map(inDb)) }
        : {})
    }]
  }))
}

// How many other plugins can be drawn beside the sound at once.
export const MOST_BESIDE = 4
// Those chosen once the page has asked for `peer` alone, for it as well as
// them (`more`), for all but the one at the place `less`, or for none.
export const besideAsked = (all, { peer, more, less }) => {
  if (less !== undefined) return all.filter((_, i) => i !== less)
  if (!more) return peer ? [{ peer }] : []
  return all.length < MOST_BESIDE && !all.some((one) => one.peer === peer)
    ? [...all, { peer }]
    : all
}

const besideOf = ({ peer, levels, parted, away }) => {
  const inDb = (all) => all.map((v) => (v <= -1200 ? null : v / 10))
  return {
    peer,
    ...(away ? { away } : {}),
    ...(levels ? { levels: inDb(levels) } : {}),
    ...(parted ? { parts: parted.map(inDb) } : {})
  }
}

// How many samples of what goes out have clipped since the count was
// last put back, or of what comes in, by the key of its meter: what is
// counted, and where it was put back.
const CLIPS = {
  level: ['clipped', 'clippedFrom'],
  input: ['clippedIn', 'clippedInFrom']
}
// How loud that is on average, in dB, or null where nothing says.
const meanOf = (state, key) => {
  const at = ['input', 'level'].indexOf(key)
  return state.signal?.means?.[at] ?? null
}
export const clippedSince = (state, key = 'level') => {
  const [count, from] = CLIPS[key]
  return (state.signal?.[count] ?? 0) - state[from]
}

// A count of them, in few letters however long it is.
export const clippedSays = (count) => {
  const [by, unit] = count < 1e4
    ? [1, '']
    : count < 1e6 ? [1e3, 'k'] : [1e6, 'M']
  const n = count / by
  // Never rounded up to one that has not been reached.
  const said = unit === 'M' && n < 10 ? Math.floor(n * 10) / 10 : Math.floor(n)
  return count ? `${said}${unit} clipped` : ''
}

export const reduce = (state, msg) => {
  if (msg.type === 'hello') {
    const { type, version, ...rest } = msg
    return { ...EMPTY, ...rest, ...levelsOf(rest.levels), ready: true }
  }
  if (msg.type === 'state') {
    return { ...state, values: msg.values, texts: msg.texts }
  }
  if (msg.type === 'signal') {
    const real = (samples) => samples.map((v) => v / msg.scale)
    const clipped = msg.clipped ?? 0
    const came = msg.clippedIn ?? 0
    return {
      ...state,
      // A count that has gone back is another run of sound.
      clippedFrom: clipped < state.clippedFrom ? 0 : state.clippedFrom,
      clippedInFrom: came < state.clippedInFrom ? 0 : state.clippedInFrom,
      beside: (msg.beside ?? []).map(besideOf),
      signal: {
        rate: msg.rate,
        input: real(msg.input),
        output: real(msg.output),
        ...(msg.side ? { side: real(msg.side) } : {}),
        ...(msg.matched ? { matched: msg.matched } : {}),
        // How much there was in each third of an octave, now and then.
        ...(msg.thirds ? { thirds: msg.thirds } : {}),
        // How alike the plugin measured the two sides to be, and how
        // many samples of sound have gone by, where the host says.
        ...(msg.alike === undefined ? {} : { alike: msg.alike }),
        // Which way they lean, and how many samples have clipped.
        ...(msg.leans === undefined ? {} : { leans: msg.leans }),
        ...(msg.clipped === undefined ? {} : { clipped }),
        ...(msg.clippedIn === undefined ? {} : { clippedIn: came }),
        // How loud the two are on average, coming in and going out, in dB.
        ...(msg.means ? { means: msg.means } : {}),
        // How many had before the editor opened.
        ...(msg.clippedShut ? { clippedShut: msg.clippedShut } : {}),
        ...(msg.at === undefined ? {} : { at: msg.at }),
        // How much of each step of pitch is on the sides, which comes
        // with some of the sound and stands until it comes again.
        ...(msg.spread
          ? { spread: msg.spread.map((v) => (v < 0 ? null : v / 1000)) }
          : state.signal?.spread ? { spread: state.signal.spread } : {}),
        // And how much was before the guard for bass on the sides, while
        // that is at work.
        ...(msg.spread
          ? msg.before
            ? { before: msg.before.map((v) => (v < 0 ? null : v / 1000)) }
            : {}
          : state.signal?.before ? { before: state.signal.before } : {}),
        // And with it how alike the two sides are in each of five bands
        // and which is the louder: [alike, leans], or null for silence.
        ...(msg.bands
          ? { bands: msg.bands }
          : state.signal?.bands ? { bands: state.signal.bands } : {}),
        // How loud what a sidechain plugin follows is at each of the
        // same steps, in dB: it comes and stands the same way.
        ...(msg.followed
          ? { followed: msg.followed.map((v) => (v <= -120 ? null : v)) }
          : state.signal?.followed ? { followed: state.signal.followed } : {}),
        // How loud each step of pitch is going into each equaliser on
        // the page and coming out, in dB: { eq: { before, after } }.
        ...(msg.around
          ? { around: aroundOf(msg.around, msg.parted, msg.halves) }
          : {}),
        // How loud what one band listens to is, for the one whose level
        // the page asked for: { set, band, db }, null for nothing.
        ...(msg.level ? { level: msg.level } : {})
      }
    }
  }
  // Said by the page itself as it asks for one, so that it is known
  // before there is any sound.
  if (msg.type === 'beside') {
    return { ...state, beside: besideAsked(state.beside, msg) }
  }
  if (msg.type === 'unclip') {
    const [count, from] = CLIPS[msg.key ?? 'level']
    return { ...state, [from]: state.signal?.[count] ?? 0 }
  }
  if (msg.type === 'learn') {
    return {
      ...state,
      learn: {
        waiting: msg.waiting,
        map: msg.map ?? {},
        // Those a press of theirs turns over, where the host says, and
        // the controllers a new instance starts with.
        ...(msg.presses ? { presses: msg.presses } : {}),
        ...(msg.starts ? { starts: msg.starts } : {})
      }
    }
  }
  if (msg.type === 'links') {
    const { me, groups = {}, keeps = [], alone = [], peers = [] } = msg
    const links = { me, groups, keeps, alone, peers }
    // A person's standing word on quality, where the host has one.
    const { everywhere = null } = msg
    return { ...state, links, everywhere }
  }
  // What is new of the other instances: each is told in parts, and
  // `none` is that they are looked at no longer.
  if (msg.type === 'others') {
    if (msg.none) return { ...state, others: {} }
    const others = { ...state.others }
    msg.list.forEach(({ uid, ...news }) => {
      others[uid] = { values: [], levels: [], ...others[uid], ...news }
    })
    return { ...state, others }
  }
  if (msg.type === 'sends') {
    const { type, ...sends } = msg
    return { ...state, sends }
  }
  if (msg.type === 'presets') {
    return {
      ...state,
      files: msg.list,
      filesDir: msg.dir,
      starred: msg.starred ?? state.starred,
      favourites: msg.favourites ?? state.favourites,
      tags: msg.tags ?? state.tags,
      opens: msg.opens === undefined ? state.opens : msg.opens
    }
  }
  if (msg.type === 'full') return { ...state, full: msg.on === true }
  if (msg.type === 'host-menu') {
    return { ...state, hostMenu: { id: msg.id, items: msg.items } }
  }
  if (msg.type === 'host-presets') return { ...state, hostFiles: msg.list }
  if (msg.type === 'preset-refused') {
    return { ...state, refused: (state.refused ?? 0) + 1 }
  }
  if (msg.type === 'songs') {
    const { type, ...songs } = msg
    return { ...state, songs }
  }
  if (msg.type === 'song') {
    const { type, ...song } = msg
    return { ...state, song }
  }
  if (msg.type === 'says') {
    return { ...state, says: msg.texts ?? {} }
  }
  if (msg.type === 'meters') {
    return {
      ...state,
      ...levelsOf(msg.levels),
      levelTexts: msg.levelTexts,
      readAt: msg.at ?? null
    }
  }
  // The page's own move, shown at once in the page's own words; the
  // host's text follows within a tick.
  if (msg.type === 'local') {
    const { index, value } = msg
    const text = describe(state.params[index], value)
    return {
      ...state,
      values: state.values.map((v, i) => (i === index ? value : v)),
      texts: state.texts.map((t, i) => (i === index ? text : t))
    }
  }
  return state
}

// ---- the bridge

const post = (msg) => window.ipc?.postMessage(JSON.stringify(msg))

const makeStore = () => {
  let state = EMPTY
  const listeners = new Set()
  const tell = (prev) => listeners.forEach((fn) => fn(state, prev))
  return {
    get: () => state,
    on: (fn) => { listeners.add(fn); return () => listeners.delete(fn) },
    receive: (msg) => {
      const prev = state
      state = reduce(state, msg)
      if (state !== prev) tell(prev)
    }
  }
}

// Whether two things a product keeps beside its settings are the same:
// they are plain data, and may have been to the plugin and back.
const sameData = (a, b) => a === b || JSON.stringify(a) === JSON.stringify(b)

// The page's own record of its gestures, with compare: two sets of
// settings, A and B, to flip between.
const makeSession = (store) => {
  let history = NO_HISTORY
  let slot = 'A'
  const kept = { A: null, B: null }
  // Gestures are counted as they begin and end, to know which of them
  // were under way at once.
  let count = 0
  let ended = 0
  const listeners = new Set()
  const tell = () => {
    listeners.forEach((fn) => fn())
    keepSoon()
  }

  // One setting moved as a whole gesture, without recording it.
  const put = (index, value) => {
    rest()
    const id = store.get().params[index].id
    post({ type: 'begin', id })
    store.receive({ type: 'local', index, value })
    post({ type: 'set', id, value })
    post({ type: 'end', id })
  }
  const step = (result, pick) => {
    if (!result) return
    const [next, change] = result
    history = next
    ended = 0
    movesOf(change).forEach((move) => (move.put
      ? move.put(pick(move))
      : put(move.index, pick(move))))
    tell()
  }
  // A run of the wheel under way, or an arrow key held down: the handle
  // it is on, held as a hand holds it, so all of it is one gesture for
  // the host and one step here. It is over when the wheel has rested
  // or the key is let go, or when anything else is done.
  let run = null
  const rest = () => {
    if (!run) return
    const { handle, timer } = run
    clearTimeout(timer)
    run = null
    handle.end()
  }
  // A control that is drawn afresh as it moves makes its handle again.
  const same = (a, b) => a === b ||
    (a?.index !== undefined && a.index === b.index)
  const runs = (handle, move, by) => {
    if (!same(run?.handle, handle) || run.by !== by) {
      rest()
      handle.begin()
      run = { handle, by }
    }
    clearTimeout(run.timer)
    run.timer = setTimeout(rest, RUN_MS[by])
    move()
  }
  const turn = (handle, value) =>
    runs(handle, () => handle.move(value), 'wheel')
  // What the page has beside the settings, for A and B to keep too.
  const others = new Set()
  const locked = new Set()
  // The sound a gain goes by is this song's, and no preset knows it.
  const songs = () => store.get().params
    .flatMap(({ key }, index) => (HEARD_KEYS.includes(key) ? [index] : []))
  // What else is kept for the next page and in the project, and is no
  // part of A and B.
  const notes = new Map()

  // The plugin keeps the steps and both sets for the next page, which
  // the host may close this one for at any moment.
  const nameOf = (put) => [...others].find((one) => one.put === put)?.key
  const putOf = (name) => [...others].find((one) => one.key === name)?.put
  const idOf = (index) => store.get().params[index].id
  const indexOf = (id) => store.get().params.findIndex((p) => p.id === id)
  const packedSide = (side, most) => side && {
    values: side.values.map((value, index) => [idOf(index), value]),
    more: Object.fromEntries([...side.more]
      .filter(([one]) => one.key).map(([one, was]) => [one.key, was])),
    history: packed(side.history, nameOf, most, idOf)
  }
  const left = (most) => ({
    slot,
    history: packed(history, nameOf, most, idOf),
    other: packedSide(kept[slot === 'A' ? 'B' : 'A'], most)
  })
  const noted = () => Object.fromEntries(
    [...notes].map(([name, note]) => [name, note.now()]))
  // What a project saves of it: fewer steps, and nothing of a page
  // that nothing was done on. One step may be too long to save, and
  // what is noted goes all the same.
  const saved = () => {
    const mine = left(STEPS_SAVED)
    const some = mine.other || history.past.length || history.future.length
    return some ? { ...mine, notes: noted() } : null
  }
  let keeping = null
  const keep = () => {
    clearTimeout(keeping)
    keeping = null
    post({
      type: 'steps',
      data: { ...left(STEPS_KEPT), notes: noted() },
      saved: saved()
    })
  }
  const keepSoon = () => { keeping ??= setTimeout(keep, KEEP_MS) }
  // What an earlier page of this instance left, or the project it was
  // saved in, unless something has been done on this one already.
  const resume = (left) => {
    const touched = history !== NO_HISTORY || kept.A || kept.B
    if (touched || !['A', 'B'].includes(left?.slot)) return
    history = unpacked(left.history, putOf, indexOf)
    slot = left.slot
    Object.entries(left.notes ?? {})
      .forEach(([name, was]) => notes.get(name)?.put(was))
    const { other } = left
    if (other?.values) {
      const named = [...others].filter((one) => one.key in (other.more ?? {}))
      const were = new Map(other.values)
      kept[slot === 'A' ? 'B' : 'A'] = {
        values: savedValues(store.get().params, (row) => were.get(row.id)),
        more: new Map(named.map((one) => [one, other.more[one.key]])),
        history: unpacked(other.history, putOf, indexOf)
      }
    }
    listeners.forEach((fn) => fn())
  }
  // What is set now, for the side it is on.
  const side = () => ({
    values: [...store.get().values],
    more: new Map([...others].map((one) => [one, one.now()])),
    history
  })
  // What the other side would have to change to be as this one is.
  const apart = () => {
    const other = kept[slot === 'A' ? 'B' : 'A']
    if (!other) return []
    const all = [...others].filter((one) => other.more.has(one) &&
      !sameData(other.more.get(one), one.now()))
    const batch = [
      ...differences(other.values, store.get().values).map(([index, after]) =>
        ({ index, before: other.values[index], after })),
      ...all.map((one) => ({
        before: other.more.get(one), after: one.now(), put: one.put
      }))
    ]
    const only = all.length === batch.length && all.every((one) => one.along)
    return only ? [] : batch
  }
  return {
    resume,
    // Has the plugin keep `now()`, plain data, for the next page to be
    // given by `put`. It gives back what says that it has changed.
    note: (name, note) => {
      notes.set(name, note)
      return keepSoon
    },
    leave: () => { rest(); if (keeping) keep() },
    // Whether A and B are not the same, and the other made as this
    // one is, which is a step there to undo.
    get apart () { return apart().length > 0 },
    copy: () => {
      rest()
      const batch = apart()
      if (!batch.length) return
      const name = slot === 'A' ? 'B' : 'A'
      const history = recorded(kept[name].history, { batch })
      kept[name] = { ...side(), history }
      tell()
    },
    on: (fn) => { listeners.add(fn); return () => listeners.delete(fn) },
    // `change` is a setting's, or { before, after, put } for what is no
    // setting: `put` is given one of the two to go back to.
    // `began` is what `begun` gave when the gesture started: one that
    // started before the last had ended is one step with it.
    begun: () => {
      rest()
      return ++count
    },
    // One notch of the wheel over `handle`, one press or repeat of an
    // arrow key, which has `move` move it, and the end of a run.
    turn,
    press: (handle, move) => runs(handle, move, 'key'),
    rest,
    record: (change, began = Infinity) => {
      const next = recorded(history, change, began < ended)
      if (next !== history) ended = ++count
      history = next
      tell()
    },
    // Has A and B keep something more: `now()` says what it is and
    // `put` brings it back. With a `key` of its own it is kept, with
    // its steps, while no page is open: it must be plain data. One
    // that only goes `along` with the rest is no difference by itself.
    also: (one) => { others.add(one); return () => others.delete(one) },
    undo: () => {
      rest()
      step(undone(history), (change) => change.before)
    },
    redo: () => {
      rest()
      step(redone(history), (change) => change.after)
    },
    get canUndo () { return history.past.length > 0 },
    get canRedo () { return history.future.length > 0 },
    get slot () { return slot },
    put,
    // Every setting to `to` as one step, but for the locked ones, and
    // with them whatever `more` changes, each as `record` is given it.
    // `along`, once all that is done, gives what else belongs to the
    // step, which is none if nothing but that has changed.
    apply: (to, more = [], along = () => []) => {
      rest()
      const moves = presetMoves(store.get().values, to, [...locked, ...songs()])
      moves.forEach(([index, , after]) => put(index, after))
      more.forEach((one) => one.put(one.after))
      const batch = [
        ...moves.map(([index, before, after]) => ({ index, before, after })),
        ...more
      ]
      const besides = along()
      history = recorded(history,
        { batch: batch.length ? [...batch, ...besides] : [] })
      ended = 0
      tell()
    },
    // A locked setting stays where it is when a preset is loaded.
    lock: (index, on) => {
      if (on) locked.add(index)
      else locked.delete(index)
      tell()
    },
    isLocked: (index) => locked.has(index),
    get locked () { return [...locked, ...songs()] },
    // Keeps what is set now under this letter and goes to the other,
    // which starts as a copy: the first flip changes nothing. Each has
    // its own steps to undo, a copy starting with those it was made by.
    flip: () => {
      rest()
      const left = side()
      const { values: now, more } = left
      kept[slot] = left
      slot = slot === 'A' ? 'B' : 'A'
      const to = kept[slot] ?? left
      history = to.history
      ended = 0
      differences(now, to.values).forEach(([i, v]) => put(i, v))
      to.more.forEach((was, one) => {
        if (was !== more.get(one)) one.put(was)
      })
      tell()
    }
  }
}

// How long the wheel rests before what it did is a step of its own. A
// key is over when it is let go, and this long after its last repeat in
// case that is never heard: longer than any keyboard waits to repeat.
const RUN_MS = { wheel: 500, key: 1500 }

// How soon after a step the plugin is told of it, and how many
// characters of steps it is given for each of A and B: for the next
// page, and for the project.
const KEEP_MS = 100
const STEPS_KEPT = 400000
const STEPS_SAVED = 30000

// A handle on one setting: what a control reads and how it moves it.
const settingHandle = (store, session, index) => {
  const row = () => store.get().params[index]
  let before = null
  let began = null
  const move = (value) => {
    const norm = snap(row(), value)
    if (norm === store.get().values[index]) return
    store.receive({ type: 'local', index, value: norm })
    post({ type: 'set', id: row().id, value: norm })
  }
  const begin = () => {
    before = store.get().values[index]
    began = session.begun()
    post({ type: 'begin', id: row().id })
  }
  const end = () => {
    post({ type: 'end', id: row().id })
    session.record({ index, before, after: store.get().values[index] }, began)
  }
  return {
    index,
    get row () { return row() },
    get value () { return store.get().values[index] },
    get text () { return store.get().texts[index] ?? '' },
    // The value in the setting's own terms, for a picture to draw from.
    get plain () { return plainOf(row(), store.get().values[index]) },
    begin,
    move,
    end,
    // A whole gesture at once: a click, a key, a typed value.
    set: (value) => { begin(); move(value); end() },
    // One notch of the wheel, part of a run (`makeSession`).
    turn (value) { session.turn(this, value) },
    // One press of an arrow key, or a repeat of one held.
    press (value) { session.press(this, () => this.move(value)) },
    on: (fn) => store.on((s, prev) => {
      const moved = s.values[index] !== prev.values[index]
      if (moved || s.texts[index] !== prev.texts[index]) fn()
    })
  }
}

// A handle on something that is no setting of the host's (a step of a
// chain, one note of many), for any control to work as it works a
// setting: `row` says what it is, in its own terms, `now()` where it
// is, `put(plain)` moves it, and `on(fn)` has `fn` called when it has
// moved. `said()`, if given, is its words, or nothing for the page to
// find some. A finished gesture is a step in the same history as the
// settings', and the host is told nothing.
export const ownHandle = (session, row, { now, put, on, said }) => {
  const whole = {
    kind: 'range',
    lo: 0,
    hi: 1,
    skew: 1,
    unit: '',
    decimals: 0,
    step: 0,
    about: '',
    short: row.title,
    ...row
  }
  whole.steps = whole.kind === 'list'
    ? whole.choices.length - 1
    : whole.step > 0 ? Math.round((whole.hi - whole.lo) / whole.step) : 0
  whole.default = normOf(whole, row.default ?? 0)
  let before = null
  let began = null
  const begin = () => {
    before = now()
    began = session.begun()
  }
  const move = (norm) => {
    const plain = plainOf(whole, snap(whole, norm))
    if (plain !== now()) put(plain)
  }
  const end = () => session.record({ before, after: now(), put }, began)
  return {
    own: true,
    row: whole,
    get value () { return normOf(whole, now()) },
    get plain () { return now() },
    get text () {
      return said?.() || describe(whole, normOf(whole, now()))
    },
    begin,
    move,
    end,
    set: (norm) => { begin(); move(norm); end() },
    turn (norm) { session.turn(this, norm) },
    press (norm) { session.press(this, () => move(norm)) },
    on
  }
}

// The two that say where the guard for bass on the sides is, as one
// setting (`cornerMoves`): every page's `sides_from` is this, so wherever
// it is put it shows the corner there is and goes as far as it can.
const withCorner = (p) => {
  const { sides_from: from, sides_higher: higher } = p
  if (!from || !higher) return p
  const row = () => ({
    ...from.row,
    hi: higher.row.hi,
    skew: higher.row.skew,
    steps: 0,
    default: 0
  })
  const at = () => Math.max(from.plain, higher.plain)
  const moves = (norm) => cornerMoves(from.row.hi, plainOf(row(), norm))
  const move = (norm) => {
    const to = moves(norm)
    from.move(normOf(from.row, to.from))
    higher.move(normOf(higher.row, to.higher))
  }
  const begin = () => { from.begin(); higher.begin() }
  const end = () => { from.end(); higher.end() }
  // A press or a notch goes by the step low down, where bass is and a
  // share of the travel would be a third of an octave and more, and over
  // that by what it asks, or by a step where that is less than one.
  const stepped = (norm) => {
    const now = at()
    const up = norm > normOf(row(), now)
    const low = up ? now < from.row.hi : now <= from.row.hi
    const { from: a, higher: b } = moves(norm)
    if (!low && Math.max(a, b) !== now) return norm
    const step = low ? from.row.step : higher.row.step
    return normOf(row(), clamp(now + (up ? step : -step), 0, higher.row.hi))
  }
  const own = {
    row: { get: row },
    value: { get: () => normOf(row(), at()) },
    plain: { get: at },
    text: { get: () => higher.plain > from.plain ? higher.text : from.text },
    begin: { value: begin },
    move: { value: move },
    end: { value: end },
    set: { value: (norm) => { begin(); move(norm); end() } },
    turn: { value (norm) { from.turn.call(this, stepped(norm)) } },
    press: { value (norm) { from.press.call(this, stepped(norm)) } },
    on: {
      value: (fn) => {
        const offs = [from.on(fn), higher.on(fn)]
        return () => offs.forEach((off) => off())
      }
    }
  }
  return { ...p, sides_from: Object.create(from, own) }
}

// Several settings moved in one go, each [handle, to]: one gesture.
const moveAll = (moves) => {
  moves.forEach(([handle]) => handle.begin())
  moves.forEach(([handle, to]) => handle.move(to))
  moves.forEach(([handle]) => handle.end())
}

const defaultAll = (handles) =>
  moveAll(handles.map((handle) => [handle, handle.row.default]))

const meterHandle = (store, index) => ({
  index,
  get row () { return store.get().meters[index] },
  get value () { return store.get().levels[index] ?? 0 },
  // The same, and past 1 for a level over full scale.
  get peak () { return store.get().peaks[index] ?? 0 },
  // Words the plugin's own side has it say, a note's name for one,
  // where it would say its number; null when it has none.
  get named () {
    const { says, meters } = store.get()
    return says[meters[index]?.key] ?? null
  },
  get text () { return this.named ?? store.get().levelTexts[index] ?? '' },
  // For the levels of what goes out and of what comes in, which are
  // counted: how many samples have clipped since that was put back. Null
  // for any other.
  get clipped () {
    const { key } = store.get().meters[index] ?? {}
    return CLIPS[key] ? clippedSince(store.get(), key) : null
  },
  // How many of what goes out had before the editor opened.
  get clippedShut () {
    const { meters, signal } = store.get()
    return meters[index]?.key === 'level' ? signal?.clippedShut ?? 0 : 0
  },
  // How loud it is on average over a third of a second, on the scale of
  // `value`; null where nothing says.
  get mean () {
    const { key } = store.get().meters[index] ?? {}
    const db = meanOf(store.get(), key)
    return db === null ? null : clamp((db + 60) / 60)
  },
  putBack: () => {
    const { key } = store.get().meters[index]
    store.receive({ type: 'unclip', key })
  },
  on: (fn) => store.on((s, prev) => {
    const key = s.meters[index]?.key
    const renamed = s.says[key] !== prev.says[key]
    const counted = CLIPS[key] &&
      clippedSince(s, key) !== clippedSince(prev, key)
    const evened = meanOf(s, key) !== meanOf(prev, key)
    if (s.peaks[index] !== prev.peaks[index] || renamed || counted || evened) {
      fn()
    }
  })
})

const byKey = (rows, make) => Object.fromEntries(
  rows.map((row, index) => [row.key, make(index)])
)

// ---- the theme: light or dark, chosen once for every editor this
// host shows, since they share the page's storage

const THEME_KEY = 'kit-theme'

// The plugin on the page once it is known, as a choice for it alone
// is kept: `theme.kit-room`.
let whose = null
const ownKey = (name, plugin) =>
  `${name}.${plugin.toLowerCase().replace(/[^a-z0-9]/g, '-')}`
  .slice(0, 32)

const readKept = (key) => {
  try { return window.localStorage.getItem(key) } catch { return null }
}

const writeKept = (key, value) => {
  try {
    if (value == null) window.localStorage.removeItem(key)
    else window.localStorage.setItem(key, value)
  } catch {}
}

// The theme of this plugin alone, or nothing while it is as every
// other is.
const ownTheme = () => {
  const own = whose && readKept(`${THEME_KEY}:${ownKey('theme', whose)}`)
  return own === 'all' ? null : own
}

const savedTheme = () => {
  const own = ownTheme()
  if (own) return own === 'system' ? null : own
  return readKept(THEME_KEY)
}

const currentTheme = () => document.documentElement.dataset.theme

// The themes the host side has read, and the one of them drawn.
let themes = []
// The files the host side would not take, and where the folder is,
// for Settings to say.
let themesLeft = { refused: [], folder: '', standing: '' }
const aWord = (text, longest) => (typeof text === 'string'
  ? text.slice(0, longest)
  : '')
export const leftFrom = (msg) => ({
  refused: (Array.isArray(msg?.refused) ? msg.refused : []).slice(0, 64)
    .map((left) => ({
      file: aWord(left?.file, 64), why: aWord(left?.why, 200)
    }))
    .filter(({ file, why }) => file && why),
  folder: aWord(msg?.folder, 400),
  standing: aWord(msg?.default, LONGEST_THEME)
})
// The theme being made, while it is: what is drawn in place of the
// one chosen (`look`), and what hears what the host makes of it.
const making = { look: null, hear: () => {} }

const currentLook = () => document.documentElement.dataset.look ?? null

const applyTheme = (theme) => {
  const root = document.documentElement
  const look = making.look ?? lookFor(theme, themes,
    window.matchMedia('(prefers-color-scheme: light)').matches,
    themesLeft.standing)
  THEME_NAMES.forEach((name) => root.style.removeProperty(name))
  Object.entries(look.vars).forEach(([name, value]) =>
    root.style.setProperty(name, value))
  root.dataset.theme = look.base
  if (look.name) root.dataset.look = look.name
  else delete root.dataset.look
}

const startTheme = () => applyTheme(savedTheme())

const PREFS_KEY = 'kit-prefs'

const readPrefs = () => {
  try {
    return prefsFor(JSON.parse(window.localStorage.getItem(PREFS_KEY)))
  } catch { return prefsFor(null) }
}

let prefs = prefsFor(null)

const applyPrefs = () => {
  document.documentElement.dataset.motion = prefs.motion.toLowerCase()
}

// A plugin's own words with its own side off the audio thread, for a
// plugin that has one (`kit::Side`): whatever the two of them mean by
// them. `tellSide` says one, any JSON; `onSide` has `fn` called with
// each thing the side says, and gives back a way to stop.
const sideHeard = new Set()
export const tellSide = (data) => post({ type: 'side', data })
export const onSide = (fn) => {
  sideHeard.add(fn)
  return () => sideHeard.delete(fn)
}

// Files between a person's folders and that side, which knows them by
// where they are, as a page never does. `tellFile` has it know where
// one is that was let go of here or picked in a dialog, where the
// webview can say: before anything is said of what is in it. `onGiven`
// has `fn` called with each file the side has this page read
// (`kit::Ask::Give`), as { name, blob }, a promise of what is in it.
const filesGiven = new Set()
export const tellFile = (file) => {
  try {
    window.chrome?.webview?.postMessageWithAdditionalObjects?.(
      JSON.stringify({ type: 'came' }), [file])
  } catch { /* One made on the page is nowhere, and may be refused. */ }
}
export const onGiven = (fn) => {
  filesGiven.add(fn)
  return () => filesGiven.delete(fn)
}
const hearGiven = ({ at, name }) => {
  const blob = async () => {
    const got = await window.fetch(at)
    if (!got.ok) throw new Error('It could not be read')
    return got.blob()
  }
  filesGiven.forEach((fn) => fn({ name, blob }))
}

// Says a choice to the host side, which keeps it where every editor
// in every host finds it, if it has anywhere to.
const say = (name, value) => post({ type: 'choice', key: name, value })

const holdPrefs = (next) => {
  prefs = prefsFor(next)
  try { window.localStorage.setItem(PREFS_KEY, JSON.stringify(prefs)) } catch {}
  applyPrefs()
  window.dispatchEvent(new Event('kit-prefs'))
}

const setPref = (key, choice) => {
  holdPrefs({ ...prefs, [key]: choice })
  say(key, prefs[key])
}

// What is kept of songs, and what a host's own list shows: chosen for
// every plugin, or for one by its name. The host side reads these
// itself, so the page only says them and shows what was said.
const SONGS_KEY = 'songs'
const LISTED_KEY = 'host-presets'
let songChoices = {}
const songKey = (plugin) => ownKey(SONGS_KEY, plugin)
const chooseSongs = (key, value) => {
  songChoices = { ...songChoices, [key]: value }
  say(key, value)
}
const hearSongChoices = (told) => {
  const next = Object.fromEntries(Object.entries(told).filter(([key]) =>
    key === LISTED_KEY || key.split('.')[0] === SONGS_KEY))
  if (JSON.stringify(next) === JSON.stringify(songChoices)) return
  songChoices = next
  window.dispatchEvent(new Event('kit-choices'))
}
const songRows = (ui) => {
  const own = songKey(ui.name)
  const word = { on: 'On', off: 'Off' }
  const LISTED = { off: 'Off', mine: 'Mine', songs: 'Mine and songs' }
  return [
    ['Keep what songs use',
      'Every plugin as it is, each time its project is saved',
      ['Off', 'On'], word[songChoices[SONGS_KEY]] ?? 'On',
      (pick) => chooseSongs(SONGS_KEY, pick.toLowerCase())],
    [`Keep ${ui.name}`, 'This plugin alone',
      ['As above', 'Off', 'On'], word[songChoices[own]] ?? 'As above',
      (pick) => chooseSongs(own, pick === 'As above'
        ? 'all'
        : pick.toLowerCase())],
    ['In the host', 'Your presets in its VST3 list too',
      Object.values(LISTED), LISTED[songChoices[LISTED_KEY]] ?? 'Off',
      (pick) => chooseSongs(LISTED_KEY, Object.keys(LISTED)
        .find((key) => LISTED[key] === pick))]
  ]
}

const drawTheme = () => {
  startTheme()
  window.dispatchEvent(new Event('kit-theme'))
}

// Back to whatever the system is set to, forgetting the choice.
const forgetTheme = () => {
  writeKept(THEME_KEY, null)
  drawTheme()
}

// This plugin's own theme: one by name, light, dark, `system`, or
// `all` for the one every plugin has.
const holdOwnTheme = (theme) => {
  writeKept(`${THEME_KEY}:${ownKey('theme', whose)}`, theme)
  drawTheme()
}

const setOwnTheme = (theme) => {
  holdOwnTheme(theme)
  say(ownKey('theme', whose), theme)
}

const followComputer = () => {
  if (ownTheme()) return setOwnTheme('system')
  forgetTheme()
  say('theme', 'system')
}

// The theme as a choice, for Settings and for a page a product brings
// that offers it as a control of its own: what there is to pick, which
// is picked, and picking one. Auto is no theme of a person's own:
// the product's, or the computer's light or dark.
const themeOptions = () =>
  ['Light', 'Dark', ...themes.map(({ name }) => name), 'Auto']

const themeNow = () => {
  if (!savedTheme()) return 'Auto'
  const base = currentTheme()
  return currentLook() ?? base[0].toUpperCase() + base.slice(1)
}

// A theme as it is kept, by what it is offered as, and back again.
const themeAs = (pick) => pick === 'Auto'
  ? 'system'
  : themes.some(({ name }) => name === pick) ? pick : pick.toLowerCase()
const themeSaid = (kept) => themeOptions()
  .find((pick) => themeAs(pick) === (kept ?? 'system')) ?? null

const pickTheme = (pick) => (pick === 'Auto'
  ? followComputer()
  : setTheme(themeAs(pick)))

// The theme, and whether it is every plugin's or this one's alone. One
// that goes its own way starts with what it is drawn in now, and one
// that goes back has what every plugin has.
const themeRows = (ui) => {
  const REACH = ['Every plugin', `${ui.name} alone`]
  const own = ownTheme()
  return [
    ['Theme', themesLeft.standing
      ? `${themesLeft.standing} unless told`
      : 'Follows the computer unless told',
    themeOptions(), themeSaid(savedTheme()), pickTheme],
    ['Theme is for', 'Whose the choice above is', REACH, REACH[own ? 1 : 0],
      (pick) => {
        if (pick === REACH[0]) setOwnTheme('all')
        else if (!own) setOwnTheme(savedTheme() ?? 'system')
      }]
  ]
}

// What this plugin offers, set once as the page is built.
let densities = DENSITIES

// What a person chose is kept as they chose it, for every editor, and
// shown here as near to it as this plugin goes.
const holdDensity = (density) => {
  document.documentElement.dataset.density =
    densityFor(density, density, densities)
  try { window.localStorage.setItem(DENSITY_KEY, density) } catch {}
  window.dispatchEvent(new Event('kit-density'))
}

const setDensity = (density) => {
  holdDensity(density)
  say('density', density)
}

const DENSITY_KEY = 'kit-density'

const currentDensity = () => document.documentElement.dataset.density

const startDensity = (preferred, asked) => {
  let saved = null
  try { saved = window.localStorage.getItem(DENSITY_KEY) } catch {}
  densities = densitiesFor(asked)
  document.documentElement.dataset.density =
    densityFor(saved, preferred, densities)
}

// How long a picture of the past is: how it is looked at and no
// setting of the sound, so it is kept as the density is, for every
// editor that draws one.
const PAST_KEY = 'kit-past'
let pastChoice = PASTS[0]

const startPast = () => {
  let saved = null
  try { saved = window.localStorage.getItem(PAST_KEY) } catch {}
  pastChoice = LENGTHS.includes(saved) ? saved : PASTS[0]
}

const holdPast = (choice) => {
  pastChoice = choice
  try { window.localStorage.setItem(PAST_KEY, choice) } catch {}
  window.dispatchEvent(new Event('kit-past'))
}

const setPast = (choice) => {
  holdPast(choice)
  say('past', choice)
}

const switchDensity = () => {
  const next = nextDensity(currentDensity(), densities)
  setDensity(next)
  return next
}

const holdTheme = (theme) => {
  writeKept(THEME_KEY, theme)
  drawTheme()
  return theme
}

// For every plugin, or for this one where it has a theme of its own.
const setTheme = (theme) => {
  if (ownTheme()) {
    setOwnTheme(theme)
    return theme
  }
  say('theme', theme)
  return holdTheme(theme)
}

// The page's own choices by name, with nothing for one never made. A
// setting still as it ships was not chosen: sending it could put a
// choice made in another host back to where everything starts.
const myChoices = () => {
  const read = (key) => {
    try { return window.localStorage.getItem(key) } catch { return null }
  }
  return {
    theme: read(THEME_KEY),
    density: read(DENSITY_KEY),
    past: read(PAST_KEY),
    ...Object.fromEntries(Object.entries(prefs)
      .filter(([key, choice]) => choice !== PREF_DEFAULTS[key]))
  }
}

// The store's choices, told when the page opens and when another
// editor changes one: taken without being said back, and the page's
// own sent where the store has none.
const hearChoices = (told) => {
  hearSongChoices(told)
  hearWide(told)
  const own = whose && told[ownKey('theme', whose)]
  if (own && own !== (ownTheme() ?? 'all')) {
    holdOwnTheme(own)
    window.dispatchEvent(new Event('kit-choices'))
  }
  const { take, send } = choicesFor(told, myChoices())
  const { theme, density, past, ...settings } = take
  if (theme === 'system') forgetTheme()
  else if (theme) holdTheme(theme)
  if (density) holdDensity(density)
  if (past) holdPast(past)
  if (Object.keys(settings).length) holdPrefs({ ...prefs, ...settings })
  if (Object.keys(take).length) window.dispatchEvent(new Event('kit-choices'))
  Object.entries(send).forEach(([name, value]) => say(name, value))
}

// The themes there are, told when the page opens and when the folder
// changes: the one chosen is put on, or taken off if it has gone.
const hearThemes = (msg) => {
  themes = themesFrom(msg)
  themesLeft = leftFrom(msg)
  startTheme()
  window.dispatchEvent(new Event('kit-theme'))
  window.dispatchEvent(new Event('kit-choices'))
}

const switchTheme = () => setTheme(otherTheme(currentTheme()))

// How the page fills a window of any shape. It is scaled, whole, by
// as much as the tighter of the two directions allows, so nothing gets
// small; then it is laid out as wide and as tall as the window is at
// that scale, so a window that is not the design's shape is filled:
// the glass and its picture take whatever is left over, and no band of
// empty window is left beside or below.
export const fitted = (size, base, zoom = fitScale(size, base)) => {
  return { zoom, width: size[0] / zoom, height: size[1] / zoom }
}

// `full` says whether it has the whole screen, which is no larger a
// window to it but more room.
const fitTo = (root, base, full = () => false) => {
  let before = 1
  const fit = () => {
    const size = [window.innerWidth, window.innerHeight]
    if (!full()) before = fitScale(size, base)
    const to = fitted(size, base, full()
      ? screenScale(size, base, before, prefs.screen)
      : before)
    root.style.width = `${to.width}px`
    root.style.height = `${to.height}px`
    root.style.zoom = to.zoom
  }
  window.addEventListener('resize', fit)
  window.addEventListener('kit-screen', fit)
  fit()
}

// How a page a product brings fills its window. The kit's own page
// scales itself, which it can because it knows every sum it does with
// the pointer. A page the kit did not write is scaled from outside:
// it asks the editor to zoom the whole view, so its window, its
// pointer and everything it measures are scaled as one and none of
// its own sums change. Laid out for `base`, it is zoomed by as much
// as the tighter direction of the window allows, as the kit's page
// is, and then has whatever room is left over to lay out in. The page
// sees less room once it is zoomed, so the window is worked out from
// what it sees and the zoom it last asked for, and it asks again only
// when that changes.
const fitWindow = (base) => {
  let zoom = 1
  const fit = () => {
    const room = [window.innerWidth * zoom, window.innerHeight * zoom]
    const want = Math.round(fitScale(room, base) * 1000) / 1000
    // Within a hundredth is the rounding of what it sees, not a change.
    if (Math.abs(want - zoom) < 0.01) return
    zoom = want
    post({ type: 'zoom', value: want })
  }
  window.addEventListener('resize', fit)
  fit()
}

// What the kit lays over a page (tips, menus, the drawer, a task) is laid
// over this: `#app`, or what a page a product brings says it is. `under`
// is what of that page's the drawer opens beneath, so it stays in reach.
const home = { el: null, under: null }
const homeEl = () => home.el ?? document.getElementById('app')
const makeHome = (el, under = null) => {
  Object.assign(home, { el, under })
  homeEl()?.setAttribute('data-kit-home', '')
}

// Builds the page once the host says hello. `build` gets the handles
// and returns a node or a list of them. `opts.density` is the density
// the plugin starts in until the person picks one, `opts.densities`
// the ones it offers when it has no room for all three, and `opts.presets`
// the presets it ships: [{ name, values: { key: value in its own
// terms } }].
export const mount = (build, opts = {}) => {
  makeHome(opts.root ?? null)
  return join(opts, (ui, store) => {
    const root = homeEl()
    root.replaceChildren(...[build(ui)].flat(Infinity).filter(Boolean))
    fitTo(root, store.get().size, () => store.get().full === true)
    root.dataset.ready = 'true'
  })
}

// Everything a page of the kit's tools needs but the page: what the
// plugin is and how it stands, its history, its presets, the past of its
// meters and the keys that work anywhere. `made` is given the handles
// once the host says hello, and `opts.hear` whatever it says that is
// none of the kit's.
const join = (opts, made) => {
  startTheme()
  startDensity(opts.density, opts.densities)
  prefs = readPrefs()
  applyPrefs()
  let touched = null
  // The last few seconds of every meter, a reading a tick, and the
  // last half a minute by the clock.
  const trail = []
  const past = makePast()
  const readings = makeReadings()
  startPast()
  const store = makeStore()
  const session = makeSession(store)
  // What a person chose for every editor is the page's own business
  // and no part of the plugin's state.
  // So are the plugin's own words with its own side.
  const receive = (msg) => {
    if (msg.type === 'choices') return hearChoices(msg.values ?? {})
    if (msg.type === 'themes') return hearThemes(msg)
    if (msg.type === 'theme-tried') return making.hear(msg)
    if (msg.type === 'steps') return session.resume(msg.data)
    if (msg.type === 'before') return hearBefore(msg)
    if (msg.type === 'side') return sideHeard.forEach((fn) => fn(msg.data))
    if (msg.type === 'given') return hearGiven(msg)
    store.receive(msg)
    opts.hear?.(msg)
  }
  window.kit = {
    receive, store, session, touched: () => touched, trail, tellSide, onSide
  }
  // When the last reading was, and how much sound had gone by then, in
  // ms: whether sound ran between two is told by whether it went on.
  let then = null
  // What the meters were while there was no page, where the plugin
  // kept it: every picture of the past starts with that in it.
  const hearBefore = ({ at, levels }) => {
    const first = then?.at ?? Infinity
    const rows = at.map((when, i) => [when, levelsOf(levels[i])])
      .filter(([when]) => when < first)
    if (!rows.length) return
    const newest = at.at(-1)
    past.before(rows.map(([when, was]) => [when, was.peaks]))
    readings.before(rows.map(([when, was]) =>
      [(newest - when) / 1000, was.levels]), pageClock())
    trail.unshift(...rows.map(([, was]) => was.levels))
    trail.splice(0, trail.length - TRAIL)
    if (!then) then = { at: newest, sound: null, was: true }
    window.dispatchEvent(new Event('kit-past'))
  }
  store.on((state, prev) => {
    if (state.levels === prev.levels || !prev.ready) return
    trail.push(state.levels)
    if (trail.length > TRAIL) trail.shift()
    const at = state.readAt
    const { at: gone, rate } = state.signal ?? {}
    const sound = gone === undefined ? null : gone / rate * 1000
    const told = then !== null && then.sound !== null && at !== null
    // The first after what was kept before there was a page goes on
    // from it, unless a while went by.
    const next = !then?.was || at - then.at < 200
    const ran = !told ? next : sound - then.sound >= (at - then.at) / 2
    // As they came: a picture says how far over full scale a level went.
    past.hear(state.peaks, at, ran)
    readings.hear(state.levels, at, pageClock(), ran)
    then = { at, sound }
  })
  // Escape puts an open panel away, and only that: the keyboard goes
  // back to the host on the next one.
  window.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape') return
    const open = document.querySelector(
      '.kit-sheet[data-panel], .kit-drawer')
    const waiting = store.get().learn?.waiting != null
    const task = homeEl()?.querySelector(':scope > [data-task]')
    const full = store.get().full === true
    if (!open && !waiting && !task && !full) return
    event.stopImmediatePropagation()
    // A panel goes first, then a setting waiting for a controller
    // stops waiting, then a task gives the window back, and then the
    // window gives the screen back.
    if (open) closePanel()
    else if (waiting) post({ type: 'learn', id: null })
    else if (task) closeTask()
    else post({ type: 'full', on: false })
  })
  let built = false
  store.on((state) => {
    if (built || !state.ready) return
    built = true
    document.title = state.name
    whose = state.name
    drawTheme()
    // For who writes the plugin: a scene with an error fails the check.
    ;(opts.presets ?? []).filter((one) => !one.newer)
      .flatMap((one) => presetFaults(state.params, one))
      .forEach((fault) => console.error(fault))
    const presets = makePresets(store, session, state.name, opts.presets ?? [])
    window.kit.presets = presets
    const ui = {
      name: state.name,
      build: state.build,
      p: withCorner(
        byKey(state.params, (i) => settingHandle(store, session, i))),
      m: byKey(state.meters, (i) => meterHandle(store, i)),
      store,
      session,
      presets,
      favourites: favouritesOf(store, state.name),
      song: songOf(store),
      // What the foot of the sheet says about the control under the
      // pointer; `foot` sets it up.
      hint: () => {},
      // The key of the setting being dragged now, for the picture to
      // show in purple; a control says when it is taken and let go.
      touched: () => touched,
      // A meter's readings over the last few seconds, oldest first:
      // the one live thing the page hears of the sound itself.
      trail: (handle) => trail.map((levels) => levels[handle.index] ?? 0),
      // Each of them at the moment it was read, by the page's clock.
      readings: readings.all,
      // The same by the clock and for longer (`makePast`), and how much
      // of it a person has chosen to see: `kit-past` is said on the
      // window when that changes.
      past: {
        all: past.all,
        whole: past.whole,
        scored: past.scored,
        now: () => pastChoice,
        pick: setPast
      },
      // How close a limiter's picture is looked at, the same way.
      // Which of the levels a limiter's picture draws.
      shown: {
        all: PREFS.shown,
        now: () => prefs.shown,
        taken: () => prefs.taken === 'Shown',
        loud: () => prefs.loud === 'Shown',
        pick: (shown) => setPref('shown', shown)
      },
      zoom: {
        all: PREFS.zoom,
        now: () => prefs.zoom,
        pick: (zoom) => setPref('zoom', zoom)
      },
      touch: (key) => {
        touched = key
        window.dispatchEvent(new Event('kit-touch'))
      },
      // What the Stereo sheet keeps while the editor is open: which
      // way its picture is drawn, and the number over the last ten
      // seconds, gathered whether or not the sheet is.
      stereo: { view: 'dots', trace: [], at: null },
      // Says something on the glass in place of the picture, until it
      // is answered: `notice`'s options, or nothing to take it away.
      notify: (said) => {
        const stageEl = document.querySelector('.kit-stage') ?? homeEl()
        stageEl?.querySelector(':scope > .kit-notice')?.remove()
        if (stageEl) delete stageEl.dataset.noticed
        if (!said || !stageEl) return
        stageEl.dataset.noticed = 'true'
        stageEl.append(notice({
          ...said,
          actions: (said.actions ?? []).map((action) => ({
            ...action, run: () => { ui.notify(null); action.run?.() }
          }))
        }))
      }
    }
    ui.presets.ask = (preset, go) => {
      closePanel()
      const names = preset.unknown.join(', ')
      const count = preset.unknown.length
      ui.notify({
        tone: 'Nothing has changed yet',
        title: `${preset.name} was made by a newer version`,
        text: `${count} of its settings ${count === 1 ? 'is' : 'are'} ` +
          `not known here: ${names}.`,
        actions: [
          { name: 'Load what fits', main: true, run: go },
          { name: 'Cancel' }
        ]
      })
    }
    made(ui, store)
    store.on((now, prev) => {
      if (now.full !== prev.full) window.dispatchEvent(new Event('kit-screen'))
    })
  })
  window.addEventListener('keydown', (event) => {
    // A page a product brings may have its own use for any of these.
    if (event.defaultPrevented) return
    const typing = event.target.matches?.('input, select')
    const mod = event.ctrlKey || event.metaKey
    // Escape hands the keyboard back to the host, so its transport
    // shortcuts work again after a click in the editor.
    if (event.key === 'Escape' && !typing) post({ type: 'blur' })
    const { full } = store.get()
    if (event.key === 'F11' && full !== null) {
      event.preventDefault()
      post({ type: 'full', on: !full })
    }
    if (!mod || typing || event.key.toLowerCase() !== 'z') return
    event.preventDefault()
    if (event.shiftKey) session.redo()
    else session.undo()
  })
  window.addEventListener('keyup', (event) => {
    if (ARROWS[event.key]) session.rest()
  })
  // A run of the wheel is not left held when the page goes.
  window.addEventListener('pagehide', session.leave)
  // The browser's own menu is never ours: where a right-click has a
  // menu it has opened by now, and anywhere else nothing opens. A box
  // being typed in keeps its own, for its copy and paste.
  window.addEventListener('contextmenu', (event) => {
    if (!event.target.closest?.('input, textarea')) event.preventDefault()
  })
  leaveFiles()
  post({ type: 'ready' })
  return store
}

// A webview opens a file that is let go of on it, in place of the
// page. Here nothing does, unless a part of the page takes files.
const leaveFiles = () => {
  window.addEventListener('dragover', (event) => {
    event.preventDefault()
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'none'
  }, true)
  window.addEventListener('drop', (event) => event.preventDefault(), true)
}

// The joining of a page that has none of the kit's tools.
const alone = (opts) => {
  startTheme()
  startDensity(opts.density, opts.densities)
  prefs = readPrefs()
  applyPrefs()
  const receive = (msg) => {
    if (msg?.type === 'choices') return hearChoices(msg.values ?? {})
    if (msg?.type === 'themes') return hearThemes(msg)
    if (msg?.type === 'side') return sideHeard.forEach((fn) => fn(msg.data))
    if (msg?.type === 'given') return hearGiven(msg)
    return opts.hear?.(msg)
  }
  window.kit = { receive, tellSide, onSide }
  leaveFiles()
  post({ type: 'ready' })
}

// A product that brings a page of its own (its markup, its styles and
// its modules, given as the plugin's assets in place of the kit's)
// joins the kit's editor with this where a page of the kit's calls
// `mount`. Nothing of the kit's page is built. What a person chose
// for every editor is put on the page as it is on any other (the
// theme and the density as `data-theme` and `data-density` on the
// root, and the kit's colours and sizes with them where the page
// links the kit's stylesheet), and the page talks with the plugin's
// own side: `tellSide` and `onSide`, as they are for any page.
// `opts.size` is the size the page was laid out for: given it, the
// editor is asked to scale the whole page to its window.
// `look` is the theme as a choice (`options()`, `now()`, `pick(name)`,
// `on(fn)`), for a page that offers it in a control of its own.
// `opts.hear` is given whatever else the kit says (its hello, its
// meters, settings moved outside the page) for a page that wants it;
// one whose side says all of that in the product's words leaves it out.
// `opts.pieces` is for a page that would have the kit's tools as well:
// it is called once, when the host has said hello, with the same `ui` a
// page of the kit's is built from, and puts what it wants of the kit's
// where it likes: `bar(presets(ui), tools(ui))`, a `value`, `levels(ui)`,
// any of them. The page links `kit.css` for those. What they open is laid
// over `opts.home`, which fills the window (`#app` where it is not said),
// and the drawer under `opts.under`, the page's own head.
export const attach = (opts = {}) => {
  makeHome(opts.home ?? null, opts.under ?? null)
  if (opts.pieces) join(opts, (ui) => opts.pieces(ui))
  else alone(opts)
  if (opts.size) fitWindow(opts.size)
  // The theme, for a page that offers it as a control of its own in
  // place of the kit's Settings: `on` is told when it changes, here or
  // in another editor, or when the themes there are do.
  const look = {
    options: themeOptions,
    now: themeNow,
    pick: pickTheme,
    on: (fn) => ['kit-theme', 'kit-choices'].forEach((name) =>
      window.addEventListener(name, fn))
  }
  return { tellSide, onSide, look }
}

// ---- how still the pitch is (kit_dsp::Stillness)

// The same sums as kit_dsp::Stillness, for a page that draws what a
// phrase would do at the settings before any sound plays. A test on
// each side holds them to the same numbers: change one and change the
// other. A reading less sure than STILL_SURE is no note, and the note
// a held pitch is measured against drifts over STILL_DRIFT_SECS.
export const STILL_SURE = 0.5
export const STILL_DRIFT_SECS = 0.4

// `next(hz, dt, sure)` with a reading in hertz (or null for no note)
// and the step in seconds gives the stillness after it, 0 to 1.
// Settle and Let go in milliseconds, Steady in cents, and what a rest
// does: 0 keeps it, 1 counts as held, 2 as moving.
export const stillness = ({ settle, letGo, steady, rests }) => {
  const settleSecs = Math.max(settle * 0.001, 0.001)
  const tau = Math.max(letGo * 0.001 / 3, 1e-4)
  let middle = null
  let heldSecs = 0
  let still = 0
  const next = (hz, dt, sure = 1) => {
    if (hz > 0 && sure >= STILL_SURE) {
      const cents = 1200 * Math.log2(hz / 440)
      if (middle !== null && Math.abs(cents - middle) <= steady) {
        middle += (cents - middle) * (1 - Math.exp(-dt / STILL_DRIFT_SECS))
        heldSecs += dt
      } else {
        middle = cents
        heldSecs = 0
      }
    } else if (rests === 1) {
      heldSecs += dt
    } else if (rests === 2) {
      middle = null
      heldSecs = 0
    } else {
      return still
    }
    const want = Math.min(heldSecs / settleSecs, 1)
    still = want >= still
      ? want
      : still + (want - still) * (1 - Math.exp(-dt / tau))
    return still
  }
  return { next, middle: () => middle }
}

// ---- the DOM

const SVG = 'http://www.w3.org/2000/svg'
const SVG_TAGS = ['svg', 'path', 'circle', 'line', 'g', 'rect']

// An element: h('div.name', { attrs }, ...children).
export const h = (tag, attrs = {}, ...children) => {
  const [name, ...classes] = tag.split('.')
  const el = SVG_TAGS.includes(name)
    ? document.createElementNS(SVG, name)
    : document.createElement(name)
  if (classes.length) el.setAttribute('class', classes.join(' '))
  Object.entries(attrs).forEach(([key, value]) => {
    if (key.startsWith('on')) el.addEventListener(key.slice(2), value)
    else if (value !== false && value != null) el.setAttribute(key, value)
  })
  el.append(...children.flat(Infinity).filter((c) => c != null && c !== false))
  return el
}

// What `el` holds from now on, in order. What was there already is not
// taken out on the way: a field that is, is no longer being typed in.
const refill = (el, ...kids) => {
  ;[...el.childNodes].filter((kid) => !kids.includes(kid))
    .forEach((kid) => kid.remove())
  kids.forEach((kid, i) => {
    if (el.childNodes[i] !== kid) el.insertBefore(kid, el.childNodes[i] ?? null)
  })
}

// The icon set: one 1.6 line on a 20 grid, round ends, no fills.
export const ICONS = {
  undo: 'M8 5 4.5 8.5 8 12M4.5 8.5H12a3.5 3.5 0 0 1 0 7H9.5',
  widen: 'M11.5 4.5h4v4M15.5 4.5l-4.5 4.500M8.5 15.5h-4v-4M4.5 15.5l4.500-4.500',
  narrow: 'M15.5 8.5h-4v-4M11.5 8.500l4-4M4.5 11.5h4v4M8.500 11.500l-4 4',
  redo: 'M12 5l3.5 3.5L12 12M15.5 8.5H8a3.5 3.5 0 0 0 0 7h2.5',
  roomy: 'M4.5 4.5h11v4.5h-11zM4.5 11h11v4.5h-11z',
  regular: 'M4.5 5.5h11M4.5 10h11M4.5 14.5h11',
  dense: 'M4.5 4.5h11M4.5 8.2h11M4.5 11.8h11M4.5 15.5h11',
  theme: 'M10 4a6 6 0 1 0 0 12a6 6 0 1 0 0-12M10 4v12',
  // Two sliders: settings. Not a sun, which would say brightness.
  settings: 'M4 6.5h6M14 6.5h2M12 4.7a1.8 1.8 0 1 0 0 3.6a1.8 1.8 0 1 0 ' +
    '0-3.6M4 13.5h2M10 13.5h6M8 11.7a1.8 1.8 0 1 0 0 3.6a1.8 1.8 0 1 0 0-3.6',
  // Rows, each with its mark: every instance there is.
  others: 'M4.5 5.5h.01M8 5.5h7.500M4.5 10h.01M8 10h7.500M4.5 14.5h.01M8 ' +
    '14.5h7.500',
  help: 'M7.4 7.6a2.7 2.7 0 1 1 3.9 2.4c-.8.5-1.3 1-1.3 2M10 14.6v.2',
  power: 'M10 3.5v6M6.2 5.8a5.5 5.5 0 1 0 7.6 0',
  grow: 'M4.5 8V4.5H8M12 4.5h3.5V8M15.5 12v3.5H12M8 15.5H4.5V12',
  shrink: 'M8 4.5V8H4.5M15.5 8H12V4.5M12 15.5V12h3.5M4.5 12H8v3.5',
  ears: 'M4.5 12v-2a5.5 5.5 0 0 1 11 0v2M4.5 11.5h1.6v4H5.3a.8.8 0 0 1-.8-.8Z' +
    'M15.5 11.5h-1.6v4h.8a.8.8 0 0 0 .8-.8Z',
  chevron: 'M6 8l4 4 4-4',
  pin: 'M7.500 4.500h5M8.500 4.500v4.500L6 11.500h8L11.500 9V4.500M10 11.500V16',
  star: 'M10 4.1l1.9 3.9 4.3.6-3.1 3 .7 4.3-3.8-2-3.8 2 .7-4.3-3.1-3 4.3-.6Z',
  home: 'M4.8 9 10 4.5l5.2 4.5v6.5H4.8z',
  prev: 'M12.5 5 7.5 10l5 5',
  next: 'M7.5 5l5 5-5 5',
  plus: 'M10 4.5v11M4.5 10h11',
  minus: 'M4.5 10h11',
  bin: 'M5 6.5h10M8 6.5V5h4v1.500M6.500 6.500l.6 9h5.800l.6-9',
  // A line that swings once: the phase of the equaliser.
  wave: 'M3 10h4c1.500 0 2-5 3-5s2 10 3 10 1.500-5 3-5h1',
  // Levels under a line, and one over it: a threshold found.
  find: 'M3.5 9h13M6.5 16v-4M10 16V4M13.5 16v-3',
  narrows: 'M3.5 15.5c5.500 0 4.500-11.500 6.500-11.500s1 11.500 6.500 11.500',
  // Levels, and a line that goes where they do.
  keeps: 'M3.5 11.5c2 0 2-2.500 3.500-2.500s1.500-4.500 3.500-4.500 1.500 3.500 6 3.500' +
    'M6.5 16v-2M10 16V9M13.500 16v-3.500',
  match: 'M5 8h10M5 12h10',
  // The two of Match, and a point: it is done, and stays.
  once: 'M5 6h10M5 10h10M10 14h.01',
  learn: 'M10 4.5a5.5 5.5 0 1 0 0 11a5.5 5.5 0 1 0 0-11M10 10l2.6-2.6',
  chosen: 'M5 10.5l3.2 3.2L15 7',
  blank: '',
  // Three dots: what else can be done to a row.
  more: 'M5 10h.01M10 10h.01M15 10h.01',
  tag: 'M4 4h5.5l6.5 6.5-5.5 5.5L4 9.5zM7.2 7.2h.01',
  tick: 'M4.5 10.5l3.5 3.5 7.5-8',
  none: '',
  close: 'M5.5 5.5l9 9M14.5 5.5l-9 9',
  type: 'M4 15.5h12M6 12l1-3.5 6-6 2.5 2.5-6 6z',
  reset: 'M5 10a5 5 0 1 0 1.6-3.7M5 3.5v3h3',
  full: 'M4.5 8v-3.5h3.5M12 4.5h3.5v3.5M15.5 12v3.5h-3.5M8 15.5h-3.5v-3.5',
  window: 'M8 4.5v3.5h-3.5M15.5 8h-3.5v-3.5M12 15.5v-3.5h3.5M4.5 12h3.5v3.5',
  copy: 'M7.5 7.5h8v8h-8zM4.5 12.5v-8h8',
  // Three keys of a piano with the black ones between them.
  keys: 'M4 5h12v10.500H4zM8 11v4.500M12 11v4.500M7 5h2v6H7zM11 5h2v6h-2z',
  paste: 'M6 4.5h8v11H6zM8 4.5v-1.5h4v1.5M8.5 9h3M8.5 12h3',
  // A knob: what is done to the whole of something.
  magnet: 'M4.5 4.5H8v5.4a2 2 0 0 0 4 0V4.5h3.5v5.4a5.5 5.5 0 0 1-11 0z' +
    'M4.5 7.4H8M12 7.4h3.5',
  dial: 'M10 4.2a5.8 5.8 0 1 0 0 11.6a5.8 5.8 0 1 0 0-11.6M10 4.2v4.6',
  split: 'M3.5 10H8l4.5-4.5h4M8 10l4.5 4.5h4',
  over: 'M3.5 10h13M7 7l3-3.5L13 7M7 13l3 3.5 3-3.5',
  // A square on its corner with the middle drawn through it: the
  // picture of left against right that the Stereo sheet opens on.
  stereo: 'M10 3.5 16.5 10 10 16.500 3.500 10ZM10 7v6',
  // Three bars of unlike height: the Mix set band by band.
  bands: 'M4.5 16V9.5M10 16V4M15.5 16v-4.5',
  lock: 'M5.5 9.5h9v6h-9zM7.5 9.5V7a2.5 2.5 0 0 1 5 0v2.5',
  // A level that rises, holds and falls: what is listened to, between
  // two pitches.
  follow: 'M3.5 14.5h2.500l2.500-8h3l2.500 8h2.500',
  // A dot with sound going out from it one way.
  send: 'M4.96 10a.9.9 0 1 0 1.8 0a.9.9 0 1 0-1.8 0M9.36 6.500a5 5 0 0 1 0 7' +
    'M12.560 4a8.500 8.500 0 0 1 0 12',
  alone: 'M9 6.5l1.2-1.2a3 3 0 0 1 4.3 4.3L13.3 11M11 ' +
    '13.5l-1.2 1.2a3 3 0 0 1-4.3-4.3L6.7 9M4 4l12 12',
  link: 'M8.5 11.5l3-3M9 6.5l1.2-1.2a3 3 0 0 1 4.3 4.3L13.3 11M11 ' +
    '13.5l-1.2 1.2a3 3 0 0 1-4.3-4.3L6.7 9'
}

// How far down each drawing is moved so that its middle is the
// middle of its box: a few were drawn a little high or low, and an
// icon that is off in its box is off in every button it is put in.
const ICON_DOWN = {
  power: 0.61, chosen: -0.35, type: 1, reset: 0.77, paste: 0.75, follow: -0.5
}

export const icon = (name) => h('svg.kit-icon', {
  viewBox: '0 0 20 20', 'aria-hidden': 'true'
}, h('path', {
  d: ICONS[name],
  ...(ICON_DOWN[name] ? { transform: `translate(0 ${ICON_DOWN[name]})` } : {})
}))

// The page's own hint for a control: what it is and what it does.
// The one tooltip: the house's own, never the browser's. A short name
// after a moment over a tool; with help on, sooner and with more.
let tip = null
let tipTimer = null

const hideTip = () => {
  clearTimeout(tipTimer)
  tip?.remove()
  tip = null
}

const showTip = (anchor, said) => {
  hideTip()
  const app = homeEl()
  if (!app || !anchor.isConnected) return
  tip = h('div.kit-tip', { role: 'tooltip' },
    said.title ? h('b', {}, said.title) : null,
    said.text ? h('span', {}, said.text) : null)
  app.append(tip)
  const zoom = Number(app.style.zoom) || 1
  const frame = app.getBoundingClientRect()
  const box = anchor.getBoundingClientRect()
  const centre = ((box.left + box.right) / 2 - frame.left) / zoom
  const below = (box.bottom - frame.top) / zoom + 8
  const above = (box.top - frame.top) / zoom - tip.offsetHeight - 8
  const left = clamp(centre - tip.offsetWidth / 2, 8,
    app.clientWidth - tip.offsetWidth - 8)
  const fits = below + tip.offsetHeight < app.clientHeight - 8
  tip.style.left = `${left}px`
  tip.style.top = `${fits ? below : Math.max(8, above)}px`
}

// Gives `el` a tooltip: `say(help)` is `{ title, text }`, or nothing
// for none; `help` is whether help is on. A press puts it away.
const tips = new WeakMap()
const tipOpens = new WeakMap()
// The nearest thing round `el` that has a tooltip.
const tipRound = (el) => {
  for (let at = el.parentElement; at; at = at.parentElement) {
    if (tips.has(at)) return at
  }
  return null
}
export const tipped = (el, say) => {
  tips.set(el, say)
  const open = () => {
    const help = document.documentElement.dataset.help === 'true'
    clearTimeout(tipTimer)
    tipTimer = setTimeout(() => {
      const said = say(help)
      if (said) showTip(el, said)
    }, help ? 120 : 450)
  }
  tipOpens.set(el, open)
  el.addEventListener('pointerenter', open)
  el.addEventListener('focusin', () => {
    if (el.matches(':focus-visible')) open()
  })
  ;['pointerleave', 'pointerdown', 'focusout'].forEach((name) =>
    el.addEventListener(name, hideTip))
  // Off one thing and still on the one it stands in, which the pointer
  // never left and so does not enter again.
  el.addEventListener('pointerleave', ({ relatedTarget }) => {
    const round = tipRound(el)
    if (round?.contains(relatedTarget)) tipOpens.get(round)()
  })
  return el
}

// What help says of `el`, or of the nearest thing round it that it says
// anything of: its words, or nothing. A check reads it, so that no
// button goes without (`unhelped` in scripts/shots.js).
export const tipFor = (el) => {
  for (let at = el; at; at = at.parentElement) {
    const said = tips.get(at)?.(true)
    if (said?.text) return said.text
  }
  return ''
}

// Where the pointer was last moved to or pressed.
let lastAt = null
;['pointermove', 'pointerdown'].forEach((name) =>
  globalThis.window?.addEventListener(name, ({ clientX, clientY }) => {
    lastAt = [clientX, clientY]
  }, true))

// `run` once the pointer is brought onto `el`. A list that closes leaves the
// pointer over whatever was behind it, which nobody pointed at: that waits
// until the pointer moves, so what was chosen is not talked over.
const pointedAt = (el, run) => el.addEventListener('pointerenter', (event) => {
  const still = lastAt?.[0] === event.clientX && lastAt[1] === event.clientY
  if (!still) return run()
  el.addEventListener('pointermove', run, { once: true })
})

// The foot of the sheet says what a control is while the pointer is
// over it or the keyboard is on it, and stops only when neither is.
// `about` is what it says of one that is a part of its setting.
// With help on, a card beside the control says the rest.
const hinted = (el, ui, handle, card = true, about = handle.row.about) => {
  if (!ui) return el
  let over = false
  let focused = false
  const tell = () => (over || focused
    ? ui.hint(handle.row.title,
      typeof about === 'function' ? about() : about, handle.row)
    : ui.hint())
  pointedAt(el, () => { over = true; tell() })
  el.addEventListener('pointerleave', () => { over = false; tell() })
  el.addEventListener('focusin', () => { focused = true; tell() })
  el.addEventListener('focusout', () => { focused = false; tell() })
  // A tool has its own tip already.
  if (!card) return el
  return tipped(el, (help) => (help
    ? {
        title: handle.row.title,
        text: `${stopped(handle.row.about)}${helpFor(handle.row)}`
      }
    : null))
}

// A sentence with its full stop, for when another follows it.
const stopped = (text) =>
  (text && !/[.!?]$/.test(text) ? `${text}.` : text || '')

// Shrinks `el`'s text until it fits its box, down to `least` pixels;
// past that the box cuts it short. The box never grows: nothing else
// on the page moves because of what a line of text says.
const fitText = (el, most = 13, least = 10.5) => {
  let size = most
  el.style.fontSize = `${size}px`
  while (size > least && el.scrollHeight > el.clientHeight + 1) {
    size -= 0.5
    el.style.fontSize = `${size}px`
  }
}

// Types over the value `out` shows. Enter keeps what was typed if the
// setting can hold it; Escape, or anything it cannot hold, leaves it as
// it was. `show` puts the value back in words.
const typeOver = (out, handle, show) => overwrite(out, {
  label: handle.row.title,
  text: () => handle.text,
  keep: (said) => {
    const norm = parseValue(handle.row, said, handle.value)
    if (norm !== null) handle.set(norm)
  },
  show
})

const overwrite = (out, { label, text, keep, show }) => (start) => {
  if (out.dataset.editing) return
  out.dataset.editing = 'true'
  const had = document.activeElement === out
  const input = h('input.kit-entry', {
    type: 'text', value: start ?? text(), 'aria-label': label
  })
  const done = (kept) => {
    if (!out.dataset.editing) return
    delete out.dataset.editing
    if (kept) keep(input.value)
    show()
    // The keyboard goes back to the words, where it was on them.
    if (had && out.isConnected) out.focus()
  }
  input.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') done(true)
    if (event.key === 'Escape') done(false)
    event.stopPropagation()
  })
  input.addEventListener('pointerdown', (event) => event.stopPropagation())
  input.addEventListener('blur', () => done(true))
  out.replaceChildren(input)
  if (start == null) return input.select()
  // What was typed stays, and what is typed next goes after it.
  input.focus()
  input.setSelectionRange(start.length, start.length)
}

const widthOf = (el) => el?.getBoundingClientRect().width ?? 0

// Has `words` in `el` drawn smaller until they are no wider than
// `room()`, and says whether they came to be.
const fitWords = (el, words, room) => {
  el.style.setProperty('--fit', 1)
  let size = textFit(widthOf(words), room())
  el.style.setProperty('--fit', size.toFixed(3))
  // A typeface rounds its widths at each size, so what it comes to is
  // read back and a little more taken off while it is still too wide.
  while (size > LEAST_FIT && widthOf(words) > room()) {
    size = Math.max(LEAST_FIT, size - 0.01)
    el.style.setProperty('--fit', size.toFixed(3))
  }
  return widthOf(words) <= room()
}

// Runs `fit` when the room there is may have changed.
const refits = (fit) => {
  ;['resize', 'kit-density', 'kit-panel'].forEach((name) =>
    window.addEventListener(name, () => requestAnimationFrame(fit)))
  requestAnimationFrame(fit)
  // What stood in for the typeface until it came was another width.
  document.fonts?.ready.then(fit)
  document.fonts?.addEventListener?.('loadingdone', fit)
}

// A value as its number drawn large and its unit small, which can be
// typed over: double-click it, or press Enter on its control.
const valueText = (handle) => {
  const out = h('output.kit-value')
  // A number too wide for its column is drawn smaller, not let run
  // into the next one.
  const fit = () => {
    const number = out.querySelector('.kit-number')
    if (!out.isConnected || !number) return
    // Only the number is scaled: its unit keeps its size and its room.
    const room = widthOf(out) - widthOf(out.querySelector('.kit-unit')) - 1
    fitWords(out, number, () => room)
  }
  const show = () => {
    if (out.dataset.editing) return
    const [number, unit] = parts(handle.text)
    out.replaceChildren(
      h('span.kit-number', {}, number),
      unit ? h('span.kit-unit', {}, ` ${unit}`) : ''
    )
    fit()
  }
  refits(fit)
  const edit = typeOver(out, handle, show)
  out.addEventListener('dblclick', (event) => {
    event.stopPropagation()
    edit()
  })
  handle.on(show)
  show()
  return Object.assign(out, { edit })
}

// Has `el` say of itself what is done to its setting from elsewhere:
// linked, locked, bound to a controller or waiting for one.
const marked = (el, handle, ui, tag) => {
  const { session, store } = ui
  const show = () => {
    const { learn, links } = store.get()
    const locked = session.isLocked(handle.index)
    const alone = isAlone(ui, handle)
    const said = tagFor(handle.row.id, learn, locked, alone)
    el.toggleAttribute('data-linked',
      linkedTo(links, [handle.row]).length > 0)
    const flag = (name, on) => {
      if (on) el.dataset[name] = 'true'
      else delete el.dataset[name]
    }
    flag('locked', locked)
    flag('alone', alone)
    flag('learning', learn?.waiting === handle.row.id)
    if (tag) tag.textContent = said
    else if (said) el.setAttribute('aria-description', said.trim())
    else el.removeAttribute('aria-description')
  }
  session.on(show)
  store.on((state, prev) => {
    if (state.learn !== prev.learn || state.links !== prev.links) show()
  })
  // A handle can go over to another setting, as an equaliser's does
  // when another band is chosen.
  let id = handle.row.id
  handle.on(() => {
    if (handle.row.id === id) return
    id = handle.row.id
    show()
  })
  show()
}

// Has a button of no setting's say what it does while help is on, as a
// setting does. `about` is the words, or what gives them.
export const helped = (el, title, about) => tipped(el, (help) => (help
  ? { title, text: typeof about === 'function' ? about() : about }
  : null))

// The menu every setting has, whatever shows it, and its marks beside
// its name. `type` types a value where the control shows one, and
// `which` says whose menu a press opens where a control holds two, and
// how that one is typed.
const settled = (el, handle, ui, { type, which } = {}) => {
  el.addEventListener('contextmenu', (event) => {
    // One inside another has opened its own.
    if (event.defaultPrevented) return
    event.preventDefault()
    const [whose, typed] = which?.(event) ?? [handle, type]
    settingMenu(whose, typed, ui, [event.clientX, event.clientY])
  })
  if (!ui || handle.own) return
  const tag = h('span.kit-tag')
  ;(el.querySelector('.kit-title, .kit-row-name') ?? el).append(tag)
  marked(el, handle, ui, tag)
}

// A control's shell: its key, for the page and its tests to find it by.
const shell = (handle, kind, opts, ...children) => {
  const el = h(`div.kit-control.kit-${kind}`, {
    'data-key': handle.row.key, 'data-id': handle.row.id
  }, children)
  // Among values a control may take the room of more than one.
  if (opts.span) el.style.gridColumn = `span ${opts.span}`
  const { ui } = opts
  settled(el, handle, ui, opts)
  return hinted(el, ui, handle, true, opts.about)
}

// Whether a move is to be a fine one: Shift, or always by preference.
export const isFine = (event) => event.shiftKey || prefs.fine === 'Always'

// Which way a notch of the wheel goes, 1 for more and 0 for neither. A
// browser turns the wheel on its side while Shift is held.
const notchOf = (event) => -Math.sign(event.deltaY || event.deltaX)

// Which way each arrow key goes.
const ARROWS = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1 }

// What the keys do to the setting `el` stands for: the arrows by a
// step, Delete for the default (`rest`), Enter or a digit to type
// (`type`), and copy and paste.
const keyed = (
  el, handle, type, rest = () => handle.set(handle.row.default)
) => {
  el.addEventListener('keydown', (event) => {
    // What is typed over it is its own business.
    if (event.target !== el) return
    const mod = event.ctrlKey || event.metaKey
    const key = event.key.toLowerCase()
    if (mod && key === 'c') copyValue(handle)
    if (mod && key === 'v') pasteValue(handle)
    if (type && event.key === 'Enter') type()
    // A digit, a sign or a point starts a value, with no click first.
    if (type && !mod && /^[\d.+-]$/.test(event.key)) {
      event.preventDefault()
      type(event.key)
    }
    // Delete is the default, as it is in the hosts people know.
    if (event.key === 'Delete' || event.key === 'Backspace') rest()
    const by = ARROWS[event.key]
    if (!by) return
    event.preventDefault()
    handle.press(nudged(handle.row, handle.value, by, isFine(event)))
  })
}

// Dragging along it, the wheel, the arrow keys and double-click for
// the default, on the element that stands for a setting's value.
// `mark` is the control that wears the purple while it is held.
const adjustable = (el, handle, mark, ui, { upright = false, type } = {}) => {
  const along = (event) => (upright ? -event.clientY : event.clientX)
  let from = null
  // Whether Alt was down as this drag began, on a linked setting: it
  // moves without the others for as long as it is held.
  let alone = false
  const hold = (on) => {
    if (on) mark.dataset.held = 'true'
    else delete mark.dataset.held
    ui?.touch(on ? handle.row.key : null)
  }
  el.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    from = dragFrom(handle.value, along(event))
    el.setPointerCapture(event.pointerId)
    hold(true)
    alone = Boolean(event.altKey && ui && !handle.own &&
      canGoAlone(ui.store.get().links, handle.row) && !isAlone(ui, handle))
    if (alone) goAlone(handle, true)
    handle.begin()
  })
  el.addEventListener('pointermove', (event) => {
    if (!from) return
    const box = el.getBoundingClientRect()
    const span = upright ? box.height : box.width
    const fine = isFine(event)
    handle.move(from(handle.row, along(event), fine, span))
  })
  const stop = () => {
    if (!from) return
    from = null
    hold(false)
    handle.end()
    if (alone) goAlone(handle, false)
    alone = false
  }
  el.addEventListener('pointerup', stop)
  el.addEventListener('pointercancel', stop)
  el.addEventListener('dblclick', () => handle.set(handle.row.default))
  el.addEventListener('wheel', (event) => {
    event.preventDefault()
    const by = notchOf(event)
    if (by && !from) {
      handle.turn(nudged(handle.row, handle.value, by, isFine(event)))
    }
  }, { passive: false })
  keyed(el, handle, type)
  return el
}

// The house control: the number is the control. Its name above, the
// value large, and under it a line that shows where the value sits in
// its range. Drag the number or the line. A grip shows on the line
// under the pointer; the ends of the range and a mark at the default
// show only while it is held, when all of it turns purple. A setting
// that rests somewhere inside its range (`opts.bipolar`), like a trim
// or a pan, fills from its default, and keeps the mark there in view.
export const value = (handle, opts = {}) => {
  const rest = opts.bipolar ? handle.row.default : 0
  const out = valueText(handle)
  const line = h('div.kit-line', {},
    h('i.kit-line-fill'),
    h('i.kit-line-default', { style: `--default: ${handle.row.default}` }),
    h('i.kit-line-grip'))
  const scrub = h('div.kit-scrub', {
    tabindex: 0, role: 'slider', 'aria-label': handle.row.title
  }, out, line)
  const range = h('div.kit-range', { 'aria-hidden': 'true' },
    h('span', {}, describe(handle.row, 0)),
    h('span', {}, describe(handle.row, 1)))
  const kind = opts.bipolar ? 'setting.kit-bipolar' : 'setting'
  const el = shell(handle, kind, { ...opts, type: out.edit },
    h('span.kit-title', {}, opts.title ?? handle.row.short), scrub, range)
  const show = () => {
    line.style.setProperty('--from', Math.min(rest, handle.value))
    line.style.setProperty('--to', Math.max(rest, handle.value))
    line.style.setProperty('--at', handle.value)
    scrub.setAttribute('aria-valuetext', handle.text)
  }
  handle.on(show)
  show()
  adjustable(scrub, handle, el, opts.ui, { type: out.edit })
  // The Mix of a plugin that can set it by band has the way in.
  if (handle.row.key === 'mix' && hasBands(opts.ui)) byBand(opts.ui, el)
  return el
}

// A list as pills side by side: the chosen one is filled in.
export const choice = (handle, opts = {}) => {
  const { choices } = handle.row
  const last = Math.max(1, choices.length - 1)
  const buttons = choices.map((name, i) => h('button.kit-option', {
    type: 'button',
    onclick: () => handle.set(i / last)
  }, name))
  const show = () => {
    const at = Math.round(handle.value * last)
    buttons.forEach((b, i) => b.setAttribute('aria-pressed', i === at))
  }
  handle.on(show)
  show()
  // Pills say what they are; where they do not say what they are a
  // choice of, `opts.title` is written over them.
  const title = opts.title ? [h('span.kit-title', {}, opts.title)] : []
  return shell(handle, 'choice', opts, ...title, h('div.kit-options', {
    role: 'group', 'aria-label': handle.row.title
  }, buttons))
}

// A switch as one pill beside the others in a foot, pressed while it
// is on: for one that belongs with a row of choices, where the large
// switch would outweigh them.
export const flag = (handle, opts = {}) => {
  const button = h('button.kit-option', {
    type: 'button',
    onclick: () => handle.set(handle.value > 0.5 ? 0 : 1)
  }, opts.title ?? handle.row.title)
  const show = () => button.setAttribute('aria-pressed', handle.value > 0.5)
  handle.on(show)
  show()
  return shell(handle, 'flag', opts, button)
}

// A list as one pill beside a foot's switches, for more choices than there
// is room for there: it says the one it is at and opens the rest. It is
// lit at any but the first, which is none of them and has `opts.title` for
// its name. `opts.offers` says which there are to choose just now, and
// `opts.about` what help says of the one it is at.
export const listPill = (handle, opts = {}) => {
  const { choices } = handle.row
  const last = Math.max(1, choices.length - 1)
  const offered = (i) => opts.offers?.(i) ?? true
  const at = () => {
    const is = Math.round(handle.value * last)
    return offered(is) ? is : 0
  }
  const said = h('span')
  const button = h('button.kit-option.kit-list-pill', {
    type: 'button',
    'aria-haspopup': 'menu',
    onclick: () => {
      const box = button.getBoundingClientRect()
      const items = choices.map((name, i) => offered(i) && [
        name, i === at() ? 'chosen' : 'blank', '', () => {
          handle.set(i / last)
          // Back on it, so what help says is of the one it is at now.
          button.focus()
        }
      ])
      const list = popup(items, [box.left, box.bottom + 6])
      const now = items.filter(Boolean).findIndex(([, is]) => is === 'chosen')
      list.querySelectorAll('button')[now].focus()
    }
  }, said, icon('chevron'))
  const el = shell(handle, 'flag', {
    ...opts, about: () => opts.about?.(at()) ?? handle.row.about
  }, button)
  const show = () => {
    said.textContent = at() ? choices[at()] : opts.title
    button.setAttribute('aria-label', `${handle.row.title}: ${choices[at()]}`)
    button.dataset.lit = String(at() > 0)
  }
  handle.on(show)
  show()
  return Object.assign(el, { show })
}

// A choice that is a number with its unit, shown as a value's are, for
// a menu's `says`.
const withUnit = (text) => {
  const [number, unit] = parts(text)
  return [number, h('span.kit-unit', {}, ` ${unit}`)]
}

const AMONG_NUMBERS = '.kit-values:has(> .kit-setting) > .kit-menu > *'
// Between a list's words and its mark, as the stylesheet has it.
const LIST_GAP = 10

// A list as a menu, its choice written as large as a number: for more
// choices than fit side by side.
export const menu = (handle, opts = {}) => {
  const { choices } = handle.row
  const last = Math.max(1, choices.length - 1)
  const at = () => Math.round(handle.value * last)
  const said = h('span.kit-chosen')
  const open = () => {
    const box = button.getBoundingClientRect()
    const list = popup(choices.map((name, i) => [
      name, i === at() ? 'chosen' : 'blank', '', () => handle.set(i / last)
    ]), [box.left, box.bottom + 6])
    list.querySelectorAll('button')[at()].focus()
  }
  const button = h('button.kit-chooser', {
    type: 'button',
    'aria-haspopup': 'menu',
    'aria-label': handle.row.title,
    onclick: open
  }, said, icon('chevron'))
  // The arrows step through the list without opening it.
  button.addEventListener('keydown', (event) => {
    const by = { ArrowUp: -1, ArrowLeft: -1, ArrowDown: 1, ArrowRight: 1 }
    if (!by[event.key]) return
    event.preventDefault()
    handle.press(clamp(at() + by[event.key], 0, last) / last)
  })
  // `opts.says` turns a choice into what is shown for it, where its
  // name alone would not do: a number with its unit, say.
  // Among numbers it stays on one line, its foot level with theirs,
  // drawn smaller for that where it must be. What would be too small to
  // read goes on two.
  const fit = () => {
    if (!button.isConnected || !button.matches(AMONG_NUMBERS)) return
    button.dataset.oneLine = 'true'
    const mark = button.querySelector('.kit-icon')
    const fits = fitWords(button, said, () =>
      button.clientWidth - widthOf(mark) - LIST_GAP)
    if (fits) return
    delete button.dataset.oneLine
    button.style.setProperty('--fit', 1)
  }
  const show = () => {
    said.replaceChildren(
      ...(opts.says?.(choices[at()]) ?? [choices[at()]]))
    fit()
  }
  refits(fit)
  handle.on(show)
  show()
  return shell(handle, 'menu', opts,
    h('span.kit-title', {}, opts.title ?? handle.row.short), button)
}

// The ways an effect makes its sides, as one choice of the two settings
// that say (`kit::sides_by`, `kit::sides_further`): the further one goes on
// where the first, which could not grow, ends. What it keeps room for is
// not offered. It is for a `menu`; `sidesMoves` is where a choice puts each
// of the two.
const SIDES_MADE = ['Turn', 'Room']
export const sidesChosen = (own, by, further) =>
  further > 0 && further <= SIDES_MADE.length ? own - 1 + further : by
export const sidesMoves = (own, chosen, by) => chosen < own
  ? { by: chosen, further: 0 }
  : { by, further: chosen - own + 1 }

export const sidesBy = (ui) => {
  const { sides_by: by, sides_further: further } = ui.p
  const own = by.row.choices.length
  const choices = [...by.row.choices, ...SIDES_MADE]
  const last = choices.length - 1
  const put = (norm) => {
    const to = sidesMoves(own, Math.round(norm * last), by.plain)
    moveAll([
      [by, to.by / (own - 1)],
      [further, to.further / (further.row.choices.length - 1)]
    ])
  }
  const at = () => sidesChosen(own, by.plain, further.plain)
  return Object.create(by, {
    row: {
      get: () => ({
        ...by.row,
        choices,
        about: `${by.row.about}; a quarter turn, as wide at every pitch ` +
          'and with no time in it; or the walls of a small room'
      })
    },
    value: { get: () => at() / last },
    plain: { get: at },
    text: { get: () => choices[at()] },
    set: { value: put },
    press: { value: put },
    on: { value: (fn) => [by.on(fn), further.on(fn)] }
  })
}

// The Spread beside that menu: a quarter turn has no time in it, so by one
// the number is dimmed. It can be set all the same.
export const sidesSpread = (ui, el) => {
  const { sides_further: further } = ui.p
  const show = () => {
    el.dataset.off = String(further.plain === 1 + SIDES_MADE.indexOf('Turn'))
  }
  further.on(show)
  show()
  return el
}

// On or off: a switch, and beside it what it is and which it is.
export const toggle = (handle, opts = {}) => {
  const said = h('span.kit-switch-said')
  const button = h('button.kit-switch', {
    type: 'button',
    role: 'switch',
    'aria-label': handle.row.title,
    onclick: () => handle.set(handle.value > 0.5 ? 0 : 1)
  }, h('i.kit-switch-thumb'))
  const show = () => {
    const on = handle.value > 0.5
    button.setAttribute('aria-checked', on)
    said.textContent = `${opts.title ?? handle.row.short} ${on ? 'on' : 'off'}`
  }
  handle.on(show)
  show()
  return shell(handle, 'toggle', opts, button, said)
}

// A level: the number is the meter, and under it six segments with
// space between, breaking at -24, -12, -6, -3 and 0 dB. Ink, green,
// yellow, orange, red, and a last one that is the clip lamp: it stays
// lit until clicked, or put out by a key. The number takes its
// segment's colour from yellow up, and keeps it for as long as a peak
// is held; over full scale it says how far over. The level of what goes
// out, and that of what comes in, also say how many samples have clipped,
// beside the name, and the press that puts the lamp out puts the count
// back with it. In the bars of those two a mark stands where the average
// over a third of a second is, so how far the peaks stand over it is seen.
const samplesSaid = (count) =>
  (count ? `, ${count} ${count === 1 ? 'sample' : 'samples'}` : '')
export const meter = (handle, opts = {}) => {
  const title = handle.row.title
  // The number is the meter to a screen reader. The lamp is a button,
  // which could not be reached inside one.
  const out = h('output.kit-value', {
    role: 'meter', 'aria-label': title, 'aria-valuemin': 0, 'aria-valuemax': 1
  })
  const segments = ZONES.map(({ name }) => (name === 'lamp'
    ? h('button.kit-segment.kit-zone-lamp', { type: 'button' })
    : h(`i.kit-segment.kit-zone-${name}`)))
  const counted = handle.clipped === null ? '' : h('span.kit-clipped')
  const lamp = segments.at(-1)
  helped(lamp, 'Clipped', () =>
    'Lit once this has gone over the top, and it stays lit until you ' +
    'press it.' + (handle.clippedShut
      ? ` Before this window opened${samplesSaid(handle.clippedShut)} ` +
        'had clipped.'
      : ''))
  lamp.addEventListener('keydown', (event) => {
    if (event.key !== 'Enter' && event.key !== ' ') return
    event.preventDefault()
    event.stopPropagation()
    if (!event.repeat) lamp.click()
  })
  const el = h('div.kit-control.kit-meter', {
    'data-key': handle.row.key,
    'data-meter': handle.row.meter,
    onclick: () => {
      delete el.dataset.clipped
      hold = { level: 0, at: 0 }
      if (handle.clipped) handle.putBack()
      show(false)
    }
  },
  h('span.kit-title', {}, opts.title ?? handle.row.short),
  counted,
  out,
  handle.mean === undefined
    ? h('div.kit-segments', {}, segments)
    : helped(h('div.kit-segments', {}, segments), title, () =>
      'The bar is the peak, and the number the highest of it lately.' +
      (handle.mean === null
        ? ''
        : ' The mark in the bar is the average over a third of a second: ' +
          'the further the bar runs past it, the more it moves.')))
  let hold = { level: 0, at: 0 }
  let said = handle.text
  let named = handle.named !== null
  let release = null
  // The bar rises at once and falls at a steady pace, so a level that
  // jumps about every reading can still be read.
  let shown = 0
  let last = 0
  let falling = null
  const bar = () => {
    zoneFills(shown).forEach((fill, i) => {
      segments[i].style.setProperty('--fill', String(Number(fill.toFixed(3))))
    })
    const [on, by] = zoneAt(handle.mean) ?? []
    segments.forEach((segment, i) => {
      segment.toggleAttribute('data-mean', i === on)
      if (i === on) segment.style.setProperty('--mean', by.toFixed(3))
    })
  }
  const fall = (now) => {
    falling = null
    const seconds = last ? (now - last) / 1000 : 0
    last = now
    shown = fallen(shown, handle.value, seconds, fallFor(prefs.fall))
    bar()
    if (shown > handle.value + 1e-4) falling = requestAnimationFrame(fall)
    else last = 0
  }
  const show = (wait = true) => {
    const ms = holdFor(prefs.hold)
    const before = hold
    hold = held(hold, handle.peak, performance.now(), ms)
    // The number is the peak that is held, in the host's own words
    // for it, not whatever the last reading happened to be.
    // Words the plugin has it say are said as they are, at once.
    if (hold !== before || handle.named !== null || named) said = handle.text
    named = handle.named !== null
    shown = Math.max(shown, handle.value)
    bar()
    if (shown > handle.value + 1e-4 && !falling) {
      falling = requestAnimationFrame(fall)
    }
    const [number, unit] = parts(said)
    out.replaceChildren(
      h('span.kit-number', {}, number),
      unit ? h('span.kit-unit', {}, ` ${unit}`) : ''
    )
    el.dataset.zone = zoneOf(hold.level)
    // The lamp and the count are one thing told twice: a clip that no
    // reading of the level had in it lights the lamp all the same.
    const count = handle.clipped ?? 0
    if (clips(handle.peak) || count) el.dataset.clipped = 'true'
    if (counted) counted.textContent = clippedSays(count)
    out.setAttribute('aria-valuenow', clamp(hold.level))
    out.setAttribute('aria-valuetext', said)
    lamp.setAttribute('aria-label', el.dataset.clipped
      ? `${title} clipped${samplesSaid(count)}. Put the lamp out`
      : `${title} has not clipped`)
    clearTimeout(release)
    // Let go of the held peak even if no new reading comes.
    if (wait && ms && ms < Infinity) {
      release = setTimeout(() => show(false), ms + 20)
    }
  }
  handle.on(() => show())
  show(false)
  return el
}

// The control a setting gets when the page does not say: a switch for
// Off and On, pills for a few choices, a menu for many, else a value.
export const control = (handle, opts = {}) => {
  const row = handle.row
  if (row.kind !== 'list') return value(handle, opts)
  const off = row.choices.length === 2 && row.choices[0] === 'Off'
  if (off) return toggle(handle, opts)
  return row.choices.length <= 4 ? choice(handle, opts) : menu(handle, opts)
}

// ---- the page's furniture: a dark glass that holds the picture, and
// a sheet of settings that lies over its lower edge

export const glass = (...children) => h('section.kit-glass', {}, children)

// What stands on the glass under the header: readouts and the picture.
export const stage = (...children) => h('div.kit-stage', {}, children)

// Levels side by side, at the foot of the glass.
export const readouts = (...children) => h('div.kit-readouts', {}, children)

export const sheet = (...children) => h('section.kit-sheet', {}, children)

// The settings on a sheet, four across.
export const values = (...children) => h('div.kit-values', {}, children)

// The colours of the glass, read from the page so a drawing follows
// the tokens.
const inkOf = (el) => {
  const style = getComputedStyle(el)
  const token = (name) => style.getPropertyValue(name).trim()
  return {
    ink: token('--g-ink'),
    soft: token('--g-soft'),
    line: token('--g-line'),
    accent: token('--g-touch'),
    hot: token('--alert')
  }
}

// The picture: where a plugin draws what it is doing to the sound.
// `draw(pen)` is called whenever a setting or a meter moves or is
// taken hold of; `pen` has the canvas's 2D context as `ctx`, its size
// in CSS pixels as `width` and `height`, the glass's colours as `ink`,
// `soft`, `line`, `accent` and `hot`, and `touched`, the key of the
// setting being dragged now or null: purple is for that alone.
// `pen.trail(meter)` is that meter's last few seconds, oldest first.
// `picture(ui, draw, { live: true, seconds })` is drawn every frame
// instead of when something changes: its pen also has `now`, the
// clock in seconds, and `heard(meter)`, that meter's readings over
// the last `seconds` (6 unless said, or `'chosen'` for as long as a
// person has pictures of the past be) as { at, value }, for `sweep`:
// each at the moment it was read, which is not when the page came to
// hear of it, and null where the sound had stopped.
// `pen.signal` is the sound itself while audio runs, or null: `{ rate,
// input, output }`, the latest samples each way. `steady` finds where
// to start drawing one so it stands still, and `spectrum` turns one
// into bands.
// `opts.drag` makes the picture itself the control: `{ x, y }` are
// settings moved by dragging across and up, as one gesture.
// The element's own `refresh()` has it drawn again, for a picture of
// something the kit does not know has changed.
export const picture = (ui, draw, opts = {}) => {
  const canvas = h('canvas')
  const el = h('div.kit-picture', {
    role: 'img', 'aria-label': opts.label ?? `What ${ui.name} is doing`
  }, canvas)
  let queued = false
  const paint = () => {
    queued = false
    const width = canvas.clientWidth
    const height = canvas.clientHeight
    if (!width || !height) return
    const app = homeEl()
    const zoom = Number(app?.style.zoom) || 1
    const density = (window.devicePixelRatio || 1) * zoom
    canvas.width = Math.round(width * density)
    canvas.height = Math.round(height * density)
    const ctx = canvas.getContext('2d')
    ctx.setTransform(density, 0, 0, density, 0, 0)
    ctx.clearRect(0, 0, width, height)
    draw({
      ctx,
      width,
      height,
      touched: ui.touched(),
      trail: ui.trail,
      signal: ui.store.get().signal,
      ...live(),
      ...inkOf(el)
    })
  }
  // A live picture is drawn every frame against the clock, for what
  // moves whether or not anything is said: a line of what was heard,
  // which the page has kept since it opened (`readings`).
  const seconds = () => {
    if (opts.seconds !== 'chosen') return opts.seconds ?? 6
    if (ui.past.now() !== ALL_PAST) return Number.parseFloat(ui.past.now())
    // All there is, from the first of them: closer together as it goes.
    return Math.max(1, pageClock() - (ui.readings()[0]?.at ?? pageClock()))
  }
  const live = () => {
    if (!opts.live) return {}
    const now = pageClock()
    const heard = heardTo(ui.readings(), now, seconds())
    return {
      now,
      seconds: seconds(),
      heard: (meter) => heard.map(({ at, value }) =>
        ({ at, value: value && (value[meter.index] ?? 0) }))
    }
  }
  // Off the page it asks for no more frames, and goes on when it is
  // back: its box is told of then.
  let running = false
  const run = () => {
    running = el.isConnected
    if (!running) return
    if (canvas.clientWidth) paint()
    requestAnimationFrame(run)
  }
  const ask = () => {
    if (queued) return
    queued = true
    requestAnimationFrame(paint)
  }
  ui.store.on(ask)
  // And when the plugin's own side says something, which may be what
  // the picture is of, with no meter moving beside it.
  onSide(ask)
  if (opts.drag) draggable(el, ui, opts.drag)
  // A choice made in another editor may be of what is drawn.
  ;['resize', 'kit-theme', 'kit-touch', 'kit-density', 'kit-choices']
    .forEach((name) => window.addEventListener(name, ask))
  // Its box can change with the window unchanged: what sits beside it
  // may size itself once it is laid out, as the knob of two rings
  // does. Drawn again at the new size, it is never shown stretched.
  new ResizeObserver(() => {
    if (opts.live && !running && el.isConnected) run()
    else ask()
  }).observe(el)
  requestAnimationFrame(opts.live ? run : paint)
  // For a picture of something neither a setting nor a meter nor the
  // side's words: the product says when that has changed.
  el.refresh = ask
  return el
}

// The picture as the control: across moves `x`, up moves `y`, from
// where each was when it was taken hold of. A double-click puts both
// back to their defaults.
const draggable = (el, ui, { x, y }) => {
  const moved = [x, y].filter(Boolean)
  let from = null
  const hold = (on) => {
    if (on) el.dataset.held = 'true'
    else delete el.dataset.held
    ui?.touch(on ? (y ?? x).row.key : null)
  }
  el.dataset.drag = 'true'
  el.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    from = {
      x: x && dragFrom(x.value, event.clientX),
      y: y && dragFrom(y.value, -event.clientY)
    }
    el.setPointerCapture(event.pointerId)
    moved.forEach((handle) => handle.begin())
    hold(true)
  })
  el.addEventListener('pointermove', (event) => {
    if (!from) return
    const box = el.getBoundingClientRect()
    const fine = isFine(event)
    x?.move(from.x(x.row, event.clientX, fine, box.width))
    y?.move(from.y(y.row, -event.clientY, fine, box.height))
  })
  const stop = () => {
    if (!from) return
    from = null
    moved.forEach((handle) => handle.end())
    hold(false)
  }
  el.addEventListener('pointerup', stop)
  el.addEventListener('pointercancel', stop)
  el.addEventListener('dblclick', () => defaultAll(moved))
}

// A tool in the header: an icon in a round target, named for a reader.
// `more` is what help adds about it.
const tool = (kind, name, label, onclick, more = '') => {
  const button = h(`button.kit-tool.kit-${kind}`, { type: 'button', onclick },
    icon(name))
  let told = label
  const say = (text) => {
    told = text
    button.setAttribute('aria-label', text)
  }
  say(label)
  tipped(button, (help) => ({ title: told, text: help ? more : '' }))
  return Object.assign(button, { say })
}

// Tools that belong together share a capsule.
const capsule = (...children) => h('div.kit-capsule', {}, children)

// The switch between the light and the dark theme.
export const themeSwitch = () => {
  const label = () => `Switch to the ${otherTheme(currentTheme())} theme`
  const button = tool('theme', 'theme', label(), switchTheme,
    'Light or dark, for every plugin of ours.')
  window.addEventListener('kit-theme', () => button.say(label()))
  return button
}

// Roomy, Regular, Dense: each press steps to the next the plugin
// offers, and the icon shows which it is. A plugin with one has
// nothing to step to and no switch.
export const densitySwitch = () => {
  if (densities.length < 2) return null
  const label = () => {
    const now = currentDensity()
    return `Density: ${now}. Switch to ${nextDensity(now, densities)}`
  }
  const button = tool('density', currentDensity(), label(), switchDensity,
    'Smaller numbers leave more room for the picture.')
  window.addEventListener('kit-density', () => {
    button.querySelector('path').setAttribute('d', ICONS[currentDensity()])
    button.say(label())
  })
  return button
}

// The whole screen for the editor, and back: only where the host side
// has said it can give it.
const screenSwitch = (ui) => {
  const button = tool('full', 'full', '', () =>
    post({ type: 'full', on: !ui.store.get().full }),
  'The picture takes the room. F11 does it too, and Escape comes back.')
  const show = () => {
    const { full } = ui.store.get()
    button.hidden = full === null
    button.say(full ? 'Back to the window (Escape)' : 'Full screen (F11)')
    button.querySelector('path').setAttribute('d',
      ICONS[full ? 'window' : 'full'])
  }
  ui.store.on((state, prev) => { if (state.full !== prev.full) show() })
  show()
  return button
}

// A strip of the glass for the kit's tools on a page that has none. It
// folds as the header does where the page gives it less room.
export const bar = (...children) => folding(
  h('div.kit-bar', { role: 'toolbar', 'aria-label': 'Tools' }, children))

// Step back and forward through the page's own changes, and flip
// between two sets of settings to hear which is better.
export const tools = (ui) => {
  const { session } = ui
  const undo = tool('undo', 'undo', 'Undo (Ctrl+Z)', session.undo,
    'Steps back through your own changes, one at a time.')
  const redo = tool('redo', 'redo', 'Redo (Ctrl+Shift+Z)', session.redo,
    'Steps forward again through what was undone.')
  const letters = ['A', 'B'].map((name) => h('span.kit-compare-slot', {}, name))
  const compare = h('button.kit-compare', {
    type: 'button',
    onclick: session.flip
  }, letters)
  tipped(compare, (help) => ({
    title: 'Compare A and B',
    text: help
      ? 'Keeps these settings and flips to the other set, to hear which ' +
        'is better. B starts as a copy of A, and a right-click copies ' +
        'one to the other.'
      : ''
  }))
  // The other set made the same as this one, by its button or, where
  // the header has no room for that, from a right-click.
  const other = () => session.slot === 'A' ? 'B' : 'A'
  const copy = tool('copy', 'copy', 'Copy A to B', session.copy,
    'Makes the other set the same as this one. Undo on that side ' +
    'brings back what it was.')
  compare.addEventListener('contextmenu', (event) => {
    event.preventDefault()
    popup([
      [`Flip to ${other()}`, 'blank', '', session.flip],
      session.apart
        ? [`Copy ${session.slot} to ${other()}`, 'copy', '', session.copy]
        : null
    ], [event.clientX, event.clientY])
  })
  const show = () => {
    copy.disabled = !session.apart
    copy.say(`Copy ${session.slot} to ${other()}`)
    undo.disabled = !session.canUndo
    redo.disabled = !session.canRedo
    letters.forEach((el) => {
      el.dataset.on = String(el.textContent === session.slot)
    })
    compare.setAttribute('aria-label',
      `Compare: on ${session.slot}, flip to ${other()}`)
  }
  session.on(show)
  // A move the host makes, or one still under way, sets them apart too.
  ui.store.on((state, prev) => {
    if (state.values !== prev.values) copy.disabled = !session.apart
  })
  show()
  const others = tool('others', 'others', 'Every instance', () =>
    openOthers(ui),
  'Every other DAP instance that is open, to see and to set from here.')
  const settings = tool('settings', 'settings', 'Settings', () =>
    toggleDrawer('settings', settingsPanel(ui)),
  'Theme, density, how the meters move, and fine drag.')
  return [
    capsule(undo, redo),
    capsule(compare, copy),
    sending(ui),
    capsule(screenSwitch(ui), densitySwitch(), themeSwitch(), others,
      settings, helpSwitch()),
    matcher(ui),
    power(ui)
  ]
}

// The head of the glass: the plugin's name, a note under it if the
// page has one to make (`opts.note`), and the tools, always in the
// same order so the hand learns them once.
export const header = (ui, opts = {}) => {
  const note = opts.note ? h('p.kit-note', {}, opts.note) : null
  // The note may be an element a plugin keeps up to date: what is
  // shown is whatever it says when the name is pointed at.
  const ours = opts.wordmark
    ? 'Made by Daily Audio Plugin.'
    : 'A Daily Audio Plugin.'
  const said = () => note?.textContent || ours
  const name = (text) => tipped(h('h1.kit-name', {}, text), () => ({
    title: ui.name, text: said()
  }))
  // A daily plugin wears the DAP mark with its name under it. A
  // product of its own wears its wordmark, `opts.wordmark`, and says
  // who made it under that (docs/brand.md, "A product of its own").
  // The wordmark is its name in words, or the product's own drawing
  // of it: elements, such as a sign beside the letters.
  const heading = opts.wordmark
    ? h('div.kit-heading.kit-wordmark', {},
        name(opts.wordmark), h('span.kit-by', {}, 'by DAP'), note)
    : h('div.kit-heading.kit-brand', {},
      h('span.kit-mark', { role: 'img', 'aria-label': 'DAP' }),
      name(ui.name),
      note)
  return folding(h('header.kit-header', {},
    heading,
    presets(ui),
    opts.extra,
    h('div.kit-tools', {}, tools(ui))))
}

// What a header with more than its window holds puts away, in order,
// each staying away for every step after it (`kit.css` reads them
// from `data-fold`). First the gaps close up and the preset's name takes one
// width, whatever it is. Then only what has another home goes: the
// whole screen, density, the theme and every instance, all in Settings,
// which stays,
// and the arrows beside
// the preset, whose list stays. Last, undo and redo, which the keyboard still does.
// Between them a plugin's own pieces take the fewer words they have
// (`shorter`). Nothing of the plugin's own goes that it has not said
// may, and nothing that is the only way to something.
const FOLDS = [
  'tight', 'full', 'density', 'theme', 'others', 'own', 'copy', 'steps', 'undo'
]

const folding = (bar) => {
  let busy = false
  const fold = (n) => {
    if (n) bar.dataset.fold = FOLDS.slice(0, n).join(' ')
    else delete bar.dataset.fold
    // What gives way by being cut short does so last: until there is
    // nothing left to fold, words cut short do not fit.
    const cut = [...bar.querySelectorAll('.kit-eq-phase span')]
      .some((el) => el.scrollWidth > el.clientWidth)
    return !cut && bar.scrollWidth <= bar.clientWidth + 1
  }
  const fit = () => {
    if (busy || !bar.isConnected) return
    busy = true
    fold(foldsFor(fold, FOLDS.length))
    busy = false
  }
  // After the size settles, not in the observer itself, which would
  // see its own changes.
  const watch = new ResizeObserver(() => setTimeout(fit, 0))
  watch.observe(bar)
  ;[...bar.children].forEach((child) => watch.observe(child))
  // At once, so that no tool is seen to move after the change it is
  // part of.
  window.addEventListener('kit-density', fit)
  return bar
}

// ---- a task that takes the window

// Some work wants the whole window for a while and then gives it
// back: editing what was played, a calibration in steps. It is still
// a glass over a sheet (`parts`, built as any page is), with a header
// that says what it is and has Back. What was there waits under it,
// untouched, and is as it was left when the task is put away by Back,
// by Escape, or by `closeTask()`.
//
// The task's parts go in ahead of the page's, so everything that
// looks for the sheet or the glass (a panel, help along the foot)
// finds the task's while it is open.
// Gives the keyboard back to `el`, which opened what has just been put
// away, where it was in that (`inside`) and what opened it is still
// there. Pressed somewhere else meanwhile, it stays there.
const heldBy = (box) => box.contains(document.activeElement) ||
  document.activeElement === document.body
const giveBack = (el, inside) => {
  if (inside && el?.isConnected) el.focus()
}

// What opened the task that has the window.
const taskFrom = { el: null }

export const closeTask = () => {
  const app = homeEl()
  const mine = [...(app?.querySelectorAll(':scope > [data-task]') ?? [])]
  if (!mine.length) return false
  closePanel()
  const inside = mine.some(heldBy)
  mine.forEach((part) => part.remove())
  app.querySelectorAll(':scope > [data-under]').forEach((el) => {
    el.hidden = false
    delete el.dataset.under
  })
  giveBack(taskFrom.el, inside)
  window.dispatchEvent(new Event('kit-task'))
  return true
}

export const openTask = (name, parts) => {
  const app = homeEl()
  if (!app) return
  const from = document.activeElement
  closeTask()
  closePanel()
  // From a panel that has gone, or from a task before this one, it is
  // what the closing of that gave the keyboard to.
  taskFrom.el = from.isConnected ? from : document.activeElement
  ;[...app.children].filter((el) => !el.hidden).forEach((el) => {
    el.hidden = true
    el.dataset.under = 'true'
  })
  const mine = parts.flat().filter(Boolean)
  mine.forEach((part) => { part.dataset.task = name })
  app.prepend(...mine)
  window.dispatchEvent(new Event('kit-task'))
  app.querySelector('.kit-back')?.focus()
}

// The header of a task: Back, what the task is, and whatever the
// task puts beside that (`opts.extra`).
export const taskHeader = (name, opts = {}) =>
  h('header.kit-header.kit-task-header', {},
    h('button.kit-back', { type: 'button', onclick: closeTask }, 'Back'),
    h('h1.kit-task-name', {}, name),
    h('div.kit-task-extra', {}, opts.extra))

// Several tasks a tab apart, in the one window: `tabs` is [{ name,
// parts }], `parts(header)` laying one out under the header it is given
// the first time it is gone to. From then on it waits as it was left
// while another is shown, and Back or Escape puts them all away.
// `opts.extra` stays in the header whichever is shown: a transport,
// say. `opts.first` is the one it opens on.
export const openTasks = (tabs, opts = {}) => {
  const built = tabs.map(() => null)
  const extra = [opts.extra].flat().filter(Boolean)
  const make = (at) => {
    const slot = h('div.kit-task-extra')
    const heads = tabs.map(({ name }, i) => h('button.kit-drawer-tab', {
      type: 'button',
      role: 'tab',
      'aria-selected': String(i === at),
      tabindex: i === at ? 0 : -1,
      onclick: () => { if (i !== at) show(i) }
    }, name))
    const list = helpedTabs(
      h('div.kit-task-tabs', { role: 'tablist' }, heads))
    list.addEventListener('keydown', (event) => {
      const by = { ArrowLeft: -1, ArrowRight: 1 }[event.key]
      if (!by) return
      event.preventDefault()
      show((at + by + tabs.length) % tabs.length)
    })
    const header = h('header.kit-header.kit-task-header', {},
      h('button.kit-back', { type: 'button', onclick: closeTask }, 'Back'),
      list, slot)
    const parts = [tabs[at].parts(header)].flat(Infinity).filter(Boolean)
    return { parts, slot, tab: heads[at] }
  }
  const show = (at) => {
    const from = built.find((one) => one?.parts.some((el) => el.isConnected))
    built[at] ??= make(at)
    const { parts, slot, tab } = built[at]
    slot.replaceChildren(...extra)
    if (!from) return openTask(tabs[at].name, parts)
    closePanel()
    from.parts.forEach((part) => part.remove())
    parts.forEach((part) => { part.dataset.task = tabs[at].name })
    homeEl().prepend(...parts)
    window.dispatchEvent(new Event('kit-task'))
    tab.focus()
  }
  show(opts.first ?? 0)
}

// A pill that starts something: opening a task, say.
export const starts = (name, run, about = '') => {
  const button = h('button.kit-option.kit-starts',
    { type: 'button', onclick: run }, name)
  return about ? helped(button, name, about) : button
}

// ---- the host's song, and a clock in the header

// Where the host's song is, from the first time it is asked for: an
// editor that never asks is never told. `now()` is { playing,
// recording, looping, tempo, beats, bar, bars, signature }, or null
// until the host has run the plugin; `on(fn)` calls at every change.
const songOf = (store) => {
  let asked = false
  const ask = () => {
    if (!asked) post({ type: 'song', on: true })
    asked = true
  }
  return {
    now: () => {
      ask()
      return store.get().song ?? null
    },
    on: (fn) => {
      ask()
      return store.on((state, prev) => {
        if (state.song !== prev.song) fn(state.song)
      })
    }
  }
}

// A place in a song as a host shows it, bar and beat, both from one;
// nothing where the host does not say. A beat is what the time
// signature counts in, so 6/8 has six.
export const placeSaid = (song) => {
  if (song?.beats == null || song.bar == null || song.bars == null) return ''
  const [, under] = song.signature ?? [4, 4]
  // A host may stand a hair before the beat it is on.
  const beat = Math.floor((song.beats - song.bar) * under / 4 + 1e-6) + 1
  return `${song.bars + 1}.${beat}`
}

// Words that give way to fewer as a header has less room: put both in
// a button of a plugin's own, or `long` alone for what may go wholly
// because it is somewhere else as well.
export const shorter = (long, short = null) => [
  h('span.kit-long', {}, long),
  short === null ? null : h('span.kit-short', { 'aria-hidden': 'true' }, short)
]

// The tempo and the place in the song, for the header's `extra`. With
// nothing given it is the host's. A product that keeps time of its own
// gives the setting its tempo is, `tempo`, and the choice between that
// and the host's, `follow`, a list whose last choice is the host's:
// the number is then whichever is followed, its own is typed over with
// a double-click, and a press on the word beside it goes from one to
// the other. `own()` is where its own player is, in the words of
// `ui.song`, or null while that stands still.
export const clock = (ui, { tempo, follow, own = () => null } = {}) => {
  const hosts = () => !tempo || !follow || follow.value === 1
  const told = () => ui.song.now()
  const bpm = () => (hosts() ? told()?.tempo : null) ?? tempo?.plain ?? null
  const said = () => bpm() === null ? '' : bpm().toFixed(1)
  const number = h('output.kit-clock-tempo')
  const word = follow
    ? h('button.kit-clock-word', {
      type: 'button',
      'aria-label': 'Tempo from the host',
      onclick: () => follow.set(hosts() ? 0 : 1)
    })
    : h('small.kit-clock-word', {}, 'BPM')
  if (follow) {
    helped(word, 'Tempo', 'Lit, the host\'s tempo. Press it for one of your ' +
      'own, typed over the number.')
  }
  const place = h('output.kit-clock-place')
  const el = h('div.kit-clock', { role: 'group', 'aria-label': 'Song' },
    number, word, place)
  const show = () => {
    const now = own() ?? told()
    // Only what has changed: it is told many times a second.
    const put = (at, words) => {
      if (at.textContent !== words || at.querySelector('input')) {
        at.textContent = words
      }
    }
    if (!number.dataset.editing) put(number, said() || '--')
    if (follow) {
      put(word, hosts() ? 'Host' : 'Own')
      word.setAttribute('aria-pressed', String(hosts()))
    }
    put(place, placeSaid(now))
    place.hidden = !place.textContent
    el.dataset.playing = String(Boolean(now?.playing))
  }
  if (tempo) {
    const typed = overwrite(number, {
      label: 'Tempo',
      text: said,
      keep: (words) => {
        const norm = parseValue(tempo.row, words, tempo.value)
        if (norm === null) return
        if (follow) follow.set(0)
        tempo.set(norm)
      },
      show
    })
    number.addEventListener('dblclick', () => typed())
    tempo.on(show)
  }
  follow?.on(show)
  ui.song.on(show)
  tipped(el, () => ({
    title: 'Song',
    text: !tempo
      ? 'The host\'s tempo, and the bar and beat it is at.'
      : hosts() && !told()?.tempo
        ? 'The host gives no tempo, so this is its own. Double-click to type one.'
        : 'The tempo, and the bar and beat. Double-click the number to type ' +
          'one of its own, or press the word beside it to follow the host.'
  }))
  el.refresh = show
  show()
  return el
}

// ---- play and record: for a product that keeps time of its own

// A round button for the header's `extra`. `opts.on()` says whether
// it is going, `opts.press()` is told when it is pressed, and the
// element's own `refresh()` reads `on()` again when the product's
// state changes by some other hand (a key). With `opts.song`, which is
// `ui.song`, it is also lit while the host plays, or records.
const round = (kind, label, about) => (opts = {}) => {
  const el = h(`button.kit-round.kit-${kind}`, {
    type: 'button', 'aria-label': opts.label ?? label
  }, h('i', { 'aria-hidden': 'true' }))
  const host = { play: 'playing', record: 'recording' }[kind]
  helped(el, opts.label ?? label, opts.about ?? about)
  el.refresh = () => el.setAttribute('aria-pressed',
    String(Boolean(opts.on?.() || opts.song?.now()?.[host])))
  opts.song?.on(el.refresh)
  el.addEventListener('click', () => {
    opts.press?.()
    el.refresh()
  })
  el.refresh()
  return el
}

// A pill for the header that says one of a product's own choices and
// opens the list of them: where a row of pills would not fit.
// `opts.said()` is the choice in words, `opts.items()` is [name, on,
// run, note] for each, and `refresh()` reads `said()` again when the choice
// changes by some other hand. `opts.short()` is the choice in fewer
// words, for a header with little room.
export const picker = (label, opts) => {
  const said = h('span')
  const button = h('button.kit-picker', {
    type: 'button',
    'aria-haspopup': 'menu',
    'aria-label': label,
    onclick: () => {
      const box = button.getBoundingClientRect()
      const items = opts.items()
      popup(items.map(([name, on, run, note = '']) => [
        name, on ? 'chosen' : 'blank', note, () => {
          run()
          button.refresh()
        }
      ]), [box.left, box.bottom + 6],
      Math.max(0, items.findIndex(([, on]) => on)))
    }
  }, said, icon('chevron'))
  button.refresh = () => said.replaceChildren(...opts.short
    ? shorter(opts.said(), opts.short())
    : [opts.said()])
  button.refresh()
  return helped(button, label, opts.about ??
    'Says what is chosen. Press it for the list of what else there is.')
}

export const play = round('play', 'Play',
  'Starts it, and stops it when pressed again.')
export const record = round('record', 'Record',
  'Records from here, and stops when pressed again.')

// The foot of the sheet: whatever the page puts there, then what the
// control under the pointer is and does, or how the controls work
// when it is over none.
const HOW = 'Drag a number to change it. Shift for fine. Double-click it ' +
  'to type one, or its line for the default.'
// The same in fewer words, for a foot so full of ways into windows
// that the whole of it will not go in two lines at any size.
const HOW_SHORT = 'Drag a number to change it. Shift for fine. ' +
  'Double-click to type one.'
const HOW_LEAST = 'Drag a number. Double-click to type one.'
const HOW_LAST = 'Drag a number.'

export const foot = (ui, ...children) => {
  const what = h('b.kit-hint-what')
  const about = h('span.kit-hint-about', {}, HOW)
  const line = h('p.kit-hint', { 'aria-live': 'polite' }, what, about)
  // Its box is two lines and stays two lines: a longer text is drawn
  // smaller, so pointing at a control never moves anything.
  // At rest it says how the controls work: in full where that fits
  // at the smallest size, and in fewer and fewer words where not, so
  // it never ends in an ellipsis.
  const rest = () => {
    [HOW, HOW_SHORT, HOW_LEAST, HOW_LAST, ''].some((how) => {
      about.textContent = how
      fitText(line)
      return line.scrollHeight <= line.clientHeight + 1
    })
  }
  ui.hint = (title, text) => {
    what.textContent = title ?? ''
    if (!title) return rest()
    about.textContent = text || ''
    fitText(line)
  }
  // What it says before anything is pointed at is fitted too, once
  // it is on the page and whenever the room for it changes.
  const fit = () => {
    if (!line.isConnected) return
    if (what.textContent) return fitText(line)
    rest()
  }
  requestAnimationFrame(fit)
  window.addEventListener('resize', fit)
  // Switches come and go beside it, and it has what they leave.
  let wide = 0
  new window.ResizeObserver(() => {
    if (line.clientWidth === wide) return
    wide = line.clientWidth
    fit()
  }).observe(line)
  // And again once the house's typeface has come: it is fetched, and
  // words fitted in whatever stood in for it are not fitted in it.
  document.fonts?.ready.then(fit)
  document.fonts?.addEventListener?.('loadingdone', fit)
  // A plugin with a valve or a transformer gets the way into its
  // window here, the same place in every one.
  return h('footer.kit-foot', {}, children, toneButtons(ui), line)
}

// Every level on the glass, every number on the sheet, every list in
// its foot: a whole page from the spec alone. A start, never the end:
// a plugin's page should show what the plugin does.
export const auto = (ui) => {
  const handles = Object.values(ui.p)
  // The bypass and level matching have their place in the header,
  // and quality its place among the settings.
  const elsewhere = ['bypass', 'match', ...QUALITY]
  const lists = handles.filter((handle) => handle.row.kind === 'list' &&
    !elsewhere.includes(handle.row.key) && !aboutSending(handle.row))
  // A valve's and a transformer's own settings live in their windows.
  const windowed = (handle) => Object.values(TONES)
    .some((tone) => handle.row.key.startsWith(tone.prefix))
  const ranges = handles.filter((handle) =>
    handle.row.kind !== 'list' && !windowed(handle))
  const meters = Object.values(ui.m).map((handle) => meter(handle))
  return [
    glass(header(ui), stage(readouts(meters))),
    sheet(
      values(ranges.map((handle) => value(handle, { ui }))),
      foot(ui, lists.map((handle) => control(handle, { ui }))))
  ]
}

// ---- a value's menu, and its clipboard

let clip = null

const copyValue = (handle) => {
  clip = handle.text
  navigator.clipboard?.writeText(clip).catch(() => {})
}

// From the system's clipboard if the host lets the page read it, else
// what was last copied here.
const pasteValue = (handle) => {
  const take = (text) => {
    const norm = text ? parseValue(handle.row, text, handle.value) : null
    if (norm !== null) handle.set(norm)
  }
  const read = navigator.clipboard?.readText?.()
  if (!read) return take(clip)
  read.then((text) => take(text || clip), () => take(clip))
}

// A menu at a point: [name, icon, key, run] a row. A press anywhere
// else, or Escape, puts it away.
// `first` is the item it opens on, where one of them is the one
// chosen now. A list longer than the window keeps inside it and
// scrolls.
// `closed` is called as it goes, whichever way it went. More may be
// put under what is there with `more`, below a line.
export const popup = (items, [x, y], first = 0, closed = () => {}) => {
  const app = homeEl()
  const close = () => {
    menu.remove()
    window.removeEventListener('pointerdown', away, true)
    window.removeEventListener('keydown', escape, true)
    closed()
  }
  const away = (event) => { if (!menu.contains(event.target)) close() }
  const escape = (event) => {
    if (event.key !== 'Escape') return
    event.stopPropagation()
    close()
  }
  const menu = h('div.kit-pop', { role: 'menu' },
    items.filter(Boolean).map(([name, glyph, key, run]) => h('button', {
      type: 'button',
      role: 'menuitem',
      disabled: !run,
      onclick: () => { close(); run() }
    }, icon(glyph), h('span', {}, name), h('kbd', {}, key))))
  menu.style.maxHeight = `${app.clientHeight - 16}px`
  app.append(menu)
  const zoom = Number(app.style.zoom) || 1
  const box = app.getBoundingClientRect()
  const left = (x - box.left) / zoom
  const top = (y - box.top) / zoom
  const mostLeft = app.clientWidth - menu.offsetWidth - 8
  const mostTop = app.clientHeight - menu.offsetHeight - 8
  menu.style.left = `${Math.max(8, Math.min(left, mostLeft))}px`
  menu.style.top = `${Math.max(8, Math.min(top, mostTop))}px`
  const fit = () => {
    const room = app.clientHeight - menu.offsetHeight - 8
    menu.style.top = `${Math.max(8, Math.min(top, room))}px`
  }
  const one = ({ name, can, on, run }) => h('button', {
    type: 'button',
    role: on ? 'menuitemcheckbox' : 'menuitem',
    'aria-checked': on ? 'true' : null,
    disabled: !can,
    onclick: () => { run(); close() }
  }, icon(on ? 'tick' : 'none'), h('span', {}, name))
  // A group opens under its own name and shuts any other beside it. What
  // it holds is made as it opens: a host may offer thousands.
  const group = (name, rows, deep) => {
    const button = h('button', {
      type: 'button', role: 'menuitem', 'aria-expanded': 'false'
    }, icon(rows.some(({ on }) => on) ? 'tick' : 'none'),
    h('span', {}, name), h('kbd', {}, icon('next')))
    const box = h('div.kit-pop-group', {
      role: 'group', 'aria-label': name, hidden: true
    })
    button.addEventListener('click', () => {
      const open = button.getAttribute('aria-expanded') !== 'true'
      const beside = [...button.parentElement.children]
        .filter((el) => el.ariaExpanded === 'true' && el !== button)
      beside.forEach((el) => el.click())
      button.setAttribute('aria-expanded', open)
      box.hidden = !open
      box.replaceChildren(...(open ? listed(rows, deep + 1) : []))
      fit()
      if (open) box.scrollIntoView({ block: 'nearest' })
      button.scrollIntoView({ block: 'nearest' })
    })
    return [button, box]
  }
  // Those one after another in the same group are under its one name.
  const listed = (rows, deep = 0) => {
    const runs = rows.reduce((all, row) => {
      const name = row.in?.[deep]
      const last = all.at(-1)
      if (name != null && last?.name === name) last.rows.push(row)
      else all.push({ name, rows: [row] })
      return all
    }, [])
    return runs.flatMap(({ name, rows }) =>
      (name == null ? [one(rows[0])] : group(name, rows, deep)))
  }
  menu.more = (title, rows) => {
    menu.append(h('div.kit-pop-line', { role: 'separator' }, title),
      ...listed(rows))
    fit()
  }
  // Up and down through what can be chosen, and round; right opens a
  // group and left shuts the one it is in.
  menu.addEventListener('keydown', (event) => {
    if (event.defaultPrevented) return
    const at = document.activeElement
    const press = {
      ArrowUp: -1,
      ArrowDown: 1,
      Home: 'first',
      End: 'last',
      ArrowRight: 'open',
      ArrowLeft: 'shut'
    }[event.key]
    if (!press) return
    event.preventDefault()
    if (press === 'open' && at?.ariaExpanded === 'false') return at.click()
    if (press === 'shut') {
      const head = at?.ariaExpanded === 'true'
        ? at
        : at?.closest('.kit-pop-group')?.previousElementSibling
      head?.click()
      return head?.focus()
    }
    const all = [...menu.querySelectorAll('button:not(:disabled)')]
    const to = {
      first: 0,
      last: all.length - 1
    }[press] ?? (all.indexOf(at) + press + all.length) % all.length
    if (press !== 'open') all[to]?.focus()
  })
  window.addEventListener('pointerdown', away, true)
  window.addEventListener('keydown', escape, true)
  const all = [...menu.querySelectorAll('button')]
  ;(all[first] ?? all[0]).focus()
  return menu
}

// What a right-click on a setting offers.
// Back to where the preset put it, for one that has been moved since.
// One that rests there goes back by its default.
const backItem = (ui, handle) => {
  const away = handle.own
    ? null
    : ui?.presets.away.find(([index]) => index === handle.index)
  if (!away || Math.abs(away[1] - handle.row.default) < 1e-9) return null
  return [`Back to ${describe(handle.row, away[1])}, as ${ui.presets.name}`,
    'undo', '', () => handle.set(away[1])]
}

// A button on a person's desk that sends its number only while it is
// held has a switch on only while it is held: a press can turn it over.
const pressItem = (row, learn) => {
  const on = learn.presses.includes(row.id)
  const turns = row.choices.length > 2
    ? 'Go to the next with each press'
    : 'Turn over with each press'
  return [on ? `Follow controller ${learn.map[row.id]}` : turns, 'learn', '',
    () => post({ type: 'press', id: row.id, on: !on })]
}

const settingMenu = (handle, type, ui, at) => {
  const { row } = handle
  // Presets, controllers and links are for the host's settings.
  const hosts = handle.own ? null : ui
  const locked = hosts?.session.isLocked(handle.index)
  const learn = hosts?.store.get().learn
  const cc = learn?.map[row.id]
  const waiting = learn?.waiting === row.id
  // What the host has of its own for it comes a moment later, if it
  // has any, and is let go of again with the menu.
  let offered = false
  const stop = hosts?.store.on((state, prev) => {
    const told = state.hostMenu
    if (told === prev.hostMenu || told.id !== row.id || !told.items.length) {
      return
    }
    if (offered) return
    offered = true
    menu.more('From the host', told.items.map((one, nth) => ({
      ...one,
      run: () => { offered = false; post({ type: 'host-do', nth }) }
    })))
  })
  const menu = popup([
    type && ['Type a value', 'type', 'Enter', () => type()],
    [`Return to ${describe(row, row.default)}`, 'reset', 'Del',
      () => handle.set(row.default)],
    backItem(ui, handle),
    ['Copy', 'copy', 'Ctrl C', () => copyValue(handle)],
    ['Paste', 'paste', 'Ctrl V', () => pasteValue(handle)],
    hosts && [locked ? 'Unlock' : 'Lock against presets', 'lock', '',
      () => ui.session.lock(handle.index, !locked)],
    // Only where the host side can hear a controller.
    learn && [waiting ? 'Stop waiting for a controller' : 'Learn a controller',
      'learn', '', () => post({ type: 'learn', id: waiting ? null : row.id })],
    learn && cc != null && [`Forget controller ${cc}`, 'close', '',
      () => post({ type: 'forget', id: row.id })],
    learn?.presses && cc != null && row.kind === 'list' && pressItem(row, learn),
    hosts && linkItem(ui, row.title, [handle]),
    hosts && aloneItem(ui, handle)
  ], at, 0, () => {
    stop?.()
    if (offered) post({ type: 'host-menu', id: null })
  })
  if (hosts) post({ type: 'host-menu', id: row.id })
  return menu
}

// ---- presets: the plugin's own, and the person's, kept by the page

// A person's favourites in one of a product's own lists, called
// `of`, for `ownList` to star and put first. Kept with the plugin's
// presets, so for every instance and every host, or on the page where
// the host keeps no files.
const favouritesOf = (store, plugin) => (of) => {
  const key = `kit-favourites:${plugin}`
  const lists = () => (store.get().files != null
    ? store.get().favourites
    : kept(key) ?? {})
  const has = (name) => (lists()[of] ?? []).includes(name)
  return {
    has,
    set: (name, on) => {
      const { files, filesDir } = store.get()
      const now = {
        ...lists(),
        [of]: [...(lists()[of] ?? []).filter((one) => one !== name),
          ...(on ? [name] : [])]
      }
      if (files == null) return keep(key, now)
      post({ type: 'favourite', list: of, name, on })
      store.receive({
        type: 'presets', list: files, dir: filesDir, favourites: now
      })
    }
  }
}

const makePresets = (store, session, plugin, factory) => {
  const key = `kit-presets:${plugin}`
  const params = () => store.get().params
  const listeners = new Set()
  const tell = () => listeners.forEach((fn) => fn())
  const read = () => {
    try { return JSON.parse(window.localStorage.getItem(key)) ?? [] } catch {
      return []
    }
  }
  let own = read()
  // Starred on the page itself, where the host keeps no files.
  const starsKey = `presets-starred:${plugin}`
  let ownStars = kept(starsKey) ?? []
  const starred = () => (hosted() ? store.get().starred : ownStars)
  const tagsKey = `presets-tags:${plugin}`
  let ownTags = kept(tagsKey) ?? {}
  const tags = () => (hosted() ? store.get().tags : ownTags)
  // What was deleted or saved over, each as a way to have it back.
  const backs = []
  // The name last asked to be saved, until the host has answered with
  // what it holds, and one that it then did not.
  let saving = null
  let unsaved = null
  let view = 'All'
  let wanted = []
  const hosted = () => store.get().files != null
  const mine = () => (hosted() ? store.get().files : own)
  // Told again as they now are, without waiting for the host to say.
  const filed = (list) => store.receive({
    type: 'presets', list, dir: store.get().filesDir
  })
  let at = 'Init'
  // Whether the host has said which it opened with.
  let named = false
  // What was loaded, for one that is on no list: one a song used.
  let loaded = null
  // For a plugin whose presets carry more than its settings (`holds`,
  // `docs/decisions/0023`): what it says it has now, in words, what it
  // had when one was last loaded or saved, and those asked for that
  // its side has not answered yet, in order.
  let carried = null
  let bringer = null
  let mark = null
  const waiting = []
  let before = null
  const noted = session.note('preset', {
    now: () => ({ at, loaded }),
    put: (was) => {
      at = was.at
      loaded = was.loaded
      named = true
      tell()
    }
  })
  // What was renamed since a step was made, to what it is called now.
  const renamed = new Map()
  const calledNow = (name) =>
    renamed.has(name) ? calledNow(renamed.get(name)) : name
  // What the settings go by is a part of the step that loaded it, and
  // A and B each have their own.
  const goesBy = {
    key: 'preset',
    along: true,
    now: () => ({ at, loaded, mark }),
    put: (was) => {
      const name = calledNow(was.at)
      const isThere = was.loaded || list().some((p) => p.name === name)
      at = isThere ? name : 'Init'
      loaded = was.loaded
      mark = was.mark
      named = true
      noted()
      tell()
    }
  }
  session.also(goesBy)
  const keepOwn = () => {
    try { window.localStorage.setItem(key, JSON.stringify(own)) } catch {}
  }
  // Kept by key, so a preset outlives a setting added or moved.
  const byKey = (values) => Object.fromEntries(
    params().map((row, i) => [row, values[i]])
      .filter(([row]) => !leaves(row))
      .map(([row, value]) => [row.key, value]))
  const fromKeys = (saved) => savedValues(params(), (row) => saved[row.key])
  // A preset with what it does not say left where it is now.
  const leaves = (row) => !store.get().sender && aboutSending(row)
  const placed = (values) => params().map((row, i) =>
    (leaves(row) ? store.get().values[i] : values[i]))
  // The settings a preset names that this version does not have.
  const unknown = (values) => Object.keys(values ?? {})
    .filter((name) => !params().some((row) => row.key === name))
  const holding = ({ holds }, from) => holds ? { holds, from } : {}
  const list = () => [
    { name: 'Init', by: 'Factory', values: params().map((row) => row.default) },
    ...factory.map((preset) => ({
      name: preset.name,
      by: 'Factory',
      values: presetValues(params(), preset.values),
      tags: preset.tags,
      unknown: unknown(preset.values),
      ...(preset.brings ? { holds: preset.holds, brings: preset.brings } : {})
    })),
    ...mine().map((preset) => ({
      name: preset.name,
      by: 'Mine',
      values: fromKeys(preset.values),
      folder: preset.folder,
      unknown: unknown(preset.values),
      ...holding(preset, { own: preset.name })
    })),
    ...(store.get().hostFiles ?? []).map((preset) => ({
      name: preset.name,
      by: 'Host',
      values: fromKeys(preset.values),
      unknown: unknown(preset.values),
      ...holding(preset, { host: preset.id })
    }))
  ]
  const differs = (preset) => placed(preset.values).some((v, i) =>
    Math.abs(v - store.get().values[i]) > 1e-9 && !session.isLocked(i))
  const current = () => loaded ?? list().find((p) => p.name === at)
  let ask = null
  const go = (to) => presetMoves(store.get().values, to, session.locked)
    .forEach(([index, , after]) => session.put(index, after))
  const endPreview = () => {
    if (!before) return
    go(before)
    before = null
  }
  // `preset` as it is now all here, in one step to undo.
  const settle = (preset, more = []) => {
    session.apply(placed(preset.values), more, () => {
      const before = goesBy.now()
      at = preset.name
      loaded = ['Songs', 'Pasted'].includes(preset.by) ? preset : null
      mark = more.length ? carried?.() ?? null : null
      return [{ before, after: goesBy.now(), put: goesBy.put }]
    })
    noted()
    tell()
  }
  store.on((state, prev) => {
    // An instance that is as the preset it was to open with has it.
    if (state.opens && !named && at === 'Init') {
      const preset = list().find(({ name }) => name === state.opens)
      if (preset && !differs(preset)) at = preset.name
    }
    named = named || state.files != null
    // One whose file has gone since, or no longer has it: its settings.
    if (state.refused !== prev.refused && waiting.length) {
      settle(waiting.shift())
    }
    // The first time the host says it keeps presets, those the page
    // had been keeping go to it, and the page keeps none.
    if (state.files && !prev.files && own.length) {
      own.filter((p) => !state.files.some((f) => f.name === p.name))
        .forEach((p) => post({ type: 'preset-save', ...p, from: {} }))
      filed([...own, ...state.files.filter((f) =>
        !own.some((p) => p.name === f.name))])
      own = []
      keepOwn()
    }
    if (state.files !== prev.files && saving) {
      // Kept is there, and as it was sent: one that could not be saved
      // over is still what it was.
      const held = state.files.find(({ name }) => name === saving.name)
      const same = held && Object.entries(saving.values).every(
        ([key, v]) => Math.abs((held.values[key] ?? 2) - v) < 1e-6)
      if (!same) {
        unsaved = saving.name
        if (saving.over) backs.pop()
      }
      saving = null
    }
    if (state.values !== prev.values || state.files !== prev.files ||
      state.starred !== prev.starred || state.tags !== prev.tags ||
      state.opens !== prev.opens) tell()
  })
  // A person's own put to `now`, with what the host is asked to do.
  const have = (now, asks) => {
    unsaved = null
    if (hosted()) {
      asks.forEach(post)
      filed(now)
    } else {
      own = now
      keepOwn()
    }
    tell()
  }
  const removeAll = (names) => {
    const out = mine().filter((p) => names.includes(p.name))
    have(mine().filter((p) => !names.includes(p.name)),
      out.map(({ name }) => ({ type: 'preset-delete', name })))
    if (names.includes(at)) at = 'Init'
    noted()
    return () => have([...mine(), ...out],
      out.map(({ name }) => ({ type: 'preset-back', name })))
  }
  // What a preset is tagged with: as a person has it, or as the plugin's
  // own come until they do.
  const tagsOf = (name) => tags()[name] ??
    factory.find((one) => one.name === name)?.tags ?? []
  // And with the folder its file is in: what a list is narrowed by.
  const kinds = ({ name, folder }) => {
    const tagged = tagsOf(name)
    return folder && !tagged.includes(folder) ? [folder, ...tagged] : tagged
  }
  const kindsIn = (all) =>
    Object.fromEntries(all.map((one) => [one.name, kinds(one)]))
  const api = {
    on: (fn) => { listeners.add(fn); return () => listeners.delete(fn) },
    list,
    get name () { return at },
    // The settings are no longer what the named preset holds.
    get changed () {
      if (before) return false
      if (mark !== null && carried && mark !== carried()) return true
      const preset = current()
      return !preset || differs(preset)
    },
    // Which settings are not where the named preset put them, each
    // [index, where that was]: what has been changed since.
    get away () {
      const preset = before ? null : current()
      const now = store.get().values
      return !preset
        ? []
        : placed(preset.values).map((to, index) => [index, to])
          .filter(([index, to]) =>
            Math.abs(to - now[index]) > 1e-9 && !session.isLocked(index))
    },
    // The plugin's page says what its presets carry stands at now, in
    // words that are the same whenever it is, and says so again by
    // `moved` when that has changed.
    carries: (now) => { carried = now },
    moved: tell,
    // One of the plugin's own presets may bring something too: it says
    // what in `brings`, plain data, and in `holds` in words for the
    // list. `fn(brings)` gives what putting it changes, each as
    // `session.record` is given one.
    brings: (fn) => { bringer = fn },
    // Where a file goes that is let go of on the editor and is no
    // preset: `fn(file)`, for a page that takes files of its own.
    // What the last preset asked for carries is ready: `change` is as
    // `session.record` is given one, and `put` is not called yet.
    given: (change) => {
      const preset = waiting.shift()
      if (preset) settle(preset, [change])
    },
    // Hear a preset without keeping it; `endPreview` puts things back.
    // One that carries more is not tried by pointing at it: plugins
    // are not made and let go of for a pointer passing by.
    preview: (preset) => {
      if (preset.holds) return endPreview()
      before = before ?? [...store.get().values]
      go(placed(preset.values))
    },
    endPreview,
    // `fn(preset, go)` is asked before a preset with settings this
    // version does not know is loaded; `go` loads what fits.
    set ask (fn) { ask = fn },
    load: (preset) => {
      endPreview()
      const go = () => {
        if (preset.brings) return settle(preset, bringer?.(preset.brings))
        if (!preset.holds || !carried) return settle(preset)
        waiting.push(preset)
        post({ type: 'preset-give', from: preset.from })
      }
      if (preset.unknown?.length && ask) ask(preset, go)
      else go()
    },
    // The next one, or the one before, of those the browser shows.
    // One that has to ask first is passed over.
    step: (by) => {
      endPreview()
      const viewed = presetsIn(list(), view, starred())
      const all = presetsTagged(viewed, kindsIn(viewed), wanted)
        .filter((p) => !p.unknown?.length)
      const to = presetBy(all, at, by)
      if (to) api.load(to)
    },
    get view () { return view },
    set view (name) { view = name },
    // What each is tagged with, and the tags the list is narrowed to.
    kinds,
    kindsIn,
    // Whether a person has sorted this one, by a tag or a folder.
    sorted: ({ name, folder }) => Boolean(folder || tags()[name]),
    tagsOf,
    get wanted () { return wanted },
    set wanted (now) { wanted = now },
    tag: (name, now) => {
      const { [name]: had, ...rest } = tags()
      const all = now.length ? { ...rest, [name]: now } : rest
      if (hosted()) {
        post({ type: 'preset-tag', name, tags: now })
        store.receive({
          type: 'presets',
          list: mine(),
          dir: store.get().filesDir,
          tags: all
        })
      } else {
        ownTags = all
        keep(tagsKey, all)
        tell()
      }
    },
    isStarred: (name) => starred().includes(name),
    star: (name, on) => {
      const now = [...starred().filter((one) => one !== name),
        ...(on ? [name] : [])]
      if (hosted()) {
        post({ type: 'preset-star', name, on })
        store.receive({
          type: 'presets',
          list: mine(),
          dir: store.get().filesDir,
          starred: now
        })
      } else {
        ownStars = now
        keep(starsKey, now)
        tell()
      }
    },
    // Which a new instance opens with, where the host keeps files.
    // `Init` is how it is made, and chosen to have none.
    get opens () { return hosted() ? store.get().opens ?? 'Init' : null },
    open: (preset) => {
      const name = preset.name === 'Init' ? null : preset.name
      post({
        type: 'preset-opens',
        name,
        ...(name && preset.by !== 'Mine'
          ? { values: byKey(preset.values) }
          : {})
      })
      store.receive({
        type: 'presets',
        list: mine(),
        dir: store.get().filesDir,
        opens: name
      })
    },
    // The last deleted or saved over, in words, and back as it was.
    get lost () { return backs.at(-1)?.said ?? null },
    putBack: () => { backs.pop()?.back(); tell() },
    // One that was to be saved and could not be.
    get unsaved () { return unsaved },
    // Keeps what is set now under `name`; a factory name is left alone.
    save: (name) => {
      const taken = list().some((p) => p.name === name && p.by === 'Factory')
      const called = taken ? `${name} (mine)` : name
      const preset = { name: called, values: byKey(store.get().values) }
      const rest = mine().filter((p) => p.name !== called)
      const was = mine().find((p) => p.name === called)
      if (was) {
        backs.push({
          said: `${called} was saved over`,
          back: () => have(
            [...mine().filter((p) => p.name !== called), was],
            [{ type: 'preset-back', name: called, over: true }])
        })
      }
      at = called
      loaded = null
      mark = carried?.() ?? null
      noted()
      have([...rest, preset], [{ type: 'preset-save', ...preset }])
      if (hosted()) saving = { ...preset, over: Boolean(was) }
      return called
    },
    // The settings as they are now, as words for the clipboard. What
    // is more than settings never comes to the page, so a plugin with
    // that in its presets has no words for them.
    get words () {
      if (carried) return null
      const rows = params().map((row, i) => [row, store.get().values[i]])
        .filter(([row]) => !leaves(row))
      return presetWords(plugin, rows.map(([row]) => row), at,
        rows.map(([, value]) => value))
    },
    // Loads what such words say, and gives back why where it does not.
    take: (text) => {
      const one = text ? presetIn(text, params()) : null
      if (!one) return 'There is no preset in that'
      if (one.plugin && one.plugin !== plugin) {
        return `That is a preset for ${one.plugin}`
      }
      if (one.carries) {
        return 'That one holds more than settings: put its file in the folder'
      }
      api.load({
        name: one.name,
        by: 'Pasted',
        values: fromKeys(one.values),
        unknown: unknown(one.values)
      })
      return null
    },
    // One of a person's own by another name, unless that is taken.
    rename: (name, to) => {
      const one = mine().find((p) => p.name === name)
      if (!one || !to || list().some((p) => p.name === to)) return false
      const { [name]: tagged, ...rest } = tags()
      if (!hosted()) {
        ownTags = tagged ? { ...rest, [to]: tagged } : rest
        keep(tagsKey, ownTags)
        ownStars = ownStars.map((star) => star === name ? to : star)
        keep(starsKey, ownStars)
      }
      if (at === name) at = to
      renamed.set(name, to)
      renamed.delete(to)
      noted()
      have(mine().map((p) => p.name === name ? { ...p, name: to } : p),
        [{ type: 'preset-rename', name, to }])
      return true
    },
    // One a song used, as a preset is loaded: named by where it was.
    used: (one) => ({
      name: `${one.channel}, ${one.song}`,
      by: 'Songs',
      values: fromKeys(one.values ?? {}),
      unknown: unknown(one.values),
      ...holding(one, { song: one.id })
    }),
    // Kept among a person's own, just as the song has it.
    adopt: (one) => {
      const { values, holds, more } = one
      const name = `${one.channel}, ${one.song}`
      const rest = mine().filter((p) => p.name !== name)
      post({ type: 'preset-save', name, values, from: { song: one.id } })
      filed([...rest, { name, values, holds, more }])
      return name
    },
    // A person's own that say what another says already.
    get twice () { return twiceOf(mine()) },
    // Takes several of a person's own out, and gives back a way to
    // have them again.
    removeAll,
    remove: (name) => {
      backs.push({ said: `${name} is deleted`, back: removeAll([name]) })
      tell()
    }
  }
  return api
}

// ---- linking: a setting that moves with the same one elsewhere

// Other instances by the names a person tells them apart by: what one
// has been called, or failing that the track it is on, where its host
// has said, and then the plugin.
// Any that would still read alike are numbered in the order they were
// made: two of one plugin on one track, or in a host that names none.
export const linkNames = (peers) => {
  const plain = (peer) => peer.called ||
    (peer.track ? `${peer.track}, ${peer.name}` : peer.name)
  const count = (name) => peers.filter((peer) => plain(peer) === name).length
  return peers.reduce(({ seen, named }, peer) => {
    const base = plain(peer)
    const nth = (seen[base] ?? 0) + 1
    const label = count(base) > 1 ? `${base} ${nth}` : base
    return {
      seen: { ...seen, [base]: nth },
      named: [...named, { ...peer, label }]
    }
  }, { seen: {}, named: [] }).named
}

// How one other instance stands to these settings of ours: `can` are
// the settings it has too, by key, and `tied` those of them in the
// same group as ours. 'none' has no such setting, and cannot link.
export const linkState = (links, rows, peer) => {
  const can = rows.filter((row) => row.key in peer.keys)
  const tied = can.filter((row) => {
    const group = links.groups[row.id]
    return group && peer.keys[row.key] === group
  })
  const state = !can.length
    ? 'none'
    : tied.length === can.length ? 'all' : tied.length ? 'some' : 'off'
  return { can, tied, state }
}

// The instances any of these settings is linked to.
export const linkedTo = (links, rows) => (links?.peers ?? [])
  .filter((peer) => linkState(links, rows, peer).tied.length)

// Whether a linked setting can be moved without the others: each then
// has a distance to keep, which a choice has none of and an instance
// from before such links knows nothing of.
export const canGoAlone = (links, row) => {
  const others = linkedTo(links, [row])
  return row.kind !== 'list' && others.length > 0 &&
    (links.keeps.includes(row.id) || others.every((peer) => peer.keeps))
}

const isAlone = (ui, { row }) =>
  Boolean(ui.store.get().links?.alone.includes(row.id))

// Has a linked setting move without the others, or with them again
// from where it is now.
const goAlone = ({ row, value }, on) =>
  post({ type: 'alone', id: row.id, on, at: value })

const aloneItem = (ui, handle) => {
  if (!canGoAlone(ui.store.get().links, handle.row)) return null
  const alone = isAlone(ui, handle)
  return [alone ? 'Move with the others again' : 'Move this one alone',
    alone ? 'link' : 'alone', alone ? '' : 'Alt drag',
    () => goAlone(handle, !alone)]
}

// The menu's way in, where the host side can link at all.
const linkItem = (ui, title, handles, back) => ui.store.get().links && [
  `Link ${title} with other instances`, 'link', '',
  () => togglePanel('link', linkPanel(ui, title, handles, back))
]

// The two kinds of link, and what each does.
const LINK_HELP = [
  'Move one and all that are linked stand where it stands.',
  'Move one and each goes as far as it did, from where it is. Hold Alt to ' +
    'move one alone.'
]
const LINK_WAYS = [
  ['Same value', 'What is linked stands at one value'],
  ['Same distance', 'Each keeps its own distance. Alt drag moves one alone']
]

// The sheet turned over to who these settings are linked with: every
// other DAP instance there is, ticked if linked, and dimmed if it has
// no such setting. Which kind of link is chosen here, where one is
// made, and choosing the other makes those there are that kind. `back`,
// if given, is where Done returns to.
const linkPanel = (ui, title, handles, back) => () => {
  const rows = handles.map((handle) => handle.row)
  const list = h('div.kit-links', { role: 'group', 'aria-label': 'Instances' })
  const count = h('span.kit-about')
  // Whether links keep the distance between their ends: as those there
  // are do, else as was last chosen here.
  let keeps = false
  const linksNow = () => ui.store.get().links
  // An instance from before such links cannot be in one.
  const knows = (peer) => !keeps || peer.keeps
  const tie = (peer, can) => knows(peer) && can.forEach((row) => post({
    type: 'tie',
    id: row.id,
    peer: peer.uid,
    ...(keeps && row.kind !== 'list' ? { keeps } : {})
  }))
  const untie = (peer, can) => can.forEach((row) =>
    post({ type: 'untie', id: row.id, peer: peer.uid }))
  const all = pill('All', false, () => {
    const links = linksNow()
    links.peers.forEach((peer) => tie(peer, linkState(links, rows, peer).can))
  }, '.kit-link-all', 'Links with every instance that has it.')
  const none = pill('None', false, () => {
    const links = linksNow()
    links.peers.forEach((peer) =>
      untie(peer, linkState(links, rows, peer).tied))
    rows.forEach((row) => post({ type: 'untie', id: row.id }))
  }, '.kit-link-none', 'Lets go of every one. Each stays where it is.')
  // Only the numbers are told: a choice is linked one way in both.
  const choose = (to) => {
    if (to === keeps) return
    keeps = to
    const links = linksNow()
    links.peers.forEach((peer) => tie(peer, linkState(links, rows, peer).tied
      .filter((row) => row.kind !== 'list')))
    draw()
  }
  const ways = LINK_WAYS.map(([name], i) =>
    pill(name, false, () => choose(i === 1), '', LINK_HELP[i]))
  const way = h('span.kit-about', { role: 'status' })
  // The kind of the links there are, once there are any.
  const learnKind = () => {
    const links = linksNow()
    const held = rows.filter((row) => row.kind !== 'list' &&
      linkedTo(links, [row]).length)
    if (held.length) keeps = held.some((row) => links.keeps.includes(row.id))
  }
  const draw = () => {
    const links = linksNow()
    const peers = linkNames(links.peers)
    const stands = peers.map((peer) => linkState(links, rows, peer))
    const tied = stands.filter(({ state }) => state === 'all').length
    ways.forEach((one, i) =>
      one.setAttribute('aria-pressed', String(keeps === (i === 1))))
    way.textContent = LINK_WAYS[Number(keeps)][1]
    count.textContent = !peers.length
      ? 'No other DAP instance is open'
      : tied ? `${tied} linked` : 'Not linked'
    list.replaceChildren(...peers.map((peer, i) => {
      const { can, state } = stands[i]
      const cannot = !can.length
        ? `It has no ${title}.`
        : knows(peer) || state !== 'off'
          ? null
          : 'It is from before links could keep a distance.'
      const button = h('button.kit-option.kit-peer', {
        type: 'button',
        role: 'checkbox',
        'aria-checked': state === 'all' ? 'true' : state === 'some'
          ? 'mixed' : 'false',
        disabled: Boolean(cannot),
        onclick: () => (state === 'all' ? untie(peer, can) : tie(peer, can))
      }, h('span.kit-check', {}, icon('chosen')), peer.label)
      return cannot
        ? tipped(button, () => ({ title: peer.label, text: cannot }))
        : helped(button, peer.label, state === 'all'
          ? 'Linked: what you move in either moves in both. Press to let go.'
          : 'Press, and what you move in either moves in both.')
    }))
  }
  const off = ui.store.on((state, prev) => {
    if (!list.isConnected) return off?.()
    if (state.links === prev.links) return
    learnKind()
    draw()
  })
  learnKind()
  draw()
  return [
    h('div.kit-panel-bar', {},
      h('b.kit-panel-title', {}, `Link ${title}`),
      count,
      h('span.kit-space'),
      pill('See them', false, () => openOthers(ui), '.kit-see-others',
        'Every plugin of ours that is open, to see and to set from here.'),
      all,
      none,
      pill('Done', false, back ?? closePanel, '.kit-done')),
    rows.every((row) => row.kind === 'list')
      ? null
      : h('div.kit-link-ways', { role: 'group', 'aria-label': 'Kind of link' },
        h('span.kit-options', {}, ways), way),
    list
  ]
}

// ---- every instance there is, seen and set from this one

// The other instances in the order of the host's tracks where it says,
// those it says nothing of after them, and then by name: each with the
// name a person tells it apart by.
export const othersIn = (peers, typed = '') => {
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean)
  return linkNames(peers)
    .map((peer, at) => ({ peer, at }))
    .sort((a, b) =>
      (a.peer.order ?? Infinity) - (b.peer.order ?? Infinity) ||
      a.peer.label.localeCompare(b.peer.label) || a.at - b.at)
    .map(({ peer }) => peer)
    .filter(({ label, track = '', name }) => words.every((word) =>
      `${label} ${track} ${name}`.toLowerCase().includes(word)))
}

// What matters most of one, to have beside its name: the first of its
// own settings that are numbers, and of one with none of its own the
// first it has. `of` is how many.
export const mainOf = ({ rows, own }, of = 4) => {
  const numbers = (list) => list.filter(({ row }) => row.kind === 'range')
  const all = rows.map((row, at) => ({ row, at }))
  const mine = numbers(all.slice(0, own))
  return (mine.length ? mine : numbers(all)).slice(0, of)
}

// Its settings by the group each is in, its own first.
export const groupsOf = ({ rows, own }, name) => {
  const by = new Map()
  rows.forEach((row, at) => {
    const group = at < own ? name : row.group || 'Others'
    by.set(group, [...(by.get(group) ?? []), at])
  })
  return [...by].map(([title, ats]) => ({ title, ats }))
}

// What a setting of another's is at, in its own units. A slope is by what
// it is called: one made with an older kit lists sixteen, by sixes, and
// one with a newer may list what this does not know of.
export const saidBy = (row, norm) => (row.key.endsWith('_slope')
  ? parseFloat(row.choices?.[plainOf(row, norm)])
  : plainOf(row, norm))

// Every band of the equalisers in one, as they stand: `at(key)` is where
// a setting of its is, in its own units, and null for one it has not. A
// slope is in dB an octave (`saidBy`).
// What it does to a pitch is all of them together, wherever each is.
const curveIn = (at, key) => curveBy(at(`${key}curve`), at(`${key}unit`),
  at(`${key}further`))
export const bandsIn = (at) => ['eq', 'pre', 'post'].flatMap((set) => eqLean(
  Array.from({ length: 24 }, (_, n) => `${set}${n + 1}_`)
    .filter((key) => at(`${key}on`) === 1 && at(`${key}bypass`) !== 1)
    .map((key) => ({
      on: true,
      shape: at(`${key}shape`),
      hz: at(`${key}hz`),
      gain: at(`${key}gain`),
      q: at(`${key}narrows`) === 1 && at(`${key}shape`) === BELL &&
        !curveIn(at, key)
        ? eqNarrowed(at(`${key}q`), at(`${key}gain`))
        : at(`${key}q`),
      slope: eqGentle(at(`${key}shape`), at(`${key}slope`),
        at(`${key}gentle`)),
      ...(at(`${key}flat`) === 1 && at(`${key}shape`) === BELL
        ? { flat: true }
        : {}),
      ...(set === 'eq' && at('eq_steep') === 1 && isShelf(at(`${key}shape`))
        ? { steep: true }
        : {}),
      ...(curveOf({
        shape: at(`${key}shape`),
        curve: curveIn(at, key)
      })
        ? {
            curve: curveIn(at, key),
            bend: at(`${key}shelf`) ?? EQ_FLAT
          }
        : {}),
      place: at(`${key}place`) ?? 0
    }))))

// The pitch each step of what is heard of another is at: 25 Hz and up
// by thirds of an octave, as the kit reads it (`kit::glance`).
export const glanceHz = (step) => 25 * 2 ** (step / 3)
const GLANCE_STEPS = 30
const GLANCE_LOW = -78

// The picture of one in its row: what comes out of it, filled, what
// went in, dashed, and over them the curve of its equaliser where it
// has one. `show(one)` draws it from what has been told of it.
const glanced = (label) => {
  const canvas = h('canvas')
  const el = h('div.kit-glance', {
    role: 'img', 'aria-label': `How ${label} sounds`
  }, canvas)
  const show = ({ rows, values, heard = [] }) => {
    const [width, height] = [canvas.clientWidth, canvas.clientHeight]
    if (!width || !height) return
    const zoom = Number(homeEl()?.style.zoom) || 1
    const density = (window.devicePixelRatio || 1) * zoom
    canvas.width = Math.round(width * density)
    canvas.height = Math.round(height * density)
    const ctx = canvas.getContext('2d')
    ctx.setTransform(density, 0, 0, density, 0, 0)
    const { ink, soft, line } = inkOf(el)
    const across = (step) => width * step / (GLANCE_STEPS - 1)
    const down = (db) => height * (1 - clamp(1 - db / GLANCE_LOW))
    const [came = [], went = []] = heard
    const trace = (levels) => levels.forEach((db, i) =>
      ctx.lineTo(across(i), down(db)))
    ctx.fillStyle = soft
    ctx.globalAlpha = 0.5
    ctx.beginPath()
    ctx.moveTo(0, height)
    trace(went)
    ctx.lineTo(width, height)
    ctx.fill()
    ctx.globalAlpha = 1
    ctx.lineWidth = 1
    ctx.strokeStyle = soft
    ctx.setLineDash([2, 2])
    ctx.beginPath()
    trace(came)
    ctx.stroke()
    ctx.setLineDash([])
    ctx.strokeStyle = line
    ctx.beginPath()
    ctx.moveTo(0, height - 0.5)
    ctx.lineTo(width, height - 0.5)
    ctx.stroke()
    const by = new Map(rows.map((row, at) => [row.key, at]))
    const bands = bandsIn((key) => by.has(key)
      ? saidBy(rows[by.get(key)], values[by.get(key)] ?? 0)
      : null)
    el.toggleAttribute('data-curve', bands.length > 0)
    if (!bands.length) return
    // Fifteen dB either way, past which it runs along the edge.
    const curve = followedDb(bands)
    const steps = Math.max(2, Math.round(width / 2))
    ctx.strokeStyle = ink
    ctx.lineWidth = 1.5
    ctx.beginPath()
    for (let i = 0; i <= steps; i++) {
      const db = curve(glanceHz((GLANCE_STEPS - 1) * i / steps))
      ctx.lineTo(width * i / steps, 1 +
        (height - 2) * (1 - clamp(db / 30 + 0.5)))
    }
    ctx.stroke()
  }
  return Object.assign(helped(el, 'How it sounds',
    'What comes out of it, filled, over what goes in, dashed, low notes on ' +
    'the left. The line is its equaliser, where it has one.'), { show })
}

// Those a person has pinned, by the names they go by, and the sets of
// them they have kept. Kept for every plugin and every song: a name is
// a track's and a plugin's, so a set of drums is found in the next song
// that calls them the same.
const PINS_KEY = 'kit-pins'
export const pinsFrom = (text) => {
  const names = (list) => Array.isArray(list)
    ? [...new Set(list.filter((name) => typeof name === 'string'))]
    : []
  try {
    const { pins, only, sets } = JSON.parse(text) ?? {}
    return {
      pins: names(pins),
      only: only === true,
      sets: Object.fromEntries(Object.entries(sets ?? {})
        .map(([name, list]) => [name, names(list)]))
    }
  } catch { return { pins: [], only: false, sets: {} } }
}
const samePins = (a, b) =>
  a.length === b.length && a.every((name) => b.includes(name))
// What is pinned once `label` has been pressed: with Shift all there
// are from the last one pressed to it, with Alt it alone.
export const pinned = (pins, shown, label, { from, range, alone } = {}) => {
  if (alone) return samePins(pins, [label]) ? [] : [label]
  const [a, b] = [shown.indexOf(from), shown.indexOf(label)]
  if (range && a >= 0) {
    const run = shown.slice(Math.min(a, b), Math.max(a, b) + 1)
    return [...new Set([...pins, ...run])]
  }
  return pins.includes(label)
    ? pins.filter((name) => name !== label)
    : [...pins, label]
}

// How often the host is told that they are still being looked at, how
// long one moved here is where it was put whatever is still told of it,
// and how long one may take to answer before it is said not to.
const WATCHES_MS = 1000
const PUT_MS = 500
const ANSWERS_MS = 3000
// Under how wide a page a row has room for two of its settings and not
// four.
const OTHERS_NARROW = 700

// A setting as small as a name and its number, with the line under
// them, for a row that holds several. Worked as a value is.
const small = (handle, ui) => {
  const said = h('output.kit-small-said')
  const show = () => {
    if (!said.dataset.editing) said.textContent = handle.text
    el.style.setProperty('--to', handle.value)
    el.setAttribute('aria-valuetext', handle.text)
  }
  const type = typeOver(said, handle, () => show())
  said.addEventListener('dblclick', (event) => {
    event.stopPropagation()
    type()
  })
  const el = h('div.kit-control.kit-small', {
    'data-key': handle.row.key,
    tabindex: 0,
    role: 'slider',
    'aria-label': handle.row.title,
    style: '--from: 0'
  }, h('span.kit-title', {}, handle.row.title), said,
  h('div.kit-line', {}, h('i.kit-line-fill')))
  handle.on(show)
  show()
  adjustable(el, handle, el, ui, { type })
  settled(el, handle, ui, { type })
  return hinted(el, ui, handle)
}

// Every other DAP instance on the glass, a row each: on or bypassed,
// what it is and where, how loud it goes out, and the few settings that
// matter most of it. The one that is chosen has all of its settings in
// the sheet. What is moved here is moved there as in its own editor,
// and is a step to undo in this one.
const openOthers = (ui) => {
  const { store, session } = ui
  const heard = new Map()
  const puts = new Map()
  const since = performance.now()
  let typed = ''
  let chosen = null
  let tab = 0
  let pins = pinsFrom(readKept(PINS_KEY))
  let lastPinned = null
  const keepPins = (news) => {
    pins = { ...pins, ...news }
    writeKept(PINS_KEY, JSON.stringify(pins))
    draw()
  }

  const of = (uid) => store.get().others[uid]
  const onOther = (uid) => (fn) => {
    heard.set(uid, [...(heard.get(uid) ?? []), fn])
  }
  const told = (uid) => (heard.get(uid) ?? []).forEach((fn) => fn())

  // Where a setting of one stands: where it was put from here, until
  // the other has had time to say so itself.
  const stands = (uid, at) => {
    const put = puts.get(`${uid} ${at}`)
    if (put && performance.now() < put.until) return put.norm
    return of(uid)?.values[at] ?? 0
  }
  const handleOf = (uid, at) => {
    const row = of(uid).rows[at]
    const plain = () => plainOf(row, stands(uid, at))
    return ownHandle(session, row, {
      now: plain,
      put: (to) => {
        const norm = normOf(row, to)
        puts.set(`${uid} ${at}`,
          { norm, until: performance.now() + PUT_MS })
        post({ type: 'put', peer: uid, key: row.key, value: norm })
        told(uid)
      },
      on: onOther(uid),
      said: () => row.floor && plain() <= row.lo ? row.floor : null
    })
  }

  const switchOf = (uid, label) => {
    const at = of(uid).rows.findIndex(({ key }) => key === 'bypass')
    if (at < 0) return null
    const handle = handleOf(uid, at)
    const button = h('button.kit-tool.kit-other-power', {
      type: 'button',
      onclick: () => handle.set(handle.value > 0.5 ? 0 : 1)
    }, icon('power'))
    const show = () => {
      const on = handle.value <= 0.5
      button.setAttribute('aria-pressed', on)
      button.setAttribute('aria-label',
        `${label} is ${on ? 'on. Bypass it' : 'bypassed. Turn it on'}`)
      button.closest('.kit-other')?.toggleAttribute('data-bypassed', !on)
    }
    handle.on(show)
    helped(button, 'Bypass', 'Turns that one off where it is, so its sound ' +
      'passes as it came. Press again for it back.')
    return Object.assign(button, { show })
  }

  // The level it goes out at: the last there is a meter of.
  const levelOf = (uid) => {
    const at = of(uid).meters.findLastIndex(({ kind }) => kind === 'level')
    if (at < 0) return null
    const lit = ZONES.map(({ name }) => h(`i.kit-segment.kit-zone-${name}`))
    const show = () => zoneFills(of(uid)?.levels[at] ?? 0).forEach((fill, i) =>
      lit[i].style.setProperty('--fill', String(Number(fill.toFixed(3)))))
    onOther(uid)(show)
    show()
    return h('div.kit-segments', { 'aria-hidden': 'true' }, lit)
  }

  const colourOf = ({ colour }) => /^#[0-9a-f]{6}$/i.test(colour ?? '')
    ? colour
    : null
  const pinOf = (peer) => {
    const { uid, label } = peer
    const on = pins.pins.includes(label)
    const shown = () => linkNames(store.get().links?.peers ?? [])
    const press = (how) => {
      const names = othersIn(shown(), typed).map((one) => one.label)
      const news = pinned(pins.pins, names, label,
        { from: lastPinned, ...how })
      lastPinned = label
      keepPins({ pins: news })
      list.querySelector(`[data-uid="${uid}"] .kit-other-pin`)?.focus()
    }
    const button = h('button.kit-tool.kit-other-pin', {
      type: 'button',
      'aria-pressed': String(on),
      'aria-label': `${on ? 'Unpin' : 'Pin'} ${label}`,
      onclick: (event) => press({ range: event.shiftKey, alone: event.altKey })
    }, icon('pin'))
    button.addEventListener('contextmenu', (event) => {
      event.preventDefault()
      event.stopPropagation()
      const alike = shown().filter((one) =>
        colourOf(one) && colourOf(one) === colourOf(peer))
      popup([
        [on ? 'Unpin' : 'Pin', 'pin', '', () => press({})],
        ['Pin this alone', 'none', 'Alt', () => press({ alone: true })],
        ['Pin all to here', 'none', 'Shift', () => press({ range: true })],
        alike.length > 1 && ['Pin all of its colour', 'none', '', () =>
          keepPins({
            pins: [...new Set([...pins.pins, ...alike.map((o) => o.label)])]
          })]
      ], [event.clientX, event.clientY])
    })
    return helped(button, 'Pin', 'Keeps it among those you have pinned, ' +
      'which Pinned shows alone. With Shift, all from the last one pinned ' +
      'to this. With Alt, this and no other.')
  }

  // Those pinned alone, or all there are; and the sets that are kept.
  const only = pill('Pinned', String(pins.only), () =>
    keepPins({ only: !pins.only }), '.kit-pins-only',
  'Shows those you have pinned and no others. Press again for all of them.')
  const sets = h('button.kit-tool.kit-pins-sets', {
    type: 'button',
    'aria-haspopup': 'menu',
    'aria-label': 'Sets of pinned ones',
    onclick: () => {
      const { left, bottom } = sets.getBoundingClientRect()
      const names = Object.keys(pins.sets).sort((a, b) => a.localeCompare(b))
      const now = names.find((name) => samePins(pins.sets[name], pins.pins))
      const without = (name) => Object.fromEntries(
        Object.entries(pins.sets).filter(([one]) => one !== name))
      popup([
        ...names.map((name) => [name, name === now ? 'tick' : 'none',
          String(pins.sets[name].length),
          () => keepPins({ pins: pins.sets[name], only: true })]),
        pins.pins.length > 0 && !now &&
          ['Keep these as a set', 'plus', '', () => {
            naming = namer()
            draw()
            naming.focus()
          }],
        now && [`Let ${now} go`, 'bin', '', () =>
          keepPins({ sets: without(now) })],
        pins.pins.length > 0 && ['Unpin all', 'none', '', () =>
          keepPins({ pins: [], only: false })],
        !names.length && !pins.pins.length &&
          ['Pin some, then keep them here', 'none', '', () => {}]
      ], [left, bottom + 6])
    }
  }, icon('chevron'))
  helped(sets, 'Sets', 'Keeps those that are pinned under a name, and has ' +
    'them again in a press. They go by the names of the tracks, so a set ' +
    'made in one song finds the same tracks in the next.')
  // The field a set is being named in, kept as it is typed in.
  let naming = null
  const namer = () => {
    const field = h('input.kit-find', {
      type: 'text', placeholder: 'Name it, then Enter', 'aria-label': 'Name'
    })
    field.addEventListener('keydown', (event) => {
      event.stopPropagation()
      const name = field.value.trim()
      if (event.key !== 'Enter' && event.key !== 'Escape') return
      naming = null
      if (event.key === 'Enter' && name) {
        return keepPins({ sets: { ...pins.sets, [name]: pins.pins } })
      }
      draw()
    })
    return field
  }

  const rowOf = (peer) => {
    const { uid, label, name } = peer
    const whole = of(uid)?.rows
    const late = performance.now() - since > ANSWERS_MS
    const where = peer.called || peer.track
    const power = whole ? switchOf(uid, label) : null
    const colour = colourOf(peer)
    const glance = whole ? glanced(label) : null
    if (glance) {
      const show = () => { if (of(uid)?.rows) glance.show(of(uid)) }
      onOther(uid)(show)
      window.requestAnimationFrame(show)
    }
    const el = h('div.kit-other', {
      'data-uid': uid, 'data-chosen': String(uid === chosen)
    },
    power ?? h('span.kit-other-power'),
    helped(h('button.kit-other-name', {
      type: 'button',
      'aria-pressed': String(uid === chosen),
      'aria-label': `${label}. All of its settings`,
      disabled: !whole,
      onclick: () => choose(uid)
    }, h('b', {}, colour
      ? h('i.kit-other-colour', { style: `background: ${colour}` })
      : null, where || label), h('small', {}, where ? name : '')),
    where || label, 'Press to have all of its settings on the sheet.'),
    h('div.kit-other-level', {}, glance, whole ? levelOf(uid) : null),
    whole
      ? h('div.kit-other-main', {}, mainOf(of(uid)).map(({ at }) =>
        small(handleOf(uid, at), ui)))
      : h('p.kit-other-none', {}, late
        ? 'It does not answer: it may be from before this could be asked'
        : 'Asking it'),
    pinOf(peer))
    power?.show()
    return el
  }

  const list = h('div.kit-others', { role: 'group', 'aria-label': 'Instances' })
  const all = h('div.kit-others-all')
  const count = h('span.kit-others-count', { role: 'status' })
  const find = ownFind('Find one', {
    said: () => typed,
    heard: (words) => {
      typed = words
      draw()
    }
  })

  const drawAll = () => {
    const peer = linkNames(store.get().links?.peers ?? [])
      .find(({ uid }) => uid === chosen)
    const one = of(chosen)
    if (!peer || !one?.rows) {
      return all.replaceChildren(h('p.kit-own-none', {},
        'Choose one to have all of its settings here'))
    }
    const tabs = groupsOf(one, peer.name)
    tab = Math.min(tab, tabs.length - 1)
    const strip = helpedTabs(h('div.kit-drawer-tabs', { role: 'tablist' },
      tabs.map(({ title }, i) => h('button.kit-drawer-tab', {
        type: 'button',
        role: 'tab',
        'aria-selected': String(i === tab),
        onclick: () => {
          tab = i
          draw()
        }
      }, title))))
    const slid = all.querySelector('.kit-drawer-tabs')?.scrollLeft ?? 0
    all.replaceChildren(
      h('div.kit-others-bar', {}, strip,
        h('span.kit-others-count', {}, peer.track ? peer.label : '')),
      rows(ui, tabs[tab].ats.map((at) => handleOf(chosen, at))))
    strip.scrollLeft = slid
  }

  // Which there are, and of which of them there is anything to show:
  // until one of those changes no row is made again, so none goes from
  // under a hand.
  let drawn = null
  const shape = () => {
    const { links, others } = store.get()
    return JSON.stringify([
      (links?.peers ?? []).map(({ uid, name, track, called, order, colour }) =>
        [uid, name, track, called, order, colour,
          Boolean(others[uid]?.rows)]),
      performance.now() - since > ANSWERS_MS
    ])
  }
  const draw = () => {
    drawn = shape()
    heard.clear()
    const { links, others } = store.get()
    const peers = links?.peers ?? []
    const shown = othersIn(peers, typed)
      .filter(({ label }) => !pins.only || pins.pins.includes(label))
    only.setAttribute('aria-pressed', String(pins.only))
    // The first there is to show is chosen, until another is.
    if (!peers.some(({ uid }) => uid === chosen)) {
      chosen = shown.find(({ uid }) => others[uid]?.rows)?.uid ?? null
    }
    const said = !peers.length
      ? ''
      : typed || pins.only
        ? `${shown.length} of ${peers.length}`
        : `${peers.length} open`
    if (!naming) count.textContent = said
    else if (!naming.isConnected) count.replaceChildren(naming)
    const top = list.scrollTop
    list.replaceChildren(...shown.map(rowOf))
    if (!shown.length) {
      list.append(h('p.kit-other-none', {}, !peers.length
        ? 'No other DAP instance is open'
        : pins.only && !typed.trim()
          ? 'None that is open is pinned: the pin is at the end of each row'
          : `None goes by "${typed.trim()}"`))
    }
    list.scrollTop = top
    drawAll()
  }
  const choose = (uid) => {
    if (uid === chosen) return
    chosen = uid
    tab = 0
    draw()
    list.querySelector(`[data-uid="${uid}"] .kit-other-name`)?.focus()
  }
  // The arrows go from one to the next.
  list.addEventListener('keydown', (event) => {
    const by = { ArrowUp: -1, ArrowDown: 1 }[event.key]
    if (!by || !event.target.matches('.kit-other-name')) return
    event.preventDefault()
    const names = [...list.querySelectorAll('.kit-other-name:not(:disabled)')]
    names[names.indexOf(event.target) + by]?.focus()
  })

  const watch = () => post({
    type: 'watch',
    have: Object.entries(store.get().others)
      .filter(([, one]) => one.rows).map(([uid]) => uid)
  })
  openTask('others', [
    glass(
      taskHeader('Every instance', {
        extra: [count, h('div.kit-pins', {}, only, sets), find]
      }),
      list),
    sheet(all)
  ])
  const narrow = homeEl().clientWidth < OTHERS_NARROW
  ;[list, all].forEach((el) => el.toggleAttribute('data-narrow', narrow))
  draw()
  watch()
  const off = store.on((state, prev) => {
    if (state.others === prev.others && state.links === prev.links) return
    if (shape() !== drawn) return draw()
    Object.keys(state.others)
      .filter((uid) => state.others[uid] !== prev.others[uid]).forEach(told)
  })
  const turn = setInterval(() => {
    if (shape() !== drawn) draw()
    watch()
  }, WATCHES_MS)
  const done = () => {
    if (list.isConnected) return
    window.removeEventListener('kit-task', done)
    clearInterval(turn)
    off()
    post({ type: 'unwatch' })
    store.receive({ type: 'others', none: true })
  }
  window.addEventListener('kit-task', done)
}

// ---- panels: the sheet turned over to something else for a moment

//
// A panel never moves what is round it. The sheet is lifted out of the
// page while one is open, and something its size is left where it was,
// so the glass does not shift by a pixel: a panel that needs more
// height than the sheet has goes up over the foot of the glass. For
// more still, any panel can be widened to lie over the whole editor.
// Which panels a person keeps wide is remembered, for every editor.
const WIDE_AT_FIRST = { 'follow-bands': true }
const wideKey = (name) => `wide.${name}`
const keptWide = (name) => {
  const kept = readKept(`kit-${wideKey(name)}`)
  return kept ? kept === 'on' : Boolean(WIDE_AT_FIRST[name])
}
const keepWide = (name, on) => {
  writeKept(`kit-${wideKey(name)}`, on ? 'on' : 'off')
  say(wideKey(name), on ? 'on' : 'off')
}
const hearWide = (told) => Object.entries(told)
  .filter(([key, value]) => /^wide\.[a-z-]+$/.test(key) &&
    ['on', 'off'].includes(value))
  .forEach(([key, value]) => writeKept(`kit-${key}`, value))

// A page a product brings has no sheet for a panel to lie over, so one
// is lent to it for as long as the panel is open, along the foot of the
// page and as wide as it is.
const lentSheet = () => (homeEl()
  ? h('section.kit-sheet', { 'data-lent': '' })
  : null)
const isLent = (sheetEl) => 'lent' in sheetEl.dataset

// Lifts the sheet to where it already is, laid over the page, or puts
// it back in it.
const liftSheet = (sheetEl) => {
  const around = sheetEl.offsetParent ?? homeEl()
  const [left, top] = [sheetEl.offsetLeft, sheetEl.offsetTop]
  const { offsetWidth: wide, offsetHeight: high } = sheetEl
  sheetEl.before(h('div.kit-sheet-hold', { style: `height: ${high}px` }))
  Object.assign(sheetEl.style, {
    minHeight: `${high}px`,
    left: `${left}px`,
    right: `${around.clientWidth - left - wide}px`,
    bottom: `${around.clientHeight - top - high}px`
  })
}
const lowerSheet = (sheetEl) => {
  const held = sheetEl.previousElementSibling
  if (held?.matches('.kit-sheet-hold')) held.remove()
  Object.assign(sheetEl.style,
    { minHeight: '', left: '', right: '', bottom: '' })
}

// Lays the open panel over the whole editor, or puts it back.
const widenPanel = (on) => {
  const sheetEl = document.querySelector('.kit-sheet[data-panel]')
  if (!sheetEl) return
  if (on) sheetEl.dataset.wide = ''
  else delete sheetEl.dataset.wide
  const button = sheetEl.querySelector('.kit-widen')
  if (!button) return
  button.replaceChildren(icon(on ? 'narrow' : 'widen'))
  button.setAttribute('aria-pressed', on)
  button.setAttribute('aria-label', on
    ? 'Put this back in the sheet'
    : 'Lay this over the whole editor')
}

// The drawer (docs/design.md, "The drawer"): what is deep and used
// beside the editor, such as Settings, opens from the side under the
// header, so the header and most of the picture stay in reach.
const panelFrom = { el: null }
const openedFrom = (from) => {
  panelFrom.el = from.isConnected ? from : document.activeElement
}

const closeDrawer = () => {
  const drawer = document.querySelector('.kit-drawer')
  if (!drawer) return
  const inside = heldBy(drawer)
  drawer.remove()
  giveBack(panelFrom.el, inside)
  window.dispatchEvent(new Event('kit-panel'))
}

// How far down the page the drawer begins: under the header, or under
// what a page a product brings says is its own.
const drawerTop = (app) => {
  const head = home.under ?? document.querySelector('.kit-header')
  if (!head) return 18
  const zoom = Number(app.style.zoom) || 1
  const { bottom } = head.getBoundingClientRect()
  return (bottom - app.getBoundingClientRect().top) / zoom + 10
}

const toggleDrawer = (name, build) => {
  const app = homeEl()
  if (!app) return
  const same = document.querySelector('.kit-drawer')?.dataset.panel === name
  const from = document.activeElement
  closePanel()
  if (same) return
  openedFrom(from)
  const drawer = h('aside.kit-drawer', {
    'data-panel': name, 'aria-label': name
  }, h('div.kit-panel', { 'data-panel': name }, build()))
  drawer.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape') return
    event.stopPropagation()
    closePanel()
  })
  drawer.style.top = `${drawerTop(app)}px`
  app.append(drawer)
  window.dispatchEvent(new Event('kit-panel'))
  drawer.querySelector('input, button:not([hidden])')?.focus()
}

const closePanel = () => {
  closeDrawer()
  const sheetEl = document.querySelector('.kit-sheet[data-panel]')
  if (!sheetEl) return
  widenPanel(false)
  const panel = sheetEl.querySelector('.kit-panel')
  const inside = Boolean(panel) && heldBy(panel)
  panel?.remove()
  if (isLent(sheetEl)) sheetEl.remove()
  else lowerSheet(sheetEl)
  delete sheetEl.dataset.panel
  giveBack(panelFrom.el, inside)
  window.dispatchEvent(new Event('kit-panel'))
}

// The least of the glass's picture that a panel leaves in sight. One
// that would leave less is laid over it all instead.
const LEFT_IN_SIGHT = 0.5
const buried = (sheetEl) => {
  // One that is lent keeps under the head of the page it is lent to.
  if (isLent(sheetEl)) return sheetEl.offsetTop < drawerTop(homeEl())
  const stage = document.querySelector('.kit-stage')?.getBoundingClientRect()
  if (!stage?.height) return false
  const top = sheetEl.getBoundingClientRect().top
  return top - stage.top < stage.height * LEFT_IN_SIGHT
}

// Opens the panel `name` over the sheet, or closes it if it is open.
// The sheet keeps at least its height and grows up over the glass for
// a panel that needs more: nothing in one is cut off or made to scroll
// while it sits in the sheet.
const togglePanel = (name, build) => {
  const sheetEl = document.querySelector('.kit-sheet') ?? lentSheet()
  if (!sheetEl) return
  const same = sheetEl.dataset.panel === name
  const from = document.activeElement
  closePanel()
  if (same) return
  openedFrom(from)
  if (isLent(sheetEl)) homeEl().append(sheetEl)
  else liftSheet(sheetEl)
  sheetEl.dataset.panel = name
  const panel = h('div.kit-panel', { 'data-panel': name }, build())
  panel.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape') return
    event.stopPropagation()
    closePanel()
  })
  // Every panel's bar gets the same way to more room, by its Done.
  panel.querySelector('.kit-panel-bar .kit-done')?.before(
    h('button.kit-widen', {
      type: 'button',
      onclick: () => {
        const on = !('wide' in sheetEl.dataset)
        keepWide(name, on)
        widenPanel(on)
      }
    }))
  sheetEl.append(panel)
  // A panel that would bury the glass is only ever shown wide, and is
  // not offered the way back.
  const fits = !buried(sheetEl)
  panel.querySelector('.kit-widen')?.toggleAttribute('hidden', !fits)
  widenPanel(!fits || keptWide(name))
  window.dispatchEvent(new Event('kit-panel'))
  panel.querySelector('input, button:not([hidden])')?.focus()
}

// `about` is what help says of it, where nothing round it says so.
const pill = (name, on, onclick, kind = '', about = '') => {
  const button = h(`button.kit-option${kind}`, {
    type: 'button', 'aria-pressed': on, onclick
  }, name)
  return about ? helped(button, name, about) : button
}

// What help says of a row of tabs, on whichever of them the pointer is.
const helpedTabs = (strip) => helped(strip, 'Tabs',
  'Each shows its own part here. The arrow keys go from one to the next.')

const titled = (el, title, about) =>
  tipped(el, (help) => ({ title, text: help ? about : '' }))
const OUT_HELP = 'Out of this list alone: no song is touched. Put back, ' +
  'under Tidy, has it again.'
const SHOWS = {
  All: 'Every preset, yours and the ones it comes with.',
  Mine: 'The ones you saved, and those of your own folders.',
  Starred: 'The ones you starred.',
  Songs: 'What each of your songs used, by song and channel.'
}
const SETS = 'What is lit is how it is. Press another to change it.'
const putBackPill = (run) => pill('Put back', false, run, '.kit-put-back',
  'Has back what was taken out last.')

// How many presets a list has before the tags they came with are put
// over it. A person's own always are.
const WORTH_NARROWING = 7

// The preset browser: find one, hear it by pointing at it, press to
// keep it. Each one's bars are its first four numbers, so two can be
// told apart before either is tried.
const presetBrowser = (ui) => () => {
  const { presets } = ui
  const params = ui.store.get().params
  let filter = presets.view
  // The field a new one is being named in, kept as it is typed in.
  let naming = null
  // The one whose tags are being typed, by name.
  let tagging = null
  let trying = null
  // In the songs: whether every plugin's are shown, and whether what
  // could go is.
  let every = false
  let tidying = false
  let putBack = null
  const find = h('input.kit-find', {
    type: 'text', placeholder: 'Find a preset', 'aria-label': 'Find a preset'
  })
  const bar = h('div.kit-panel-bar')
  const rows = helped(h('div.kit-preset-list'), 'Presets', 'Press one to ' +
    'load it, or only point at it to hear it. One step to undo.')
  // Under its name: what it holds beside its settings, and its tags.
  const under = (preset) => {
    const said = [preset.holds, presets.kinds(preset).join(', ')]
      .filter(Boolean)
    return said.length ? h('small', {}, said.join('. ')) : null
  }
  // Every tag of those in the view, for the line of them and to be
  // written the same way twice.
  const tagsAmong = (list) =>
    [...new Set(list.flatMap(presets.kinds))]
      .sort((a, b) => a.localeCompare(b))
  const tagLine = (preset) => {
    // One of a person's own is called something else there too.
    const called = preset.by !== 'Mine'
      ? null
      : h('input.kit-find.kit-preset-called', {
        type: 'text', value: preset.name, 'aria-label': `Name of ${preset.name}`
      })
    const typed = h('input.kit-find.kit-preset-tags', {
      type: 'text',
      value: presets.tagsOf(preset.name).join(', '),
      placeholder: 'Tags, with commas between',
      'aria-label': `Tags of ${preset.name}`
    })
    const done = (keep) => {
      if (tagging !== preset.name) return
      tagging = null
      if (keep) {
        const now = tagsFrom(typed.value, tagsAmong(presets.list()))
        const was = presets.tagsOf(preset.name)
        if (now.join() !== was.join()) presets.tag(preset.name, now)
        const to = called?.value.trim()
        if (to && to !== preset.name) presets.rename(preset.name, to)
      }
      draw()
    }
    const line = h('div.kit-preset-row.kit-preset-tagging', {},
      called ?? h('span.kit-preset-name', {}, preset.name), typed)
    line.addEventListener('keydown', (event) => {
      event.stopPropagation()
      if (event.key === 'Enter') done(true)
      if (event.key === 'Escape') done(false)
    })
    // Going from one of the two to the other is not being done.
    line.addEventListener('focusout', (event) => {
      if (!line.contains(event.relatedTarget)) done(true)
    })
    return line
  }
  const row = (preset) => h('div.kit-preset-row', {
    'data-on': String(preset.name === presets.name)
  },
  h('button.kit-preset-pick', {
    type: 'button',
    onclick: () => presets.load(preset),
    // Only a pointer that is really moving tries a preset: a list
    // redrawn under a still pointer must not change the sound.
    onpointermove: (event) => {
      if (!event.movementX && !event.movementY) return
      if (trying === preset.name) return
      trying = preset.name
      presets.preview(preset)
    }
  },
  h('span.kit-bars', { 'aria-hidden': 'true' },
    fingerprint(params, preset.values).map((value) =>
      h('i', { style: `--at: ${value}` }))),
  h('span.kit-preset-name', {}, preset.name,
    under(preset)),
  h('span.kit-preset-by', {}, preset.by)),
  titled(h('button.kit-preset-star.kit-preset-tag', {
    type: 'button',
    'aria-label': `Tag ${preset.name}`,
    onclick: () => { tagging = preset.name; draw() }
  }, icon('tag')), preset.by === 'Mine' ? 'Name it or tag it' : 'Tag it',
  'Tags narrow this list: press one over it to see only what has it.'),
  // One that holds more than settings is loaded by hand alone.
  presets.opens === null || preset.by === 'Host' || preset.holds
    ? null
    : titled(h('button.kit-preset-star.kit-preset-opens', {
      type: 'button',
      'aria-pressed': String(preset.name === presets.opens),
      'aria-label': `Open new ones with ${preset.name}`,
      onclick: () => presets.open(preset)
    }, icon('home')), 'What a new one opens with',
    'Every new instance of this plugin starts at it. Press again for none.'),
  titled(h('button.kit-preset-star', {
    type: 'button',
    'aria-pressed': String(presets.isStarred(preset.name)),
    'aria-label': `Star ${preset.name}`,
    onclick: () => presets.star(preset.name, !presets.isStarred(preset.name))
  }, icon('star')), 'Star it', 'Keeps it under the star over this list.'),
  preset.by === 'Mine'
    ? titled(h('button.kit-preset-drop', {
      type: 'button',
      'aria-label': `Delete ${preset.name}`,
      onclick: () => presets.remove(preset.name)
    }, icon('close')), 'Delete it',
    'Takes it off the disk. Put back, over the list, has it again.')
    : null)
  const save = () => {
    const name = h('input.kit-find', {
      type: 'text', placeholder: 'Name it, then Enter', 'aria-label': 'Name'
    })
    name.addEventListener('keydown', (event) => {
      event.stopPropagation()
      if (event.key !== 'Enter' && event.key !== 'Escape') return
      naming = null
      if (event.key === 'Enter' && name.value.trim()) {
        presets.save(name.value.trim())
      }
      draw()
    })
    return name
  }
  // The way to more room is put in the bar once it is made, and must
  // outlive the bar being drawn again.
  const widening = () => [...bar.querySelectorAll('.kit-widen')]
  // The starred are shown by the star itself: the bar is full.
  const show = (name) => {
    filter = name
    // The arrows beside the name step through what is shown here.
    if (name !== 'Songs') presets.view = name
    tidying = false
    presets.endPreview()
    if (name === 'Songs') post({ type: 'songs' })
    draw()
  }
  const showing = (name) => {
    const [said, kind] = name === 'Starred'
      ? [icon('star'), '.kit-starred']
      : [name, '']
    const button = pill(said, filter === name, () => show(name), kind)
    button.setAttribute('aria-label', name)
    return helped(button, name, SHOWS[name])
  }
  const now = () => Date.now() / 1000
  const songs = () => ui.store.get().songs
  const takeOut = (ids) => {
    putBack = null
    post({ type: 'songs-remove', ids })
  }
  const pointed = (key, preset) => (event) => {
    if (!event.movementX && !event.movementY) return
    if (trying === key) return
    trying = key
    presets.preview(preset)
  }
  // One kept. This plugin's can be tried and loaded as a preset is;
  // another's says in words what it was doing there.
  const usedRow = (one) => {
    const mine = one.plugin === ui.name && one.values
    const preset = mine && presets.used(one)
    const called = one.name === one.plugin ? one.plugin
      : `${one.name}${one.name.startsWith(one.plugin) ? '' : `, ${one.plugin}`}`
    const said = [
      h('span.kit-song-name', {}, called),
      h('span.kit-song-moved', {}, one.moved ||
        (one.more ? 'With more than its settings' : 'As it starts'))
    ]
    const drop = titled(h('button.kit-preset-drop', {
      type: 'button',
      'aria-label': `Take out ${called} on ${one.channel}, ${one.song}`,
      onclick: () => takeOut([one.id])
    }, icon('close')), 'Take it out', OUT_HELP)
    return h('div.kit-song-row', {
      'data-on': String(Boolean(mine) && preset.name === presets.name)
    }, ...(mine
      ? [h('button.kit-preset-pick.kit-song-pick', {
          type: 'button',
          onclick: () => presets.load(preset),
          onpointermove: pointed(one.id, preset)
        },
        h('span.kit-bars', { 'aria-hidden': 'true' },
          fingerprint(params, preset.values).map((value) =>
            h('i', { style: `--at: ${value}` }))), ...said),
        pill('Keep', false, () => {
          presets.adopt(one)
          filter = 'Mine'
          draw()
        }, '.kit-song-keep', 'Keeps it as a preset of your own.')]
      : [h('div.kit-song-pick', {}, ...said)]), drop)
  }
  const songList = (typed) => {
    const found = songs()
      ? songsBy(songs().list, ui.name, { typed, every })
      : []
    if (!found.length) {
      return [h('p.kit-song-none', {}, !songs()
        ? 'Looking'
        : typed
          ? 'Nothing any song used is called that'
          : 'Nothing yet. Each time a project is saved, what is in it is ' +
            'kept here, by song and channel')]
    }
    return found.flatMap(({ song, at, channels }) => [
      h('div.kit-song-head', {},
        h('b', {}, song),
        h('span', {}, `Saved ${ago(at, now())}`),
        titled(h('button.kit-preset-drop', {
          type: 'button',
          'aria-label': `Take out all shown of ${song}`,
          onclick: () => takeOut(channels.flatMap(({ items }) =>
            items.map((one) => one.id)))
        }, icon('close')), 'Take out all shown', OUT_HELP)),
      ...channels.map(({ channel, items }) => h('div.kit-song-channel', {},
        h('span.kit-song-on', {}, channel),
        h('div', {}, items.map(usedRow))))
    ])
  }
  // What could go, a line each: why, how many, and one press.
  const tidyList = () => {
    const line = (what, count, whose, go) => h('div.kit-song-head', {},
      h('b', {}, what), h('span', {}, `${count} ${whose}`),
      pill('Take out', false, go, '.kit-song-out', OUT_HELP))
    const twice = presets.twice
    const lines = [
      ...tidyOf(songs()?.list ?? [], now()).map(({ what, ids }) =>
        line(what, ids.length, 'from songs, of every plugin',
          () => takeOut(ids))),
      ...(twice.length
        ? [line('The same as another', twice.length, 'of your presets',
            () => {
              const back = presets.removeAll(twice)
              putBack = () => { back(); putBack = null; draw() }
              draw()
            })]
        : [])
    ]
    return lines.length
      ? lines
      : [h('p.kit-song-none', {}, 'Nothing to tidy')]
  }
  const draw = () => {
    const inSongs = filter === 'Songs'
    const hosted = ui.store.get().files != null
    const typed = find.value.trim().toLowerCase()
    find.placeholder = inSongs ? 'Find in songs' : 'Find a preset'
    rows.dataset.view = inSongs ? 'songs' : 'presets'
    const back = putBack ??
      (songs()?.back ? () => post({ type: 'songs-restore' }) : null)
    const top = rows.scrollTop
    if (inSongs) {
      refill(bar,
        find,
        ...['All', 'Mine', 'Starred', 'Songs'].map(showing),
        h('span.kit-space'),
        ...(tidying && back ? [putBackPill(back)] : []),
        ...(tidying
          ? []
          : [pill('Every plugin', every, () => { every = !every; draw() },
              '.kit-every', 'What songs used of every plugin of ours, and ' +
              'not of this one alone.')]),
        pill('Tidy', tidying, () => { tidying = !tidying; draw() },
          '.kit-tidy', 'What could go, a line each: from songs long left, ' +
          'or the same as another. Nothing goes until you say.'),
        ...widening(),
        pill('Done', false, closePanel, '.kit-done'))
      rows.replaceChildren(...(tidying ? tidyList() : songList(typed)))
      rows.scrollTop = top
      return
    }
    const inView = presets.list()
      .filter((p) => presetsIn([p], filter,
        presets.isStarred(p.name) ? [p.name] : []).length)
    // One no longer on anything here narrows to nothing: let it go.
    const among = tagsAmong(inView)
    presets.wanted = presets.wanted.filter((one) => among.includes(one))
    const { wanted } = presets
    const shown = presetsTagged(inView, presets.kindsIn(inView), wanted)
      .filter((one) => [one.name, ...presets.kinds(one)]
        .some((words) => words.toLowerCase().includes(typed)))
    refill(bar,
      find,
      ...['All', 'Mine', 'Starred', ...(hosted ? ['Songs'] : [])].map(showing),
      h('span.kit-space'),
      naming ?? pill('Save as new', false, () => {
        naming = save()
        draw()
        naming.focus()
      }, '.kit-save', 'Keeps the settings as they stand as a preset of ' +
        'your own, under a name you give it.'),
      ...widening(),
      pill('Done', false, closePanel, '.kit-done'))
    const said = presets.unsaved
      ? `${presets.unsaved} could not be saved. Nothing in the folder changed`
      : !shown.length && !typed && filter === 'Starred'
          ? 'Nothing is starred yet. The star beside a preset puts it here'
          : null
    rows.replaceChildren(
      ...(presets.lost
        ? [h('p.kit-preset-lost', { role: 'status' }, presets.lost,
            putBackPill(presets.putBack))]
        : []),
      ...(said ? [h('p.kit-song-none', { role: 'status' }, said)] : []),
      // A list seen whole at a glance is not worth narrowing.
      ...(among.length && (inView.length >= WORTH_NARROWING ||
        wanted.length || inView.some(presets.sorted))
        ? [h('div.kit-tags', { role: 'group', 'aria-label': 'Tags' },
            among.map((one) => pill(one, wanted.includes(one), () => {
              presets.wanted = wanted.includes(one)
                ? wanted.filter((other) => other !== one)
                : [...wanted, one]
              draw()
            }, '', 'Shows only what is tagged with it. Two at once show ' +
              'what has both.')))]
        : []),
      ...shown.map((p) => p.name === tagging ? tagLine(p) : row(p)))
    rows.scrollTop = top
    rows.querySelector('.kit-preset-tags')?.focus()
  }
  find.addEventListener('input', draw)
  find.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape') event.stopPropagation()
  })
  rows.addEventListener('pointerleave', () => {
    trying = null
    presets.endPreview()
  })
  // Redrawn when the list or the one chosen changes, not as values move.
  const listed = () => JSON.stringify([
    presets.name, presets.lost, presets.unsaved, presets.opens,
    presets.list().map((one) =>
      [one.name, one.holds, presets.isStarred(one.name), presets.kinds(one)])])
  const stopSongs = ui.store.on((state, prev) => {
    if (state.songs !== prev.songs && filter === 'Songs') draw()
  })
  let last = listed()
  const stop = presets.on(() => {
    if (!rows.isConnected) return stop()
    if (listed() === last) return
    last = listed()
    draw()
  })
  // Put away with one still being tried: things go back as they were.
  const gone = () => {
    if (rows.isConnected) return
    presets.endPreview()
    stopSongs()
    window.removeEventListener('kit-panel', gone)
  }
  window.addEventListener('kit-panel', gone)
  draw()
  return [bar, rows]
}

// All the settings as they are, to and from the clipboard: into another
// of the same plugin, a message to someone, or back.
const copyPreset = (ui) => {
  clip = ui.presets.words
  navigator.clipboard?.writeText(clip).catch(() => {})
  ui.hint('Copied', 'All the settings as they are now. Paste them into ' +
    `another ${ui.name}, or send them to someone.`)
}

const takePreset = (ui, text) => {
  const why = ui.presets.take(text)
  if (why) ui.hint('Not pasted', why)
}

const pastePreset = async (ui) => {
  const text = await navigator.clipboard?.readText?.().catch(() => null)
  takePreset(ui, text || clip)
}

// What a theme's file says, or null for one of anything else.
export const themeIn = (text) => {
  try {
    const theme = JSON.parse(text)
    const has = theme?.colours && typeof theme.colours === 'object' &&
      typeof theme.name === 'string'
    return has ? theme : null
  } catch { return null }
}

// One let go of on the editor is kept with a person's own and put on, or
// the host says why it is not one. It goes over nothing: one of its name
// there already is said.
const takeTheme = (ui, theme) => {
  if (document.querySelector('.kit-theme-keep')) {
    return ui.hint('Not taken', 'Keep or cancel the theme being made first.')
  }
  making.hear = (msg) => {
    making.hear = () => {}
    if (!msg.saved) return ui.hint('Not taken', stopped(msg.why ?? ''))
    setTheme(msg.saved)
    window.dispatchEvent(new Event('kit-choices'))
    ui.hint(msg.saved, 'Added to your themes, for every plugin of ours.')
  }
  post({ type: 'theme-save', theme, over: null })
}

// A preset's file let go of anywhere on the editor is loaded and not
// saved, and a theme's is kept and put on. No file is ever opened in the
// page's place.
const takesFiles = (ui) => {
  const files = (event) => event.dataTransfer?.types.includes('Files')
  window.addEventListener('dragover', (event) => {
    if (!files(event)) return
    event.preventDefault()
    event.dataTransfer.dropEffect = 'copy'
  })
  window.addEventListener('drop', async (event) => {
    if (!files(event)) return
    event.preventDefault()
    const [file] = event.dataTransfer.files
    // Either is a few thousand letters. What is far longer is neither.
    const text = file && file.size < 1e6 ? await file.text() : null
    const theme = themeIn(text)
    if (theme) takeTheme(ui, theme)
    else takePreset(ui, text)
  })
}

// The name of what is loaded, beside the plugin's own: it opens the
// browser, and wears a dot once the settings are no longer the preset's.
// Beside it are the ways to the one before and the next.
export const presets = (ui) => {
  const name = h('span.kit-preset-at')
  const button = h('button.kit-preset', {
    type: 'button',
    onclick: () => togglePanel('presets', presetBrowser(ui))
  }, name, icon('chevron'))
  const show = () => {
    name.textContent = ui.presets.name
    button.dataset.changed = String(ui.presets.changed)
    const edited = ui.presets.changed ? ', changed' : ''
    button.setAttribute('aria-label',
      `Preset: ${ui.presets.name}${edited}. Open the presets`)
  }
  ui.presets.on(show)
  show()
  button.addEventListener('contextmenu', (event) => {
    event.preventDefault()
    if (ui.presets.words === null) return
    popup([
      ['Copy these settings', 'copy', 'Ctrl C', () => copyPreset(ui)],
      ['Paste settings', 'paste', 'Ctrl V', () => pastePreset(ui)]
    ], [event.clientX, event.clientY])
  })
  button.addEventListener('keydown', (event) => {
    if (!(event.ctrlKey || event.metaKey)) return
    const run = { c: copyPreset, v: pastePreset }[event.key.toLowerCase()]
    if (!run || ui.presets.words === null) return
    event.preventDefault()
    run(ui)
  })
  takesFiles(ui)
  helped(button, 'Presets', 'Every preset there is, yours and the ones it ' +
    'comes with. A dot says the settings are no longer the preset\'s. ' +
    'Right-click to copy the settings or paste them.')
  const stepping = (glyph, label, by) => titled(h('button.kit-preset-step', {
    type: 'button', 'aria-label': label, onclick: () => ui.presets.step(by)
  }, icon(glyph)), label, 'Loads it. One step to undo.')
  // Ahead of the name, so that a longer one never moves them from under
  // the pointer.
  return h('div.kit-preset-box', {},
    stepping('prev', 'The preset before', -1),
    stepping('next', 'The next preset', 1),
    button)
}

// Quality (`docs/quality.md`): how many times the rate a plugin that
// bends the sound runs at, while playing and when a host renders to a
// file, whether its filters are the soonest there are while playing,
// and for a plugin whose full path is not a rate, whether that path is
// played. These are the plugin's own settings, saved with the
// project like any other. The row under them keeps where they stand
// as where every new instance starts, and sets every instance open
// now to match: for this plugin, or for every plugin of ours.
const QUALITY = ['oversampling', 'filters', 'played', 'render']
const QUALITY_NOTES = {
  oversampling: 'While playing',
  filters: 'For playing it live',
  played: 'As rendered is what a file gets',
  render: 'To a file'
}

// A person's standing word on quality, over what every plugin of ours
// is set to and leaving that as it is (`docs/quality.md`,
// "Everywhere"): each one's name, what it is of, what it does, and the
// settings it speaks for.
const RULES = [
  ['renders-best', 'When rendering, everywhere',
    'Every DAP plugin, over what each is set to', 'Best', ['render']],
  ['plays-light', 'While playing, everywhere',
    'The least the processor can do. Never a render', 'Lightest',
    ['oversampling', 'played']],
  ['plays-soon', 'Delay, everywhere',
    'While playing, for playing live', 'Least delay',
    ['filters', 'played']]
]
const AS_SET = 'As each is set'

const ruleRows = (ui) => {
  const { everywhere } = ui.store.get()
  if (!everywhere) return []
  return RULES.map(([name, title, note, on]) => [
    title, note, [AS_SET, on], everywhere[name] ? on : AS_SET,
    (pick) => post({ type: 'rule', name, on: pick === on })
  ])
}

// What is over a setting now, in words, or nothing.
const ruledBy = (ui, key) => {
  const { everywhere } = ui.store.get()
  const rule = RULES.find(([name, , , , keys]) =>
    everywhere?.[name] && keys.includes(key))
  return rule ? `${rule[3]} everywhere holds now` : null
}

const qualityRows = (ui, kept) => {
  const handles = QUALITY.map((key) => ui.p[key]).filter(Boolean)
  if (!handles.length) return []
  const stands = () => handles.map((handle) => handle.plain).join()
  const reaches = { plugin: `For ${ui.name}`, all: 'For every DAP plugin' }
  const keep = (reach) => {
    handles.forEach((handle) => post({
      type: 'default', id: handle.row.id, reach, plain: handle.plain
    }))
    kept.reach = reach
    kept.at = stands()
  }
  // Played as rendered, the rate and the filters are the render's own.
  const isWhole = ui.p.played?.plain === 1 && !ruledBy(ui, 'played')
  const over = (key) => isWhole && ['oversampling', 'filters'].includes(key)
    ? 'As rendered holds now'
    : ruledBy(ui, key)
  const choose = (handle) => [
    handle.row.title, over(handle.row.key) ??
      QUALITY_NOTES[handle.row.key], handle.row.choices,
    handle.row.choices[handle.plain],
    (pick) => handle.set(normOf(handle.row, handle.row.choices.indexOf(pick))),
    // The first of them says whose these are: the rows above are for
    // every plugin, and these are this one's.
    handle === handles[0] ? `${ui.name}, saved with the project` : null,
    handle
  ]
  return [
    ...handles.map(choose),
    ['Keep as default', 'New and open instances',
      Object.values(reaches),
      kept.at === stands() ? reaches[kept.reach] : null,
      (pick) => keep(pick === reaches.all ? 'all' : 'plugin')],
    ...ruleRows(ui)
  ]
}

// What a new instance of this plugin starts with, beside what this one
// follows: `starts` is { id: [controller, whether it is pressed] }.
// Nothing is said while neither has any.
export const startsWith = (learn) => {
  if (!learn?.starts) return null
  const kept = Object.entries(learn.starts)
  const mine = Object.entries(learn.map)
  const same = kept.length === mine.length && kept.every(([id, [cc, press]]) =>
    learn.map[id] === cc && press === !!learn.presses?.includes(Number(id)))
  if (same) {
    return kept.length
      ? { says: 'Starts with these', ways: ['None'] }
      : null
  }
  const keep = mine.length ? ['Keep these'] : []
  return kept.length
    ? { says: 'Starts with others', ways: [...keep, 'Use those', 'None'] }
    : { says: 'Starts with none', ways: keep }
}

const MAPS = {
  'Keep these': 'keep', 'Use those': 'use', 'None': 'drop'
}

const startRows = (ui) => {
  const starts = startsWith(ui.store.get().learn)
  return starts
    ? [[`A new ${ui.name}`, starts.says, starts.ways, null,
        (pick) => post({ type: 'map', to: MAPS[pick] })]]
    : []
}

// The controllers this instance follows, where it can hear any, each
// with the way to let it go.
const boundRows = (ui) => {
  const { learn, params } = ui.store.get()
  if (!learn) return []
  const bound = params.filter((row) => learn.map[row.id] != null)
  const forget = (row) => post({ type: 'forget', id: row.id })
  const oneRow = (row) => {
    const cc = learn.map[row.id]
    const pressed = learn.presses?.includes(row.id)
    // Only a choice can be worked by a press.
    const ways = learn.presses && row.kind === 'list' ? ['Follow', 'Press'] : []
    return [row.title,
      !pressed
        ? `Follows controller ${cc}`
        : `${row.choices.length > 2 ? 'Next' : 'Turns over'} with each press of ${cc}`,
      [...ways, 'Forget'],
      ways.length ? ways[Number(pressed)] : null,
      (pick) => (ways.includes(pick)
        ? post({ type: 'press', id: row.id, on: pick === 'Press' })
        : forget(row))]
  }
  return bound.length
    ? [
        ...bound.map(oneRow),
        ...(bound.length > 1
          ? [['Every one of them', 'Let go of all at once', ['Forget all'], null,
              () => bound.forEach(forget)]]
          : []),
        ...startRows(ui)
      ]
    : [['None yet', 'Right-click any setting and choose Learn a controller',
        [], null], ...startRows(ui)]
}

// The theme that is on, where it is one of a person's own to change:
// how a product's own is made is not told.
const changes = () => themes.find(({ name, made }) =>
  made && name === currentLook()) ?? null

const GLOWS = {
  None: { size: 0, strength: 0 },
  Soft: { size: 12, strength: 0.35 },
  Strong: { size: 24, strength: 0.65 }
}

// A theme made on the page: its colours by the job each does, seen on
// the editor beside the drawer as they are changed, and kept as a file
// of a person's own. The host has the only say in what a theme may be
// (`kit_webui::themes`), so each change is tried there, and what it
// says is drawn or, where words could not be read, told in words while
// the last that could be stays up. `from` is one to go on from.
const makeTheme = (ui, from = null) => {
  const draft = {
    name: from?.name ?? '',
    base: from?.base ?? currentTheme(),
    colours: { ...from?.made.colours },
    glow: from?.made.glow ?? GLOWS.None,
    over: from?.name ?? null,
    rows: true
  }
  const theme = () => ({
    name: draft.name.trim(),
    base: draft.base,
    colours: draft.colours,
    glow: draft.glow
  })
  let again = () => {}
  const says = h('p.kit-theme-says', { role: 'status' })
  const say = (why = '') => {
    says.textContent = why && `${why[0].toUpperCase()}${why.slice(1)}`
    says.hidden = !why
  }
  const attempt = () => post({ type: 'theme-try', theme: theme() })
  // `rows` is whether they are drawn again once the host has answered,
  // which would put a picker away.
  const change = (next, rows = true) => {
    Object.assign(draft, next, { rows })
    attempt()
  }
  const colour = (job, value) => {
    const { [job]: gone, ...rest } = draft.colours
    change({ colours: value ? { ...rest, [job]: value } : rest })
  }
  // What the page draws a job in now, for one the theme leaves to ours.
  const drawn = (name) => colourFrom(
    window.getComputedStyle(document.documentElement).getPropertyValue(name)
  ) ?? '#808080'
  const jobRow = ([job, [title, about, name]]) => {
    const own = draft.colours[job]
    const now = own ?? drawn(name)
    const well = h('input.kit-theme-well', {
      type: 'color', value: now, 'aria-label': `${title}, pick a colour`
    })
    // Seen while the picker is being moved in, and the row is drawn
    // again only when it is left, which would put the picker away.
    well.addEventListener('input', () => change({
      colours: { ...draft.colours, [job]: colourFrom(well.value) }
    }, false))
    well.addEventListener('change', () => again())
    return ownRow(title, about,
      own
        ? pill('Ours', false, () => colour(job, null), '',
            'Gives this colour back to the theme as it came.')
        : null,
      ownValue(now, {
        label: title,
        said: () => draft.colours[job] ?? now,
        typed: (text) => {
          const to = colourFrom(text)
          if (to) colour(job, to)
        }
      }),
      well)
  }
  const named = h('input.kit-find.kit-theme-name', {
    type: 'text',
    placeholder: 'Its name',
    'aria-label': "The theme's name",
    maxlength: LONGEST_THEME
  })
  named.value = draft.name
  named.addEventListener('input', () => { draft.name = named.value })
  named.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') return
    event.stopPropagation()
    if (event.key === 'Enter') keepIt()
  })
  const keepIt = () => (draft.name.trim()
    ? post({ type: 'theme-save', theme: theme(), over: draft.over })
    : (say('give it a name first'), named.focus()))
  const top = () => [
    h('div.kit-theme-keep', {}, named, pill('Keep it', false, keepIt, '',
      'Saves the theme under its name, for every plugin of ours.')),
    says
  ]
  const FINER = Object.keys(THEME_JOBS).slice(-4)
  const jobs = (finer) => Object.entries(THEME_JOBS)
    .filter(([job]) => FINER.includes(job) === finer)
  const tab = (rows) => (redraw) => {
    again = redraw
    return [...top(), ...rows()]
  }
  const sameGlow = (glow) => glow.size === draft.glow.size &&
    glow.strength === draft.glow.strength
  const title = from ? `Change ${from.name}` : 'Make a theme'
  drawer(ui, title, [
    {
      name: 'Colours',
      own: tab(() => [
        ownRow('Starts from', 'For what it does not name',
          ...ownOptions(['Light', 'Dark'].map((base) => [
            base, base.toLowerCase() === draft.base,
            () => change({ base: base.toLowerCase() })]))),
        ...jobs(false).map(jobRow)
      ])
    },
    {
      name: 'Finer',
      own: tab(() => [
        ownRow('Glow', 'Light round what is chosen',
          ...ownOptions(Object.entries(GLOWS).map(([name, glow]) => [
            name, sameGlow(glow), () => change({ glow })]))),
        ...jobs(true).map(jobRow)
      ])
    }
  ], { shut: 'Cancel' })()
  say()
  making.hear = (msg) => {
    if (msg.saved) {
      closePanel()
      setTheme(msg.saved)
      window.dispatchEvent(new Event('kit-choices'))
      return
    }
    say(typeof msg.why === 'string' ? msg.why : '')
    if (!msg.why && aTheme({ ...msg, name: 'x' })) {
      making.look = { name: null, base: msg.base, vars: plainVars(msg.vars) }
      drawTheme()
    }
    if (draft.rows) again()
    draft.rows = false
  }
  // Put away without being kept, the editor is as it was.
  const done = () => {
    if (document.querySelector('.kit-theme-keep')) return
    window.removeEventListener('kit-panel', done)
    making.look = null
    making.hear = () => {}
    drawTheme()
  }
  window.addEventListener('kit-panel', done)
  attempt()
}

// Settings: kept for every plugin of ours, not saved with a song,
// but for a plugin's quality, which is the plugin's own.
const settingsPanel = (ui) => () => {
  const body = h('div.kit-prefs')
  const kept = { reach: null, at: null }
  const title = (text) => text[0].toUpperCase() + text.slice(1)
  let at = 0
  // What is for every plugin, by what it changes, then this plugin's
  // own.
  const tabs = () => [
    ['Look', [
      ...themeRows(ui),
      ...(densities.length < 2
        ? []
        : [['Density', 'How much is shown at once', densities.map(title),
            title(currentDensity()),
            (pick) => setDensity(pick.toLowerCase())]]),
      ...(ui.store.get().full === null
        ? []
        : [
            ['Full screen', 'F11, and Escape to come back', ['Off', 'On'],
              ui.store.get().full ? 'On' : 'Off',
              (pick) => post({ type: 'full', on: pick === 'On' })],
            ['In full screen', 'What the room goes to', PREFS.screen,
              prefs.screen, (pick) => {
                setPref('screen', pick)
                window.dispatchEvent(new Event('kit-screen'))
              }]
          ]),
      ['Motion', 'Whether anything eases', PREFS.motion, prefs.motion,
        (pick) => setPref('motion', pick)],
      ...(ui.stereo.read
        ? [['Stereo readings', 'How far back Alike and Leans look',
            PREFS.back, prefs.back, (pick) => setPref('back', pick)]]
        : []),
      // Only where there is an equaliser to draw it on.
      ...(['eq', 'pre', 'post'].some((set) => ui.p[`${set}1_on`])
        ? [['Before the equaliser', 'A dash where each pitch stood going in',
            PREFS.before, prefs.before, (pick) => {
              setPref('before', pick)
              window.dispatchEvent(new Event('kit-touch'))
            }],
          ['Detail of the sound', 'How narrow its columns are',
            PREFS.grain, prefs.grain, (pick) => {
              setPref('grain', pick)
              window.dispatchEvent(new Event('kit-touch'))
            }],
          ['Pace of the sound', 'How quickly they go to where it is',
            PREFS.pace, prefs.pace, (pick) => {
              setPref('pace', pick)
              window.dispatchEvent(new Event('kit-touch'))
            }],
          ['Slope of the sound', 'How much each octave of it is lifted',
            PREFS.leans, prefs.leans, (pick) => {
              setPref('leans', pick)
              window.dispatchEvent(new Event('kit-touch'))
            }],
          ['Depth of the sound', 'How far down it is drawn',
            PREFS.deep, prefs.deep, (pick) => {
              setPref('deep', pick)
              window.dispatchEvent(new Event('kit-touch'))
            }],
          ['Lowest notes', 'Fine tells two a tone apart, a second later',
            PREFS.lows, prefs.lows, (pick) => setPref('lows', pick)],
          ['Parts of the sound', 'The first as columns, the second dashed',
            PREFS.parts, prefs.parts, (pick) => setPref('parts', pick)],
          ['Piano', 'The keys along the bottom of it', PREFS.piano,
            prefs.piano, (pick) => {
              setPref('piano', pick)
              window.dispatchEvent(new Event('kit-touch'))
            }]]
        : []),
      ...(ui.shown.used
        ? [['Levels drawn', 'What a picture of a limiter is of', PREFS.shown,
            prefs.shown, (pick) => {
              setPref('shown', pick)
              window.dispatchEvent(new Event('kit-touch'))
            }],
          ['What was taken', 'What hangs from the ceiling there',
            PREFS.taken, prefs.taken, (pick) => {
              setPref('taken', pick)
              window.dispatchEvent(new Event('kit-touch'))
            }]]
        : []),
      ...(ui.shown.hasLoud
        ? [['Loudness', 'The lane for it under the ceiling', PREFS.loud,
            prefs.loud, (pick) => {
              setPref('loud', pick)
              window.dispatchEvent(new Event('kit-touch'))
            }]]
        : [])
    ]],
    ['Feel', [
      ['Peak hold', 'How long a peak stays lit', PREFS.hold, prefs.hold,
        (pick) => setPref('hold', pick)],
      ['Meter fall', 'How fast a bar comes down', PREFS.fall, prefs.fall,
        (pick) => setPref('fall', pick)],
      ['Fine moves', 'Hold Shift, or always', PREFS.fine, prefs.fine,
        (pick) => setPref('fine', pick)]
    ]],
    // Only where there is somewhere to keep them.
    ['Songs', ui.store.get().files ? songRows(ui) : []],
    ['Controllers', boundRows(ui)],
    ['Instances', [
      ['Every instance', 'See and set all that are open', ['Open'], null,
        () => openOthers(ui)]
    ]],
    [ui.name, qualityRows(ui, kept)]
  ].filter(([, rows]) => rows.length)
  // Theme files that were left out, each with why, and where they go.
  const left = () => (tabs()[at][0] !== 'Look' || !themesLeft.folder
    ? []
    : [h('div.kit-themes-left', {},
        ...themesLeft.refused.map(({ file, why }) =>
          h('span', {}, h('b', {}, file), ` was left out: ${why}`)),
        h('span.kit-themes-where', {},
          h('span', {}, `Your own themes go in ${themesLeft.folder}`),
          h('span.kit-themes-do', {},
            pill(changes() ? `Change ${changes().name}` : 'Make a theme',
              false, () => makeTheme(ui, changes()), '',
              'A theme of your own, colour by colour, seen as you choose.'),
            pill('Open the folder', false,
              () => post({ type: 'themes-open' }), '',
              'Where theme files go. One put there is offered here at once.'
            ))))])
  const strip = helpedTabs(h('div.kit-drawer-tabs', { role: 'tablist' }))
  const draw = () => {
    at = Math.min(at, tabs().length - 1)
    strip.replaceChildren(...tabs().map(([name], i) =>
      h('button.kit-drawer-tab', {
        type: 'button',
        role: 'tab',
        'aria-selected': String(i === at),
        onclick: () => {
          at = i
          draw()
        }
      }, name)))
    body.replaceChildren(...tabs()[at][1].flatMap(
      ([name, note, options, now, pick, head, handle]) => [
        head ? h('div.kit-prefs-head', {}, head) : null,
        row(name, note, options, now, pick, handle)
      ].filter(Boolean)), ...left())
  }
  const row = (name, note, options, now, pick, handle) =>
    helped(h('div.kit-prefs-row', {
      'data-setting': name.toLowerCase().replaceAll(' ', '-'),
      // One that is a setting has a setting's menu.
      oncontextmenu: (event) => {
        if (!handle) return
        event.preventDefault()
        settingMenu(handle, null, ui, [event.clientX, event.clientY])
      }
    },
    h('span.kit-prefs-name', {}, name, h('small', {}, note)),
    h('div.kit-options', { role: 'group', 'aria-label': name },
      options.map((option) => pill(option, option === now, () => {
        pick(option)
        draw()
      })))), name, () => handle?.row.about || note || SETS)
  draw()
  // So does one changed from its menu, by the host, or by an undo.
  const stands = () => qualityRows(ui, kept).map((row) => row[3]).join()
  let stood = stands()
  const stop = ui.store.on(() => {
    if (!body.isConnected) return stop()
    if (stands() === stood) return
    stood = stands()
    draw()
  })
  // A choice made in another editor shows here while this is open.
  const follow = () => (body.isConnected
    ? draw()
    : window.removeEventListener('kit-choices', follow))
  window.addEventListener('kit-choices', follow)
  // So does a controller learned or let go, and the whole screen.
  const off = ui.store.on((state, prev) => {
    if (['learn', 'full', 'everywhere'].every((it) => state[it] === prev[it])) return
    if (body.isConnected) draw()
    else off?.()
  })
  return [
    h('div.kit-panel-bar', {},
      h('b.kit-panel-title', {}, 'Settings'),
      h('span.kit-about', {}, `${ui.name} ${ui.build}`),
      h('span.kit-space'),
      pill('Done', false, closePanel, '.kit-done')),
    strip,
    body
  ]
}

// The plugin's own bypass, where the spec has a setting with the key
// `bypass`: filled when the plugin is on, hollow when it is bypassed.
const power = (ui) => {
  const handle = ui.p.bypass
  if (!handle) return null
  const button = tool('power', 'power', '', () =>
    handle.set(handle.value > 0.5 ? 0 : 1),
  'The same bypass as your host\'s own button. It fades, so it does not click.')
  const show = () => {
    const on = handle.value <= 0.5
    button.setAttribute('aria-pressed', on)
    button.say(on ? 'On. Press to bypass' : 'Bypassed. Press to turn on')
    document.documentElement.dataset.bypassed = String(!on)
  }
  handle.on(show)
  show()
  return linkable(ui, button, 'Bypass', [handle])
}

// A tool or a button that stands for settings. One has the menu any
// setting has; for several, a right-click links them. It says so while
// any of them is linked.
const linkable = (ui, button, title, handles) => {
  const [one] = handles
  if (handles.length === 1) {
    button.addEventListener('contextmenu', (event) => {
      if (event.defaultPrevented) return
      event.preventDefault()
      settingMenu(one, null, ui, [event.clientX, event.clientY])
    })
    marked(button, one, ui)
    return button
  }
  button.addEventListener('contextmenu', (event) => {
    event.preventDefault()
    const item = linkItem(ui, title, handles)
    if (item) popup([item], [event.clientX, event.clientY])
  })
  const rows = handles.map((handle) => handle.row)
  const show = () => button.toggleAttribute('data-linked',
    linkedTo(ui.store.get().links, rows).length > 0)
  ui.store.on((state, prev) => { if (state.links !== prev.links) show() })
  show()
  return button
}

// Level matching, where the spec has a setting with the key `match`:
// pressed in when the level going out is held to the level coming in.
const matcher = (ui) => {
  const handle = ui.p.match
  if (!handle) return null
  const button = tool('match', 'match', '', () =>
    handle.set(handle.value > 0.5 ? 0 : 1),
  'So a change is heard as tone, not as louder. Output still works on top.')
  const show = () => {
    const on = handle.value > 0.5
    button.setAttribute('aria-pressed', on)
    button.say(on
      ? 'Level matched to what comes in. Press to stop'
      : 'Match how loud it goes out to how loud it came in')
  }
  handle.on(show)
  show()
  return hinted(linkable(ui, button, 'Match', [handle]), ui, handle, false)
}

// Help: while it is on, names are underlined and the foot of the
// sheet says more: what a setting does, its range and where it rests.
const helpSwitch = () => {
  const root = document.documentElement
  const button = tool('help', 'help', 'Help', () => {
    hideTip()
    root.dataset.help = String(root.dataset.help !== 'true')
    show()
  }, 'Says what each thing does as you point at it. It stays on ' +
    'until you press this again.')
  const show = () => {
    const on = root.dataset.help === 'true'
    button.setAttribute('aria-pressed', on)
    button.say(on ? 'Help is on. Press to turn it off' : 'Help')
  }
  show()
  return button
}

// What help adds about a setting: its range and its resting place.
export const helpFor = (row) => {
  if (!row) return ''
  if (row.kind === 'list' && !isRun(row)) {
    return ` One of ${row.choices.join(', ')}.`
  }
  if (row.kind !== 'range' && !isRun(row)) return ''
  return ` From ${describe(row, 0)} to ${describe(row, 1)}. ` +
    `Rests at ${describe(row, row.default)}.`
}

// ---- settings in groups: a tab each, with a small chart of its values

// `list` is [{ name, handles }]. Every group's values show in its tab
// as bars, so nothing is hidden by being on another tab. `render` may
// give several controls for one handle, in a row. `shown` is told the
// name of the one that is shown, the first one too.
// Where not every setting of a group is always there to be set, `uses`
// is given its handles and gives back those that are, in the order they
// are to stand in, and `on` is the handles that it goes by.
export const groups = (ui, list, opts = {}) => {
  const render = opts.render ?? ((handle) => control(handle, { ui }))
  const uses = opts.uses ?? ((handles) => handles.slice(0, 6))
  let at = opts.start ?? 0
  const body = h('div.kit-values', { role: 'tabpanel' })
  const made = list.map((group) =>
    group.handles.map((handle) => [handle, [render(handle)].flat()]))
  const panels = made.map((group) => group.flatMap(([, els]) => els))
  // Those not in use are out of sight, and the rest stand in the order
  // they are used in, wherever they are on the page. A number that comes
  // into sight could not be measured before, so it is then.
  const lay = () => {
    const els = panels.flat()
    const shown = () => els.map((el) => el.hidden).join()
    const before = shown()
    made.forEach((group, i) => {
      const used = uses(list[i].handles)
      group.forEach(([handle, els]) => els.forEach((el) => {
        const place = used.indexOf(handle)
        el.hidden = place < 0
        el.style.order = Math.max(0, place)
      }))
    })
    if (shown() !== before) window.dispatchEvent(new Event('kit-panel'))
  }
  const tabs = list.map((group, i) => {
    const bars = h('span.kit-bars', { 'aria-hidden': 'true' })
    const draw = () => {
      const charted = uses(group.handles)
      if (bars.children.length !== charted.length) {
        bars.replaceChildren(...charted.map(() => h('i')))
        bars.dataset.many = charted.length > 6
      }
      charted.forEach((handle, n) =>
        bars.children[n].style.setProperty('--at', handle.value))
    }
    new Set([...group.handles, ...opts.on ?? []])
      .forEach((handle) => handle.on(draw))
    draw()
    return h('button.kit-tab', {
      type: 'button', role: 'tab', onclick: () => { at = i; show() }
    }, bars, h('span', {}, group.name))
  })
  if (opts.uses) {
    opts.on?.forEach((handle) => handle.on(lay))
    lay()
  }
  const show = () => {
    tabs.forEach((tab, i) => tab.setAttribute('aria-selected', i === at))
    body.replaceChildren(...panels[at])
    opts.shown?.(list[at].name)
    // What was not on the page could not be measured, so it is now.
    window.dispatchEvent(new Event('kit-panel'))
  }
  show()
  return [helpedTabs(h('div.kit-tabs', { role: 'tablist' }, tabs)), body]
}

// ---- the fader: used sparingly, where a level is ridden

// A line as wide as the meter's and a cap that carries the number.
// With `opts.meter`, a meter's handle, the line is that meter: the
// level plays on it in the same segments while the cap sets the gain.
export const fader = (handle, opts = {}) => {
  const cap = h('output.kit-fader-cap')
  const lit = opts.meter
    ? ZONES.map(({ name }) => h(`i.kit-segment.kit-zone-${name}`))
    : [h('i.kit-fader-fill')]
  const kind = opts.meter ? '.kit-fader-meter' : ''
  const track = h(`div.kit-fader-track${kind}`, {
    tabindex: 0,
    role: 'slider',
    'aria-orientation': 'vertical',
    'aria-label': handle.row.title
  }, h('div.kit-fader-line', {}, lit), cap)
  const type = typeOver(cap, handle, () => show())
  // The line under it goes back to where it rests; the number is typed.
  cap.addEventListener('dblclick', (event) => {
    event.stopPropagation()
    type()
  })
  const el = shell(handle, 'fader', { ...opts, type }, track,
    h('span.kit-title', {}, opts.title ?? handle.row.short))
  const show = () => {
    track.style.setProperty('--at', handle.value)
    if (!cap.dataset.editing) cap.textContent = parts(handle.text)[0]
    track.setAttribute('aria-valuetext', handle.text)
  }
  handle.on(show)
  show()
  if (opts.meter) {
    const level = () => zoneFills(opts.meter.value).forEach((fill, i) =>
      lit[i].style.setProperty('--fill', String(Number(fill.toFixed(3)))))
    opts.meter.on(level)
    level()
  }
  adjustable(track, handle, el, opts.ui, { upright: true, type })
  return el
}

// ---- the slider: for a setting that is felt and not read

// A line and a round thumb, with a word at each end where the ends
// have names (`opts.from`, `opts.to`). At rest it shows no number: a
// setting whose number is worth reading is a value, which is the rule
// (docs/design.md, "The controls"). This is for the few that are a
// leaning between two things. Under the pointer, held, or with the
// keyboard on it, its number is beside its name and is typed over as
// any other is.
// The line and its thumb alone. `mark()` is the control that wears
// the purple while it is moved, asked for when it is: it is made
// after its track.
const sliderTrack = (handle, mark, ui, type) => {
  const track = h('div.kit-slider-track', {
    tabindex: 0,
    role: 'slider',
    'aria-orientation': 'horizontal',
    'aria-label': handle.row.title
  }, h('div.kit-slider-line', {}, h('i.kit-slider-fill')),
  h('i.kit-slider-thumb'))
  const show = () => {
    track.style.setProperty('--at', handle.value)
    track.setAttribute('aria-valuetext', handle.text)
  }
  handle.on(show)
  show()
  adjustable(track, handle, { get dataset () { return mark().dataset } }, ui,
    { type })
  return track
}

export const slider = (handle, opts = {}) => {
  const end = (word) => (word ? [h('span.kit-slider-end', {}, word)] : [])
  const said = h('output.kit-slider-said', { 'aria-hidden': 'true' })
  const show = () => {
    if (!said.dataset.editing) said.textContent = handle.text
  }
  const type = typeOver(said, handle, show)
  said.addEventListener('dblclick', () => type())
  handle.on(show)
  show()
  const track = sliderTrack(handle, () => el, opts.ui, type)
  const el = shell(handle, 'slider', { ...opts, type },
    h('div.kit-slider-head', {},
      h('span.kit-title', {}, opts.title ?? handle.row.short), said),
    h('div.kit-slider-row', {}, ...end(opts.from), track, ...end(opts.to)))
  return el
}

// ---- settings in rows, and a drawer of a product's own

// Many settings, one to a row: its name, a line on what it does where
// it has one, and the setting. A range is a line with a thumb and its
// value in words beside it; a choice of two or three is pills; a
// longer one opens a list, but for a long one of numbers, which is as a
// range is. For a drawer, where there are more settings
// than a sheet of large numbers could hold.
const rowControl = (handle, ui, el, said) => {
  const { row } = handle
  if (row.kind !== 'list' || isRun(row)) {
    const show = () => {
      if (!said.dataset.editing) said.textContent = handle.text
    }
    const type = typeOver(said, handle, show)
    said.addEventListener('dblclick', () => type())
    handle.on(show)
    show()
    return [sliderTrack(handle, el, ui, type), said]
  }
  const last = row.choices.length - 1
  const at = () => Math.round(handle.value * last)
  if (last < 3) {
    const pills = row.choices.map((name, i) =>
      pill(name, false, () => handle.set(i / last)))
    const show = () => pills.forEach((one, i) =>
      one.setAttribute('aria-pressed', String(i === at())))
    handle.on(show)
    show()
    return [h('div.kit-options', { role: 'group', 'aria-label': row.title },
      pills)]
  }
  const button = h('button.kit-row-pick', {
    type: 'button',
    'aria-haspopup': 'menu',
    'aria-label': row.title,
    onclick: () => {
      const box = button.getBoundingClientRect()
      popup(row.choices.map((name, i) => [
        name, i === at() ? 'chosen' : 'blank', '', () => handle.set(i / last)
      ]), [box.left, box.bottom + 4])
    }
  })
  const show = () => { button.textContent = handle.text }
  handle.on(show)
  show()
  return [button]
}

// Settings one to a row. One that has been moved from where the preset
// put it has a dot by its name, which puts it back.
export const rows = (ui, handles) => {
  const backs = new Map()
  const back = (handle) => {
    const button = h('button.kit-row-back', {
      type: 'button',
      hidden: true,
      onclick: () => {
        const away = ui.presets.away.find(([i]) => i === handle.index)
        if (away) handle.set(away[1])
      }
    })
    tipped(button, () => ({ title: button.getAttribute('aria-label') }))
    backs.set(handle.index, { button, row: handle.row })
    return button
  }
  const show = () => {
    const moved = new Map(ui.presets.away)
    backs.forEach(({ button, row }, index) => {
      button.hidden = !moved.has(index)
      if (button.hidden) return
      button.setAttribute('aria-label', `Changed. Back to ` +
        `${describe(row, moved.get(index))}, as ${ui.presets.name} has it`)
    })
  }
  const all = h('div.kit-prefs.kit-rows', {}, handles.map((handle) => {
    const said = h('output.kit-row-value')
    const el = h('div.kit-prefs-row.kit-control', {
      'data-key': handle.row.key, 'data-id': handle.row.id
    }, h('span.kit-prefs-name', {},
      h('span.kit-row-title', {},
        h('span.kit-row-name', {}, handle.row.title),
        handle.own ? null : back(handle)),
      handle.row.about ? h('small', {}, handle.row.about) : null),
    ...rowControl(handle, ui, () => el, said))
    const type = handle.row.kind === 'list'
      ? undefined
      : typeOver(said, handle, () => { said.textContent = handle.text })
    settled(el, handle, ui, { type })
    return hinted(el, ui, handle)
  }))
  const off = ui.presets.on(() => {
    if (all.isConnected) show()
    else off()
  })
  show()
  return all
}

// A row of a product's own, for what is neither a setting nor the
// host's: it looks as a setting's row does, and what it holds is the
// product's to make. `ownOptions` is a choice as pills, each [name,
// chosen, press], and `ownValue` is words where a value would be.
// `typed`, if given, is told what a person types over them, by a
// double click, Enter or the first digit; the words are then what the
// product makes of it, `said()`.
export const ownRow = (title, about, ...controls) => {
  const row = h('div.kit-prefs-row', { 'data-own': title },
    h('span.kit-prefs-name', {}, title, about ? h('small', {}, about) : null),
    ...controls)
  return about ? helped(row, title, about) : row
}

// Rows of a product's own where there is no drawer round them, as on
// a task's sheet: they look there as they do in a drawer.
export const ownRows = (...rows) =>
  h('div.kit-prefs.kit-rows.kit-own.kit-own-rows', {}, rows)

export const ownOptions = (items) => items.map(([name, on, press, about]) =>
  pill(name, on, press, '', about))

export const ownValue = (words, { typed, said = () => words, label } = {}) => {
  const out = h('output.kit-row-value', {}, words)
  if (!typed) return out
  const edit = overwrite(out, {
    label: label ?? words,
    text: said,
    keep: typed,
    show: () => { out.textContent = said() }
  })
  out.tabIndex = 0
  out.setAttribute('role', 'button')
  out.setAttribute('aria-label', `${label ?? ''} ${words}, type over it`.trim())
  out.addEventListener('dblclick', () => edit())
  out.addEventListener('keydown', (event) => {
    if (event.target !== out || event.ctrlKey || event.metaKey) return
    const first = /^[\d.+-]$/.test(event.key)
    if (event.key !== 'Enter' && !first) return
    event.preventDefault()
    edit(first ? event.key : undefined)
  })
  return out
}

// A list of things of a product's own to pick one from (its takes,
// its scales): `items` are [title, about, chosen, press, end, more],
// `end` being a word or two at the row's far side and `more` what
// else can be done to the row, each [name, run, key]: a button at
// the row's end opens them as a list, and `key` (Delete, F2) does
// one from the row itself. One row holds the keyboard's place, the
// chosen one; the arrows, Home and End walk from it, right goes to
// the row's buttons and left comes back, and Enter or Space picks.
// With nothing in it, it says `empty` and is no list. Rows are known
// by their titles, so no two may have the same.
// `favourites` (`ui.favourites('takes')`) puts a star on every row and
// those starred first, by their titles. One starred stays where it is
// until the list is next drawn, so no row moves from under a pointer.
// And, each only where it is given:
// - `hear(title)` is called as a row is pointed at and `quiet()` once
//   none is, or one is picked, or the list goes.
// - `rename(title, to)` has a row named where it stands, by F2 or from
//   its button. It gives back false to refuse the name.
// - `tags(title)` are the words a row is narrowed by, in a line over the
//   list, and `tag(title, tags)` has a person write them.
// - `several`, each [name, run(titles), key], is what can be done to
//   many: picked with Ctrl or Shift as files are.
// - `out(title)` is called as a row is dragged off, for the product to
//   have its side drag a file (`kit::Ask::Drag`).
// `kept` is an object the product makes once and gives each time, so
// that what is picked and narrowed to outlives the list being drawn.
export const ownList = (given, opts = {}) => {
  const { empty = '', label = '', favourites, kept = {}, several } = opts
  if (!given.length) return h('p.kit-own-none', {}, empty)
  const tagsOf = (title) => opts.tags?.(title) ?? []
  const known = [...new Set(given.flatMap(([title]) => tagsOf(title)))]
    .sort((a, b) => a.localeCompare(b))
  const titles = new Set(given.map(([title]) => title))
  kept.wanted = (kept.wanted ?? []).filter((one) => known.includes(one))
  kept.picked = new Set([...kept.picked ?? []].filter((it) => titles.has(it)))
  const shown = () => {
    const first = ([title]) => (favourites?.has(title) ? 0 : 1)
    return given.filter(([title]) =>
      kept.wanted.every((one) => tagsOf(title).includes(one)))
      .sort((a, b) => first(a) - first(b))
  }
  let items = shown()
  let place = Math.max(0, items.findIndex(([, , on]) => on))
  // Where a run of picked rows is measured from.
  let anchor = null
  let typing = null
  let [from, to] = [0, 0]
  const heard = hearing(kept, opts)
  const list = h('div.kit-own-list', {
    role: 'listbox',
    'aria-label': label,
    'aria-multiselectable': several ? 'true' : null
  })
  helped(list, label, opts.about ?? 'Press one to choose it. The arrow ' +
    'keys go through them.')
  const long = () => items.length > LONG

  // ---- what is done to rows

  const pickTo = (at, { ctrlKey, shiftKey }) => {
    const [title] = items[at]
    const start = Math.max(0, items.findIndex(([it]) => it === anchor))
    if (shiftKey) {
      const run = items.slice(Math.min(start, at), Math.max(start, at) + 1)
      kept.picked = new Set(run.map(([it]) => it))
    } else if (ctrlKey) {
      if (!kept.picked.delete(title)) kept.picked.add(title)
      anchor = title
    }
    draw()
  }
  const unpick = () => {
    kept.picked = new Set()
    draw()
  }
  const doToAll = (run) => {
    const all = items.map(([title]) => title).filter((it) => kept.picked.has(it))
    kept.picked = new Set()
    draw()
    run(all)
  }
  const type = (title, kind) => {
    place = items.findIndex(([it]) => it === title)
    typing = { title, kind }
    draw()
    const field = list.querySelector('.kit-own-typing')
    field.focus()
    field.select()
  }
  const typed = (words) => {
    const { title, kind } = typing
    const said = words.trim()
    typing = null
    draw()
    show(place)
    if (kind === 'tags') return opts.tag(title, tagsFrom(said, known))
    if (!said || said === title) return
    if (opts.rename(title, said) !== false) return
    type(title, kind)
    const field = list.querySelector('.kit-own-typing')
    field.value = words
    field.setAttribute('aria-invalid', 'true')
  }
  const all = (title, more = []) => [
    opts.rename ? ['Rename', () => type(title, 'name'), 'F2'] : null,
    opts.tag ? ['Tags', () => type(title, 'tags')] : null,
    ...more
  ].filter(Boolean)

  // ---- a row

  const star = (title) => {
    const el = h('button.kit-own-star', {
      type: 'button',
      tabindex: -1,
      onclick: () => {
        favourites.set(title, !favourites.has(title))
        say()
      }
    }, icon('star'))
    const say = () => {
      const on = favourites.has(title)
      el.setAttribute('aria-pressed', String(on))
      el.setAttribute('aria-label', on
        ? `Take ${title} out of your favourites`
        : `Put ${title} in your favourites`)
    }
    say()
    return titled(el, 'Favourite', 'Keeps it where your favourites are.')
  }
  const offered = (title, more) => titled(h('button.kit-own-more', {
    type: 'button',
    tabindex: -1,
    'aria-haspopup': 'menu',
    'aria-label': `More for ${title}`,
    onclick: (event) => {
      const box = event.currentTarget.getBoundingClientRect()
      popup(more.map(([name, run, key]) => [name, 'blank', key ?? '', run]),
        [box.left, box.bottom + 4])
    }
  }, icon('more')), 'More', 'What else can be done with it.')
  const field = ({ title, kind }) => {
    const tags = kind === 'tags'
    const el = h('input.kit-find.kit-own-typing', {
      type: 'text',
      value: tags ? tagsOf(title).join(', ') : title,
      placeholder: tags ? 'Tags, with commas between' : '',
      'aria-label': tags ? `Tags for ${title}` : `Name of ${title}`
    })
    el.addEventListener('keydown', (event) => {
      event.stopPropagation()
      if (event.key === 'Enter') typed(el.value)
      if (event.key !== 'Escape') return
      typing = null
      draw()
      show(place)
    })
    // Going elsewhere keeps what was typed, unless it was refused.
    el.addEventListener('blur', () => {
      if (typing?.title !== title || !el.isConnected) return
      if (el.getAttribute('aria-invalid') !== 'true') return typed(el.value)
      typing = null
      draw()
    })
    return h('div.kit-own-line', { role: 'presentation' }, el)
  }
  const line = ([title, about, on, press, end, more], at) => {
    if (typing?.title === title) return field(typing)
    const does = all(title, more)
    let down = null
    let off = false
    const item = h('button.kit-own-item', {
      type: 'button',
      role: 'option',
      'data-at': at,
      'aria-selected': String(Boolean(on)),
      'aria-checked': several ? String(kept.picked.has(title)) : null,
      'aria-posinset': long() ? at + 1 : null,
      'aria-setsize': long() ? items.length : null,
      tabindex: at === place ? 0 : -1,
      onclick: (event) => {
        if (off) return
        place = at
        if (several && (event.ctrlKey || event.metaKey || event.shiftKey)) {
          return pickTo(at, {
            ctrlKey: event.ctrlKey || event.metaKey, shiftKey: event.shiftKey
          })
        }
        anchor = title
        if (kept.picked.size) unpick()
        heard.stop()
        press()
      },
      onpointerdown: (event) => {
        off = false
        down = [event.clientX, event.clientY]
      },
      onpointermove: (event) => {
        if (!event.buttons) return heard.at(title, event)
        if (!opts.out || off || !down) return
        const far = Math.hypot(event.clientX - down[0], event.clientY - down[1])
        if (far < DRAGGED_OFF) return
        off = true
        heard.stop()
        opts.out(title)
      }
    },
    h('span.kit-own-item-name', {},
      h('b', {}, title), about ? h('small', {}, about) : null),
    end ? h('span.kit-own-item-end', {}, end) : null)
    return h('div.kit-own-line', { role: 'presentation' }, item,
      favourites ? star(title) : null,
      does.length ? offered(title, does) : null)
  }

  // ---- what of it is drawn: all, or of a long one what is in sight

  const scroller = () => {
    for (let el = list.parentElement; el; el = el.parentElement) {
      if (/auto|scroll/.test(getComputedStyle(el).overflowY)) return el
    }
    return null
  }
  const stepOf = () => {
    const [a, b] = list.children
    return b ? b.offsetTop - a.offsetTop : 0
  }
  // The scroller's top and height in rows of the list.
  const sight = (view) => {
    const [step, box] = [stepOf(), list.getBoundingClientRect()]
    if (!step || !box.height) return null
    const zoom = box.height / list.offsetHeight
    const top = (view.getBoundingClientRect().top - box.top) / zoom
    return { step, top: top / step, rows: view.clientHeight / step }
  }
  const spanOf = () => {
    if (!long()) return [0, items.length]
    const view = list.isConnected && scroller()
    const seen = view && sight(view)
    if (!seen) return [0, SPARE * 2]
    const start = Math.floor(seen.top) - SPARE
    const most = items.length - 1
    return [Math.max(0, Math.min(start, most)),
      Math.max(1, Math.min(start + Math.ceil(seen.rows) + SPARE * 2, items.length))]
  }
  const draw = () => {
    // Asked of the rows there are, before they go.
    const span = spanOf()
    const inside = list.contains(document.activeElement)
    ;[from, to] = span
    list.toggleAttribute('data-long', long())
    list.style.setProperty('--before', from)
    list.style.setProperty('--after', items.length - to)
    list.replaceChildren(...items.slice(from, to)
      .map((item, i) => line(item, from + i)))
    // Its place may be on a row that is not drawn: the list has it.
    const drawn = place >= from && place < to
    list.tabIndex = drawn ? -1 : 0
    if (inside) (rowAt(place) ?? list).focus({ preventScroll: true })
    say()
  }
  const rowAt = (at) => list.querySelector(`.kit-own-item[data-at="${at}"]`)
  // The keyboard on the row at `at`, brought into sight if it is not.
  const show = (at) => {
    place = Math.max(0, Math.min(items.length - 1, at))
    const view = long() && scroller()
    const seen = view && sight(view)
    if (seen) {
      const by = place < seen.top ? place - seen.top
        : Math.max(0, place + 1 - seen.top - seen.rows)
      view.scrollTop += by * seen.step
      if (by || !rowAt(place)) draw()
    }
    list.querySelector('[tabindex="0"]')?.setAttribute('tabindex', -1)
    const row = rowAt(place)
    row?.setAttribute('tabindex', 0)
    row?.focus()
  }
  // Told where it stands once it is on the page, and as that changes.
  const watch = () => {
    let view = null
    const moved = () => {
      if (!list.isConnected) return gone()
      const [start, end] = spanOf()
      const enough = start >= from - SPARE / 2 && start <= from + SPARE / 2 &&
        end <= to + SPARE / 2
      if (long() && !typing && !enough) draw()
    }
    const sized = new ResizeObserver(() => {
      if (!list.isConnected) return gone()
      if (!view) {
        view = scroller()
        view?.addEventListener('scroll', moved)
        if (view) sized.observe(view)
      }
      moved()
    })
    const gone = () => {
      view?.removeEventListener('scroll', moved)
      sized.disconnect()
    }
    sized.observe(list)
  }

  // ---- the line of tags over it, and what can be done to those picked

  const tagsLine = known.length ? h('div.kit-tags.kit-own-tags') : null
  const bar = several ? h('div.kit-own-several') : null
  const narrow = (one) => {
    kept.wanted = kept.wanted.includes(one)
      ? kept.wanted.filter((it) => it !== one)
      : [...kept.wanted, one]
    items = shown()
    place = Math.max(0, items.findIndex(([, , on]) => on))
    draw()
  }
  const say = () => {
    // Only the tags that would leave something, and those narrowed to.
    const left = new Set(items.flatMap(([title]) => tagsOf(title)))
    tagsLine?.replaceChildren(...known.filter((one) => left.has(one))
      .map((one) => pill(one, kept.wanted.includes(one), () => narrow(one), '',
        'Shows only what is tagged with it.')))
    if (!bar) return
    const many = kept.picked.size
    bar.toggleAttribute('hidden', !many)
    bar.replaceChildren(...many
      ? [h('span', { role: 'status' }, `${many} picked`),
          h('span.kit-space'),
          ...several.map(([name, run]) => pill(name, false, () => doToAll(run),
            '', 'Does it to every one that is picked.')),
          pill('None', false, unpick, '', 'Picks none of them.')]
      : [])
  }

  // ---- the keyboard

  const STEP = {
    ArrowUp: (at) => at - 1,
    ArrowDown: (at) => at + 1,
    Home: () => 0,
    End: () => items.length - 1
  }
  list.addEventListener('keydown', (event) => {
    const { key } = event
    const held = document.activeElement
    const row = rowAt(place)
    const across = [...row?.parentElement.children ?? []]
    const side = { ArrowLeft: -1, ArrowRight: 1 }[key]
    if (side) return across[across.indexOf(held) + side]?.focus()
    if (held !== row && held !== list) return
    // Picked here and not left to the button, so that it is one pick
    // however the key reached the page.
    if (key === 'Enter' || key === ' ') {
      event.preventDefault()
      if (several && event.ctrlKey) return pickTo(place, event)
      return row?.click()
    }
    if (kept.picked.size && key === 'Escape') {
      event.stopPropagation()
      return unpick()
    }
    if (several && key.toLowerCase() === 'a' && (event.ctrlKey || event.metaKey)) {
      event.preventDefault()
      kept.picked = new Set(items.map(([title]) => title))
      return draw()
    }
    const [title, , , , , more] = items[place]
    const many = kept.picked.size && several.find(([, , one]) => one === key)
    const does = all(title, more).find(([, , one]) => one === key)
    if (many || does) {
      event.preventDefault()
      return many ? doToAll(many[1]) : does[1]()
    }
    if (!STEP[key]) return
    event.preventDefault()
    if (several && event.shiftKey && !kept.picked.size) anchor = title
    show(STEP[key](place))
    if (several && event.shiftKey) pickTo(place, event)
  })
  // The keyboard given back to a row, by whoever drew this one again.
  list.addEventListener('kit-own-at', ({ detail }) => show(detail))
  draw()
  if (long()) watch()
  return tagsLine || bar
    ? h('div.kit-own-box', {}, tagsLine, list, bar)
    : list
}

// How many rows a list has before only those in sight are drawn, how
// many more are drawn each way, and how far a press goes before the row
// is being dragged off.
const LONG = 120
const SPARE = 16
const DRAGGED_OFF = 6

// A row heard as it is pointed at: only by a pointer that is really
// moving, as a list drawn again under a still one must change nothing.
// It ends when the pointer is on no row, at Escape, and when the panel
// goes, whichever list was there when it began.
const hearing = (kept, { hear, quiet = () => {} }) => {
  const stop = () => {
    if (!kept.heard) return
    kept.heard.watch.abort()
    kept.heard = null
    quiet()
  }
  const begin = (title) => {
    const watch = kept.heard?.watch ?? new AbortController()
    if (!kept.heard) {
      const on = { signal: watch.signal, capture: true }
      window.addEventListener('pointermove', ({ target }) => {
        if (!target.closest?.('.kit-own-item')) stop()
      }, on)
      window.addEventListener('keydown', ({ key }) => {
        if (key === 'Escape') stop()
      }, on)
      window.addEventListener('kit-panel', stop, on)
      document.documentElement.addEventListener('pointerleave', stop,
        { signal: watch.signal })
    }
    kept.heard = { title, watch }
    hear(title)
  }
  return {
    stop,
    at: (title, { movementX, movementY }) => {
      if (!hear || (!movementX && !movementY)) return
      if (kept.heard?.title !== title) begin(title)
    }
  }
}

// A field to type in to find one of a product's own things: `said()`
// is what stands in it and `heard(words)` is told at every letter.
// The down arrow goes to the list beside it, and Escape empties it
// before it shuts whatever it is in.
export const ownFind = (label, { said = () => '', heard }) => {
  const field = h('input.kit-find.kit-own-find', {
    type: 'text', placeholder: label, 'aria-label': label
  })
  field.value = said()
  field.addEventListener('input', () => heard(field.value))
  field.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && !field.value) return
    // A letter typed here is not a shortcut of the page's.
    event.stopPropagation()
    if (event.key === 'Escape') {
      field.value = ''
      return heard('')
    }
    if (event.key !== 'ArrowDown') return
    const near = field.closest('.kit-own, .kit-sheet, .kit-panel') ?? document
    const first = near.querySelector('.kit-own-list [tabindex="0"]')
    if (!first) return
    event.preventDefault()
    first.focus()
  })
  return field
}

// A drawer of a product's own, beside Settings: `tabs` is [{ name,
// handles, own }], each a tab of rows. `handles` are settings; `own`
// makes the product's own rows, which come first, and is given a
// way to have the tab drawn again when what they show has changed.
// It returns what opens and shuts the drawer. `shut` is what the
// button that puts it away says, where that is not Done.
export const drawer = (ui, title, tabs, { shut = 'Done' } = {}) => () => toggleDrawer(
  title.toLowerCase(), () => {
    let at = 0
    const strip = helpedTabs(h('div.kit-drawer-tabs', { role: 'tablist' }))
    const body = h('div.kit-drawer-rows')
    // With more tabs than fit the strip slides, and says which way
    // there are more: `before`, `after` or `both`.
    const settle = () => {
      const [from, to] = [strip.scrollLeft > 1,
        strip.scrollLeft + strip.clientWidth < strip.scrollWidth - 1]
      const more = from && to ? 'both' : from ? 'before' : to ? 'after' : ''
      if (more) strip.dataset.more = more
      else delete strip.dataset.more
    }
    strip.addEventListener('scroll', settle)
    const chosen = () => strip.querySelector('[aria-selected="true"]')
    const go = (to) => {
      at = Math.max(0, Math.min(tabs.length - 1, to))
      draw()
      chosen().focus()
    }
    // The keys a strip of tabs is moved along by everywhere else.
    const KEYS = {
      ArrowLeft: () => at - 1,
      ArrowRight: () => at + 1,
      Home: () => 0,
      End: () => tabs.length - 1
    }
    strip.addEventListener('keydown', (event) => {
      if (!KEYS[event.key]) return
      event.preventDefault()
      go(KEYS[event.key]())
    })
    // All of a drawer's settings that have been changed since the
    // preset, whichever tab they are on, and back in one step.
    const mine = () => {
      const held = new Set(tabs.flatMap(({ handles = [] }) => handles)
        .filter((handle) => !handle.own).map(({ index }) => index))
      return ui.presets.away.filter(([index]) => held.has(index))
    }
    const all = pill('', false, () => {
      const to = [...ui.store.get().values]
      mine().forEach(([index, was]) => { to[index] = was })
      ui.session.apply(to)
    }, '.kit-drawer-back')
    tipped(all, (help) => ({
      title: `Back to what ${ui.presets.name} has, in one step to undo`,
      text: help
        ? 'Every setting in here that is no longer where the preset has it.'
        : ''
    }))
    const count = () => {
      const many = mine().length
      all.hidden = !many
      all.textContent = `Put ${many} back`
    }
    const off = ui.presets.on(() => {
      if (all.isConnected) count()
      else off()
    })
    count()
    const draw = () => {
      strip.replaceChildren(...tabs.map(({ name }, i) =>
        h('button.kit-drawer-tab', {
          type: 'button',
          role: 'tab',
          'aria-selected': String(i === at),
          tabindex: i === at ? 0 : -1,
          onclick: () => {
            at = i
            draw()
          }
        }, name)))
      chosen().scrollIntoView({ block: 'nearest', inline: 'nearest' })
      settle()
      const { handles = [], own } = tabs[at]
      // Drawn again where it stands: a press in a row must not move
      // the rows under the pointer or lose the keyboard its place.
      const again = () => {
        const [top, held] = [body.scrollTop, heldIn(body)]
        draw()
        body.scrollTop = top
        held?.()
      }
      body.replaceChildren(...[
        own ? h('div.kit-prefs.kit-rows.kit-own', {}, own(again)) : null,
        handles.length ? rows(ui, handles) : null
      ].filter(Boolean))
    }
    draw()
    // It has no width until it is on the page.
    queueMicrotask(() => {
      chosen().scrollIntoView({ block: 'nearest', inline: 'nearest' })
      settle()
    })
    return [
      h('div.kit-panel-bar', {},
        h('b.kit-panel-title', {}, title),
        h('span.kit-space'),
        all,
        pill(shut, false, closePanel, '.kit-done')),
      strip,
      body
    ]
  })

// What has the keyboard inside `box`, as a way to give it back to
// whatever stands in the same place once the box is drawn again.
const heldIn = (box) => {
  const all = () => [...box.querySelectorAll('button, input, [tabindex]')]
  const at = all().indexOf(document.activeElement)
  if (at < 0) return null
  // On a row of a list it goes back to the row in the same place, or
  // the last if that one has gone, and never to a row's button.
  // A long list draws only what is in sight, so the list is asked.
  const lists = () => [...box.querySelectorAll('.kit-own-list')]
  const list = lists().findIndex((el) => el.contains(document.activeElement))
  const row = document.activeElement.dataset.at
  if (row) {
    return () => {
      const now = lists()[list]
      if (!now) return all()[0]?.focus()
      now.dispatchEvent(new CustomEvent('kit-own-at', { detail: Number(row) }))
    }
  }
  return () => {
    const el = all()[at]
    el?.focus()
    // A field drawn again is typed on from where the words end.
    if (el?.matches('input[type="text"]')) {
      el.setSelectionRange(el.value.length, el.value.length)
    }
  }
}

// ---- two settings that move as one

// A handle on `lead` that takes `other` with it, by `tie`, for as long
// as `on()` says: both are one gesture for the host.
const tied = (lead, other, tie, on = () => true) => {
  let start = null
  const self = Object.assign(Object.create(lead), {
    begin: () => {
      lead.begin()
      if (!on()) return
      start = { lead: lead.value, other: other.value }
      other.begin()
    },
    move: (value) => {
      lead.move(value)
      if (start) other.move(tie(start, lead.value))
    },
    end: () => {
      lead.end()
      if (start) other.end()
      start = null
    },
    set: (value) => { self.begin(); self.move(value); self.end() }
  })
  return self
}

// Two settings held together: drag either and both go, keeping the
// gap between them. The link between them lets go and takes hold.
// `opts.mirror` moves them apart from a middle instead.
export const linked = (a, b, opts = {}) => {
  let on = opts.start ?? true
  const tie = TIES[opts.mirror ? 'mirrored' : 'linked']
  const button = h('button.kit-link', {
    type: 'button', onclick: () => { on = !on; show() }
  }, icon('link'))
  const show = () => {
    button.setAttribute('aria-pressed', on)
    button.setAttribute('aria-label', on
      ? `${a.row.title} and ${b.row.title} move together. Press to part them`
      : `Link ${a.row.title} and ${b.row.title}`)
  }
  show()
  helped(button, 'Link', opts.mirror
    ? 'Held together, drag either and both go, apart from a middle.'
    : 'Held together, drag either and both go, keeping what is between them.')
  return h(`div.kit-pair${opts.mirror ? '.kit-mirrored' : '.kit-linked'}`, {},
    value(tied(a, b, tie, () => on), opts),
    button,
    value(tied(b, a, tie, () => on), opts))
}

export const mirrored = (a, b, opts = {}) =>
  linked(a, b, { ...opts, mirror: true })

// One of two numbers over a control they share. `typed` has it typed
// over, as any value is: by a double-click, or by `edit`.
const readout = (handle, title, typed = false) => {
  const out = h('output.kit-value')
  const show = () => {
    if (out.dataset.editing) return
    const [number, unit] = parts(handle.text)
    out.replaceChildren(h('span.kit-number', {}, number),
      unit ? h('span.kit-unit', {}, ` ${unit}`) : '')
  }
  handle.on(show)
  show()
  const el = h('div.kit-side', { 'data-key': handle.row.key },
    h('span.kit-title', {}, title ?? handle.row.short), out)
  if (!typed) return el
  const edit = typeOver(out, handle, show)
  out.addEventListener('dblclick', () => edit())
  return Object.assign(el, { edit })
}

// One line shared by two: what one gains the other gives up. The
// place they meet is what is dragged, and either number can be typed.
export const opposed = (a, b, opts = {}) => {
  const [lead, other] = [tied(a, b, TIES.opposed), tied(b, a, TIES.opposed)]
  const sides = [readout(lead, undefined, true), readout(other, undefined, true)]
  const menuOf = (event) => (sides[1].contains(event.target)
    ? [other, sides[1].edit]
    : [lead, sides[0].edit])
  const bar = h('div.kit-oppose', {
    tabindex: 0,
    role: 'slider',
    'aria-label': `${a.row.title} against ${b.row.title}`
  }, h('i.kit-oppose-a'), h('i.kit-oppose-grip'), h('i.kit-oppose-b'))
  const el = shell(a, 'opposed', { ...opts, which: menuOf },
    h('div.kit-sides', {}, sides), bar)
  const show = () => {
    bar.style.setProperty('--at', a.value)
    bar.setAttribute('aria-valuetext', `${a.text}, ${b.text}`)
  }
  a.on(show)
  show()
  adjustable(bar, lead, el, opts.ui, { type: sides[0].edit })
  return el
}

// A handle kept between two places, which may move: one end of a span
// stops at the other, however it is moved.
const between = (handle, least, most) => {
  const self = Object.assign(Object.create(handle), {
    move: (value) => handle.move(clamp(value, least(), most())),
    set: (value) => { self.begin(); self.move(value); self.end() }
  })
  return self
}

// Two ends of one thing: drag either end, or the stretch between to
// move both. Each end is a control of its own to the keyboard, the
// wheel and a screen reader, and its number is typed over like any
// other; the stretch between is one more, which keeps how far apart
// they are. Neither end passes the other.
export const span = (lo, hi, opts = {}) => {
  const ends = [
    ['lo', between(lo, () => 0, () => hi.value), opts.from ?? 'From'],
    ['hi', between(hi, () => lo.value, () => 1), opts.to ?? 'To']
  ].map(([name, handle, title]) => ({
    name,
    handle,
    grip: h(`i.kit-span-${name}`, {
      tabindex: 0,
      role: 'slider',
      'aria-orientation': 'horizontal',
      'aria-label': `${title}: ${handle.row.title}`
    }),
    side: readout(handle, title, true)
  }))
  const [from, to] = ends
  const both = between(tied(lo, hi, TIES.linked), () => 0,
    () => 1 - (hi.value - lo.value))
  const named = `${lo.row.title} to ${hi.row.title}`
  const fill = h('i.kit-span-fill', {
    tabindex: 0,
    role: 'slider',
    'aria-orientation': 'horizontal',
    'aria-label': `${named}, together`
  })
  const bar = h('div.kit-span', { role: 'group', 'aria-label': named },
    fill, from.grip, to.grip)
  const placeOf = (event) => {
    const box = bar.getBoundingClientRect()
    return (event.clientX - box.left) / box.width
  }
  // The end a place is nearer. Where the two are together it is the
  // one with room to go that way.
  const nearer = (at) => {
    if (hi.value - lo.value < 1e-9) {
      const up = lo.value <= 0 || (hi.value < 1 && at >= lo.value)
      return up ? to : from
    }
    return at < (lo.value + hi.value) / 2 ? from : to
  }
  // Whose a press is: on an end or its number, that one; else the
  // nearer.
  const endOf = (event) => ends.find(({ grip, side }) =>
    grip.contains(event.target) || side.contains(event.target)) ??
    nearer(placeOf(event))
  const menuOf = (event) => {
    const { handle, side } = endOf(event)
    return [handle, side.edit]
  }
  const el = shell(lo, 'spanned', { ...opts, which: menuOf },
    h('div.kit-sides', {}, from.side, to.side), bar)
  const show = () => {
    bar.style.setProperty('--lo', lo.value)
    bar.style.setProperty('--hi', hi.value)
    ends.forEach(({ handle, grip }, i) => {
      const { row } = handle
      grip.setAttribute('aria-valuetext', handle.text)
      // How far it may go, which is as far as the other end.
      grip.setAttribute('aria-valuemin', i ? lo.plain : row.lo)
      grip.setAttribute('aria-valuemax', i ? row.hi : hi.plain)
      grip.setAttribute('aria-valuenow', handle.plain)
    })
    fill.setAttribute('aria-valuetext', `${lo.text} to ${hi.text}`)
  }
  lo.on(show)
  hi.on(show)
  show()
  const hold = (key, end) => {
    if (key) el.dataset.held = end?.name ?? 'both'
    else delete el.dataset.held
    opts.ui?.touch(key)
  }
  let drag = null
  bar.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    const { width } = bar.getBoundingClientRect()
    const at = placeOf(event)
    const near = (v) => Math.abs(at - v) * width < 14
    const inside = at > lo.value && at < hi.value
    const end = near(lo.value) || near(hi.value) ? nearer(at) : null
    if (!end && !inside) return
    const handle = end?.handle ?? both
    drag = { end, handle, to: dragFrom(handle.value, event.clientX), width }
    bar.setPointerCapture(event.pointerId)
    hold(handle.row.key, end)
    handle.begin()
  })
  bar.addEventListener('pointermove', (event) => {
    if (!drag) return
    const { handle, to, width } = drag
    handle.move(to(handle.row, event.clientX, isFine(event), width))
  })
  const stop = () => {
    if (!drag) return
    const { end, handle } = drag
    drag = null
    handle.end()
    hold(null)
    // The keys go on from where the hand left it.
    ;(end?.grip ?? fill).focus({ preventScroll: true })
  }
  bar.addEventListener('pointerup', stop)
  bar.addEventListener('pointercancel', stop)
  bar.addEventListener('dblclick', (event) => {
    const { handle } = endOf(event)
    handle.set(handle.row.default)
  })
  el.addEventListener('wheel', (event) => {
    event.preventDefault()
    const by = notchOf(event)
    if (!by || drag) return
    const { handle } = endOf(event)
    handle.turn(nudged(handle.row, handle.value, by, isFine(event)))
  }, { passive: false })
  ends.forEach(({ handle, grip, side }) =>
    keyed(grip, handle, side.edit))
  keyed(fill, both, undefined, () => defaultAll([lo, hi]))
  // The foot says of the end being looked at, not only of the first.
  const say = (event) => {
    const { row } = endOf(event).handle
    opts.ui?.hint(row.title, row.about, row)
  }
  el.addEventListener('pointerover', say)
  el.addEventListener('focusin', say)
  return el
}

// ---- the pad: two settings moved by one point

// `x` runs across and `y` up. They are ordinary settings: their
// numbers move on the sheet as the point does. It is dragged as the
// picture is, from where it stands and finely with Shift, wherever it
// is taken hold of, and its point is moved by the four arrows.
export const pad = (x, y, opts = {}) => {
  const dot = h('i.kit-pad-dot', {
    tabindex: 0,
    role: 'slider',
    'aria-label': `${x.row.title} across, ${y.row.title} up`
  })
  helped(dot, `${x.row.title} and ${y.row.title}`, 'Drag it anywhere, or use ' +
    `the arrow keys: ${x.row.title} goes across and ${y.row.title} up.`)
  const el = h('div.kit-pad', {
    'data-key': `${x.row.key}-${y.row.key}`
  }, h('i.kit-pad-x'), h('i.kit-pad-y'), dot)
  const show = () => {
    el.style.setProperty('--x', x.value)
    el.style.setProperty('--y', y.value)
    dot.setAttribute('aria-valuetext',
      `${x.row.title} ${x.text}, ${y.row.title} ${y.text}`)
  }
  x.on(show)
  y.on(show)
  show()
  draggable(el, opts.ui, { x, y })
  const ways = {
    ArrowRight: [x, 1], ArrowLeft: [x, -1], ArrowUp: [y, 1], ArrowDown: [y, -1]
  }
  dot.addEventListener('keydown', (event) => {
    if (event.key === 'Delete' || event.key === 'Backspace') defaultAll([x, y])
    const [handle, by] = ways[event.key] ?? []
    if (!handle) return
    event.preventDefault()
    handle.press(nudged(handle.row, handle.value, by, isFine(event)))
  })
  return el
}

// ---- a notice on the glass: nothing to show, or something wrong

// Says what happened and what to do about it. `opts.tone` is a short
// line in orange for when sound is affected; `opts.actions` are
// [{ name, run, main }], the main one filled in.
export const notice = (opts) => h('div.kit-notice', { role: 'status' },
  opts.tone ? h('span.kit-notice-tone', {}, opts.tone) : null,
  h('b.kit-notice-title', {}, opts.title),
  opts.text ? h('p', {}, opts.text) : null,
  opts.actions?.length
    ? h('div.kit-options', {}, opts.actions.map((action) =>
      pill(action.name, Boolean(action.main), action.run, '',
        action.about ?? opts.text ?? opts.title)))
    : null)

// Paired controls three across on a sheet, and faders side by side.
export const pairs = (...children) => h('div.kit-pairs', {}, children)

export const faders = (...children) => h('div.kit-faders', {}, children)

// ---- mid and side: hear either alone

// What stands beside the picture, one thing over another, at the foot
// of the glass.
export const column = (...children) => h('div.kit-column', {}, children)

// ---- input and output: two levels in one knob
//
// The kit's one knob, for the two levels a plugin that bends the
// sound is worked by: how hard the sound goes in, on the inner ring,
// and how loud it comes out, on the outer. Each ring fills from the
// top, so with the two linked they mirror each other.
//
// Linked, which is how it starts, the whole knob is one control: drag
// it anywhere and input goes one way while output goes the other by
// the same amount. The link in the gap at the foot of the rings lets
// go, and then each ring is its own: drag on the inner for input, on
// the outer for output. Linking again keeps the two where they are
// and moves them together from there.
//
// The number in the middle is input's, and output's while the outer
// ring is the one being touched. Purple is for the ring in hand.
const RINGS = { input: 56, output: 80 }

export const levels = (ui, opts = {}) => {
  const { gain_in: input, output, level_link: link } = ui.p
  const sides = { input, output }
  const linked = () => link.plain === 1
  const texts = { input: valueText(input), output: valueText(output) }
  const ring = (name) => {
    const r = RINGS[name]
    return {
      track: h('path.kit-ring-track', {
        d: ringArc(r, -1) + ringArc(r, 1).replace('M', 'L')
      }),
      fill: h(`path.kit-ring-fill.kit-ring-${name}`),
      dot: h(`circle.kit-ring-dot.kit-ring-${name}`, { r: 7 })
    }
  }
  const drawn = { input: ring('input'), output: ring('output') }
  // Each ring is a slider of its own to a keyboard and a reader.
  const sliders = Object.fromEntries(Object.keys(sides).map((name) => [
    name, h('g.kit-ring', {
      tabindex: 0, role: 'slider', 'data-ring': name,
      'aria-label': sides[name].row.title
    }, drawn[name].track, drawn[name].fill, drawn[name].dot)
  ]))
  const svg = h('svg.kit-rings-drawn', { viewBox: '8 8 184 184' },
    sliders.output, sliders.input,
    h('path.kit-ring-tick', { d: 'M100 8V18M100 34V40' }))
  const button = h('button.kit-link.kit-rings-link', {
    type: 'button',
    onclick: () => link.set(linked() ? 0 : 1)
  }, icon('link'))
  helped(button, 'Link', 'Linked, input goes one way and output the other by ' +
    'as much, so what it does changes and how loud it is does not. Parted, ' +
    'each ring is its own.')
  Object.entries(sliders).forEach(([name, el]) => helped(el,
    sides[name].row.title,
    () => `${stopped(sides[name].row.about)}${helpFor(sides[name].row)}`))
  const said = h('span.kit-rings-name')
  const rings = h('div.kit-rings', {}, svg,
    h('div.kit-rings-read', {}, said, texts.input, texts.output), button)
  const el = h('div.kit-control.kit-levels', { 'data-key': 'levels' },
    h('span.kit-title', {}, opts.title ?? 'Level'), rings)

  let shown = 'input'
  const show = () => {
    Object.entries(sides).forEach(([name, handle]) => {
      const turn = ringTurn(handle.row, handle.value)
      const r = RINGS[name]
      const a = turn * 0.75 * Math.PI
      drawn[name].fill.setAttribute('d', ringArc(r, turn))
      drawn[name].dot.setAttribute('cx', 100 + r * Math.sin(a))
      drawn[name].dot.setAttribute('cy', 100 - r * Math.cos(a))
      sliders[name].setAttribute('aria-valuetext', handle.text)
    })
    const on = linked()
    button.setAttribute('aria-pressed', on)
    button.setAttribute('aria-label', on
      ? 'Input and output move as one. Press to part them'
      : 'Link input and output')
    el.dataset.shown = shown
    said.textContent = shown === 'input' ? 'In' : 'Out'
  }

  // What a gesture moves: both when linked, else the ring it is on.
  const moving = (name) => (linked() ? ['input', 'output'] : [name])
  const hold = (names) => {
    if (names) el.dataset.held = names.join(' ')
    else delete el.dataset.held
    ui.touch(names ? names[0] : null)
  }
  // The ring a point is over: inside the gap between them is input.
  const under = (event) => {
    const box = svg.getBoundingClientRect()
    const scale = 184 / box.width
    const x = (event.clientX - box.left) * scale - 92
    const y = (event.clientY - box.top) * scale - 92
    return Math.hypot(x, y) < (RINGS.input + RINGS.output) / 2
      ? 'input'
      : 'output'
  }
  // Moves the ring `name` to `norm`, and with it the other when the
  // two are linked, from where each stood when the gesture began.
  const move = (name, norm, from) => {
    const [lead, other] = name === 'input'
      ? [input, output]
      : [output, input]
    lead.move(norm)
    if (!linked()) return
    const [fromLead, fromOther] = name === 'input'
      ? [from.input, from.output]
      : [from.output, from.input]
    other.move(countered(lead.row, other.row, fromLead, fromOther, lead.value))
  }
  // A ring as one handle on whatever it moves.
  const turning = (name) => {
    let from = null
    let names = []
    const self = {
      begin: () => {
        from = { input: input.value, output: output.value }
        names = moving(name)
        names.forEach((n) => sides[n].begin())
      },
      move: (norm) => move(name, norm, from),
      end: () => names.forEach((n) => sides[n].end()),
      set: (norm) => { self.begin(); self.move(norm); self.end() }
    }
    return self
  }
  const whole = { input: turning('input'), output: turning('output') }

  let drag = null
  rings.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || event.target.closest('button, input')) return
    const name = linked() ? 'input' : under(event)
    drag = {
      name,
      to: dragFrom(sides[name].value, -event.clientY),
      input: input.value,
      output: output.value
    }
    shown = name
    rings.setPointerCapture(event.pointerId)
    hold(moving(name))
    moving(name).forEach((n) => sides[n].begin())
    show()
  })
  rings.addEventListener('pointermove', (event) => {
    if (!drag) return
    const fine = isFine(event)
    const { row } = sides[drag.name]
    move(drag.name, drag.to(row, -event.clientY, fine), drag)
  })
  const stop = () => {
    if (!drag) return
    moving(drag.name).forEach((n) => sides[n].end())
    drag = null
    hold(null)
  }
  rings.addEventListener('pointerup', stop)
  rings.addEventListener('pointercancel', stop)
  rings.addEventListener('dblclick', (event) => {
    if (event.target.closest('button, input, output')) return
    defaultAll(moving(linked() ? 'input' : under(event)).map((n) => sides[n]))
  })
  rings.addEventListener('wheel', (event) => {
    event.preventDefault()
    const name = linked() ? 'input' : under(event)
    const { row, value: from } = sides[name]
    const by = notchOf(event)
    if (!by || drag) return
    shown = name
    ui.session.turn(whole[name], nudged(row, from, by, isFine(event)))
    show()
  }, { passive: false })
  Object.entries(sliders).forEach(([name, slider]) => {
    slider.addEventListener('focus', () => { shown = name; show() })
    slider.addEventListener('keydown', (event) => {
      const { row, value: from } = sides[name]
      if (event.key === 'Enter') return texts[name].edit()
      if (event.key === 'Delete' || event.key === 'Backspace') {
        return defaultAll(moving(name).map((n) => sides[n]))
      }
      const by = ARROWS[event.key]
      if (!by) return
      event.preventDefault()
      const to = nudged(row, from, by, isFine(event))
      ui.session.press(whole[name], () => whole[name].move(to))
    })
  })
  // Each ring has the menu any value has: type, copy, lock, learn,
  // and linking it to other instances.
  rings.addEventListener('contextmenu', (event) => {
    event.preventDefault()
    const name = under(event)
    shown = name
    show()
    settingMenu(sides[name], texts[name].edit, ui,
      [event.clientX, event.clientY])
  })
  ;[input, output, link].forEach((handle) => handle.on(show))
  show()
  // The knob is as tall as the room the meters beside it leave, and a
  // box cannot be told in a stylesheet to be as wide as it turns out
  // tall, so it is told here.
  new ResizeObserver(() => {
    el.style.width = `${rings.offsetHeight}px`
  }).observe(rings)
  return el
}

// The knob beside the two meters it sets, one over the other: the
// name over each starts on one line, and the knob ends where the
// lower meter does.
export const levelled = (ui, ...meters) => h('div.kit-levelled', {},
  levels(ui), h('div.kit-readouts.kit-stacked', {}, meters))

// Both, Mid, Side: small pills on the glass, since it is for hearing
// with and not a part of the sound.
export const listen = (handle, opts = {}) => {
  const el = choice(handle, opts)
  el.classList.add('kit-listen')
  // With each side by itself among them there are five, and a side is its
  // letter.
  el.querySelectorAll('.kit-option').forEach((pill) => {
    const name = pill.textContent
    if (name !== 'Left' && name !== 'Right') return
    pill.setAttribute('aria-label', name)
    pill.textContent = name[0]
    el.dataset.sides = 'true'
  })
  // A plugin with a sidechain can be heard by what it follows, too:
  // one more pill, which is the Sidechain sheet's Hear by another way.
  const hear = opts.ui?.p.key_hear
  if (hear) {
    const followed = hearPill(opts.ui, hear, 'Followed')
    el.querySelector('.kit-options').append(followed)
    const show = () => el.toggleAttribute('data-followed', hear.value > 0.5)
    hear.on(show)
    show()
  }
  // Hearing a half and seeing how the halves agree go together: with
  // the page's `ui` to read the sound from, the line is under them.
  return opts.ui ? h('div.kit-hearing', {}, el, alike(opts.ui)) : el
}

// ---- the Mix by band: the way in beside Mix, and its sheet

const BORDER_KEYS = [1, 2, 3, 4, 5].map((n) => `border_${n}`)
const BAND_KEYS = [1, 2, 3, 4, 5, 6].map((n) => `mix_${n}`)

// Whether this plugin's Mix can be set by band at all.
const hasBands = (ui) => Boolean(ui?.p.bands && ui.p.mix &&
  [...BORDER_KEYS, ...BAND_KEYS].every((key) => ui.p[key]))

// The bands as the settings have them now. One band is the plain Mix.
const bandsNow = (ui) => {
  const count = Math.round(ui.p.bands.plain)
  return bandsKept({
    count,
    borders: BORDER_KEYS.map((key) => ui.p[key].plain),
    mixes: count < 2
      ? [ui.p.mix.plain / 100]
      : BAND_KEYS.map((key) => ui.p[key].plain / 100)
  })
}

// Whether they are told apart with no latency (`kit::BAND_SPLIT`).
const bandsAtOnce = (ui) => ui.p.band_split?.value > 0.5

// The Mix as one number from 0 to 1, for a plugin's own picture: the
// plain Mix, or set by band, the bands' mean.
export const mixOf = (ui) => (hasBands(ui)
  ? bandsMean(bandsNow(ui))
  : ui.p.mix.plain / 100)

// The settings that differ between two sets of bands, as
// [handle, plain value] pairs. One band is written to the plain Mix.
const bandMoves = (ui, bands) => {
  const pairs = [
    [ui.p.bands, bands.count],
    ...bands.borders.map((hz, k) => [ui.p[BORDER_KEYS[k]], hz]),
    ...(bands.count < 2
      ? [[ui.p.mix, bands.mixes[0] * 100]]
      : bands.mixes.map((m, k) => [ui.p[BAND_KEYS[k]], m * 100]))
  ]
  return pairs
    .map(([handle, plain]) => [handle, normOf(handle.row, plain)])
    .filter(([handle, norm]) => snap(handle.row, norm) !== handle.value)
}

// Sets the bands in one go: a split, a border taken away, One band.
const bandsSet = (ui, bands) => moveAll(bandMoves(ui, bands))

const hzText = (hz) => (hz < 1000
  ? `${Math.round(hz)} Hz`
  : `${Number((hz / 1000).toFixed(hz < 10000 ? 2 : 1))} kHz`)

// Calls `fn` whenever any setting of the bands moves, while `el` is
// on the page.
const onBands = (ui, el, fn) => {
  const keys = ['bands', 'mix', ...BORDER_KEYS, ...BAND_KEYS,
    ...(ui.p.band_split ? ['band_split'] : [])]
  keys.forEach((key) => ui.p[key].on(() => { if (el.isConnected) fn() }))
}

// What the Mix control gains where the plugin's Mix can be set by
// band: a small button beside its name that opens the sheet, and,
// while there is more than one band, the bands themselves in place of
// the one number, since there is no one number then.
const byBand = (ui, el) => {
  const open = () => togglePanel('mix', mixPanel(ui))
  const button = h('button.kit-bands-open', {
    type: 'button',
    'aria-haspopup': 'dialog',
    'aria-pressed': 'false',
    'aria-label': 'Mix by band',
    onclick: open
  }, icon('bands'))
  const spark = h('button.kit-bands-spark', {
    type: 'button', hidden: '', onclick: open
  })
  el.querySelector('.kit-title').append(tipped(button, (help) => ({
    title: 'Mix by band',
    text: help
      ? 'Set how much of the effect is heard in each part of the ' +
        'spectrum. More than one band adds latency, or turns the ' +
        'phase: the sheet has the choice.'
      : ''
  })))
  el.querySelector('.kit-scrub').after(spark)
  const show = () => {
    const bands = bandsNow(ui)
    const banded = bands.count > 1
    el.toggleAttribute('data-banded', banded)
    spark.hidden = !banded
    button.setAttribute('aria-pressed', String(banded))
    const edges = [BAND_FLOOR, ...bands.borders, BAND_TOP].map(bandT)
    spark.replaceChildren(...bands.mixes.map((mix, k) => h('i', {
      style: `left: ${edges[k] * 100}%; ` +
        `width: ${(edges[k + 1] - edges[k]) * 100}%; --mix: ${mix}`
    })))
    spark.setAttribute('aria-label', 'Mix by band: ' +
      bands.mixes.map((m) => `${Math.round(m * 100)}%`).join(', '))
  }
  onBands(ui, el, show)
  show()
}

// The Mix sheet: the spectrum from 20 Hz to 20 kHz cut into bands,
// each as tall as its mix. A band is dragged up and down, a border
// left and right; a double click on a band cuts it in two there, and
// on a border takes it away. The line across is the mix as the filter
// makes it. What it costs in latency is said beside the name.
const mixPanel = (ui) => () => {
  const { cost, how, only, one, room } = mixStrip(ui, true)
  return [
    h('div.kit-panel-bar', {},
      h('b.kit-panel-title', {}, 'Mix'),
      cost,
      how,
      only,
      one,
      pill('Done', false, closePanel, '.kit-done')),
    room
  ]
}

// What the sheet is made of: the strip itself, what it costs, and the
// pill that goes back to one band. The send has one of its own.
//
// With `hears` a band can be listened to alone. It is what goes out
// that is heard so, so it is for the plugin's own Mix.
const mixStrip = (ui, hears = false) => {
  const strip = h('div.kit-bands')
  // The band being listened to alone, or -1, as an equaliser has it:
  // never a setting. It ends with the sheet.
  let alone = -1
  // Whether only what the plugin changes is heard: of that band, or of
  // the whole sound with none.
  let change = false
  let saying = null
  const listening = () => alone >= 0 || change
  const say = () => post({
    type: 'hear',
    set: 'mix',
    band: alone < 0 ? null : alone + 1,
    ...(listening() ? { how: change ? 'change' : 'round' } : {})
  })
  const heard = (n, only) => {
    if (n === alone && only === change) return
    alone = n
    change = only
    clearInterval(saying)
    say()
    if (listening()) {
      window.dispatchEvent(new CustomEvent('kit-hear', { detail: 'mix' }))
      saying = setInterval(say, 1000)
    }
    if (strip.isConnected) draw()
  }
  const hear = (n) => heard(n, change)
  // Another listening stops this one, without a word: the last asked
  // for is what is heard.
  const hushed = (event) => {
    if (event.detail === 'mix' || !listening()) return
    alone = -1
    change = false
    clearInterval(saying)
    draw()
  }
  const shut = () => {
    if (strip.isConnected) return
    heard(-1, false)
    window.removeEventListener('kit-hear', hushed)
    window.removeEventListener('kit-panel', shut)
  }
  if (hears) {
    window.addEventListener('kit-hear', hushed)
    window.addEventListener('kit-panel', shut)
  }
  const curve = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  curve.setAttribute('viewBox', '0 0 1000 100')
  curve.setAttribute('preserveAspectRatio', 'none')
  curve.setAttribute('aria-hidden', 'true')
  const line = document.createElementNS('http://www.w3.org/2000/svg', 'polyline')
  curve.append(line)
  const late = h('b.kit-bands-late')
  const why = h('span.kit-bands-why')
  const one = pill('One band', false, () => {
    const bands = bandsNow(ui)
    bandsSet(ui, { count: 1, borders: [], mixes: [bands.mixes[0]] })
  }, '.kit-one-band', 'One Mix for the whole sound again.')
  const only = h('button.kit-option.kit-hear-change', { type: 'button' },
    icon('ears'), 'Changes')
  helped(only, 'Changes', HEAR_CHANGE)
  clickOrHold(only, () => change, (on) => heard(alone, on))
  // Lit, the bands are told apart in linear phase; not, with no latency.
  const { band_split: split } = ui.p
  const how = h('button.kit-option.kit-bands-how', {
    type: 'button', onclick: () => split.set(bandsAtOnce(ui) ? 0 : 1)
  }, 'Linear phase')
  helped(how, 'Linear phase', 'On, the sound that came in is left untouched ' +
    'and the bands add latency. Off, they add none: the phase of the whole ' +
    'sound turns at each border, and the borders are gentler.')
  let was = null
  let news = 0
  let held = null

  const hint = (title, text) => ui.hint(title, text)
  const tell = (el, title, text) => {
    pointedAt(el, () => hint(title(), text))
    el.addEventListener('focus', () => hint(title(), text))
    el.addEventListener('pointerleave', () => hint())
    el.addEventListener('blur', () => hint())
    tipped(el, (help) => (help ? { title: title(), text } : null))
  }
  // A drag on `el`: `start` gives what it began from, `move` is told
  // how far it has gone in the strip's own widths and heights.
  const drag = (el, key, handles, move) => {
    let from = null
    el.addEventListener('pointerdown', (event) => {
      if (event.button !== 0) return
      from = { x: event.clientX, y: event.clientY, bands: bandsNow(ui) }
      el.setPointerCapture(event.pointerId)
      held = key
      handles().forEach((handle) => handle.begin())
      draw()
    })
    el.addEventListener('pointermove', (event) => {
      if (!from) return
      const box = strip.getBoundingClientRect()
      move(from.bands,
        (event.clientX - from.x) / box.width,
        (from.y - event.clientY) / box.height)
    })
    const done = () => {
      if (!from) return
      from = null
      held = null
      handles().forEach((handle) => handle.end())
      draw()
    }
    el.addEventListener('pointerup', done)
    el.addEventListener('pointercancel', done)
  }
  const mixHandle = (k) => (bandsNow(ui).count < 2
    ? ui.p.mix
    : ui.p[BAND_KEYS[k]])
  const setMix = (k, mix) => {
    const handle = mixHandle(k)
    handle.move(normOf(handle.row, clamp(mix, 0, 1) * 100))
  }
  const setBorder = (bands, k, hz) => {
    const floor = k ? bands.borders[k - 1] + NARROWEST_HZ : LOWEST_HZ
    const top = (bands.borders[k + 1] ?? BAND_TOP + NARROWEST_HZ) - NARROWEST_HZ
    const handle = ui.p[BORDER_KEYS[k]]
    handle.move(normOf(handle.row, Math.round(clamp(hz, floor, top))))
  }
  const splitAt = (hz) => {
    const next = bandSplit(bandsNow(ui), hz)
    if (next) bandsSet(ui, next)
    else hint('Mix by band', 'No room for another band there.')
  }

  const band = (bands, k, edges) => {
    const range = () => {
      const now = bandsNow(ui)
      const [lo, hi] = [now.borders[k - 1] ?? BAND_FLOOR, now.borders[k] ?? BAND_TOP]
      return `${hzText(lo)} to ${hzText(hi)}`
    }
    const el = h('div.kit-band', {
      tabindex: 0,
      role: 'slider',
      'data-band': k,
      'aria-label': `Band ${k + 1}, ${range()}`,
      'aria-valuemin': 0,
      'aria-valuemax': 100,
      'aria-valuenow': Math.round(bands.mixes[k] * 100),
      'aria-valuetext': `${Math.round(bands.mixes[k] * 100)} %`,
      style: `left: ${edges[k] * 100}%; ` +
        `width: ${(edges[k + 1] - edges[k]) * 100}%; --mix: ${bands.mixes[k]}`
    },
    h('i.kit-band-fill'),
    h('span.kit-band-said', {},
      h('b', {}, String(Math.round(bands.mixes[k] * 100))), h('span', {}, ' %')))
    if (held === `band-${k}`) el.dataset.held = 'true'
    if (bands.mixes[k] < 0.35) el.dataset.low = 'true'
    tell(el, () => `Band ${k + 1}: ${range()}`,
      'Drag up or down for its mix. Double-click to cut it in two.')
    drag(el, `band-${k}`, () => [mixHandle(k)],
      (from, _dx, dy) => setMix(k, from.mixes[k] + dy))
    el.addEventListener('dblclick', (event) => {
      const box = strip.getBoundingClientRect()
      splitAt(bandHz((event.clientX - box.left) / box.width))
    })
    el.addEventListener('keydown', (event) => {
      const step = (event.shiftKey ? 0.1 : 0.01) *
        ({ ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1 }[event.key] ?? 0)
      if (step) {
        event.preventDefault()
        const handle = mixHandle(k)
        handle.press(normOf(handle.row,
          clamp(bandsNow(ui).mixes[k] + step, 0, 1) * 100))
        refocus(`[data-band="${k}"]`)
      } else if (event.key === 'Enter') {
        event.preventDefault()
        const now = bandsNow(ui)
        const [lo, hi] = [now.borders[k - 1] ?? BAND_FLOOR, now.borders[k] ?? BAND_TOP]
        splitAt(Math.sqrt(lo * hi))
        refocus(`[data-band="${k}"]`)
      }
    })
    return el
  }
  const listener = (k) => {
    const button = h('button.kit-band-hear', {
      type: 'button', 'data-hear': k
    }, icon('ears'))
    clickOrHold(button, () => alone === k, (on) => hear(on ? k : -1))
    tell(button, () => button.getAttribute('aria-label'), HEAR_HELP)
    return button
  }
  const border = (bands, k) => {
    const el = h('div.kit-border', {
      tabindex: 0,
      role: 'slider',
      'data-border': k,
      'aria-label': `Border ${k + 1}`,
      'aria-valuemin': LOWEST_HZ,
      'aria-valuemax': BAND_TOP,
      'aria-valuenow': Math.round(bands.borders[k]),
      'aria-valuetext': hzText(bands.borders[k]),
      style: `left: ${bandT(bands.borders[k]) * 100}%`
    }, h('i.kit-border-grip'), h('span.kit-border-said', {}, hzText(bands.borders[k])))
    if (held === `border-${k}`) el.dataset.held = 'true'
    tell(el, () => `Border ${k + 1}: ${hzText(bandsNow(ui).borders[k])}`,
      'Drag left or right. Double-click to take it away.')
    drag(el, `border-${k}`, () => [ui.p[BORDER_KEYS[k]]],
      (from, dx) => setBorder(from, k, bandHz(bandT(from.borders[k]) + dx)))
    const away = () => {
      bandsSet(ui, bandMerge(bandsNow(ui), k))
      refocus(`[data-band="${Math.max(0, k)}"]`)
    }
    el.addEventListener('dblclick', away)
    el.addEventListener('keydown', (event) => {
      const by = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[event.key]
      if (by) {
        event.preventDefault()
        // A semitone a press, an octave with Shift.
        const now = bandsNow(ui)
        const handle = ui.p[BORDER_KEYS[k]]
        const to = now.borders[k] * 2 ** (by * (event.shiftKey ? 1 : 1 / 12))
        ui.session.press(handle, () => setBorder(now, k, to))
        refocus(`[data-border="${k}"]`)
      } else if (event.key === 'Delete' || event.key === 'Backspace') {
        event.preventDefault()
        away()
      }
    })
    return el
  }
  // The picture is made afresh for every move, so what had the
  // keyboard is given it back.
  const refocus = (sel) => strip.querySelector(sel)?.focus()

  const draw = () => {
    const bands = bandsNow(ui)
    const atOnce = bandsAtOnce(ui)
    const ms = bandLatency(bands, atOnce)
    const edges = [BAND_FLOOR, ...bands.borders, BAND_TOP].map(bandT)
    const focused = strip.contains(document.activeElement)
      ? ['band', 'border'].map((kind) =>
          [kind, document.activeElement.dataset[kind]]).find(([, k]) => k)
      : null
    // While the count of bands is the same the picture is moved, not
    // made afresh: a drag keeps its pointer, a double click lands
    // twice on the same thing, and the keyboard stays where it was.
    if (strip.querySelectorAll('.kit-band').length === bands.count) {
      bands.mixes.forEach((mix, k) => {
        const el = strip.querySelector(`[data-band="${k}"]`)
        const [lo, hi] = [bands.borders[k - 1] ?? BAND_FLOOR, bands.borders[k] ?? BAND_TOP]
        el.style.left = `${edges[k] * 100}%`
        el.style.width = `${(edges[k + 1] - edges[k]) * 100}%`
        el.style.setProperty('--mix', mix)
        el.querySelector('b').textContent = String(Math.round(mix * 100))
        el.toggleAttribute('data-low', mix < 0.35)
        el.toggleAttribute('data-held', held === `band-${k}`)
        el.setAttribute('aria-label', `Band ${k + 1}, ${hzText(lo)} to ${hzText(hi)}`)
        el.setAttribute('aria-valuenow', Math.round(mix * 100))
        el.setAttribute('aria-valuetext', `${Math.round(mix * 100)} %`)
      })
      bands.borders.forEach((hz, k) => {
        const el = strip.querySelector(`[data-border="${k}"]`)
        el.style.left = `${bandT(hz) * 100}%`
        el.querySelector('.kit-border-said').textContent = hzText(hz)
        el.toggleAttribute('data-held', held === `border-${k}`)
        el.setAttribute('aria-valuenow', Math.round(hz))
        el.setAttribute('aria-valuetext', hzText(hz))
      })
    } else {
      strip.replaceChildren(
        curve,
        ...bands.mixes.map((_, k) => band(bands, k, edges)),
        ...bands.borders.map((_, k) => border(bands, k)),
        ...(hears && bands.count > 1
          ? bands.mixes.map((_, k) => listener(k))
          : []))
      if (focused) refocus(`[data-${focused[0]}="${focused[1]}"]`)
    }
    // Bands cut or taken away: which was heard is no longer so.
    if (alone >= bands.count || bands.count < 2) hear(-1)
    strip.toggleAttribute('data-hearing', alone >= 0)
    only.setAttribute('aria-pressed', String(change))
    how.setAttribute('aria-pressed', String(!atOnce))
    const wide = strip.clientWidth || 1
    strip.querySelectorAll('.kit-band-hear').forEach((el, k) => {
      el.style.left = `${(edges[k] + edges[k + 1]) * 50}%`
      el.hidden = (edges[k + 1] - edges[k]) * wide < 28
      el.setAttribute('aria-pressed', String(alone === k))
      el.setAttribute('aria-label', `Listen to band ${k + 1} alone`)
      strip.querySelector(`[data-band="${k}"]`)
        .toggleAttribute('data-heard', alone === k)
    })
    line.setAttribute('points', Array.from({ length: 251 }, (_, i) => {
      const hz = bandHz(i / 250)
      const mix = atOnce
        ? bandSlopes(bands, hz)
        : bandCurve(bands, hz, ms || BAND_LATENCIES[0])
      return `${i * 4},${(1 - mix) * 100}`
    }).join(' '))
    one.disabled = bands.count < 2
    one.hidden = one.disabled
    // The latency, and for a while after it changes, why.
    late.textContent = ms ? `${ms} ms latency` : 'No latency'
    if (was !== null && was !== ms && ms && was) {
      news = Date.now() + 6000
      why.textContent = `It was ${was}`
      why.title = ms > was
        ? `It was ${was}, for wider bands`
        : `It was ${was}, for narrower ones`
      setTimeout(() => { if (strip.isConnected) draw() }, 6100)
    } else if (Date.now() >= news) {
      why.textContent = ms
        ? ''
        : bands.count > 1 ? 'Phase turned' : 'Double-click to cut it in two'
      why.title = why.textContent
    }
    was = ms
  }
  tell(only, () => 'Hear only what it changes',
    'What goes out less what came in, level and all. ' + HEAR_HELP)
  onBands(ui, strip, draw)
  draw()
  return {
    only,
    how: split ? how : null,
    cost: h('span.kit-bands-cost', { role: 'status' }, late, why),
    one,
    room: h('div.kit-bands-room', {},
      strip,
      h('div.kit-bands-ends', { 'aria-hidden': 'true' },
        h('span', {}, '20 Hz'), h('span', {}, '20 kHz')))
  }
}

// ---- sending: this plugin's sound for others to take, and theirs

// The send's own Mix by band, read and moved by the same code as the
// plugin's Mix: the page's `ui` with the send's settings standing
// where the Mix's are.
const sendMix = (ui) => {
  const { p } = ui
  const named = (key) => [key, p[`send_${key}`]]
  return Object.create(ui, {
    p: {
      value: {
        ...p,
        ...Object.fromEntries(
          ['bands', 'mix', ...BORDER_KEYS, ...BAND_KEYS].map(named))
      }
    }
  })
}

// Tells the host the project has changed, by a setting put where it
// is: what a sender is called and whose sound is taken are saved with
// the project and are no setting a host can see.
const changed = ({ row, value }) => {
  post({ type: 'begin', id: row.id })
  post({ type: 'set', id: row.id, value })
  post({ type: 'end', id: row.id })
}

// Calls `fn` when what is known of sending changes, while `el` is on
// the page, and now.
const onSends = (ui, el, fn) => {
  ui.store.on((state, prev) => {
    if (state.sends !== prev.sends && el.isConnected) fn()
  })
  fn()
}

// What this instance is called when nobody has named it.
const ownName = (ui) => linkNames([{
  name: ui.name, track: ui.store.get().sends?.track
}])[0].label

// The field a sender is named in. Empty, it goes by its track and its
// plugin, which is what the field says then.
const sendName = (ui) => {
  const field = h('input.kit-find.kit-send-name', {
    type: 'text', 'aria-label': 'Name', maxlength: 60, spellcheck: 'false'
  })
  const show = () => {
    field.placeholder = ownName(ui)
    if (document.activeElement === field) return
    field.value = ui.store.get().sends?.called ?? ''
  }
  const put = (name) => {
    ui.store.receive({
      ...(ui.store.get().sends ?? {}), type: 'sends', called: name
    })
    post({ type: 'call', name })
    changed(ui.p.send)
  }
  const keep = () => {
    const name = field.value.trim()
    const before = ui.store.get().sends?.called ?? ''
    if (name === before) return
    put(name)
    ui.session.record({ before, after: name, put })
  }
  field.addEventListener('blur', keep)
  field.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') field.value = ui.store.get().sends?.called ?? ''
    if (event.key === 'Escape' || event.key === 'Enter') field.blur()
    event.stopPropagation()
  })
  onSends(ui, field, show)
  return h('label.kit-send-called', {},
    h('span.kit-title', {}, 'Name'), field)
}

// Who has its sound, in a line.
const sendSays = ({ sends, on, resting }) => {
  if (!on) return 'Not sending'
  if (sends?.shut) return 'No room to send: too many are sending already'
  if (resting) return 'Bypassed, so nothing is sent'
  const names = linkNames(sends?.takers ?? []).map(({ label }) => label)
  if (!names.length) return 'Sending. No plugin takes it yet'
  const more = names.length - 3
  return `Taken by ${names.slice(0, 3).join('; ')}` +
    (more > 0 ? ` and ${more} more` : '')
}

const sendSaid = (ui) => {
  const said = h('span.kit-send-said', { role: 'status' })
  const show = () => {
    const { sends, sender } = ui.store.get()
    said.textContent = sendSays({
      sends, on: ui.p.send.value > 0.5, resting: sender && ui.p.bypass?.value > 0.5
    })
    said.title = said.textContent
  }
  ui.p.send.on(show)
  ui.p.bypass?.on(show)
  onSends(ui, said, show)
  return said
}

const FOLLOWS = [
  'What it follows is the sound it works on.',
  'What it follows is what the host sends to its sidechain.',
  'What it follows is what a plugin of ours sends, a pulse at the ' +
    'tempo or the notes played to it, chosen from a list.'
]

// The parts of a send, for a plugin that is one (Kit Send) to lay out
// in its own page: `on`, the switch; `said`, who takes it; `name`,
// the field it is named in; and `strip`, how much of each band is
// sent, with `cost` and `one` beside it. `share(hz)` is how much of
// one pitch that is, from 0 to 1, for a picture.
export const sendParts = (ui) => {
  const { send } = ui.p
  const mix = sendMix(ui)
  const { cost, one, room } = mixStrip(mix)
  const on = pill('Send', false, () => send.set(send.value > 0.5 ? 0 : 1),
    '.kit-send-on', send.row.about)
  const show = () => on.setAttribute('aria-pressed', String(send.value > 0.5))
  send.on(show)
  show()
  return {
    on,
    said: sendSaid(ui),
    name: sendName(ui),
    strip: room,
    cost,
    one,
    share: (hz) => {
      const bands = bandsNow(mix)
      return bandCurve(bands, hz, bandLatency(bands))
    }
  }
}

// The Send sheet: whether this plugin's sound can be taken by others,
// what they know it by, how loud, and how much of each band is the
// plugin's work and how much the sound it was given.
const sendPanel = (ui) => () => {
  const { on, said, name, strip, cost, one } = sendParts(ui)
  return [
    h('div.kit-panel-bar', {},
      on,
      said,
      h('span.kit-space'),
      pill('Done', false, closePanel, '.kit-done')),
    h('div.kit-send-sheet', {},
      h('div.kit-send-side', {},
        name,
        h('div.kit-values', { style: '--count: 1' },
          value(ui.p.send_level, { ui }))),
      h('div.kit-send-mix', {},
        h('div.kit-send-head', {},
          h('span.kit-title', {}, 'Send mix'), cost, one),
        strip))
  ]
}

// The tool that opens it, lit while the plugin sends. A plugin that is
// a sender and nothing else is all that already and has none.
const sending = (ui) => {
  const { send } = ui.p
  if (!send || ui.store.get().sender) return null
  const button = tool('send', 'send', 'Send', () =>
    togglePanel('send', sendPanel(ui)),
  'Lets another of our plugins take this one\'s sound as its sidechain.')
  button.setAttribute('aria-haspopup', 'dialog')
  const show = () => {
    const on = send.value > 0.5
    button.setAttribute('aria-pressed', String(on))
    button.say(on ? 'Sending. Press for more' : 'Send')
  }
  send.on(show)
  show()
  return capsule(linkable(ui, button, 'Send', [send]))
}

// Every instance sidechain `k` could take from, by the names links
// go by, and the one it does.
const sendersOf = (ui, k) => {
  const { offered = [], taken = [] } = ui.store.get().sends ?? {}
  const all = linkNames(offered)
  const from = taken[k] ?? { stands: 'unset' }
  const at = all.find(({ uid }) => uid === from.uid) ??
    all.find(({ id }) => id !== '0' && id === from.id)
  const label = at?.label ??
    (from.called || from.name ? linkNames([from])[0].label : '')
  return { all, from, at, label }
}

// How the taking stands, in words, or nothing while all is well.
const TAKEN = {
  unset: () => 'Choose what it takes',
  away: (label) => (label
    ? `${label} is not here, so it hears silence`
    : 'Waiting for it to send'),
  quiet: (label) => `Nothing is coming from ${label}`,
  apart: (label) => `${label} is at a sample rate too far from this one`,
  taking: (_, late) => (late ? `${late} ms late` : 'On time')
}
export const takenSays = ({ stands, late, made }, label) => made
  ? stands === 'quiet'
      ? 'It beats while the song plays'
      : 'Made here, with nothing routed'
  : (TAKEN[stands] ?? TAKEN.unset)(label, late)

// A step to undo, one with whatever has been done since `began`. The
// one it took from until now can only be gone back to while it is here.
const takeFrom = (ui, k, uid, began) => {
  const { from } = sendersOf(ui, k)
  const put = (peer) => {
    post({ type: 'takes', input: k, peer })
    changed(ui.p[SENT_KEYS[k]])
  }
  put(uid)
  const before = from.uid ?? '0'
  const known = before !== '0' || (from.id ?? '0') === '0'
  if (known && before !== uid) {
    ui.session.record({ before, after: uid, put }, began)
  }
}
const SENT_KEYS = ['key_sent', 'key_sent_2', 'key_sent_3', 'key_sent_4']
const LEVEL_KEYS =
  ['key_taken', 'key_taken_2', 'key_taken_3', 'key_taken_4']

// How loud a sidechain is taken, at the foot of the same list, for a
// number that opens under the pill.
const levelRow = (ui, k, el) => {
  const level = ui.p[LEVEL_KEYS[k]]
  if (!level) return []
  return [['How loud it is taken', level.plain !== 0, () => floated(
    h('div.kit-pop.kit-key-level', {
      role: 'dialog', 'aria-label': level.row.title
    }, value(level, { ui })), el()), level.text]]
}

// Whether what is sent is waited for, at the foot of the list of who
// sends it: in a render, or always.
const waitRows = (ui) => {
  const wait = ui.p.key_wait
  if (!wait) return []
  return ['Wait for it in a render', 'Always wait for it'].map((name, i) =>
    [name, wait.plain === i + 1, () => {
      wait.set(wait.plain === i + 1 ? 0 : (i + 1) / 2)
    }, i ? 'later, on time' : ''])
}

// What can be taken that no plugin sends: the notes that are played to
// this one, and a pulse at the tempo, which opens a list of its own for
// how far apart, and another for how long once it is chosen.
const madeRows = (ui, k, take, el) => {
  const { made } = ui.store.get().sends ?? {}
  if (!made) return []
  const { from } = sendersOf(ui, k)
  const using = ui.p[SENT_KEYS[k]].value > 0.5
  const step = made.pulses.findIndex(({ ids }) => ids.includes(from.id))
  const length = step < 0 ? 1 : made.pulses[step].ids.indexOf(from.id)
  const mark = (on) => on && using ? 'chosen' : 'blank'
  const list = (rows, first) => () => {
    const box = el().getBoundingClientRect()
    popup(rows, [box.left, box.bottom + 6], Math.max(0, first))
  }
  const rates = made.pulses.map(({ name, ids }, i) =>
    [name, mark(i === step), '', () => take(ids[length])])
  const lengths = made.lengths.map((name, i) =>
    [name, mark(i === length), '', () => take(made.pulses[step].ids[i])])
  return [
    ['A pulse at the tempo', step >= 0 && using, list(rates, step),
      step < 0 ? '' : made.pulses[step].name],
    ...(step >= 0 && using
      ? [['How long each pulse is', false, list(lengths, length),
          made.lengths[length]]]
      : []),
    ['Notes played to it', from.id === made.notes && using,
      () => take(made.notes)]
  ]
}

// The pill that says whose sound a sidechain takes and opens the list
// of them. `opts.routed` puts the host's own routing at the head of
// the list, for a page with no other way to choose between the two.
export const senderPick = (ui, k = 0, opts = {}) => {
  const sent = ui.p[SENT_KEYS[k]]
  if (!sent) return null
  const title = opts.title ?? 'Takes from'
  const el = picker(title, {
    said: () => {
      if (opts.routed && sent.value <= 0.5) return 'Routed by the host'
      return sendersOf(ui, k).label || 'Choose one'
    },
    items: () => {
      const { all, at } = sendersOf(ui, k)
      const using = sent.value > 0.5
      const take = (uid) => {
        const began = ui.session.begun()
        if (!using) sent.set(1)
        takeFrom(ui, k, uid, began)
      }
      const rows = all.map((one) => [
        one.label, one === at && (using || !opts.routed),
        () => take(one.uid), one.id === '0' ? 'will send' : ''
      ])
      return [
        ...(opts.routed
          ? [['Routed by the host', !using, () => sent.set(0)]]
          : []),
        ...rows,
        ...(rows.length
          ? []
          : [['No other DAP plugin is open', false, () => {}]]),
        ...madeRows(ui, k, take, () => el),
        ...(using || opts.routed ? levelRow(ui, k, () => el) : []),
        ...(using && !sendersOf(ui, k).from.made ? waitRows(ui) : [])
      ]
    }
  })
  el.classList.add('kit-sender-pick')
  const show = () => {
    el.refresh()
    const { from, label } = sendersOf(ui, k)
    el.toggleAttribute('data-away', sent.value > 0.5 &&
      ['away', 'apart'].includes(from.stands) && Boolean(label))
  }
  sent.on(show)
  onSends(ui, el, show)
  return tipped(el, () => {
    const { from, label } = sendersOf(ui, k)
    return {
      title,
      text: opts.routed && sent.value <= 0.5
        ? 'The track the host routes here, another of our plugins, a ' +
          'pulse at the tempo or the notes played to it.'
        : `${takenSays(from, label)}.`
    }
  })
}

// ---- stereo: how alike the two sides are, and the sheet behind it

// What of the sound a stereo reading is made from, or null when no
// audio runs.
const stereoNow = (ui) => {
  const { signal } = ui.store.get()
  if (!signal?.output?.length) return null
  const { left, right } = sidesOf(signal)
  return {
    // As the plugin measured it from every sample, where it says; if
    // not, from what was sent, which is a glance at the last of it.
    alike: signal.alike ?? alikeOf(left, right),
    leans: signal.leans ?? leansOf(left, right),
    mid: peakDb(signal.output),
    side: peakDb(signal.side ?? []),
    signal
  }
}

// Readings that follow the sound, each eased: `on(fn)` calls `fn`
// with `{ alike, leans, mid, side, signal }`, or with null while nothing
// plays, for as long as `el` is on the page.
const stereoFeed = (ui, el, fn) => {
  let shown = null
  ui.store.on((state, prev) => {
    if (state.signal === prev.signal || !el.isConnected) return
    const now = stereoNow(ui)
    const ease = (key) => (now[key] === null
      ? null
      : eased(shown?.[key] ?? null, now[key]))
    // A measure the plugin made looks back a third of a second
    // already, and is shown as it is.
    const measured = now?.signal.alike !== undefined
    shown = now && {
      alike: measured ? now.alike : ease('alike'),
      leans: measured ? now.leans : ease('leans'),
      mid: ease('mid'),
      side: ease('side'),
      signal: now.signal
    }
    fn(shown)
  })
  fn(null)
}

// As the meters beside it write a level: a plain sign, one place.
const signed = (v) => `${v < 0 ? '-' : '+'}${Math.abs(v).toFixed(1)}`

// How far the line of which way the sound leans runs either side, in
// dB: past twelve a side is all but alone, and its number still tells.
const LEANS_SHOWN = 12

// The two lines under the listen pills, each with its number: where
// between opposite and the same the two sides are now, and which of
// them is the louder; and before them the button that opens the Stereo
// sheet. The lines are only read; the button is the way in.
const alike = (ui) => {
  const reading = (name, as) => {
    const dot = h(`i.${as}-dot`)
    const said = h(`output.${as}-said`)
    const line = h(`div.${as}-line`, { role: 'img' },
      h(`i.${as}-track`), h(`i.${as}-middle`), dot)
    const row = h(`div.${as}-row`, {},
      h(`span.${as}-name`, {}, name), line, said)
    return { row, dot, said, line }
  }
  const { row, dot, said, line } = reading('Alike', 'kit-alike')
  const leaning = reading('Leans', 'kit-leans')
  const button = h('button.kit-stereo-open', {
    type: 'button',
    'aria-haspopup': 'dialog',
    'aria-pressed': 'false',
    'aria-label': 'Stereo',
    onclick: () => togglePanel('stereo', stereoPanel(ui))
  }, icon('stereo'))
  const el = h('div.kit-alike', {},
    tipped(button, (help) => ({
      title: 'Stereo',
      text: help
        ? 'Left against right as a picture, which of them is louder, the ' +
          'middle and the sides as levels, and a guard that keeps bass ' +
          'off the sides.'
        : ''
    })),
    h('div.kit-alike-rows', {}, row, leaning.row))
  window.addEventListener('kit-panel', () => {
    if (!el.isConnected) return
    const open = document.querySelector('.kit-sheet')?.dataset.panel
    button.setAttribute('aria-pressed', String(open === 'stereo'))
  })
  // The plugin's side does the sum, so it is told how far back to look:
  // as it comes, there is nothing to say.
  ui.stereo.read = true
  let back = PREF_DEFAULTS.back
  const tellBack = () => {
    if (!el.isConnected || prefs.back === back) return
    back = prefs.back
    post({ type: 'look-back', seconds: parseFloat(back) })
  }
  window.addEventListener('kit-prefs', tellBack)
  requestAnimationFrame(tellBack)
  stereoFeed(ui, el, (now) => {
    const at = now?.alike ?? null
    if (now) {
      const { stereo } = ui
      stereo.at = soundAt(now.signal, stereo.at)
      stereo.trace = alikeTrace(
        stereo.trace, stereo.at, now.alike, now.leans)
    }
    dot.hidden = at === null
    dot.style.setProperty('--at', String(((at ?? 0) + 1) / 2))
    said.textContent = at === null ? '' : signed(at)
    line.setAttribute('aria-label', at === null
      ? 'How alike the left and the right are: nothing is playing'
      : `The left and the right are ${signed(at)} alike, ` +
        'from minus one, opposite, to one, the same')
    if (at !== null && at < 0) el.dataset.under = 'true'
    else delete el.dataset.under
    const leans = now?.leans ?? null
    leaning.dot.hidden = leans === null
    leaning.dot.style.setProperty('--at',
      String(clamp((leans ?? 0) / LEANS_SHOWN / 2 + 0.5)))
    leaning.said.textContent = leansSays(leans)
    leaning.line.setAttribute('aria-label', leansAloud(leans))
  })
  return el
}

// Which way it leans, for a reader who cannot see the line.
const leansAloud = (db) => {
  if (db === null) return 'Which side is louder: nothing is playing'
  if (leansBy(db) === '0.0') {
    return 'The left and the right are as loud as each other'
  }
  const [one, other] = db < 0 ? ['left', 'right'] : ['right', 'left']
  return Math.abs(db) >= LEANS_MOST
    ? `Only the ${one} is playing`
    : `The ${one} is ${leansBy(db)} dB louder than the ${other}`
}

// How many seconds into the sound a lot of it is: by the host's count
// where it gives one, and where it does not, a thirtieth of a second
// after the lot before.
const soundAt = (signal, last) => (signal.at === undefined
  ? (last === null ? 0 : last + 1 / 30)
  : signal.at / signal.rate)

// A canvas kept as sharp as the screen and drawn again whenever its
// room, the theme or the zoom changes: `draw(ctx, w, h, ink)` draws
// it, `ink(name)` being one of the page's own colours. Gives back
// what asks for it to be drawn again, on the next frame.
const drawn = (el, canvas, draw) => {
  const paint = () => {
    const [w, high] = [canvas.clientWidth, canvas.clientHeight]
    if (!w || !high) return
    const app = homeEl()
    const density = (window.devicePixelRatio || 1) *
      (Number(app?.style.zoom) || 1)
    canvas.width = Math.round(w * density)
    canvas.height = Math.round(high * density)
    const ctx = canvas.getContext('2d')
    ctx.setTransform(density, 0, 0, density, 0, 0)
    const style = getComputedStyle(el)
    draw(ctx, w, high, (name) => style.getPropertyValue(name).trim())
  }
  let queued = false
  const ask = () => {
    if (queued) return
    queued = true
    requestAnimationFrame(() => { queued = false; paint() })
  }
  ;['kit-theme', 'resize'].forEach((name) =>
    window.addEventListener(name, () => { if (el.isConnected) ask() }))
  new ResizeObserver(ask).observe(canvas)
  return ask
}

const stroke = (ctx, points, close = false) => {
  ctx.beginPath()
  points.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)))
  if (close) ctx.closePath()
  ctx.stroke()
}

// Left against right, turned so the middle stands upright: a sound in
// the middle is a line up and down, one on the sides alone a line
// across, and the left and the right alone lie along the two dashed
// diagonals. It remembers a second of sound, the older the fainter,
// so where the sound has been is seen beside where it is. `view()`
// says which way it is drawn: every sample a dot, or a fan of rays,
// how far the sound reaches in each direction. A sample that clipped on
// either side is red, and so is a ray with one along it.
const stereoPicture = (ui, view) => {
  const canvas = h('canvas')
  const el = h('div.kit-stereo-picture', {
    role: 'img', 'aria-label': 'Left against right: nothing is playing'
  }, canvas)
  let trail = []
  let gain = null
  // The furthest it has reached each way since the sheet was opened, as
  // a faint line round all of it.
  let ever = null
  const round = (ctx, ink, x, y, r) => {
    ctx.strokeStyle = ink('--ink')
    ctx.lineWidth = 1
    ctx.lineJoin = 'round'
    ctx.globalAlpha = 0.35
    stroke(ctx, roundOf(ever).map(([a, up]) => [x + a * r, y - up * r]), true)
    ctx.globalAlpha = 1
  }
  // Up is the middle and across the sides, the left to the left: full
  // scale on one side alone reaches the edge. It shows a shape, not a
  // level, which the figures beside it give: the loudest point is
  // drawn most of the way to the edge, however quiet the sound, up to
  // forty times.
  const dots = (ctx, size, ink) => {
    const [c, r] = [size / 2, size / 2 - 2]
    ctx.lineWidth = 1
    ctx.strokeStyle = ink('--edge')
    stroke(ctx, [[c, c - r], [c + r, c], [c, c + r], [c - r, c]], true)
    ctx.strokeStyle = ink('--track')
    stroke(ctx, [[c, c - r], [c, c + r]])
    stroke(ctx, [[c - r, c], [c + r, c]])
    ctx.setLineDash([2, 4])
    stroke(ctx, [[c - r / 2, c - r / 2], [c + r / 2, c + r / 2]])
    stroke(ctx, [[c + r / 2, c - r / 2], [c - r / 2, c + r / 2]])
    ctx.setLineDash([])
    ctx.fillStyle = ink('--soft')
    ctx.font = '10px ' + ink('--font')
    ctx.fillText('L', c - r / 2 - 12, c - r / 2 - 2)
    ctx.fillText('R', c + r / 2 + 6, c - r / 2 - 2)
    const newest = trail[trail.length - 1]
    if (!newest) return
    if (ever) round(ctx, ink, c, c, r)
    const clipped = []
    ctx.fillStyle = ink('--ink')
    trail.forEach((moment) => {
      const { at, output, side } = moment
      // The sound now as it always was, some five hundred points of
      // it, and what came before as a haze behind it: a fifth as
      // many points, and at most under half the ink.
      const now = moment === newest
      const every = Math.max(1, Math.ceil(output.length / (now ? 512 : 96)))
      ctx.globalAlpha = now ? 0.7 : 0.3 * trailInk(newest.at - at)
      output.forEach((m, i) => {
        const s = side[i] ?? 0
        const [x, y] = [c - s * gain * r, c - m * gain * r]
        // One that clipped is never one of those passed over, and goes
        // on last, where nothing covers it.
        if (clippedAt(m, s)) clipped.push([x, y, now ? 1 : ctx.globalAlpha * 2])
        else if (i % every === 0) ctx.fillRect(x - 0.75, y - 0.75, 1.5, 1.5)
      })
    })
    // Of very many, as many as still show where they are.
    const some = Math.ceil(clipped.length / 400)
    ctx.fillStyle = ink('--z-red')
    clipped.forEach(([x, y, alpha], i) => {
      if (i % some) return
      ctx.globalAlpha = alpha
      ctx.fillRect(x - 1.25, y - 1.25, 2.5, 2.5)
    })
    ctx.globalAlpha = 1
  }
  // Half a circle standing on the middle of the square: straight up
  // is the middle, flat to either side is the sides alone, and the
  // left and the right alone are the two dashed lines half way over.
  const fan = (ctx, size, ink) => {
    const r = size / 2 - 2
    const [cx, cy] = [size / 2, size / 2 + r / 2]
    const out = (ray, far, rays) => {
      const a = (ray / (rays - 1) - 0.5) * Math.PI
      return [cx + Math.sin(a) * far * r, cy - Math.cos(a) * far * r]
    }
    ctx.lineWidth = 1
    ctx.strokeStyle = ink('--edge')
    ctx.beginPath()
    ctx.arc(cx, cy, r, Math.PI, 0)
    ctx.closePath()
    ctx.stroke()
    ctx.strokeStyle = ink('--track')
    stroke(ctx, [[cx, cy], [cx, cy - r]])
    ctx.setLineDash([2, 4])
    stroke(ctx, [[cx, cy], out(1, 1, 5)])
    stroke(ctx, [[cx, cy], out(3, 1, 5)])
    ctx.setLineDash([])
    ctx.fillStyle = ink('--soft')
    ctx.font = '10px ' + ink('--font')
    const [lx, ly] = out(1, 1, 5)
    ctx.fillText('L', lx - 14, ly - 2)
    ctx.fillText('R', 2 * cx - lx + 8, ly - 2)
    const newest = trail[trail.length - 1]
    if (!newest) return
    ctx.strokeStyle = ink('--ink')
    ctx.lineWidth = 1.5
    // Where the sound has been is one fainter fan behind: the
    // furthest each ray reached in the second gone, drawing in as
    // that moment fades. Rays laid over rays would only fill it in.
    const fans = trail.map((moment) => ({
      ink: moment === newest ? 1 : trailInk(newest.at - moment.at),
      reach: fanOf(moment.output, moment.side)
    }))
    const been = fans[0].reach.map((_, ray) =>
      Math.max(...fans.map(({ ink, reach }) => reach[ray] * ink)))
    // As with the dots it shows a shape and not a level: the longest
    // ray of the second gone is drawn most of the way to the edge.
    const by = Math.min(40, 0.85 / Math.max(...been, 1e-6))
    const marked = fanClips(newest.output, newest.side)
    const rays = (reach, alpha, marks = []) => {
      ctx.globalAlpha = alpha
      reach.forEach((far, ray) => {
        if (!far) return
        ctx.strokeStyle = ink(marks[ray] ? '--z-red' : '--ink')
        stroke(ctx, [[cx, cy], out(ray, Math.min(1, far * by), reach.length)])
      })
    }
    if (ever) {
      ctx.save()
      ctx.beginPath()
      ctx.rect(0, 0, size, cy)
      ctx.clip()
      round(ctx, ink, cx, cy, r)
      ctx.restore()
    }
    rays(been, 0.22)
    rays(fans[fans.length - 1].reach, 0.8, marked)
    ctx.globalAlpha = 1
  }
  const ask = drawn(el, canvas, (ctx, w, _high, ink) => {
    el.dataset.view = view()
    ;(view() === 'fan' ? fan : dots)(ctx, w, ink)
  })
  stereoFeed(ui, el, (now) => {
    trail = now ? stereoTrail(trail, now.signal) : []
    const newest = trail[trail.length - 1]
    if (newest) {
      // The picture's size follows the sound's, eased, so what it
      // remembers is not redrawn at a new size every time.
      const far = newest.output.reduce((top, m, i) =>
        Math.max(top, Math.abs(m) + Math.abs(newest.side[i] ?? 0)), 0)
      const fits = Math.min(40, 0.85 / Math.max(far, 1e-6))
      gain = eased(gain, fits, 0.25)
      // By what fits it and not what it is eased to, so it never lies
      // outside the picture's edge.
      if (far > 0) {
        ever = furthest(ever, fanOf(newest.output, newest.side), fits)
      }
    } else {
      gain = null
    }
    el.setAttribute('aria-label', now
      ? `Left against right: ${signed(now.alike)} alike. ` +
        leansAloud(now.leans)
      : 'Left against right: nothing is playing')
    ask()
  })
  helped(el, 'Left against right', 'Straight up is the middle, across is ' +
    'the sides alone, and the dashed lines are the left and the right. The ' +
    'faint line is round all the sound has done since you opened this.')
  return [el, ask]
}

// How alike the two sides have been over the last ten seconds: the
// number on the glass, drawn against time, newest at the right. Under
// nought it is filled in red, so a moment when a mono speaker would
// have lost the sound is still there to be seen after it has passed.
const stereoTrace = (ui) => {
  const canvas = h('canvas')
  const el = h('div.kit-stereo-strip.kit-stereo-trace', {},
    h('div.kit-strip-name', {},
      h('span', {}, 'Alike, the last ten seconds'), h('span', {}, 'now')),
    h('div.kit-strip-room', { role: 'img' }, canvas))
  const room = el.lastChild
  const ask = drawn(el, canvas, (ctx, w, high, ink) => {
    const trace = ui.stereo.trace
    const y = (v) => high / 2 - v * (high / 2 - 3)
    ctx.lineWidth = 1
    ctx.strokeStyle = ink('--track')
    stroke(ctx, [[0, y(0)], [w, y(0)]])
    const newest = trace[trace.length - 1]
    if (!newest) return
    const x = (at) => w - (newest.at - at) / ALIKE_REMEMBERS * w
    const points = trace.map(({ at, alike }) => [x(at), y(alike)])
    ctx.fillStyle = ink('--z-red')
    ctx.globalAlpha = 0.5
    ctx.beginPath()
    ctx.moveTo(points[0][0], y(0))
    trace.forEach(({ at, alike }) => ctx.lineTo(x(at), y(Math.min(alike, 0))))
    ctx.lineTo(w, y(0))
    ctx.closePath()
    ctx.fill()
    ctx.globalAlpha = 1
    ctx.strokeStyle = ink('--ink')
    ctx.lineWidth = 1.5
    ctx.lineJoin = 'round'
    stroke(ctx, points)
  })
  ui.store.on((state, prev) => {
    if (state.signal === prev.signal || !el.isConnected) return
    const trace = ui.stereo.trace
    const under = trace.filter(({ alike }) => alike < 0).length
    room.setAttribute('aria-label', !trace.length
      ? 'How alike the two sides have been: nothing has played'
      : under
        ? 'How alike the two sides have been over the last ten seconds: ' +
          'under nought for some of it'
        : 'How alike the two sides have been over the last ten seconds: ' +
          'over nought throughout')
    ask()
  })
  return el
}

// Which side has been the louder over the same ten seconds: the line on
// the glass turned upright, the left over the middle and the right under
// it, twelve dB to each edge.
const leansTrace = (ui) => {
  const canvas = h('canvas')
  const el = h('div.kit-stereo-strip.kit-stereo-trace.kit-leans-trace', {},
    h('div.kit-strip-name', {},
      h('span', {}, 'Leans, the last ten seconds'), h('span', {}, 'now')),
    h('div.kit-strip-room', { role: 'img' }, canvas))
  const room = el.lastChild
  const seen = () => ui.stereo.trace
    .filter(({ leans }) => leans !== undefined && leans !== null)
  const ask = drawn(el, canvas, (ctx, w, high, ink) => {
    const y = (db) =>
      high / 2 + clamp(db / LEANS_SHOWN, -1, 1) * (high / 2 - 3)
    ctx.lineWidth = 1
    ctx.strokeStyle = ink('--track')
    stroke(ctx, [[0, y(0)], [w, y(0)]])
    ctx.fillStyle = ink('--soft')
    ctx.font = '10px ' + ink('--font')
    ctx.fillText('L', 0, 10)
    ctx.fillText('R', 0, high - 3)
    const trace = seen()
    const newest = trace[trace.length - 1]
    if (!newest) return
    ctx.strokeStyle = ink('--ink')
    ctx.lineWidth = 1.5
    ctx.lineJoin = 'round'
    stroke(ctx, trace.map(({ at, leans }) =>
      [w - (newest.at - at) / ALIKE_REMEMBERS * w, y(leans)]))
  })
  ui.store.on((state, prev) => {
    if (state.signal === prev.signal || !el.isConnected) return
    const all = seen().map(({ leans }) => leans)
    room.setAttribute('aria-label', all.length
      ? 'Which side has been the louder over the last ten seconds: from ' +
        `${leansSays(Math.min(...all))} to ${leansSays(Math.max(...all))} dB`
      : 'Which side has been the louder: nothing has played')
    ask()
  })
  return el
}

// How much of the sound is on the sides at each pitch, from 20 Hz to
// 20 kHz: nothing at the bottom, all of it at the top. Where the
// plugin has the guard for bass on the sides, its corner is a line on
// this, and dragging anywhere along the strip puts it there: the bass
// on the sides is seen where it is, and the guard is put under it.
// Under it, in five bands of the same pitches (`spread::WIDE`), is how
// alike the two sides are and which of them is the louder.
//
// Where the five part is a person's to move. It is how the sound is
// looked at and no setting of it, so it is kept as the density is, for
// every editor, and told to the plugin's side, which does the sum.
const BORDERS = [1, 2, 3, 4].map((k) => 1000 ** (k / 5) * 20)
const BORDERS_KEY = 'kit-stereo-borders'
// The least of the strip a band has, so that what it says fits in it: an
// octave.
const NARROWEST = Math.log(2) / Math.log(1000)
export const bordersFrom = (text) => {
  try {
    const kept = JSON.parse(text)
    const edges = [20, ...kept, 20000].map(spreadT)
    const fits = kept.length === 4 && edges.every((t, k) =>
      !k || t - edges[k - 1] >= NARROWEST - 1e-6)
    return fits ? kept : BORDERS
  } catch { return BORDERS }
}
// One of them put at `t` along the strip, and no nearer the next than a
// band is wide.
export const borderAt = (borders, k, t) => {
  const edges = [20, ...borders, 20000].map(spreadT)
  const at = clamp(t, edges[k] + NARROWEST, edges[k + 2] - NARROWEST)
  return borders.map((hz, i) => (i === k ? Math.round(spreadHz(at)) : hz))
}
// A band in words, to two figures.
export const bandSaid = (lo, hi) => {
  const [a, b] = [lo, hi].map((hz) => Number(hz.toPrecision(2)))
  const unit = (hz) => (hz < 1000 ? 'hertz' : 'kilohertz')
  const n = (hz) => (hz < 1000 ? hz : hz / 1000)
  return unit(a) === unit(b)
    ? `${n(a)} to ${n(b)} ${unit(b)}`
    : `${n(a)} ${unit(a)} to ${n(b)} ${unit(b)}`
}
const spreadBands = (ui, el) => {
  let borders = bordersFrom(readKept(BORDERS_KEY))
  const named = (i) =>
    bandSaid(borders[i - 1] ?? 20, borders[i] ?? 20000)
  const cells = [0, 1, 2, 3, 4].map(() => [
    h('span.kit-band-alike'), h('span.kit-band-leans'),
    h('small.kit-band-alike'), h('small.kit-band-leans')])
  const row = h('div.kit-spread-bands', { role: 'list' },
    cells.map((both) => h('span', { role: 'listitem' }, both)))
  let eases = cells.map(() => null)
  let last
  // What they said over the last ten seconds of sound.
  let past = []
  const show = (bands, signal) => {
    if (bands && signal) {
      const at = soundAt(signal, past[past.length - 1]?.at ?? null)
      if (at < past[past.length - 1]?.at) past = []
      past = [...past.filter((was) => at - was.at < ALIKE_REMEMBERS),
        { at, bands }]
    }
    const most = furthestBands(past)
    const under = (el) => el.toggleAttribute('data-under',
      el.textContent.startsWith('-') && el.textContent !== '-0.0')
    // Eased as the strip is, and a band gone silent says nothing.
    eases = cells.map((_, i) => bands?.[i]
      ? bands[i].map((v, k) => eased(eases[i]?.[k] ?? null, v, 0.4))
      : null)
    cells.forEach(([alike, leans, least, furthest], i) => {
      const [far, by] = eases[i] ?? [null, null]
      const [low, wide] = most[i] ?? [null, null]
      alike.textContent = far === null ? '' : signed(far)
      leans.textContent = leansSays(by)
      least.textContent = low === null ? '' : signed(low)
      furthest.textContent = leansSays(wide)
      under(alike)
      under(least)
      alike.parentNode.setAttribute('aria-label', far === null
        ? `${named(i)}: silent`
        : `${named(i)}: ${signed(far)} alike. ${leansAloud(by)}. ` +
          `Over ten seconds, ${signed(low)} at the least`)
    })
  }
  ui.store.on((state) => {
    const bands = state.signal?.bands ?? null
    if (bands === last || !el.isConnected) return
    last = bands
    show(bands, state.signal)
  })
  const grips = borders.map((_, k) => {
    const grip = h('div.kit-spread-border', {
      tabindex: 0,
      role: 'slider',
      'aria-label': `Border ${k + 1} of the bands`,
      'aria-valuemin': 20,
      'aria-valuemax': 20000
    }, h('span'))
    const to = (t) => put(borderAt(borders, k, t))
    let held = null
    grip.addEventListener('pointerdown', (event) => {
      if (event.button !== 0) return
      grip.setPointerCapture(event.pointerId)
      // From where on it was taken hold of, so it does not jump.
      held = event.clientX - grip.getBoundingClientRect().left -
        grip.getBoundingClientRect().width / 2
      grip.dataset.held = 'true'
    })
    grip.addEventListener('pointermove', (event) => {
      if (held === null) return
      const box = row.getBoundingClientRect()
      to((event.clientX - held - box.left) / box.width)
    })
    ;['pointerup', 'pointercancel'].forEach((name) =>
      grip.addEventListener(name, () => {
        held = null
        delete grip.dataset.held
      }))
    grip.addEventListener('dblclick', () => put(BORDERS))
    grip.addEventListener('keydown', (event) => {
      const by = {
        ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1
      }[event.key]
      if (!by) return
      event.preventDefault()
      // A semitone a press, an octave with Shift, as the Mix's borders.
      to(spreadT(borders[k] * 2 ** (by * (event.shiftKey ? 1 : 1 / 12))))
    })
    return tipped(grip, (help) => ({
      title: `Border, ${hzText(borders[k])}`,
      text: help
        ? 'Drag it, or use the arrow keys, to move where two bands part. ' +
          'Double-click to put all four back. Every editor has them where ' +
          'you leave them, and nothing you hear changes.'
        : ''
    }))
  })
  const lay = () => {
    const edges = [20, ...borders, 20000].map(spreadT)
    row.style.gridTemplateColumns = edges.slice(1)
      .map((t, k) => `minmax(0, ${(t - edges[k]).toFixed(4)}fr)`).join(' ')
    grips.forEach((grip, k) => {
      grip.style.left = `${edges[k + 1] * 100}%`
      grip.firstChild.textContent = hzText(borders[k])
      grip.setAttribute('aria-valuenow', Math.round(borders[k]))
      grip.setAttribute('aria-valuetext', hzText(borders[k]))
    })
    if (borders !== BORDERS || moved) post({ type: 'borders', hz: borders })
    show(last)
  }
  let moved = false
  const put = (next) => {
    moved = true
    borders = next
    writeKept(BORDERS_KEY, next === BORDERS ? null : JSON.stringify(next))
    lay()
  }
  lay()
  return h('div.kit-spread-by', {}, tipped(row, (help) => ({
    title: 'Alike and leans, by band',
    text: help
      ? 'How alike the two sides are in each band, from +1 for the same ' +
        'to -1 for upside down, and which is louder by how many dB. ' +
        'Under them, the furthest each went in the last ten seconds. ' +
        'Drag a line between two of them to move where they part.'
      : ''
  })), grips)
}
const stereoSpread = (ui, guard, slope, taken) => {
  const canvas = h('canvas')
  const room = h('div.kit-strip-room', { role: 'img' }, canvas)
  const el = h('div.kit-stereo-strip.kit-stereo-spread', {},
    h('div.kit-strip-name', {},
      h('span', {}, 'On the sides, by pitch; alike and leans, by band'),
      guard
        ? h('span', {},
          h('span.kit-spread-drag', {}, 'Drag for Sides from'),
          h('span.kit-spread-before', {}, h('i'), 'Before the guard'))
        : null),
    room,
    h('div.kit-strip-ends', { 'aria-hidden': 'true' },
      ['20 Hz', '200', '2 kHz', '20 kHz'].map((at) => h('span', {}, at))))
  el.append(spreadBands(ui, el))
  let shown = null
  // The same as it goes into the guard, while that is at work.
  let before = null
  let from = null
  let held = false
  const ask = drawn(el, canvas, (ctx, w, high, ink) => {
    const y = (v) => high - 2 - v * (high - 6)
    ctx.lineWidth = 1
    ctx.strokeStyle = ink('--track')
    stroke(ctx, [[0, high - 1], [w, high - 1]])
    // Each run of steps with sound in them is its own shape: nothing
    // is drawn across a gap where there is none.
    const runsOf = (shares) => (shares ?? []).reduce((all, v, i) => {
      if (v === null) return [...all, []]
      const point = [(i + 0.5) / shares.length * w, y(v)]
      return [...all.slice(0, -1), [...all[all.length - 1], point]]
    }, [[]]).filter((run) => run.length)
    // What was there before the guard, dashed and behind: between the
    // two lines is what it takes.
    ctx.strokeStyle = ink('--soft')
    ctx.lineWidth = 1.5
    ctx.setLineDash([3, 3])
    runsOf(before).filter((run) => run.length > 1)
      .forEach((run) => stroke(ctx, run))
    ctx.setLineDash([])
    runsOf(shown).forEach((run) => {
      ctx.fillStyle = ink('--ink')
      ctx.globalAlpha = 0.18
      ctx.beginPath()
      ctx.moveTo(run[0][0], high - 1)
      run.forEach(([px, py]) => ctx.lineTo(px, py))
      ctx.lineTo(run[run.length - 1][0], high - 1)
      ctx.closePath()
      ctx.fill()
      ctx.globalAlpha = 1
      ctx.strokeStyle = ink('--ink')
      ctx.lineWidth = 1.5
      ctx.lineJoin = 'round'
      // One step alone is a mark, not a line.
      stroke(ctx, run.length > 1 ? run : [[run[0][0] - 2, run[0][1]], [run[0][0] + 2, run[0][1]]])
    })
    if (!guard) return
    const hz = guard.plain
    if (hz <= 0) return
    // Under the guard the sides are kept in the middle: a wash over
    // that part, as high as how much of them is taken, and the line
    // itself, in the colour of what is being touched while it is.
    const gx = spreadT(hz) * w
    ctx.fillStyle = ink('--ink')
    ctx.globalAlpha = 0.07
    ctx.fillRect(0, 0, gx, high * (taken ? taken.plain / 100 : 1))
    ctx.globalAlpha = 1
    ctx.strokeStyle = ctx.fillStyle = ink(held ? '--touch' : '--ink')
    ctx.lineWidth = 1
    stroke(ctx, [[gx, 0], [gx, high]])
    ctx.beginPath()
    ctx.roundRect(gx - 3, high / 2 - 9, 6, 18, 3)
    ctx.fill()
  })
  const says = () => {
    const has = (shown ?? []).some((v) => v !== null)
    const low = (shown ?? []).slice(0, 12).filter((v) => v !== null)
    const bass = low.length ? Math.max(...low) : 0
    const was = (before ?? []).slice(0, 12).filter((v) => v !== null)
    room.setAttribute('aria-label', !has
      ? 'How much of the sound is on the sides at each pitch: ' +
        'nothing has played long enough to say'
      : `How much of the sound is on the sides at each pitch. Below 110 hertz, ` +
        `at most ${Math.round(bass * 100)} percent` +
        (was.length
          ? `, and ${Math.round(Math.max(...was) * 100)} before the guard.`
          : '.') +
        (guard
          ? ` Sides from: ${guard.text || describe(guard.row, guard.value)}` +
            (slope && guard.plain > 0
              ? `, ${slope.row.choices[slope.plain]}` +
                `${taken?.plain < 100 ? `, ${Math.round(taken.plain)}% taken` : ''}.`
              : '.')
          : ''))
  }
  let last = null
  ui.store.on((state, prev) => {
    if (state.signal === prev.signal || !el.isConnected) return
    const spread = state.signal?.spread ?? null
    if (spread === last) return
    last = spread
    // Each step eased on its own, and a step with nothing in it is
    // nothing at once.
    shown = spread && spread.map((v, i) =>
      (v === null ? null : eased(shown?.[i] ?? null, v, 0.4)))
    const came = state.signal?.before ?? null
    before = came && came.map((v, i) =>
      (v === null ? null : eased(before?.[i] ?? null, v, 0.4)))
    el.toggleAttribute('data-before', Boolean(before))
    says()
    ask()
  })
  if (guard) {
    guard.on(() => { says(); ask() })
    slope?.on(says)
    taken?.on(() => { says(); ask() })
    room.dataset.drag = 'true'
    const to = (event) => {
      const box = room.getBoundingClientRect()
      const t = (event.clientX - box.left) / box.width
      guard.move(normOf(guard.row, guardAt(guard.row, t)))
    }
    room.addEventListener('pointerdown', (event) => {
      if (event.button !== 0) return
      from = true
      held = true
      room.setPointerCapture(event.pointerId)
      guard.begin()
      ui.touch(guard.row.key)
      to(event)
    })
    room.addEventListener('pointermove', (event) => { if (from) to(event) })
    const stop = () => {
      if (!from) return
      from = null
      held = false
      guard.end()
      ui.touch(null)
      ask()
    }
    room.addEventListener('pointerup', stop)
    room.addEventListener('pointercancel', stop)
  }
  says()
  return el
}

// One figure of the Stereo sheet: only read.
const stereoFigure = (name, key) => {
  const number = h('span.kit-number')
  const unit = h('span.kit-unit')
  const title = h('span.kit-title', {}, name)
  const el = h('div.kit-control.kit-setting.kit-figure', { 'data-figure': key },
    title, h('output.kit-value', {}, number, unit))
  return [el, (text, units = '', more = '') => {
    title.textContent = `${name}${more}`
    number.textContent = text
    unit.textContent = text && units ? ` ${units}` : ''
  }]
}

// Where the guard for bass on the sides is, by the two settings that say
// (`kit::sides_from`, `kit::sides_higher`): up to where the first ends by
// that alone, and past it by both, so that going from one to the other
// is never a jump. `cornerMoves` is where a corner puts each.
export const cornerMoves = (ends, hz) => hz <= ends
  ? { from: Math.round(hz / 5) * 5, higher: 0 }
  : { from: ends, higher: Math.round(hz / 10) * 10 }

// The guard for bass on the sides, in a row of its own under the
// figures: where it is, how fast it falls (`kit::sides_slope`), how much
// of the bass it takes (`kit::sides_taken`) and how much of that the
// middle gets (`kit::sides_makeup`), and the
// headphones, for only what it takes. What is heard is never a setting:
// it ends with the sheet, with Escape, and with the guard.
const guardRow = (ui, guard, slope, taken, makeup) => {
  if (!slope && !makeup) return value(guard, { ui })
  let heard = false
  let saying = null
  const hear = (on) => {
    if (on === heard || (on && guard.plain <= 0)) return
    heard = on
    clearInterval(saying)
    hearBand('guard', on ? 0 : -1)
    if (on) {
      saying = setInterval(() => hearBand('guard', 0), 1000)
      window.dispatchEvent(new CustomEvent('kit-hear', { detail: 'guard' }))
    }
    show()
  }
  const ears = roundButton('ears', 'Hear what is taken', undefined,
    HEAR_HELP)
  ears.classList.add('kit-eq-hear')
  clickOrHold(ears, () => heard, hear)
  const show = () => {
    ears.disabled = guard.plain <= 0
    ears.setAttribute('aria-pressed', String(heard))
  }
  guard.on(() => {
    if (guard.plain <= 0) hear(false)
    show()
  })
  window.addEventListener('kit-hear', (event) => {
    if (event.detail === 'guard' || !heard) return
    // Another has asked for its own already: nothing is sent.
    heard = false
    clearInterval(saying)
    show()
  })
  window.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') hear(false)
  })
  window.addEventListener('kit-panel', () => hear(false))
  show()
  return h('div.kit-values.kit-stereo-guard', {},
    value(guard, { ui }),
    slope && menu(slope, { ui, title: 'Slope', says: withUnit }),
    taken && value(taken, { ui, title: 'Taken' }),
    makeup && value(makeup, { ui, title: 'Makeup' }),
    ears)
}

// The Stereo sheet: the picture of left against right, how alike the
// two are, which of them is the louder, how loud the middle and the
// sides are, the guard for bass on the sides where the plugin has one
// (`kit::sides_from`), and Mono, which is the listen pills' Mid by
// another name: the middle alone is exactly what a mono speaker plays.
const stereoPanel = (ui) => () => {
  const {
    listen: heard, sides_from: guard, sides_slope: slope,
    sides_taken: taken, sides_makeup: makeup
  } = ui.p
  const figures = [
    stereoFigure('Alike', 'alike'),
    stereoFigure('Leans', 'leans'),
    stereoFigure('Middle', 'mid'),
    stereoFigure('Sides', 'side')
  ]
  const [[, saysAlike], [, saysLeans], [, saysMid], [, saysSide]] = figures
  const mono = heard
    ? pill('Mono', false, () => {
      const last = heard.row.choices.length - 1
      const on = Math.round(heard.value * last) === 1
      heard.set((on ? 0 : 1) / last)
    }, '.kit-mono')
    : null
  if (mono) {
    const show = () => mono.setAttribute('aria-pressed', String(
      Math.round(heard.value * (heard.row.choices.length - 1)) === 1))
    heard.on(show)
    show()
  }
  // Which way the picture is drawn is kept while the editor is open.
  const [picture, redraw] = stereoPicture(ui, () => ui.stereo.view)
  const views = ['Dots', 'Fan'].map((name) => pill(name, false, () => {
    ui.stereo.view = name.toLowerCase()
    look()
    redraw()
  }))
  const look = () => views.forEach((el) => el.setAttribute('aria-pressed',
    String(el.textContent.toLowerCase() === ui.stereo.view)))
  look()
  // The sheet as it sits is the picture and its figures. Given the
  // whole window (the button by Done) it has room for more: the two
  // ways to draw the picture, the number over time, and the sides by
  // pitch.
  const body = h('div.kit-stereo', {},
    h('div.kit-stereo-seen', {},
      picture,
      h('div.kit-stereo-views.kit-stereo-more', {
        role: 'group', 'aria-label': 'How the picture is drawn'
      }, views.map((el, i) => tipped(el, (help) => ({
        title: el.textContent,
        text: !help
          ? ''
          : i
            ? 'How far the sound reaches in each direction: quicker to ' +
              'read, and it loses the shape.'
            : 'Every sample a dot: the shape of the sound, and where it ' +
              'has just been.'
      }))))),
    h('div.kit-stereo-read', {},
      h('div.kit-values', {}, figures.map(([el]) => el)),
      guard ? guardRow(ui, guard, slope, taken, makeup) : null,
      h('div.kit-stereo-more.kit-stereo-traces', {},
        stereoTrace(ui), leansTrace(ui)),
      h('div.kit-stereo-more', {}, stereoSpread(ui, guard, slope, taken))))
  const level = (says, db) => (db === null
    ? says('silent')
    : says(db.toFixed(0), 'dB'))
  stereoFeed(ui, body, (now) => {
    if (!now) return figures.forEach(([, says]) => says(''))
    saysAlike(signed(now.alike))
    // The side goes with the name: beside the number it would be more
    // than the column is wide.
    const by = leansBy(now.leans)
    saysLeans(Math.abs(now.leans) >= LEANS_MOST ? `${by}+` : by, 'dB',
      by === '0.0' ? '' : now.leans < 0 ? ' left' : ' right')
    level(saysMid, now.mid)
    level(saysSide, now.side)
  })
  return [
    h('div.kit-panel-bar', {},
      h('b.kit-panel-title', {}, 'Stereo'),
      h('span.kit-space'),
      mono && tipped(mono, (help) => ({
        title: 'Mono',
        text: help
          ? 'Hear what a single speaker would play: the middle alone. ' +
            'The same as Mid on the glass.'
          : ''
      })),
      pill('Done', false, closePanel, '.kit-done')),
    body
  ]
}

// ---- the sidechain: its switch in the foot, with the way into its
// sheet set inside it, and the sheet

// The pill that plays what the effect follows in place of what it
// makes. A click leaves it on; held down, it is on only while held,
// for a quick listen.
const HELD_MS = 350
const hearPill = (ui, hear, name) => {
  let press = null
  const el = pill(name, false, (event) => {
    // From the keyboard there is no holding: it turns over.
    if (!event.detail) hear.set(hear.value > 0.5 ? 0 : 1)
  }, '.kit-hear')
  const show = () => el.setAttribute('aria-pressed', String(hear.value > 0.5))
  el.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    press = { was: hear.value > 0.5, at: performance.now() }
    el.setPointerCapture(event.pointerId)
    if (!press.was) hear.set(1)
  })
  const release = () => {
    if (!press) return
    const long = performance.now() - press.at > HELD_MS
    if (press.was || long) hear.set(0)
    press = null
  }
  el.addEventListener('pointerup', release)
  el.addEventListener('pointercancel', release)
  hear.on(show)
  show()
  return tipped(el, (help) => ({
    title: name === 'Followed' ? 'Hear what is followed' : name,
    text: help
      ? 'Plays what the effect follows in place of what it makes, so ' +
        'the part and the pitches can be set by ear. Hold it for a ' +
        'quick listen.'
      : ''
  }))
}

// The strip of the Sidechain sheet: every pitch from 20 Hz to 20 kHz
// with how loud what is followed is at each drawn behind, and the two
// edges of what the effect listens to. Either is dragged; outside
// them the strip is dimmed, since the effect does not hear it.
// The bands in front of what is followed (`kit::KEY_BANDS`), and what
// they do together to the part the effect listens to.
const KEY_EQ = 'key'
const followBands = (ui) => Array.from({ length: eqCount(ui, KEY_EQ) },
  (_, n) => eqRead(ui, KEY_EQ, n))
// What is followed is one choice to a person and two settings to a
// host: the part, and one side alone (`kit::KEY_SIDE`), which came
// after and takes the part's place.
const followPart = (ui) => {
  const { key_of: part, key_side: side } = ui.p
  return side?.plain > 0
    ? side.row.choices[side.plain]
    : part.row.choices[part.plain]
}
// What `bands` do to `part` of the sound at each pitch, in dB. A band
// on both sides, or on that part, does all it does. One on a part that
// is half of it (the left, where the middle is followed or all of it)
// is counted for half its power, the two halves taken to be as loud
// and unlike: the page knows how loud what is followed is and not how
// it is spread. One on the other half of a pair does nothing.
export const followedDb = (bands, part) => {
  const sets = [0, 1, 2, 3, 4]
    .map((place) => bands.filter((band) => band.place === place))
  const half = (a, b) => a === b
    ? a
    : 10 * Math.log10((10 ** (a / 10) + 10 ** (b / 10)) / 2)
  return (hz) => {
    const [both, left, right, middle, sides] = sets
      .map((set) => set.length ? eqCurve(set, hz) : 0)
    const across = { Left: left, Right: right }[part] ?? half(left, right)
    const over = { Middle: middle, Sides: sides }[part] ?? half(middle, sides)
    return both + across + over
  }
}
const followCurve = (ui) => followedDb(followBands(ui), followPart(ui))
const partPills = (ui) => {
  const { key_of: part, key_side: side } = ui.p
  const names = side
    ? ['Stereo', 'Left', 'Right', 'Middle', 'Sides']
      .filter((name) => side.row.choices.includes(name) ||
        part.row.choices.includes(name))
    : part.row.choices
  // One step to undo, whichever of the two it moves.
  const pick = (name) => {
    const alone = side?.row.choices.indexOf(name) ?? -1
    moveAll([
      ...(side ? [[side, normOf(side.row, Math.max(alone, 0))]] : []),
      ...(alone > 0
        ? []
        : [[part, normOf(part.row, part.row.choices.indexOf(name))]])
    ])
  }
  const pills = names.map((name) => pill(name, false, () => pick(name)))
  const show = () => pills.forEach((el) => el.setAttribute('aria-pressed',
    String(el.textContent === followPart(ui))))
  ;[part, side].forEach((handle) => handle?.on(show))
  show()
  return helped(h('div.kit-options', {
    role: 'group', 'aria-label': part.row.title
  }, pills), part.row.title, part.row.about)
}

const followStrip = (ui, from, to) => {
  const canvas = h('canvas')
  const room = h('div.kit-strip-room', { role: 'img', 'data-drag': 'true' },
    canvas)
  const el = h('div.kit-stereo-strip.kit-follow-strip', {},
    h('div.kit-strip-name.kit-follow-more', {},
      h('span', {}, 'What is followed, by pitch'),
      h('span', {}, 'Drag either edge')),
    room,
    h('div.kit-strip-ends', { 'aria-hidden': 'true' },
      ['20 Hz', '200', '2 kHz', '20 kHz'].map((at) => h('span', {}, at))))
  let shown = null
  let held = null
  const bandsOn = () => followBands(ui).some(({ on }) => on)
  const ask = drawn(el, canvas, (ctx, w, high, ink) => {
    const y = (v) => high - 2 - v * (high - 8)
    const curve = bandsOn() && followCurve(ui)
    const [lo, hi] = [spreadT(from.plain) * w, spreadT(to.plain) * w]
    ctx.lineWidth = 1
    ctx.strokeStyle = ink('--track')
    stroke(ctx, [[0, high - 1], [w, high - 1]])
    // Each run of steps with sound in them is its own shape, drawn
    // twice: faint for all of it, and again at full strength only
    // between the edges.
    // Between them it is as the effect hears it, bands and all.
    const runsOf = (up) => (shown ?? []).reduce((all, v, i) => {
      if (v === null) return [...all, []]
      const across = (i + 0.5) / shown.length
      const point = [across * w, y(clamp(v + up(across)))]
      return [...all.slice(0, -1), [...all[all.length - 1], point]]
    }, [[]]).filter((run) => run.length)
    const shape = (fill, line, up = () => 0) => runsOf(up).forEach((run) => {
      ctx.fillStyle = ctx.strokeStyle = ink('--ink')
      ctx.globalAlpha = fill
      ctx.beginPath()
      ctx.moveTo(run[0][0], high - 1)
      run.forEach(([px, py]) => ctx.lineTo(px, py))
      ctx.lineTo(run[run.length - 1][0], high - 1)
      ctx.closePath()
      ctx.fill()
      ctx.globalAlpha = line
      ctx.lineWidth = 1.5
      ctx.lineJoin = 'round'
      stroke(ctx, run.length > 1
        ? run
        : [[run[0][0] - 2, run[0][1]], [run[0][0] + 2, run[0][1]]])
      ctx.globalAlpha = 1
    })
    shape(0.06, 0.25)
    ctx.save()
    ctx.beginPath()
    ctx.rect(lo, 0, hi - lo, high)
    ctx.clip()
    shape(0.2, 1, curve
      ? (across) => curve(spreadHz(across)) / FOLLOW_DB
      : undefined)
    ctx.restore()
    // An edge that is off is not drawn: there is nothing at the end
    // of the strip to take hold of but the end itself.
    ;[['from', lo, from.plain > FOLLOW_FROM], ['to', hi, to.plain < FOLLOW_TO]]
      .forEach(([name, x, on]) => {
        if (!on && held !== name) return
        ctx.strokeStyle = ctx.fillStyle = ink(held === name ? '--touch' : '--ink')
        ctx.lineWidth = 1
        stroke(ctx, [[x, 0], [x, high]])
        ctx.beginPath()
        ctx.roundRect(x - 3, high / 2 - 9, 6, 18, 3)
        ctx.fill()
      })
  })
  const says = () => room.setAttribute('aria-label',
    `${followSays(from.plain, to.plain)}. ` + ((shown ?? []).some((v) => v !== null)
      ? 'Behind it, how loud what is followed is at each pitch.'
      : 'Nothing is playing to follow.'))
  let last = null
  ui.store.on((state, prev) => {
    if (state.signal === prev.signal || !el.isConnected) return
    const levels = state.signal?.followed ?? null
    if (levels === last) return
    last = levels
    shown = levels && levels.map((v, i) => (v === null
      ? null
      : eased(shown?.[i] ?? null, followHeight(v), 0.4)))
    ask()
    says()
  })
  ;[from, to].forEach((edge) => edge.on(() => { says(); ask() }))
  ui.p.key_of.on(ask)
  ui.p.key_side?.on(ask)
  eachKeyBand(ui, (handle) => handle.on(ask))
  const handles = { from, to }
  const move = (event) => {
    const box = room.getBoundingClientRect()
    const hz = spreadHz((event.clientX - box.left) / box.width)
    const next = followEdges(from.plain, to.plain, held, hz)
    handles[held].move(normOf(handles[held].row, next[held]))
  }
  room.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    const box = room.getBoundingClientRect()
    held = followEdgeAt(from.plain, to.plain,
      (event.clientX - box.left) / box.width)
    room.setPointerCapture(event.pointerId)
    handles[held].begin()
    ui.touch(handles[held].row.key)
    move(event)
    ask()
  })
  room.addEventListener('pointermove', (event) => { if (held) move(event) })
  const stop = () => {
    if (!held) return
    handles[held].end()
    held = null
    ui.touch(null)
    ask()
  }
  room.addEventListener('pointerup', stop)
  room.addEventListener('pointercancel', stop)
  // Twice on it puts both edges back at the ends.
  room.addEventListener('dblclick', () => {
    moveAll([
      [from, normOf(from.row, FOLLOW_FROM)],
      [to, normOf(to.row, FOLLOW_TO)]
    ])
  })
  says()
  return el
}

// The Sidechain sheet: whether the effect follows its own sound, the
// track the host routes to the sidechain or the sound another of our
// plugins sends, which part of that, between which pitches, and a way
// to hear it. `own` is for an effect whose
// own sound is followed by a half its settings already name: what to
// say in place of the parts while it follows its own.
const SOURCES = [
  ['Its own input', 'Worked by the sound it is put on.'],
  ['The sidechain', 'Worked by the track the host routes to the ' +
    'sidechain. With nothing routed there it hears silence.'],
  ['Sent', 'Worked by the sound another of our plugins sends, by a ' +
    'pulse at the tempo or by the notes played to it. No track is ' +
    'routed in the host.']
]
// The same sheet given to the bands: the kit's equaliser over what is
// followed, made once and kept.
const eachKeyBand = (ui, fn) => Object.entries(ui.p)
  .filter(([name]) => /^key\d+_/.test(name)).forEach(([, one]) => fn(one))
const bandsSay = (ui) => {
  const on = followBands(ui).filter((band) => band.on).length
  return on ? `${on} ${on === 1 ? 'band' : 'bands'}` : 'Bands'
}
const keyEqs = new WeakMap()
const followBandsPanel = (ui, back) => () => {
  if (!keyEqs.has(ui)) {
    keyEqs.set(ui, equaliser(ui, {
      set: KEY_EQ,
      sound: (signal) => {
        const before = signal?.followed
        const curve = followCurve(ui)
        return before && {
          before,
          after: before.map((v, i) => (v === null
            ? null
            : v + curve(spreadHz((i + 0.5) / before.length))))
        }
      },
      label: 'Bands in front of what is followed: how loud it is at each ' +
        'pitch, the curve over it, and a dot for each band. Drag a dot to ' +
        'move its band, double-click the glass to add one there'
    }))
    // Its bands are heard from here alone, so they are let go with it.
    window.addEventListener('kit-panel', () => keyEqs.get(ui).hear(-1))
  }
  const eq = keyEqs.get(ui)
  return [
    h('div.kit-panel-bar', {},
      h('b.kit-panel-title', {}, 'Sidechain bands'),
      h('span.kit-follow-said', {}, 'Only what is followed goes through them'),
      h('span.kit-space'),
      hearPill(ui, ui.p.key_hear, 'Hear it'),
      pill('Back', false, back, '.kit-follow-back'),
      pill('Done', false, closePanel, '.kit-done')),
    h('div.kit-follow-bands', {}, eq.picture, eq.row, eq.values)
  ]
}

const followPanel = (ui, { own = '' } = {}) => () => {
  const {
    key, key_sent: sent, key_from: from, key_to: to, key_hear: hear
  } = ui.p
  // The three are one choice to a person and two settings to a host:
  // whether there is a sidechain, and where it comes from.
  const now = () => (key.value <= 0.5 ? 0 : sent?.value > 0.5 ? 2 : 1)
  const pick = (i) => {
    if (sent && i) sent.set(i - 1)
    key.set(i ? 1 : 0)
  }
  const sources = ['Input', 'Sidechain', ...(sent ? ['Sent'] : [])]
    .map((name, i) => pill(name, false, () => {
      pick(i)
      if (i === 2 && sendersOf(ui, 0).from.stands === 'unset') sender.click()
    }, '', FOLLOWS[i]))
  const sender = senderPick(ui)
  const level = ui.p.key_taken && value(ui.p.key_taken, { ui })
  const said = h('span.kit-follow-said')
  const parts = partPills(ui)
  const ownNote = h('p.kit-follow-own', {}, own)
  const again = () => togglePanel('follow', followPanel(ui, { own }))
  const bands = eqCount(ui, KEY_EQ)
    ? tipped(pill('Bands', false,
        () => togglePanel('follow-bands', followBandsPanel(ui, again)),
        '.kit-follow-to-bands'), (help) => ({
        title: 'Bands in front of what is followed',
        text: help
          ? 'Steeper cuts, a dip or a lift at any pitch, each on both ' +
            'sides, one of them, the middle or the sides. What you hear ' +
            'is not filtered.'
          : ''
      }))
    : null
  const of = h('div.kit-follow-of', {},
    h('span.kit-title', {}, 'Of it'), parts, ownNote)
  const show = () => {
    const keyed = key.value > 0.5
    sources.forEach((el, i) =>
      el.setAttribute('aria-pressed', String(i === now())))
    if (sender) sender.hidden = now() !== 2
    if (level) level.hidden = !keyed
    const { from: taken, label } = sendersOf(ui, 0)
    said.textContent = now() === 2
      ? takenSays(taken, label)
      : followSays(from.plain, to.plain)
    said.title = said.textContent
    const named = Boolean(own) && !keyed
    parts.hidden = named
    ownNote.hidden = !named
    if (!bands) return
    bands.textContent = bandsSay(ui)
    bands.setAttribute('aria-pressed',
      String(followBands(ui).some(({ on }) => on)))
  }
  ;[key, sent, from, to].forEach((handle) => handle?.on(show))
  eachKeyBand(ui, (handle) => handle.on(show))
  onSends(ui, said, show)
  const body = h('div.kit-follow-sheet', {},
    h('div.kit-follow-row', {},
      h('div.kit-follow-of.kit-follow-from', {},
        h('span.kit-title', {}, 'Follows'),
        h('div.kit-options', { role: 'group', 'aria-label': 'Follows' },
          sources.map((el, i) => tipped(el, (help) => ({
            title: SOURCES[i][0], text: help ? SOURCES[i][1] : ''
          }))),
          sender)),
      of,
      h('div.kit-values.kit-follow-more', {},
        value(from, { ui }), value(to, { ui }), level)),
    followStrip(ui, from, to))
  return [
    h('div.kit-panel-bar', {},
      h('b.kit-panel-title', {}, 'Sidechain'),
      said,
      h('span.kit-space'),
      bands,
      hearPill(ui, hear, 'Hear it'),
      pill('Done', false, closePanel, '.kit-done')),
    body
  ]
}

// What counts as standing still, for an effect steered by it
// (`kit_dsp::StillPitch`, `kit::hears` and `kit::struck`): the pills of
// its In rests, and beside them one that says what it listens for and
// opens the two choices.
export const stands = (ui) => {
  const { rests, hears, struck } = ui.p
  const said = h('span')
  const panel = h('div.kit-pop.kit-stands-panel', {
    role: 'dialog', 'aria-label': 'What it listens for'
  }, choice(hears, { ui, title: hears.row.title }),
  choice(struck, { ui, title: struck.row.title }))
  let close = null
  const pill = h('button.kit-option.kit-stands', {
    type: 'button',
    'aria-haspopup': 'dialog',
    'aria-expanded': 'false',
    'aria-label': 'What it listens for',
    onclick: () => {
      if (close) return close()
      close = floated(panel, pill, { closed: () => { close = null } })
      panel.querySelector('[aria-pressed="true"]')?.focus()
    }
  }, said, icon('chevron'))
  const show = () => {
    said.textContent = hears.row.choices[Math.round(hears.plain)]
    pill.dataset.on = String(struck.plain > 0)
  }
  hears.on(show)
  struck.on(show)
  show()
  return [choice(rests, { ui }), helped(pill, 'What it listens for',
    'One note, or chords, and whether a note struck again on the same ' +
    'pitch starts again. A dot says that one does.')]
}

// The Sidechain switch of a foot, and set inside it the round button
// that opens its sheet: one thing to look at, so it is plain at a
// glance what the button is for. The inner button is filled while
// what is followed has been narrowed, by pitch or to one part, or is
// being heard, so that is seen with the sheet shut. For any plugin
// with `kit::key` and the four settings that go with it.
export const follows = (ui, opts = {}) => {
  const {
    key, key_of: part, key_side: side, key_from: from, key_to: to,
    key_hear: hear
  } = ui.p
  const flip = h('button.kit-follow-switch', {
    type: 'button',
    onclick: () => key.set(key.value > 0.5 ? 0 : 1)
  }, key.row.title)
  const open = h('button.kit-follow-open', {
    type: 'button',
    'aria-haspopup': 'dialog',
    'aria-pressed': 'false',
    'aria-label': 'What it follows',
    onclick: () => togglePanel('follow', followPanel(ui, opts))
  }, icon('follow'))
  const el = h('div.kit-option.kit-follow', {}, flip, tipped(open, (help) => ({
    title: 'What it follows',
    text: help
      ? 'Which part of the sidechain or the input the effect listens ' +
        'to, between which pitches, and a way to hear it. ' +
        `Now: ${followSays(from.plain, to.plain).toLowerCase()}.`
      : followSays(from.plain, to.plain)
  })))
  const show = () => {
    const keyed = key.value > 0.5
    flip.setAttribute('aria-pressed', String(keyed))
    el.dataset.on = String(keyed)
    const set = followNarrowed(from.plain, to.plain) ||
      part.value !== part.row.default || side?.plain > 0 ||
      hear.value > 0.5 ||
      followBands(ui).some(({ on }) => on)
    el.toggleAttribute('data-set', set)
  }
  ;[key, part, side, from, to, hear].forEach((handle) => handle?.on(show))
  eachKeyBand(ui, (handle) => handle.on(show))
  show()
  window.addEventListener('kit-panel', () => {
    if (!el.isConnected) return
    const now = document.querySelector('.kit-sheet')?.dataset.panel
    open.setAttribute('aria-pressed',
      String(now === 'follow' || now === 'follow-bands'))
  })
  return shell(key, 'flag', { ...opts, ui }, el)
}

// ---- the tube and the transformer: a window each, the same in every
// plugin that models one

// How far below its rest each stage cuts off, as kit_dsp::tube has
// them: Triode, Strapped, and a pentode, which has no such point.
const CUTOFF = [2.5, 6, null]

// The valve's curve as kit_dsp::tube_curve has it: the picture in the
// window and the sound are one curve, and a test on each side holds
// them to the same numbers.
export const tubeCurve = (x, grid, stage = 2) => {
  const far = CUTOFF[stage]
  const up = far ? Math.max(0, 1 + x / far) : 0
  const p = far ? far / 1.5 * (up * Math.sqrt(up) - 1) : x
  const soft = Math.tanh(p)
  if (p <= 0 || grid <= 0) return soft
  const ceiling = 1 - grid / 3
  return soft + (ceiling * Math.tanh(p / ceiling) - soft) * grid
}

// The core's curve, as kit_dsp::iron_curve has it: flux through a
// core pushed by `push`, from nickel (0) to steel (1).
export const ironCurve = (x, push, iron = 0) => {
  if (push < 1e-4) return x
  const u = x * push
  const nickel = u / Math.pow(1 + u ** 4, 0.25)
  return (nickel + (Math.tanh(u) - nickel) * iron) / push
}

// A stage that feeds `back` of itself round `curve`, with what goes
// in made up so a small sound keeps its level: where the two agree,
// found by halving, since more out always means less in.
const fedBack = (curve, back) => (x) => {
  if (back <= 0) return curve(x)
  const miss = (y) => curve(x * (1 + back) - back * y) - y
  const step = ([lo, hi]) => {
    const mid = (lo + hi) / 2
    return miss(mid) > 0 ? [mid, hi] : [lo, mid]
  }
  const [lo, hi] = Array.from({ length: 30 }).reduce(step, [-3, 3])
  return (lo + hi) / 2
}

// What each window is: its settings by key, its curve from them, and
// its characters: settings of the levers that stand for a kind of
// part. docs/tone.md says what each is after and how well founded.
// A band made by a coil, for a page to draw: what it does at a pitch
// as set and as its core has it. The sums are the sound's own
// (`kit_dsp::Inductor`): the state variable filter with its first sum
// kept as flux, whose current is the flux times how hard the core is
// to magnetise. With the core at rest that is the plain band.

// How much of its inductance a coil keeps when its core is full.
export const COIL_FLOOR = 0.15
// The shapes such a band can be.
export const [COIL_BELL, COIL_LOW_SHELF, COIL_HIGH_SHELF] = [0, 1, 2]

// How hard a core is to magnetise when it is `full`, 0 to 1: once
// at rest, and one over the floor when full.
export const coilHardAt = (full) =>
  1 + (1 / COIL_FLOOR - 1) * clamp(full, 0, 1)

// What a band does at a pitch, in dB, with its core `hard` to
// magnetise. A band is `{ shape, hz, gain, q }`.
export const coilBandDb = (band, hz, hard = 1) => {
  const amp = Math.pow(10, band.gain / 40)
  const q = clamp(band.q, 0.1, 40)
  // The filter's own three (after Simper): a shelf moves its corner
  // by the root of its gain so its middle stays where it was asked.
  const [corner, k, through, lift, low] = band.shape === COIL_LOW_SHELF
    ? [band.hz / Math.sqrt(amp), 1 / q, 1, (amp - 1) / q, amp * amp - 1]
    : band.shape === COIL_HIGH_SHELF
      ? [band.hz * Math.sqrt(amp), 1 / q, amp * amp, (1 - amp) * amp / q,
          1 - amp * amp]
      : [band.hz, 1 / (q * amp), 1, (amp * amp - 1) / (q * amp), 0]
  const w = hz / corner
  // Over s squared, plus k hard s, plus hard: its size squared.
  const under = (hard - w * w) ** 2 + (k * hard * w) ** 2
  // The sound itself, the current (hard s over that) and what is on
  // the capacitor (hard over that), as a real part and an imaginary.
  const re = through + (lift * hard * w * (k * hard * w) +
    low * hard * (hard - w * w)) / under
  const im = (lift * hard * w * (hard - w * w) -
    low * hard * (k * hard * w)) / under
  return 10 * Math.log10(Math.max(1e-12, re * re + im * im))
}

// Where a band made by a coil catches a held note and where it lets
// go of it. A note over the band's pitch fills the core, which moves
// the band up towards the note, which fills the core further: past a
// level that runs away and the band jumps onto the note. Coming back
// down the lift it now has keeps the core full, so it lets go only
// well under where it caught. Between the two what the note is lifted
// by is a matter of where it came from.
//
// The sums are the coil's own for a plain note, its flux taken to be
// as plain: how loud a note has to be for each swing of the flux. A
// louder note that needs less of itself is the jump. Held to the coil
// run (`a_narrow_lift_catches_a_note_and_keeps_it_as_it_dies` in
// kit/dsp/src/inductor.rs), within a dB.

// How hard a full level pushes a coil at its own size, how many times
// that either way a band can be pushed, what steel adds to the damping
// when full, and how much stiffer it is before it gives: the coil's
// own numbers.
const [COIL_PUSH, COIL_UNDER, COIL_LOSS, COIL_STIFF] = [4, 8, 0.6, 0.5]
// Where along a quarter of a turn the flux is looked at, and the
// swings of it tried, in dB: every half, and finer where it turns.
const COIL_TURN = Array.from({ length: 8 },
  (_, i) => Math.sin(Math.PI * (i + 0.5) / 16))
const COIL_SWINGS = Array.from({ length: 201 }, (_, i) => i / 2 - 60)
const COIL_FINER = Array.from({ length: 21 }, (_, i) => i / 20 - 0.5)

// How full a swing leaves the core, as the note feels it over a turn.
const coilSwung = (swing, iron) => COIL_TURN.reduce((all, at) => {
  const u = (swing * at) ** 2
  const [nickel, steel] = [u * u / (1 + u * u), u / (1 + u)]
  return all + at * at * (nickel + (steel - nickel) * iron) / 4
}, 0)

// `{ catches, letsGo, before, after }` for a note at `hz` in a band
// `{ shape, hz, gain, q }` on a coil `{ drive, size, iron }` (drive
// and iron 0 to 1): the note's own peak level, in dB, where it is
// caught and where it is let go, and what it is lifted by just before
// each. Null where the band catches nothing.
export const coilHold = (band, { drive, size, iron }, hz) => {
  if (drive <= 0) return null
  const amp = Math.pow(10, band.gain / 40)
  const q = clamp(band.q, 0.1, 40)
  const [corner, k] = band.shape === COIL_LOW_SHELF
    ? [band.hz / Math.sqrt(amp), 1 / q]
    : band.shape === COIL_HIGH_SHELF
      ? [band.hz * Math.sqrt(amp), 1 / q]
      : [band.hz, 1 / (q * amp)]
  const push = COIL_PUSH * drive * drive *
    clamp(size / band.hz, 1 / COIL_UNDER, COIL_UNDER)
  const w = hz / corner
  const swung = (db) => {
    const swing = Math.pow(10, db / 20)
    const full = coilSwung(swing, iron)
    const hard = (coilHardAt(full) + COIL_STIFF * iron) /
      (1 + COIL_STIFF * iron)
    const damp = k + COIL_LOSS * iron * full
    const needs = swing / push / w * Math.hypot(hard - w * w, hard * damp * w)
    return { hard, level: 20 * Math.log10(needs) }
  }
  const swings = COIL_SWINGS.map(swung)
  const turns = (sign) => (at, i) => i > 0 && i < swings.length - 1 &&
    sign * (at.level - swings[i - 1].level) > 0 &&
    sign * (at.level - swings[i + 1].level) >= 0
  const top = swings.findIndex(turns(1))
  if (top < 0) return null
  const foot = swings.findLastIndex(turns(-1))
  if (foot < top) return null

  const [caught, dropped] = [[top, 1], [foot, -1]].map(([at, sign]) =>
    COIL_FINER.map((by) => swung(COIL_SWINGS[at] + by)).reduce((best, one) =>
      (sign * (one.level - best.level) > 0 ? one : best)))
  return {
    catches: caught.level,
    letsGo: dropped.level,
    before: coilBandDb(band, hz, caught.hard),
    after: coilBandDb(band, hz, dropped.hard)
  }
}

// The coil's own picture in its window: a band as it is set, dotted,
// and as the core has it now, with a bar under them for how full the
// core is. The band is the plugin's (`ui.coilBand`, a function giving
// one) or, where it gives none, a lift an octave over the core's
// size; how full is the plugin's meter `core`, and with none the core
// is drawn at rest. It moves with the sound.
const coilPicture = (ui, pen, plain) => {
  const { ctx, width, height, ink, held } = pen
  const band = ui.coilBand?.() ?? {
    shape: COIL_BELL, hz: 2 * (plain.coil_size ?? 100), gain: 9, q: 1.5
  }
  const full = clamp(ui.m.core?.value ?? 0, 0, 1)
  // The meter holds the fullest the core has lately been; over a
  // turn of the sound it is about half that.
  const hard = coilHardAt(0.5 * full)
  const [bar, room] = [3, 12]
  const tall = height - room
  const span = Math.max(12, Math.abs(band.gain) * 1.3)
  const at = (px) => 20 * 1000 ** (px / width)
  const y = (db) => tall / 2 - clamp(db / span, -1, 1) * (tall / 2 - 2)
  const line = (fn) => {
    ctx.beginPath()
    Array.from({ length: Math.ceil(width / 2) + 1 }, (_, i) => i * 2)
      .forEach((px, i) => (i ? ctx.lineTo : ctx.moveTo)
        .call(ctx, px, y(fn(at(px)))))
    ctx.stroke()
  }
  ctx.lineCap = 'round'
  ctx.lineJoin = 'round'
  ctx.strokeStyle = ink('--track')
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(0, Math.round(y(0)) + 0.5)
  ctx.lineTo(width, Math.round(y(0)) + 0.5)
  ctx.stroke()
  ctx.strokeStyle = ink('--soft')
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 5])
  line((hz) => coilBandDb(band, hz))
  ctx.setLineDash([])
  ctx.strokeStyle = ink(held ? '--touch' : '--ink')
  ctx.lineWidth = 2
  line((hz) => coilBandDb(band, hz, hard))
  ctx.fillStyle = ink('--track')
  ctx.beginPath()
  ctx.roundRect(0, height - bar - 2, width, bar, bar / 2)
  ctx.fill()
  ctx.fillStyle = ink(held ? '--touch' : '--ink')
  ctx.beginPath()
  ctx.roundRect(0, height - bar - 2, width * full, bar, bar / 2)
  ctx.fill()
}

export const TONES = {
  tube: {
    name: 'Tube',
    note: 'The valve itself',
    prefix: 'tube_',
    order: ['bias', 'grid', 'bloom', 'feedback', 'sag', 'glow'],
    reach: 3,
    curve: (p) => {
      const [bias, grid] = [p.tube_bias / 100, p.tube_grid / 100]
      const stage = p.tube_stage ?? 2
      const rest = tubeCurve(bias, grid, stage)
      return fedBack(
        (x) => tubeCurve(x + bias, grid, stage) - rest,
        (p.tube_feedback ?? 0) / 100 * 3)
    },
    characters: [
      {
        name: 'EF86 pentode, open',
        values: {
          tube_stage: 'Pentode', tube_bias: 10, tube_grid: 20,
          tube_bloom: 25, tube_feedback: 20, tube_sag: 15, tube_glow: 25
        }
      },
      {
        name: 'EF86 pentode, tight',
        values: {
          tube_stage: 'Pentode', tube_grid: 15, tube_bloom: 10,
          tube_feedback: 35, tube_sag: 5, tube_glow: 10
        }
      },
      {
        name: 'EF86 strapped',
        values: {
          tube_stage: 'Strapped', tube_grid: 5, tube_bloom: 15,
          tube_feedback: 50
        }
      },
      {
        name: '12AX7 stage',
        values: {
          tube_stage: 'Triode', tube_bias: 15, tube_grid: 50,
          tube_bloom: 45, tube_sag: 10, tube_glow: 10
        }
      },
      {
        name: 'Starved plate',
        values: {
          tube_stage: 'Triode', tube_bias: -60, tube_grid: 70,
          tube_bloom: 60, tube_sag: 40
        }
      },
      {
        name: 'Push-pull pair',
        values: {
          tube_stage: 'Pentode', tube_grid: 30, tube_bloom: 30,
          tube_feedback: 20, tube_sag: 60
        }
      }
    ]
  },
  transformer: {
    name: 'Transformer',
    note: 'The iron',
    prefix: 'iron_',
    order: ['drive', 'size', 'material', 'source', 'grip', 'top', 'ring'],
    reach: 1.2,
    curve: (p) => (x) => {
      const push = (p.iron_drive ?? 0) / 100 * 4
      const lean = (p.iron_grip ?? 0) / 100 * 0.35 / Math.max(1, push)
      const iron = (p.iron_material ?? 0) / 100
      return ironCurve(x + lean, push, iron) - ironCurve(lean, push, iron)
    },
    characters: [
      {
        name: 'Mic output, T14 kind',
        values: {
          iron_drive: 25, iron_size: 60, iron_material: 15,
          iron_source: 80, iron_top: 35, iron_ring: 10
        }
      },
      {
        name: 'Ouncer, O-12 kind',
        values: {
          iron_drive: 50, iron_size: 120, iron_material: 25,
          iron_source: 30, iron_top: 20, iron_ring: 30
        }
      },
      {
        name: 'Gapped output, LO1166 kind',
        values: {
          iron_drive: 25, iron_size: 30, iron_material: 80,
          iron_source: 5, iron_grip: 60, iron_top: 10, iron_ring: 20
        }
      },
      {
        name: 'Clean nickel input',
        values: {
          iron_drive: 10, iron_size: 20, iron_source: 10, iron_top: 5,
          iron_ring: 0
        }
      },
      {
        name: 'Big steel output',
        values: {
          iron_drive: 25, iron_size: 25, iron_material: 100,
          iron_top: 15, iron_ring: 40
        }
      }
    ]
  },
  coil: {
    name: 'Coil',
    note: 'The coil and its core',
    prefix: 'coil_',
    // The core's three levers. How much of one core a plugin's bands
    // share is that plugin's own, on its own sheet.
    only: ['drive', 'size', 'iron'],
    order: ['drive', 'size', 'iron'],
    says: 'The band as it is set, dotted, and as the coil has it now; ' +
      'under them, how full the core is',
    picture: coilPicture,
    characters: [
      {
        name: 'A large steel choke',
        values: { coil_drive: 60, coil_size: 60, coil_iron: 90 }
      },
      {
        name: 'A small nickel coil',
        values: { coil_drive: 50, coil_size: 300, coil_iron: 5 }
      },
      {
        name: 'A toroid, half and half',
        values: { coil_drive: 40, coil_size: 120, coil_iron: 40 }
      },
      {
        name: 'Barely leaned on',
        values: { coil_drive: 15, coil_size: 100, coil_iron: 20 }
      },
      {
        name: 'Pushed until it gives',
        values: { coil_drive: 90, coil_size: 150, coil_iron: 60 }
      }
    ]
  }
}

// The handles of a window's settings, in the window's own order
// whatever order the plugin lists them in.
const toneHandles = (ui, kind) => {
  const { prefix, order, only } = TONES[kind]
  const named = (handle) => handle.row.key.slice(prefix.length)
  const place = (handle) => {
    const at = order.indexOf(named(handle))
    return at < 0 ? order.length : at
  }
  return Object.values(ui.p)
    .filter((handle) => handle.row.key.startsWith(prefix))
    // A window that says which settings are its own has only those.
    .filter((handle) => !only || only.includes(named(handle)))
    .sort((a, b) => place(a) - place(b))
}

// The curve, drawn on the sheet in the sheet's own ink: what goes in
// across, what comes out up, a straight dashed line for a sound left
// alone, and purple while one of its settings is held.
const tonePicture = (ui, kind, handles) => {
  const tone = TONES[kind]
  const canvas = h('canvas')
  const el = h('div.kit-tone-curve', {
    role: 'img',
    'aria-label': tone.says ?? `The ${tone.name.toLowerCase()}'s curve`
  }, canvas)
  const paint = () => {
    const [width, height] = [canvas.clientWidth, canvas.clientHeight]
    if (!width || !height) return
    const app = homeEl()
    const density = (window.devicePixelRatio || 1) *
      (Number(app?.style.zoom) || 1)
    canvas.width = Math.round(width * density)
    canvas.height = Math.round(height * density)
    const ctx = canvas.getContext('2d')
    ctx.setTransform(density, 0, 0, density, 0, 0)
    const style = getComputedStyle(el)
    const ink = (name) => style.getPropertyValue(name).trim()
    const plain = Object.fromEntries(
      handles.map((handle) => [handle.row.key, handle.plain]))
    // A window with a picture of its own draws that.
    if (tone.picture) {
      const held = handles.some((handle) => handle.row.key === ui.touched())
      tone.picture(ui, { ctx, width, height, ink, held }, plain)
      return
    }
    const curve = tone.curve(plain)
    const at = (x, y) => [
      (x / tone.reach + 1) / 2 * width,
      (1 - (y / tone.reach * 1.6 + 1) / 2) * height
    ]
    const line = (points) => {
      ctx.beginPath()
      points.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)))
      ctx.stroke()
    }
    const xs = Array.from({ length: 97 }, (_, i) =>
      (i / 48 - 1) * tone.reach)
    ctx.lineCap = 'round'
    ctx.lineJoin = 'round'
    ctx.strokeStyle = ink('--track')
    ctx.lineWidth = 1
    line([at(-tone.reach, 0), at(tone.reach, 0)])
    line([at(0, -tone.reach), at(0, tone.reach)])
    ctx.strokeStyle = ink('--soft')
    ctx.setLineDash([2, 5])
    ctx.lineWidth = 1.5
    line(xs.map((x) => at(x, x)))
    ctx.setLineDash([])
    const held = handles.some((handle) => handle.row.key === ui.touched())
    ctx.strokeStyle = ink(held ? '--touch' : '--ink')
    ctx.lineWidth = 2.5
    line(xs.map((x) => at(x, curve(x))))
  }
  const ask = () => requestAnimationFrame(paint)
  handles.forEach((handle) => handle.on(ask))
  // The coil's picture moves with how full the core is.
  if (tone.picture) ui.m.core?.on(() => { if (el.isConnected) ask() })
  ;['kit-touch', 'kit-theme', 'resize'].forEach((name) =>
    window.addEventListener(name, () => { if (el.isConnected) ask() }))
  ask()
  return el
}

// The way from a window to who it is linked with: only where linking
// can be done, and marked while anything in the window is linked.
// Done, there, comes back here.
const linkButton = (ui, title, handles, back) => {
  if (!ui.store.get().links) return null
  const rows = handles.map((handle) => handle.row)
  const button = h('button.kit-tool.kit-link-open', {
    type: 'button',
    onclick: () => togglePanel('link', linkPanel(ui, title, handles, back))
  }, icon('link'))
  const names = () => linkNames(ui.store.get().links.peers)
    .filter((peer) => linkedTo(ui.store.get().links, rows)
      .some((tied) => tied.uid === peer.uid))
    .map((peer) => peer.label)
  const show = () => {
    const tied = names()
    button.toggleAttribute('data-linked', tied.length > 0)
    button.setAttribute('aria-label', tied.length
      ? `Linked with ${tied.join(', ')}`
      : `Link ${title} with other instances`)
  }
  const off = ui.store.on((state, prev) => {
    if (!button.isConnected) return off?.()
    if (state.links !== prev.links) show()
  })
  show()
  return tipped(button, () => ({
    title: button.getAttribute('aria-label'), text: ''
  }))
}

// A window's contents: its characters, its curve, its settings, and
// the way back to where they rest.
const toneWindow = (ui, kind) => () => {
  const tone = TONES[kind]
  const handles = toneHandles(ui, kind)
  // The window's settings as a character has them: what it does not
  // name is at its rest. Everything outside the window stays put.
  const as = (values) => {
    const state = ui.store.get()
    const all = presetValues(state.params, values)
    return handles.reduce((to, handle) => {
      to[handle.index] = all[handle.index]
      return to
    }, [...state.values])
  }
  const matches = (values) => {
    const want = as(values)
    return handles.every((handle) =>
      Math.abs(want[handle.index] - handle.value) < 1e-6)
  }
  const named = () => tone.characters.find(({ values }) => matches(values))
  const lists = handles.filter((handle) => handle.row.kind === 'list')
  const ranges = handles.filter((handle) => handle.row.kind !== 'list')

  const character = h('button.kit-option.kit-character', {
    type: 'button',
    'aria-haspopup': 'menu',
    onclick: () => {
      const box = character.getBoundingClientRect()
      const now = named()
      popup(tone.characters.map(({ name, values }) => [
        name, name === now?.name ? 'chosen' : 'blank', '',
        () => ui.session.apply(as(values))
      ]), [box.left, box.bottom + 6])
    }
  })
  const show = () => { character.textContent = named()?.name ?? 'Character' }
  handles.forEach((handle) => handle.on(show))
  show()

  return [
    h('div.kit-panel-bar', {},
      h('b.kit-panel-title', {}, tone.name),
      lists.map((handle) => choice(handle, { ui })),
      tipped(character, (help) => ({
        title: 'Character',
        text: help
          ? 'Settings of this window that stand for a kind of part. ' +
            'A start to refine from, not a copy.'
          : ''
      })),
      h('span.kit-space'),
      linkButton(ui, tone.name, handles,
        () => togglePanel(kind, toneWindow(ui, kind))),
      pill('At rest', false, () => ui.session.apply(as({})), '.kit-rest',
        'All of this as it is when it does nothing. One step to undo.'),
      pill('Done', false, closePanel, '.kit-done')),
    h('div.kit-tone', { style: `--count: ${ranges.length}` },
      tonePicture(ui, kind, handles),
      h('div.kit-values', {}, ranges.map((handle) => value(handle, {
        ui, bipolar: handle.row.lo < 0
      }))))
  ]
}

// The pills that open the windows this plugin has, for the foot.
const toneButtons = (ui) => Object.keys(TONES)
  .filter((kind) => toneHandles(ui, kind).length)
  .map((kind) => {
    const tone = TONES[kind]
    const button = h(`button.kit-option.kit-open-${kind}`, {
      type: 'button',
      'aria-haspopup': 'dialog',
      onclick: () => togglePanel(kind, toneWindow(ui, kind))
    }, tone.name)
    // A dot, as on a preset: something in there is not at rest.
    const show = () => {
      const moved = toneHandles(ui, kind).some((handle) =>
        Math.abs(handle.value - handle.row.default) > 1e-9)
      button.dataset.moved = String(moved)
    }
    ui.store.on((state, prev) => { if (state.values !== prev.values) show() })
    show()
    linkable(ui, button, tone.name, toneHandles(ui, kind))
    return tipped(button, (help) => ({
      title: `${tone.name} window`,
      text: help ? `${tone.note}: the same settings in every plugin of ours ` +
        'that has one.' : ''
    }))
  })

// ---- the equaliser (kit_dsp::Eq): its picture, its row and its
// numbers, built from the boards in design/canvas/eq. A plugin with
// the kit's bands (`kit::eq_bands`) calls `equaliser` once and puts
// what it gets back where its page wants them.

const svg = (box, ...children) => h('svg.kit-icon.kit-eq-drawn', {
  viewBox: box, 'aria-hidden': 'true'
}, children)

// The part a band works on, as a picture: two discs for left and
// right, filled where the band works, and two rings crossed for what
// the sides share (the middle of the crossing) and what differs
// between them (the two outsides).
const PART_LENS = 'M14 4.26A7 7 0 0 1 14 15.74A7 7 0 0 1 14 4.26Z'
const PART_RINGS = 'M3 10a7 7 0 1 0 14 0a7 7 0 1 0-14 0Z' +
  'M11 10a7 7 0 1 0 14 0a7 7 0 1 0-14 0Z'
const partIcon = (place) => {
  const disc = (cx, r, on) => h('circle', {
    cx, cy: 10, r, 'data-on': String(on)
  })
  return svg('0 0 28 20', place < 3
    ? [disc(8, 5.5, place !== 2), disc(20, 5.5, place !== 1)]
    : [
        h('path', {
          d: place === 3 ? PART_LENS : PART_RINGS,
          'data-on': 'true',
          'fill-rule': 'evenodd'
        }),
        disc(10, 7, false), disc(18, 7, false)
      ])
}

// A band's shape as one line.
const SHAPE_LINES = [
  'M2 14C8 14 9 5 14 5S20 14 26 14', 'M2 6H9C14 6 14 14 19 14H26',
  'M2 14H9C14 14 14 6 19 6H26', 'M2 16C8 16 9 6 14 6H26',
  'M2 6H14C19 6 20 16 26 16', 'M2 6H10C13 6 13 16 14 16S15 6 18 6H26',
  'M2 16C9 16 10 5 14 5S19 16 26 16', 'M2 15L26 5', 'M2 10H26'
]
const shapeIcon = (shape) =>
  svg('0 0 28 20', h('path', { d: SHAPE_LINES[shape] }))

// Something floated over the page beside what opened it: above it
// where there is room, else under. A press elsewhere or Escape puts
// it away. Returns how to put it away.
const floated = (el, anchor, opts = {}) => {
  const app = homeEl()
  const close = () => {
    el.remove()
    window.removeEventListener('pointerdown', away, true)
    window.removeEventListener('keydown', escape, true)
    anchor.setAttribute('aria-expanded', 'false')
    opts.closed?.()
  }
  const away = (event) => {
    if (!el.contains(event.target) && !anchor.contains(event.target)) close()
  }
  const escape = (event) => {
    if (event.key !== 'Escape') return
    event.stopPropagation()
    close()
    anchor.focus()
  }
  // No taller than the window: what does not fit is scrolled to.
  el.style.maxHeight = `${app.clientHeight - 16}px`
  app.append(el)
  const zoom = Number(app.style.zoom) || 1
  const page = app.getBoundingClientRect()
  const box = anchor.getBoundingClientRect()
  const [left, top, bottom] = [
    (opts.right
      ? box.right - page.left - el.offsetWidth * zoom
      : box.left - page.left) / zoom,
    (box.top - page.top) / zoom, (box.bottom - page.top) / zoom
  ]
  const above = top - el.offsetHeight - 6
  const under = Math.min(bottom + 6, app.clientHeight - el.offsetHeight - 8)
  el.style.left = `${clamp(left, 8, app.clientWidth - el.offsetWidth - 8)}px`
  el.style.top = `${opts.under || above < 8 ? under : above}px`
  anchor.setAttribute('aria-expanded', 'true')
  window.addEventListener('pointerdown', away, true)
  window.addEventListener('keydown', escape, true)
  return close
}

// A list to choose one of, floated: each row is `{ cells, chosen,
// run }`, and the arrows walk it.
const chooseFrom = (anchor, label, rows, opts = {}) => {
  let close = () => {}
  const kept = rows.filter(Boolean)
  const buttons = kept.map(({ cells, chosen, run, dashed, faint }) =>
    h(`button${dashed ? '.kit-eq-add' : ''}`, {
      type: 'button',
      role: 'option',
      'aria-selected': String(Boolean(chosen)),
      'data-faint': String(Boolean(faint)),
      onclick: () => { close(); run() }
    }, cells))
  // A row with a button of its own beside it (`aside`) is the two in
  // a line: a button cannot hold another.
  const list = h('div.kit-pop.kit-eq-list', {
    role: 'listbox', 'aria-label': label
  }, kept.map(({ aside }, i) => (aside
    ? h('div.kit-eq-item', {
      'data-chosen': buttons[i].getAttribute('aria-selected')
    }, buttons[i], aside(buttons[i]))
    : buttons[i])))
  list.addEventListener('keydown', (event) => {
    const by = { ArrowUp: -1, ArrowDown: 1 }[event.key]
    if (!by) return
    event.preventDefault()
    const at = buttons.indexOf(document.activeElement)
    buttons[clamp(at + by, 0, buttons.length - 1)].focus()
  })
  close = floated(list, anchor, opts)
  ;(buttons.find((b) => b.getAttribute('aria-selected') === 'true') ??
    buttons[0])?.focus()
  return close
}

// A pill that opens a list or a panel: what it says, and a chevron.
const opener = (kind, label, onclick) => h(`button.kit-eq-select${kind}`, {
  type: 'button', 'aria-haspopup': 'listbox', 'aria-expanded': 'false',
  'aria-label': label, onclick
})

const roundButton = (name, label, onclick, text = '') => {
  const button = h('button.kit-eq-round', {
    type: 'button', 'aria-label': label, onclick
  }, icon(name))
  return tipped(button, () =>
    ({ title: button.getAttribute('aria-label'), text }))
}

// Asks for one band of an equaliser to be heard alone, or with no
// band for the whole sound again. The plugin believes it for three
// seconds, so the page says it again every second while it lasts.
// `how` of 'change' is only what the band adds or takes away, and of 'in' the
// sound before any band changed it; `db` is how much louder than it is.
const hearBand = (set, n, how = 'round', db = 0) => post({
  type: 'hear',
  set,
  band: n < 0 ? null : n + 1,
  ...(n < 0 ? {} : { how }),
  ...(n < 0 || !db ? {} : { db })
})
// The most it is turned up or down, and how far the hand goes for one dB.
const HEARS_DB = 24
const HEARS_PX = 5

const HEAR_HELP = 'Click and it stays; hold and it lasts as long as it ' +
  'is held. Press again, or Escape, to stop'
const HEAR_CHANGE = 'Only what the effect adds or takes away, without the ' +
  'sound it is on. ' + HEAR_HELP
const HEAR_HOLD_MS = 350

// A click on the headphones stays; held, it lasts as long as it is
// held. A pointer's press and release do it, so the click that follows
// them is let pass; a click with no pointer behind it (a key, which
// says so by counting no presses) turns it on or off.
const clickOrHold = (button, isOn, turn) => {
  let press = null
  button.addEventListener('click', (event) => {
    if (event.detail === 0) turn(!isOn())
  })
  button.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return
    press = { was: isOn(), at: performance.now() }
    if (!press.was) turn(true)
  })
  button.addEventListener('pointerup', () => {
    if (!press) return
    // It was on: this press turns it off. It was off: a click leaves
    // it on, and a hold ends with the hold.
    const held = performance.now() - press.at >= HEAR_HOLD_MS
    if (press.was || held) turn(false)
    press = null
  })
  button.addEventListener('pointercancel', () => {
    if (press && !press.was) turn(false)
    press = null
  })
}

// How wide a column of the sound is with the gap beside it, in pixels:
// narrow enough that two bass notes a few Hz apart are two.
const COLUMN = 7
const GRAINS = { Fine: 1, Medium: 2, Broad: 4 }
// How tall the piano under it is, and the least a note of it may take:
// closer than that its keys are not to be told apart.
const PIANO = 14
const PIANO_LEAST = 3
// A picture shorter than this, one of two either side of an effect at
// its smallest, has no room to give a piano.
const PIANO_ROOM = 140
// How near a peak a press takes it, and how wide the band put there is.
const PEAK_REACH = 24
const COLUMN_GAP = 2
// The second of two parts of a line that is not this sound.
const DOTS = [0.5, 4]
// Of several other sounds, each is a line of its own kind.
const BESIDES = [[], [11, 4], [11, 4, 1, 4], [1, 3.5]]

// How many of a plugin's settings are bands of the equaliser `set`.
const eqCount = (ui, set) => Array.from({ length: 24 }, (_, n) => n)
  .filter((n) => ui.p[`${set}${n + 1}_on`]).length

// ---- one sound's tone made like another's (tone.js)

// The last sound that was heard to be matched, as every equaliser finds
// it: heard in one, it can be matched in another.
const TONE_KEPT = 'Equaliser: the sound to match'
// How long each is heard before there is anything to go by, in seconds,
// and how often the bands are worked out again while one is.
const TONE_LEAST = 1
const TONE_EVERY = 400
const TONE_MOST = 12
// The longest name of a file that is said.
const TONE_NAME = 60
const TONE_NONE = 'That file is silent, or too short'
// What it can be matched by: which of the sounds that are heard, the part
// each one's bands are on, and what one kept without them has to be heard
// again for.
const TONE_BY = [
  { name: 'Both sides', places: ['Both'], from: 0 },
  {
    name: 'Mid and side',
    places: ['Mid', 'Side'],
    from: 1,
    again: 'its middle and sides',
    // What sets the two against each other, whether by the square, and what
    // the second being louder or quieter is called.
    apart: {
      key: 'balance',
      squared: true,
      title: 'Width',
      says: ['wider', 'narrower']
    },
    lined: ' for the middle and one for the sides'
  },
  {
    name: 'Left and right',
    places: ['Left', 'Right'],
    from: 3,
    again: 'its left and right',
    apart: {
      key: 'pan',
      squared: false,
      title: 'Lean',
      says: ['to the right', 'to the left']
    },
    lined: ' for the left and one for the right'
  }
]

// What an equaliser's sheet shows while a tone is being matched, and
// what has been heard for it. `sound(signal)` is what goes in and comes
// out, `free()` how many bands are, `keyed` whether there is a
// sidechain, `place(bands, apart)` puts them there and what sets two halves
// against each other to where `apart` says, if it does, `leave()` goes back,
// and `tell()` has the page look again. Nothing of it is a setting until
// the bands are placed, so nothing of it is a step to undo.
const makeTone = (ui, { sound, free, keyed, place, leave, tell }) => {
  let open = false
  // Each as a whole, its middle, its sides, its left and its right: all are
  // heard at once, so that which it is matched by can be chosen after.
  const nothing = () => Array.from({ length: 5 }, unheard)
  let like = nothing()
  let now = nothing()
  let by = TONE_BY[0]
  // What is being heard: 'key', the sidechain and this sound with it,
  // 'input', what comes in as what to match, 'now', or nothing.
  let hears = null
  let at = null
  // A file being read, what went wrong with one, and whose tone `like`
  // is, where it has a name.
  let file = null
  let trouble = ''
  let named = ''
  let [most, amount] = [6, 100]
  // Whether how the two stand to each other is matched too.
  let wide = false
  let found = null
  let worked = 0
  const moved = new Set()
  const heard = ({ seconds }) => seconds >= TONE_LEAST
  // One kept before the two were heard apart has only the whole.
  const pick = (sounds) => sounds.slice(by.from, by.from + by.places.length)
  const isParted = (sounds) => pick(sounds).some(heard)
  // Where to put what sets the two apart so that they stand as in the other,
  // from where it is: `db` more than now, to the tenth it is said in.
  const setApart = (targets, each) => {
    const handle = by.apart && ui.p[by.apart.key]
    const more = handle && toneApart(targets, each, amount / 100)
    if (typeof more !== 'number') return null
    const { squared, says } = by.apart
    const db = Math.round(more * 10) / 10
    const to = apartAt(handle.plain / 100, squared) + db
    return {
      key: by.apart.key,
      plain: Math.round(100 * apartOf(to, squared)),
      words: db ? `${Math.abs(db).toFixed(1)} dB ${says[db < 0 ? 1 : 0]}` : ''
    }
  }
  const work = () => {
    worked = performance.now()
    found = null
    const places = by.places.map((name) => EQ_PLACES.indexOf(name))
    if (!(isParted(like) && isParted(now))) return
    const [likes, nows] = [pick(like), pick(now)]
    const counts = countsOf(nows)
    const parts = likes.map((one, i) => ({
      target: heard(one) && heard(nows[i]) ? toneTarget(one, nows[i]) : null,
      counts: counts[i]
    }))
    if (!parts.some(({ target }) => target)) return
    const each = toneBandsOf(parts, {
      most: Math.min(most, free()), amount: amount / 100
    })
    const all = parts.reduce((sum, { target, counts }) =>
      sum + (target ? counts : 0), 0)
    found = {
      bands: each.flatMap((one, i) => (one?.bands ?? []).map((band) =>
        ({ ...band, place: places[i] }))),
      apart: wide ? setApart(parts.map(({ target }) => target), each) : null,
      out: each.reduce((sum, one, i) =>
        sum + (one ? one.out * counts[i] : 0), 0) / Math.max(all, 1e-9),
      // Drawn where the bands put it: how loud it all is is no part of it.
      lines: each.flatMap((one, i) => (one
        ? [{
            place: places[i],
            target: parts[i].target.db.map((db, k) =>
              (parts[i].target.heed[k] > 0.05
                ? db * amount / 100 + one.even
                : null)),
            line: toneLine(one.bands)
          }]
        : []))
    }
  }
  const keepLike = (name) => keep(TONE_KEPT, {
    ...heardKept(like[0]),
    halves: like.slice(1).map(heardKept),
    ...(name ? { name } : {})
  })
  // A file is read from its first sample to its last, and is what to
  // sound like once it has been. Another, or a sound that is played for
  // it, has the first one left.
  const take = async (given) => {
    if (hears === 'key' || hears === 'input') hear(hears)
    ;[file, trouble] = [given, '']
    show()
    const isWanted = () => file === given
    const rest = () => new Promise((resolve) =>
      setTimeout(() => resolve(isWanted())))
    const read = async () => {
      const { name, channels } = await readSound(given, Infinity)
      const all = [await heardWhole(channels, RATE, rest)]
      if (all[0] && !heard(all[0])) throw new Error(TONE_NONE)
      const [left, right = left] = channels
      for (const half of [...halvesOf(channels), left, right]) {
        if (all.at(-1)) all.push(await heardWhole([half], RATE, rest))
      }
      return {
        all: all.at(-1) ? all : null, name: name.slice(0, TONE_NAME)
      }
    }
    const { all, name, message } = await read().catch((ex) => ex)
    if (!isWanted()) return
    ;[file, trouble] = [null, message ?? '']
    if (all) {
      ;[like, named] = [all, name]
      keepLike(name)
    }
    work()
    show()
    tell()
  }
  const hear = (what) => {
    trouble = ''
    if (what !== 'now') file = null
    // What was being heard is kept once it is enough to go by.
    if ((hears === 'key' || hears === 'input') && heard(like[0])) keepLike()
    hears = what === hears ? null : what
    at = null
    if (hears === 'key' || hears === 'input') [like, named] = [nothing(), '']
    if (hears === 'key' || hears === 'now') now = nothing()
    work()
    show()
    tell()
  }
  ui.store.on((state, prev) => {
    if (!open) return
    // With a band moved, what comes out is another sound.
    if (state.values !== prev.values && now[0].seconds) {
      const other = state.params.some(({ key }, i) =>
        /^(eq\d+_|eq_scale$|balance$|pan$)/.test(key) && state.values[i] !== prev.values[i])
      if (other) {
        now = nothing()
        work()
        show()
      }
    }
    if (!hears || state.signal === prev.signal) return
    const { signal } = state
    const ways = sound(signal)
    if (!ways) return
    const since = at === null || signal?.at === undefined
      ? 1 / 30
      : (signal.at - at) / signal.rate
    at = signal?.at ?? null
    const seconds = clamp(since, 0, 0.25)
    const hearOn = (sounds, levels, way = []) => sounds.map((one, i) =>
      heardOn(one, [levels, ...way][i], seconds))
    const [before, after, key] = ways.halves ?? []
    if (hears === 'key') like = hearOn(like, ways.key, key)
    if (hears === 'input') like = hearOn(like, ways.before, before)
    if (hears !== 'input') now = hearOn(now, ways.after, after)
    if (performance.now() - worked >= TONE_EVERY) work()
    show()
  })

  // ---- what the sheet shows
  const quiet = {
    begun: () => 0,
    record: () => {},
    turn: (handle, norm) => handle.set(norm),
    press: (handle, move) => move()
  }
  const own = (row, now, put) => ownHandle(quiet, row, {
    now,
    put: (to) => {
      put(to)
      work()
      moved.forEach((fn) => fn())
      show()
      tell()
    },
    on: (fn) => { moved.add(fn); return () => moved.delete(fn) }
  })
  const pill = (title, what, about) => {
    const button = helped(h('button.kit-option', {
      type: 'button', 'aria-pressed': 'false', onclick: () => hear(what)
    }, title), title, about)
    return [what, button]
  }
  const tile = (title, pills, more = []) => {
    const [number, unit] = [h('span.kit-number'), h('span.kit-unit')]
    const el = h('div.kit-setting.kit-eq-heard', {},
      h('span.kit-title', {}, title),
      h('span.kit-value', {}, number, unit),
      h('div.kit-options', { role: 'group', 'aria-label': title },
        pills.map(([, button]) => button), more))
    return {
      el,
      says: ({ seconds }) => {
        number.textContent = String(Math.floor(seconds))
        unit.textContent = seconds >= TONE_LEAST ? ' s heard' : ' s'
      }
    }
  }
  const likes = [
    ...(keyed
      ? [pill('Sidechain', 'key', 'Hears what is sent to the sidechain as ' +
        'what to sound like, and this sound with it, both at once. Press ' +
        'again when enough of the song has gone by.')]
      : []),
    pill('This input', 'input', 'Hears what comes in here, before the ' +
      'bands, as what to sound like: play the other sound through this ' +
      'track, and press again when enough has gone by. It is kept, for ' +
      'this equaliser and for any other.')
  ]
  const field = soundField(take)
  const chooser = helped(h('button.kit-option', {
    type: 'button', onclick: field.open
  }, 'A file'), 'A file', 'Reads a song or any other sound from your ' +
    'computer as what to sound like, all of it at once. Or let one go ' +
    'anywhere on the window. It is kept as This input is, and the file ' +
    'itself is not.')
  const nows = [pill('Hear', 'now', 'Hears the sound that is to be ' +
    'changed, as it comes out of the bands there are now. Press again when ' +
    'enough has gone by.')]
  const [likeTile, nowTile] = [tile('Sound like', likes, [chooser, field.el]),
    tile('This sound', nows)]
  const said = h('span.kit-eq-tone-said', { 'aria-live': 'polite' })
  const placer = helped(h('button.kit-eq-select.kit-eq-place', {
    type: 'button',
    onclick: () => { if (isWorth()) place(found.bands, found.apart) }
  }), 'Place the bands', 'Puts them in the equaliser as bands like any ' +
    'other, beside those there are, to hear and to change. One undo takes ' +
    'them all away.')
  const leaver = helped(h('button.kit-eq-select', {
    type: 'button', onclick: () => leave()
  }, 'Leave'), 'Leave', 'Back to the bands with nothing placed. Escape ' +
    'does it too.')
  const isWorth = () => Boolean(found?.bands.length || found?.apart?.words)
  const WIDER = {
    balance: 'How wide it is on the whole is matched too: placing the bands ' +
      'sets Balance, so that the sides are as loud beside the middle as in ' +
      'the other sound.',
    pan: 'Which way it leans is matched too: placing the bands sets Pan, so ' +
      'that the left and the right are as loud beside each other as in the ' +
      'other sound.'
  }
  const wider = tipped(h('button.kit-option.kit-eq-wide', {
    type: 'button',
    onclick: () => {
      wide = !wide
      work()
      show()
      tell()
    }
  }), (help) => (help && by.apart
    ? { title: by.apart.title, text: WIDER[by.apart.key] }
    : null))
  const halverSaid = h('span', {}, by.name)
  const halver = helped(h('button.kit-option.kit-list-pill.kit-eq-halves', {
    type: 'button',
    'aria-haspopup': 'menu',
    onclick: () => {
      const box = halver.getBoundingClientRect()
      popup(TONE_BY.map((one) => [
        one.name, one === by ? 'chosen' : 'blank', '', () => {
          by = one
          work()
          show()
          tell()
        }
      ]), [box.left, box.bottom + 6], TONE_BY.indexOf(by))
    }
  }, halverSaid, icon('chevron')), 'What is matched', 'The tone of both ' +
    'sides as one, of the middle and of the sides each by itself, or of the ' +
    'left and of the right. By two, the bands are shared out by which brings ' +
    'it nearer, and one that is hardly there gets few. All are always heard, ' +
    'so it can be chosen after.')
  const row = [h('span.kit-eq-tone-name', {}, 'Match tone'), said,
    h('span.kit-eq-gap'), halver, wider, leaver, placer]
  const values = [likeTile.el, nowTile.el]
  const words = () => {
    if (file) return `Reading ${file.name}`
    if (trouble) return trouble
    if (hears === 'key' && !like[0].seconds) return 'The sidechain is silent'
    if (hears === 'input' && !like[0].seconds) {
      return 'Play the sound to match through here'
    }
    if (hears && hears !== 'input' && !now[0].seconds) return 'Play this sound'
    if (!heard(like[0])) return 'Hear what it is to sound like'
    if (!isParted(like)) return `Hear it again, for ${by.again}`
    if (!heard(now[0])) {
      return named ? `${named}: now hear this sound` : 'Then hear this sound'
    }
    if (!found) return 'The two have too little in common'
    const moves = found.apart?.words
    if (!found.bands.length) {
      return moves ? `Only ${moves}` : 'No band is worth placing'
    }
    const near = `Within ${found.out.toFixed(1)} dB`
    return moves
      ? `${near}, and ${moves}`
      : `${near} of what is asked, on average`
  }
  const show = () => {
    if (!open) return
    likeTile.says(like[0])
    nowTile.says(now[0])
    halverSaid.textContent = by.name
    halver.setAttribute('aria-label', `What is matched: ${by.name}`)
    halver.dataset.lit = String(by !== TONE_BY[0])
    wider.hidden = !(by.apart && ui.p[by.apart.key])
    if (by.apart) wider.textContent = by.apart.title
    wider.setAttribute('aria-pressed', String(wide))
    ;[...likes, ...nows].forEach(([what, button]) =>
      button.setAttribute('aria-pressed', String(what === hears)))
    const says = words()
    if (said.textContent !== says) said.textContent = says
    const count = found?.bands.length ?? 0
    const places = !count && isWorth()
      ? `Set the ${by.apart.title.toLowerCase()}`
      : count === 1 ? 'Place 1 band' : `Place ${count || ''} bands`
    if (placer.textContent !== places) {
      placer.textContent = places.replace('  ', ' ')
    }
    placer.disabled = !isWorth()
  }
  return {
    get open () { return open },
    get found () { return found },
    get lined () { return by.lined },
    row,
    values,
    take,
    start: () => {
      open = true
      hears = null
      const was = kept(TONE_KEPT)
      const before = heardFrom(was)
      if (before) {
        const parted = nothing().slice(1).map((none, i) =>
          heardFrom(was.halves?.[i]) ?? none)
        ;[like, named] = [[before, ...parted], was.name ?? '']
      }
      now = nothing()
      post({ type: 'halves', on: true })
      const room = Math.min(TONE_MOST, free())
      most = Math.min(most, room)
      // Made each time, as how many bands are free is an end of one.
      moved.clear()
      values.splice(2, 2,
        value(own({
          key: 'tone-most',
          title: 'Bands',
          about: 'The most bands it may use. It uses fewer where more ' +
            'would bring it no nearer.',
          kind: 'range',
          lo: 1,
          hi: Math.max(2, room),
          step: 1,
          default: Math.min(6, room)
        }, () => most, (to) => { most = to }), { ui }),
        value(own({
          key: 'tone-amount',
          title: 'How much',
          about: 'How much of the difference is made up: all of it at 100%.',
          kind: 'range',
          lo: 0,
          hi: 100,
          step: 1,
          unit: '%',
          default: 100
        }, () => amount, (to) => { amount = to }), { ui }))
      work()
      show()
    },
    stop: () => {
      if (hears) hear(hears)
      ;[file, trouble] = [null, '']
      open = false
      found = null
      post({ type: 'halves', on: false })
    }
  }
}

// The equaliser of a plugin: `opts.set` is which (`eq`, `pre` or
// `post`), `opts.key` whether the plugin has a sidechain for a band
// to listen to, and `opts.label` what the picture is called. Returns
// its parts, for the page to place: `picture` for the glass, `row`,
// `values` and `foot` for the sheet (the last inside the kit's
// `foot`), `phase`, the pill for the header, and `gain`, the pill of the
// gain worked out from the bands, each where the plugin has the settings
// for it. `pick(n)` chooses a band and `picked()` says
// which is chosen.
// Where a setting of band `n` of the equaliser `set` is. Whether shelves
// are as steep as they say is one for all of a plugin's own.
const eqSetting = (ui, set, n, field) => (field === 'steep'
  ? set === 'eq' ? ui.p.eq_steep : undefined
  : ui.p[`${set}${n + 1}_${field}`])

// How much of every band's gain there is: one setting for all of a
// plugin's own, where it has it.
const eqScale = (ui, set) =>
  (set === 'eq' ? ui.p.eq_scale?.plain ?? 100 : 100) / 100

// What two bands have the same of that are one going both ways.
const ALIKE = [
  'shape', 'hz', 'q', 'place', 'slope', 'shelf', 'bypass', 'wall',
  'straight', 'flat', 'narrows', 'curve', 'gentle', 'unit', 'further'
]

// Band `n` of the equaliser `set` as its settings have it, its gain as
// much as there is of it. The kit's own, in front of what is followed,
// follows no level itself.
const eqRead = (ui, set, n) => {
  const scale = eqScale(ui, set)
  const scaled = (db) => clamp(db * scale, -30, 30)
  const at = (field) => eqSetting(ui, set, n, field)
  const plain = (field) => at(field).plain
  const shape = plain('shape')
  const said = eqGentle(shape, eqSlopeOf(plain('slope')),
    at('gentle')?.plain)
  const [wall, straight, flatten] = ['wall', 'straight', 'flat']
    .map((field) => at(field)?.plain === 1)
  const curve = curveOf({
    shape,
    curve: curveBy(at('curve')?.plain, at('unit')?.plain,
      at('further')?.plain)
  })
  const flat = flatten && hasFlat(shape) && !curve
  const narrows = at('narrows')?.plain === 1 && shape === BELL && !curve
  // At 0.71 a shelf's bend is the one it always had, to the last digit.
  const bend = at('shelf')?.plain ?? EQ_FLAT
  const slope = wall && isCut(shape)
    ? EQ_WALL
    : straight && shape === TILT ? EQ_STRAIGHT : said
  const steep = !curve && at('steep')?.plain === 1 && isShelf(shape) &&
    slope > 12
  const follows = at('follows')?.plain === 1
  const [gain, moves] = [scaled(plain('gain')), scaled(at('range')?.plain ?? 0)]
  // One that goes by what stands out in it hears itself, and no key.
  const stands = follows && at('stands')?.plain === 1 &&
    eqCanFollow({ shape })
  return {
    on: plain('on') === 1,
    shape: plain('shape'),
    hz: plain('hz'),
    gain,
    q: narrows
      ? eqNarrowed(plain('q'), gain, follows ? moves : 0)
      : plain('q'),
    slope,
    ...(Math.abs(bend - EQ_FLAT) > 0.005 ? { bend } : {}),
    ...(flat ? { flat } : {}),
    ...(steep ? { steep } : {}),
    ...(curve ? { curve } : {}),
    place: plain('place'),
    follows,
    stands,
    range: moves,
    below: at('below')?.plain === 1,
    like: ALIKE.map((field) => at(field)?.value ?? 0),
    bypass: at('bypass')?.plain === 1,
    // One that goes by what stands out has a choice of its own.
    keyed: at(stands ? 'stands_key' : 'keyed')?.plain === 1,
    ...(follows && !stands && at('ear') ? { hears: earOf(at) } : {})
  }
}
// Where one listens, and on which part, where that is not its own.
const earOf = (at) => ({
  ...(at('ear').plain === 1
    ? { hz: at('ear_hz').plain, q: at('ear_q').plain }
    : {}),
  ...(at('ear_place').plain
    ? { place: at('ear_place').plain - 1 }
    : {})
})

// The settings of how a band follows the level.
const LEVELS = [
  'threshold', 'range', 'reach', 'attack', 'release', 'below', 'relative',
  'keyed', 'linear', 'stands', 'spread', 'lean',
  'stands_key', 'finds',
  'ear', 'ear_hz', 'ear_q', 'ear_place', 'ear_share', 'sudden'
]
// Those that are each way's own where a band goes both.
const WAYS = LEVELS.filter((field) => field !== 'linear')
const awaySays = (count) => (count > 1
  ? `Take these ${count} bands away`
  : 'Take this band away')

const PIANO_KEYS = eqKeys()

export const equaliser = (ui, opts = {}) => {
  const set = opts.set ?? 'eq'
  const count = eqCount(ui, set)
  const at = (n, field) => eqSetting(ui, set, n, field)
  const read = (n) => eqRead(ui, set, n)
  const canMove = Boolean(at(0, 'follows'))
  const readAll = () =>
    eqPaired(Array.from({ length: count }, (_, n) => read(n)))
  // Which bands go both ways, kept as it was while one is being moved: its
  // two halves are put in place one after the other.
  let paired = { values: null, others: [] }
  let moving = false
  const otherOf = (n) => {
    const { values } = ui.store.get()
    if (values !== paired.values && !moving) {
      paired = {
        values, others: canMove ? readAll().map((band) => band.other ?? -1) : []
      }
    }
    return paired.others[n] ?? -1
  }
  const all = () => eqLean(readAll())
  let picked = eqOrder(all())[0] ?? -1
  // For one that goes both ways: whether it is the second way that is
  // shown. The band whose level that is, and it with the other.
  let far = false
  const sideOf = (n) => (far && n === picked && otherOf(n) >= 0
    ? otherOf(n)
    : n)
  const halves = (ns) => ns.flatMap((n) =>
    (otherOf(n) < 0 ? [n] : [n, otherOf(n)]))
  // The bands chosen beside it, if any: the sheet shows `picked`, and
  // what is done to it is done to all of them.
  const also = new Set()
  const members = () => [picked, ...also].filter((n) => n >= 0)
  let view = 'band'
  const watchers = new Set()
  const tell = () => {
    watchers.forEach((fn) => fn())
    window.dispatchEvent(new Event('kit-touch'))
  }
  const { session, store } = ui
  // The band being listened to alone, or -1: never a setting, so it
  // is not saved, undone, or in a preset. One at a time on a page:
  // another equaliser listening stops this one.
  let alone = -1
  let saying = null
  // What is heard while listening: the sound round the band, or only
  // what the band changes. In linear phase a band is not apart from
  // the rest, and it is the sound round it; one that goes by what stands out
  // is done after them and always is.
  let how = 'round'
  const linearNow = () => ui.p.eq_phase?.plain === EQ_LINEAR
  // Whether a band there turns time all the same.
  const turnsTime = (hz) => hz <= (eqFrom(ui) / 2)
  const wholeOnly = () =>
    linearNow() && !(alone >= 0 && read(alone).stands)
  // Beside what a band goes by, that is what there is to hear.
  // What came in is offered where the plugin is an equaliser and no more:
  // in one round something else it is not what that hears.
  const hasIn = set === 'eq'
  const heardHow = () => {
    if (view === 'hears') return 'ear'
    if (how === 'in') return hasIn ? 'in' : 'round'
    return how === 'change' && !wholeOnly() ? 'change' : 'round'
  }
  // How loud it is heard, over what it is: gone with the listening.
  let loud = 0
  let asks = 'round'
  const hear = (n, again = false) => {
    if (n === alone && !again) return
    alone = n
    if (n < 0) loud = 0
    asks = heardHow()
    clearInterval(saying)
    hearBand(set, sideOf(n), heardHow(), loud)
    if (n >= 0) {
      saying = setInterval(() =>
        hearBand(set, sideOf(alone), heardHow(), loud), 1000)
      window.dispatchEvent(new CustomEvent('kit-hear', { detail: set }))
    }
    tell()
  }
  const louder = (db) => {
    const to = clamp(Math.round(db), -HEARS_DB, HEARS_DB)
    if (alone < 0 || to === loud) return
    loud = to
    hear(alone, true)
  }
  window.addEventListener('kit-hear', (event) => {
    if (event.detail === set || alone < 0) return
    alone = -1
    loud = 0
    clearInterval(saying)
    tell()
  })
  window.addEventListener('keydown', (event) => {
    const none = alone < 0 && !also.size && !grab && !stroke && !tone?.open
    if (event.key !== 'Escape' || none) return
    // One press puts one thing away.
    if (event.defaultPrevented || !pic.checkVisibility()) return
    event.preventDefault()
    if (grab) reach(false)
    else if (stroke) sketch(false)
    else if (tone?.open) match(false)
    else if (alone >= 0) hear(-1)
    else choose([picked])
  })
  // Chooses bands, the first of them the one the sheet shows.
  const choose = ([n = -1, ...rest]) => {
    // A run of the wheel or a key was on those chosen before.
    if (n !== picked || rest.length || also.size) session.rest()
    const same = n === picked
    picked = n
    if (!same) far = false
    also.clear()
    rest.forEach((one) => also.add(one))
    if (!same && (n < 0 || !read(n).follows)) view = 'band'
    // Listening goes with the choice: the next band is heard.
    if (alone >= 0 && !same) hear(n)
    else tell()
  }
  const pick = (n) => { if (n !== picked || also.size) choose([n]) }
  // One more chosen, which the sheet then shows, or one let go.
  const toggle = (n) => {
    const now = members()
    if (!now.includes(n)) choose([n, ...now])
    else if (now.length > 1) choose(now.filter((one) => one !== n))
  }
  // Switches bands off and on, keeping them: as the first is, so all.
  const bypass = (ns = members()) => {
    if (!ns.length || !at(ns[0], 'bypass')) return
    const to = read(ns[0]).bypass ? 0 : 1
    putAll(halves(ns).map((n) => [n, { bypass: to }]))
    tell()
  }

  // One setting of whichever band is chosen: what a control reads and
  // moves, so the sheet's numbers are built once and follow the
  // choice.
  // With several chosen it moves the same one of each it is a setting
  // of, their distances kept, as one gesture and one step to undo.
  const takes = (field, n) => {
    const band = read(n)
    if (LEVELS.includes(field)) return band.follows && eqCanFollow(band)
    if (field === 'follows') return eqCanFollow(band)
    if (field === 'gain') return eqHasGain(band.shape)
    if (field === 'straight') return band.shape === TILT
    if (field === 'narrows') return band.shape === BELL
    if (field === 'flat') return hasFlat(band.shape)
    if (['curve', 'unit', 'further'].includes(field)) {
      return hasCurve(band.shape)
    }
    if (field === 'shelf') return hasCurve(band.shape, 0)
    const shown = eqShows(band.shape, band.slope === EQ_WALL,
      { curve: band.curve })
    if (field === 'q') return shown.includes('q') || shown.includes('ring')
    return field !== 'wall' || isCut(band.shape)
  }
  // One that goes both ways is moved as one, but for how each way follows.
  const movesOf = (field, ns = members()) => {
    const those = ns.filter((n) => takes(field, n))
    if (WAYS.includes(field)) return those.map(sideOf)
    return field === 'gain' ? those : halves(those)
  }
  const together = (field, ns, led = picked, shifted = eqShifted) => {
    const handles = movesOf(field, ns).map((n) => at(n, field))
    const lead = at(led, field)
    const plains = handles.map((handle) => handle.plain)
    const from = lead.plain
    const befores = handles.map((handle) => handle.value)
    let began = null
    return {
      begin: () => {
        began = session.begun()
        moving = true
        handles.forEach(({ row }) => post({ type: 'begin', id: row.id }))
      },
      move: (value) => {
        if (!handles.length) return
        const to = plainOf(lead.row, value)
        const goes = lead.row.kind === 'list'
          ? handles.map(() => to)
          : shifted(lead.row, plains, from, to)
        handles.forEach((handle, i) =>
          handle.move(normOf(handle.row, goes[i])))
      },
      end: () => {
        moving = false
        handles.forEach(({ row }) => post({ type: 'end', id: row.id }))
        session.record({
          batch: handles.map((handle, i) => ({
            index: handle.index, before: befores[i], after: handle.value
          })).filter((move) => move.before !== move.after)
        }, began)
        tell()
      }
    }
  }
  // Which way is shown of one that goes both, which is no setting.
  const look = (below) => {
    far = below !== (at(picked, 'below').plain === 1)
    find(null)
    if (alone >= 0) hear(alone, true)
    else tell()
  }
  const looking = {
    begin: () => {}, move: (value) => look(value > 0.5), end: () => {}
  }
  // Of the band chosen, or of one that is always the same.
  const chosen = (field, one = null) => {
    const real = () => {
      const n = one ?? Math.max(picked, 0)
      return at(WAYS.includes(field) ? sideOf(n) : n, field)
    }
    const start = () => {
      const both = otherOf(one ?? picked) >= 0
      if (both && field === 'below') return looking
      if (one !== null) return together(field, [one], one)
      return both || also.size ? together(field) : real()
    }
    let act = null
    const self = {
      get index () { return real().index },
      get row () { return real().row },
      get value () { return real().value },
      get text () { return real().text },
      get plain () { return real().plain },
      begin: () => {
        act = start()
        act.begin()
      },
      move: (value) => act?.move(value),
      end: () => {
        act?.end()
        act = null
      },
      set: (value) => { self.begin(); self.move(value); self.end() },
      turn: (value) => session.turn(self, value),
      press: (value) => session.press(self, () => self.move(value)),
      on: (fn) => {
        watchers.add(fn)
        return store.on((s, prev) => {
          const i = real().index
          if (s.values[i] !== prev.values[i] || s.texts[i] !== prev.texts[i]) {
            fn()
          }
        })
      }
    }
    return self
  }

  // Several settings moved, each band with its own, as one step to
  // undo.
  const putAll = (each) => session.record({ batch: moveAll(each) })
  // The same with no step made of it: what to make one of.
  const moveAll = (each) => {
    return movedAll(each.flatMap(([n, fields]) =>
      Object.entries(fields).map(([field, plain]) => [at(n, field), plain])))
  }
  // Any settings of the plugin's, each with where to put it.
  const movedAll = (moves) => moves.map(([handle, plain]) => {
    const after = normOf(handle.row, plain)
    const before = handle.value
    session.put(handle.index, after)
    return { index: handle.index, before, after }
  }).filter((move) => move.before !== move.after)
  // All of what a band just put there is set to.
  const fresh = (n, fields) => ({
    q: 0.71,
    slope: slopeAt(12),
    place: 0,
    on: 1,
    ...(canMove ? { follows: 0 } : {}),
    ...(at(n, 'bypass') ? { bypass: 0 } : {}),
    ...(at(n, 'ear')
      ? { ear: 0, ear_hz: 1000, ear_q: 1, ear_place: 0, ear_share: 100 }
      : {}),
    ...(at(n, 'wall') ? { wall: 0 } : {}),
    ...(at(n, 'straight') ? { straight: 0, shelf: 0.71 } : {}),
    ...(at(n, 'flat') ? { flat: 0 } : {}),
    ...(at(n, 'narrows') ? { narrows: 0 } : {}),
    ...(at(n, 'curve') ? { curve: 0 } : {}),
    ...(at(n, 'unit') ? { unit: 0 } : {}),
    ...(at(n, 'further') ? { further: 0 } : {}),
    ...(at(n, 'gentle') ? { gentle: 0 } : {}),
    ...(at(n, 'finds') ? { finds: 0 } : {}),
    ...(at(n, 'sudden') ? { sudden: 0 } : {}),
    ...fields
  })
  // What a gain on the picture is set to, with only so much of each there.
  // With nearly none there is no saying.
  const canSet = () => Math.abs(eqScale(ui, set)) >= 0.05
  const unscaled = (band) => (canSet() && band.gain
    ? { ...band, gain: clamp(band.gain / eqScale(ui, set), -30, 30) }
    : band)
  const add = (hz = 1000, db = 0) => {
    const n = eqFree(all())
    if (n < 0) return
    putAll([[n, fresh(n, unscaled(eqNew(hz, db)))]])
    pick(n)
  }
  // All that a band is set to, in its own terms.
  const wholeOf = (n) => {
    const is = `${set}${n + 1}_`
    return Object.fromEntries(store.get().params
      .filter(({ key }) => key.startsWith(is))
      .map(({ key }) => [key.slice(is.length), ui.p[key].plain]))
  }
  const freeOnes = () => all().flatMap((band, n) => (band.on ? [] : [n]))
  // Puts bands where there are none, as many as there is room for, and
  // chooses them: one step to undo, with whatever `and` moves.
  const putDown = (bands, and = []) => {
    const free = freeOnes()
    const each = bands.slice(0, free.length).map((band, i) => {
      const has = Object.entries(band).filter(([field]) => at(free[i], field))
      return [free[i], fresh(free[i], Object.fromEntries(has))]
    })
    if (!each.length) return
    session.rest()
    putAll([...and, ...each])
    const made = all()
    choose(each.map(([n]) => n).filter((n) => !made[n].second))
  }
  const copyBands = () => {
    if (!members().length) return
    clip = eqWords(halves(members()).map(wholeOf))
    navigator.clipboard?.writeText(clip).catch(() => {})
  }
  const pasteBands = async () => {
    const text = await navigator.clipboard?.readText?.().catch(() => null)
    const bands = eqBandsIn(text) ?? eqBandsIn(clip)
    if (!bands) return ui.hint('Not pasted', 'No band has been copied.')
    putDown(bands)
  }
  const double = () => putDown(halves(members()).map(wholeOf))
  // The opposite of what each does, the way it moves as well.
  const turnOver = () => {
    session.rest()
    putAll(halves(members()).filter((n) => eqHasGain(read(n).shape))
      .map((n) => [n, {
        gain: -at(n, 'gain').plain,
        ...(at(n, 'range') ? { range: -at(n, 'range').plain } : {})
      }]))
    tell()
  }
  // One for both sides as two alike, one for each of the two parts: the
  // sound is as it was until one of them is moved.
  const splits = () => halves(members().filter((n) => read(n).place === 0))
  const splitBands = (one, other) => {
    const those = splits()
    putDown(those.map((n) => ({ ...wholeOf(n), place: other })),
      those.map((n) => [n, { place: one }]))
  }
  // What can be done to the bands chosen, for their menu.
  // Each of those chosen to the note it is nearest.
  const toNotes = () => {
    session.rest()
    putAll(halves(members()).map((n) =>
      [n, { hz: hzOf(Math.round(midiOf(read(n).hz))) }]))
  }
  const deeds = () => {
    const [room, many] = [freeOnes().length, members().length > 1]
    const [left, right, mid, side] = [1, 2, 3, 4]
    const splitting = splits().length > 0 && splits().length <= room
    const gains = members().some((n) => eqHasGain(read(n).shape))
    return [
      [many ? 'Copy these bands' : 'Copy this band', 'copy', 'Ctrl C',
        copyBands],
      ['Paste', 'paste', 'Ctrl V', room && pasteBands],
      ['Duplicate', 'plus', 'Ctrl D',
        room >= halves(members()).length && double],
      ['Invert', 'over', '', gains && turnOver],
      ['To the nearest note', 'keys', 'N', toNotes],
      ['Split into left and right', 'split', '',
        splitting && (() => splitBands(left, right))],
      ['Split into mid and side', 'split', '',
        splitting && (() => splitBands(mid, side))]
    ]
  }
  // A second band for the one chosen, on its pitch and as wide, that moves
  // the other way on the other side of the same threshold.
  const answer = () => {
    const n = eqFree(all())
    if (n < 0 || picked < 0 || otherOf(picked) >= 0) return
    const of = Object.fromEntries(
      ['shape', 'hz', 'q', 'place', 'slope', 'shelf', 'narrows', 'curve',
        'gentle', 'unit', 'further',
        'follows', ...LEVELS]
        .filter((field) => at(picked, field))
        .map((field) => [field, at(picked, field).plain]))
    session.rest()
    putAll([[n, fresh(n, {
      ...of, gain: 0, range: -of.range, below: 1 - of.below
    })]])
    const made = all()[n]
    choose([made.second ? made.other : n])
    far = made.second === true
    view = 'level'
    tell()
  }
  // One that goes both ways without the way that is shown.
  const oneWay = () => {
    const [n, m] = [picked, otherOf(picked)]
    if (m < 0) return
    session.rest()
    const kept = far
      ? {}
      : Object.fromEntries(WAYS.filter((field) => at(n, field))
        .map((field) => [field, at(m, field).plain]))
    far = false
    putAll([[m, { on: 0 }], [n, kept]])
    tell()
  }
  const remove = (ns = members()) => {
    if (!ns.length) return
    session.rest()
    const order = eqOrder(all())
    const where = Math.max(...ns.map((n) => order.indexOf(n)))
    const left = order.filter((n) => !ns.includes(n))
    // The next one up is chosen, or where there is none the one below.
    const next = left.find((n) => order.indexOf(n) > where)
    putAll(halves(ns).map((n) => [n, { on: 0 }]))
    picked = next ?? left.at(-1) ?? -1
    also.clear()
    view = 'band'
    if (alone >= 0) hear(-1)
    else tell()
  }
  // The next band up or down in pitch, in place of those chosen or as
  // one more of them.
  const step = (by, more = false) => {
    const order = eqOrder(all())
    if (!order.length) return
    const to = order.indexOf(picked) + by
    const n = order[(to + order.length) % order.length]
    if (more) choose([n, ...members().filter((one) => one !== n)])
    else pick(n)
  }

  // Matching the tone of another sound, which the plugin's one equaliser
  // can: its sheet is then what that needs.
  const tone = set === 'eq' && !opts.sound
    ? makeTone(ui, {
      sound: (signal) => signal?.around?.[set],
      free: () => all().filter((band) => !band.on).length,
      keyed: Boolean(opts.key),
      tell,
      leave: () => match(false),
      place: (bands, apart) => {
        const free = all().flatMap((band, n) => (band.on ? [] : [n]))
        const each = bands.slice(0, free.length)
          .map((band, i) => [free[i], fresh(free[i], unscaled(band))])
        match(false)
        session.rest()
        const handle = apart && ui.p[apart.key]
        session.record({
          batch: [
            ...moveAll(each),
            ...(handle ? movedAll([[handle, apart.plain]]) : [])
          ]
        })
        if (each.length) choose(each.map(([n]) => n))
      }
    })
    : null
  const match = (on) => {
    if (on === tone.open) return
    if (on) {
      if (grab) reach(false)
      sketch(false)
      if (alone >= 0) hear(-1)
      tone.start()
      row.replaceChildren(...tone.row)
      values.dataset.view = 'tone'
      values.dataset.off = 'false'
      values.replaceChildren(...tone.values)
    } else {
      tone.stop()
      row.replaceChildren(...rowParts)
    }
    foot.hidden = on
    tell()
  }
  if (tone) {
    takesSounds('Let go to match its tone', (file) => {
      match(true)
      tone.take(file)
    })
  }

  // ---- the picture
  // How tall each column stands, of what goes in and what comes out,
  // and when they were last moved.
  const columns = {
    before: [],
    after: [],
    second: [],
    beside: [],
    clash: [],
    at: 0
  }
  // The sound as it was when it was held still, or null while it goes
  // on; and while one of its peaks is being chosen, which they are and
  // which of them is pointed at.
  let still = null
  let grab = null
  // The key of the piano the pointer is over, or null.
  let overKey = null
  // The band a double-click would put where the pointer rests, or null.
  let offered = null
  // The curve being drawn by hand, or null while none is asked for: what it
  // is at each pitch so far, and where the pointer was last, while it is
  // down.
  let stroke = null
  const soundOf = (signal) => (opts.sound
    ? opts.sound(signal)
    : signal?.around?.[set])
  const hold = (on, gathers = false) => {
    const { signal } = store.get()
    const sound = soundOf(signal)
    still = on
      ? {
          sound,
          gathers,
          key: sound?.key ?? signal?.followed,
          beside: store.get().beside
        }
      : null
  }
  const heldBand = (touched) => {
    const found = touched?.match(new RegExp(`^${set}(\\d+)_`))
    return found ? Number(found[1]) - 1 : -1
  }
  const draw = (pen) => {
    const { ctx, width, height } = pen
    const bands = all()
    const made = tone?.open ? tone.found : null
    const span = eqSpan([...bands,
      ...(made?.bands ?? []).map((band) => ({ ...band, on: true }))])
    const moved = bands.map((band, n) => (band.on && band.follows &&
      !band.bypass
      ? eqMoved(ui.m[`${set}${n + 1}_moved`]?.value)
      : 0))
    // Of one that goes both ways, what the two come to.
    const went = moved.map((db, n) => db + (moved[bands[n].other] ?? 0))
    // As they are heard: a bypassed band is not in the curve.
    // One that goes by what stands out is moved at a few pitches and not
    // as a whole: its curve stays as it is set, and the sound over it
    // shows what is turned.
    const now = eqLive(bands).map((band, n) =>
      ({ ...band, gain: band.gain + (band.stands ? 0 : moved[n]) }))
    const listening = alone >= 0 && alone === picked && bands[alone]?.on
    const x = (hz) => eqAcross(hz) * width
    const y = (db) => clamp((1 - eqUp(db, span)) * height, -6, height + 6)
    const font = window.getComputedStyle(document.body).fontFamily
    const style = window.getComputedStyle(pic)
    const token = (name) => style.getPropertyValue(name).trim()
    // Every curve is of these: each band's own, a point every 3 pixels.
    const xs = Array.from({ length: Math.ceil(width / 3) + 1 }, (_, i) => i * 3)
    const hzs = xs.map((px) => eqHz(px / width))
    const lines = eqLines(now, hzs)
    const curves = eqParts(now, lines)
    const line = (db, opts2 = {}) => {
      ctx.beginPath()
      xs.forEach((px, i) => (i ? ctx.lineTo : ctx.moveTo)
        .call(ctx, px, y(db[i])))
      if (opts2.fill) {
        ctx.lineTo(width, y(0))
        ctx.lineTo(0, y(0))
        ctx.closePath()
        ctx.fill()
      } else ctx.stroke()
    }
    ctx.lineJoin = 'round'
    ctx.lineCap = 'round'
    // Everything drawn that a button over the picture must keep off:
    // what is written, the dots and the pill.
    const drawn = []
    // The words stand at the top left, or past the dB written there
    // where the picture is so short that the two would meet.
    const topDb = y(eqLineDb(span)) - 18
    const wordsAt = words && topDb < words.offsetHeight ? 40 : 0
    if (words) {
      words.style.left = `${wordsAt}px`
      drawn.push([wordsAt, 0, wordsAt + words.offsetWidth, words.offsetHeight])
    }

    // The sound itself, as dim columns with gaps: what comes out. How
    // tall each stood going in is a dash across it, so all of what
    // went in is a dashed line behind the curve. Over a column the
    // bands took from, the dash stands clear with a paler column up to
    // it; in one they added to, it is under the top.
    const wide = COLUMN * GRAINS[prefs.grain]
    const n = Math.floor(width / wide)
    const sound = still ? still.sound : soundOf(pen.signal)
    const time = performance.now() / 1000
    const since = time - columns.at
    columns.at = time
    const tall = (level) => level * height * 0.8
    // Looked at another way, nothing there was stands for anything.
    const view = eqView()
    const looked = `${view.deep} ${view.leans}`
    const isSame = columns.looked === looked
    columns.looked = looked
    const stand = (way, levels) => {
      const was = columns[way]
      const kept = was.length === n && isSame
      // Held still they stand, and are measured again only when there
      // are more or fewer of them; while they gather, or a peak is looked
      // for, they are the most there has been, and grow.
      if (!still || still.gathers || grab || !kept) {
        columns[way] = eqColumns(levels, n, view).map((level, i) =>
          eqGoes(prefs.pace, kept ? was[i] : undefined, level, since))
      }
      return columns[way].map(tall)
    }
    // Told as two, the first of them is the columns and the second a
    // dashed line over them. What went in is then of the first alone.
    const parts = sound?.parts
    const came = stand('before', parts ? sound.partsIn[0] : sound?.before)
    const goes = stand('after', parts ? parts[0] : sound?.after)
    const bar = (i, from, to) => {
      if (to - from >= 1) {
        ctx.fillRect(i * wide + 1, height - to, wide - COLUMN_GAP,
          to - from)
      }
    }
    ctx.fillStyle = pen.ink
    ctx.globalAlpha = 0.16
    goes.forEach((top, i) => bar(i, 0, top))
    if (prefs.before === 'Shown') {
      ctx.globalAlpha = 0.06
      came.forEach((top, i) => bar(i, goes[i], top))
      ctx.globalAlpha = 0.3
      came.forEach((top, i) => { if (top > 2) bar(i, top - 1.5, top) })
    }
    ctx.globalAlpha = 1

    // Along the tops of a sound's columns.
    const along = (tops, much) => {
      ctx.strokeStyle = pen.ink
      ctx.lineWidth = 1.25
      ctx.beginPath()
      tops.forEach((up, i) => ctx.lineTo((i + 0.5) * wide, height - up))
      ctx.globalAlpha = much
      ctx.stroke()
      ctx.globalAlpha = 1
    }
    if (parts && !tone?.open) {
      ctx.setLineDash([5, 4])
      along(stand('second', parts[1]), 0.8)
      ctx.setLineDash([])
    } else columns.second = []

    // Another plugin's sound beside it: a line along the tops of its
    // columns, and ours lit where the two are about as loud. As two, the
    // first of them is set against our first, and the second is dots.
    // Of several, each is another kind of line, ours is lit where any of
    // them is, and only the first of its two is told of each.
    const theirs = tone?.open
      ? []
      : besideNow().map((one, i) => ({ ...one, i }))
        .filter(({ levels }) => levels)
    if (theirs.length) {
      const was = columns.beside
      const move = (levels, from) => {
        const kept = from?.length === n && isSame
        return still && kept
          ? from
          : eqColumns(levels, n, view).map((level, i) =>
            eqGoes(prefs.pace, kept ? from[i] : undefined, level, since))
      }
      const alone = besideNow().length === 1
      columns.beside = theirs.map(({ peer, i, levels, parts }) => {
        const had = was.find((one) => one.peer === peer)
        const first = move(parts?.[0] ?? levels, had?.first)
        const second = alone && parts ? move(parts[1], had?.second) : null
        return { peer, i, first, second }
      })
      const clash = columns.beside
        .map(({ first }) => eqClash(columns.after, first, view.deep))
      const kept = columns.clash.length === n
      if (!still || !kept || was.length !== theirs.length) {
        columns.clash = columns.after.map((_, i) => eqGoes('Medium',
          kept ? columns.clash[i] : undefined,
          Math.max(...clash.map((one) => one[i])), since))
      }
      ctx.fillStyle = pen.ink
      columns.clash.forEach((much, i) => {
        if (much <= 0.02) return
        const near = clash.reduce((best, one, k) =>
          (one[i] > clash[best][i] ? k : best), 0)
        ctx.globalAlpha = 0.5 * much
        bar(i, 0, Math.min(goes[i], tall(columns.beside[near].first[i])))
      })
      ctx.globalAlpha = 1
      columns.beside.forEach(({ i, first, second }) => {
        ctx.setLineDash(BESIDES[i])
        along(first.map(tall), 0.7)
        if (!second) return
        ctx.setLineDash(DOTS)
        along(second.map(tall), 0.9)
      })
      ctx.setLineDash([])
    } else [columns.beside, columns.clash] = [[], []]

    // What a chosen band listens to, where that is not this sound: in
    // steps, so it is not taken for one of the curves.
    const heardKey = keyNow()
    if (listensToKey() && heardKey.some((db) => db !== null)) {
      const [first, second] = sound?.keyParts ?? [heardKey]
      const steps = (levels) => {
        const key = eqColumns(levels, levels.length, view).map(tall)
        ctx.beginPath()
        key.forEach((up, i) => [i, i + 1].forEach((edge) =>
          ctx.lineTo(edge / key.length * width, height - up)))
        ctx.stroke()
      }
      ctx.strokeStyle = pen.soft
      ctx.lineWidth = 1.5
      steps(first)
      if (second) {
        ctx.setLineDash(DOTS)
        steps(second)
        ctx.setLineDash([])
      }
    }
    showWords()

    // The piano, over the feet of the columns. The key a chosen band is
    // on is lit, and is what is touched while the band is.
    const foot = pianoTall(width, height)
    if (foot) {
      const at = picked >= 0 && bands[picked].on
        ? Math.round(midiOf(bands[picked].hz))
        : -1
      const lit = heldBand(pen.touched) === picked ? pen.accent : pen.ink
      // Those of the other bands stand out less.
      const held = new Set(tone?.open
        ? []
        : eqOrder(bands).map((n) => Math.round(midiOf(bands[n].hz))))
      const top = height - foot
      ctx.fillStyle = token('--glass')
      ctx.fillRect(0, top - 1, width, foot + 1)
      const keys = PIANO_KEYS.map((key) => ({
        ...key, left: key.from * width, right: key.to * width
      }))
      keys.filter(({ black }) => !black).forEach(({ midi, left, right }) => {
        ctx.fillStyle = midi === at ? lit : pen.soft
        ctx.globalAlpha = midi === at || held.has(midi)
          ? 1
          : midi === overKey ? 0.8 : 0.5
        ctx.fillRect(left + 0.5, top, right - left - 1, foot)
      })
      ctx.globalAlpha = 1
      keys.filter(({ black }) => black).forEach(({ midi, left, right }) => {
        ctx.fillStyle = token('--glass')
        ctx.fillRect(left - 0.5, top - 1, right - left + 1,
          foot * BLACK_DOWN + 1)
        if (midi !== at && !held.has(midi) && midi !== overKey) return
        ctx.fillStyle = midi === at ? lit : pen.soft
        ctx.fillRect(left + 0.5, top, right - left - 1, foot * BLACK_DOWN - 1)
      })
      // The one under the pointer is named over it, since they are small.
      const named = keys.find(({ midi }) => midi === overKey)
      if (named) {
        ctx.font = `500 11px ${font}`
        const wide = ctx.measureText(named.name).width
        const left = clamp((named.left + named.right - wide) / 2, 6,
          width - wide - 6)
        ctx.fillStyle = token('--glass')
        ctx.beginPath()
        ctx.roundRect(left - 6, top - 22, wide + 12, 18, 6)
        ctx.fill()
        ctx.fillStyle = pen.ink
        ctx.fillText(named.name, left, top - 9)
        drawn.push([left - 6, top - 22, left + wide + 6, top])
      }
    }

    // The lines: nothing, and a step either side; three pitches.
    const stepDb = eqLineDb(span)
    // The upper one's number is a button, which chooses them.
    if (reaches.textContent !== `+${stepDb}`) reaches.textContent = `+${stepDb}`
    reaches.style.top = `${Math.round(y(stepDb)) - 18}px`
    ctx.font = `11px ${font}`
    ctx.lineWidth = 1
    ;[stepDb, 0, -stepDb].forEach((db) => {
      const py = Math.round(y(db)) + 0.5
      ctx.strokeStyle = db ? pen.line : token('--g-track')
      ctx.beginPath()
      ctx.moveTo(0, py)
      ctx.lineTo(width, py)
      ctx.stroke()
      drawn.push([0, py - 18, 40, py + 2])
      if (db === stepDb) return
      ctx.fillStyle = pen.soft
      ctx.fillText(db ? String(db) : '0 dB', 6, py - 5)
    })
    ;[100, 1000, 10000].forEach((hz) => {
      const px = Math.round(x(hz)) + 0.5
      ctx.strokeStyle = token('--g-track')
      ctx.beginPath()
      ctx.moveTo(px, height - foot - 8)
      ctx.lineTo(px, height - foot)
      ctx.stroke()
      ctx.fillStyle = pen.soft
      ctx.fillText(eqSaysHz(hz), px + 5, height - foot - 3)
      drawn.push([px, height - foot - 16, px + 50, height])
    })

    const held = heldBand(pen.touched)
    const band = bands[picked]
    const shown = picked >= 0 && band?.on
    // What is chosen does by itself, as it is set: of several, all of
    // them together.
    const chosenShape = () => {
      const those = members().map((n) => bands[n])
        .filter((one) => one.on && (!one.bypass || one === band))
      return hzs.map((hz) => eqCurve(those, hz))
    }
    // A curve with the chosen band as `other` in place of as it is now.
    const instead = ({ of, db }, other) => {
      const own = eqLines([other], hzs)[0]
      return of.includes(band.place)
        ? db.map((all, i) => all - lines[picked][i] + own[i] -
          (lines[band.other]?.[i] ?? 0))
        : null
    }
    if (tone?.open) {
      // What is there now stands back for what is being chosen.
    } else if (listening && heardHow() === 'change') {
      // Dark but for what the band does, which is its own shape.
      ctx.fillStyle = token('--glass')
      ctx.globalAlpha = 0.72
      ctx.fillRect(0, 0, width, height)
      ctx.fillStyle = pen.accent
      ctx.globalAlpha = 0.3
      // One that goes by what stands out turns as far as its range.
      line(band.stands
        ? eqLines([{ ...band, gain: band.range }], hzs)[0]
        : lines[picked], { fill: true })
      ctx.globalAlpha = 1
      ctx.strokeStyle = pen.accent
      ctx.lineWidth = 2
      line(lines[picked])
    } else if (listening) {
      // Everything goes dark but what is heard, which is lit in the
      // colour of a thing being held.
      ctx.fillStyle = token('--glass')
      ctx.globalAlpha = 0.72
      ctx.fillRect(0, 0, width, height)
      const heard = heardHow() === 'ear' ? eqEar(read(sideOf(picked))) : band
      const lit = (hz) =>
        height - height * 0.86 * Math.max(0, 1 + eqWindowDb(heard, hz) / 30)
      const trace = () => {
        ctx.beginPath()
        xs.forEach((px, i) => (i ? ctx.lineTo : ctx.moveTo)
          .call(ctx, px, lit(hzs[i])))
      }
      ctx.fillStyle = pen.accent
      ctx.globalAlpha = 0.24
      trace()
      ctx.lineTo(width, height)
      ctx.lineTo(0, height)
      ctx.closePath()
      ctx.fill()
      ctx.globalAlpha = 1
      ctx.strokeStyle = pen.accent
      ctx.lineWidth = 2
      trace()
      ctx.stroke()
    } else if (shown && band.follows && eqCanFollow(band) &&
      view === 'hears' && !band.bypass) {
      // What it goes by, as a hill from the foot of the picture, with the
      // mark it is moved by where that is another pitch than its own.
      const hears = eqEar(read(sideOf(picked)))
      const moving = /_ear_/.test(pen.touched ?? '')
      ctx.fillStyle = moving ? pen.accent : pen.ink
      ctx.strokeStyle = moving ? pen.accent : pen.soft
      const up = (hz) =>
        height - height * 0.5 * Math.max(0, 1 + eqWindowDb(hears, hz) / 30)
      ctx.beginPath()
      xs.forEach((px, i) => (i ? ctx.lineTo : ctx.moveTo)
        .call(ctx, px, up(hzs[i])))
      ctx.lineWidth = 1.5
      ctx.stroke()
      ctx.lineTo(width, height)
      ctx.lineTo(0, height)
      ctx.closePath()
      ctx.globalAlpha = 0.14
      ctx.fill()
      ctx.globalAlpha = 1
      const mark = earMark([width, height])
      if (mark) {
        eqDot(ctx, hears.place, mark, 8, moving ? pen.accent : pen.ink,
          token('--glass'))
        drawn.push([mark[0] - 10, mark[1] - 10, mark[0] + 10, mark[1] + 10])
      }
    } else if (shown && held === picked && !band.bypass) {
      // Purple for what is being touched: the band's own shape.
      ctx.fillStyle = pen.accent
      ctx.globalAlpha = 0.22
      line(chosenShape(), { fill: true })
      ctx.globalAlpha = 1
    } else if (shown && band.follows && eqCanFollow(band)) {
      // A band that follows the level: faint where it was set, dotted
      // where it goes at most. The curve itself is where it is now.
      // On each curve it has a part in.
      ctx.strokeStyle = pen.soft
      ctx.lineWidth = 1.5
      curves.filter(({ of }) => of.includes(band.place)).forEach((curve) => {
        line(instead(curve, band))
        ctx.setLineDash([2, 6])
        ;[band, bands[band.other]].filter(Boolean).forEach(({ range }) =>
          line(instead(curve, { ...band, gain: band.gain + range })))
        ctx.setLineDash([])
      })
    } else if (shown) {
      ctx.strokeStyle = pen.soft
      ctx.lineWidth = 1.5
      ctx.setLineDash([2, 6])
      line(chosenShape())
      ctx.setLineDash([])
    }

    // What every band does together, as it is now: a curve for each
    // part where they are not done the same to. The part the chosen
    // band works on is the one in ink, and with a band on both, all.
    const own = shown && curves.some(({ place }) => place === band.place)
      ? band.place
      : null
    const faint = ({ place }) => listening || tone?.open ||
      (own !== null && place !== own)
    ;[...curves].sort((a, b) => faint(b) - faint(a)).forEach((curve) => {
      ctx.strokeStyle = faint(curve) ? pen.soft : pen.ink
      ctx.lineWidth = faint(curve) ? 1.5 : 2
      ctx.globalAlpha = listening || tone?.open ? 0.5 : 1
      line(curve.db)
    })
    ctx.globalAlpha = 1
    says(curves)

    // The bands: a dot each, the chosen one larger and ringed.
    bands.forEach((one, i) => {
      if (!one.on || one.second) return
      const [across, up] = eqSpot({
        ...now[i], on: true, gain: now[i].gain + (moved[one.other] ?? 0)
      }, span)
      const [px, py] = [across * width, (1 - up) * height]
      const on = i === picked
      const among = on || also.has(i)
      const lit = held === picked && among
      drawn.push([px - 14, py - 14, px + 14, py + 14])
      if (one.bypass && !(listening && on)) {
        // Off, it keeps its place: a ring where its dot was.
        ctx.fillStyle = token('--glass')
        ctx.strokeStyle = pen.soft
        ctx.lineWidth = 2
        ctx.beginPath()
        ctx.arc(px, py, on ? 8 : 5.5, 0, Math.PI * 2)
        ctx.fill()
        ctx.stroke()
        if (among) {
          ctx.lineWidth = 1.5
          ctx.beginPath()
          ctx.arc(px, py, on ? 13 : 11, 0, Math.PI * 2)
          ctx.stroke()
        }
        return
      }
      if ((listening && !on) || tone?.open) {
        ctx.fillStyle = pen.soft
        ctx.globalAlpha = 0.45
        ctx.beginPath()
        ctx.arc(px, py, 5, 0, Math.PI * 2)
        ctx.fill()
        ctx.globalAlpha = 1
        return
      }
      if (on && went[i] && !one.stands) {
        // How far it has moved, as a stem from where it was set.
        ctx.strokeStyle = pen.ink
        ctx.lineWidth = 3
        ctx.beginPath()
        ctx.moveTo(px, (1 - eqSpot(one, span)[1]) * height)
        ctx.lineTo(px, py)
        ctx.stroke()
      }
      eqDot(ctx, one.place, [px, py], on ? 9 : 7,
        lit || (on && listening) ? pen.accent : pen.ink,
        token('--glass'))
      if (among && !lit && !listening) {
        ctx.strokeStyle = pen.ink
        ctx.lineWidth = 1.5
        ctx.beginPath()
        ctx.arc(px, py, on ? 13 : 11, 0, Math.PI * 2)
        ctx.stroke()
      }
    })

    // A tone being matched: what is asked at each pitch as a dotted line,
    // nothing where there is nothing to go by, the curve of the bands that
    // come nearest over it, and a ring for each of them.
    // The middle and the sides matched apart are two of all that, the
    // sides fainter, and each ring has the mark of its part.
    if (made) {
      ctx.lineWidth = 2
      made.lines.forEach(({ place, target, line }) => {
        ctx.strokeStyle = EQ_PLACES[place] === 'Side' ? pen.soft : pen.ink
        const tallness = toneHz.map((hz, i) => [x(hz), target[i]])
        ctx.setLineDash([1, 6])
        ctx.beginPath()
        tallness.forEach(([px, db], i) => {
          if (db === null) return
          const from = i && tallness[i - 1][1] !== null
          ;(from ? ctx.lineTo : ctx.moveTo).call(ctx, px, y(db))
        })
        ctx.stroke()
        ctx.setLineDash([])
        ctx.beginPath()
        line.forEach((db, i) => (i ? ctx.lineTo : ctx.moveTo)
          .call(ctx, x(toneHz[i]), y(db)))
        ctx.stroke()
      })
      ctx.strokeStyle = pen.ink
      made.bands.forEach((band) => {
        const [across, up] = eqSpot({ ...band, on: true, place: 0 }, span)
        const [px, py] = [across * width, (1 - up) * height]
        if (band.place) {
          eqDot(ctx, band.place, [px, py], 7, pen.ink, token('--glass'))
        } else {
          ctx.fillStyle = token('--glass')
          ctx.beginPath()
          ctx.arc(px, py, 6, 0, Math.PI * 2)
          ctx.fill()
          ctx.stroke()
        }
        drawn.push([px - 10, py - 10, px + 10, py + 10])
      })
    }

    // The peaks that can be taken: a ring on each, and by the one that
    // is pointed at, its note.
    grab?.peaks.forEach((peak, i) => {
      const [px, py] = peakAt(peak, width, height)
      const near = i === grab.at
      ctx.strokeStyle = pen.ink
      ctx.lineWidth = near ? 2 : 1.5
      ctx.beginPath()
      ctx.arc(px, py, near ? 9 : 6, 0, Math.PI * 2)
      ctx.stroke()
      drawn.push([px - 10, py - 10, px + 10, py + 10])
    })

    // What a double-click would put where the pointer rests.
    if (offered) {
      ctx.strokeStyle = pen.soft
      ctx.lineWidth = 1.5
      ctx.setLineDash([2, 6])
      line(eqLines([offered], hzs)[0])
      ctx.setLineDash([])
      const [px, py] = [x(offered.hz), y(offered.gain)]
      ctx.beginPath()
      ctx.arc(px, py, 7, 0, Math.PI * 2)
      ctx.stroke()
      drawn.push([px - 10, py - 10, px + 10, py + 10])
    }

    // The curve as it has been drawn so far, with the hand on it.
    if (stroke?.last) {
      ctx.strokeStyle = pen.accent
      ctx.lineWidth = 2
      ctx.beginPath()
      stroke.line.forEach((db, i) => {
        if (db === null) return
        const before = i > 0 && stroke.line[i - 1] !== null
        ;(before ? ctx.lineTo : ctx.moveTo).call(ctx, x(toneHz[i]), y(db))
      })
      ctx.stroke()
    }

    // The box being drawn round some of them, which is what is touched.
    if (box?.open) {
      const [[ax, ay], [bx, by]] = [box.from, box.to]
      const sides = [Math.min(ax, bx), Math.min(ay, by),
        Math.abs(bx - ax), Math.abs(by - ay)]
      ctx.fillStyle = ctx.strokeStyle = pen.accent
      ctx.lineWidth = 1
      ctx.globalAlpha = 0.1
      ctx.fillRect(...sides)
      ctx.globalAlpha = 1
      ctx.strokeRect(...sides)
    }

    // Which part each curve is of, in words by it, where the curves are
    // furthest apart and nothing else is drawn.
    const nameCurves = () => {
      ctx.font = `500 11px ${font}`
      const names = curves.map((curve) => EQ_PLACES[curve.place])
      const wide = names.map((name) => ctx.measureText(name).width)
      const at = curves.map(({ db }) => db.map(y))
      const boxOf = (k, i, over) => {
        const [left, foot] = [xs[i] - wide[k] / 2,
          at[k][i] + (over > 0 ? -7 : 16)]
        return [left, foot - 10, left + wide[k], foot + 2]
      }
      const free = (k, i, over) => {
        const [l, t, r, b] = boxOf(k, i, over)
        return l > 4 && t > 2 && r < width - 4 && b < height - foot - 18 &&
          drawn.every(([dl, dt, dr, db]) =>
            r < dl || l > dr || b < dt || t > db) &&
          at.every((ys) => ys.every((py, j) =>
            xs[j] < l - 3 || xs[j] > r + 3 || py < t || py > b))
      }
      // No further apart than the picture is tall: past its edge there
      // is no telling, and nowhere to stand.
      const seen = curves.map(({ db }) =>
        db.map((v) => clamp(v, -span, span)))
      eqNamesAt(seen, free).forEach((spot, k) => {
        if (!spot) return
        const box = boxOf(k, ...spot)
        ctx.fillStyle = faint(curves[k]) ? pen.soft : pen.ink
        ctx.fillText(names[k], box[0], box[3] - 2)
        drawn.push(box)
      })
    }

    // The button over the picture goes where nothing is, the pill
    // counted before it is drawn: it is clamped to the picture, so
    // where it will be is known.
    const place = (pill) => {
      if (pill) drawn.push(pill)
      if (curves.length > 1) nameCurves()
      if (!grow) return
      const [left, top] = eqClear(drawn,
        [width, height - foot], grow.offsetWidth || 36)
      const at = `${Math.round(left)}px ${Math.round(top)}px`
      if (grow.dataset.at === at) return
      grow.dataset.at = at
      grow.style.left = `${Math.round(left)}px`
      grow.style.top = `${Math.round(top)}px`
    }
    const pillOf = (said, [px, py], held) => {
      ctx.font = `600 12px ${font}`
      const wide = ctx.measureText(said).width + 26
      const [left, top] = eqPillAt([px, py], wide, [width, height - foot],
        drawn[0] && words ? drawn[0].slice(2) : [0, 0])
      place([left, top, left + wide, top + PILL_TALL])
      ctx.fillStyle = held ? pen.accent : token('--g-pill')
      ctx.beginPath()
      ctx.roundRect(left, top, wide, PILL_TALL, 12)
      ctx.fill()
      ctx.fillStyle = held ? token('--glass') : pen.ink
      ctx.font = `600 12px ${font}`
      ctx.fillText(said, left + 13, top + 16)
    }
    if (grab?.peaks.length) {
      const peak = grab.peaks[grab.at]
      pillOf(`${eqSaysHz(peak.hz)}  ${eqNote(peak.hz)}`,
        peakAt(peak, width, height), false)
      return
    }
    if (offered) {
      const name = EQ_SHAPES[offered.shape]
      pillOf(['Double-click', name, eqSaysHz(offered.hz),
        eqHasGain(offered.shape) ? eqSaysDb(offered.gain) : '']
        .filter(Boolean).join('  '), [x(offered.hz), y(offered.gain)], false)
      return
    }
    // What the chosen band is, in a pill over it.
    if (!shown || tone?.open) {
      place(null)
      return
    }
    const order = eqOrder(bands)
    const isHeld = listening || (held === picked && !band.bypass)
    const down = Math.abs(went[picked]) >= 0.05
    const named = `Band ${order.indexOf(picked) + 1}`
    const more = also.size ? `and ${also.size} more` : ''
    const said = listening
      ? (heardHow() === 'change'
          ? `Hearing what ${named.toLowerCase()} changes`
          : heardHow() === 'ear'
            ? eqHearSays(eqEar(read(sideOf(picked)))) +
              (read(sideOf(picked)).keyed ? ' of the key' : '')
            : eqHearSays(band)) +
        (heardHow() === 'in' ? ' as it came in' : '') +
        (loud ? `  ${eqSaysDb(loud)}` : '')
      : (isHeld
          ? [eqSaysHz(band.hz), eqNote(band.hz),
              eqHasGain(band.shape) ? eqSaysDb(band.gain) : '', more]
              .filter(Boolean).join('  ')
          : (down
              ? `${band.stands ? 'Up to ' : ''}` +
                `${Math.abs(went[picked]).toFixed(1)} dB ` +
                `${went[picked] < 0 ? 'down' : 'up'} now`
              : [`${named}${band.bypass ? ', off' : ''}`, more]
                  .filter(Boolean).join(' ')))
    // By its dot, so the two are read together.
    const [across, up] = eqSpot({
      ...now[picked],
      on: true,
      gain: now[picked].gain + (moved[band.other] ?? 0)
    }, span)
    pillOf(said, [across * width, (1 - up) * height], isHeld)
  }
  // What is drawn, for who cannot see it: which parts have a curve.
  const says = (curves) => {
    const said = tone?.open
      ? (tone.found
          ? 'What would make the one sound stand like the other as a ' +
            `dotted line${tone.found.lines.length > 1 ? tone.lined : ''}, ` +
            `and over it what ${tone.found.bands.length} bands ` +
            'would do'
          : 'Nothing to match yet')
      : curves.length > 1
        ? `A curve each for ${curves.map(({ place }) =>
          EQ_PLACES[place]).join(', ')}`
        : 'One curve for all of the sound'
    if (pic.getAttribute('aria-description') !== said) {
      pic.setAttribute('aria-description', said)
    }
  }
  const label = opts.label ?? 'The equaliser: the sound coming out as ' +
    'columns, a dash where each stood going in, the curve over them, and ' +
    'a dot for each band. Drag a dot to move its band, ' +
    'double-click the glass to add one there'
  const pic = picture(ui, draw, { label })
  pic.classList.add('kit-eq-picture')
  pic.dataset.drag = 'true'
  // The keyboard works it too, so it is a place to stand.
  pic.setAttribute('role', 'application')
  pic.tabIndex = 0
  // The foot says how it is worked while it is pointed at.
  const worked = 'Drag a dot to move it. Double-click to add one. ' +
    'Shift-click them, or draw a box, to choose several; ' +
    'drag with Alt for more or less of those.'
  pointedAt(pic, () => tone?.open
    ? ui.hint?.('What is asked, and what the bands would do', 'Dotted, the ' +
      'difference between the two sounds; the line is the bands.')
    : ui.hint?.('The bands', worked))
  pic.addEventListener('pointerleave', () => ui.hint?.())
  // With `opts.grow`, a button over the picture gives it the whole
  // window: the sheet keeps its row and puts its numbers away. It
  // has no ground of its own, so nothing is hidden behind it, and it
  // stands wherever nothing is drawn (`eqClear`).
  const app = () => homeEl()
  const full = () => app()?.dataset.full === 'true'
  const grown = (on) => {
    if (on) app().dataset.full = 'true'
    else delete app().dataset.full
    grow.replaceChildren(icon(on ? 'shrink' : 'grow'))
    grow.setAttribute('aria-pressed', String(on))
    grow.setAttribute('aria-label', on
      ? 'Back to the sheet'
      : 'The picture, as large as the window')
    tell()
  }
  const grow = opts.grow
    ? tipped(h('button.kit-eq-grow', {
      type: 'button',
      'aria-pressed': 'false',
      'aria-label': 'The picture, as large as the window',
      onclick: () => grown(!full())
    }, icon('grow')), (help) => ({
      title: grow.getAttribute('aria-label'),
      text: help ? 'Press again, or Escape, for it as it was.' : ''
    }))
    : null
  if (grow) {
    // A press on it is not a press on the picture under it.
    ;['pointerdown', 'dblclick', 'contextmenu'].forEach((name) =>
      grow.addEventListener(name, (event) => event.stopPropagation()))
    pic.append(grow)
    window.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' && full() && !event.defaultPrevented) {
        event.preventDefault()
        grown(false)
      }
    })
  }

  if (set === 'eq') pic.append(eqScaler(ui) ?? '')
  // How far either way the picture goes: a number of its scale, pressed.
  const reaches = tipped(h('button.kit-eq-reach', {
    type: 'button',
    'aria-haspopup': 'menu',
    'aria-label': 'How far the picture goes',
    onclick: () => {
      const box = reaches.getBoundingClientRect()
      const list = popup(PREFS.reach.map((name) => [
        `Lines at ${name}`, name === prefs.reach ? 'chosen' : 'blank', '',
        () => {
          setPref('reach', name)
          reaches.focus()
        }
      ]), [box.left, box.bottom + 6])
      list.querySelectorAll('button')[PREFS.reach.indexOf(prefs.reach)].focus()
    }
  }), () => ({
    title: 'How far the picture goes',
    text: 'Closer for small moves. It opens out by itself for a band past it.'
  }))
  ;['pointerdown', 'dblclick', 'contextmenu'].forEach((name) =>
    reaches.addEventListener(name, (event) => event.stopPropagation()))
  pic.append(reaches)
  window.addEventListener('kit-prefs', () => tell())

  // Whether a band is chosen that goes by the sidechain. Where a
  // plugin has equalisers round it, what it follows is its own affair.
  const listensToKey = () => {
    const band = picked >= 0 ? read(sideOf(picked)) : null
    return Boolean(opts.key && set === 'eq' && band?.on && band.follows &&
      band.keyed && !band.bypass && eqCanFollow(band))
  }
  const pianoTall = (width, height) => (prefs.piano === 'Shown' &&
    height >= PIANO_ROOM &&
    width / (midiOf(EQ_TO) - midiOf(EQ_FROM)) >= PIANO_LEAST
    ? PIANO
    : 0)
  const peakAt = ({ hz, db }, width, height) => [
    eqAcross(hz) * width, height * (1 - 0.8 * eqSoundUp(db, hz, eqView()))
  ]

  // The other end works the sound out, so it is told how finely, and
  // each time: it may still have what an editor before this one said.
  let lows = null
  let parted = null
  const tellHow = () => {
    if (opts.sound) return
    if (prefs.lows !== lows) {
      lows = prefs.lows
      post({ type: 'finely', on: lows === 'Fine' })
    }
    if (prefs.parts !== parted) {
      parted = prefs.parts
      const of = { 'Middle, sides': 'sides', 'Left, right': 'ears' }[parted]
      post({ type: 'parts', of: of ?? null })
    }
  }
  window.addEventListener('kit-prefs', tellHow)
  requestAnimationFrame(tellHow)

  // ---- the words over it: the sound held still, and one of its peaks
  // taken for a band. Ways of looking, so none of it is saved.
  const wordly = (name, about, onclick) => helped(h('button', {
    type: 'button', 'aria-pressed': 'false', onclick
  }, name), name, about)
  const freezer = wordly('Freeze', 'Holds the sound in the picture, to look ' +
    'at and to set bands by, and goes on gathering: each pitch stands as ' +
    'loud as it has been since. With Shift it is this one moment and no ' +
    'more. What is heard goes on, and the curve still moves. Press again to ' +
    'let it go.', (event) => {
    const on = !still || Boolean(grab)
    grab = null
    hold(on, !event.shiftKey)
    tell()
  })
  const grabber = wordly('Grab a peak', 'Marks where the sound stands out, ' +
    'and goes on gathering for as long as it is on. Press a ring to put a ' +
    'band there as wide as the peak, and drag as you press to turn it up or ' +
    'down. With Ctrl it goes on to the next. From the keyboard, the arrows ' +
    'go from one to the next and Enter takes it. Escape leaves it.',
  () => reach(!grab))
  const drawer = wordly('Draw', 'Draw the curve you want straight onto the ' +
    'picture, in one stroke, and the bands that come to it are put there. ' +
    'Off the bottom at either end is a cut, as steep as you draw it. ' +
    'Undo takes them all away again.', () => sketch(!stroke))
  const matcher = wordly('Match tone', 'Sets bands so that this sound ' +
    'stands like another at every pitch: one on the sidechain, or one that ' +
    'came in here a moment ago. How loud the two are makes no difference. ' +
    'The bands are shown before they are placed.', () => match(!tone.open))
  // Others of our plugins, whose sounds are drawn beside this one. The
  // other end reads each for as long as it is chosen, for every picture
  // this plugin has.
  const besideNow = () => still
    ? still.beside
    : store.get().beside
  const others = () => linkNames(store.get().links?.peers ?? [])
  const awayOf = ({ away }) => linkNames([away])[0].label
  const besider = wordly('Another track', 'Draws the sound of another of ' +
    'our plugins over this one, as a line, from wherever in the project it ' +
    'is, or of up to four, each its own kind of line. Where one is about as ' +
    'loud as this the columns are lit: there one can hide the other. ' +
    'Nothing is routed and nothing is heard of them. Your project keeps ' +
    'which.', () => {
    const { beside } = store.get()
    const ask = (what) => () => {
      post({ type: 'beside', ...what })
      store.receive({ type: 'beside', ...what })
      if (still) hold(true, still.gathers)
      tell()
    }
    const all = others()
    const full = beside.length >= MOST_BESIDE
    const row = (name, on, run) => [name, on ? 'chosen' : 'blank', '', run]
    const box = besider.getBoundingClientRect()
    // Those that are not here come last, and are let go of by a press as
    // the rest are.
    const rows = [
      ...all.map(({ uid, label }) => {
        const less = beside.findIndex(({ peer }) => peer === uid)
        return less < 0
          ? row(label, false, full ? null : ask({ peer: uid, more: true }))
          : row(label, true, ask({ less }))
      }),
      ...beside.flatMap((one, less) => (one.away
        ? [row(`${awayOf(one)}, not open yet`, true, ask({ less }))]
        : []))
    ]
    popup(rows.length
      ? [row('Nothing beside it', !beside.length, ask({ peer: null })), ...rows]
      : [row('No other DAP plugin is open', false, ask({ peer: null }))],
    [box.left, box.bottom + 4],
    1 + rows.findIndex(([, glyph]) => glyph === 'chosen'))
  })
  besider.setAttribute('aria-haspopup', 'menu')
  // Which is which, of a sound that is told as two.
  const partsSay = () => {
    const sound = still ? still.sound : soundOf(store.get().signal)
    if (!sound?.parts) return ''
    return prefs.parts === 'Left, right'
      ? 'The columns are the left, the dashes the right'
      : 'The columns are the middle, the dashes the sides'
  }
  // And which the dots are, of a line told so.
  const dotsSay = (parts) => {
    if (!parts) return ''
    const second = prefs.parts === 'Left, right' ? 'right' : 'sides'
    return `, the dots its ${second}`
  }
  // What one of them is called and what keeps its line away, if anything.
  const besideIs = (beside) => {
    if (beside.away) return [awayOf(beside), 'not open yet']
    const one = others().find(({ uid }) => uid === beside.peer)
    if (!one) return [null, 'not open any more']
    if (!beside.levels) return [one.label, 'waiting']
    return beside.levels.some((db) => db !== null)
      ? [one.label]
      : [one.label, 'silent']
  }
  const besideSays = () => {
    const [beside] = besideNow()
    if (!beside) return ''
    const [name, why] = besideIs(beside)
    if (!name) return `It is ${why}`
    if (why === 'waiting') return `Waiting for ${name}`
    return why
      ? `${name} is ${why}`
      : `The line is ${name}${dotsSay(beside.parts)}`
  }
  const wordSaid = h('span.kit-eq-said', { 'aria-live': 'polite' })
  // Of several, each has its kind of line before its name,
  const keyed = h('span.kit-eq-besides', { role: 'group', hidden: true })
  // and its name is its track's alone, but where two are on one.
  const showBesides = (all) => {
    keyed.hidden = !all.length
    const short = all.map(({ peer, away }) => {
      const one = away ?? others().find(({ uid }) => uid === peer)
      return one?.called || one?.track
    })
    const says = all.map(besideIs).map(([name, why], i) => {
      const alone = short[i] && short.indexOf(short[i]) ===
        short.lastIndexOf(short[i])
      return [alone ? short[i] : name ?? 'One', why].filter(Boolean).join(', ')
    })
    if (keyed.dataset.says === says.join('\n')) return
    keyed.dataset.says = says.join('\n')
    keyed.replaceChildren(...says.map((said, i) => h('span', {
      'data-why': String(Boolean(besideIs(all[i])[1]))
    }, h('svg', { viewBox: '0 0 26 4', 'aria-hidden': 'true' }, h('line', {
      x1: 0.5, x2: 25.5, y1: 2, y2: 2, 'stroke-dasharray': BESIDES[i].join(' ')
    })), h('span', {}, said))))
  }
  const words = opts.sound
    ? null
    : h('div.kit-eq-words', {
      role: 'group', 'aria-label': 'The sound in the picture'
    }, freezer, grabber, drawer, ...(tone ? [matcher] : []), besider, wordSaid,
    keyed)
  // The peaks of what has been gathered so far but for those taken. The one
  // in hand is the furthest out until somebody goes to another, and then
  // stays that one, wherever it comes to in the row.
  const PEAK_NEAR = 1 / 6
  const isNear = (a, b) => Math.abs(Math.log2(a / b)) < PEAK_NEAR
  const findPeaks = () => {
    const was = grab.chosen ? grab.peaks[grab.at]?.hz : null
    grab.peaks = eqPeaks(still.sound?.after)
      .filter(({ hz }) => !grab.taken.some((one) => isNear(hz, one)))
    const same = was ? grab.peaks.findIndex(({ hz }) => isNear(hz, was)) : -1
    const most = Math.max(...grab.peaks.map(({ over }) => over))
    grab.at = same >= 0
      ? same
      : grab.peaks.findIndex(({ over }) => over === most)
  }
  // As long as one is looked for the sound is the most it has been at each
  // pitch, so that a note that comes and goes is found too; and so it is
  // held still, but for one moment of it.
  store.on((state, prev) => {
    if (!(grab || still?.gathers) || state.signal === prev.signal) return
    const [was, now] = [still.sound, soundOf(state.signal)]
    if (!now?.after) return
    const two = (field) => (was?.[field] && now[field]
      ? { [field]: now[field].map((one, i) => eqMost(was[field][i], one)) }
      : {})
    still.sound = {
      ...now,
      before: eqMost(was?.before, now.before),
      after: eqMost(was?.after, now.after),
      ...two('parts'),
      ...two('partsIn')
    }
    const key = now.key ?? state.signal.followed
    if (key) still.key = eqMost(still.key, key)
    // What is in hand stays there till it is let go of.
    if (grab && !drag?.made) findPeaks()
  })
  // While a peak is looked for the sound stands still under the hand,
  // and goes on after if it did before.
  const reach = (on) => {
    if (on === Boolean(grab)) return
    if (on) sketch(false)
    if (on && tone?.open) match(false)
    if (on) {
      const was = Boolean(still)
      if (!was) hold(true)
      grab = { peaks: [], was, at: -1, taken: [], chosen: false }
      findPeaks()
      if (grab.peaks.length) pic.focus({ preventScroll: true })
    } else {
      if (!grab.was) hold(false)
      grab = null
    }
    tell()
  }
  // Whether a curve is to be drawn. One stroke is all it takes, and it is
  // left with that.
  const sketch = (on) => {
    if (on === Boolean(stroke)) return
    if (on) {
      if (grab) reach(false)
      if (tone?.open) match(false)
      if (alone >= 0) hear(-1)
    }
    stroke = on ? { line: toneHz.map(() => null), last: null } : null
    pic.dataset.draws = String(on)
    tell()
  }
  // The bands for what has been drawn. It goes by what the bands on both
  // sides do as they are set, since that is what these are added to.
  const drew = () => {
    const there = eqLive(all()).filter(({ on, place }) => on && place === 0)
    const now = toneHz.map((hz) =>
      there.reduce((sum, band) => sum + eqDb(band, hz), 0))
    const bands = drawnBands(stroke.line, now,
      { most: Math.min(8, freeOnes().length) })
    if (!bands.length) {
      stroke = { line: toneHz.map(() => null), last: null }
      ui.hint('Nothing drawn', 'Draw a line across the picture, away from ' +
        'the curve that is there.')
      return tell()
    }
    sketch(false)
    putDown(bands.map(({ slope, ...band }) => unscaled({
      ...band, ...(slope ? { slope: slopeAt(slope) } : {})
    })))
  }
  // The sidechain at every pitch, or for a plugin that says no more of
  // it, what is followed in coarser steps.
  const keyNow = () => {
    const { signal } = store.get()
    return (still ? still.key : soundOf(signal)?.key ?? signal?.followed) ?? []
  }
  const showWords = () => {
    if (!words) return
    const listens = listensToKey()
    const several = tone?.open || grab || stroke || listens || besideNow().length < 2
      ? []
      : besideNow()
    showBesides(several)
    const says = tone?.open || several.length
      ? ''
      : grab
        ? (grab.peaks.length ? '' : 'No peak stands out')
        : stroke
          ? 'Draw the curve you want in one stroke'
          : (!listens
            // One of them: there is no room for both.
            ? besideSays() || partsSay()
            : (keyNow().some((db) => db !== null)
                ? 'The stepped line is the sidechain' + dotsSay(
                  (still ? still.sound : soundOf(store.get().signal))?.keyParts)
                : 'The sidechain is silent'))
    if (tone) {
      matcher.setAttribute('aria-pressed', String(tone.open))
      matcher.disabled = !tone.open && eqFree(all()) < 0
    }
    freezer.setAttribute('aria-pressed', String(Boolean(still && !grab)))
    besider.hidden = !store.get().links
    besider.setAttribute('aria-pressed', String(besideNow().length > 0))
    drawer.setAttribute('aria-pressed', String(Boolean(stroke)))
    drawer.disabled = !stroke && eqFree(all()) < 0
    grabber.setAttribute('aria-pressed', String(Boolean(grab)))
    grabber.disabled = !grab && eqFree(all()) < 0
    if (wordSaid.textContent !== says) wordSaid.textContent = says
    wordSaid.hidden = !says
  }
  watchers.add(showWords)
  if (words) {
    // A press on them is not one on the picture, unless a dot is there.
    words.addEventListener('pointerdown', (event) => {
      if (under(event) < 0) event.stopPropagation()
    })
    ;['dblclick', 'contextmenu'].forEach((name) =>
      words.addEventListener(name, (event) => event.stopPropagation()))
    pic.append(words)
  }

  // Where the pointer is on the picture, in its own pixels whatever
  // the editor is scaled to, and its size.
  const where = (event) => {
    const box = pic.getBoundingClientRect()
    const scale = pic.clientWidth / box.width
    return [
      [(event.clientX - box.left) * scale, (event.clientY - box.top) * scale],
      [pic.clientWidth, pic.clientHeight]
    ]
  }
  const under = (event) => {
    const bands = all()
    return eqNearest(bands, eqSpan(bands), ...where(event))
  }
  let drag = null
  // Where the mark of a band that listens elsewhere is, in pixels: at its
  // pitch, on top of what it hears.
  const earMark = ([width, height]) => {
    if (view !== 'hears' || picked < 0) return null
    const { hears } = read(sideOf(picked))
    return hears?.hz ? [eqAcross(hears.hz) * width, height * 0.5] : null
  }
  const onEar = (event) => {
    const [[px, py], size] = where(event)
    const mark = earMark(size)
    return Boolean(mark) && Math.hypot(px - mark[0], py - mark[1]) < 16
  }
  // A box being drawn from an empty place: `keep` is what was chosen
  // and stays so, with Shift, and `open` whether it is a box yet and
  // not a press.
  let box = null
  // What the pointer is at, as a pitch and a level.
  const placeOf = (event) => {
    const [[px, py], [width, height]] = where(event)
    return {
      hz: eqHz(clamp(px / width, 0, 1)),
      db: eqGain(clamp(1 - py / height, 0, 1), eqSpan(all()))
    }
  }
  // The peak within reach of the pointer, or -1.
  const peakUnder = (event) => {
    const [[px, py], [width, height]] = where(event)
    const [far, i] = (grab?.peaks ?? []).map((peak, i) => {
      const [x, y] = peakAt(peak, width, height)
      return [Math.hypot(px - x, py - y), i]
    }).sort(([a], [b]) => a - b)[0] ?? [Infinity, -1]
    return far <= PEAK_REACH ? i : -1
  }
  const tookPeak = (hz, more) => {
    if (!more) return reach(false)
    grab.taken.push(hz)
    grab.chosen = false
    findPeaks()
    tell()
  }
  // Puts a band on a peak. It is one step with the drag that follows,
  // which starts at once: `drag.made` is how all of it was before.
  // With `more` there are others to take after it.
  const takePeak = (i, from = null, more = false) => {
    const n = eqFree(all())
    if (n < 0) return
    const { hz, q } = grab.peaks[i]
    session.rest()
    const began = session.begun()
    const fields = fresh(n, { shape: BELL, hz, gain: 0, q })
    const befores = Object.keys(fields).map((field) => at(n, field))
      .map(({ index, value }) => ({ index, before: value }))
    const batch = moveAll([[n, fields]])
    pick(n)
    if (!from) {
      session.record({ batch }, began)
      tookPeak(hz, more)
      return
    }
    drag = {
      n,
      ...from,
      clicked: null,
      going: null,
      made: { befores, began, hz, more }
    }
    takeUp()
    // What is touched stays under the hand until it is let go.
    grab.peaks = []
  }
  // The key of the piano the pointer is on, and the one a drag that began
  // there has come to, which goes by pitch alone however far up it strays.
  const keyUnder = (event) => {
    const [[px, py], [width, height]] = where(event)
    const foot = pianoTall(width, height)
    if (!foot || tone?.open || stroke || py < height - foot) return null
    return eqKeyAt(PIANO_KEYS, px / width, (py - height + foot) / foot)
  }
  const noteAcross = (px, width) =>
    Math.round(midiOf(eqHz(clamp(px / width))))
  const pointKey = (key) => {
    overKey = key
    pic.toggleAttribute('data-keys', key !== null)
    tell()
  }
  pic.addEventListener('pointerleave', () => {
    if (overKey !== null) pointKey(null)
    offer(null)
  })
  // Once the pointer has rested on an empty place, the band that a
  // double-click there would make. It goes as soon as the pointer does, so
  // it is never in the way of what is being done.
  const RESTS_MS = 400
  let rests = null
  const offer = (band) => {
    clearTimeout(rests)
    if (!band && !offered) return
    offered = band
    tell()
  }
  const isEmpty = (event) => event.buttons === 0 && !drag && !box && !grab &&
    !stroke && !tone?.open && alone < 0 && event.target === pic.firstChild &&
    eqFree(all()) >= 0 && keyUnder(event) === null && !onEar(event) &&
    under(event) < 0
  pic.addEventListener('pointermove', (event) => {
    offer(null)
    if (event.pointerType === 'touch' || !isEmpty(event)) return
    const { hz, db } = placeOf(event)
    rests = setTimeout(() => {
      if (!isEmpty(event)) return
      offer({ q: 0.71, slope: 12, on: true, place: 0, ...eqNew(hz, db) })
    }, RESTS_MS)
  })
  ;['pointerdown', 'wheel', 'keydown'].forEach((name) =>
    window.addEventListener(name, () => offer(null), true))
  // A press on a key takes the band that is on it, or else the one chosen,
  // to that note, and it goes from note to note for as long as it is held.
  // With no band at all it puts one there.
  const TWICE_MS = 500
  let struck = null
  const strike = (event, midi) => {
    const bands = all()
    const on = eqOrder(bands)
      .filter((n) => Math.round(midiOf(bands[n].hz)) === midi)
    const n = on.includes(picked) ? picked : on[0] ?? picked
    // The second press of two is the first one's.
    const again = struck?.midi === midi &&
      event.timeStamp - struck.at < TWICE_MS
    if (!again) struck = { midi, at: event.timeStamp, on: on.length, went: false }
    if (n < 0) {
      struck.on = 1
      add(hzOf(midi))
      return
    }
    const [[px, py], [width, height]] = where(event)
    pic.setPointerCapture(event.pointerId)
    session.rest()
    if (!members().includes(n)) pick(n)
    drag = { n, px, py, width, height, clicked: null, going: null, keys: true }
    takeUp()
    const { hz } = drag.going
    const was = at(n, 'hz').value
    hz.move(normOf(at(n, 'hz').row, hzOf(midi)))
    if (at(n, 'hz').value !== was) struck.went = true
  }
  pic.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || tone?.open) return
    if (stroke) {
      pic.setPointerCapture(event.pointerId)
      const last = placeOf(event)
      stroke = { line: drawnOn(toneHz.map(() => null), last, last), last }
      tell()
      return
    }
    if (grab) {
      const i = peakUnder(event)
      if (i >= 0) {
        const [[px, py], [width, height]] = where(event)
        pic.setPointerCapture(event.pointerId)
        takePeak(i, { px, py, width, height },
          event.ctrlKey || event.metaKey)
        return
      }
      reach(false)
    }
    const key = keyUnder(event)
    if (key !== null) return strike(event, key)
    const [[px, py], [width, height]] = where(event)
    if (onEar(event)) {
      const { hz } = read(sideOf(picked)).hears
      drag = { ear: chosen('ear_hz'), hz, px, py, width, height, going: null }
      pic.setPointerCapture(event.pointerId)
      session.rest()
      return
    }
    const n = under(event)
    if (n < 0) {
      const keep = event.shiftKey ? members() : []
      box = { from: [px, py], to: [px, py], keep, open: false }
      pic.setPointerCapture(event.pointerId)
      return
    }
    // With Shift a click chooses one more or lets one go, and a drag is
    // a fine one: which it is, is known when it moves or is let go.
    const chosenNow = members()
    const among = chosenNow.includes(n)
    // Alt and a click is the band's power button, and a drag makes more or
    // less of the gains of all that are chosen.
    const scales = event.altKey
    const clicked = scales
      ? () => bypass()
      : event.shiftKey
        ? () => toggle(n)
        : (chosenNow.length > 1 ? () => pick(n) : null)
    drag = { n, px, py, width, height, clicked, scales, going: null }
    pic.setPointerCapture(event.pointerId)
    session.rest()
    if (event.shiftKey && !among && !scales) return
    // Pressed among several it leads them, and all of them go.
    if (among) choose([n, ...chosenNow.filter((one) => one !== n)])
    else pick(n)
    ui.touch(at(n, 'hz').row.key)
  })
  // Listened to, dots move across only: their gain is not what is being
  // looked for.
  // A setting of a band just made is let go of with no step of its own.
  const apart = (handle) => ({
    begin: () => post({ type: 'begin', id: handle.row.id }),
    move: (value) => handle.move(value),
    end: () => post({ type: 'end', id: handle.row.id })
  })
  const takeUp = () => {
    const { n, ear } = drag
    if (ear) {
      ear.begin()
      drag.going = { hz: ear }
      ui.touch(ear.row.key)
      return
    }
    if (!members().includes(n)) pick(n)
    const turns = !drag.keys && alone < 0 && canSet() &&
      members().some((one) => takes('gain', one))
    const fields = !turns ? ['hz'] : (drag.scales ? ['gain'] : ['hz', 'gain'])
    const going = fields.map((field) => [field, drag.made
      ? apart(at(n, field))
      : together(field, undefined, n,
        field === 'gain' && drag.scales ? eqScaled : eqShifted)])
    going.forEach(([, one]) => one.begin())
    drag.going = Object.fromEntries(going)
    drag.band = read(n)
    drag.span = eqSpan(all())
    // While it is listened to, up and down is how loud.
    drag.loud = alone >= 0 && !drag.keys ? { from: loud, py: null } : null
    ui.touch(at(n, 'hz').row.key)
  }
  // How far a press goes before it is a drag, in pixels.
  const DRAGS = 3
  const LOUD_AFTER = 12
  // How far across makes a band twice as wide.
  const WIDER_PX = 60
  pic.addEventListener('pointermove', (event) => {
    if (stroke) {
      if (!stroke.last) return
      const last = placeOf(event)
      stroke = { line: drawnOn(stroke.line, stroke.last, last), last }
      tell()
      return
    }
    const [[px, py], [width, height]] = where(event)
    if (box) {
      box.to = [clamp(px, 0, width), clamp(py, 0, height)]
      const [ax, ay] = box.from
      box.open = box.open || Math.hypot(px - ax, py - ay) > DRAGS
      if (!box.open) return
      const bands = all()
      const inside = eqInBox(bands, eqSpan(bands), box.from, box.to,
        [width, height])
      const those = [...new Set([...box.keep, ...inside])]
      choose(those.length ? those : [picked])
      return
    }
    if (!drag) {
      const i = grab ? peakUnder(event) : -1
      if (i >= 0) grab.chosen = true
      const key = grab ? null : keyUnder(event)
      if (key === overKey && (i < 0 || i === grab.at)) return
      if (i >= 0) grab.at = i
      pointKey(key)
      return
    }
    if (drag.keys && !drag.moved) {
      if (Math.abs(px - drag.px) <= DRAGS) return
      drag.moved = true
    }
    if (!drag.going) {
      if (Math.hypot(px - drag.px, py - drag.py) <= DRAGS) return
      takeUp()
    }
    // Shift is a tenth of the speed; Ctrl keeps the pitch.
    const by = isFine(event) ? 0.1 : 1
    if (drag.ear) {
      drag.ear.move(normOf(drag.ear.row,
        eqPulled(drag.hz, (px - drag.px) / drag.width * by)))
      return
    }
    const [hz, gain] = [at(drag.n, 'hz'), at(drag.n, 'gain')]
    if (drag.keys) {
      drag.going.hz.move(normOf(hz.row, hzOf(noteAcross(px, width))))
      return
    }
    // Listened to, with Ctrl it is the width that goes across: further is
    // wider. It goes on from where it is, whichever was moved before.
    const wide = alone >= 0 && (event.ctrlKey || event.metaKey) &&
      takes('q', drag.n)
    if (wide) {
      const { row, plain } = at(drag.n, 'q')
      if (!drag.going.q) {
        drag.going.q = together('q', undefined, drag.n)
        drag.going.q.begin()
      }
      drag.wide ??= { px, q: plain }
      drag.going.q.move(normOf(row, clamp(
        drag.wide.q * 2 ** ((drag.wide.px - px) / WIDER_PX * by), 0.1, 40)))
      return
    }
    if (drag.wide) {
      Object.assign(drag, { wide: null, px, py, band: read(drag.n) })
      if (drag.loud) drag.loud = { from: loud, py: null }
    }
    // Only once it is clearly meant: a sweep is never quite level.
    if (drag.loud) {
      const off = py - drag.py
      if (Math.abs(off) > LOUD_AFTER) {
        drag.loud.py ??= drag.py + Math.sign(off) * LOUD_AFTER
      }
      if (drag.loud.py !== null) {
        louder(drag.loud.from + (drag.loud.py - py) / HEARS_PX)
      }
    }
    // A picture that has opened out or closed in goes on from where it is.
    const span = eqSpan(all())
    if (drag.going.gain && span !== drag.span) {
      const { gain: now } = read(drag.n)
      drag.band = { ...drag.band, gain: now }
      Object.assign(drag, { span, py })
    }
    if (!event.ctrlKey && !event.metaKey) {
      drag.going.hz?.move(normOf(hz.row, eqPulled(
        drag.band.hz, (px - drag.px) / drag.width * by)))
    }
    drag.going.gain?.move(normOf(gain.row, clamp((drag.band.gain +
      (drag.py - py) / drag.height * 2 * drag.span * by) / eqScale(ui, set),
    -30, 30)))
  })
  const drop = (event) => {
    if (stroke?.last) {
      if (event.type === 'pointerup') drew()
      else sketch(false)
      return
    }
    if (box) {
      // A press on nothing lets several go and leaves the one shown.
      if (!box.open && !box.keep.length && also.size) choose([picked])
      box = null
      tell()
      return
    }
    if (!drag) return
    const { going, clicked, made } = drag
    drag = null
    if (going) {
      Object.values(going).forEach((one) => one.end())
      if (made) {
        // One step, from before it was there to where it was left.
        const { values } = store.get()
        session.record({
          batch: made.befores
            .map((move) => ({ ...move, after: values[move.index] }))
            .filter((move) => move.before !== move.after)
        }, made.began)
        tookPeak(made.hz, made.more)
      }
    } else if (event.type === 'pointerup') clicked?.()
    ui.touch(null)
  }
  pic.addEventListener('pointerup', drop)
  pic.addEventListener('pointercancel', drop)
  // A double-click on a dot puts its gain back to nothing; on the
  // glass it adds a band there.
  pic.addEventListener('dblclick', (event) => {
    if (tone?.open) return
    const key = keyUnder(event)
    if (key !== null) {
      // One more band on that key, and the one the first press took there
      // back where it was.
      if (struck?.midi !== key || struck.on) return
      if (struck.went) session.undo()
      struck = null
      add(hzOf(key))
      return
    }
    const n = under(event)
    const [[px, py], [width, height]] = where(event)
    if (n >= 0) {
      if (eqHasGain(read(n).shape)) at(n, 'gain').set(at(n, 'gain').row.default)
      return
    }
    add(eqHz(px / width), eqGain(1 - py / height, eqSpan(all())))
  })
  const width = chosen('q')
  const widths = Array.from({ length: count }, (_, n) => chosen('q', n))
  pic.addEventListener('wheel', (event) => {
    const n = tone?.open ? -1 : under(event)
    if (n < 0) return
    event.preventDefault()
    // Over one of several it is the width of them all.
    const q = members().includes(n) ? width : widths[n]
    const by = notchOf(event)
    if (by && !drag) {
      q.turn(normOf(q.row, clamp(q.plain * 1.12 ** by, 0.1, 40)))
    }
  }, { passive: false })
  pic.addEventListener('contextmenu', (event) => {
    if (tone?.open) return
    const n = under(event)
    event.preventDefault()
    if (n < 0) {
      const [[px, py], [width, height]] = where(event)
      const room = freeOnes().length > 0
      popup([
        ['Add a band here', 'plus', '', room && (() =>
          add(eqHz(px / width), eqGain(1 - py / height, eqSpan(all()))))],
        ['Paste', 'paste', 'Ctrl V', room && pasteBands]
      ], [event.clientX, event.clientY])
      return
    }
    if (!members().includes(n)) pick(n)
    const shape = chosen('shape')
    const count = members().length
    popup([
      ...deeds(),
      ...EQ_SHAPES.map((name, i) => [
        name, i === shape.plain ? 'chosen' : 'blank', '',
        () => shape.set(i / (EQ_SHAPES.length - 1))
      ]),
      [awaySays(count), 'close', '', () => remove()]
    ], [event.clientX, event.clientY])
  })
  // The keys, with the picture the place they are on: the arrows move
  // what is chosen as they move a number, and with Ctrl go from band to
  // band, or with Shift too choose one more.
  const [moveHz, moveGain] = ['hz', 'gain'].map((field) => chosen(field))
  pic.addEventListener('keydown', (event) => {
    if (event.target !== pic || tone?.open) return
    const mod = event.ctrlKey || event.metaKey
    const by = ARROWS[event.key]
    if (grab?.peaks.length && (by || event.key === 'Enter')) {
      event.preventDefault()
      if (!by) return takePeak(grab.at, null, mod)
      const { length } = grab.peaks
      grab.chosen = true
      grab.at = (grab.at + by + length) % length
      return tell()
    }
    const does = {
      a: mod && (() => choose([
        ...new Set([...members(), ...eqOrder(all())])])),
      c: mod && copyBands,
      v: mod && pasteBands,
      d: mod && double,
      n: !mod && picked >= 0 && toNotes,
      Enter: () => bypass(),
      Delete: () => remove(),
      Backspace: () => remove()
    }[event.key]
    const upright = event.key === 'ArrowUp' || event.key === 'ArrowDown'
    if (!does && !by) return
    event.preventDefault()
    if (does) return does()
    if (mod) return step(by, event.shiftKey)
    if (picked < 0) return
    const handle = upright ? moveGain : moveHz
    if (upright && alone >= 0) return louder(loud + by)
    if (upright && !members().some((n) => takes('gain', n))) return
    handle.press(nudged(handle.row, handle.value, by, isFine(event)))
  })

  // ---- the row: which band, and the part it works on
  const bandSaid = h('span')
  const bandPill = opener('.kit-eq-which', 'Choose a band', () => {
    const bands = all()
    chooseFrom(bandPill, 'The bands', [
      ...eqOrder(bands).map((n, i) => ({
        chosen: members().includes(n),
        run: () => pick(n),
        faint: bands[n].bypass,
        aside: at(n, 'bypass')
          ? (option) => {
              const says = () =>
                `Band ${i + 1} is ${read(n).bypass ? 'off' : 'on'}`
              const power = h('button.kit-eq-power', {
                type: 'button',
                'aria-label': says(),
                'aria-pressed': String(!bands[n].bypass),
                onclick: () => {
                  bypass([n])
                  const off = read(n).bypass
                  power.setAttribute('aria-pressed', String(!off))
                  power.setAttribute('aria-label', says())
                  option.dataset.faint = String(off)
                  option.querySelector('.kit-eq-says').textContent =
                    eqSays(read(n))
                }
              }, icon('power'))
              return power
            }
          : null,
        cells: [
          h('span.kit-eq-n', {}, String(i + 1)), shapeIcon(bands[n].shape),
          h('span.kit-eq-hz', {}, eqSaysHz(bands[n].hz)),
          h('span.kit-eq-says', {}, eqSays(bands[n])),
          partIcon(bands[n].place)
        ]
      })),
      eqFree(bands) >= 0 && {
        dashed: true,
        run: () => add(),
        cells: [icon('plus'), h('span', {}, 'Add a band')]
      }
    ])
  })
  bandPill.append(bandSaid, icon('chevron'))
  helped(bandPill, 'The bands', 'Every band there is, to choose one or to ' +
    'turn it off, and a place to add one.')
  const place = chosen('place')
  const partSaid = h('span.kit-eq-part')
  const partPill = opener('', 'The part of the sound this band works on', () =>
    chooseFrom(partPill, 'The part of the sound this band works on',
      EQ_PLACES.map((name, i) => ({
        chosen: i === place.plain,
        run: () => place.set(i / (EQ_PLACES.length - 1)),
        cells: [
          partIcon(i), h('span.kit-eq-hz', {}, name),
          h('span.kit-eq-says', {}, EQ_PLACE_NOTES[i])
        ]
      })), { right: true }))
  partPill.append(partSaid, icon('chevron'))
  helped(partPill, 'Part of the sound', 'Both sides, one of them, the middle ' +
    'or the sides: this band works on that alone.')
  hinted(partPill, ui, place, false)
  const tabNames = ['Band', 'Level', ...(at(0, 'ear') ? ['Hears'] : [])]
  const tabs = tabNames.map((name) => h('button.kit-option', {
    type: 'button',
    onclick: () => {
      view = name.toLowerCase()
      if (alone >= 0) hear(alone, true)
      else tell()
    }
  }, name))
  const tabGroup = helped(h('div.kit-options', {
    role: 'group', 'aria-label': 'What is shown for this band'
  }, tabs), 'What is shown', 'Band is its pitch, gain and width. Level is ' +
    'how it follows how loud it is there.' + (at(0, 'ear')
    ? ' Hears is what it goes by: where, how wide and on which part, and ' +
      'the headphones then play that.'
    : ''))
  const adder = roundButton('plus', 'Add a band', () => add(),
    'Puts one at 1 kHz with no gain. Double-click the picture to put one ' +
    'where you point.')
  const remover = roundButton('bin', 'Take this band away', () => remove(),
    'Its settings go with it. Undo has it back.')
  const before = roundButton('prev', 'The band before', () => step(-1),
    'The next one down in pitch.')
  const after = roundButton('next', 'The band after', () => step(1),
    'The next one up in pitch.')
  const listener = roundButton('ears', 'Listen to this band alone',
    undefined, HEAR_HELP)
  listener.classList.add('kit-eq-hear')
  clickOrHold(listener, () => alone === picked, (on) => {
    if (picked >= 0) hear(on ? picked : -1)
  })
  // While listening: which of the three is heard, and how loud. On the
  // picture's line of words, or at the foot where it has none.
  const wayButton = (name, title) => h(words ? 'button' : 'button.kit-option', {
    type: 'button',
    onclick: () => {
      how = name
      if (alone >= 0) hear(alone, true)
      else tell()
    }
  }, title)
  const waysOf = {
    round: 'After',
    ...(hasIn ? { in: 'Before' } : {}),
    change: 'Change'
  }
  const wayHelp = {
    round: 'What sounds within the band after every band has changed it, ' +
      'and nothing outside it.',
    in: 'The same before any band has changed it: what there is to work on, ' +
      'and for a cut what it takes away.',
    change: 'Only what the band adds or takes away.'
  }
  const wayButtons = Object.entries(waysOf).map(([name, title]) =>
    [name, helped(wayButton(name, title), title, wayHelp[name])])
  const ways = h(words ? 'span.kit-eq-ways' : 'span.kit-options.kit-eq-ways', {
    role: 'group', 'aria-label': 'What is heard while listening'
  }, wayButtons.map(([, button]) => button))
  // How loud: dragged up or down, with the arrows or the wheel.
  const loudly = helped(h(words ? 'button.kit-eq-loud' : 'button.kit-option.kit-eq-loud', {
    type: 'button',
    role: 'slider',
    'aria-label': 'How loud it is heard',
    'aria-valuemin': -HEARS_DB,
    'aria-valuemax': HEARS_DB
  }), 'How loud it is heard', 'Drag up or down, or the band\'s dot. What is ' +
    'heard alone is often quiet. It is never turned up past full scale, and ' +
    'is as it was once you stop. Double-click for no louder than it is.')
  const drags = (el, starts) => {
    let from = null
    el.addEventListener('pointerdown', (event) => {
      if (event.button !== 0) return
      from = { y: event.clientY, loud, far: starts, held: false }
    })
    window.addEventListener('pointermove', (event) => {
      if (!from || alone < 0) return
      const up = from.y - event.clientY
      if (Math.abs(up) < from.far) return
      // Off the button by now, or soon: its release is still the button's.
      if (!from.held) el.setPointerCapture(event.pointerId)
      Object.assign(from, { far: 0, held: true })
      louder(from.loud + up / HEARS_PX)
    })
    ;['pointerup', 'pointercancel'].forEach((name) =>
      window.addEventListener(name, () => { from = null }))
  }
  if (words) besider.before(ways, loudly)
  drags(loudly, 0)
  drags(listener, LOUD_AFTER)
  loudly.addEventListener('dblclick', () => louder(0))
  loudly.addEventListener('keydown', (event) => {
    const by = ARROWS[event.key]
    if (!by) return
    event.preventDefault()
    louder(loud + by)
  })
  loudly.addEventListener('wheel', (event) => {
    event.preventDefault()
    louder(loud + notchOf(event))
  }, { passive: false })
  const switcher = roundButton('power', 'This band is on', () => bypass(),
    'Off, the band keeps its place and its numbers and is not heard. ' +
    'Alt and a click on its dot is the same')
  switcher.classList.add('kit-eq-switch')
  const hasSwitches = Boolean(at(0, 'bypass'))
  const rowParts = [
    before, bandPill, after, adder, remover,
    h('span.kit-eq-gap'), tabGroup,
    ...(hasSwitches || set === KEY_EQ ? [listener] : []),
    ...(hasSwitches ? [switcher] : []), partPill]
  const row = h('div.kit-eq-row', {}, rowParts)

  // A slope past 12 chosen for a shelf is meant, and what holds them to 12
  // is let go with it, as one step to undo. Any other that was held is set
  // to the 12 it was, so that only what was chosen moves. It goes by sixes,
  // which are what is meant most often and the fewest filters.
  //
  // Where a band can be gentler than 6 too, that is a setting of its own,
  // since the list a slope is chosen from could not grow at its foot: here
  // the one number runs on under 6, by ones, and moves both.
  const slopes = () => {
    const base = chosen('slope')
    const gentle = at(0, 'gentle') !== undefined
    const [first, least] = gentle ? [0, 1] : [6, 6]
    const steps = 96 - first
    const slopeOf = (value) =>
      Math.max(least, Math.round(value * steps) + first)
    const now = () => {
      const n = Math.max(picked, 0)
      return eqGentle(at(n, 'shape').plain, eqSlopeOf(at(n, 'slope').plain),
        at(n, 'gentle')?.plain)
    }
    const row = {
      steps,
      coarse: 6,
      close: least < 6 ? 6 : 0,
      default: (12 - first) / steps,
      choices: Array.from({ length: steps + 1 }, (_, i) =>
        `${Math.max(i + first, least)} dB/oct`)
    }
    const gentler = (slope) => {
      const is = Math.max(0, 6 - slope)
      const these = members().filter((n) => read(n).shape !== BELL &&
        at(n, 'gentle').plain !== is)
      if (these.length) putAll(these.map((n) => [n, { gentle: is }]))
    }
    const held = (value) => slopeOf(value) > 12 &&
      at(0, 'steep')?.plain === 0 &&
      members().some((n) => isShelf(read(n).shape) && !read(n).curve)
    // Lets go of them, with `more` for each of those chosen.
    const letGo = (more) => {
      const these = members()
      const others = all().flatMap((band, n) =>
        (isShelf(band.shape) && !band.curve && band.slope > 12 &&
          !these.includes(n)
          ? [n]
          : []))
      putAll([
        ...others.map((n) => [n, { slope: slopeAt(12) }]),
        ...these.map((n) => [n, { ...more, steep: 1 }])
      ])
    }
    const whole = (value, otherwise) => {
      if (!held(value)) return otherwise(value)
      session.rest()
      letGo({
        slope: slopeAt(slopeOf(value)), ...(gentle ? { gentle: 0 } : {})
      })
    }
    const self = Object.create(base, {
      row: { get: () => ({ ...base.row, ...row }) },
      value: { get: () => (now() - first) / steps },
      plain: { get: () => now() - first },
      text: { get: () => `${now()} dB/oct` },
      // Let go while a drag is under way, it is one step with it.
      move: {
        value: (value) => {
          if (held(value)) letGo({})
          const slope = slopeOf(value)
          if (gentle) gentler(slope)
          base.move(normOf(base.row, slopeAt(Math.max(slope, 6))))
        }
      },
      set: {
        value: (value) => whole(value, (to) => {
          self.begin()
          self.move(to)
          self.end()
        })
      },
      on: {
        value: (fn) => {
          if (gentle) {
            store.on((state, prev) => {
              const { index } = at(Math.max(picked, 0), 'gentle')
              if (state.values[index] !== prev.values[index]) fn()
            })
          }
          return base.on(fn)
        }
      },
      turn: {
        value: (value) => whole(value, (to) => session.turn(self, to))
      },
      press: {
        value: (value) => whole(value, (to) =>
          session.press(self, () => self.move(to)))
      }
    })
    return self
  }

  // Whose circuit a band is, as one choice of the three settings that say:
  // each goes on where the one before, which could not grow, ends. What the
  // third keeps room for is not offered.
  const whose = () => {
    const base = chosen('curve')
    const more = at(0, 'unit')?.row.choices.slice(1) ?? []
    if (!more.length) return base
    const own = base.row.choices.length
    const units = own + more.length
    const further = at(0, 'further')?.row.choices
      .slice(1, 1 + EQ_CURVES.length - units) ?? []
    const choices = [...base.row.choices, ...more, ...further]
    const none = further.length ? { further: 0 } : {}
    const last = choices.length - 1
    return Object.create(base, {
      row: { get: () => ({ ...base.row, choices }) },
      value: {
        get: () => curveBy(base.plain,
          at(Math.max(picked, 0), 'unit').plain,
          at(Math.max(picked, 0), 'further')?.plain) / last
      },
      set: {
        value: (value) => {
          const is = Math.round(value * last)
          const to = is < own
            ? { curve: is, unit: 0, ...none }
            : is < units
              ? { unit: is - own + 1, ...none }
              : { further: is - units + 1 }
          session.rest()
          putAll(halves(members().filter((n) => takes('curve', n)))
            .map((n) => [n, to]))
        }
      }
    })
  }

  // ---- the numbers: the band's own, and how it follows the level
  const made = {
    hz: value(chosen('hz'), { ui }),
    gain: value(chosen('gain'), { ui, bipolar: true }),
    q: value(chosen('q'), { ui }),
    ring: value(chosen('q'), { ui, title: 'Ring' }),
    slope: value(slopes(), { ui }),
    shape: menu(chosen('shape'), { ui }),
    // One of a plugin's own says so in the foot.
    ...(at(0, 'wall') && set === KEY_EQ
      ? { wall: menu(chosen('wall'), { ui }) }
      : {}),
    ...(at(0, 'shelf') ? { bend: value(chosen('shelf'), { ui }) } : {})
  }
  // The pitch as a note as well, drawn beside the name of the number
  // (kit.css) and no part of that name.
  const pitched = made.hz.querySelector('.kit-title')
  // Whether a bell narrows with its gain sits between the two it ties,
  // with how narrow it has come to be.
  const named = made.q.querySelector('.kit-title')
  const narrower = at(0, 'narrows')
    ? helped(h('button.kit-bands-open.kit-eq-narrows', {
      type: 'button',
      'aria-label': 'Narrows with gain',
      onclick: () => {
        const handle = chosen('narrows')
        handle.set(handle.value > 0.5 ? 0 : 1)
      }
    }, icon('narrows')), 'Narrows with gain', 'Wide for a little gain and ' +
      'narrow for a lot: as wide as it says at 6 dB, twice as wide near ' +
      'nothing, 1.4 times as narrow at 12. Beside it is how narrow it is ' +
      'now.')
    : null
  const narrowSaid = h('span.kit-eq-finds')
  if (narrower) named.append(narrower, narrowSaid)
  const showNarrow = (band) => {
    if (!narrower) return
    narrower.hidden = band?.shape !== BELL || band.curve > 0
    const on = !narrower.hidden && at(picked, 'narrows').plain === 1
    narrower.setAttribute('aria-pressed', String(on))
    const says = on ? band.q.toFixed(2) : ''
    if (narrowSaid.textContent !== says) narrowSaid.textContent = says
  }
  // Over or under the threshold sits among the numbers, written as
  // large as they are, so the foot has room for what it says.
  const over = canMove
    ? menu(chosen('below'), { ui, title: 'Moves when' })
    : null
  const answerer = helped(h('button.kit-bands-open.kit-eq-other', {
    type: 'button', 'aria-label': 'Go the other way too', onclick: answer
  }, icon('plus')), 'Go the other way too', 'Has this band move the other ' +
    'way as well, on the other side of its threshold: where it holds what ' +
    'is loud, it then lifts what is quiet. Each way has numbers of its ' +
    'own, and takes one of the bands there are.')
  const aloner = helped(h('button.kit-bands-open.kit-eq-oneway', {
    type: 'button', 'aria-label': 'Take this way away', onclick: oneWay
  }, icon('close')), 'Take this way away', 'This band goes both ways, and ' +
    'Over and Under show the numbers of each. This takes away the one ' +
    'that is shown.')
  over?.querySelector('.kit-title').append(answerer, aloner)
  const level = !canMove ? [] : [
    ...['threshold', 'range', 'reach', 'attack', 'release'].map((field) =>
      value(chosen(field), { ui, bipolar: field === 'range' })),
    over
  ]
  // Where it listens. Told to do it elsewhere it starts from where it is.
  const earAt = () => {
    const put = (value) => {
      const to = Math.round(value)
      session.rest()
      putAll(movesOf('ear').map((n) => {
        const own = at(n, 'ear_hz')
        const first = to && Math.abs(own.value - own.row.default) < 1e-6
        return [n, { ear: to, ...(first ? { ear_hz: read(n).hz } : {}) }]
      }))
    }
    return Object.create(chosen('ear'),
      { set: { value: put }, press: { value: put } })
  }
  const ears = !at(0, 'ear')
    ? null
    : {
        ear: menu(earAt(), { ui, title: 'Listens' }),
        hz: value(chosen('ear_hz'), { ui, title: 'At' }),
        q: value(chosen('ear_q'), { ui, title: 'Width' }),
        place: menu(chosen('ear_place'), { ui, title: 'To' }),
        share: value(chosen('ear_share'), { ui, title: 'Whole sound' }),
        sudden: at(0, 'sudden')
          ? value(chosen('sudden'), { ui, title: 'Only hits' })
          : null
      }
  // One that turns what stands out only ever does it over the threshold,
  // and says in that place how much of what is round it goes with it.
  const spread = at(0, 'spread') ? value(chosen('spread'), { ui }) : null
  // How loud what the band hears is now, as a mark on its threshold's
  // line; and its threshold found from that, over some seconds of it.
  const heardMark = h('i.kit-line-heard', { hidden: true })
  level[0]?.querySelector('.kit-line').append(heardMark)
  const FIND_TICKS = 180
  let finding = null
  const findSaid = h('span.kit-eq-finds')
  const finder = helped(h('button.kit-bands-open.kit-eq-find', {
    type: 'button',
    'aria-label': 'Find threshold',
    'aria-pressed': 'false',
    onclick: () => (finding ? found() : find([]))
  }, icon('find')), 'Find threshold', 'Listens to what this band hears for ' +
    'six seconds, while the song plays, and puts Threshold where the ' +
    'loudest of it moves the band all the way and what is usual does not ' +
    'move it. For a band that moves under it, the quietest. Press again to ' +
    'have it sooner.')
  // Or the threshold goes on finding itself, for as long as nobody takes
  // hold of it: it stays where it had got to then.
  const keepsOn = () => picked >= 0 &&
    at(sideOf(picked), 'finds')?.plain === 1
  const keeper = !opts.sound && at(0, 'finds')
    ? helped(h('button.kit-bands-open.kit-eq-keeps', {
      type: 'button',
      'aria-label': 'Keep finding it',
      onclick: () => {
        find(null)
        const on = !keepsOn()
        putAll([[sideOf(picked), {
          finds: Number(on), ...(on ? {} : { threshold: foundAt() })
        }]])
      }
    }, icon('keeps')), 'Keep finding it', 'The threshold goes where this ' +
      'band\'s sound does, for as long as it plays: the loudest of it moves ' +
      'the band all the way, and what is usual does not move it. A take ' +
      'turned down is treated as it was. Move Threshold by hand and it is ' +
      'yours again, from where it had got to.')
    : null
  let foundNow = null
  // Where it has got to stands in the place of the number it is set to,
  // which counts for nothing meanwhile.
  const foundSaid = h('output.kit-value.kit-eq-found', {
    'aria-label': 'Found'
  })
  if (keeper) level[0].querySelector('.kit-value').before(foundSaid)
  const foundAt = () => foundNow ??
    at(sideOf(picked), 'threshold').plain
  const taken = ({ target }) => {
    if (!keepsOn() || keeper.contains(target)) return
    putAll([[sideOf(picked), { finds: 0, threshold: foundAt() }]])
  }
  if (keeper) {
    ;['pointerdown', 'wheel', 'keydown'].forEach((type) =>
      level[0].addEventListener(type, (event) => {
        if (type !== 'keydown' || !['Tab', 'Shift'].includes(event.key)) {
          taken(event)
        }
      }, { capture: true, passive: true }))
  }
  const showFound = () => {
    if (!keeper) return
    const on = keepsOn()
    keeper.setAttribute('aria-pressed', String(on))
    finder.hidden = on
    level[0].dataset.finds = String(on)
    const says = foundNow === null ? 'Listening' : `${foundNow.toFixed(1)} dB`
    if (!on || foundSaid.textContent === says) return
    const [number, unit] = foundNow === null ? ['', says] : says.split(' ')
    foundSaid.replaceChildren(h('span.kit-number', {}, number),
      h('span.kit-unit', {}, number ? ` ${unit}` : unit))
    level[0].style.setProperty('--found', foundNow === null
      ? 0
      : clamp(normOf(chosen('threshold').row, foundNow)))
  }
  if (!opts.sound) {
    level[0]?.querySelector('.kit-title')
      .append(...[finder, keeper, findSaid].filter(Boolean))
  }
  const find = (levels) => {
    finding = levels
    if (keeper) keeper.hidden = Boolean(levels)
    finder.setAttribute('aria-pressed', String(Boolean(levels)))
    const says = levels
      ? `${Math.ceil((FIND_TICKS - levels.length) / 30)} s`
      : ''
    if (findSaid.textContent !== says) findSaid.textContent = says
  }
  const found = () => {
    const threshold = eqFound(finding, {
      reach: at(sideOf(picked), 'reach').plain,
      below: at(sideOf(picked), 'below').plain === 1
    })
    find(null)
    if (threshold === null) return
    session.rest()
    putAll([[sideOf(picked), { threshold }]])
  }
  // The other end tells it of one band at a time, so it is asked again
  // where it tells of another.
  let asked = null
  let waited = 0
  const levelled = () => {
    const band = picked >= 0 ? read(picked) : null
    return canMove && view === 'level' && band?.on && band.follows &&
      !band.bypass && pic.isConnected
      ? sideOf(picked) + 1
      : 0
  }
  const tellLevel = (again = false) => {
    if (opts.sound || !canMove) return
    const band = levelled()
    if (band === asked && !again) return
    if (band !== asked) {
      find(null)
      foundNow = null
    }
    asked = band
    waited = 0
    post({ type: 'level', set, band })
  }
  store.on((state, prev) => {
    if (state.signal === prev.signal || !canMove || !asked) return
    const told = state.signal?.level
    if (told?.set !== set || told.band !== asked) {
      waited++
      if (waited > 30 || !levelled()) tellLevel(true)
      return
    }
    foundNow = told.found ?? null
    showFound()
    heardMark.hidden = told.db === null
    if (told.db !== null) {
      heardMark.style.setProperty('--heard',
        clamp(normOf(chosen('threshold').row, told.db)))
    }
    if (!finding || told.db === null) return
    find([...finding, told.db])
    if (finding.length >= FIND_TICKS) found()
  })
  const empty = h('p.kit-eq-empty', {},
    'No bands yet. Double-click the glass to add one where you click, ' +
    'or press the plus.')
  const values = h('div.kit-values.kit-eq-values')
  // Where the equaliser can be linear, a band that follows the level
  // says whether it is linear too.
  const linearFlag = at(0, 'linear') && ui.p.eq_phase
    ? flag(chosen('linear'), { ui, title: 'Linear' })
    : null
  ui.p.eq_phase?.on(() => {
    // What can be heard alone changes with the phase.
    if (alone >= 0) hear(alone, true)
    else show()
  })
  ui.p.eq_linear_from?.on(() => show())
  // Where the sidechain a band listens to comes from: one for them
  // all, shown with a band that listens to it.
  const keyFrom = opts.key ? senderPick(ui, 0, { routed: true, title: 'Key from' }) : null
  const keyFlag = opts.key ? flag(chosen('keyed'), { ui, title: 'Key' }) : null
  const standsKeyFlag = opts.key && at(0, 'stands_key')
    ? flag(chosen('stands_key'), { ui, title: 'Key' })
    : null
  // Whether it goes by each pitch in it and turns those that stand out.
  const standsFlag = at(0, 'stands')
    ? flag(chosen('stands'), { ui, title: 'Stands out' })
    : null
  const leanFlag = at(0, 'lean')
    ? flag(chosen('lean'), { ui, title: 'Highs sooner' })
    : null
  const footLevel = h('span.kit-eq-foot-level', {},
    standsFlag, leanFlag,
    canMove ? flag(chosen('relative'), { ui, title: 'Whole sound' }) : null,
    linearFlag, keyFlag, standsKeyFlag, keyFrom)
  const follow = canMove
    ? flag(chosen('follows'), { ui, title: 'Follows level' })
    : h('span')
  // A cut's wall, a tilt's straight line and a bell's flat top, and what
  // each comes to.
  const walled = at(0, 'wall') && set !== KEY_EQ
    ? flag(chosen('wall'), { ui, title: 'Wall' })
    : h('span')
  const straightened = at(0, 'straight')
    ? flag(chosen('straight'), { ui, title: 'Straight line' })
    : h('span')
  const flattened = at(0, 'flat')
    ? flag(chosen('flat'), { ui, title: 'Flat top' })
    : h('span')
  // The same to a notch or a band pass, whose sides it makes steep.
  const steepened = at(0, 'flat')
    ? flag(chosen('flat'), { ui, title: 'Steep sides' })
    : h('span')
  // Whose circuit a shelf or a bell is.
  const curves = at(0, 'curve')
    ? listPill(whose(), {
      ui,
      title: 'Curve',
      offers: (i) => !i || (picked >= 0 && hasCurve(read(picked).shape, i)),
      about: (i) => i === EQ_PASSIVE && read(picked)?.shape === BELL
        ? BELL_SAYS
        : CURVES_SAY[i]
    })
    : null
  const comesTo = h('span.kit-eq-comes')
  const foot = h('span.kit-eq-foot', {}, ...(words ? [] : [ways, loudly]), footLevel, comesTo, walled,
    straightened, flattened, steepened, curves, follow)
  // The gain worked out from the bands, with how much it is.
  // Either of two either side of something has one of its own.
  const makesUp = ui.p[set === 'eq' ? 'auto_gain' : `${set}_auto_gain`]
  const gained = makesUp ? flag(makesUp, { ui, title: 'Auto gain' }) : null
  const gainSaid = h('span.kit-eq-gain')
  // Its second word is apart, for where there is room for the figure or it.
  gained?.querySelector('button').replaceChildren('Auto',
    h('span.kit-eq-gain-word', {}, ' gain'), gainSaid)
  const showGain = () => {
    if (!gained) return
    const db = eqMakeUp(eqLive(all()), set === 'eq' ? heardIn(ui) : undefined)
    const says = makesUp.plain === 1 ? ` ${eqSaysDb(db)}` : ''
    if (gainSaid.textContent !== says) gainSaid.textContent = says
  }
  // A slope a flat bell or a shelf cannot have is held to the nearest it
  // can.
  const heldSays = (band) => {
    if (band?.curve || (!band?.flat && !isShelf(band?.shape))) return ''
    const is = eqSlope(band.shape, band.slope, band.flat, band.steep)
    return is === band.slope ? '' : `Held at ${is} dB/oct`
  }
  // What a band does where that is not what its Gain says.
  const scaledSays = (band) => (band && eqScale(ui, set) !== 1 &&
    eqHasGain(band.shape)
    ? `Scaled to ${eqSaysDb(band.gain)}`
    : '')
  const showShape = () => {
    const band = picked >= 0 ? read(picked) : null
    showNarrow(band)
    const says = band?.slope === EQ_WALL
      ? eqWallSays(band.hz, linearNow() && !turnsTime(band.hz))
      : band?.slope === EQ_STRAIGHT
        ? `${eqSaysDb(band.gain / 5)} an octave`
        : heldSays(band) || scaledSays(band)
    if (comesTo.textContent !== says) comesTo.textContent = says
    comesTo.hidden = !says || view !== 'band'
  }
  store.on((state, prev) => {
    if (state.values === prev.values) return
    showGain()
    showShape()
  })

  const show = () => {
    const bands = all()
    const order = eqOrder(bands)
    // Bands a preset or a host put where there were none are bands too.
    if (!bands[picked]?.on) picked = order[0] ?? -1
    // The second way of one is the band it is a way of.
    if (bands[picked]?.second && !moving) {
      picked = bands[picked].other
      far = !far
    }
    if (picked < 0 || otherOf(picked) < 0) far = false
    const none = picked < 0
    const band = none ? null : bands[picked]
    const canFollow = canMove && !none && eqCanFollow(band)
    if (!canFollow || !band.follows) view = 'band'
    // One that goes by what stands out in it hears itself.
    if (view === 'hears' && band.stands) view = 'level'
    // What is heard goes with what is shown, whoever changed that.
    if (alone >= 0 && asks !== heardHow()) hear(alone, true)
    bandSaid.textContent = none
      ? 'No bands'
      : `Band ${order.indexOf(picked) + 1} of ${order.length}`
    pitched.dataset.note = none ? '' : eqNote(band.hz)
    partSaid.replaceChildren(...(none
      ? []
      : [partIcon(band.place), EQ_PLACES[band.place]]))
    ;[before, after].forEach((b) => { b.disabled = order.length < 2 })
    bandPill.disabled = !order.length && eqFree(bands) < 0
    remover.disabled = none
    adder.disabled = answerer.disabled = eqFree(bands) < 0
    const both = !none && otherOf(picked) >= 0
    answerer.hidden = both
    aloner.hidden = !both
    // A band taken away from anywhere is no longer listened to.
    if (alone >= 0 && alone !== picked) hear(picked)
    // Bands taken away from anywhere are no longer among those chosen.
    ;[...also].filter((n) => !bands[n].on || n === picked)
      .forEach((n) => also.delete(n))
    const count = also.size + 1
    if (!none && also.size) {
      bandSaid.textContent = `${count} of ${order.length} bands`
    }
    remover.setAttribute('aria-label', awaySays(count))
    const chosenSays = also.size
      ? `${eqNamed(order.flatMap((n, i) =>
          (members().includes(n) ? [i + 1] : [])))} are chosen. ${label}`
      : label
    pic.setAttribute('aria-label', chosenSays)
    const off = !none && band.bypass
    ;[listener, switcher].forEach((b) => { b.hidden = none })
    listener.setAttribute('aria-pressed', String(!none && alone === picked))
    switcher.setAttribute('aria-pressed', String(!off))
    const these = also.size ? 'These bands are' : 'This band is'
    switcher.setAttribute('aria-label', `${these} ${off ? 'off' : 'on'}`)
    if (!tone?.open) values.dataset.off = String(off)
    // What listening goes by wears the colour of a thing held.
    const lit = !none && alone === picked
    ;[made.hz, made.q].forEach((el) => {
      if (lit) el.dataset.held = 'true'
      else delete el.dataset.held
    })
    partPill.hidden = none
    tabGroup.hidden = !(canFollow && band.follows)
    tabs.forEach((tab) => tab.setAttribute('aria-pressed',
      String(tab.textContent.toLowerCase() === view)))
    if (tabs[2]) tabs[2].hidden = Boolean(band?.stands)
    const listens = view === 'hears' ? read(sideOf(picked)).hears : null
    const byWhole = !none && at(sideOf(picked), 'relative')?.plain === 1
    if (!tone?.open) {
      values.dataset.view = none ? 'none' : view
      const numbers = none
        ? [empty]
        : (view === 'level'
            ? level.map((el) => (el === over && band.stands ? spread : el))
              .filter(Boolean)
            : listens
              ? [ears.ear, ...(listens.hz ? [ears.hz, ears.q] : []),
                  ears.place, ...(byWhole ? [ears.share] : []),
                  ...(ears.sudden ? [ears.sudden] : [])]
              : [...eqShows(band.shape,
                at(0, 'wall') && band.slope === EQ_WALL, {
                  straight: band.slope === EQ_STRAIGHT,
                  bend: Boolean(made.bend) && (band.curve || 12 ===
                    eqSlope(band.shape, band.slope, false, band.steep)),
                  flat: band.flat,
                  curve: band.curve,
                  lean: eqSlope(band.shape, band.slope) <= 6
                }).flatMap((field) => made[field] ?? []),
              made.shape])
      // One taken out and put back would lose the pointer or the keyboard
      // it is being moved by, so what stays is not touched.
      for (const el of [...values.children]) {
        if (!numbers.includes(el)) el.remove()
      }
      numbers.forEach((el, i) => {
        const there = values.children[i]
        if (there !== el) values.insertBefore(el, there ?? null)
      })
      values.dataset.many = values.children.length > 5
        ? 'six'
        : String(values.children.length > 4)
    }
    walled.hidden = none || !isCut(band.shape) || band.curve > 0
    straightened.hidden = none || band.shape !== TILT || view !== 'band'
    flattened.hidden = none || band.shape !== BELL || band.curve > 0 ||
      view !== 'band'
    steepened.hidden = none || band.shape === BELL || !hasFlat(band.shape)
    if (curves) {
      curves.hidden = none || !hasCurve(band.shape) || view !== 'band'
      curves.show()
    }
    showShape()
    showGain()
    // Which way is heard shows while listening, where there are two.
    ways.hidden = alone < 0 || view === 'hears' || (wholeOnly() && !hasIn)
    wayButtons.forEach(([name, button]) => {
      button.hidden = name === 'change' && wholeOnly()
      button.setAttribute('aria-pressed', String(name === heardHow()))
    })
    loudly.hidden = alone < 0
    loudly.textContent = loud ? eqSaysDb(loud) : '0 dB'
    loudly.setAttribute('aria-valuenow', loud)
    loudly.setAttribute('aria-valuetext', loudly.textContent)
    footLevel.hidden = view === 'band'
    // What stands out is done in frames that are linear already.
    const stands = Boolean(band?.stands)
    if (linearFlag) {
      linearFlag.hidden = stands || ui.p.eq_phase.plain !== EQ_LINEAR
    }
    if (view === 'hears' && linearFlag) linearFlag.hidden = true
    if (leanFlag) leanFlag.hidden = !stands
    // One that turns what stands out goes one way.
    if (standsFlag) standsFlag.hidden = both || view === 'hears'
    if (keyFlag) keyFlag.dataset.away = String(stands)
    if (standsKeyFlag) standsKeyFlag.dataset.away = String(!stands)
    if (keyFrom) {
      keyFrom.dataset.away = String(!bands[sideOf(picked)]?.keyed)
    }
    follow.hidden = !canFollow
    tellLevel()
    showFound()
  }
  watchers.add(show)
  // A band switched on or off, reshaped or set to follow from anywhere
  // (the host, undo, a preset) is shown too.
  const WATCHED = [
    'on', 'shape', 'hz', 'place', 'follows', 'bypass', 'wall', 'straight',
    'flat', 'narrows', 'slope', 'steep', 'stands', 'keyed', 'stands_key',
    'curve', 'gentle', 'finds', 'below', 'unit', 'further', 'relative',
    'ear', 'ear_place', 'ear_hz', 'ear_q'
  ]
  store.on((state, prev) => {
    if (state.values === prev.values) return
    const moved = Array.from({ length: count }, (_, n) => n).some((n) =>
      WATCHED.some((field) => {
        const i = at(n, field)?.index
        return i !== undefined && state.values[i] !== prev.values[i]
      }))
    if (!moved) return
    const was = view
    show()
    // Set to follow the level, a band shows how.
    const band = picked >= 0 ? read(picked) : null
    const i = picked >= 0 ? at(picked, 'follows')?.index ?? -1 : -1
    if (band?.follows && prev.values[i] !== state.values[i] && was === 'band') {
      view = 'level'
      show()
    }
  })
  show()

  return {
    picture: pic,
    row,
    values,
    foot,
    phase: ui.p.eq_phase ? eqPhase(ui) : null,
    gain: gained,
    once: set === 'eq' ? matchOnce(ui) : null,
    sound: set === 'eq' && gained ? bySound(ui) : null,
    whole: set === 'eq' ? eqWhole(ui) : null,
    pick,
    picked: () => picked,
    hear,
    hearing: () => alone,
    grow,
    shrink: () => { if (grow) grown(false) }
  }
}

// Output set so that it goes out as loud as it came in, by what has been
// heard since anything but the levels was last moved, up to ten seconds of
// it; and Match let go, whose work that then is. With Match on what is heard
// stays as it is. It needs a plugin that says how loud the two are
// (`Block::matched`).
const ONCE_MS = 10000
const ONCE_LEAST_MS = 1000
export const onceDb = (heard) => {
  const powers = [0, 1].map((way) =>
    heard.reduce((sum, { both }) => sum + 10 ** (both[way] / 10), 0))
  return heard.length ? 10 * Math.log10(powers[0] / powers[1]) : 0
}
const matchOnce = (ui) => {
  const { store, session } = ui
  const [output, match] = [ui.p.output, ui.p.match]
  if (!output || !match) return null
  const levels = new Set(['output', 'match', 'listen', 'balance']
    .map((key) => ui.p[key]?.index))
  let heard = []
  const isEnough = () => heard.length > 1 &&
    heard.at(-1).at - heard[0].at >= ONCE_LEAST_MS
  const button = roundButton('once', 'Match once', () => {
    if (!isEnough()) return
    const on = match.value > 0.5
    const db = onceDb(heard) + (on ? output.plain : 0)
    session.rest()
    const moves = [
      [output, normOf(output.row, clamp(db, output.row.lo, output.row.hi))],
      [match, 0]
    ].map(([handle, after]) => {
      const before = handle.value
      session.put(handle.index, after)
      return { index: handle.index, before, after }
    }).filter((move) => move.before !== move.after)
    session.record({ batch: moves })
  }, 'Sets Output so it goes out as loud as it came in, by the last few ' +
    'seconds, and lets Match go. It stays put from then on. Play a moment ' +
    'of the song first.')
  button.classList.add('kit-eq-once')
  const show = () => { button.disabled = !isEnough() }
  store.on((state, prev) => {
    if (state.values !== prev.values && heard.length) {
      const moved = state.values.some((value, i) =>
        value !== prev.values[i] && !levels.has(i))
      if (moved) heard = []
    }
    if (state.signal !== prev.signal && state.signal?.matched) {
      const at = performance.now()
      heard = [...heard.filter((one) => at - one.at < ONCE_MS),
        { at, both: state.signal.matched }]
    }
    show()
  })
  show()
  return button
}

// The sound Auto gain goes by as it is set, where a plugin has the settings
// for it.
const heardIn = (ui) => {
  const all = HEARD_KEYS.map((key) => ui.p[key])
  if (!all.every(Boolean)) return undefined
  const says = all.map(({ plain }) => plain)
  return {
    more: says.slice(0, HEARD_AT.length),
    middle: says.slice(HEARD_AT.length).map((percent) => percent / 100)
  }
}
// Auto gain made to go by the sound that comes in, by what has been heard of
// it, up to half a minute: a press sets how much there is at each octave as
// one step, and turns Auto gain on. It goes with the song and moves no more.
// Pressed again it is music's average, as it began. It needs a plugin that
// says how much there is (`Block::matched`) and has the settings
// (`kit::auto_gain_heard`).
const SOUND_MS = 30000
const SOUND_LEAST_MS = 3000
// Under this, in tenths of a dB, all of it is a gap and no part of the time.
const SOUND_LEAST = -700
const bySound = (ui) => {
  const { store, session } = ui
  const all = HEARD_KEYS.map((key) => ui.p[key])
  if (!all.every(Boolean)) return null
  const isSet = () => all.some(({ row, value }) =>
    Math.abs(value - row.default) > 1e-6)
  let heard = []
  const isEnough = () => heard.length > 1 &&
    heard.at(-1).at - heard[0].at >= SOUND_LEAST_MS
  const button = roundButton('ears', 'By this sound', () => {
    const lit = isSet()
    if (!lit && !isEnough()) return
    const { more, middle } = eqHeardOf(heard.map(({ thirds }) => thirds))
    const says = [...more, ...middle.map((share) => 100 * share)]
    session.rest()
    const moves = [
      ...all.map((handle, i) =>
        [handle, lit ? handle.row.default : normOf(handle.row, says[i])]),
      ...(lit ? [] : [[ui.p.auto_gain, 1]])
    ].map(([handle, after]) => {
      const before = handle.value
      session.put(handle.index, after)
      return { index: handle.index, before, after }
    }).filter((move) => move.before !== move.after)
    session.record({ batch: moves })
  }, 'Auto gain goes by the sound you are playing, and not by what music has ' +
    'on average: nearer, most of all for one instrument. Play the loud part ' +
    'for a few seconds, then press. It is kept with the song. Press again ' +
    'for the average.')
  button.classList.add('kit-eq-sound')
  const show = () => {
    const lit = isSet()
    button.disabled = !lit && !isEnough()
    button.dataset.lit = String(lit)
    button.setAttribute('aria-pressed', String(lit))
  }
  store.on((state, prev) => {
    const { thirds } = state.signal ?? {}
    const isNew = state.signal !== prev.signal && thirds &&
      thirds.some((half) => half.some((db) => db > SOUND_LEAST))
    if (isNew) {
      const at = performance.now()
      heard = [...heard.filter((one) => at - one.at < SOUND_MS),
        { at, thirds }]
    }
    show()
  })
  show()
  return button
}

// The pitch from which bands are linear in linear phase, or nought where
// every one is.
const eqFrom = (ui) =>
  EQ_LINEAR_FROMS[ui.p.eq_linear_from?.plain ?? 0]

// Every length linear phase can be as one choice, where the longest is a
// setting of its own: any other lets go of that.
const EQ_LONGEST = '1.5 s'
const eqLengths = (ui) => {
  const [length, longest] = [ui.p.eq_length, ui.p.eq_longest]
  const choices = [...length.row.choices, EQ_LONGEST]
  const last = choices.length - 1
  const at = () => (longest.plain === 1 ? last : length.plain)
  const set = (value) => {
    const to = Math.round(value * last)
    const both = to === last
      ? [[longest, 1]]
      : [[longest, 0], [length, to / (last - 1)]]
    ui.session.rest()
    const batch = both.map(([handle, after]) => {
      const { index, value: before } = handle
      ui.session.put(index, after)
      return { index, before, after }
    })
    const moved = batch.filter((one) => one.before !== one.after)
    ui.session.record({ batch: moved })
  }
  return Object.create(length, {
    row: {
      get: () => ({
        ...length.row,
        choices,
        default: length.row.default * (last - 1) / last
      })
    },
    value: { get: () => at() / last },
    plain: { get: at },
    text: { get: () => choices[at()] },
    set: { value: set },
    on: {
      value: (fn) => {
        const offs = [length.on(fn), longest.on(fn)]
        return () => offs.forEach((off) => off?.())
      }
    }
  })
}

// The lengths there are where only the bands from a pitch up are linear, as
// one choice: those of a setting of their own (kit::eq_mixed_length), then
// the shortest linear phase has, then whichever longer one that is set to.
const EQ_MIXED = 5
const eqMixedLengths = (ui, linear) => {
  const shorter = ui.p.eq_mixed_length
  const [length, longest] = [ui.p.eq_length, ui.p.eq_longest]
  const [first, second] = length.row.choices
  const last = EQ_MIXED + 1
  const least = () => linear.text === first
  const at = () => (shorter.plain ? shorter.plain - 1 : least() ? EQ_MIXED : last)
  const set = (value) => {
    const to = Math.round(value * last)
    const wanted = to < EQ_MIXED
      ? [[shorter, (to + 1) / EQ_MIXED]]
      : [[shorter, 0],
          to === EQ_MIXED && [length, 0],
          to === EQ_MIXED && longest && [longest, 0],
          to === last && least() &&
            [length, 1 / (length.row.choices.length - 1)]].filter(Boolean)
    ui.session.rest()
    const moved = wanted.map(([handle, after]) => {
      const { index, value: before } = handle
      ui.session.put(index, after)
      return { index, before, after }
    }).filter((one) => one.before !== one.after)
    ui.session.record({ batch: moved })
  }
  const longer = () => (least() ? second : linear.text)
  return Object.create(shorter, {
    row: {
      get: () => ({
        ...shorter.row,
        short: length.row.short,
        choices: [...shorter.row.choices.slice(1), first, longer()],
        default: 1
      })
    },
    value: { get: () => at() / last },
    plain: { get: at },
    text: {
      get: () => (shorter.plain ? shorter.text : linear.text)
    },
    longer: { get: longer },
    set: { value: set },
    on: {
      value: (fn) => {
        const offs = [shorter, linear].map((handle) => handle.on(fn))
        return () => offs.forEach((off) => off?.())
      }
    }
  })
}

// The pill on the header that says how the equaliser runs and what
// it costs, and opens the panel where that is chosen.
const eqPhase = (ui) => {
  const phase = ui.p.eq_phase
  const length = ui.p.eq_longest ? eqLengths(ui) : ui.p.eq_length
  const said = h('span')
  // Where the full path can be played, that is chosen beside what a
  // render gets, as the one is a preview of the other.
  const from = ui.p.eq_linear_from
  // How long it is in a render, where that can be more than it is set to.
  const longer = ui.p.eq_render_length
  const mixed = ui.p.eq_mixed_length && from
    ? eqMixedLengths(ui, length)
    : null
  const rows = [phase, length, mixed, from, ui.p.eq_ahead,
    ui.p.eq_resolution, ui.p.eq_render && ui.p.played, ui.p.eq_render,
    longer].filter(Boolean)
  // Where each band says for itself whether it is linear as it
  // follows the level, the panel says how many do, in the place the
  // choice of how many used to be.
  const linears = Array.from({ length: 24 }, (_, n) => n + 1)
    .filter((n) => ui.p[`eq${n}_linear`])
  const counted = h('p.kit-eq-note')
  const count = linears.length
    ? h('div.kit-eq-group', {},
      h('span.kit-title', {}, 'Bands that follow the level'), counted)
    : null
  const groups = rows.map((handle) => h('div.kit-eq-group', {},
    h('span.kit-title', {}, handle.row.short),
    choice(handle, { ui }),
    h('p.kit-eq-note', {}, handle.row.about)))
  // How far ahead a band that follows the level hears, and which can.
  const hearers = Array.from({ length: ui.p.eq_ahead ? 24 : 0 }, (_, n) => n)
    .filter((n) => ui.p[`eq${n + 1}_follows`])
  const hearing = groups[rows.indexOf(ui.p.eq_ahead)]
  // What only linear phase uses is dimmed while the bands are filters.
  const linearOnly = [count, ...groups.filter((_, i) =>
    [length, mixed, from].includes(rows[i]))].filter(Boolean)
  // One of the two is there, by whether every band is linear.
  const lengths = [length, mixed].map((handle) => groups[rows.indexOf(handle)])
  const longerPill = lengths[1]?.querySelector('.kit-option:last-child')
  // How finely what stands out is found, while a band goes by it.
  const finely = groups[rows.indexOf(ui.p.eq_resolution)]
  const lengthen = groups[rows.indexOf(longer)]
  // How the bands run in one column, and that and what playing and a
  // render get in another beside it, so the panel leaves its pill in
  // sight.
  const paths = groups.filter((_, i) =>
    [ui.p.eq_resolution, ui.p.played, ui.p.eq_render, longer]
      .includes(rows[i]))
  const runs = groups.filter((group) => !paths.includes(group))
  if (count) runs.splice(runs.indexOf(groups[rows.indexOf(from ?? length)]) + 1, 0, count)
  const panel = h('div.kit-pop.kit-eq-panel', {
    role: 'dialog', 'aria-label': 'Phase and latency'
  }, [runs, paths].filter((column) => column.length)
    .map((column) => h('div.kit-eq-column', {}, column)))
  let close = null
  const pill = opener('.kit-eq-phase', 'Phase and latency', () => {
    if (close) return close()
    close = floated(panel, pill, {
      right: true, under: true, closed: () => { close = null }
    })
    panel.querySelector('button')?.focus()
  })
  pill.setAttribute('aria-haspopup', 'dialog')
  pill.append(icon('wave'), said, icon('chevron'))
  const standing = Array.from({ length: 24 }, (_, n) => n)
    .filter((n) => ui.p[`eq${n + 1}_stands`])
  const show = () => {
    const linear = phase.plain === EQ_LINEAR
    const played = ui.p.played?.plain === 1
    const some = Boolean(mixed && eqFrom(ui))
    if (mixed) {
      lengths.forEach((group, i) => { group.hidden = some !== (i === 1) })
      longerPill.textContent = mixed.longer
    }
    const late = some ? mixed : length
    const ms = eqLateMs(late?.text ?? '0', longer?.text, played)
    // Heard only in a render at Best, and in one played.
    const best = played || ui.p.eq_render?.plain === 0
    if (lengthen) lengthen.dataset.off = String(!linear || !best)
    const stands = standing.some((n) => {
      const band = eqRead(ui, 'eq', n)
      return ui.p[`eq${n + 1}_on`].plain === 1 && band.stands
    })
    // One that goes by what stands out hears for itself.
    const hears = hearers.some((n) => {
      const band = eqRead(ui, 'eq', n)
      return band.on && band.follows && eqCanFollow(band) && !band.stands
    })
    const ahead = hears ? parseFloat(ui.p.eq_ahead.text) || 0 : 0
    said.textContent = eqPhaseSays(phase.plain, ms, stands,
      ui.p.eq_resolution?.plain, eqFrom(ui), ahead)
    if (hearing) hearing.dataset.off = String(!hears)
    if (finely) finely.dataset.off = String(!stands)
    linearOnly.forEach((group) => { group.dataset.off = String(!linear) })
    const following = linears.filter((n) =>
      ui.p[`eq${n}_on`].plain === 1 && ui.p[`eq${n}_follows`].plain === 1)
    // One under where bands are linear from is a filter whatever it says.
    const set = following.filter((n) => ui.p[`eq${n}_linear`].plain === 1 &&
      ui.p[`eq${n}_hz`].plain >= eqFrom(ui))
    counted.textContent = eqLinearSays(set.length, following.length)
  }
  rows.forEach((handle) => handle.on(show))
  linears.forEach((n) => ['on', 'follows', 'linear', 'hz'].forEach((field) =>
    ui.p[`eq${n}_${field}`].on(show)))
  hearers.forEach((n) => ['on', 'follows', 'shape'].forEach((field) =>
    eqSetting(ui, 'eq', n, field).on(show)))
  standing.forEach((n) => ['on', 'follows', 'stands', 'shape', 'straight',
    'flat', 'slope', 'steep', 'curve', 'gentle', 'unit',
    'further'].forEach((field) =>
    eqSetting(ui, 'eq', n, field)?.on(show)))
  show()
  return tipped(pill, (help) => ({
    title: 'Phase and latency',
    text: help ? phase.row.about : ''
  }))
}

// How much there is of every band, on a handle just past the picture's right
// edge and as tall as it: up for more of what is drawn, and under nought the
// other way up. It goes by quarters, or freely with Shift, and always freely
// where the magnet at its foot is off. The number over it is typed over, and
// while it is moved it is beside the handle too.
const SCALE_BY = 25
const eqScaler = (ui) => {
  const scale = ui.p.eq_scale
  if (!scale) return null
  const { lo, hi } = scale.row
  const steps = hi - lo
  const snaps = () => prefs.snap === PREFS.snap[0]
  const handle = Object.create(scale, {
    row: {
      get: () => ({ ...scale.row, steps, coarse: snaps() ? SCALE_BY : 0 })
    }
  })
  const [said, near] = [h('output.kit-eq-scale-said'), h('i.kit-eq-scale-near')]
  const track = h('div.kit-eq-scale-track', {
    tabindex: 0,
    role: 'slider',
    'aria-orientation': 'vertical',
    'aria-label': scale.row.title,
    'aria-valuemin': lo,
    'aria-valuemax': hi
  }, h('i.kit-eq-scale-line'),
  Array.from({ length: steps / SCALE_BY + 1 }, (_, i) => h('i.kit-eq-scale-tick', {
    style: `--at: ${i * SCALE_BY / steps}`,
    'data-main': String([0, 100].includes(lo + i * SCALE_BY))
  })), h('i.kit-eq-scale-fill'), h('i.kit-eq-scale-grip', {}, near))
  const type = typeOver(said, handle, () => show())
  said.addEventListener('dblclick', type)
  const magnet = tipped(h('button.kit-eq-scale-snap', {
    type: 'button',
    'aria-label': 'Snap',
    onclick: () => setPref('snap', PREFS.snap[snaps() ? 1 : 0])
  }, icon('magnet')), () => ({
    title: snaps() ? 'Snaps to quarters' : 'Moves freely',
    text: snaps()
      ? 'Shift for between them. Press to move freely.'
      : 'Press to snap to quarters.'
  }))
  const el = shell(handle, 'eq-scale', { ui, type }, said, track, magnet)
  const show = () => {
    const text = `${Math.round(scale.plain)}%`
    el.style.setProperty('--at', scale.value)
    el.style.setProperty('--rest', scale.row.default)
    el.dataset.moved = String(Math.abs(scale.value - scale.row.default) > 1e-6)
    if (!said.dataset.editing) said.textContent = text
    near.textContent = text
    track.setAttribute('aria-valuenow', Math.round(scale.plain))
    track.setAttribute('aria-valuetext', scale.text)
  }
  const showSnap = () => {
    el.dataset.snaps = String(snaps())
    magnet.setAttribute('aria-pressed', String(snaps()))
  }
  scale.on(show)
  window.addEventListener('kit-prefs', showSnap)
  show()
  showSnap()
  adjustable(track, handle, el, ui, { upright: true, type })
  // It is over the picture's own element, which would take a press on it
  // for one on a band.
  ;['pointerdown', 'pointermove', 'dblclick', 'contextmenu', 'wheel']
    .forEach((name) =>
      el.addEventListener(name, (event) => event.stopPropagation()))
  return el
}

// What is done to all that goes out, where a plugin has the settings: one
// button, lit while any is not as it starts, and a small panel. None of it
// is what is moved from band to band, so it is a press away and says so when
// it does something.
const eqWhole = (ui) => {
  const [pan, polarity] = ['pan', 'polarity'].map((key) => ui.p[key])
  const rows = [pan, polarity].filter(Boolean)
  if (!rows.length) return null
  const panel = h('div.kit-pop.kit-eq-whole', {
    role: 'dialog', 'aria-label': 'All of it'
  }, [pan && value(pan, { ui, bipolar: true }),
    polarity && flag(polarity, { ui })].filter(Boolean))
  let close = null
  const button = roundButton('dial', 'All of it', () => {
    if (close) return close()
    close = floated(panel, button, {
      under: true, closed: () => { close = null }
    })
  }, 'Pans or inverts what goes out')
  button.classList.add('kit-eq-all')
  button.setAttribute('aria-haspopup', 'dialog')
  button.setAttribute('aria-expanded', 'false')
  const show = () => {
    button.dataset.lit = String(rows.some(({ value, row }) =>
      Math.abs(value - row.default) > 1e-6))
  }
  rows.forEach((handle) => handle.on(show))
  show()
  return button
}

// Two equalisers either side of what a plugin does (`kit::EqSet`'s
// `Before` and `After`, keys `pre` and `post`): one for what goes in
// and one for what comes out. `opts.around` is what they stand either
// side of, as it is said ("the room"), and `opts.own` the parts of
// the plugin's own page that give way while one is open. `opts.rests`,
// 'pre' or 'post', is for a page that draws the sound there itself
// (`signal.around`): it has it while neither is open. Returns
// `bar`, the row on the glass they open from, with the Auto gain of the
// open one where the plugin has it (`kit::auto_gain_of`); `pictures`, `rows`,
// `values` and `foots`, each equaliser's parts for the page to place;
// `done`, the button that puts an open one away; and `open()`, which
// one is open now, or null.
const SIDE_LINES = {
  pre: 'M2 16C8 16 9 8 14 8H26',
  post: 'M2 15C6 15 6 8 11 8S15 11 19 11S22 14 26 14'
}
export const eitherSide = (ui, opts = {}) => {
  const around = opts.around ?? 'it'
  const said = {
    pre: [`Before ${around}`, `what goes into ${around}`],
    post: [`After ${around}`, `what comes out of ${around}`]
  }
  let open = null
  const eqs = ['pre', 'post'].map((set) => {
    const [name, what] = said[set]
    const eq = equaliser(ui, {
      set,
      key: opts.key,
      grow: true,
      label: `The equaliser ${name.toLowerCase()}: ${what}. The sound ` +
        'coming out of it as columns, a dash where each stood going in, ' +
        'the curve over them, and a dot for each band. Drag a dot to move ' +
        'its band, double-click the glass to add one there'
    })
    const button = h('button.kit-option.kit-eq-side', {
      type: 'button', onclick: () => show(open === set ? null : set)
    }, svg('0 0 28 20', h('path', { d: SIDE_LINES[set] })), name)
    helped(button, name, `An equaliser on ${what}. Press again to put it away.`)
    return {
      set,
      what,
      eq,
      button,
      parts: [eq.picture, eq.row, eq.values, eq.foot, eq.gain].filter(Boolean)
    }
  })
  const done = h('button.kit-option.kit-eq-done', {
    type: 'button', onclick: () => show(null)
  }, 'Done')
  const note = h('span.kit-eq-bar-note')
  // What goes either side of an equaliser is worked out only while it
  // is open, so the host side is told which is. It may not be there to
  // hear yet, so it is told again if the sound comes without it.
  const heard = () => open ?? opts.rests ?? null
  let asked = 0
  const ask = () => {
    asked = window.performance.now()
    post({ type: 'around', set: heard() })
  }
  ui.store.on((state, prev) => {
    if (!heard() || !state.signal || state.signal === prev.signal) return
    if (state.signal.around?.[heard()]) return
    if (window.performance.now() - asked > 1000) ask()
  })
  const show = (set) => {
    open = set
    ask()
    // What a builder gave back as several elements gives way whole.
    ;(opts.own ?? []).flat(Infinity).forEach((el) => {
      el.hidden = Boolean(set)
    })
    done.hidden = !set
    eqs.forEach((one) => {
      // Whichever is shown next starts with the sheet as it was.
      one.eq.shrink()
      // An equaliser put away is no longer listened to.
      if (one.set !== set && one.eq.hearing() >= 0) one.eq.hear(-1)
      one.parts.forEach((el) => { el.hidden = one.set !== set })
      one.button.setAttribute('aria-pressed', String(one.set === set))
    })
    note.textContent = eqs.find((one) => one.set === set)?.what ??
      `${said.pre[1]}, and ${said.post[1].replace(around, 'it')}`
  }
  show(null)
  return {
    bar: h('div.kit-eq-bar', {},
      h('span.kit-eq-bar-title', {}, 'Equaliser'),
      eqs.map((one) => one.button), note,
      eqs.map((one) => one.eq.gain)),
    pictures: eqs.map((one) => one.eq.picture),
    rows: eqs.map((one) => one.eq.row),
    values: eqs.map((one) => one.eq.values),
    foots: eqs.map((one) => one.eq.foot),
    done,
    open: () => open
  }
}
