// A chain as the page holds it, in the form a project keeps it in, and
// every way of changing it: each gives back a new one and leaves the
// old as it was, so that undo is only a matter of keeping both. No
// page in here.
//
// A place is where in the chain something goes: `{ at }` for the main
// road, `{ split, lane, at }` for a lane of the split with that key.

export const MOST = 64
export const MOST_SPLITS = 4
export const MOST_LANES = 8
export const HANDS = 16

export const EMPTY = { form: 1, steps: [], hands: [], solo: null, last: 0 }

// A number that has been given stays given: a chain that an undo goes
// back to is told of those since, so that none is given again.
export const since = (to, chain) =>
  chain.last > to.last ? { ...to, last: chain.last } : to

const round = (x) => typeof x === 'number' ? Math.round(x * 1000) / 1000 : x
const FRESH = {
  on: true,
  match: true,
  trim: 0,
  hears: 0,
  alone: false,
  notes: true,
  gives: null,
  outs: null,
  mix: { bands: 1, at: [1000], much: [1] }
}
// How output `at` of a step is heard. One nothing is said of is as it
// comes.
export const outOf = (step, at) =>
  ({ level: 0, on: true, lane: 0, ...step.outs?.[at] })

// The outputs of a step with `more` said of the one at `at`.
export const outsWith = (step, at, more) =>
  Array.from({ length: Math.max(at + 1, step.outs?.length ?? 0) }, (_, i) =>
    i === at ? { ...outOf(step, i), ...more } : outOf(step, i))

// Those at the end that are as they come are as good as not there.
const heardOf = (outs) => {
  if (!outs) return null
  const said = outs.map((_, i) => outOf({ outs }, i))
    .map(({ level, on, lane }) => [level, on, lane])
  const last = said.findLastIndex(([level, on, lane]) =>
    level !== 0 || !on || lane !== 0)
  return said.slice(0, last + 1)
}

// A chain in words that are the same for two that sound the same, but
// for what is set inside each plugin: what a step does not say is as a
// new one has it, and of a mix only the bands there are count, and how they
// are told apart only where there is more than one.
export const wordsOf = ({ steps, hands }) => {
  const mix = ({ bands, at, much, now }) =>
    [bands, at.slice(0, bands - 1), much.slice(0, bands === 1 ? 1 : bands + 1),
      bands > 1 && now === true]
  const one = (step) => {
    const { on, match, trim, hears, alone, notes, gives, outs, ...rest } =
      { ...FRESH, ...step }
    return [step.key, step.clap ?? step.vst3 ?? nameOf(step), on, match, trim,
      hears, alone, notes, gives, heardOf(outs), mix(rest.mix)]
  }
  const item = (it) => isSplit(it)
    ? [it.key, it.split, it.at, it.lanes.map((lane) => lane.steps.map(one))]
    : one(it)
  const grip = ({ hand, step, id, from, to }) => [hand, step, id, from, to]
  return JSON.stringify([steps.map(item), hands.map(grip)],
    (_, x) => round(x))
}

export const isSplit = (item) => item.kind === 'split'

export const splitsOf = (chain) => chain.steps.filter(isSplit)

// Every step, those of lanes one lane after another.
export const stepsOf = (chain) => chain.steps.flatMap((item) => isSplit(item)
  ? item.lanes.flatMap(({ steps }) => steps)
  : [item])

export const itemOf = (chain, key) =>
  [...stepsOf(chain), ...splitsOf(chain)].find((item) => item.key === key)

export const nameOf = (step) => step.plugin || step.name || step.file

// The main road or a lane, by `split` and `lane` of a place.
const roadOf = (chain, { split, lane }) => split
  ? splitsOf(chain).find(({ key }) => key === split)?.lanes[lane]?.steps ?? []
  : chain.steps

const withRoad = (chain, { split, lane }, steps) => split
  ? {
      ...chain,
      steps: chain.steps.map((item) => item.key === split
        ? {
            ...item,
            lanes: item.lanes.map((one, i) => i === lane ? { steps } : one)
          }
        : item)
    }
  : { ...chain, steps }

