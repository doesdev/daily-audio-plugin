// The chain that starts here: a task over the whole window. On the
// glass what comes after this Kit Send, in order; on the sheet the one
// of them that is picked. One of ours says its own settings to whoever
// looks. Anything else is described by hand, and with pictures.

import {
  glass, sheet, h, taskHeader, openTask, picker, starts, tellSide, onSide,
  helped
} from './kit/kit.js'
import {
  MOST, MOST_PICTURES, endSaid, isOpen, labelOf, moved, put, same, underOf,
  within, without
} from './steps.js'

// How long either way a picture is kept, and over how many bytes it is
// kept as a photograph is.
const LONG = 1400
const HEAVY = 600000

const bytesOf = async (blob) => {
  const bytes = new Uint8Array(await blob.arrayBuffer())
  const parts = Array.from({ length: Math.ceil(bytes.length / 8192) },
    (_, i) => String.fromCharCode(...bytes.subarray(i * 8192, (i + 1) * 8192)))
  return window.btoa(parts.join(''))
}

// A picture as it is to be kept: made smaller where it is large.
const packedOf = async (file) => {
  const image = await window.createImageBitmap(file)
  const canvas = document.createElement('canvas')
  ;[canvas.width, canvas.height] = within(image.width, image.height, LONG)
  canvas.getContext('2d').drawImage(image, 0, 0, canvas.width, canvas.height)
  const as = (type) => new Promise((resolve) =>
    canvas.toBlob(resolve, type, 0.86))
  const whole = await as('image/png')
  return bytesOf(whole.size > HEAVY ? await as('image/jpeg') : whole)
}

