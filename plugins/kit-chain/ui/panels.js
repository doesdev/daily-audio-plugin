// What opens in a drawer beside the river: the plugins there are to
// put in, the settings of a step in its own words, and the Hands.

import {
  ago, drawer, flag, ownFind, ownHandle, ownList, ownOptions, ownRow, picker,
  rows, tellSide
} from './kit/kit.js'
import {
  HANDS, changed, channelsOf, gripped, itemOf, laneName, laneSaid, letGo, nameOf,
  onChannel, outOf, outsWith, splitAfter
} from './chain.js'

const has = (text, words) => words.toLowerCase().split(/\s+/)
  .every((word) => text.toLowerCase().includes(word))

const closeOn = (el) => el.closest('.kit-drawer')?.querySelector('.kit-done')
  ?.click()

// ---- the plugins there are

// Opens the list of what is installed, and has `take(plugin)` called
// with the one that is picked. A file may hold several, and what is in
// it is not known until it has been asked. One that is there in both
// formats is one row: they are the same plugin, and the CLAP is taken
// unless the other is asked for. The other page of it has the channels
// of every song there is anything kept of, and `bring(channel)` is
// called with the one that is picked.
export const adder = (ui, take, bring) => {
  const fresh = { find: '', asked: '', format: '', inside: null, trouble: '', came: '' }
  const seen = { all: null, channels: null, song: '', ...fresh }
  // The files that are known to have an instrument in them: those asked
  // what they hold since the page was opened.
  const marked = new Set()
  let again = () => {}
  const close = () => closeOn(document.querySelector('.kit-drawer .kit-done') ??
    document.body)
  const askedFor = () => `${seen.format} ${seen.asked}`
  const pick = (name, format) => {
    Object.assign(seen, { asked: name, format, trouble: '' })
    tellSide({ pick: name, format, for: askedFor() })
    again()
  }
  const use = (one) => {
    close()
    take(one)
  }
  const inside = () => [
    ownRow(seen.asked, 'There are several plugins in this file',
      ...ownOptions([['Back', false, () => {
        seen.inside = null
        again()
      }, 'The list of every plugin again.']])),
    ownList(seen.inside.map((one) => [
      nameOf(one), one.maker, false, () => use(one),
      one.instrument ? 'Instrument' : one.player ? 'Plays notes' : null
    ]), { label: seen.asked })
  ]
  const all = () => {
    const found = (seen.all ?? []).filter(({ name, formats }) =>
      has(`${name} ${formats.join(' ')}`, seen.find))
    const none = !seen.all
      ? 'Looking for what is installed'
      : seen.all.length
        ? `No plugin here goes by "${seen.find.trim()}"`
        : 'No CLAP or VST3 is installed on this computer'
    return [
      ownFind('Find a plugin', {
        said: () => seen.find,
        heard: (words) => {
          seen.find = words
          again()
        }
      }),
      ownList(found.map(({ name, formats: [first, ...others] }) => [
        name,
        name === seen.asked && seen.trouble,
        false,
        () => pick(name, first),
        [marked.has(name) && 'Instrument', first, ...others]
          .filter(Boolean).join(', '),
        others.map((format) => [`Use the ${format}`, () => pick(name, format)])
      ]), {
        label: 'Plugins', empty: none, favourites: ui.favourites('plugins')
      })
    ]
  }
  const channels = () => {
    const none = !seen.channels
      ? 'Looking for what your songs used'
      : seen.channels.length
        ? `No channel here goes by "${seen.song.trim()}"`
        : 'Nothing is kept yet. What each song used is kept as you save it'
    const now = Date.now() / 1000
    const left = ({ left }) => left
      ? `. ${left} more had gone by its last save`
      : ''
    return [
      ownFind('Find a song, a channel or a plugin', {
        said: () => seen.song,
        heard: (words) => {
          seen.song = words
          again()
        }
      }),
      ...(seen.came ? [ownRow(seen.came, null)] : []),
      ownList(channelsOf(seen.channels ?? [], seen.song).map((one) => [
        `${one.channel}, ${one.song}`, onChannel(one) + left(one), false,
        () => bring(one),
        ago(one.at, now)
      ]), { label: 'Channels of your songs', empty: none })
    ]
  }
  const show = drawer(ui, 'Add a plugin', [{
    name: 'Installed',
    own: (redraw) => {
      again = redraw
      return seen.inside ? inside() : all()
    }
  }, {
    name: 'A whole channel',
    own: (redraw) => {
      again = redraw
      return channels()
    }
  }])
  const here = () => document.querySelector(
    '.kit-drawer[data-panel="add a plugin"]')
  return {
    open: () => {
      Object.assign(seen, fresh)
      if (!here()) tellSide({ list: true, songs: true })
      show()
      // It was opened to look for one.
      here()?.querySelector('.kit-own-find')?.focus()
    },
    marks: (files) => files.forEach((file) => marked.add(file)),
    // What came of bringing a channel in, in the list it was picked
    // from, which stays: some of it may not be here.
    came: (words) => {
      seen.came = words
      if (here()) again()
    },
    hear: {
      there: (said) => {
        seen.all = said.all
        if (here()) again()
      },
      channels: (said) => {
        seen.channels = said.all
        if (here()) again()
      },
      picked: (said) => {
        if (said.all?.some(({ instrument }) => instrument)) {
          marked.add(said.all[0].file)
        }
        if (said.for !== askedFor() || !here()) return
        if (said.trouble) seen.trouble = said.trouble
        else if (said.all.length === 1) return use(said.all[0])
        else seen.inside = said.all
        again()
      }
    }
  }
}

