// Work done several at a time.

// Runs `fn` on each of `items`, `count` at once, and gives back what
// went wrong. Nothing new is started once something has, and what was
// under way is let finish, so nobody clears up from under it.
export const inLanes = async (items, count, fn) => {
  const waiting = [...items]
  const problems = []
  const lane = async () => {
    while (waiting.length && !problems.length) {
      try {
        await fn(waiting.shift())
      } catch (ex) {
        problems.push(ex)
      }
    }
  }
  await Promise.all(Array.from({ length: count }, lane))
  return problems
}
