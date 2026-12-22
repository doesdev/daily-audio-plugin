# 0012: A plugin may keep more with a project than its settings

2026-12-20

The kit saved a project as settings: an id and a value each. That is
all a daily plugin has had. A larger plugin has things that are not
settings: a pattern, a clip's edits, a plan it learned from the
audio, a scale someone made. The first one tried on the kit could
not save any of them, and could not open a project its own earlier
build had saved. This is how the kit takes both, for any plugin.

## Decided

1. **The settings are saved exactly as before.** `KIT1`, a count,
   the pairs. Every project a kit plugin has saved still loads, a
   build from before this still reads a newer project's settings,
   and a plugin that keeps nothing saves, to the byte, what it did.

2. **Parts after the pairs.** Each has a short plain name, a length,
   a sum of its bytes, and its bytes. What is in a part is the
   plugin's own business.

3. **Laid in rows no older build can misread.** A build from before
   parts reads on past the pairs, looking for the controllers
   settings learned and the groups they are linked in, by bits in
   each pair's id. The parts are laid in rows of a pair's size whose
   fourth byte, where an id's top byte would be, has none of those
   bits. So nothing a plugin keeps can be taken by an older build
   for a controller or a link, whatever its bytes are. It costs one
   byte in twelve.

4. **A state is read as far as it reads.** The lessons are from a
   month of a real plugin's projects opening as new. A host may hand
   over less than was saved, may give it a few bytes at a time, and
   may call the read at the end a failure though it gave what there
   was. So: every byte handed over is kept whatever the call
   answered; the settings that are whole are taken and the rest stay
   as they ship; a part cut short or whose sum is wrong is left out
   and every other part still loads. Only bytes that are no state at
   all are refused. Saving writes on when a stream takes less than
   it was offered.

5. **One reader for every format.** `state::load` and `state::save`
   are the only way in and out, for VST3, its controller, and CLAP.
   Two formats written by hand drift: one comes to open a project
   the other does not.

6. **An older build's projects.** A plugin that was something else
   before it was built on the kit says how to read what it saved
   then (`Plugin::adopt`). The kit asks only when the bytes are not
   its own, and takes back settings by id, the controllers they had
   learned, and parts. The next save is the kit's.

7. **The parts live on the host's side, not in the plugin.** The
   plugin's audio side is made anew whenever the host sets it up
   again, and saving must not wait for it: some hosts save at every
   change, while playing, and a save that took hold of the audio
   side would be heard. So the parts are held beside the settings
   (`Keep`), written there by whatever changes them, and a save
   reads only that.

8. **The audio thread reads something built for it.** It cannot
   parse bytes or wait for a lock. Whenever the parts change, the
   plugin makes what `process` needs of them (`Plugin::build`), off
   the audio thread, and that is handed across whole. The audio
   thread swaps one pointer at a block's start and reads it
   (`Block::kept`), is told when it is new (`Block::kept_is_new`),
   and never changes it. What it was reading before is let go only
   by counting down: the host's side holds everything it has handed
   over until the audio thread has let go, and frees it there.

9. **A project an earlier release saved** (added 22 December 2026). `Plugin::adopt` is for what a plugin saved before it was built on the kit. A plugin already on it may also change its mind: some settings follow others, or something it keeps, and a release that moves what they follow should move them in a project whose owner never touched them. `Plugin::reopened` is given the settings and the parts as saved and may change the settings. It sits in `state::load`, the one reader (5), so the two halves of a VST3 and a CLAP agree, and it runs before anything has read the project: done by a side afterwards it would be an edit, told to the host and marking the project changed.

## What this gives up

- What `process` reads of its parts it cannot change. A plugin whose
  audio side learns something worth saving (a plan made from what it
  heard) has to send that back to be put, which needs the road off
  the audio thread that comes next.
- Every change to a part builds the whole of what `process` reads
  again. For a pattern that is nothing; a plugin with one very large
  part that changes often would want to split it.
- A part is bytes with a sum, not a schema. What an older build of a
  part meant is the plugin's to know.

## Not done here

- Nothing puts a part yet but opening a project: the editor's page
  and a plugin's own workers get `Keep` in the work that follows.
- A/B and undo are still forgotten when the editor closes. They can
  now be parts.
- The suite does not yet hold every plugin to a state with parts it
  does not know loading as it did without them. The kit's own tests
  do, for both formats.
