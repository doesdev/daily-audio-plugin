// The setup's window. It draws what the setup tells it and says what
// was clicked; every word in the list and on the button comes from
// the setup (setup/src/view.rs), so there is one place that decides
// what will happen.
//
// To the setup:   { do: 'ready' | 'plan' | 'apply' | 'folder' | 'close',
//                   ticked: [id], system: bool }
// From the setup: dap.told({ kind: 'state' | 'done', ... })

const el = (tag, props = {}, kids = []) => {
  const node = Object.assign(document.createElement(tag), props)
  kids.forEach((kid) => node.append(kid))
  return node
}

// One plugin's line in the list.
export const rowOf = (row, onTick) => {
  const box = el('input', { type: 'checkbox', checked: row.ticked })
  box.addEventListener('change', () => onTick(row.id, box.checked))
  const acts = /^Will (install|update)/.test(row.will)
  const tone = row.alarm ? ' alarm' : (acts ? ' acts' : '')
  return el('label', { className: 'row' }, [
    box,
    el('span', { className: 'what' }, [
      el('div', { className: 'name', textContent: row.name }),
      el('div', {
        className: 'soft about',
        textContent: row.about,
        title: row.about
      })
    ]),
    el('span', { className: 'state' }, [
      el('div', { className: 'version', textContent: row.version }),
      el('div', { className: `will${tone}`, textContent: row.will })
    ])
  ])
}

// One plugin's line on the last screen.
export const outcomeOf = (row) => el('div', { className: 'row' }, [
  el('span', { className: 'what' }, [
    el('div', { className: 'name', textContent: row.name }),
    ...(row.why
      ? [el('div', { className: 'soft alarm why', textContent: row.why })]
      : [])
  ]),
  el('span', {
    className: `state version${row.why ? ' alarm' : ''}`,
    textContent: row.said
  })
])

// The ticked ids after one box changes.
export const ticking = (rows, id, on) => rows
  .filter((row) => (row.id === id ? on : row.ticked))
  .map((row) => row.id)

const madeSays = (made) => {
  const day = new Date(`${made}T12:00:00`)
  const said = Number.isNaN(day.getTime())
    ? made
    : day.toLocaleDateString('en-GB', {
      day: 'numeric', month: 'long', year: 'numeric'
    })
  return `Setup, ${said}. A new plugin every day, on one kit.`
}

export const start = (doc, send) => {
  const find = (id) => doc.getElementById(id)
  let rows = []
  const say = (what, ticked = rows.filter((r) => r.ticked).map((r) => r.id)) =>
    send({ do: what, ticked, system: find('system').checked })

  const showState = (state) => {
    rows = state.rows
    find('made').textContent = madeSays(state.made)
    find('rows').replaceChildren(...rows.map((row) => rowOf(
      row, (id, on) => say('plan', ticking(rows, id, on))
    )))
    find('system').checked = state.system
    find('go').textContent = state.button ?? 'Nothing to do'
    find('go').disabled = !state.button
  }

  const showDone = (done) => {
    find('title').textContent = done.title
    find('outcomes').replaceChildren(...done.rows.map(outcomeOf))
    find('where').textContent =
      `Put in ${done.folders.vst3} and ${done.folders.clap}. To change ` +
      'or remove any of these later, open Daily Audio Plugin from ' +
      'Installed apps or the Start menu.'
    find('choose').hidden = true
    find('done').hidden = false
    find('title').focus()
  }

  find('all').addEventListener('click', () =>
    say('plan', rows.map((row) => row.id)))
  find('none').addEventListener('click', () => say('plan', []))
  find('system').addEventListener('change', () => say('plan'))
  find('go').addEventListener('click', () => {
    find('go').disabled = true
    find('go').textContent = 'Working'
    say('apply')
  })
  find('cancel').addEventListener('click', () => say('close'))
  find('close').addEventListener('click', () => say('close'))
  find('folder').addEventListener('click', () => say('folder'))

  return (msg) => (msg.kind === 'done' ? showDone(msg) : showState(msg))
}

if (typeof window !== 'undefined' && window.document) {
  const told = start(document, (msg) =>
    window.ipc?.postMessage(JSON.stringify(msg)))
  window.dap = { told }
  window.ipc?.postMessage(JSON.stringify({ do: 'ready' }))
}
