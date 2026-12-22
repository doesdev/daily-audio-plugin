# What is new about Rounds

## What is new

Rounds is an echo that rings the changes on what you play, as a tower of bells does. Its loop is a row of four to eight places in time with the song, and every time the sound goes round, the places are swapped in neighbouring pairs by the next change of a ringing method, Plain Hunt or Plain Bob. So each repeat is the one before it rung one change further: no place ever moves more than one step a repeat, the phrase is always nearly itself and never twice the same, and after a whole course (sixteen repeats of Plain Hunt on eight, a hundred and twelve of Plain Bob) it comes back round to the order you played. Because the changing happens inside the loop, everything going round is rung together: what you play now joins a row that the sound of a few repeats ago has already been carried through, so echoes of different ages, each rung a different number of changes, sound at once. Freeze stops anything new coming in and rings what is there for ever, at one level.

## Nearest existing things

- **BBCut's campanology cutter** (Nick Collins, "Further Automatic Breakbeat Cutting Methods", Generative Art 2001, section 4.4, https://www.generativeart.com/on/cic/ga2001_PDF/collins.pdf): the nearest found, and the reason this is not claimed as the first to cut sound in change-ringing order. CampCutProc "maintains the current permutation status according to the change ringing pattern", each bell an offset into a stored source, a breakbeat, which it plays block by block in the rows' order. The paper says it cannot do it to what is coming in: "the source cannot be shuffled and reordered by the cut procedure if it is, for example, the current audio in stream." It plays one row at a time from one source. Rounds rings inside an echo's loop, so the changes compound repeat by repeat on the sound itself, new sound joins the row as it is played, and rows of different ages sound together. Whether BBCut2's later live streams (CutStream1) can take a campanology procedure could not be read: its help pages refused the run's fetches.
- **LiveCut** (Smart Electronix, a plugin port of BBCut, https://www.kvraudio.com/product/livecut_by_smart_electronix): cuts the live input in time with the host, with "a mix of CutProc11 (classic gimical DnB) and WarpCut". Neither is a ringing method, and nothing is said of a loop that compounds.
- **The Bells** (Music Thing Workshop Computer, program 16, https://computer.musicthing.co.uk/programs/16-the-bells/): plays twelve ringing methods as a sequence of pitches and gates, and fixed recordings of a tower's bells. It is a sequencer; it takes no sound in.
- **Rob Godman, "Assigning English change ringing patterns (permutation) in acoustic and EA music"** (2009, https://uhra.herts.ac.uk/id/eprint/20193/): ringing patterns assigned to pitch, rhythm, dynamics and "entire sections of pre-composed material", in pieces whose "Audio is pre-rendered". A way of composing, not an effect.
- **Chase Bliss Habit** (https://www.perfectcircuit.com/signal/chase-bliss-habit) and **Newfangled Audio Recirculate** (https://www.soundonsound.com/reviews/newfangled-audio-recirculate): echoes whose loop holds a process, so "transformations that evolve more and more with each repeat". Theirs are pitch, filters, trimming, dropouts and grains; none reorders the loop's places.
- **Beat shufflers**: alter.audio Timetosser (https://www.soundonsound.com/reviews/alteraudio-timetosser) reorders sixteen captured beats by a few preset patterns, and de la Mancha's slix (https://www.kvraudio.com/product/slix-by-de-la-mancha) "plays slices out of sequence" at random. A pattern is the same each time and a random order can put any slice anywhere; neither steps on each repeat, keeps every slice within a place of where it was, or comes home.
- **Sonic Charge Permut8** (https://www.manualsdir.com/manuals/349728/sonic-charge-permut8.html?page=5): moves a delay's read position by bit operations, so "sudden jumps" and beat repeats. Its order follows the bits of a counter, not a method.
- **This line's own Pecking Order** reads its echo in an order other than as played, sorted once by pitch or loudness; Rounds' order changes every repeat and comes back.

## Where I looked

- The web, by what it does: "change ringing delay plugin audio slices permutation plain hunt", "change ringing Max for Live device or VST", "beat slice shuffle delay deterministic permutation each repeat returns to original order", "delay feedback loop permutes segments each pass adjacent swap", "github change ringing audio buffer reorder slices", "change ringing sequencer plain bob synth arpeggiator".
- Shops and makers: KVR (LiveCut, slix, Delay Rings), Plugin Boutique, Permut8's manual, Habit, Recirculate, Timetosser.
- Papers: "change ringing permutations applied to audio segments" across ICMC, DAFx and arXiv, which found Collins and Godman, a Durham thesis (Langford) that takes method ringing to pitch sets and plays tape in permuted durations, and papers on ringing as Hamiltonian cycles.
- Patents, by technique: a delay line whose fed back segments are reordered on each recirculation. Nothing came back that reorders; one title, US 7,259,316 "Effect system", could not be opened and is not known.
- Not read: BBCut2's help pages (refused), the rest of Permut8's operators, US 7,259,316's claims.

## What would change this

- BBCut2, or anything else, ringing the changes inside an echo's feedback so that they compound, which is the one part claimed.
- US 7,259,316 or another patent claiming segments reordered on each pass of a delay's loop.

## Against the best of its kind

The kind is an echo in time with the song whose repeats are cut and rearranged. The leaders are Permut8, the most played of the delays that rearrange their read, and Timetosser, which captures beats and plays them back in patterns (`benchmark.json`).

- **The picture**: exceeds. The course as a ringer writes it, turned on its side: one column a repeat, a line for each place's sound from repeat to repeat, the repeat now held in ink with the place that is sounding, and the way back to rounds counted off. Permut8 shows its operators and Timetosser its sixteen beats; neither shows where a slice will be next time.
- **Precision**: meets: every setting is a kit value.
- **Compare and recover**: meets, with undo, redo and A/B; under where the kit is, both forgotten when the editor closes.
- **Explains itself**: meets: every setting has a line in the foot and the glass says in words which repeat of how many is sounding.
- **Fits the screen**: meets.
- **Character**: meets: the house look.
- **Presets**: under: five, where Permut8 ships a library.

Also under: two methods, where a ringer knows hundreds; no calls (a bob or a single in a touch), which is what makes a long peal of different courses; and no Tone, so the repeats keep all their top.
