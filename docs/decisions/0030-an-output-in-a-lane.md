# 0030: An output in a lane of its own

2026-12-29

An instrument in Kit Chain has had every output heard since 0.8.0, all of them in one sound. Somebody with one drum plugin wants a compressor on its kick and a room on its snare. A host with free wiring gives them that by letting any output go anywhere. This is how a chain, which is a row with places where it parts, does it.

## Decided

1. **It is one more way for the sound to part.** A split by output, beside those by pitch, by sides and by hits. Its first lane is the rest of the sound and each of the others has what is sent there. After it the lanes are added up, so with nothing in them nothing has been done. Everything else a lane can do was there.

2. **Which lane is said of the output, not of the split.** Each output has a level, a switch and a lane, kept together in the project. The next split by output after the instrument is the one that is meant. So two instruments can play into one split, and a chain from before has nothing new written in it.

3. **It goes straight there.** An output with a lane goes past whatever is between the instrument and the split. The other way, a plugin put between the two would bring everything together again, and the lanes after it would fall silent with nothing to say why.

4. **What has no lane is heard.** Where the split is gone, is before the instrument, or has fewer lanes than an output was sent to, that output is with the rest. Nothing said of an output can make it go missing.

5. **The plugin keeps them apart and the plan puts them together.** Each lane has its own place where the sound is kept, for any instrument with more than one output, whether or not there is a split. Where there is none, those are added up by whoever comes next. So a split that comes, goes or moves is a new plan and the usual fade, and the plugin is not started again.

6. **Its Mix, Trim and switch are for all of it.** What goes down a lane has been through them as the rest has, in the same time. One that gives what is not sound in any lane is left out whole.

7. **Not for an effect.** What an effect makes is matched against what went into it and mixed with it, and that is one sound. Its outputs stay together.

## What it costs

At 48 kHz in blocks of 64, on the owner's machine: 0.01% of a core for an instrument with several outputs that uses no lane, about 0.05% for each lane in use. What is silent is not added up. Each lane keeps 2.6 seconds, 1 MB at 48 kHz, for every instrument with several outputs, used or not.

## Not known

It has been run with our own test plugins and with no other maker's drum instrument.
