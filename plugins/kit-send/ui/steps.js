// A chain as the page holds it, without a page: a list of steps, each
// as it was read, so that one from a newer plugin is written back as it
// came.

// The most of them that are kept.
export const MOST = 32
export const MOST_PICTURES = 4

export const put = (steps, at, step) =>
  steps.map((one, i) => i === at ? step : one)

export const without = (steps, at) => steps.filter((_, i) => i !== at)

export const moved = (steps, from, to) => {
  if (to < 0 || to >= steps.length) return steps
  const rest = without(steps, from)
  return [...rest.slice(0, to), steps[from], ...rest.slice(to)]
}

// Whether two are the same instance: by the number it has now, or by
// the one a project knows it by.
export const same = (a, b) =>
  (a.uid === b.uid && a.uid !== '0') || (a.id === b.id && a.id !== '0')

export const isOpen = (step, all) => all.some((one) => same(one, step))

const oursSaid = ({ called, track, plugin }) =>
  called || (track ? `${plugin} on ${track}` : plugin)

export const labelOf = (step) => step.kind === 'ours'
  ? oursSaid(step)
  : step.name || 'Something else'

// The line under a step's name.
export const underOf = (step, all) => {
  if (step.kind === 'ours') return isOpen(step, all) ? 'Ours' : 'Not open'
  return step.maker || 'Described by hand'
}

export const endSaid = (end) => end?.kind === 'ours'
  ? `Ends at ${oursSaid(end)}`
  : 'Ends at Kit Introspect'

// How large a picture is kept: no longer than `most` either way.
export const within = (width, height, most) => {
  const by = Math.min(1, most / Math.max(width, height, 1))
  return [Math.max(1, Math.round(width * by)),
    Math.max(1, Math.round(height * by))]
}