export const placeOf = (chain, key) => {
  const on = (road, more) => {
    const at = road.findIndex((item) => item.key === key)
    return at < 0 ? [] : [{ ...more, at }]
  }
  return [
    ...on(chain.steps, {}),
    ...splitsOf(chain).flatMap((split) => split.lanes.flatMap((lane, i) =>
      on(lane.steps, { split: split.key, lane: i })))
  ][0] ?? null
}

// What stands for a step that has gone is let go with it.
const tidy = (chain) => {
  const keys = stepsOf(chain).map(({ key }) => key)
  return {
    ...chain,
    solo: keys.includes(chain.solo) ? chain.solo : null,
    hands: chain.hands.filter(({ step }) => keys.includes(step))
  }
}

const without = (chain, key) => {
  const place = placeOf(chain, key)
  return place
    ? withRoad(chain, place, roadOf(chain, place).filter((_, i) =>
      i !== place.at))
    : chain
}

export const taken = (chain, key) => tidy(without(chain, key))

const put = (chain, place, item) => {
  const road = roadOf(chain, place)
  return withRoad(chain, place,
    [...road.slice(0, place.at), item, ...road.slice(place.at)])
}

// `item` new to the chain at `place`, with the next number: a number is
// for good, and one that has gone is never given again.
export const added = (chain, place, item) => {
  const key = chain.last + 1
  return put({ ...chain, last: key }, place, { ...item, key })
}

// `more`, a chain numbered past this one, put at the end of it as far
// as there is room, and the names of those there is none for. Nothing
// after the first of them goes in either: the rest would follow what
// they never followed.
export const followed = (chain, more) => {
  const fits = (items) => {
    const all = { steps: [...chain.steps, ...items] }
    return stepsOf(all).length <= MOST && splitsOf(all).length <= MOST_SPLITS
  }
  const upTo = more.steps.findIndex((_, i) => !fits(more.steps.slice(0, i + 1)))
  const room = upTo < 0 ? more.steps.length : upTo
  return {
    chain: {
      ...chain,
      steps: [...chain.steps, ...more.steps.slice(0, room)],
      last: Math.max(chain.last, more.last)
    },
    over: stepsOf({ steps: more.steps.slice(room) }).map(nameOf)
  }
}

// ---- a channel of another song

// Every word of `typed` anywhere in what is said of a channel.
export const channelsOf = (all, typed) => {
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean)
  return all.filter(({ song, channel, plugins }) => {
    const said = [song, channel, ...plugins].join(' ').toLowerCase()
    return words.every((word) => said.includes(word))
  })
}

// What was on it, and whether that is how it went: an order nobody
// knows is said to be none.
export const onChannel = ({ plugins, ordered }) =>
  plugins.length < 2 || ordered
    ? plugins.join(', then ')
    : `${plugins.join(', ')}. The order is not known`

// What came of bringing one: how many went in, what did not and why,
// and what the order goes by.
export const broughtSaid = ({ channel, song, count, not, over, ordered }) => [
  `${count} put in from ${channel}, ${song}`,
  ...not.map(({ name, why }) =>
    `${name} left out: ${why.charAt(0).toLowerCase()}${why.slice(1)}`),
  over.length ? `No room for ${over.join(', ')}` : null,
  count < 2
    ? null
    : ordered
      ? 'In the order they were added there'
      : 'Their order there is not known'
].filter(Boolean).join('. ')

// `key` moved to `place`, which is where it is in the chain as it now
// stands. A split does not go into a lane.
export const moved = (chain, key, place) => {
  const from = placeOf(chain, key)
  const item = itemOf(chain, key)
  if (!from || (isSplit(item) && place.split)) return chain
  const same = from.split === place.split && from.lane === place.lane
  const at = same && place.at > from.at ? place.at - 1 : place.at
  return same && at === from.at
    ? chain
    : put(without(chain, key), { ...place, at }, item)
}

// One further along the road or back, into and out of nothing.
export const nudged = (chain, key, by) => {
  const place = placeOf(chain, key)
  if (!place) return chain
  const to = place.at + by
  return to < 0 || to >= roadOf(chain, place).length
    ? chain
    : moved(chain, key, { ...place, at: by > 0 ? to + 1 : to })
}

