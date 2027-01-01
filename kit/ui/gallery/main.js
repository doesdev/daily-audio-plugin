// The kit's gallery: every control the kit has, on pages no plugin
// ships, over a made-up plugin. It is what the kit's own tests drive
// and what `npm run gallery` takes its pictures of. `?page=` picks one.

import {
  mount, glass, header, stage, readouts, meter, picture, sheet, values,
  value, choice, foot, groups, fader, faders, linked, mirrored, opposed,
  slider, play, record, clock, openTask, openTasks, taskHeader, starts, drawer, picker,
  ownRow, ownRows, ownOptions, ownValue, ownList, ownFind,
  span, pairs, pad, notice, menu, toggle, column, listen, flag, levelled,
  follows, stands, equaliser, eitherSide, attach, sweep, bar, presets, tools,
  helped
} from './kit/kit.js'
import {
  dbOf, footWords, levelLane, limitPicture, takenHang, wordsAt
} from './kit/limit.js'
import { soundOf, soundOr, soundPick } from './kit/sound.js'

const page = new URLSearchParams(window.location.search).get('page') ?? 'main'

// One of a plugin's own that brings a sound with it.
const GLASSY = {
  name: 'Of glass', values: { drive: 6 }, holds: 'Glass', brings: 'glass'
}

// Enough of them to be worth narrowing, tagged as a plugin tags its own.
const TAGGED = ['Bass', 'Drums', 'Voice'].flatMap((tag, i) =>
  ['Gentle', 'Strong', 'Wide'].map((how, k) => ({
    name: `${how} on the ${tag.toLowerCase()}`,
    values: { drive: 4 * i + k },
    tags: [tag, how]
  })))
const PRESETS = [
  { name: 'Warm tape', values: { drive: 18, tone: 3200, mix: 80 } },
  { name: 'Broken radio', values: { drive: 34, tone: 1800, shape: 'Fold' } },
  { name: 'Glue', values: { drive: 6, mix: 40, output: 0 } },
  { name: 'From the future', newer: true, values: { drive: 20, sparkle: 3, air: 1 } }
]

// A flat line with a bump where Cutoff is: enough to show the glass
// answering a touch.
const curve = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const at = ui.p.cutoff.value
  const lift = ui.p.resonance.value
  ctx.lineWidth = 2
  ctx.strokeStyle = pen.touched ? pen.accent : pen.ink
  ctx.beginPath()
  Array.from({ length: 121 }, (_, i) => i / 120).forEach((t, i) => {
    const bump = Math.exp(-Math.pow((t - at) * 9, 2)) * lift
    const fall = t > at ? Math.pow((t - at) / (1 - at + 0.01), 1.5) : 0
    const y = height * (0.45 - bump * 0.35 + fall * 0.5)
    if (i) ctx.lineTo(t * width, y)
    else ctx.moveTo(t * width, y)
  })
  ctx.stroke()
}

// A ceiling at -6 dB: what comes to it, what goes on, and what is taken.
const HELD_DB = -6
// With `loud` there is a lane under it for how loud that is.
const limited = (ui, loud = false) => {
  const took = (at) => at(ui.m.input) > 0 && at(ui.m.level) > 0
    ? dbOf(at(ui.m.input)) - dbOf(at(ui.m.level))
    : 0
  const draw = (pen) => {
    const { width, height } = pen
    const came = pen.past(ui.m.input)
    const went = pen.past(ui.m.level)
    const playing = came.some((level) => level > 0)
    const lane = loud && pen.loud ? 40 : 0
    const base = height - 88 - lane
    const line = base + 12
    pen.ctx.textBaseline = 'alphabetic'
    wordsAt(pen, 'Ceiling', 0, 12, { weight: 500, color: pen.ink })
    wordsAt(pen, `${HELD_DB.toFixed(1)} dB`, width, 12, { right: true })
    levelLane(pen, { left: 0, right: width, top: 20, bottom: base }, {
      name: 'Ceiling',
      came: playing ? came : [],
      went: playing ? went : [],
      took: pen.past(took),
      mark: HELD_DB
    })
    const after = wordsAt(pen, 'Taken', 0, line + 12,
      { weight: 500, color: pen.ink })
    if (playing) pen.mostAt(after + 10, line + 12)
    takenHang(pen, {
      left: 0, right: width, top: line + 18, bottom: line + 58
    }, playing ? pen.past((at) => 1 - took(at) / 60, { least: true }) : [], {
      name: 'Taken', came, went
    })
    if (lane) {
      wordsAt(pen, 'Loudness', 0, line + 58 + 16,
        { weight: 500, color: pen.ink })
    }
    footWords(pen, playing
      ? 'Dim: as it comes in. Solid: as it goes on. Dashed: the ceiling.'
      : 'Play something: what the ceiling takes is drawn here.')
  }
  return limitPicture(ui, draw, {
    label: 'What comes to the ceiling and what goes on. Drag for Drive',
    loud,
    taken: took,
    drag: { y: ui.p.drive }
  })
}

