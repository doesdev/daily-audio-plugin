# The setup

One file, `dap-setup.exe`, that installs, updates and removes every
Daily Audio Plugin. Modelled on wispidi's installer, which is the
owner's and came first: per user, no admin, one file that carries
what it installs.

This says what is decided, what is built, and where it is under what
the leaders ship.

## What is decided (3 December 2026)

- **Per user, with one optional extra.** Plugins go in this user's
  own folders, `%LOCALAPPDATA%\Programs\Common\VST3` and `\CLAP`, and
  nothing asks for an administrator. One tick adds the VST3s to
  `C:\Program Files\Common Files\VST3`, where every host looks, for
  one administrator prompt.
- **A window with a tick for each plugin**, drawn as a kit page in
  WebView2, which Windows 11 has. One list does all three jobs: a
  ticked plugin that is not there is installed, a ticked one with a
  newer version is updated, an installed one unticked is removed. The
  button says what will happen ("Install 3, update 2, remove 1")
  before anything does.
- **One rolling release beside the plugins' own.** The setup is
  rebuilt whenever any plugin is released, carries the latest of
  every one, and lives at one link that does not change. Each
  plugin's own zip stays.

## What is built

The part underneath the window, driven from a terminal and by the
checks:

```text
dap-setup --carries                 when it was made and what is inside
dap-setup --plan [--only a,b]       what a run would do, then the button's words
dap-setup --install [--only a,b]    install or update those, or all
dap-setup --remove-all              take every plugin out
  --pack FILE     read plugins from FILE, not from inside
  --local DIR     use DIR in place of %LOCALAPPDATA%
```

- **The pack** (`setup/src/pack.rs`, written by `scripts/setup.js`):
  each plugin's library, deflated, with its name, version, one line
  about it and a SHA-256. A plugin's VST3 and CLAP are one library
  under two names, so it is carried once: nine plugins are a file of
  about 4 MB. A library that does not match its sum is refused. A
  name that is not a plain file name is refused, since names become
  paths.
- **The plan** (`setup/src/plan.rs`): what will happen to each
  plugin, worked out before anything is touched. A setup never takes
  a plugin backwards: a newer one already there is left.
- **The install** (`setup/src/install.rs`): both formats written,
  and a record of what is there in the setup's own folder. A plugin
  whose files are there with no record (put there by hand) is seen
  and updated; a record with no files is not believed. One plugin
  failing does not stop the others, and what was there before is
  still there.
- `npm run setup -- build` builds every plugin, packs them, builds
  the setup carrying the pack, and asks the built setup what it
  carries before writing its SHA256SUMS.
- On Windows in CI, the built setup installs all nine into a folder
  of its own, the installed Stillroom is run through clap-validator,
  and everything is removed again.

## What is not built yet

In the order it will be:

1. **The window.** Designed on the canvas; waits on the owner's yes.
2. **The Common Files tick**, which starts the setup again elevated
   for that copy alone, as wispidi does.
3. **An entry in Installed apps and the Start menu** that opens the
   same window, which is also how a plugin is removed later.
4. **The rolling release**, and a line in each plugin's release
   notes pointing at it.

Until the window is there nothing is published: a setup that only
works from a terminal is not a setup.

## Not verified

- **A file in use.** A host with a plugin open holds its file, and
  the install asks to open each file for writing before it changes
  anything, so that plugin is refused whole. That is how Windows
  behaves and it cannot be tried on the Linux this is written on, nor
  in CI where no host is open. It needs trying by hand.
- **Hosts that do not look in the per user folders.** Steinberg call
  the per user VST3 folder "mainly intended for development";
  wispidi's notes say Cubase scanning it is unconfirmed. That is what
  the Common Files tick is for.

## Against the leaders

| | Native Access, Plugin Alliance's Installation Manager, FabFilter's installers | Ours |
|---|---|---|
| Pick what to install | Yes | Yes, when the window is built |
| Update in place | Yes | Yes |
| Remove | Yes (not all of them) | Yes |
| Knows when there is something new | Yes: they check online | Under: a new setup must be downloaded |
| Downloads only what changed | Yes | Under: carries everything, about 4 MB |
| No admin needed | No: all three ask | Yes |
| Code signed | Yes | Under: unsigned, so SmartScreen warns |
| macOS | Yes | Under: Windows only, as the plugins are |
| Formats | VST3, AAX, AU, CLAP | VST3 and CLAP |

Checking online and signing are the two that matter most to someone
installing, and both wait on the split into a paid catalogue.
