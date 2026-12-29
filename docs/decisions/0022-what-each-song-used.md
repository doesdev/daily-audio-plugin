# 0022: What each song used

2026-12-26

A preset is kept by someone who knew at the time that it was worth keeping. Most of what a person wants back later was never saved: the effect on the bass in that song, how hard the master was pushed in another. It is in the project, which has to be found and opened, with every plugin it needs. The owner asked for each instance to be kept by itself as it goes, under its project and channel, for that to sit well with the host's own presets (Cubase's first), and for a way to clean up what that leaves behind.

## Decided

1. **Kept when the project is.** A host asks each plugin for its state when it saves a project. That is the moment a person said "this is how it is", and it costs nothing to notice. What is kept is the latest: an instance has one file, written over at each save, not a history. A state asked for a preset or a duplicate, where the host says so, is not kept.

2. **Song, then channel, then plugin.** `Songs/SONG/CHANNEL/PLUGIN.vstpreset`, beside a person's presets. All our plugins share the one tree, so a channel's folder is that channel's whole chain. Two of one plugin on a channel are numbered, also where one is inside a plugin that holds others. A channel that is renamed takes its files with it.

3. **The song is named by whoever will say.** In turn: the project's path, where a VST3 host hands one over with the state; the project's name, where a CLAP host tells it; and, on Windows, the title of the host's own window, read by a table of the hosts we know. The title is read again as the file is written, since on a Save As it still has the old name while the plugins are asked. **Where nobody says, nothing is kept.** That is also what leaves a validator, a scan and a test with no trace on the machine.

4. **In the format's own preset file.** A `.vstpreset` holds the state as the host was given it, whole, and a few words about it. So one file is what our browser reads, what a VST3 host's preset list can show, and what still opens if our browser changes.

5. **In words, for every plugin.** With each is written what was moved from where it starts, in its own units ("Drive 6.2 dB"). Any of our plugins can then say what the others on that channel were doing, though it can only load its own.

6. **On until told otherwise**, for all or for one plugin, in Settings. It is only worth having for a song nobody thought to keep, so off to start with would be off when it was wanted. The files are small, stay on the machine, and are listed in the manual.

7. **The host's preset list is a second place, and is asked for.** VST3 fixes where a plugin's presets are (`Documents/VST3 Presets/VENDOR/PLUGIN`), so copies of ours can be there too, in a folder a song. A copy is called "Bass, Slow Water" and not after the plugin, since a host may show the folders as one long list. How it was sent and what keyed it are left out of a copy, being the other song's. Each copy bears a mark, and only what bears it is ever written over or taken away. Off until asked: many people's Documents are copied to a cloud, and it has not been seen in a real host yet. The other way round needs no asking: a preset a person saved with the host's own button is in that folder, and our browser lists it.

8. **Nothing is thrown away by itself.** Tidying is a view with suggestions (never moved from where it starts, the same as another, not in the song's last save, not saved for a year), a count beside each, and one press to put back what was taken out. What is taken out waits thirty days in `Songs/Removed`.

9. **Off the host's thread.** The state is handed to one thread for the library, which waits a moment for the last word (some hosts ask at every change, for their undo) and writes. It is waited for before the library can be unloaded.

10. **A whole channel can be brought into a Kit Chain** (added 2026-12-27), as steps after those there are and one step to undo. A host tells no plugin where it stands on its channel, so each is kept with when it was made. A host that opens a project makes its plugins one after another, so that is the order they stand in as far as anyone here can know, and the list says what it goes by, or that the order is not known. One that a Kit Chain holds is kept with a word that it is inside another, as the chain has it as well. What was not in the channel's last save is left out and counted. A step comes unmatched in level, so that it does what it did there, and without how it was sent or whose sound it took, which were the other song's. It is a page of Kit Chain's own list and not of every plugin's Songs, since only a chain can hold what it brings.

## What this gives up

- A plugin run in a process of its own does not see the host's window or the others of its kind. If nobody names the song nothing is kept, and two of one plugin on one channel can share a file.
- An instance taken out of a song leaves its last state behind, marked as not in the last save. That is sometimes the one that was wanted.
- What the meters read is not kept, so "how hard" is told by the settings and not by how many dB were taken off.
- What a plugin keeps beyond its settings (a chain's plugins) is in the file, but our browser loads settings only.

## Seen in Cubase 16, 2026-12-29

Seven plugins of ours on three channels were filed under the right song and channel, those inside a Kit Chain numbered after it. What another channel was set to was found, loaded and undone. A whole channel came into a Kit Chain as it was set and in the order it stood in, for plugins just put in as for a song opened again, and one step took it out.

Two things were not right. Cubase asks for a plugin's state at a change as well, for its undo, and says nothing to tell that from a save. So what is kept is sometimes newer than the last save, and a song shut without saving leaves it behind: a plugin put in and never saved was listed. And after a load is undone the header still has the name of what was loaded.

## Not known until it is run in a real host

What the window's title looks like in every version, and how a host's preset list shows folders within a plugin's own.