const pick = (ui, keys) => keys.split(' ').map((key) => ui.p[key])

const bothSides = (more = {}) => (ui) => {
  const own = picture(ui, curve(ui))
  const numbers = values(value(ui.p.drive, { ui }), value(ui.p.tone, { ui }))
  const eqs = eitherSide(ui, {
    around: 'the room', own: [own, numbers], ...more
  })
  return [
    glass(
      header(ui, { note: 'An equaliser either side' }),
      eqs.bar,
      stage(own, eqs.pictures)),
    sheet(eqs.rows, numbers, eqs.values, foot(ui, eqs.foots, eqs.done))
  ]
}

const PAGES = {
  sides: bothSides(),
  // Its own picture is of the sound after the room.
  'sides-heard': bothSides({ rests: 'post' }),
  eq: (ui) => {
    const eq = equaliser(ui, { key: true, grow: true })
    return [
      glass(
        header(ui, { note: 'The kit\'s equaliser', extra: eq.phase }),
        stage(eq.picture)),
      sheet(eq.row, eq.values, foot(ui, eq.foot))
    ]
  },
  // The same with the gain worked out from its bands and how much of theirs
  // there is, in a foot that no sidechain takes room in.
  gained: (ui) => {
    const eq = equaliser(ui, { grow: true })
    return [
      glass(
        header(ui, { note: 'With Auto gain', extra: eq.phase }),
        stage(eq.picture)),
      sheet(eq.row, eq.values, foot(ui, eq.once, eq.whole, eq.sound, eq.gain, eq.foot))
    ]
  },
  main: (ui) => [
    glass(
      header(ui, { note: 'Every control, for looking at' }),
      stage(
        readouts(meter(ui.m.input, { title: 'In' }), meter(ui.m.level)),
        picture(ui, curve(ui)))),
    sheet(
      values(
        value(ui.p.drive, { ui }),
        value(ui.p.tone, { ui }),
        value(ui.p.mix, { ui }),
        value(ui.p.output, { ui, bipolar: true })),
      foot(ui, choice(ui.p.shape, { ui })))
  ],
  sound: (ui) => {
    window.sound = soundOf(ui, {
      takes: () => ui.p.shape.plain ? [] : [[ui.p.shape, 1]]
    })
    return [
      glass(header(ui), stage(picture(ui, curve(ui)))),
      sheet(
        values(value(ui.p.drive, { ui }), value(ui.p.tone, { ui })),
        foot(ui, choice(ui.p.shape, { ui }), soundPick(ui, window.sound)))
    ]
  },
  // A switch that puts the sound in place of what a list has.
  struck: (ui) => {
    const sound = soundOf(ui)
    return [
      glass(header(ui), stage(picture(ui, curve(ui)))),
      sheet(foot(ui, ...soundOr(ui, sound, ui.p.shape, ui.p.freeze),
        soundPick(ui, sound)))
    ]
  },
  limit: (ui) => [
    glass(
      header(ui, { note: 'A limiter\'s picture' }),
      stage(
        readouts(meter(ui.m.input, { title: 'In' }), meter(ui.m.level)),
        limited(ui))),
    sheet(
      values(value(ui.p.drive, { ui }), value(ui.p.output, { ui })),
      foot(ui))
  ],
  'limit-loud': (ui) => [
    glass(
      header(ui, { note: 'A limiter\'s picture' }),
      stage(
        readouts(meter(ui.m.input, { title: 'In' }), meter(ui.m.level)),
        limited(ui, true))),
    sheet(
      values(value(ui.p.drive, { ui }), value(ui.p.output, { ui })),
      foot(ui))
  ],
  levels: (ui) => [
    glass(
      header(ui, { note: 'Input and output in one knob' }),
      stage(
        column(
          listen(ui.p.listen, { ui }),
          levelled(ui,
            meter(ui.m.input, { title: 'In' }),
            meter(ui.m.level, { title: 'Out' }))),
        picture(ui, curve(ui)))),
    sheet(
      values(
        value(ui.p.drive, { ui }),
        value(ui.p.tone, { ui }),
        value(ui.p.mix, { ui })),
      foot(ui, choice(ui.p.shape, { ui })))
  ],
  groups: (ui) => [
    glass(header(ui), stage(picture(ui, curve(ui)))),
    sheet(
      groups(ui, [
        { name: 'Shape', handles: pick(ui, 'drive tone mix output') },
        { name: 'Filter', handles: pick(ui, 'cutoff resonance low high') },
        { name: 'Stereo', handles: pick(ui, 'mid side left right') }
      ], {
        start: 1,
        shown: (name) => { document.body.dataset.shown = name }
      }),
      foot(ui))
  ],
  // A tab whose settings come and go: those over nought, highest first.
  some: (ui) => {
    const all = pick(ui, 'drive tone mix output cutoff resonance low high')
    return [
      glass(header(ui), stage(picture(ui, curve(ui)))),
      sheet(
        groups(ui, [
          { name: 'Some', handles: all },
          { name: 'Stereo', handles: pick(ui, 'mid side') }
        ], {
          on: all,
          uses: (handles) => handles.filter(({ value }) => value > 0)
            .sort((a, b) => b.value - a.value)
        }),
        foot(ui))
    ]
  },
  pairs: (ui) => [
    glass(
      header(ui),
      stage(
        pad(ui.p.cutoff, ui.p.resonance, { ui }),
        notice({
          tone: 'Sound passes unchanged',
          title: 'This preset was made by a newer version',
          text: 'Two of its settings are not known here.',
          actions: [
            { name: 'Load what fits', main: true, run: () => {} },
            { name: 'Cancel', run: () => {} }
          ]
        }),
        faders(
          fader(ui.p.feed, { ui }),
          fader(ui.p.output, { ui, meter: ui.m.level, title: 'Out' })))),
    sheet(
      pairs(
        linked(ui.p.left, ui.p.right, { ui }),
        opposed(ui.p.mid, ui.p.side, { ui }),
        span(ui.p.low, ui.p.high, { ui })),
      foot(ui))
  ],
  lists: (ui) => [
    glass(header(ui), stage(picture(ui, curve(ui)))),
    sheet(
      values(menu(ui.p.mode, { ui }), value(ui.p.drive, { ui }),
        slider(ui.p.cutoff, { ui, title: 'Filter', from: 'Closed', to: 'Open' })),
      foot(ui, toggle(ui.p.freeze, { ui })))
  ],
  // A product with a clock: the host's tempo or one of its own, where
  // the song is, and words that are fewer where there is less room.
  song: (ui) => {
    const player = { at: null }
    window.player = player
    const going = { part: 'Whole song' }
    player.clock = clock(ui, {
      tempo: ui.p.drive, follow: ui.p.freeze, own: () => player.at
    })
    return [
      glass(header(ui, {
        extra: [
          play({ song: ui.song }), record({ song: ui.song }), player.clock,
          picker('Part', {
            said: () => going.part,
            short: () => going.part.split(' ')[0],
            items: () => ['Whole song', 'Verse one', 'Chorus two'].map((name) => [
              name, name === going.part, () => { going.part = name }
            ])
          })
        ]
      }), stage(picture(ui, curve(ui)))),
      sheet(values(value(ui.p.tone, { ui }), value(ui.p.mix, { ui })), foot(ui))
    ]
  },
  // A list of thousands of a product's own things, with all that can be
  // done to one. What was asked of the product is kept for the tests.
  loops: (ui) => {
    const kept = {}
    const loops = { chosen: 'Loop 1', heard: [], out: [], tags: {} }
    window.loops = loops
    let names = Array.from({ length: 5000 }, (_, i) => `Loop ${i + 1}`)
    names.forEach((name, i) => {
      loops.tags[name] = [
        (i + 1) % 2 ? 'Bass' : 'Drums', (i + 1) % 3 ? 'Quick' : 'Slow'
      ]
    })
    const drop = (gone) => {
      names = names.filter((name) => !gone.includes(name))
    }
    const list = (again) => ownList(names.map((name) => [
      name, loops.tags[name].join(', '), name === loops.chosen, () => {
        loops.chosen = name
        again()
      }, '0:08', [['Delete', () => { drop([name]); again() }, 'Delete']]
    ]), {
      label: 'Loops',
      kept,
      hear: (name) => loops.heard.push(name),
      quiet: () => loops.heard.push('quiet'),
      rename: (name, to) => {
        if (names.includes(to)) return false
        names = names.map((one) => one === name ? to : one)
        loops.tags[to] = loops.tags[name]
        if (loops.chosen === name) loops.chosen = to
        again()
      },
      tags: (name) => loops.tags[name],
      tag: (name, tags) => {
        loops.tags[name] = tags
        again()
      },
      several: [['Delete', (gone) => { drop(gone); again() }, 'Delete']],
      out: (name) => loops.out.push(name)
    })
    return [
      glass(header(ui), stage(picture(ui, curve(ui)))),
      sheet(values(value(ui.p.drive, { ui }), value(ui.p.mix, { ui })),
        foot(ui, starts('Loops', drawer(ui, 'Loops', [
          { name: 'Loops', own: (again) => [list(again)] }
        ]), 'The loops you have, to hear and to choose from.')))
    ]
  },
  // A product of its own: its wordmark and who made it, and a
  // transport, where a daily plugin has the mark and its name.
  product: (ui) => {
    const going = {
      play: false,
      record: false,
      part: 'Voice',
      grid: '1/16',
      take: 'Take 3',
      find: '',
      snap: 'On',
      takes: [
        ['Take 3', 'Voice, 8 bars', '0:16'],
        ['Take 2', 'Voice, 4 bars', '0:08'],
        ['Take 1', 'Bass, 8 bars', '0:16']
      ]
    }
    // A row of the product's own on its task's sheet, as its drawer
    // has them.
    const snap = () => ownRow('Snap',
      'Whether a note moved by hand lands on the grid',
      ...ownOptions(['Off', 'On'].map((name) => [
        name, name === going.snap, () => { going.snap = name }
      ])))
    const button = (make, key) => make({
      on: () => going[key], press: () => { going[key] = !going[key] }
    })
    return [
      glass(
        header(ui, {
          wordmark: 'songbird',
          extra: [
            picker('Part', {
              said: () => going.part,
              items: () => ['Voice', 'Bass', 'Drums'].map((name) => [
                name, name === going.part, () => { going.part = name }
              ])
            }),
            button(play, 'play'), button(record, 'record')
          ]
        }),
        stage(picture(ui, curve(ui)))),
      sheet(
        values(
          slider(ui.p.cutoff, { ui, title: 'Feel', from: 'Quick', to: 'Steady' }),
          value(ui.p.drive, { ui })),
        foot(ui, starts('More', drawer(ui, 'More', [
          { name: 'Filter', handles: pick(ui, 'cutoff resonance low high') },
          { name: 'Modes', handles: pick(ui, 'mode freeze match listen') },
          {
            name: 'Takes',
            handles: pick(ui, 'freeze'),
            own: (again) => [
              ownRow('Grid', 'Notes to the bar when a take is cleaned',
                ...ownOptions(['1/4', '1/8', '1/16'].map((grid) => [
                  grid, grid === going.grid, () => {
                    going.grid = grid
                    again()
                  }
                ]))),
              ownRow('Last take', null,
                ownValue(`Cleaned to ${going.grid}`)),
              ownFind('Find a take', {
                said: () => going.find,
                heard: (words) => {
                  going.find = words
                  again()
                }
              }),
              ownList(going.takes.filter((take) => take.join(' ')
                .toLowerCase().includes(going.find.trim().toLowerCase())
              ).map(([name, about, end]) => [
                name, about, name === going.take, () => {
                  going.take = name
                  again()
                }, end, [
                  ['Rename', () => {}, 'F2'],
                  ['Delete', () => {
                    going.takes = going.takes.filter(([it]) => it !== name)
                    again()
                  }, 'Delete']
                ]
              ]), {
                label: 'Takes',
                favourites: ui.favourites('takes'),
                empty: `No take goes by "${going.find.trim()}"`
              })
            ]
          },
          { name: 'Instrument', handles: pick(ui, 'low high') },
          { name: 'Shape', handles: pick(ui, 'drive tone mix output') },
          { name: 'Stereo', handles: pick(ui, 'mid side left right') }
        ]), 'The settings that are not on the sheet.'), starts('Edit notes', () => openTask('Notes', [
          glass(
            taskHeader('Notes', { extra: button(play, 'play') }),
            stage(picture(ui, (pen) => {
              // Counted, for the test of a picture asked to draw again.
              window.pictured = (window.pictured ?? 0) + 1
              curve(ui)(pen)
            }))),
          sheet(
            values(
              slider(ui.p.resonance, {
                ui, title: 'Glide', from: 'As played', to: 'Smooth'
              }),
              value(ui.p.tone, { ui })),
            ownRows(snap()),
            foot(ui))
        ]), 'Moves the notes by hand.'), starts('Go through it', () => openTasks([
          {
            name: 'Notes',
            parts: (head) => [
              glass(head, stage(picture(ui, curve(ui)))),
              sheet(values(value(ui.p.tone, { ui })), foot(ui))]
          },
          {
            name: 'Levels',
            parts: (head) => [
              glass(head, stage(picture(ui, swept(ui, 'task'), {
                live: true, seconds: 'chosen'
              }))),
              sheet(values(value(ui.p.output, { ui, bipolar: true })), foot(ui))]
          }
        ], { extra: button(play, 'play') }), 'Every part of it in one window, a ' +
          'tab each.')))
    ]
  },
  tone: (ui) => [
    glass(
      header(ui, { note: 'Mid and side, a valve and a transformer' }),
      stage(
        column(
          listen(ui.p.listen, { ui }),
          readouts(meter(ui.m.input, { title: 'In' }), meter(ui.m.level))),
        picture(ui, curve(ui)))),
    sheet(
      values(
        value(ui.p.drive, { ui }),
        value(ui.p.mix, { ui }),
        value(ui.p.balance, { ui, bipolar: true }),
        value(ui.p.output, { ui, bipolar: true })),
      foot(ui, follows(ui)))
  ],
  stands: (ui) => [
    glass(
      header(ui, { note: 'Steered by a note that is held' }),
      stage(picture(ui, curve(ui)))),
    sheet(
      values(value(ui.p.drive, { ui }), value(ui.p.mix, { ui })),
      foot(ui, ...stands(ui)))
  ],
  live: (ui) => [
    glass(
      header(ui, { note: 'Drawn against the clock' }),
      stage(
        picture(ui, swept(ui, 'live'), { live: true, seconds: 4 }),
        picture(ui, swept(ui, 'still')))),
    sheet(values(value(ui.p.drive, { ui })), foot(ui))
  ],
  mirror: (ui) => [
    glass(header(ui), stage(picture(ui, curve(ui)))),
    sheet(
      pairs(mirrored(ui.p.left, ui.p.right, { ui })),
      foot(ui, flag(ui.p.freeze, { ui })))
  ]
}

