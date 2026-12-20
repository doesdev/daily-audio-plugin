# The setup

One file, `dap-setup.exe`, that installs, updates and removes every
Daily Audio Plugin. Modelled on wispidi's installer, which is the
owner's and came first: per user, no admin, one file that carries
what it installs.

This says what is decided, what is built, how it is checked, and
where it is under what the leaders ship.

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

**The window** (`setup/ui`, shown by `setup/src/window.rs`): the
page as designed on the canvas, in the system webview in a window of
its own. The page only draws: every word in the list and on the
button is written by the setup (`setup/src/view.rs`), and every click
is handed to `setup/src/session.rs`, which is tested with no window.

**Underneath:**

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
- **The library the plugins share** (`docs/decisions/0010`). Parked: since `docs/decisions/0015` no release carries it and nothing a plugin does needs it, so what follows is what a setup does when it is given one (`pack({ store: true })` in `scripts/setup.js`), which the tests still hold it to. The
  setup carries the store's one library after the plugins and keeps
  it in step with them: put in `%LOCALAPPDATA%\doesdev\Store`, where
  a plugin looks, with the first plugin, replaced when a setup
  carries a different build that is not older, and taken out with the
  last plugin. Nobody ticks it and the button does not count it: no
  plugin shares anything without it and it is nothing alone. It is
  written beside and moved over, so nobody ever loads half of one. A
  host with any of the plugins open has it loaded, and Windows will
  not let a loaded library be replaced: it is then left whole, the
  last screen says to close every host and run Setup again, and the
  plugins are installed all the same. (Windows does let a loaded
  library be renamed aside and a new one put under its name, so that
  hosts opened afterwards get the new one at once. That is not done:
  it leaves a file to clear away later and two builds of the store
  open on one file, for a library that will seldom change.) The file
  beside it, what a
  person has kept in the store, is theirs: the setup never touches
  it, and removing every plugin leaves it. The Common Files copy has
  no library: the store is one user's.
- **What is ticked when it opens.** Everything, on a machine with
  none of them. Otherwise only what is there, so opening the setup to
  update never installs a plugin nobody asked for.
- **The Common Files tick.** The setup starts itself again as an
  administrator for that copy alone (`--system`), which makes Common
  Files hold the VST3 of exactly what the user has. It notes having
  done so, keeps the copy in step on every later run, and takes out
  only what it carries. An administrator refused is said on the last
  screen, and the plugins are installed all the same.
- **Installed apps and the Start menu.** While anything is
  installed the setup keeps a copy of itself beside its record and
  is listed in both; Modify opens the window, Uninstall opens it with
  nothing ticked, so the button already says "Remove 9". With nothing
  left it unlists itself and removes its own folder.
- **The release.** `npm run release -- publish` rebuilds the setup
  whenever any plugin was released (and the first time there is
  none), and replaces the one release tagged `setup`, so
  `releases/download/setup/dap-setup.exe` is always the latest. Each
  plugin's notes point at it.

Two programs are built from the one crate: `dap-setup.exe`, with no
console, which is what is released, and `dap-setup-cli.exe`, the same
with a console, for a terminal and the checks:

```text
--carries                 when it was made and what is inside
--store                   the store's library it carries, and its version
--plan [--only a,b]       what a run would do, then the button's words
--install [--only a,b]    install or update those, or all
--remove-all              take every plugin out
--state [--ticked a,b]    what the window is told, as JSON
--system [--off]          make Common Files match this user's VST3s, or clear it
  --pack FILE     read plugins from FILE, not from inside
  --local DIR     use DIR in place of %LOCALAPPDATA%
  --common DIR    use DIR in place of %CommonProgramFiles%
```

## How it is checked

- Everywhere: the pack, the plan, the install, the Common Files
  mirror and a whole sitting at the window (with a stand-in for the
  machine) are Rust tests. The page is driven in a headless browser
  over a stand-in for the setup, fed what the real setup says
  (`setup/ui/test.js`; `--shots DIR` writes its pictures, both
  themes).
- The store's real library is built, packed, installed by the setup
  into a folder of the test's own, and opened from there the way a
  plugin opens it. Another test holds it open as a host would while
  a newer setup runs, and holds the setup to leaving it whole or
  replacing it whole, with the open one still working either way.
- On Windows, in CI: the built setup opens its real window, the page
  draws its list and says so (`--self-test`); it installs all nine
  into a folder of its own and the installed Stillroom goes through
  clap-validator and no library of the store's has been put there; it raises itself as an administrator and fills and
  clears the real Common Files; it lists and unlists itself in
  Installed apps and the Start menu; and it removes everything, the
  library with it.

## Not verified

- **By a person.** Nobody has yet double-clicked it, read it on a
  real screen, or clicked a tick. CI proves the window opens and the
  page draws; it does not prove it looks right at a screen's scale or
  that the administrator prompt reads well.
- **A file in use.** A host with a plugin open holds its file, and
  the install asks to open each file for writing before it changes
  anything, so that plugin is refused whole. That is how Windows
  behaves and it cannot be tried on the Linux this is written on, nor
  in CI where no host is open. It needs trying by hand.
- **Hosts that do not look in the per user folders.** Steinberg call
  the per user VST3 folder "mainly intended for development";
  wispidi's notes say Cubase scanning it is unconfirmed. That is what
  the Common Files tick is for.
- **The shared library in a real host.** The tests load it in the
  test's own process. No host has yet had a plugin open while the
  setup ran.
- **A machine without WebView2.** The setup says so in a message box
  and points at `dap-setup --install`. Not tried.

## Against the leaders

| | Native Access, Plugin Alliance's Installation Manager, FabFilter's installers | Ours |
|---|---|---|
| Pick what to install | Yes | Yes |
| Update in place | Yes | Yes |
| Remove | Yes (not all of them) | Yes |
| Knows when there is something new | Yes: they check online | Under: a new setup must be downloaded |
| Downloads only what changed | Yes | Under: carries everything, about 4 MB |
| No admin needed | No: all three ask | Yes |
| Code signed | Yes | Under: unsigned, so SmartScreen warns |
| macOS | Yes | Under: Windows only, as the plugins are; waits on Apple's Developer Program (`docs/kit.md`) |
| Formats | VST3, AAX, AU, CLAP | Under: VST3 and CLAP; AU comes with macOS, AAX after |

Checking online and signing are the two that matter most to someone
installing, and both wait on the split into a paid catalogue.
