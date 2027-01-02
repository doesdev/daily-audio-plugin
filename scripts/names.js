// What ships with a plugin names no other product.
//
// The products a plugin was measured against or took its bearings
// from are named where the comparison is kept: `benchmark.json`,
// `kit/benchmarks.json`, the rest of `NOVELTY.md`, and `docs/`. They
// are not named in what a person who has the plugin reads: its
// manual, its changelog, its editor, its settings' words, and the two
// passages a release's notes quote (the README's first paragraph and
// "What is new" in `NOVELTY.md`), nor in the kit's changelog and page.
// Standards, papers, hosts and the parts a circuit is made of are not
// products measured against, and may be named.
//
//   node scripts/names.js    check everything that ships

import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { ROOT, pluginDir, plugins } from './lib/plugins.js'

// The makers and products the registers name, and the hardware a
// plugin is most often likened to. A name goes here when a register
// first names it: the check fails a register naming one that is not.
export const OTHERS = [
  'FabFilter', 'Pro-L', 'Pro-Q', 'Pro-C', 'Pro-MB', 'Pro-R', 'Saturn 2',
  'iZotope', 'Ozone', 'Insight 2', 'Neutron', 'Soundtheory', 'Kraftur',
  'Gullfoss', 'DMG', 'DDMF', 'SendIt', 'Plugindoctor', 'Basq Audio',
  'FxDiff', 'Bertom', 'EQ Curve Analyzer', 'Twisted Lemon', 'Sidekick',
  'GrooveTransfer', 'Limitless', 'oeksound', 'Soothe', 'soothe2',
  'spiff', 'Brainworx', 'bx_', 'Voxengo', 'Goodhertz', 'Valhalla',
  'Soundtoys', 'Decapitator', 'Softube', 'Kilohearts', 'Eventide',
  'Physion', 'SplitEQ', 'Waves S1', 'Wavesfactory', 'SnareBuzz',
  'Trackspacer', 'Slate Digital', 'Pulsar', 'Massive Passive', 'Manley',
  'Universal Audio', 'UAD', 'Tokyo Dawn', 'TDR', 'Tone Projects',
  'Uni-L', 'Basslane', 'Kazrog', 'True Iron', 'Klanghelm', 'Melda',
  'MeldaProduction', 'ValhallaRoom', 'LoudMax', 'ZL Limiter', 'MDA',
  'Sonoris', 'T-RackS',
  'Celemony', 'Melodyne', 'Antares', 'Auto-Tune', 'Zynaptiq', 'UNMIX',
  'Newfangled', 'sonible', 'smart:limit', 'Punctuate', 'NoiseWorks', 'TranSplit', 'SPL',
  'Innexus', 'Krate Audio', 'Transient Designer', 'XLN', 'RC-20',
  'Xfer', 'Serum', 'u-he',
  'Youlean', 'ZL Equalizer', 'Kirchhoff', 'Three-Body', 'Maag', 'Sontec', 'Massenburg', 'Polyverse',
  'Image-Line', 'Modartt', 'Pianoteq', 'Chromaphone',
  'Applied Acoustics', 'AudioThing', 'Gong Amp', 'Blue Cat',
  'Dragonfly', 'TAL-', 'HoRNet', 'Kuassa', 'LSP', 'APU', 'Kiive',
  'Thermionic', 'Culture Vulture', 'Rupert Neve', 'Neve', 'BAE', 'Undertone',
  'MPEQ', 'TBProAudio', 'Panorama Audio', 'SideMinder', 'MousePlugins',
  'ChowTape', 'WOctavia', 'Eplex7', 'Nord Modular', 'Dynawide',
  'veles', 'EffeTune', 'Dystopian', 'Pultec', 'Fairchild', 'SSL',
  'Teletronix', 'LA-2A', '1176', 'Urei', 'Studer', 'Ampex', 'Lexicon',
  'EMT', 'Marshall', 'Fender', 'Vox', 'Moog', 'Leslie', 'Hammond',
  'Langevin', 'EQ-251-A', 'EQ-252A', 'True 252', 'Fuse Audio', 'VQP',
  'Iconic Instruments', 'ParametrEQ',
  'PSPaudioware', 'Datamix', 'A567', 'Avedis', 'Passeq', 'Dusk Audio',
  'Sonnox', 'Weiss', 'Plugin Alliance', 'Native Instruments', 'JUCE',
  'Vital Audio', 'Surge XT', 'OD Examer', 'Kushview', 'Toontrack',
  'Ravine DSP', 'Inter::State', 'PatchWork', 'NIH-plug',
  'Applied Acoustics', 'Multiphonics',
  'Metaplugin', 'StudioRack', 'Chainix', 'Remi Blaze', 'dime',
  'time off audio',
  'Arturia', 'Airwindows', 'Audio Modeling', 'SWAM', 'RipplerX',
  'GenericDrum', 'Synth Berry', 'Membrum', 'Physical Audio', 'Kawai',
  "Odin's Box", 'Pianobook', 'Kontakt', 'Eternal Research', 'Demon Box',
  'Rast Sound', 'Flux-Audio', 'MELTDOWN', 'Infamous Duffer',
  'MIRtoolbox', 'Essentia', 'Nest Acoustics', 'Fuser', 'pure:unmask',
  'TheMasker', 'NOVA-2000',
  'AIR Music Technology', 'TubeSynth', 'Knifonium', 'Klerhaim',
  'Cherry Audio', 'Atomika', 'Novachord', 'Buchla', 'Saphira',
  'CombOver', 'runagate', 'Praat', 'Harmonic Disperser',
  'Audio Damage', 'Replicant', 'Sugar Bytes', 'Looperator', 'Sinevibes',
  'Klevgrand', 'SliceShuffler', 'EarthQuaker', 'Arpanoid', 'CataRT',
  'SampleSorter', 'UltraTap', 'ToneCarver', 'Morpheral',
  'Kuroscillators', 'PSP 608', 'Audiority', 'Deleight', 'K-Devices',
  'TTAP', 'Davisynth', 'Ripple Delay', 'Sirial', 'Delay Designer',
  'br.delay.swarm', '4ms', 'Tapographic', 'Autocatalysis',
  'Chiral Audio', 'Dillon Bastan', 'Entanglement', 'Matsumoto',
  'Zeptosecond', 'CA Additive', 'Filterscape', 'SoundGhost', 'Cableguys',
  'Pendulate', 'Droplets', 'Finneganeganegan', 'xoxos', 'DaisySP',
  'VolumeShaper', 'LFOTool', 'Stutter Switch',
  'PanShaper', 'Sound Particles', 'Brightness Panner', 'Energy Panner',
  'Brauer Motion', 'Pivotuner', 'Volkov', 'Entonal', 'Node Audio',
  'Harmor', 'Soniccouture', 'BeepStreet', 'Sound Radix', 'Drum Leveler',
  'MDrumLeveler', 'Oxford Drum Gate', '23DSP', 'PumpComp', 'HARMONICO',
  'Spectral Mass Rebalance', 'ZetaCarinae', 'Overtonium',
  'Kuramoto drone', 'Synchronized Synthesis', 'Rossum', 'BBCut',
  'LiveCut', 'Smart Electronix', 'Sonic Charge', 'Permut8', 'alter.audio',
  'Timetosser', 'slix', 'de la Mancha', 'Chase Bliss', 'Recirculate',
  'Music Thing', 'Workshop Computer', 'MPolySaturator',
  'Modality Machine', 'harmonic-tension-vst3', 'Essentia', 'PARSHL', 'SPEAR',
  'MSpectralPan', 'AudioSourceRE', 'RePAN', 'BLEASS', 'Adaptiverb',
  'Unfiltered Audio', 'iFeature', 'Midipolyphony', "Hit'n'Mix", 'RipX',
  'Yamaha', 'Initial Audio', 'SaschArt', 'dynamicEcho', 'Audiobrain',
  'Lyric Aware Delay', 'DDLY', 'EchoBoy', 'Steven Slate',
  'Addictive Trigger', 'MDrumReplacer', 'Drumagog', 'InTrigger',
  'Acoustica', 'Audio Fill', 'WidthShaper', 'ZeroWidth', 'Raising Jake',
  'SweetWide', 'Xynth', 'Rezonator', 'Conchordal', 'Modality Machine',
  'NUGEN', 'Stereoplacer', 'MStereoSpread'
]