// ---- where a step's sound comes out

// Opens every output a step has, by what its maker calls it, each to be
// turned, left out or sent down a lane of its own where the sound parts
// by output after it. `chain` is as it is for `inner`.
export const outputs = (ui, chain, key, names) => {
  const step = () => itemOf(chain.now(), key) ?? {}
  const every = () => Boolean(step().outs)
  const put = (outs) => changed(chain.now(), key, { outs })
  const hear = (outs) => () => {
    if (every() === Boolean(outs)) return
    chain.change(put(outs))
    again()
  }
  let again = () => {}
  const level = (name, at) => ownHandle(ui.session, {
    key: `out_${at}`,
    title: name,
    lo: -60,
    hi: 12,
    unit: 'dB',
    decimals: 1,
    default: 0
  }, {
    now: () => outOf(step(), at).level,
    put: (level) => chain.put(put(outsWith(step(), at, { level }))),
    on: (fn) => chain.on(fn)
  })
  const isOn = (name, at) => ownHandle(ui.session, {
    key: `out_${at}_on`,
    title: `${name} is heard`,
    about: 'Off, it is left out, and is as loud as it was when it comes back',
    kind: 'list',
    choices: ['Off', 'On'],
    default: 1
  }, {
    now: () => Number(outOf(step(), at).on),
    put: (on) => chain.put(put(outsWith(step(), at, { on: Boolean(on) }))),
    on: (fn) => chain.on(fn)
  })
  // Which lane it goes down, by what else does.
  const goes = (name, at, split) => {
    const now = () => {
      const { lane } = outOf(step(), at)
      return lane < split.lanes.length ? lane : 0
    }
    const others = (lane) => {
      const said = laneSaid(chain.now(), split, lane, { [key]: names })
      return lane && said !== laneName(split, lane) ? `With ${said}` : ''
    }
    return picker(`Where ${name} goes`, {
      about: 'Down a lane of its own, for what is there alone to be done to ' +
        'it, or with the rest of the sound. It goes straight there, past ' +
        'any step between.',
      said: () => laneName(split, now()),
      items: () => split.lanes.map((_, lane) => [
        laneName(split, lane), now() === lane,
        () => chain.change(put(outsWith(step(), at, { lane }))),
        now() === lane ? '' : others(lane)
      ])
    })
  }
  // Each on a row of its own, with whether it is heard beside how loud.
  const levels = () => {
    const split = splitAfter(chain.now(), key)
    const all = [...rows(ui, names.map(level)).children]
    all.forEach((row, at) => {
      const heard = flag(isOn(names[at], at), { ui, title: 'Heard' })
      heard.querySelector('button')
        ?.setAttribute('aria-label', `${names[at]} is heard`)
      row.classList.add('chain-out')
      row.toggleAttribute('data-goes', Boolean(split))
      row.querySelector('.kit-prefs-name').after(...(split
        ? [goes(names[at], at, split), heard]
        : [heard]))
    })
    return all
  }
  return drawer(ui, `Outputs of ${nameOf(step())}`, [{
    name: 'Its outputs',
    own: (redraw) => {
      again = redraw
      return [ownRow('What is heard of it',
        'It fades out and in again as this changes',
        ...ownOptions([
          ['Every output', every(), hear([]),
            'All of them, together, each as loud as you say.'],
          ['Its first alone', !every(), hear(undefined),
            'What it plays into any other is not heard. Some play all of ' +
            'it into the first when nothing else is listened to.']
        ])),
      ...(every() ? levels() : [])]
    }
  }])()
}

