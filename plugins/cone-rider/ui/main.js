// Cone Rider's editor. The glass shows the cone. On the left, the cone
// itself in profile, facing the listener on the right: dashed where it
// rests, solid where the middle has thrown it now, its travel marked
// either side. On the right, how far each note moves it: a mass on a
// spring, so the notes below its resonance throw it all the way and
// those above barely move it, and the suspension stops it at the end
// of its travel. What a bass bends the sides by is said above that.

import {
  mount, glass, header, stage, meter, picture, sheet, values, value, choice,
  foot, h, column, listen, levelled, follows
} from './kit/kit.js'
import { MOST_THROW, centsAt, qOf, reachAt, travel } from './cone.js'

// Holding one of these turns the cone and its curve purple: each
// shapes how far the cone goes.
const CONE = ['push', 'cone', 'damping', 'gain_in']
// And this the travel marks and the bend that is named.
const THROW = ['throw']

// The notes across the curve, and the size of note it is drawn for:
// a bass at -12 dB.
const LOW = 20
const HIGH = 2000
const SIZE = 0.25
// The note whose bend is named.
const BASS = 50

const fontOf = () =>
  getComputedStyle(document.body).fontFamily || 'sans-serif'

const gain = (db) => 10 ** (db / 20)

// Where the cone is now, -1 to 1: worked out from the sound itself
// while it runs, or from the travel meter when the sidechain moves it
// (the page is not sent the other track) or nothing is playing.
const coneNow = (ui, signal) => {
  const { cone, damping, push, gain_in: gainIn, key } = ui.p
  if (key.plain || !signal?.input.length) return ui.m.travel.value * 2 - 1
  const pushed = signal.input.map((x) => x * gain(gainIn.plain))
  const at = travel(pushed, signal.rate, cone.plain,
    qOf(damping.plain / 100), gain(push.plain))
  return at[at.length - 1]
}