// Who a register may name that is not a product measured against: a
// standard, a paper or its authors, a host, a framework.
export const NOT_PRODUCTS = [
  /^ITU-R/, /DAFx/, /JAES/, /published/, /feedback delay network/,
  /^Rnonlin/, /^JUCE$/, /Cubase/, /^Ableton (Live|Simpler)$/, /^Logic Pro/,
  /^Pro Tools$/, /^HAAQI$/,
  /^dime\[mb\]$/,
  // The authors of a paper are not a product.
  /^Defraene, /,
  // Nor are the formats every plugin here is shipped in.
  /^The VST3 and CLAP formats/
]

const escaped = (name) => name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

// A name as a word of its own, so "Vox" is not found in "voxel" nor
// "SPL" in "SPLIT", and as written, so "spiff" the product is not
// "Spiff" the nickname. A name that ends in a mark ("bx_", "TAL-") is
// the start of a longer one and is found with whatever follows.
const worded = (name) =>
  escaped(name) + (/[A-Za-z0-9]$/.test(name) ? '(?![A-Za-z0-9])' : '')

const finder = (names) => new RegExp(
  `(?<![A-Za-z0-9])(?:${names.map(worded).join('|')})`, 'g')

// The other products `text` names, each once, in the order met.
export const named = (text, names = OTHERS) =>
  [...new Set(text.match(finder(names)) ?? [])]

