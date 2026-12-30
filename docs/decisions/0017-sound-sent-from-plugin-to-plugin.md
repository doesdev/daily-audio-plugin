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
- Left as it comes, a taker may be a block late in a render as in playing (see below for having it wait).
- A program run as administrator and one that is not cannot reach each other's memory.
- 128 can send at once on a machine.
- 15 more settings in every plugin's list in a host, one for each sidechain, and one more where there is any.

## Since, 2026-12-26

1. **It waits in the sound and not on the thread.** The leader's render waits for the other end to answer, and times out on every block where nobody does. Ours never waits: `process` does not, and a host that runs both ends on one thread, the taker first, would stand still for ever. What comes in is held back instead, before the plugin has any of it, with its notes and its place in the song, and the sidechain is read as long after it was sent. A block covers a host that runs the sender second, in playing or in a render, to the sample. The host is told, as it is told any latency, and makes up for it.

2. **Never, In a render, Always, and Never unless asked.** It is a setting (`key_wait`) and not how things are, since it is latency, and a host that does not ask again how late a plugin is when it renders would put the whole track out. In a render it waits longer than it needs, 8,192 frames at 48 kHz, as nobody hears that and a host may work some tracks well ahead of others there. In playing it begins with a block and, where two seconds of the song show that to be too little, asks the host for more, once. A sender that a host rests for a while is not that, and asks for nothing.

3. **A taker more than a block ahead of its sender heard nothing.** It took itself to have met a new sender at every block and began again. Found by the test of a host that works tracks ahead, and mended.

4. **Another rate is read at ours**, by a windowed sinc that leaves out what the taker could not hold, 32 samples either side, under a millisecond. With the song to go by, each is asked for the same moment of it. With none, or from a program that has never been at our place in the song, the two are on clocks of their own even where both say 48 kHz: the taker then keeps a little in hand and reads up to a thousandth faster or slower as that runs out or piles up. In one host, at one rate, nothing is resampled and every sample is the one that was sent.

## Since, 2026-12-27

1. **What no plugin sends can be taken too:** a pulse at the song's tempo, and the notes played to the plugin (`kit/core/src/made.rs`). Each is chosen from the same list and known by a number, as a sender is, from a range no plugin is ever given. So there is no new setting and nothing new in a project, and a release from before finds nobody by that number, hears silence and says it is not here. What is made is put where the host's sidechain would be, so a plugin follows it, filters it and lets it be heard as it does a routed one, and the suite holds every plugin with a sidechain to that.

2. **It is a sweep and not a flat signal.** A sidechain here has a filter in front of it, and bands, so what is made has as much in every octave as in any other: whatever a plugin listens to finds something there. It is about 9 dB under full scale, since it can be listened to.

3. **A pulse is worked out from the song's place** and from nothing kept, so it falls on the same sample in a loop, after a jump and in a render. With the song stopped there is none.

4. **How loud each sidechain is taken is a setting of the kit's** (`key_taken`), after all the others, 0 dB and to the bit what it was until it is moved. The leader has one, and a host's own fader for a routed track changes what everybody else hears of it.

## Since, 2026-12-29

Run in Cubase 16 at 96 kHz, with a compressor on one guitar listening to Kit Send on another and its sidechain exported to be measured against the track it came from. A fast export was 39 samples late, which is how late the compressor is by itself. An export in real time, which Cubase runs as it plays, was 2,087 late with waiting off, a block and those 39, and 1,895 late with it at Always, while the taker asked for 2,087 samples more every two seconds and never got nearer.

1. **Waiting in the taker alone is no use where a host makes up for latency by starting a track sooner.** Cubase gives a track that is late its sound, and its place in the song, that much earlier. A taker that holds back 2,048 samples is started 2,048 samples sooner, and asks for sound its sender has not been given. What was decided on 26 December holds for a host that delays the others where they are mixed, which is the only kind our own tests had.

2. **So the sender holds back too, after it has sent.** Then such a host starts the sender sooner, and what it sends is there in time. It was tried first with nothing of ours changed: a plugin 8,192 samples late put after Kit Send on its track, with waiting off, brought the sidechain to where it should be. The taker goes on holding back as well, since the other kind of host needs that and nobody tells a plugin which kind it is in. The two hold back the same, side by side and not one after the other, so the song is no later than with either.

3. **The taker says how long.** It is what it waits, and what it is late by itself, since it is started sooner by that as well. It is written where it already says that it listens, on the board. What follows it on its track is known to nobody, so where that has it further ahead it finds out as it did, within two seconds, and asks once more.

4. **What does not help is not asked for again.** If waiting longer brought it no nearer by half, it stops asking: a sender from before this cannot be told.

5. **"In a render" does not reach an export in real time**, as Cubase tells no plugin that it is one. The manuals say to pick Always for it.

Run again the same evening as released (Kit Send 0.5.5, Ballast 0.5.4), with the same song and the same eight bars and waiting at Always. **It is on time to the sample**: playing, the sheet says so where it said 21.7 ms late; an export in real time and a fast one each come at the compressor's own delay and nothing more (39 samples playing, 65 rendering), from the first sample, with what is left 127 dB down. The first export after the song is opened is as good as the next.

Of seven exports in real time that evening Cubase gave up on five, saying the processor was overloaded. That was with waiting at Always and off, and with the plugin's editor open and shut. By the shape of its files it fell back in the same way for one of the four before this change. The five plugins timed cost what they did before it, in blocks of 128 and 2,048, so it is not this. It is two other tracks of that song with their monitor button on, an instrument and one with an equaliser of ours: Cubase works those live, in blocks of 128 at 96 kHz, 1.3 ms each, where the rest goes in blocks of 2,048, and one block late is an overload. With one or both monitored 7 of 13 exports overloaded, one of them with every plugin on the two guitars switched off. With neither, and every plugin on, none of 9 did. After such a gap a taker finds itself short and asks for 2 ms more, which it then keeps: it is on time, and that much later.

## Not done here

macOS has a mapping of the same kind under another name, and the code is written for it, but it has been run on Windows and nowhere else until CI has.
