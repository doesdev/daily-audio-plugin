# 0021: Changing a chain as it plays

2026-12-25

Kit Chain holds up to 64 plugins, twelve when this was written (`0019`, `0020`), and a person moves them about while the music plays. Most plugins that hold others fade out, change and fade in, or let it click. This is how it is done here without either, and what it costs.

## Decided

1. **What is played is a plan**: who runs, in what order, what each hears and from how far back. It is worked out off the audio thread and sent there whole. The audio thread runs whoever is in it, fades from what one plan gives to what the next does, and makes and frees nothing.

2. **Every road through a chain is as late as the latest.** What each step hears is taken from a joint that far back, so there is one place where lateness is made up for and no delay to put in or take out as a step moves. A chain that gets less late stays as late as it was until the host starts it again, since starting again is heard.

3. **An edit is made in turns, and in each of them whoever is heard stays where they are.** Someone new comes in unheard and is faded to. Someone who leaves is faded from first. That is the whole rule, and every edit there is comes out of it.

4. **One that has to change places is stood in for by an understudy.** A copy is made from what the plugin saves, hears the last two seconds of what it would have heard in the new place on a thread of its own, faster than the song, and is faded to. The real one then moves unheard, gets used to where it is for two seconds, and is faded back to. It has to be the real one in the end: a person's hands, their automation and its open editor are on that one.

5. **Where there can be no copy, the sound dips.** A person can say so of a plugin that takes being copied badly, and one that cannot be copied is treated so.

6. **What is round a step is the chain's and not the plugin's**: on or off, the kit's Mix by band, matching and a trim, against what came into it held back as long as the plugin is late. So a plugin that has no Mix gets one, and all of them work alike.

7. **What a project keeps is words, and beside them what each plugin saves, never looked into.** A plugin that is not on the machine keeps its place and all it saved, and the sound goes by it.

8. **A name is written down before a plugin is run for the first time in a host, and rubbed out after.** One that brings the host down leaves its name behind, and is not run the next time until a person says so. That is a tripwire and not a wall: a process of its own for each would be a wall, at the price of a block's wait and a great deal of work.

9. **There is a second chain that nobody hears.** It is made of copies of every step, for a trial put through it from outside and for what would be missed, which is the last seconds played again without each step in turn. How far that is from the whole is told once both are as loud, or a step would be worth what it adds in level, which a fader does too. Played whole twice it does not come out the same where a plugin has chance in it, so that is measured as well and said beside the rest.

10. **A copy keeps quiet.** It is not offered as something to link to or listen to, and sends nothing. Both ends of that are ours: another maker's plugin does not know that it is a copy.

## What this gives up

- For about four seconds a plugin that is moved is run twice.
- A plugin that keeps something it does not save, a recording say, has an understudy without it, and the fade back is from one to the other.
- A split is not put inside a split.
- What a person turns in a held plugin's own editor is not in the chain's undo.