// A source file less its comments: whole lines of them, which is how
// both languages here are commented. What is left holds the words a
// person can see.
export const spoken = (source) => source.split('\n')
  .filter((line) => !/^\s*(\/\/|\*|\/\*)/.test(line))
  .join('\n')

// The first paragraph of a README that is not a heading or a picture:
// what a release's notes open with.
export const opening = (readme) => readme.split(/\n\s*\n/)
  .map((block) => block.trim())
  .filter((block) => block && !/^[#!]/.test(block))[0] ?? ''

// A section of a document, by its heading: its text to the next
// heading of the same depth.
export const section = (text, heading) =>
  text.split(/^## /m).slice(1)
    .filter((block) => block.split('\n')[0].trim() === heading)
    .map((block) => block.split('\n').slice(1).join('\n'))[0] ?? ''

const read = (file) => (existsSync(file) ? readFileSync(file, 'utf8') : '')

const filesIn = (dir, ending) => (existsSync(dir) ? readdirSync(dir) : [])
  .filter((name) => name.endsWith(ending) && !name.endsWith('.test.js'))
  .map((name) => join(dir, name))

// Everything of a plugin that ships, as [where, text].
export const shipped = (plugin, root = ROOT) => {
  const dir = pluginDir(plugin, root)
  const sources = [...filesIn(join(dir, 'ui'), '.js'),
    ...filesIn(join(dir, 'src'), '.rs')]
  return [
    [`plugins/${plugin}/docs/manual.md`, read(join(dir, 'docs', 'manual.md'))],
    [`plugins/${plugin}/CHANGELOG.md`, read(join(dir, 'CHANGELOG.md'))],
    [`plugins/${plugin}/README.md, its first paragraph`,
      opening(read(join(dir, 'README.md')))],
    [`plugins/${plugin}/NOVELTY.md, "What is new"`,
      section(read(join(dir, 'NOVELTY.md')), 'What is new')],
    ...sources.map((file) =>
      [file.slice(root.length + 1), spoken(read(file))])
  ]
}

// And of the kit.
export const kitShipped = (root = ROOT) => [
  ['kit/CHANGELOG.md', read(join(root, 'kit', 'CHANGELOG.md'))],
  ...[...filesIn(join(root, 'kit', 'ui'), '.js'),
    ...filesIn(join(root, 'kit', 'core', 'src'), '.rs')]
    .map((file) => [file.slice(root.length + 1), spoken(read(file))])
]

// What is wrong with what ships: each place that names another
// product, and which.
export const problems = (texts, names = OTHERS) => texts
  .map(([where, text]) => [where, named(text, names)])
  .filter(([, found]) => found.length)
  .map(([where, found]) =>
    `${where} names ${found.join(', ')}: what ships names no other product`)

// Every `who` in a register, however deep.
export const whos = (sheet) => (Array.isArray(sheet)
  ? sheet.flatMap(whos)
  : sheet && typeof sheet === 'object'
    ? Object.entries(sheet).flatMap(([key, value]) =>
      (key === 'who' && typeof value === 'string' ? [value] : whos(value)))
    : [])

// The leaders a register names that the list would not catch.
export const unlisted = (sheets, names = OTHERS) =>
  [...new Set(sheets.flatMap(whos))]
    .filter((who) => !NOT_PRODUCTS.some((not) => not.test(who)))
    .filter((who) => named(who, names).length === 0)
    .map((who) =>
      `a register names ${who}, which scripts/names.js does not list`)

const json = (file) => (existsSync(file) ? JSON.parse(read(file)) : {})

const main = () => {
  const texts = [...plugins().flatMap((plugin) => shipped(plugin)),
    ...kitShipped()]
  const sheets = [json(join(ROOT, 'kit', 'benchmarks.json')),
    ...plugins().map((plugin) =>
      json(join(pluginDir(plugin), 'benchmark.json')))]
  const wrong = [...problems(texts), ...unlisted(sheets)]
  wrong.forEach((problem) => console.error(`names: ${problem}`))
  if (!wrong.length) {
    console.log(`names: nothing that ships names another product (${
      texts.length} texts read)`)
  }
  return wrong.length ? 1 : 0
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exitCode = main()
}
