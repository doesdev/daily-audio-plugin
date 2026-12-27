# 0026: Notes in a chain

2026-12-27

Kit Chain held effects and passed no notes on, so an instrument could not be put in it and nothing in it could be played. This is how notes reach the plugins in a chain, how they stay with the sound, why none is left hanging, and what an instrument does to the sound that comes to it.

## Decided

1. **What is played is kept, and each plugin reads it for itself.** What the host sends is written once, with when it was played, in a ring beside the ones the sound is kept in. Each plugin has its own place in it and reads up to the moment its sound is at, so a note comes to it as late as the sound does. It reads by count and not by time: where a change to the chain makes a plugin wait longer or less, it goes on from the note after the last it had, so none is played twice and none is missed.

2. **Whoever comes in is told how things stand.** A copy that stands in for a plugin that was moved, one that was just put in, and one that hears notes again are first told which keys are down, and where the pedals, controllers, bend, pressure and program are. How things stand is kept beside the ring and not read back out of it, since a key may have been down for longer than the ring goes back.

3. **Nothing is left hanging, because whoever stops being played to is told so.** A plugin taken out has gone with what it held. One told to hear no notes, and all of them when the host starts afresh, is sent a note off for each key it has down and its pedals up. Those are sent one by one and not as one word for all notes off, which a plugin may take or leave. Each plugin's own list of what it has down is kept, so that no more is sent than is needed.

4. **A step that rests goes on hearing.** It is as it was before: a plugin that rests is still run, so that it is warm when it is wanted. So when it plays again only the keys still down sound, and what was let go while it rested is let go.

5. **An instrument adds to what reaches it.** In place of the sound is what a host does with an instrument at the top of a track. In a chain it would throw away all that came before. So what it makes is added, and what is round it is for what it makes: Mix and Trim are of the instrument alone, and there is no matching, since what goes in is nothing it can be brought to. In lanes side by side it is one share, as everything there is.

6. **Whether one hears the notes is a choice, and it is on.** With two instruments in a chain a person may want to play one and not the other, and there is nowhere else to say so. For an instrument it is on the sheet. An effect of ours takes notes too, for controllers it was taught, and there it is under More, where it is out of the way. A chain with it on everywhere is written to the letter as before.

7. **What is an instrument is what says it is, with no sound going in.** One that says it is both an effect and an instrument is held as an effect.

## What this gives up

- Notes a held plugin makes go to nobody. They would have to be written beside the host's, each for those after it alone and with its lateness, so there would be a ring for each plugin that makes any and a reader for each pair. Nobody has asked for it, and it is next.
- Only an instrument's first output is heard.
- A list of what is installed is made of names, with nothing opened (0019), so an instrument is marked in it only once it has been picked or is in the chain.
- Kit Chain is an effect. A host that lets only instruments be played to cannot play it.
- 512 notes and moves of a controller fit in a block for each plugin. More than that waits for the next, in order.
