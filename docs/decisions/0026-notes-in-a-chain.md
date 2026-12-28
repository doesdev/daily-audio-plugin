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

## Since then: notes made in the chain (2026-12-28)

8. **What a plugin plays is kept as what the host plays is.** Each that makes notes has a ring of its own, written with when in the song each note is: the sample it played it at, less how late the sound came to it and how late it says it is itself. Whoever comes after reads it by the same rule as the host's, so a note is as late as the sound there and no later. One is never written sooner than the one before it, since a plugin that tells the wrong lateness would otherwise put a key up before it went down.

9. **Each plugin has one ear for all of it.** It reads the host's ring and those of the plugins before it, its own place in each and its own list of what each has it hold, told in the order they fall, the host's first where two fall together. Where it is to hear one in place of another, a key both have down stays down: that is what lets a stand-in take over with nothing struck twice.

10. **Who hears them is a choice, and it starts as it was.** Nobody, those after it as well as what is played, or those after it and only that. A plugin with a sound starts at nobody, so that no chain made before plays differently and a synth with a sequencer inside it does not play its neighbour unasked. One that is there for its notes, by its own word or because it gives no sound, starts at only that, since it would do nothing otherwise. Only what differs from that is written in a chain.

11. **Notes go the way the sound goes.** Every lane starts with what reached the split, what is made in one is not heard in those beside it, and whatever comes after the lanes hears what came out of any of them. One that rests is gone by.

## Since then: every output of an instrument (2026-12-28)

12. **It is either the first alone or all of them, and a chain says which.** An instrument with an output for each drum may look at which are listened to, and play the rest into its first. So a held VST3 has only its first switched on until it is told otherwise, as it always had, and then has every one. A CLAP has them all on whatever is asked, and is only listened to. Turning from one to the other means starting the plugin again, which the chain does under a fade.

13. **A chain from before plays as it did.** One that says nothing of outputs has the first alone, since an instrument that folds the rest into it would come back otherwise mixed, and one that does not would come back with sounds nobody had heard. An instrument put in from now on has all of them, since a kick that is missing is taken for a fault. An effect starts with its first, whatever else it has: the others are often the same sound another way.

14. **Each has a level and can be left out, and they are one sound after that.** The levels are turned as it plays, with no restart. An output nobody has said anything of is as it comes, so what a chain keeps is only what was changed, and an instrument whose next version has more outputs is heard whole. One channel goes to both sides at its own level. As many as 64 are heard.

## What this gives up

- One plugin hears at most eight: the host, and the seven nearest before it that play notes. The furthest off go first.
- A note comes back as a keyboard would have sent it: a pitch between two keys, or a pressure for each finger, that a format can carry and a keyboard cannot is not handed on.
- An instrument's outputs are mixed into the one sound that goes on. None of them can be sent down a lane of its own, or out to another track.
- A list of what is installed is made of names, with nothing opened (0019), so an instrument is marked in it only once it has been picked or is in the chain.
- Kit Chain is an effect. A host that lets only instruments be played to cannot play it.
- 512 notes and moves of a controller fit in a block for each plugin. More than that waits for the next, in order.
