// What Switchgear's page works out for itself, to draw: the shape one
// strike draws at the settings as they are, and what the Inrush meter
// reads of a lean. Each is held to the sound by a test in
// tests/sound.rs with the same numbers as ui/test.js.

// As src/lib.rs has it: how long a strike's rise takes to be weighed
// against the level, in ms. A strike's push is this shape.
export const WEIGH_MS = 3

// How long the push lasts, in ms: the rise is weighed out by the time
// it ends, and after that the lean only relaxes.
export const PUSH_MS = 16

// The whole push one standard strike adds at Inrush all the way, on
// the meter's own scale. It is calibrated to the meter's peak for one
// standard hit, which tests/sound.rs pins: the model's peak is within
// one part in two hundred of it at the default Settle.
export const TOTAL_PUSH = 0.305

// As kit_dsp has it: the furthest a core can be leaned from outside.
// A meter reading is a lean over this, so one is the furthest.
export const MOST_LEAN = 1.5

// How often the page hears a meter reading, in ms: the editor's tick,
// as kit/webui/src/panel.rs has it.
export const TICK_MS = 33

// The readings of the last `settle` ms, as points of [milliseconds
// from the window's left, reading], the newest at `settle`: the lean
// the core has really held, on the same scale of time as the strike
// the model draws, so a millisecond is as wide for one as the other.
export const lately = (readings, settle) => {
  const shown = readings.slice(-(Math.floor(settle / TICK_MS) + 1))
  return shown.map((reading, i) =>
    [settle - (shown.length - 1 - i) * TICK_MS, reading])
}

const LN1000 = Math.log(1000)

const clamp = (x, lo, hi) => Math.min(hi, Math.max(lo, x))

// As src/lib.rs has it: what a meter reading of `lean` stands for,
// nought with the core upright and one at the furthest it can lean.
export const inrushFraction = (lean) => clamp(lean / MOST_LEAN, 0, 1)

// The shape one standard strike draws at these settings, as points of
// [milliseconds, reading]: the push arrives as a rise weighed over
// WEIGH_MS and lasts PUSH_MS, and from there the reading relaxes away,
// a thousandth of itself over Settle. The readings are what the meter
// reads, on the picture's own scale from nought to one.
export const strike = ({ inrush, settle }) => {
  const total = TOTAL_PUSH * inrush / 100
  const steps = 600
  const dt = PUSH_MS / steps
  const relax = Math.exp(-dt / (settle / LN1000))
  const shape = []
  let area = 0
  for (let i = 0; i < steps; i++) {
    const part = Math.exp(-(i + 0.5) * dt / WEIGH_MS)
    shape.push(part)
    area += part
  }
  const scale = total / area
  const points = [[0, 0]]
  let lean = 0
  for (let i = 0; i < steps; i++) {
    lean = (lean + shape[i] * scale) * relax
    points.push([(i + 1) * dt, lean])
  }
  // Past the push the reading is pure relaxation, and that is exact.
  const end = points[points.length - 1][1]
  const rest = Math.max(0, settle - PUSH_MS)
  for (let i = 1; i <= 48; i++) {
    const t = rest * i / 48
    points.push([PUSH_MS + t, end * Math.exp(-LN1000 * t / settle)])
  }
  return points
}
