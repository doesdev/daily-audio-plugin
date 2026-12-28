# 0027: A sound brought in

2026-12-27

Every instrument here was one idea with one sound behind it. A spike (`spikes/seed`) measured what a sound of a person's own would do to that: with one, Drip Feed reached from 11.5 to 14.7 dB of tone distance on average where its eight presets reach 3.9 and nine whole instruments, each as it opens, 9.6. The owner asked for it: the kit's loading first, then Drip Feed, then Fall In.

## Decided

1. **The page reads the file and the side takes it apart.** A webview reads every kind of sound there is but AIFF, which half of all sample packs are and which is a page of code to read. So no decoder is added, and what crosses to the plugin is one channel at 48 kHz, a minute at most.

2. **What is played is kept whole, and what was found in it beside it.** Some 150 kB in a project or a preset, against a path that breaks when a folder is moved or a song is sent to someone. What was found is kept and not found again: a project opens at once, and a better finder in a later release does not change a song that was made with this one.

3. **The page holds a name and an id.** Undo, A and B and a preset go back to a sound by its id, and the side knows every sound that has been in the instance. A step to undo that held the sound itself would put 200 kB in the page's history for each.

4. **What was let go of is heard.** Bringing a sound in moves the settings that make it play, in the same step to undo. A sound that is loaded and changes nothing would read as a plugin that ignored it.

5. **The kit has six of its own, worked out and not recorded.** They are ours to give away, weigh nothing, and let a plugin's own presets name one.

6. **With none, nothing changes.** Every project and preset from before this has no sound in it, and plays as it did to the sample.

7. **It is a crate of its own.** `kit` takes no other crate but `kit-dsp`, and a side that speaks JSON needs one. A plugin that takes no sound carries none of it.

8. **The file is held beside the part, and never kept.** What is played is a second and a half at most, and which part of the file that is is a person's to say. The side holds the file while the instance is there, not the page: a window closed and opened again still has it, and undo goes back to a part with its file. A project keeps the part alone, or a minute of a file would put some six megabytes in every save. The last four files are held, some 11 MB each at a full minute.

9. **Another part is another sound.** It has an id of its own and is one step to undo, as a file is, but moves none of the settings that bringing one in moves: a person who turned the sound down and slides along the file has not asked for it back up.

## What this gives up

- Once a project has been closed, its file is gone and another part of it cannot be taken until the file is chosen again. Only the first minute of a longer one is held.
- The strip draws a minute across the width of the drawer, with nothing to look closer: a part is put to the millisecond by Shift, by the keys or by typing, and not by eye.
- A body is a poor likeness of what is not a body. About half of a sung note is explained by its modes, and the rest is lost where only the modes are played.
- Taking a long ringing sound apart takes about a second, on a thread of its own. A save made in that second waits for it.
- A and B, and undo, remember 32 sounds; past that the one put away longest ago is gone, and going back to it says so.
