// The whole of a chain that is longer than the glass, in little: a mark
// for each step, as bright as it does much, and over them what the
// glass is showing, to be pressed or dragged along.

import { h } from './kit/kit.js'

// How far one press of an arrow goes, in steps.
const GOES = { ArrowLeft: -1, ArrowRight: 1, PageUp: -6, PageDown: 6 }
const ENDS = { Home: 0, End: 1 }

// `to(part)` has the glass be about that part of the whole, and
// `by(steps)` further along it.
export const wholeOf = (ui, to, by) => {
  const marks = h('div.chain-marks')
  const here = h('i.chain-here')
  const known = new Map()
  let held = false

  const partAt = ({ clientX }) => {
    const { left, width } = el.getBoundingClientRect()
    return (clientX - left) / width
  }
  const lets = () => {
    held = false
    delete el.dataset.held
  }
  const el = h('div.chain-whole', {
    role: 'scrollbar',
    tabindex: '0',
    'aria-label': 'Along the chain',
    'aria-orientation': 'horizontal',
    'aria-valuemin': '0',
    'aria-valuemax': '100',
    onpointerdown: (event) => {
      if (event.button !== 0) return
      held = true
      el.dataset.held = 'true'
      el.setPointerCapture(event.pointerId)
      to(partAt(event))
    },
    onpointermove: (event) => { if (held) to(partAt(event)) },
    onpointerup: lets,
    onpointercancel: lets,
    onkeydown: (event) => {
      const { key } = event
      if (!(key in GOES) && !(key in ENDS)) return
      event.preventDefault()
      if (key in GOES) by(GOES[key])
      else to(ENDS[key])
    }
  }, marks, here)
  const say = () => ui.hint('Along the chain',
    'The whole of it, each plugin as bright as it does much. Press or drag ' +
    'to go there, or turn the wheel over the river')
  el.addEventListener('pointerenter', say)
  el.addEventListener('focus', say)
  el.addEventListener('pointerleave', () => ui.hint())

  const share = (part, all) => `${part / all * 100}%`
  return {
    el,
    // Where each step of `lay` is, and `how` each stands.
    of: ({ steps }, width, height, how) => {
      const all = steps.map((one) => {
        const mark = known.get(one.key) ?? h('i')
        known.set(one.key, mark)
        const { picked, rests, news } = how(one.key)
        mark.toggleAttribute('data-picked', picked)
        mark.toggleAttribute('data-rests', rests)
        mark.toggleAttribute('data-news', Boolean(news))
        Object.assign(mark.style, {
          left: share(one.x, width),
          width: `calc(${share(one.w, width)} - 2px)`,
          top: share(one.y, height),
          height: share(one.h + one.under, height)
        })
        return mark
      })
      marks.replaceChildren(...all)
    },
    // How much a step does, from nought to one.
    does: (key, much) =>
      known.get(key)?.style.setProperty('--does', much.toFixed(2)),
    at: (from, part) => {
      here.style.left = share(from, 1)
      here.style.width = share(part, 1)
      const most = 1 - part
      el.setAttribute('aria-valuenow',
        String(most > 0 ? Math.round(from / most * 100) : 0))
    }
  }
}
