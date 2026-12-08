import test from 'mvt'
import { join } from 'node:path'
import { BEDS, DRUMS, decode, flags, plan } from './played-sounds.js'

test('every set is a bed and the drum, in a folder of its own', (assert) => {
  const made = plan('from', 'to')
  assert.is(made.length, BEDS.length * 2)
  BEDS.forEach((bed, i) => {
    const [[rest, restDir], [drums, drumsDir]] = made.slice(i * 2, i * 2 + 2)
    const dir = join('to', bed.name)
    assert.is(restDir, dir)
    assert.is(drumsDir, dir)
    assert.is(rest.at(-1), join(dir, 'rest.f32'))
    assert.is(drums.at(-1), join(dir, 'drums.f32'))
    assert.truthy(rest.includes(join('from', 'audio', bed.file)))
    assert.truthy(drums.includes(join('from', 'audio', DRUMS.file)))
  })
})

test('a file is read as one side at 48 kHz in raw floats', (assert) => {
  const args = decode('in.ogg', 5, 'out.f32')
  const after = (flag) => args[args.indexOf(flag) + 1]
  assert.is(after('-ac'), '1')
  assert.is(after('-ar'), '48000')
  assert.is(after('-f'), 'f32le')
  assert.is(after('-ss'), '5')
  assert.is(after('-i'), 'in.ogg')
})

test('nothing marked non-commercial is taken', (assert) => {
  const credits = [DRUMS, ...BEDS].map((sound) => sound.credit)
  credits.forEach((credit) => {
    assert.truthy(/CC BY 4\.0$|public domain$/.test(credit), credit)
  })
})

test('the flags are read in either order', (assert) => {
  const cases = [
    [['--from', 'a', '--to', 'b'], { from: 'a', to: 'b' }],
    [['--to', 'b', '--from', 'a'], { from: 'a', to: 'b' }],
    [['--to', 'b'], { from: undefined, to: 'b' }]
  ]
  cases.forEach(([argv, want]) => assert.deepEqual(flags(argv), want))
})
