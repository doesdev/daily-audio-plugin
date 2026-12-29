# Captures

Kit Introspect's **Capture** writes down everything it can see at one moment, as a folder of plain files. A person makes them. This is for whoever acts on one: what is in it, how it is run again, and what of it may leave the computer it was made on.

```sh
npm run captures                     # list them, newest first
npm run captures -- show [NAME]      # what one says, and its files
npm run captures -- replay [NAME]    # run it again through the plugin as it is today
npm run captures -- brief [NAME]     # write what of it may go in the repo
```

`NAME` is any part of a capture's name, and without one it is the newest. They are in `%APPDATA%\doesdev\Captures`; `--home` says where else to look.

## What is in one

| | |
| --- | --- |
| `summary.md` | The most of it in words: start here |
| `capture.json` | All of it, for a program (`"schema": "dap-capture-1"`) |
| `before.wav`, `after.wav` | The last seconds that went in and came out, 32 bit float, lined up with each other |
| `1-kit-valve.state` | What each of our plugins would have saved with the project |
| `1-kit-valve.calls.txt` | What the host had asked of each of them, in order (`docs/decisions/0029`): a script the suite can run |
| pictures | Those a person gave Kit Send of the plugins that are not ours |
| `now.wav` | What the plugin made of `before.wav` when it was last run again |

`capture.json` holds:

| | |
| --- | --- |
| `made`, `by`, `note`, `rate`, `frames` | When, with what, what the person wrote, and the sound's rate and length |
| `points_hz` | The pitches every curve by pitch is read at |
| `what` | What was looked at: `plugin`, `version`, `clap_id`, `state` (its file), `said_late` in frames, and every setting with its `key`, `title`, `text`, and whether it is `moved` from where it starts |
| `chain` | Null, or the `steps` in order and where it `end`s. A step of `kind` `ours` has what `what` has, and its `cost` and `louder_db`; one of `kind` `other` is as a person described it, or, where a Kit Chain holds it, has all that one of ours has and its `maker`. So does `what`, when that is what was looked at. `whole` says the readings are of all of it |
| `live` | Read from the music: loudness, true peaks, how late it was heard to be, cost, and `curves` by pitch for each half |
| `test` | Read from test sounds: `swept`, `tones` with their harmonics and what folds back, `steps` of level, a `burst`, and what it says to silence. `shapes` is one turn of each steady note as it came out, 128 readings as shares of its height `amp`, with how far the note was turned taken out. `powers` is the bend as the 2nd to the 7th power of the wave, by the pitch that comes out. `pair` is a low and a high note together: `sides` are the ten pitches either side the high one was moved to, `heard` all that came out. `map` (harmonics at eleven levels) and `scan` (all that comes out for each note, with what `folded`) are there only if they were on the glass. `aloud` says whether they were played through the track or to a copy nobody heard |
| `held` | What was being held against, if anything |
| `moves` | Each setting moved, from what to what, what that `did`, and the `frame` of the sound it was made at, null where it cannot be placed |
| `host` | Null, or which `host` it was and its version, the `format` it has the plugin as, and the `record` of what it asked: every call with when it came, on which thread and how long it took. None of it is a person's |
| `found` | What Kit Introspect made of it: a `kind`, whether it is `wrong` or only worth knowing, and what it `said` |

`live` and `test` are never mixed. What the music says holds for the pitches and levels that were in it; what a test says holds at the level it was made at.

## Acting on one

1. **Read `summary.md`, the note first.** The note is what a person heard. The findings are what was measured, and they may be about something else.
2. **Run it again.** `replay` opens the plugin from its saved state, plays it the sound that went in, moves the settings where they were moved, and says how far what comes out is from what came out then, a second at a time. If nothing has changed since, it comes out the same to the bit once the plugin has forgotten what it heard before the capture. If it does not, the version it was made with is in `what.version`.
3. **Write the test that fails** from what is wrong, in the plugin's own `tests/sound.rs` or the kit's, with a signal of our own. Never from the capture's sound.
4. **Fix it, and replay again.** The same command now says what the fix did to the sound that brought it up, and `now.wav` is there to listen to beside `after.wav`.

If what is wrong is in how the host treats it, and not in the sound (gone in an export, back at its defaults in a project opened again), the `.calls.txt` is the way in. Put it in `kit/test/hosts`, name it in `SCRIPTS` in `kit/test/src/session.rs`, and every plugin is asked the same in the same order by its suite. `DAP_HOST_CALLS=FOLDER` in a host's surroundings has each of our plugins leave one there as it is let go of, with no capture made.

A finding can be wrong too. If one is, the reading or its threshold is what wants a test and a fix, in `kit/probe` or in `plugins/kit-introspect/src/found.rs`.

What a replay cannot do: a sidechain is not in a capture, nor are notes or the song's tempo and place, so a plugin that follows any of those comes out otherwise. A plugin that is not ours is not run again at all. A whole chain is not run again, since what is not ours cannot be: capture the step by itself.

## What may leave the computer

A capture has a person's sound in it, the names of their tracks, and pictures of their screen. **None of it is ever committed, attached to an issue or sent anywhere.** This repo is public.

What may be committed is a brief: `npm run captures -- brief` writes one to `ideas/captures`, as a page to read and the readings beside it. It holds only what our plugins say of themselves: which they are, their settings, the readings, the moves, the findings, and what the host asked of them with its name and version. The parts are named one by one in `scripts/captures.js`, so something new in a capture stays out until it is let in there. The note is a person's own words, and which plugins of other makers they have is theirs to tell, described or held, so both are left out unless `--words` asks for them, which is for the person to decide. Read a brief before it is committed.

The daily run reads the briefs that are waiting (`docs/daily-run.md`, "Read"). One that has been dealt with is deleted in the pull request that deals with it, and the changelog says what changed.