const draw = (ui) => (pen) => {
  const { ctx, width, height } = pen
  const font = fontOf()
  const mid = height / 2
  const touched = pen.touched
  const coneInk = CONE.includes(touched) ? pen.accent : pen.ink
  const throwInk = THROW.includes(touched) ? pen.accent : pen.soft
  ctx.lineJoin = 'round'
  ctx.lineCap = 'round'

  // ---- the cone, on the left
  const left = Math.min(width * 0.36, height * 1.1)
  // Room above the rim for the label and the travel marks, and
  // below it for how far the cone has been.
  const rim = Math.max(12, Math.min(height / 2 - 40, left * 0.45))
  const restX = left * 0.6
  const depth = rim * 0.6
  const most = left * 0.2
  const throwCm = ui.p.throw.plain
  const span = most * Math.sqrt(throwCm / MOST_THROW)
  const at = Math.max(-1, Math.min(1, coneNow(ui, pen.signal)))
  const reach = Math.min(1, ui.m.reach.value)

  // The frame, which does not move: the magnet behind the coil and
  // the basket out to where the surround is held.
  const coilX = restX - depth
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 2
  ctx.strokeRect(coilX - 30, mid - rim * 0.28, 20, rim * 0.56)
  ctx.beginPath()
  ctx.moveTo(coilX - 10, mid - rim * 0.28)
  ctx.lineTo(restX, mid - rim - 10)
  ctx.moveTo(coilX - 10, mid + rim * 0.28)
  ctx.lineTo(restX, mid + rim + 10)
  ctx.stroke()

  // Its travel, either side of the rim at rest.
  ctx.strokeStyle = throwInk
  ctx.lineWidth = 1.5
  ctx.beginPath()
  ;[-1, 1].forEach((side) => {
    const x = restX + side * span + 0.5
    ctx.moveTo(x, mid - rim - 22)
    ctx.lineTo(x, mid - rim - 14)
    ctx.moveTo(x, mid + rim + 14)
    ctx.lineTo(x, mid + rim + 22)
  })
  ctx.stroke()
  ctx.fillStyle = throwInk
  ctx.font = `12px ${font}`
  const told = `${throwCm.toFixed(2)} cm either way`
  ctx.fillText(told, Math.max(2, restX - ctx.measureText(told).width / 2),
    mid - rim - 27)

  // The moving part: the coil, the cone out to its rim, the dust cap,
  // and the surround that holds the rim to the frame.
  const cone = (shift) => {
    const x = restX + shift
    ctx.beginPath()
    ctx.moveTo(coilX + shift, mid - rim * 0.16)
    ctx.lineTo(x, mid - rim)
    ctx.moveTo(coilX + shift, mid + rim * 0.16)
    ctx.lineTo(x, mid + rim)
    ctx.moveTo(coilX + shift, mid - rim * 0.16)
    ctx.lineTo(coilX + shift, mid + rim * 0.16)
    ctx.stroke()
    ctx.beginPath()
    ctx.arc(coilX + shift + rim * 0.12, mid, rim * 0.2,
      -Math.PI / 2.4, Math.PI / 2.4)
    ctx.stroke()
    ctx.beginPath()
    ctx.moveTo(x, mid - rim)
    ctx.quadraticCurveTo(x + 8, mid - rim - 6, restX, mid - rim - 10)
    ctx.moveTo(x, mid + rim)
    ctx.quadraticCurveTo(x + 8, mid + rim + 6, restX, mid + rim + 10)
    ctx.stroke()
  }
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 5])
  cone(0)
  ctx.setLineDash([])
  ctx.strokeStyle = coneInk
  ctx.lineWidth = 2.5
  cone(at * span)

  // ---- how far each note moves it, on the right
  const x0 = left + 24
  const x1 = width - 12
  const top = 40
  const bottom = height - 30
  if (x1 - x0 < 60) return
  const x = (hz) => x0 + Math.log(hz / LOW) / Math.log(HIGH / LOW) * (x1 - x0)
  const y = (v) => bottom - Math.min(v, 1.12) / 1.12 * (bottom - top)
  const notes = Array.from({ length: 121 },
    (_, i) => LOW * (HIGH / LOW) ** (i / 120))
  const { cone: hz, damping, push } = ui.p
  const q = qOf(damping.plain / 100)
  const pushed = gain(push.plain) * gain(ui.p.gain_in.plain)
  // With nothing to stop it the cone would go as far as the curve
  // under the suspension's tanh says.
  const unstopped = (f) => Math.atanh(Math.min(
    reachAt(f, SIZE, hz.plain, q, pushed), 1 - 1e-9))
  const stopped = (f) => reachAt(f, SIZE, hz.plain, q, pushed)
  const path = (v) => {
    ctx.beginPath()
    notes.forEach((f, i) => (i ? ctx.lineTo : ctx.moveTo)
      .call(ctx, x(f), y(v(f))))
    ctx.stroke()
  }

  // The floor, the end of the travel, and the decades of the notes.
  ctx.strokeStyle = pen.line
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(x0, bottom + 0.5)
  ctx.lineTo(x1, bottom + 0.5)
  ctx.moveTo(x0, y(1) + 0.5)
  ctx.lineTo(x1, y(1) + 0.5)
  ;[100, 1000].forEach((f) => {
    ctx.moveTo(x(f) + 0.5, bottom)
    ctx.lineTo(x(f) + 0.5, bottom + 5)
  })
  ctx.stroke()
  ctx.fillStyle = pen.soft
  ctx.font = `12px ${font}`
  ;[[LOW, '20 Hz'], [200, '200 Hz'], [HIGH, '2 kHz']].forEach(([f, said]) => {
    const w = ctx.measureText(said).width
    const at = Math.min(Math.max(x(f) - w / 2, x0), x1 - w)
    ctx.fillText(said, at, bottom + 18)
  })
  ctx.fillText('End of travel', x1 - ctx.measureText('End of travel').width,
    y(1) - 6)

  // How far the cone has gone lately, across the curve.
  if (reach > 0.001) {
    ctx.strokeStyle = pen.soft
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(x0, Math.round(y(reach)) + 0.5)
    ctx.lineTo(x1, Math.round(y(reach)) + 0.5)
    ctx.stroke()
    ctx.fillStyle = pen.soft
    ctx.font = `12px ${font}`
    // At the right, where the notes are high and the curve is low.
    const lately = 'Lately'
    const above = y(reach) - y(1) > 26
    ctx.fillText(lately, x1 - ctx.measureText(lately).width,
      above ? y(reach) - 5 : y(reach) + 15)
  }

  // Dashed, how far the push would throw it with nothing to stop it;
  // solid, how far it goes.
  ctx.strokeStyle = pen.soft
  ctx.lineWidth = 1.5
  ctx.setLineDash([2, 5])
  ctx.save()
  ctx.beginPath()
  ctx.rect(x0, top - 6, x1 - x0, bottom - top + 6)
  ctx.clip()
  path(unstopped)
  ctx.restore()
  ctx.setLineDash([])
  ctx.strokeStyle = coneInk
  ctx.lineWidth = 3
  path(stopped)

  // What a bass note bends the riders by, at the top of the curve:
  // drawn smaller to fit its room, never past it.
  const cents = centsAt(BASS, throwCm, stopped(BASS))
  const whose = ui.p.rides.plain ? 'the sound' : 'the sides'
  const said = `A ${BASS} Hz bass at -12 dB bends ${whose} ` +
    `${cents.toFixed(0)} cents either way`
  ctx.fillStyle = THROW.includes(touched) || CONE.includes(touched)
    ? pen.accent
    : pen.ink
  ctx.font = `500 13px ${font}`
  const fits = Math.min(1, (x1 - x0) / ctx.measureText(said).width)
  ctx.font = `500 ${Math.max(9, 13 * fits).toFixed(1)}px ${font}`
  ctx.fillText(said, x0, top - 16, x1 - x0)
}

