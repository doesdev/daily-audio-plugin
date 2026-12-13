// How Brimful's ceiling is held, in words: what the Ceiling tab says
// under its two lines, apart from the page so it can be tested.

// The four ways the ceiling is held (`DEPTHS` in src/lib.rs), and what
// each costs to play and to make a file with, as measured
// (`docs/performance.md`): the work against Light's, at 48 kHz.
export const DEPTHS = ['Light', 'Fair', 'Fine', 'Pristine']
const LEAST = 'The least change'
const PLAY_COST = [
  'A gain that looks ahead. Costs little.',
  `${LEAST}, a tenth of its work. 32 ms later, 3 times the cost.`,
  `${LEAST}, a third of its work. 32 ms later, 5 times the cost.`,
  `${LEAST}, all of it. 32 ms later, 13 times the cost.`
]
// The same in fewer words, for where the sheet is drawn smaller.
const PLAY_SHORT = [
  'Costs little.',
  '32 ms later, 3 times the cost.',
  '32 ms later, 5 times the cost.',
  '32 ms later, 13 times the cost.'
]
const FILE_COST = [
  'A gain. Made as fast as it plays.',
  `${LEAST}, a tenth of its work. Quick to make.`,
  `${LEAST}, a third of its work. Slower to make.`,
  `${LEAST}, all of it. The slowest to make.`
]
// How the ceiling is held: playing, and in a file, which is what is
// played where it follows.
export const heldOf = (playing, follows, file) => ({
  playing, file: follows ? playing : file, follows
})

// What stands under each line, in full and in short: its cost, and
// for a file whether it is what is heard.
export const costSaid = ({ playing, file, follows }) => {
  const heard = file === playing ? 'As you hear it.' : 'Not what you hear.'
  return {
    playing: [PLAY_COST[playing], PLAY_SHORT[playing]],
    file: follows
      ? ['The file is what you hear.', 'What you hear.']
      : [`${heard} ${FILE_COST[file]}`, heard],
    news: !follows && file !== playing
  }
}

// The lever each line has: how far a gain looks ahead, or how much the
// least change spares tones. A file's is shown only where it is not
// the one already under Playing.
export const leversOf = ({ playing, file, follows }) => {
  const lever = (depth) => (depth === 0 ? 'ahead' : 'tones')
  const apart = !follows && lever(file) !== lever(playing)
  return { playing: lever(playing), file: apart ? lever(file) : null }
}
