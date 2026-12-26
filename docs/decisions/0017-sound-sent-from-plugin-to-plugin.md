# 0017: Sound sent from plugin to plugin

2026-12-25

A sidechain has been the host's to route: a second input, fed from another track, in whatever way that host has for it. Some hosts make it easy, some hide it, some give a VST3 one and a CLAP none. The owner asked for a plugin that sends a sidechain to any other of ours that will take it, and then for more: the sender chosen by name, a name a person can set, and every plugin of ours able to send, with the kit's Mix by band on what it sends.

## Decided

1. **The kit sends, not the plugin.** The runner has the sound that came in and the sound that went out of every plugin, lined up. It mixes the two and hands the result on. So every plugin can send with nothing written in it, and Kit Send is a plugin that does nothing else.

2. **The settings are the kit's own, after the plugin's.** `Spec::of` puts them behind the plugin's own rows, with ids from `SEND_IDS` that no plugin may use. A host automates them, a controller learns them, undo steps through them and they are linked, as any setting is. No plugin's ids or indexes move, and `Block` counts as it did.

3. **Sent is a second setting, not a third choice.** The Sidechain switch has shipped as Off and On, saved as 0 and 1. A list of three would have read every saved On as its last choice. So the switch stays as it is, and beside it `key_sent` says where the sidechain comes from: Routed, by the host, or Sent. The page shows the two as one choice of three: Input, Sidechain, Sent. A project from before is as it was. The plugin reads `Block::key` and is told nothing of where it came from.

4. **One piece of shared memory, by name.** Each plugin is a library of its own and some hosts give each a process of its own, so nothing in one library can be reached by another. A named mapping can: each instance that sends or takes opens the same one (`kit/core/src/board.rs`). It holds room for so many senders, each with a ring of sound. Nothing is sent over the network the links use: a datagram may be lost, and it takes a thread at each end.

5. **Written and read with no lock and no wait.** A sender writes its ring and then how far it has got. A taker reads that and takes what is there. Finding room, opening the memory, names and making filters are all done off the audio thread (`Sends::tend`).

6. **Lined up by the song, not by arrival.** Each stretch of a ring says where in the song it stands. A taker asks for the sound that was sent at the moment it is itself playing. A host may run the taker before the sender, or on another core at the same time, and then that sound is not there yet: the taker falls back by as much as was missing and stays there, so it is at most as late as it once had to be and does not jitter. With the song stopped, or a host that does not say where it is, it follows on from where it was. How late it is, the sender's own latency with it, is said beside the choice.

7. **A sender is known by a number saved with the project.** A name can change and a track can be renamed, so neither is what is kept. Two senders can hold one number: a track duplicated, a project open twice. Then the one in the same process is taken, then the one still called what it was called when it was chosen, then the first. Choosing the other gives that one a number of its own. Nothing is renumbered unasked, since a second copy of a project would then lose its senders.

8. **Named as links are.** A person's own name for it, or failing that the track and the plugin, numbered where two would read alike. One function does both (`linkNames`).

9. **Any plugin that is open can be chosen.** One that is not sending is asked to, over the links, and its Send comes on.

## What this gives up

- The host does not know. It cannot make up for what is late, as it does for a sidechain it routes itself, so a sender behind a plugin with latency is late by that much. The page's figure for how late does not count it: it knows the sender's own latency, its bands and the lag, and not what stands before the sender on its track. The cure is to send from earlier in the chain.
- A host that does not know may also stop: some rest a track with nothing on it, or render one track alone. Then nothing is sent, and the taker hears silence.
- In a render the taker may be a block late, as in playing. It never waits for the sender, since `process` never waits.
- Sound at one sample rate is not taken at another. Within a host there is only one.
- A program run as administrator and one that is not cannot reach each other's memory.
- 128 can send at once on a machine.
- 15 more settings in every plugin's list in a host, and one for each sidechain.

## Not done here

macOS has a mapping of the same kind under another name, and the code is written for it, but it has been run on Windows and nowhere else until CI has.
