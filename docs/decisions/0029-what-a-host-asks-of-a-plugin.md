# 0029: What a host asks of a plugin

2026-12-28

An evening of using the released plugins in one real host found two faults that lose somebody's work: what was moved with no sound running was not saved, and an export left every plugin out of Kit Chain. The suite had passed over both. Each came from the order a host does things in, and our own test hosts only ever did them in the order we had thought of.

Two things were asked for: a session that treats every plugin as a host does, run with the rest of the check, and something that writes down what real hosts do, so that the session is made of that and not of what we suppose. The second was to be weighed against Kit Introspect: whether it should be a plugin of its own, be Kit Introspect, or be of use to people as well as to us.

## Decided

1. **There is no spy plugin. Every plugin keeps its own record, and Kit Introspect reads it.** A plugin made to watch the host would only see how the host treats that plugin. What a host does depends on what it is talking to: its inputs, its sidechain, how late it is, whether its editor is open, what was saved in it. The record has to be of the plugin that went wrong, where it stood.

2. **It is always kept, and it is small.** By the time somebody knows they want it, what matters has happened: how the plugin was loaded, and what came before the fault. So each instance keeps its first calls and its latest ones in memory of a set size (`kit::Calls`). Blocks of sound are one line for as long as nothing else happens. It never allocates, locks or waits where the sound is made, and what it costs is measured like everything else (`docs/performance.md`).

3. **What is kept is the order, and nothing of the person's.** Which call, when, how long it took, on which thread, and the few numbers that came with it: rate, block, whether it is rendering, how many bytes were saved. Never a setting's value, a track's name, a path or any sound.

4. **Kit Introspect is where a person sees it.** What the host asked of the plugin being looked at, in plain words, and what is wrong with it as a finding beside the others: a call that took so long it would be heard, sound asked for while the plugin was being set up. It is under what is already there, for whoever wants it, and is not a new choice in a list that songs automate (0018).

5. **It goes in a capture, and in a brief.** A capture says what a plugin did to the sound; with this it also says what was done to the plugin, which is what was missing from both faults above. A brief leaves the computer, and takes the order, the numbers and the host's name and version, since a fault with a host is of no use without which. It still holds nothing of the person's.

6. **A record is a script.** The session that tests every plugin is a list of the same calls, so what a real host did is run again as it is, on any plugin, in either format. A capture from somebody's host becomes a test by being put in a file. The sessions kept in the repo are our own: from hosts we ran, and from a brief its owner gave.

7. **One can be written as the plugin goes, for us.** A capture is made while everything still stands, so it cannot show how a host closes. `DAP_HOST_CALLS` names a folder, and each instance leaves its record there when it is let go. Unset, which is always but when we set it, nothing is written.

## What this gives up

- A plugin that takes the host down with it leaves no record, since nothing is on the disk until it is asked for. The host's own crash file says more of that.
- Another maker's plugin in a chain is not recorded: what is asked of it there is asked by Kit Chain, and that is in our own hands.
- The session copies what a host did, not what it would have done had we answered otherwise. A real host is still opened before a release that changes how the kit meets one.
