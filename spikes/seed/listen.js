// Makes target/listen.html of what `run.sh` rendered, to hear one
// against another: `node listen.js`. Every clip is brought to one
// loudness, so that louder is not taken for better.
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'

const HEARD = 'target/heard'
const LOUD = 0.1
const MOST = 0.98
const HEADER = 44

const SOUNDS = [
  ['glass', 'Glass', 'made here'],
  ['snare', 'Snare', 'made here'],
  ['wood', 'Wood block', 'made here'],
  ['voice', 'Ah to ee', 'made here'],
  ['guitar', 'Guitar string', 'recording'],
  ['sung', 'Sung note', 'recording'],
  ['mouth-snare', 'Snare by mouth', 'recording'],
  ['mouth-kick', 'Kick by mouth', 'recording'],
  ['ding', 'Computer ding', 'recording']
]

const WAYS = [
  ['The sound', (name) => `0-sound-${name}`],
  ['Rung: drops ring as it', (name) => `2-cast-${name}`],
  ['Slices: drops play it', (name) => `2-slice-${name}`],
  ['Glass struck by it', (name) => `3-struck-glass-by-${name}`],
  ['Fall In, its pitches', (name) => `4-fall-in-${name}`]
]

const mono = (file) => {
  const bytes = readFileSync(file)
  const channels = bytes.readUInt16LE(22)
  const frames = (bytes.length - HEADER) / 2 / channels
  const at = (i, ch) => bytes.readInt16LE(HEADER + 2 * (i * channels + ch)) / 32768

  return Float32Array.from({ length: frames }, (_, i) =>
    channels === 1 ? at(i, 0) : (at(i, 0) + at(i, 1)) / 2)
}

const packed = (x) => {
  const mean = Math.sqrt(x.reduce((sum, v) => sum + v * v, 0) / x.length)
  const peak = x.reduce((most, v) => Math.max(most, Math.abs(v)), 1e-9)
  const gain = Math.min(LOUD / Math.max(mean, 1e-9), MOST / peak)
  const out = Buffer.alloc(44 + x.length * 2)
  out.write('RIFF', 0)
  out.writeUInt32LE(36 + x.length * 2, 4)
  out.write('WAVEfmt ', 8)
  out.writeUInt32LE(16, 16)
  out.writeUInt16LE(1, 20)
  out.writeUInt16LE(1, 22)
  out.writeUInt32LE(48000, 24)
  out.writeUInt32LE(96000, 28)
  out.writeUInt16LE(2, 32)
  out.writeUInt16LE(16, 34)
  out.write('data', 36)
  out.writeUInt32LE(x.length * 2, 40)
  x.forEach((v, i) => out.writeInt16LE(Math.round(v * gain * 32767), 44 + i * 2))

  return `data:audio/wav;base64,${out.toString('base64')}`
}

const has = new Set(readdirSync(HEARD))
const clip = (name, said) => has.has(`${name}.wav`)
  ? `<button data-clip="${packed(mono(`${HEARD}/${name}.wav`))}"
      aria-label="Play ${said}">Play</button>`
  : ''

const rows = SOUNDS
  .filter(([name]) => has.has(`0-sound-${name}.wav`))
  .map(([name, title, from]) => `<tr><th scope="row">${title}
    <small>${from}</small></th>${WAYS.map(([way, file]) =>
      `<td>${clip(file(name), `${title}, ${way}`)}</td>`).join('')}</tr>`)
  .join('\n')

writeFileSync('target/listen.html', `<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width">
<title>Drip Feed with a sound in it</title>
<style>
  :root { color-scheme: light dark; --ink: light-dark(#23232a, #e4e4ea);
    --soft: light-dark(#6a6a76, #9a9aa8); --line: light-dark(#dcdce2, #34343e);
    --on: light-dark(#7044c8, #a583f0); }
  body { font: 15px/1.5 system-ui, sans-serif; color: var(--ink);
    background: light-dark(#f7f7f9, #1a1a20); max-width: 940px;
    margin: 32px auto; padding: 0 16px; }
  h1 { font-size: 22px; margin: 0 0 4px }
  p { color: var(--soft); max-width: 66ch; margin: 4px 0 20px }
  .wide { overflow-x: auto }
  table { border-collapse: collapse; width: 100%; min-width: 700px }
  th, td { text-align: left; padding: 8px 10px 8px 0; font-weight: 500;
    border-bottom: 1px solid var(--line); vertical-align: middle }
  thead th { color: var(--soft); font-size: 13px; vertical-align: bottom }
  small { display: block; color: var(--soft); font-weight: 400 }
  button { font: inherit; color: inherit; background: none; cursor: pointer;
    border: 1px solid var(--line); border-radius: 6px; padding: 5px 14px }
  button:hover { border-color: var(--soft) }
  button:focus-visible { outline: 2px solid var(--on); outline-offset: 2px }
  button.on { border-color: var(--on); color: var(--on) }
</style></head><body>
<h1>Drip Feed with a sound in it</h1>
<p>The same three keys at the plugin's opening settings each time, and the
same drops at the same moments. Only the sound brought in changes. All are
brought near one loudness, in one channel.</p>
<p>${clip('1-plain', 'Drip Feed as it ships')} Drip Feed as it ships &nbsp;
${clip('4-fall-in-shipped-bar', 'Fall In as it ships')} Fall In as it ships</p>
<div class="wide"><table><thead><tr><th></th>${WAYS.map(([way]) =>
  `<th scope="col">${way}</th>`).join('')}</tr></thead>
<tbody>${rows}</tbody></table></div>
<script>
  const audio = new Audio()
  let on = null
  const stop = () => {
    audio.pause()
    if (on) { on.classList.remove('on'); on.textContent = 'Play' }
    on = null
  }
  audio.addEventListener('ended', stop)
  document.addEventListener('click', ({ target }) => {
    if (!target.dataset.clip) return
    const same = target === on
    stop()
    if (same) return
    on = target
    on.classList.add('on')
    on.textContent = 'Stop'
    audio.src = on.dataset.clip
    audio.play()
  })
</script></body></html>
`)
