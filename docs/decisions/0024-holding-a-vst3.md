# 0024: Holding a VST3

2026-12-26

Kit Chain held CLAPs and nothing else (0019), and most of what people have installed is a VST3. The gap was the first thing said against it in the comparison with what else holds plugins. This is how a VST3 is held beside a CLAP, and what a person sees where a plugin is there as both.

## Decided

1. **One held plugin, with its format behind it.** `Held`, `Runs`, `Editor` and `Library` are the same whichever a file is; `kit/hold/src/clap` and `kit/hold/src/vst3` each say how theirs is done. What holds them, Kit Chain, asks no plugin what it is except to find it again. The tests of what a held plugin is are run over both.

2. **A setting is in its own units, and is played as its format has it.** A VST3 is played numbers from 0 to 1 and a person is shown decibels. Only the plugin knows how one becomes the other, and it may be asked on the host's thread and not on the audio thread. So whoever moves a setting turns the value first (`Held::to_play`), and the audio thread passes it on as it is. A Hand's two ends are turned when it is laid, so it goes evenly between them as the plugin has it: a setting with a bent scale moves on that scale, where in a CLAP it moves in its units. Its units are its own words read back as numbers where that works at every place looked at, its steps where it has steps, and 0 to 1 where neither does.

3. **One row for one plugin.** A plugin that is there as both is one row in the list that says so, and pressing it takes the CLAP: it is one object where the other is two halves with messages between them, it says more of itself, and it was held first. The row's own menu has the VST3. Two rows would have asked everybody a question few can answer. Two files are one plugin where their names are the same, since nothing is opened to make a list (0019): a maker who names them differently has two rows.

4. **A step is of one format and stays so.** What a plugin saved as one format is not promised to open as the other, and its settings have other numbers. Where only the other is on this computer the step is gone by, keeps its place and what it saved, and says which one is here. It is not changed for the other unasked.

5. **A chain says it in the key its id is under.** `clap` as it always was, or `vst3`. A song with only CLAPs in it is read and written to the letter as before. A Kit Chain from before this reads a song with a VST3 in it as one without that step, and saves it so: the format of a chain did not go up, since then it would have opened none of it.

6. **What one saves is the format's own preset.** A VST3's two halves save apart. They are kept in the layout of a `.vstpreset`, which has a place for each and the plugin's class at the front, so that another's is refused. A setting that was moved before anything played has not reached the half that plays, and that half is the one that saves it: it goes in a chunk of our own beside the two, which the layout allows for, and is played to it when it is opened.

7. **The tripwire knows them apart.** A file that stopped the program is left out until it is asked for again, by its name. A VST3's has `.vst3` after it, and a CLAP's has nothing, so what was left out before still is and one that will not open as one format may be tried as the other.

8. **Whether it has an editor is found out by asking for it.** The format has no other way to say, and to make one takes time and leaves things behind. It is taken to have one until it says it has none, and then it is not asked again.

9. **Ours are told they are copies as a CLAP of ours is.** A chain tests a sound on copies of what it holds, which must not be seen as instances of their own. There is an interface of ours for it (`kit/vst3/src/held.rs`), asked for when one is started, that another maker's plugin does not ask for and another host does not answer.

## What this gives up

- Effects only, and no notes, as with a CLAP. A VST3 that says it is an instrument is not listed.
- Editors are shown on Windows, in a window apart. On Linux a held VST3 is played and shows none, since the format has it draw through an event loop of its host's that this has not got. On macOS no VST3 is held.
- The sound is asked for in two channels, and one that will not have that plays in what it has. No more than two are ever sent through it.
- The parts of a VST3 that draw a setting's list of programs or tell a host which note is how loud are not read.
- What was tried: ours, a strict one written from the format's own rules (`kit/hold/tests/awkward`), and, on 27 December 2026, twenty-four by two other makers that were on the machine: MSED and CurveEQ by Voxengo; and Retrologue, Groove Agent SE, HALion Sonic, SpectraLayers, WaveLab, a metronome, seven modulators and the nine in Cubase's `vintage-plugins` by Steinberg. `cargo run --release -p kit-hold --example kit-hold-tried -- FILE [NAME]` is what tries one, in a process of its own. Two things were wrong, and are mended:
  - Three files took the process down as it ended, because they were never told that they were done with. `Library::leave` tells every one that nothing is held from, and a chain calls it as its own library is let go of. A file stays loaded all the same, for the reasons in 0019. Ours count who has them open, since a host and a chain may each have the same one.
  - MidiGate writes 256 samples past the end of a 512 sample block when a note falls in the middle of it with another down. Every channel now has a block of room either side.
- Four files list no plugin outside the program they came with (Cubase's own set and WaveLab's, LoopMash FX, the ambisonics converter), and are refused in words. Groove Agent SE and HALion Sonic played silence, having no sound loaded. No CLAP by another maker was there to try.
