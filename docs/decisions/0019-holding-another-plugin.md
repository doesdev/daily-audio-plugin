# 0019: Holding another plugin

2026-12-25

The owner asked for Kit Chain: a plugin that holds others, in a row, and shows what each of them does. That needs something the kit did not have, which is to be the host. This is how one plugin is held. What a chain does with several of them comes after, with its own record.

## Decided

1. **The file that is installed is what is held, as a CLAP.** The other way was to build every plugin of ours into one library. That would be a file with the whole line-up in it, released again each day, and a fix to a plugin would reach a chain only with the next of those. Loaded from its own file a plugin is the one the host has, and it plays what that one plays, to the last bit: the suite holds every plugin to it. Another maker's comes by the same road, with nothing more to write. CLAP and not VST3, since it is one object and not two halves, and every plugin of ours has shipped as one since the first (`0002`).

2. **It is a crate of its own that knows nothing of the kit** (`kit/hold`). What it holds may be nobody's we know, so nothing in it leans on one of ours behaving.

3. **A held plugin is two things, one for each thread.** `Held` stays on the thread that made it and has the settings, what is saved and how late it is. `Runs` goes to the audio thread and plays. The format has a rule for which thread may ask for what, other makers' plugins check it, and here a call from the wrong one does not compile. Letting go of `Runs` is how a plugin is stopped.

4. **A library that has been opened is never closed.** Plugins leave threads and windows behind them, and a library let go from under one brings the host down. What it costs is that the file cannot be replaced while the host is open, as in any host.

5. **Nothing is opened to make a list.** What is installed is listed by the names of the files. A scan that opens each is where hosts are brought down by a plugin nobody asked for. The cost is that a file with several plugins in it shows as one until it is picked.

6. **What it asks for is seen to later.** A plugin may ask its host for things from any thread. Asking leaves a mark, and `Held::tend` does what is to be done on the plugin's own thread and says what else there was.

7. **One let go while it is still being played is left alive.** To free it would be to free what the audio thread is in. It costs the memory it had, and is a mistake of ours and not a thing to bring a session down for.

8. **One of ours can be told to keep to itself.** A library has its own copy of the kit, so a test that tells its process to keep to itself has not told what it loads. Each of our CLAPs has a function of ours beside the format's own, `dap_alone`, which does.

## What this gives up

- It runs in the host's own process, so one that crashes takes the host with it, as it would if the host had loaded it.
- An editor is shown on Windows, in a window of its own (added after this was written). VST3s were not held at first, and are now (0024).
- Sound goes in and out in singles. A host working in doubles is met by the plugin that holds, and not all the way through.
- Notes that a plugin makes of its own are taken from it and let go.