export const changed = (chain, key, to) => ({
  ...chain,
  steps: chain.steps.map((item) => item.key === key
    ? { ...item, ...to }
    : isSplit(item)
      ? {
          ...item,
          lanes: item.lanes.map(({ steps }) => ({
            steps: steps.map((step) => step.key === key
              ? { ...step, ...to }
              : step)
          }))
        }
      : item)
})

// ---- splits

export const PARTED = [
  ['alike', 'Side by side',
    ['One', 'Two', 'Three', 'Four', 'Five', 'Six', 'Seven', 'Eight']],
  ['pitch', 'By pitch', []],
  ['sides', 'Middle and sides', ['Middle', 'Sides']],
  ['hits', 'Hits and the rest', ['Hits', 'What follows']],
  ['outputs', 'By output', ['The rest', 'Lane 2', 'Lane 3', 'Lane 4', 'Lane 5',
    'Lane 6', 'Lane 7', 'Lane 8']]
]
// Those that go as many ways as anyone likes.
export const WIDE = ['alike', 'pitch', 'outputs']
const kindOf = (how) => PARTED.find(([kind]) => kind === how) ?? PARTED[0]

export const splitName = ({ split }) => kindOf(split)[1]

// What the lanes of a split by pitch are called, and where they end
// until they are moved, for two of them and up.
const PITCHES = [
  ['Lows', 'Highs'],
  ['Lows', 'Mids', 'Highs'],
  ['Lows', 'Low mids', 'High mids', 'Highs'],
  ['Lows', 'Low mids', 'Mids', 'High mids', 'Highs'],
  ['Deep lows', 'Lows', 'Low mids', 'High mids', 'Highs', 'Top'],
  ['Deep lows', 'Lows', 'Low mids', 'Mids', 'High mids', 'Highs', 'Top'],
  ['Deep lows', 'Lows', 'Low mids', 'Mids', 'High mids', 'Low highs', 'Highs',
    'Top']
]
const BORDERS = [
  [1000],
  [250, 2500],
  [150, 800, 4000],
  [120, 500, 2000, 6000],
  [80, 250, 800, 2500, 8000],
  [60, 150, 400, 1200, 3500, 9000],
  [60, 120, 300, 700, 1800, 4500, 10000]
]

export const laneName = ({ split, lanes }, lane) => split === 'pitch'
  ? PITCHES[lanes.length - 2][lane]
  : kindOf(split)[2][lane]

// `lanes` made `count` long: what was in those that go is put at the
// end of the last that stays.
const lanesOf = (lanes, count) => {
  const over = lanes.slice(count).flatMap(({ steps }) => steps)
  return Array.from({ length: count }, (_, i) => ({
    steps: [...(lanes[i]?.steps ?? []), ...(i === count - 1 ? over : [])]
  }))
}

// How a split parts the sound, and into how many.
export const parted = (chain, key, how, count = 2) => {
  const split = itemOf(chain, key)
  const lanes = WIDE.includes(how)
    ? Math.max(2, Math.min(MOST_LANES, count))
    : 2
  return changed(chain, key, {
    split: how,
    at: how === 'pitch' ? BORDERS[lanes - 2] : [],
    lanes: lanesOf(split.lanes, lanes)
  })
}

// `key` given a road of its own beside an empty one. Only what is on
// the main road can be.
export const besides = (chain, key, how = 'alike') => {
  const place = placeOf(chain, key)
  if (!place || place.split || splitsOf(chain).length >= MOST_SPLITS) {
    return chain
  }
  const step = itemOf(chain, key)
  return added(without(chain, key), place, {
    kind: 'split', split: how, at: BORDERS[0], lanes: lanesOf([{ steps: [step] }], 2)
  })
}

// ---- a split by output

const isByOutput = (item) => isSplit(item) && item.split === 'outputs'