export const chainTask = () => {
  const seen = { steps: [], end: null, all: [], at: 0, shown: {}, trouble: '' }
  const cards = h('ol.chain-cards', { 'aria-label': 'The chain, in order' })
  const body = h('div.chain-step')
  let late = null

  const send = () => {
    window.clearTimeout(late)
    late = null
    tellSide({
      chain: { steps: seen.steps, ...(seen.end ? { end: seen.end } : {}) }
    })
  }
  // While something is typed, once the hand rests.
  const sendSoon = () => {
    window.clearTimeout(late)
    late = window.setTimeout(send, 250)
  }

  const change = (steps, at = seen.at) => {
    seen.steps = steps
    seen.at = Math.max(0, Math.min(steps.length - 1, at))
    send()
    refresh()
  }
  const add = (step) => {
    if (seen.steps.length < MOST) change([...seen.steps, step], MOST)
  }

  const picture = (name) => {
    if (!(name in seen.shown)) {
      seen.shown[name] = null
      tellSide({ want: name })
    }
    const data = seen.shown[name]
    return data
      ? h('img', { src: data, alt: '' })
      : h('span.chain-gone', {}, 'Not on this computer')
  }

  const refreshCards = () => cards.replaceChildren(
    h('li', {}, h('div.chain-card', { 'data-end': true },
      h('b', {}, 'This Kit Send'), h('small', {}, 'It starts here'))),
    ...seen.steps.map((step, i) => h('li', {}, helped(h('button.chain-card', {
      type: 'button',
      'aria-pressed': String(i === seen.at),
      'data-away': (step.kind === 'ours' && !isOpen(step, seen.all)) || null,
      onclick: () => {
        seen.at = i
        refresh()
        cards.querySelector('[aria-pressed="true"]')?.focus()
      }
    }, h('b', {}, labelOf(step)), h('small', {}, underOf(step, seen.all))),
    labelOf(step), 'Press to say more of it, to move it or to take it out.'))),
    h('li', {}, ends))

  // A line or a box to type in, which writes into the step picked.
  const field = (key, title, opts = {}) => {
    const at = seen.at
    const el = h(opts.lines ? 'textarea.chain-field' : 'input.chain-field', {
      type: opts.lines ? null : 'text',
      placeholder: opts.hint ?? '',
      'aria-label': title,
      spellcheck: 'false'
    })
    el.value = seen.steps[at][key] ?? ''
    el.addEventListener('input', () => {
      seen.steps = put(seen.steps, at, { ...seen.steps[at], [key]: el.value })
      sendSoon()
      refreshCards()
    })
    el.addEventListener('change', send)
    el.addEventListener('keydown', (event) => {
      if (event.key !== 'Escape') event.stopPropagation()
    })
    return h('label', { 'data-lines': opts.lines ?? null },
      h('span.kit-title', {}, title), el)
  }

  const take = async (file) => {
    const at = seen.at
    const step = seen.steps[at]
    if (step?.kind !== 'other' || !file) return
    seen.trouble = ''
    try {
      tellSide({ picture: await packedOf(file), for: at })
    } catch (ex) {
      seen.trouble = 'That could not be read as a picture'
      refreshBody()
    }
  }

  const pictures = (step) => {
    const names = step.pictures ?? []
    const file = h('input', {
      type: 'file', accept: 'image/*', hidden: true
    })
    file.addEventListener('change', () => take(file.files[0]))
    const drop = names.length < MOST_PICTURES
      ? helped(h('button.chain-drop', {
        type: 'button', onclick: () => file.click()
      }, seen.trouble || 'Paste a picture, drop one here, or press to find one'),
      'A picture of it', 'How it is set, for whoever looks at the chain in ' +
        'Kit Introspect.')
      : null
    return h('div.chain-pictures', {},
      h('span.kit-title', {}, 'How it looks'),
      h('div.chain-shown', {},
        names.map((name) => helped(h('button.chain-picture', {
          type: 'button',
          'aria-label': 'Take this picture away',
          onclick: () => change(put(seen.steps, seen.at, {
            ...step, pictures: names.filter((one) => one !== name)
          }))
        }, picture(name)), 'A picture of it', 'Press to take it away.')),
        drop, file))
  }

  const does = () => {
    const at = seen.at
    const press = (name, on, run, about) => {
      const button = starts(name, run, about)
      button.disabled = !on
      return button
    }
    return h('div.kit-foot', {},
      press('Earlier', at > 0, () =>
        change(moved(seen.steps, at, at - 1), at - 1),
      'It comes one sooner in the chain.'),
      press('Later', at < seen.steps.length - 1, () =>
        change(moved(seen.steps, at, at + 1), at + 1),
      'It comes one later in the chain.'),
      press('Take it out', true, () => change(without(seen.steps, at)),
        'Off this list alone. The plugin stays on its track.'))
  }

  const nothing = () => [h('p.chain-words', {},
    h('b', {}, 'Say what comes after this on the track, in order.'),
    ' Kit Introspect then shows what all of it does to the sound, and ' +
    'what each of ours does by itself. Add one of ours from those that ' +
    'are open, and anything else by its name.')]

  const known = (step) => [
    h('p.chain-words', {}, h('b', {}, labelOf(step)),
      isOpen(step, seen.all)
        ? ' says its own settings to Kit Introspect, as they are and as ' +
          'they are moved. There is nothing to fill in.'
        : ' is not open. It will be known again when it is. If it is gone ' +
          'for good, take it out.'),
    does()
  ]

  const other = (step) => [
    h('div.chain-fields', {},
      h('div', {}, field('name', 'Name'), field('maker', 'Made by'),
        field('version', 'Version')),
      field('settings', 'How it is set, a line to each', {
        lines: true, hint: 'Threshold: -18 dB\nRatio: 4:1'
      }),
      h('div', {}, pictures(step),
        field('notes', 'Anything else', { lines: true }))),
    does()
  ]

  const refreshBody = () => {
    const step = seen.steps[seen.at]
    const parts = !step
      ? nothing()
      : step.kind === 'other' ? other(step) : known(step)
    body.replaceChildren(...parts)
  }

  const refresh = () => {
    ends.refresh()
    refreshCards()
    refreshBody()
    button.textContent = seen.steps.length
      ? `Chain of ${seen.steps.length}`
      : 'Chain'
  }

  const ends = picker('Where the chain ends', {
    about: 'Where the sound is after all of it: at Kit Introspect, or as it ' +
      'comes out of one of ours.',
    said: () => endSaid(seen.end),
    items: () => [
      ['Kit Introspect, wherever it is', seen.end?.kind !== 'ours', () => {
        seen.end = null
        send()
      }],
      ...seen.all.map((one) => [
        one.label, seen.end?.kind === 'ours' && same(seen.end, one), () => {
          seen.end = one
          send()
        }, 'What comes out of it'
      ])
    ]
  })

  const addOurs = picker('Add one of ours', {
    about: 'One that is open now. It says its own settings.',
    said: () => 'Add ours',
    items: () => {
      const free = seen.all.filter((one) =>
        !seen.steps.some((step) => step.kind === 'ours' && same(step, one)))
      return free.length
        ? free.map((one) => [one.label, false, () => add(one)])
        : [['No other of our plugins is open', false, () => {}]]
    }
  })
  const addOther = starts('Add another maker\'s', () => {
    add({
      kind: 'other',
      name: '',
      maker: '',
      version: '',
      settings: '',
      notes: '',
      pictures: []
    })
    body.querySelector('input')?.focus()
  }, 'One you describe yourself: its name, how it is set and how it looks.')

  body.addEventListener('dragover', (event) => {
    event.dataTransfer.dropEffect = 'copy'
  })
  body.addEventListener('drop', (event) => {
    event.preventDefault()
    // The editor would try it as a preset.
    event.stopPropagation()
    take(event.dataTransfer?.files[0])
  })
  document.addEventListener('paste', (event) => {
    const file = [...(event.clipboardData?.files ?? [])]
      .find(({ type }) => type.startsWith('image/'))
    if (!file || !body.isConnected) return
    event.preventDefault()
    take(file)
  })

  const button = starts('Chain', () => {
    openTask('chain', [
      glass(taskHeader('After this Kit Send', {
        extra: [addOurs, addOther]
      }), cards),
      sheet(body)
    ])
    refresh()
  }, 'Say what comes after this on the track, so that Kit Introspect can ' +
    'show what each of them does.')

  const HEARD = {
    // What the project holds: told on opening, and when a project is.
    chain: ({ chain }) => {
      seen.steps = chain.steps ?? []
      seen.end = chain.end ?? null
      refresh()
    },
    who: ({ all }) => {
      seen.all = all
      refreshCards()
      ends.refresh()
      if (seen.steps[seen.at]?.kind !== 'other') refreshBody()
    },
    kept: ({ name, trouble, for: at }) => {
      seen.trouble = trouble ?? ''
      const step = seen.steps[at]
      if (!name || step?.kind !== 'other') return refreshBody()
      const names = [...new Set([...(step.pictures ?? []), name])]
      change(put(seen.steps, at, {
        ...step, pictures: names.slice(0, MOST_PICTURES)
      }))
    },
    picture: ({ name, data }) => {
      seen.shown[name] = data
      if (seen.steps[seen.at]?.pictures?.includes(name)) refreshBody()
    }
  }
  onSide((said) => HEARD[said?.kind]?.(said))
  tellSide({ open: true })
  window.setInterval(() => tellSide({}), 1000)
  refresh()
  return button
}
