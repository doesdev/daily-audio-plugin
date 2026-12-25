# 0018: Looking at a plugin from another

2026-12-25

The owner asked for Kit Introspect: a plugin that shows, while the music plays, what another plugin or a chain of them does to the sound, with the settings that did it, and that can hand the whole of it to us as something an agent can work from. The bar for the first is the best stand-alone plugin analyser there is, as far as that can be reached inside a host. There is no bar for the second.

A send (`0017`) is one sound: the part of a track that something else is to follow. It is mixed by band and set by level, and that is right for a sidechain and wrong for a measurement. What is needed here is both ends of a plugin, whole and lined up, and what its settings were at each moment.

## Decided

1. **A look is a road of its own, beside the send.** An instance that is looked at writes, to memory only it and those looking open, what came in and what went out, side by side in one ring; each setting and meter as it stands; each move of one, with the frame it was made at; how long each block took; and, off the audio thread, who it is, a table of its settings in words, and its saved state (`kit/core/src/look.rs`). The runner has all of it already, so every plugin can be looked at with nothing written in it, and the send stays as it shipped.

2. **It costs next to nothing** (`docs/performance.md`, "Being looked at"). The memory is one piece for each instance, named by its number, and is made when a look is asked for over the links. The one looking says it still is, twice a second, in that memory. Four seconds without that and the instance stops writing.

3. **Read off the audio thread.** The one looking reads at its leisure from a ring over a second long, so nothing has to be made up for in time and nothing is ever a block late: before and after are written together, and two instances of a chain are lined up by the song and then, to the sample, by the sound itself.

4. **Two kinds of reading, never mixed up.** *Live* is from what is playing: the gain at each pitch, how sure that is, and what came out that the input does not account for. *Tested* is from a signal made to measure with. A page says which it shows.

5. **A test is run by a copy.** Asked for a test, a plugin makes a second of itself off the audio thread, with the settings as they stand, gives it the signal and hands back what came out. The music goes on and nobody hears it, it runs as fast as it can, and it can be asked what another setting would have done. The signal and every reading of it are the looker's, so a new kind of test is written once, in Kit Introspect, and works on plugins that have already shipped.

6. **Another maker's plugin is tested out loud.** Nobody but the host can make a second one of it. So Kit Send, at the head of the chain, plays the signal in place of the track, on being asked and never otherwise, never in a render, held to full scale, faded in and out, and for as long as the signal is and no longer.

7. **Kit Send says what the chain is.** Where it starts is where Kit Send is. What is in it, in order, is kept there with the project: instances of ours picked from a list, and anything else described by hand, with its settings as words and pictures of how it looked. Where it ends is another of ours, or Kit Introspect's own place. Picking that Kit Send in Kit Introspect picks the chain. Every one of ours in it is looked at too, so the chain can be opened up at any of them.

8. **A picture is a file, and the project holds its name.** Some hosts save a project at every change, while playing. The pictures are kept beside a person's presets, each named by what is in it, and copied into a capture.

9. **A capture is a folder of plain files.** `capture.json` for a program, `summary.md` for a reader, the last seconds before and after as 32 bit float, each of our plugins' saved state, and the pictures (`docs/captures.md` is the format). It holds enough to run it again: `npm run captures -- replay` plays the sound that went in through the plugin as it is built today and says how far what comes out is from what came out then.

10. **A capture never goes in the repo; a brief does.** A capture holds a person's sound, their track names and their screen. `npm run captures -- brief` writes what is left when all of that is taken out: readings, settings and findings. That is what the daily run reads.

## What this gives up

- What is playing can only tell about the pitches and levels that are in it. Where it cannot, the page draws nothing sure, and a test can be run.
- A copy hears no sidechain and starts from silence. What a plugin has learned from the sound so far is not in it unless it keeps it with the project.
- How much of the computer another maker's plugin takes cannot be seen from here.
- A plugin released before this cannot be looked at. It can still be one of a chain, described by hand.
- What went out is what the plugin's own mix, match and trim made it, as it is heard.