// Those that can play into the lanes of the split `key`: every step
// since the last one by output.
export const sendersOf = (chain, key) => {
  const at = chain.steps.findIndex((item) => item.key === key)
  const from = chain.steps.slice(0, Math.max(0, at)).findLastIndex(isByOutput)
  return stepsOf({ steps: chain.steps.slice(from + 1, Math.max(0, at)) })
}

// The split by output that a step plays into, if there is one.
export const splitAfter = (chain, key) => chain.steps.find((item) =>
  isByOutput(item) && sendersOf(chain, item.key).some((one) => one.key === key))

// What plays into a lane of the split `key`, as `names` has the outputs
// of each step by its number. The first lane is all the rest.
export const intoLane = (chain, key, lane, names) =>
  sendersOf(chain, key).flatMap((step) => (names[step.key] ?? [])
    .filter((_, at) => step.outs && outOf(step, at).lane === lane))

// The name of a lane of any split.
export const laneSaid = (chain, split, lane, names) => {
  if (!isByOutput(split) || !lane) return laneName(split, lane)
  const all = intoLane(chain, split.key, lane, names)
  return all.length < 3
    ? all.join(' and ') || laneName(split, lane)
    : `${all[0]} and ${all.length - 1} more`
}

// Every output of `step`, named `names`, in a lane of its own as far as
// there are `lanes`: its first, and those past the last, are the rest.
const spread = (step, names, lanes) => names.map((_, at) =>
  ({ ...outOf(step, at), lane: at < lanes ? at : 0 }))

// The same parted by output where nobody has said yet which goes where:
// each of those of the nearest that has several goes down its own.
export const byOutput = (chain, key, names, count) => {
  const all = sendersOf(chain, key)
  const step = all.findLast((one) => names[one.key])
  const wanted = count ?? names[step?.key]?.length ?? 2
  const next = parted(chain, key, 'outputs', wanted)
  const isSaid = all.some(({ outs }) => outs?.some(({ lane }) => lane))
  const { lanes } = itemOf(next, key)
  return !step || isSaid
    ? next
    : changed(next, step.key,
      { outs: spread(step, names[step.key], lanes.length) })
}

// A split by output straight after `key`, which is on the main road.
export const outsApart = (chain, key, names) => {
  const place = placeOf(chain, key)
  if (!place || place.split || splitsOf(chain).length >= MOST_SPLITS) {
    return chain
  }
  const next = added(chain, { at: place.at + 1 },
    { kind: 'split', split: 'outputs', at: [], lanes: lanesOf([], 2) })
  return byOutput(next, next.last, names)
}

// The lanes of a split laid end to end where it was. What played into
// them is with the rest again, and into no other split's.
export const joined = (chain, key) => {
  const was = isByOutput(itemOf(chain, key) ?? {}) ? sendersOf(chain, key) : []
  const whole = was.filter(({ outs }) => outs?.some(({ lane }) => lane))
    .reduce((now, { key, outs }) => changed(now, key,
      { outs: outs.map(({ lane, ...rest }) => rest) }), chain)
  return {
    ...whole,
    steps: whole.steps.flatMap((item) => item.key === key && isSplit(item)
      ? item.lanes.flatMap(({ steps }) => steps)
      : [item])
  }
}

// ---- hands

// What the settings page of a step calls a setting stays there: a grip
// is only which, and from where to where.
export const gripped = (chain, grip) => {
  const same = (one) => one.hand === grip.hand && one.step === grip.step &&
    one.id === grip.id
  return chain.hands.some(same)
    ? chain
    : { ...chain, hands: [...chain.hands, grip] }
}

export const letGo = (chain, at) =>
  ({ ...chain, hands: chain.hands.filter((_, i) => i !== at) })

// Which steps come before `key`, for a sidechain to hear: those on the
// same road, and on the main road before the split it is in.
export const before = (chain, key) => {
  const place = placeOf(chain, key)
  if (!place) return []
  const main = place.split
    ? chain.steps.findIndex((item) => item.key === place.split)
    : place.at
  const upTo = chain.steps.slice(0, main)
  const own = place.split ? roadOf(chain, place).slice(0, place.at) : []
  return [...stepsOf({ steps: upTo }), ...own]
}