// A plugin with more on its page than a roomy one holds offers only
// the densities it has room for.
const CLOSE = {
  close: ['regular', 'dense'],
  closest: ['dense']
}

// A line of the level as it was heard, swept across against the
// clock, beside the same drawn only when something changes. Each
// counts its draws, and the live one leaves what it heard to be read.
window.drawn = { live: 0, still: 0, task: 0 }
const swept = (ui, key) => (pen) => {
  const { ctx, width, height } = pen
  window.drawn[key] += 1
  if (!pen.heard) return
  const heard = pen.heard(ui.m.level)
  window.heard = heard
  window.now = pen.now
  window.wide = pen.seconds
  const { lines, tip } = sweep(heard, {
    now: pen.now,
    head: width - 24,
    speed: (width - 24) / pen.seconds,
    y: (level) => height * (0.9 - level * 0.8)
  })
  ctx.lineWidth = 2
  ctx.lineJoin = 'round'
  ctx.strokeStyle = pen.ink
  lines.forEach((line) => {
    ctx.beginPath()
    line.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)))
    ctx.stroke()
  })
  if (!tip) return
  ctx.fillStyle = pen.ink
  ctx.beginPath()
  ctx.arc(tip[0], tip[1], 4, 0, Math.PI * 2)
  ctx.fill()
}

