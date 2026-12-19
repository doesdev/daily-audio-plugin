# 0011: The store's first client is what a person chose for every editor

2026-12-19

Decision 0010 left the store with nothing using it and named the
next steps: the setup carries the library, then a first client,
"most likely a person's presets and defaults". The setup now carries
it. This is which client went first, and why it is not the one that
was named.

## What was weighed

- **Defaults.** Where a new instance starts
  (`kit/core/src/defaults.rs`). They are read when a plugin is made,
  which is also when a host scans it. A store there means loading a
  library and opening a database inside every host's scanner, for
  every plugin, before the store has run in a single real host. A
  plugin that fails a scan is gone from a person's host; nothing the
  store gives defaults is worth that risk yet.
- **Presets.** A person's own work, in files they can back up and
  send (`kit/webui/src/presets.rs`). Moving them into the store makes
  the store the one place they are, which decision 0010 rules out to
  begin with ("nothing in it that cannot be made again"). Keeping
  them in both makes two truths to keep in step, which is the kind of
  failure the store is meant to end.
- **What a person chose for every editor.** The theme, how much a
  page shows, how meters fall and the like. The page has always kept
  these in the webview's own storage, which is one for each host
  program (`kit/webui/src/panel.rs`, `data_dir`): chosen in one host,
  they were not chosen in the next, and an editor already open did
  not follow one beside it until it was opened again. They are a
  word or two each, belong to no project, and a lost one is picked
  again in a click.

## Decided

The third. It is the least to lose and the most plainly shared: it
uses the whole road (the library found and loaded in a real host,
one file opened by several plugins and several hosts, the counter
that says another opener wrote) and puts nothing on it that matters.

- **Only while an editor is open.** Nothing touches the store when a
  plugin is made, scanned or playing.
- **On a thread of the editor's own.** A call may wait on the disk or
  on another opener, and the host's own thread draws every window it
  has. The thread is waited for when the editor closes, since it
  runs the plugin's code and the host may unload the plugin next.
- **The page still keeps its own copy.** It starts from that, as it
  always has, so nothing flickers while the store is found, and a
  plugin with no store behaves as it did.
- **The store's word wins, and the first editor to open brings what
  it had.** A choice the store has never been told is sent by the
  first page that has one, so nobody starts again when the store
  arrives. A setting still as it ships is not sent: it was not
  chosen, and sending it could undo a choice made in another host.
- **Each choice under its own name.** One editor may be older than
  another. A choice an older page does not offer is left alone, not
  written over.

## What this gives up

- The first host a person opens after the store arrives decides,
  where two hosts had been set differently.
- A thread for each open editor, asleep but for four looks a second.
- Presets and defaults stay loose files, with the faults they have
  (a preset is written in place, not beside and moved over; a
  default said for all is taken out of each plugin's file one file
  at a time).

## Next

Run it in a host. Then what plugins share while they run, and
presets once the store has earned holding a person's work.
