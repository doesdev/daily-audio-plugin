// A sound file read by the page (`sound-file.js`): what is worked out of
// one, and that an AIFF is read as any other.

import test from 'mvt'
import {
  RATE, isSound, nameOf, packed, readAiff, startOf
} from './sound-file.js'

test('all of a file is taken, and of a longer one its start', (assert) => {
  const short = [Float32Array.from({ length: 100 }, () => 0.5)]
  assert.is(startOf(short, 1), short)
  // Half a second of nothing, and then a sound, on the right first.
  const late = [RATE / 2, RATE / 2 - 48].map((at) =>
    Float32Array.from({ length: 2 * RATE }, (_, i) => i < at ? 0 : 0.5))
  const start = startOf(late, 1)
  assert.deepEqual(start.map(({ length }) => length), [RATE, RATE])
  assert.deepEqual(start.map((x) => x.findIndex((v) => v > 0)), [144, 96])
})

test('a sound is known by its kind or its name', (assert) => {
  const cases = [
    [{ name: 'Hall.WAV' }, true], [{ name: 'a', type: 'audio/flac' }, true],
    [{ name: 'plate.aif' }, true], [{ name: 'My preset.json' }, false], [{}, false]
  ]
  cases.forEach(([file, want]) => assert.is(isSound(file), want, file.name))
  assert.deepEqual(['Hall 1.wav', 'v1.2 x.aiff', 'plain'].map(nameOf),
    ['Hall 1', 'v1.2 x', 'plain'])
})

test('what is sent is 16 bits a sample, one of each channel in turn', (assert) => {
  const few = [[0.5, -0.25], [0, 0.125]].map((x) => Float32Array.from(x))
  const bytes = Buffer.from(packed(few), 'base64')

  assert.deepEqual([0, 2, 4, 6].map((at) => bytes.readInt16LE(at)),
    [32767, 0, -16383, 8192])
  const long = [new Float32Array(RATE), new Float32Array(RATE)]
  assert.is(Buffer.from(packed(long), 'base64').length, 4 * RATE)
})

// An AIFF of two channels, 16 bits a sample, at `rate` in whole hertz.
const aiff = (rows, { kind = 'AIFF', packing, rate = 44100 } = {}) => {
  const data = Buffer.alloc(8 + rows.length * 4)
  const put = packing === 'sowt' ? 'writeInt16LE' : 'writeInt16BE'
  rows.forEach(([l, r], i) => {
    data[put](l, 8 + 4 * i)
    data[put](r, 10 + 4 * i)
  })
  const form = Buffer.alloc(packing ? 24 : 18)
  form.writeUInt16BE(2, 0)
  form.writeUInt32BE(rows.length, 2)
  form.writeUInt16BE(16, 6)
  const power = Math.floor(Math.log2(rate))
  form.writeUInt16BE(16383 + power, 8)
  form.writeUInt32BE(rate * 2 ** (31 - power), 10)
  if (packing) form.write(packing, 18, 'latin1')
  const chunk = (name, body) => {
    const head = Buffer.alloc(8)
    head.write(name, 0, 'latin1')
    head.writeUInt32BE(body.length, 4)
    return Buffer.concat([head, body])
  }
  const whole = Buffer.concat([
    Buffer.from(kind, 'latin1'), chunk('COMM', form), chunk('SSND', data)
  ])
  return new Uint8Array(chunk('FORM', whole)).buffer
}

test('an AIFF is read, either way round, and one packed is left', (assert) => {
  const rows = [[16384, -16384], [8192, 0]]
  const want = [[0.5, 0.25], [-0.5, 0]]
  const cases = [
    ['as it is', {}], ['as Logic writes it', { kind: 'AIFC', packing: 'sowt' }],
    ['at 96 kHz', { rate: 96000 }]
  ]

  cases.forEach(([name, how]) => {
    const { rate, channels } = readAiff(aiff(rows, how))
    assert.is(rate, how.rate ?? 44100, name)
    assert.deepEqual(channels.map((x) => [...x]), want, name)
  })
  assert.is(readAiff(aiff(rows, { kind: 'AIFC', packing: 'ima4' })), null)
  assert.is(readAiff(new ArrayBuffer(4)), null)
  assert.is(readAiff(new Uint8Array(200).buffer), null)
  // Cut short, it is what there is of it.
  const cut = aiff(rows).slice(0, -4)
  assert.is(readAiff(cut).channels[0].length, 1)
})
