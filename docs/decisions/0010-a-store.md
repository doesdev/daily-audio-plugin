# 0010: A store every plugin shares, on SQLite, in a library of its own

2026-12-19

The owner, as wispidi's move onto the kit was looked at: state is
where both the kit and wispidi are most likely to fail as they grow,
text and JSON are friendly but limiting, and a database, perhaps one
store shared by every plugin of ours, would let plugins work together
in ways a host does not offer. He favoured Turso and asked that it be
weighed, not taken on his word.

## What was weighed

Three kinds of state were being spoken of as one, and they have
different homes.

- **A project's own.** What a host saves with a project and hands
  back. It has to stay bytes the host holds, or saving a copy,
  duplicating a track, a template and a project sent to another
  machine all break. No store replaces it. The kit's saved state is
  settings only today (`docs/kit.md`, "What the kit does not do
  yet"); giving a plugin more than its settings to save is its own
  piece of work and is not this.
- **A person's library.** Presets, defaults, what was learned of a
  voice, takes: theirs, on this machine, across projects. Loose files
  today (`kit/core/src/defaults.rs`, `kit/webui/src/presets.rs`).
- **What plugins share while they run.** The kit's link carries a
  setting's moves between instances over the machine's own network
  (`kit/core/src/link.rs`) and keeps nothing.

The second and third are what a store is for.

## What was measured

Two spikes in wispidi's repository, which is private; their figures
are repeated here so this stands alone.

The same small store was built on Turso 0.8.4 and on SQLite, each
into two plugin-shaped libraries, and one file was opened three ways.

| | SQLite | Turso | Turso, experimental multi-process |
|---|---|---|---|
| Linux, two libraries in one process | loses writes | diverges with no error | all kept |
| Linux, one engine, two connections | all kept | all kept | all kept |
| Linux, two processes | all kept | second refused | all kept |
| Windows, two libraries in one process | all kept | second refused | will not open |
| Windows, one engine, two connections | all kept | all kept | will not open |
| Windows, two processes | all kept | second refused | will not open |

| | SQLite | Turso |
|---|---|---|
| Crates | 17 | 207 |
| Library, release | 2.0 to 2.4 MB | 17 to 19 MB |
| Cold build, two cores, Windows | 1 min 3 s | 11 min 29 s |
| One write, disk pushed alike | 13 to 155 us | 22 to 194 us |
| 2000 rows in one transaction | 4 to 14 ms | 20 to 40 ms |
| "Has anything changed" | `PRAGMA data_version` | nothing |

Killed ten times in the middle of writing, neither left a transaction
half written or a file that would not open, on either system.

## Decided

1. **One engine a process, in a library of its own.** A copy of the
   engine in every plugin is what failed: on Linux, and so on a Mac,
   two copies of SQLite in one process cannot see each other's locks
   and lose writes, and two copies of Turso do not notice each other
   at all. One library that every plugin loads is safe on every
   system for both engines. It also keeps one schema in one place and
   lets the engine change without the plugins knowing. The owner: "the
   shared lib makes sense for sure".
2. **SQLite.** On Windows, which is all that ships, it does
   everything asked in every arrangement, and Turso cannot share a
   file between processes there at all, its experimental mode
   included. The owner leaned to SQLite on build and call times; the
   times turned out near enough alike that they do not decide it, and
   Windows does. Turso reads SQLite's file, so the engine can be
   changed behind the front if its sharing reaches Windows and stops
   being experimental.
3. **A front with a number.** Plain numbers and bytes cross it. A
   function is never changed or taken away once shipped; the number
   goes up only if one must change its meaning, and a plugin that
   finds another number stands back and goes on without the store.
4. **A plugin works without it.** The library is put in place by the
   setup. A plugin copied in by hand has none, is told so, and does
   whatever it does alone.
5. **Nothing in it that cannot be made again, to begin with.** The
   file is one more thing that can go wrong on a person's machine,
   and the best known database of this kind in the trade is cured by
   deleting it (`kit/benchmarks.json`, `a-shared-store`). What goes
   in first is what a rescan or a person's own files can restore.
6. **Never the audio thread.** Every call may wait on the disk or on
   another opener.

## Its first form

`kit/store` is the library (`dap_store`), `kit/store-client` the
plugin's way to it. One table: a value of bytes under a scope and a
key, with who put it and when. Several values go in together or not
at all. A counter says cheaply whether another opener has changed
anything. A schema has a number and steps that bring an older file up
to it; a file from a later version is left alone.

Keys and values are less than a database can do, on purpose. A table
with columns of its own comes with the first thing that has a
question a key cannot answer, and is a new step in the schema then.

## What this gives up

- A second file to ship and to keep in step: the setup must carry the
  library, and a plugin newer than the library on a machine must
  still work.
- A C compiler in the build, for SQLite's source. The Windows runner
  has one.
- Turso's concurrent writes and its sync to a server, neither of
  which anything here needs yet.

## Not done here

Nothing uses the store. The setup does not carry the library yet, no
plugin is a client, and it has not been loaded inside a host. Next:
the setup, then a first client.
