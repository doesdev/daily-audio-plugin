# 0025: One core for a chain

2026-12-27

Kit Chain plays lanes side by side, and lanes do not need one another until they meet. A plugin that holds others can play each on a core of its own, and one of the leaders does where it is asked to. This is whether ours can with no more latency, and what was measured to find out.

## Decided

1. **The whole chain is played on the thread the host calls.** Lanes are played one after another.

2. **Sharing the work with no more latency means waiting for another thread, and that is not done.** The lanes have to meet before the block goes back. If a helper has not finished, the audio thread can wait for it, which is the one thing it never does here (`0014`), or go on without it. There is nothing to go on with: a plugin remembers what it has heard, so its lane can neither be left out for a block nor be played again by somebody else, and the helper may be stopped halfway through it.

3. **Nothing is said of several cores anywhere a person reads, but that there is one.** The manual says so under what it costs.

## What was measured

`cargo run --release -p kit-chain --example kit-chain-cores`: four lanes, each only a stand-in that takes time. The thread that plays keeps one and three helpers have the rest. All four are at the priority Windows gives professional audio. Blocks of 64 at 48 kHz, so one lasts 1333 us, for 20 seconds of each. The owner's machine, 16 threads, with other programs building at the time, which is hard on it and not unlike a full session.

| Each lane | Played by | Middle | 1 in 1000 | Longest | Blocks too late |
| --- | --- | --- | --- | --- | --- |
| 4 us | one core | 16 us | 145 us | 0.5 ms | 0 of 15000 |
| 4 us | helpers, woken for each block | 29 us | 733 us | 52 ms | 4 |
| 4 us | helpers, always awake | 4 us | 2224 us | 101 ms | 228 |
| 40 us | one core | 161 us | 1120 us | 1.5 ms | 4 |
| 40 us | helpers, woken for each block | 66 us | 858 us | 95 ms | 4 |
| 40 us | helpers, always awake | 40 us | 2401 us | 85 ms | 775 |
| 200 us | one core | 755 us | 1991 us | 2.8 ms | 77 |
| 200 us | helpers, woken for each block | 214 us | 1395 us | 72 ms | 21 |
| 200 us | helpers, always awake | 188 us | 2771 us | 26 ms | 840 |

- For light lanes, which is what most of ours are, waking the helpers costs more than they save.
- For heavy ones the middle is three to four times quicker, and fewer blocks are late.
- The longest is where it is lost. Every way of sharing had the audio thread wait 26 to 101 ms at least once in 20 seconds, for a helper Windows had stopped. On one core the longest was 3 ms, itself two blocks on a machine this busy, and a tenth to a thirtieth of the gap.
- Helpers kept awake are the worst of all, and hold three cores with nothing playing. Windows sets back a thread at that priority that never rests.

## What would be honest

One block of latency, told to the host. The helpers would then have a whole block to finish in, and one that has not would be late by a block and not hold up the song. It would be a choice, off unless asked for, for lanes that are heavy enough. It still needs an answer for the helper that is stopped for 50 ms, which one block does not cover. That is next if anyone asks for it. What a leader does here is not known: its manual says that several cores are only for lanes, may cost more than they save, and does not say whether they add latency.

## What this gives up

- A chain whose lanes together take more than a core cannot be played, where spread over several it mostly could.
- Hosts put tracks on cores of their own, so a second Kit Chain on a bus beside the first gets there today.

## How many it holds

It held twelve, and holds 64 now. Nothing but how some lists were filled stopped at twelve. What each costs in time and in memory, only where there is one, is in `docs/performance.md`: 64 of ours that do nothing are about 15% of a core. The river shows about eight side by side with their names, so a longer chain goes past the ends of the glass and has all of it in little underneath.