// ---- a step's settings, and the Hands

// How many settings are laid out at once: a plugin may have thousands,
// and the field finds the rest.
const SHOWN = 80

const rowOf = (one) => ({
  key: `step_${one.id}`,
  title: one.title,
  about: one.group,
  kind: one.choices ? 'list' : 'range',
  choices: one.choices ?? undefined,
  lo: one.lo,
  hi: one.hi,
  step: one.stepped ? 1 : 0,
  decimals: one.stepped ? 0 : 2,
  default: one.choices ? one.default - one.lo : one.default
})

// `chain` is the page's chain, `now()`, `change(to)` and `on(fn)`.
export const inner = (ui, chain) => {
  // Every step's settings as the side last said them, by its number.
  const known = {}
  const listeners = new Set()
  const tell = () => listeners.forEach((fn) => fn())
  // The Hand that waits for something to be moved, if one does.
  let waits = null
  let found = ''
  let shown = null
  let again = () => {}
  const redraw = (panel) => {
    if (document.querySelector(`.kit-drawer[data-panel="${panel}"]`)) again()
  }

  const settingOf = (step, id) => known[step]?.rows.find((one) => one.id === id)
  const ask = (step) => tellSide({ settings: step })

  const takes = (step, one) => {
    if (waits === null) return
    const grip = { hand: waits, step, id: one.id, from: one.lo, to: one.hi }
    waits = null
    chain.change(gripped(chain.now(), grip))
    tell()
  }

  const put = (step, one) => (plain) => {
    const at = one.choices ? one.lo + plain : plain
    Object.assign(one, { at, words: one.choices?.[plain] ?? '' })
    tellSide({ set: { step, id: one.id, to: at } })
    takes(step, one)
    tell()
  }

  const handleOf = (step, one) => ownHandle(ui.session, rowOf(one), {
    now: () => one.choices ? one.at - one.lo : one.at,
    put: put(step, one),
    on: (fn) => listeners.add(fn),
    said: () => one.words
  })

  const settings = (step) => {
    const { name } = { name: nameOf(itemOf(chain.now(), step)) }
    if (shown !== step) found = ''
    shown = step
    const wanted = () => (known[step]?.rows ?? []).filter(({ title, group }) =>
      has(`${title} ${group}`, found))
    ask(step)
    return drawer(ui, name, [{
      name: 'Its settings',
      get handles () {
        listeners.clear()
        ;[...always].forEach((fn) => listeners.add(fn))
        return wanted().slice(0, SHOWN).map((one) => handleOf(step, one))
      },
      own: (redraw) => {
        again = redraw
        const all = known[step]
        const many = wanted().length
        const said = !all
          ? 'Asking it'
          : many > SHOWN
            ? `The first ${SHOWN} of ${many}. Type to find the others`
            : all.in_all > all.rows.length
              ? `${all.rows.length} of its ${all.in_all} can be moved here`
              : null
        return [
          ownFind('Find a setting', {
            said: () => found,
            heard: (words) => {
              found = words
              again()
            }
          }),
          waits !== null
            ? ownRow(`Hand ${waits + 1} is waiting`, 'Move what it is to move',
              ...ownOptions([['Stop', false, () => {
                waits = null
                tell()
                again()
              }, 'It waits no longer, and moves only what it did.']]))
            : null,
          said ? ownRow(said, null) : null
        ].filter(Boolean)
      }
    }])
  }

  // One end of what a Hand moves a setting through.
  const endOf = (at, end) => {
    const grip = () => chain.now().hands[at]
    const { step, id } = grip()
    const one = settingOf(step, id) ?? { lo: 0, hi: 1, stepped: false }
    const words = end === 'from' ? 'at 0 %' : 'at 100 %'
    return ownHandle(ui.session, {
      ...rowOf({ ...one, id, choices: null, default: end === 'from' ? one.lo : one.hi }),
      key: `grip_${at}_${end}`,
      title: `${one.title ?? 'It'} ${words}`,
      about: ''
    }, {
      now: () => grip()?.[end] ?? 0,
      put: (plain) => chain.put({
        ...chain.now(),
        hands: chain.now().hands.map((one, i) => i === at
          ? { ...one, [end]: plain }
          : one)
      }),
      on: (fn) => chain.on(fn)
    })
  }

  const hands = () => {
    new Set(chain.now().hands.map(({ step }) => step)).forEach(ask)
    return drawer(ui, 'Hands', Array.from({ length: HANDS }, (_, hand) => {
      const mine = () => chain.now().hands
        .map((grip, at) => ({ grip, at }))
        .filter(({ grip }) => grip.hand === hand)
      return {
        name: `Hand ${hand + 1}`,
        get handles () {
          return [ui.p[`hand_${hand + 1}`],
            ...mine().flatMap(({ at }) => [endOf(at, 'from'), endOf(at, 'to')])]
        },
        own: (redraw) => {
          again = redraw
          const going = waits === hand
          return [
            ownRow('Give it something',
              going
                ? 'Now open a step\'s settings and move one'
                : 'Press, then move any setting of a step',
              ...ownOptions([[going ? 'Stop' : 'Learn', going, () => {
                waits = going ? null : hand
                tell()
                again()
              }, 'Waits for you to move a setting of any step, and has the ' +
                'Hand move it from then on.']])),
            ...mine().map(({ grip, at }) => {
              const { now } = chain
              const step = itemOf(now(), grip.step)
              return ownRow(
                settingOf(grip.step, grip.id)?.title || chain.titles()[at] ||
                  'A setting', step ? nameOf(step) : null,
                ...ownOptions([['Let go', false, () => {
                  chain.change(letGo(now(), at))
                  again()
                }, 'The Hand moves it no longer. It stays where it is.']]))
            })
          ]
        }
      }
    }))
  }

  const always = new Set()
  const moved = ({ step, id, to, words }, byItself) => {
    const one = settingOf(step, id)
    if (!one) return
    Object.assign(one, { at: to, words: words ?? '' })
    if (byItself) takes(step, one)
  }
  return {
    settings: (step) => settings(step)(),
    hands: () => hands()(),
    waiting: () => waits,
    // Has `fn` called when a Hand starts to wait or stops.
    on: (fn) => {
      always.add(fn)
      listeners.add(fn)
    },
    hear: {
      settings: (said) => {
        known[said.step] = said
        const name = itemOf(chain.now(), said.step)
        if (name) redraw(nameOf(name).toLowerCase())
        redraw('hands')
      },
      said: (said) => {
        moved(said, false)
        tell()
      },
      moved: ({ all }) => {
        all.forEach((one) => moved(one, true))
        tell()
      }
    }
  }
}
