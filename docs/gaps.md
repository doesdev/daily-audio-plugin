# The gaps most worth closing

From the audit of 26 December 2026, when every entry of `kit/benchmarks.json` and each `kit-*` plugin's `benchmark.json` was read against its tests and against what its leaders ship now. Of 83 entries, 30 meet the leaders, 53 are under and none is past them as a whole. Before it the count was 46, 37 and 1. Two moved up; most of those that moved down said in their own words that they were under.

Each entry has its own gap and next. This is the order to take them in: first what is wrong today in plugins people have, then what a person would miss most for the least work. Strike one out when it is closed.

## Wrong today

1. **A core is thrown off when Auto changes the rate** (`oversampling`). Measured on the kit's transformer on a made mix: about three changes a second, each leaving the low end wrong by a peak of 29 dB under full scale at half Drive and 13 at full, dying away over half a second. Held at one rate it does not happen. Every plugin that runs a bend with a memory through the oversampler wants looking at: a transformer, a coil, a valve.
2. **Level matching turns a tail down** (`level-match`). An echo or a room that rings on after the sound stops is turned down by up to 24 dB, and the next phrase starts that much too quiet.
3. **Shift in the middle of a drag makes the value jump** (`set-a-value`), in every editor.
4. **One gesture on two settings takes two undos, and undo after a flip can put B's value on A** (`undo-and-compare`).
5. **The ceiling reads a little over on a meter built on the standard's printed filter** (`a-ceiling-that-holds`): 0.21 dB on a held tone, 0.27 on noise driven hard, 0.04 on a made mix. The manuals say so now.
6. Kit Sides' solid bar takes no account of Sides from or Output. Kit Meters' count does not start with the song, as Brimful's does.

## A day or less, and met every day

7. The window's size kept, by plugin (`fits-the-window`).
8. The menu of a value on every control and every row of a drawer, which also lets bypass be learned by a controller (`a-values-menu`, `midi-learn`, `a-drawer-of-a-product-s-own`).
9. Presets: the next and the one before, a star, and putting back what was deleted (`presets`).
10. A band heard alone in the mix by band (`mix-by-band`).
11. The difference played in Kit Introspect (`looked-at`).
12. A level told past 0 dB (`read-a-level`).
13. Predelay in the kit's room and Kit Room (`reverb`).

## Days

14. A limiter's picture with a time that can be chosen and the most taken held (`a-limiter-on-its-face`), for Brimful, Kit Limiter and Kit Ceiling at once.
15. Oversampling with next to no delay for playing, and Best to be heard while playing (`oversampling`, `played-as-rendered`).
16. The kit's equaliser in front of what is followed (`sidechain-filter`).
17. The sound before the equaliser drawn behind the sound after (`eq`).
18. VST3 plugins held by Kit Chain (`held`), the largest here. First, five CLAPs by other makers tried in it, which is hours.

## Only a person or a real host can settle

Nobody has listened to much of this beside its leaders, and little of it has run in a real host: the sent sidechain with one track armed and one not, which song Cubase says it is, and whether a host says it is rendering.
