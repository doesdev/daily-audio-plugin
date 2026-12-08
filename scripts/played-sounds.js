// `node scripts/played-sounds.js --from DIR --to DIR`: recordings to
// measure the transient split on, made ready for its tests.
//
// DIR after --from is a clone of https://github.com/librosa/data, a
// small set of recordings each under a licence of its own. Only the
// ones anyone may use for anything, with credit, are taken here
// (CC BY 4.0 and the public domain); the ones marked non-commercial
// are left alone. Nothing is kept in this repository.
//
// Each set is a bed and a snare drum, as two files of one side each
// at 48 kHz, 32 bit floats: what `PLAYED=DIR/SET` asks for
// (`docs/transients.md`, "The recordings"). ffmpeg does the reading.

import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const fail = (code, message) => Object.assign(new Error(message), { code })

// The one drum: a snare, hit faster and faster for half a minute.
export const DRUMS = {
  file: 'snare-accelerate.hq.ogg',
  credit: 'Brian McFee, from a sample by sakebeats, CC BY 4.0'
}

// The beds, each from `start` seconds in, and who to credit. A short
// bed takes the drum from `drums` seconds in, where the hits are
// close enough together for a few to fall on it.
export const BEDS = [
  {
    name: 'strings',
    file: 'Hungarian_Dance_number_5_-_Allegro_in_F_sharp_minor_' +
      '(string_orchestra).hq.ogg',
    start: 5,
    credit: 'Brahms, Hungarian Dance no. 5, US Army Strings, public domain'
  },
  {
    name: 'combo',
    file: 'Kevin_MacLeod_-_Vibe_Ace.hq.ogg',
    start: 5,
    credit: 'Kevin MacLeod, Vibe Ace, CC BY 4.0'
  },
  {
    name: 'organ',
    file: 'drese-midi.hq.ogg',
    start: 0,
    credit: 'Adam Drese, Jesu geh voran, as librosa/data has it, CC BY 4.0'
  },
  {
    name: 'trumpet',
    file: 'sorohanro_-_solo-trumpet-06.hq.ogg',
    start: 0,
    drums: 20,
    credit: 'Mihai Sorohan, solo trumpet 06, CC BY 4.0'
  }
]

// How long a set is, in seconds: as long as the drum.
const SECONDS = 30

// What ffmpeg is asked for one file: one side, 48 kHz, raw floats.
export const decode = (from, start, to) => [
  '-v', 'error', '-y', '-ss', String(start), '-t', String(SECONDS),
  '-i', from, '-ac', '1', '-ar', '48000', '-f', 'f32le', to
]

// Every file to make: [ffmpeg's arguments, the folder it goes in].
export const plan = (from, to) => BEDS.flatMap((bed) => {
  const dir = join(to, bed.name)
  const audio = (file) => join(from, 'audio', file)
  return [
    [decode(audio(bed.file), bed.start, join(dir, 'rest.f32')), dir],
    [decode(audio(DRUMS.file), bed.drums ?? 0, join(dir, 'drums.f32')), dir]
  ]
})

// `--from DIR --to DIR`, in either order.
export const flags = (argv) => {
  const value = (flag) => {
    const at = argv.indexOf(flag)
    return at < 0 ? undefined : argv[at + 1]
  }
  return { from: value('--from'), to: value('--to') }
}

const main = (argv) => {
  const { from, to } = flags(argv)
  if (!from || !to || argv.includes('-h') || argv.includes('--help')) {
    throw fail('USAGE',
      'usage: node scripts/played-sounds.js --from DIR --to DIR\n' +
      '  --from  a clone of https://github.com/librosa/data\n' +
      '  --to    where the sets go, one folder each')
  }
  if (!existsSync(join(from, 'audio', DRUMS.file))) {
    throw fail('MISSING', `${from} is not a clone of librosa/data`)
  }
  plan(from, to).forEach(([args, dir]) => {
    mkdirSync(dir, { recursive: true })
    execFileSync('ffmpeg', args, { stdio: 'inherit' })
  })
  BEDS.forEach((bed) => console.log(`${join(to, bed.name)}: ${bed.credit}`))
  console.log(`the drum in each: ${DRUMS.credit}`)
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    main(process.argv.slice(2))
  } catch (error) {
    console.error(error.message)
    process.exit(1)
  }
}