// A product with a page of its own: its own markup, joined to the
// kit's editor with `attach` and nothing of the kit's page built.
const own = () => {
  const app = document.getElementById('app')
  // Laid out for a window half the size of the gallery's.
  const kit = attach({ size: [410, 268] })
  window.own = kit
  const heard = document.createElement('output')
  heard.className = 'own-heard'
  kit.onSide((data) => { heard.textContent = JSON.stringify(data) })
  const say = document.createElement('button')
  say.className = 'own-say'
  say.textContent = 'Say'
  say.addEventListener('click', () => kit.tellSide({ type: 'sung', note: 57 }))
  app.append(say, heard)
  app.dataset.ready = 'true'
}

// The same with the kit's tools placed on it: a page with a layout, a
// ground and ways with its elements of its own, none of the kit's glass
// or sheet, and the pieces it wants put where it wants them.
const PLACED = `
  html, body { margin: 0; height: 100%; background: var(--ground);
    color: var(--ink); font-family: var(--font); overflow: hidden }
  #app { display: grid; grid-template-rows: auto 1fr auto; height: 100% }
  .own-head { display: flex; justify-content: space-between;
    align-items: center; padding: 12px 20px }
  .own-head h1 { margin: 0; font-size: 22px; font-weight: 500 }
  .own-lanes { display: flex; gap: 14px; padding: 0 20px }
  .own-lane { flex: 1; padding: 20px; border: 10px solid var(--track);
    width: 100px }
  .own-foot { display: flex; align-items: end; gap: 34px; padding: 18px 20px }
`
const el = (tag, name, ...children) => {
  const made = document.createElement(tag)
  made.className = name
  made.append(...children)
  return made
}
const placed = () => {
  document.querySelector('link[href="kit/page.css"]').remove()
  document.head.append(el('style', '', PLACED))
  const app = document.getElementById('app')
  const head = el('header', 'own-head', el('h1', '', 'Three lanes'))
  const lanes = el('section', 'own-lanes',
    ...['Low', 'Middle', 'High'].map((name) => el('div', 'own-lane', name)))
  const foot = el('footer', 'own-foot')
  app.append(head, lanes, foot)
  window.heard = []
  window.own = attach({
    under: head,
    presets: PRESETS,
    hear: (msg) => window.heard.push(msg.type),
    pieces: (ui) => {
      head.append(bar(presets(ui), ...tools(ui)))
      foot.append(value(ui.p.drive, { ui }), value(ui.p.tone, { ui }),
        choice(ui.p.shape, { ui }),
        helped(el('button', 'own-say', 'Say'), 'Say', 'Says it.'))
      app.dataset.ready = 'true'
    }
  })
}

if (page === 'own') own()
else if (page === 'placed') placed()
else {
  mount(PAGES[page] ?? PAGES.main, {
    presets: { sound: [...PRESETS, GLASSY], tagged: TAGGED }[page] ?? PRESETS,
    densities: CLOSE[page]
  })
}
