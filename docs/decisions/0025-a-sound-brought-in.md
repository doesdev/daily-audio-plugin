# 0025: A sound brought in

2026-12-27

Every instrument here was one idea with one sound behind it. A spike (`spikes/seed`) measured what a sound of a person's own would do to that: with one, Drip Feed reached from 11.5 to 14.7 dB of tone distance on average where its eight presets reach 3.9 and nine whole instruments, each as it opens, 9.6. The owner asked for it: the kit's loading first, then Drip Feed, then Fall In.

## Decided

1. **The page reads the file and the side takes it apart.** A webview reads every kind of sound there is but AIFF, which half of all sample packs are and which is a page of code to read. So no decoder is added, and what crosses to the plugin is one channel at 48 kHz, a second and a half at most.

2. **The sound is kept whole, and what was found in it beside it.** Some 150 kB in a project or a preset, against a path that breaks when a folder is moved or a song is sent to someone. What was found is kept and not found again: a project opens at once, and a better finder in a later release does not change a song that was made with this one.

3. **The page holds a name and an id.** Undo, A and B and a preset go back to a sound by its id, and the side knows every sound that has been in the instance. A step to undo that held the sound itself would put 200 kB in the page's history for each.

4. **What was let go of is heard.** Bringing a sound in moves the settings that make it play, in the same step to undo. A sound that is loaded and changes nothing would read as a plugin that ignored it.

5. **The kit has six of its own, worked out and not recorded.** They are ours to give away, weigh nothing, and let a plugin's own presets name one.

6. **With none, nothing changes.** Every project and preset from before this has no sound in it, and plays as it did to the sample.

7. **It is a crate of its own.** `kit` takes no other crate but `kit-dsp`, and a side that speaks JSON needs one. A plugin that takes no sound carries none of it.

## What this gives up

- Which part of a longer file is taken is not chosen yet: it is the first second and a half from where the sound starts.
- A body is a poor likeness of what is not a body. About half of a sung note is explained by its modes, and the rest is lost where only the modes are played.
- Taking a long ringing sound apart takes about a second, on a thread of its own. A save made in that second waits for it.
- A and B, and undo, remember 32 sounds; past that the one put away longest ago is gone, and going back to it says so.