const PRESETS = [
  {
    name: 'Halo on the bass',
    tags: ['Bass'],
    values: { throw: 2, push: 0, cone: 80 }
  },
  {
    name: 'Seasick pads',
    tags: ['Pads', 'Slow'],
    values: { throw: 8, push: 6, cone: 50, damping: 40 }
  },
  {
    name: 'Ringing woofer',
    tags: ['Bass', 'Strong'],
    values: { throw: 5, push: 3, cone: 45, damping: 5 }
  },
  {
    name: 'One speaker for all',
    tags: ['Mix'],
    values: { rides: 'Both', throw: 3, push: 0, cone: 70 }
  }
]

// The note under the name says what is riding whose cone.
const riding = (ui) => {
  const note = h('span')
  const show = () => {
    const whose = ui.p.key.plain ? 'the sidechain\'s' : 'the middle\'s'
    const who = ui.p.rides.plain ? 'Both halves ride' : 'The sides ride'
    note.textContent = `${who} ${whose} cone`
  }
  ui.p.rides.on(show)
  ui.p.key.on(show)
  show()
  return note
}

mount((ui) => [
  glass(
    header(ui, { note: riding(ui) }),
    stage(
      column(
        listen(ui.p.listen, { ui }),
        levelled(ui,
          meter(ui.m.input, { title: 'In' }),
          meter(ui.m.level, { title: 'Out' }))),
      picture(ui, draw(ui), {
        label: 'The cone in profile, dashed at rest and solid where it is ' +
          'now, its travel marked; and how far each note moves it, dashed ' +
          'with nothing to stop it, solid as the suspension stops it. ' +
          'Drag across for Cone, up for Push',
        drag: { x: ui.p.cone, y: ui.p.push }
      }))),
  sheet(
    values(
      value(ui.p.throw, { ui }),
      value(ui.p.push, { ui, bipolar: true }),
      value(ui.p.cone, { ui }),
      value(ui.p.damping, { ui }),
      value(ui.p.mix, { ui }),
      value(ui.p.balance, { ui, bipolar: true })),
    foot(ui, choice(ui.p.rides, { ui }), follows(ui)))
], { presets: PRESETS })
