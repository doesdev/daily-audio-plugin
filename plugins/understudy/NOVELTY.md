# What is new about Understudy

## What is new

Understudy plays the hit your part left out. It learns how loud each place in the bar usually is over the last few times round, keeps the last time round as it was played, and where a moment falls further under what is usual there than Missing, it plays in that moment's place what was there the time before: the snare the drummer skipped, the bass note that did not speak, the same hit to the sample and at the same place in the bar. Everything played as usual passes as it was. A hit left out twice running is the part changing, and from the third time it is let go; Held keeps standing in every time, so a part that stops plays on from what was kept. Another track can say what is missing, a close mic for its room.

## Nearest existing things

- **Concealing lost audio by the beat**: a paper of 2002 from the Nokia Research Center (Streich with Ye Wang, https://smcnus.comp.nus.edu.sg/archive/pdf/1999-2002/2002_A_Drumbeat-Pattern_Based_Error_Concealment_Method_for_Music_Streaming_Applications.pdf), and Nokia's patents US 7,447,639 (https://patents.justia.com/patent/7447639) and US 7,069,208. When a packet of a stream is lost, the decoder fills it from a saved frame of an earlier drumbeat, "copying the stochastic parts (drums) from a previous beat". The nearest in technique. What is missing there is known from the network, and the encoder marks the beats ahead; nothing in it listens for a hit a player left out, and it fills a transmission's gap, not a performance's. Both patents were filed in 2001 and their claims are an encoder embedding a mark before each transient, which Understudy has no use for.
- **Repairing a stream from the song's own self-similarity**: the University of Ulster's "System and method for streaming music repair and error concealment" (EP 2 433 280, US 2012/0269354, https://patents.justia.com/patent/20120269354, priority 2009). A dropout of seconds is filled with the earlier passage of the same song most like the audio before it, found by clustering its spectrum and matching strings. The loss is found from the buffer running dry, not from the music; what fills it is found by spectral likeness, not by the place in the bar. Its status was not found; its claims are a way of analysing a file's self-similarity, which Understudy does not do.
- **Packet loss concealment for playing together over a network** (Sacchetto and others, AudioMostly 2022, https://iris.polito.it/bitstream/11583/2974075/2/AM22_paper_2860.pdf): predicts lost samples from the past and compares against repeating a pattern, which it says can make double beats. Again a known loss, and no bar.
- **Acoustica's Audio Fill** (https://www.production-expert.com/production-expert-1/acoustica-8-audio-fill-how-to-repair-audio-dropouts-gaps-and-damage): "Select the section you want to fill", and it is filled "with newly generated audio which is characteristic of the surrounding audio". Offline, by hand, and without the bar.
- **Drum replacers**: MeldaProduction MDrumReplacer (https://www.meldaproduction.com/MDrumReplacer), XLN Addictive Trigger (https://www.xlnaudio.com/addictivetrigger), Steven Slate Trigger (https://www.soundonsound.com/reviews/steven-slate-trigger). Each finds the hits that were played and replaces or blends them with samples; none of the pages says anything of a hit that was not played, and a hit not played is never found by a detector that waits for one.
- **Automatic accompaniment that substitutes a pattern** (US 5,696,343, an instrument that plays a stored style in place of one it does not have): patterns of notes, chosen by name, and nothing heard.
- **This line's own Force of Habit and Off Script**: the same habit (the kit's). Force of Habit moves a hit's level towards what is usual; Off Script sends what strays from it to an echo. Neither has anything to play where nothing was played, and a hit left out is silence to both.

## Where I looked

- The web, by what it does: "plugin automatically replaces missing drum hits from previous bar", "audio plugin fills dropouts in a loop with audio from the same position one bar earlier", "drum trigger plugin missed hits fill in automatically ghost notes from pattern", "Max for Live device replays previous bar when a drum hit is missed".
- KVR and the shops through those searches: drum replacers (MDrumReplacer, Addictive Trigger, Trigger, InTrigger, Drumagog), Max for Live loopers and retrospective recorders, BeatSeeker. None plays a hit that was not played.
- Papers: beat-synchronous packet loss concealment (the 2002 paper above), packet loss concealment for networked music (AudioMostly 2022, and a deep learning one on arXiv, 2007.07132), adaptive audio effects (as for Off Script).
- Patents by technique: "beat-synchronous packet loss concealment music repetition previous measure" and "detect missing note in repetitive musical performance and insert audio from previous repetition". What came back: Nokia's two concealment patents (filed 2001, their claims on marking transients in the encoder), the Ulster streaming repair (self-similarity of a file), an accompaniment pattern substituted for an absent one (US 5,696,343), audio performances regenerated (US 8,093,484), loop timing from audio events (US 7,592,533). None finds from the music that a hit is missing, and those whose technique comes nearest are about a stream's lost data. This is not legal advice.
- Not read: the Ulster patent's claims in full and whether it was granted (Google Patents refused the run's machine); US 7,069,208's own page.

## What would change this

- A product, patch or paper that plays, in a live part, what the same place held the time before when it finds from the music that a hit is missing. Concealment comes nearest and starts from a loss it is told of.
- A patent in force on filling a performance's missing beat from the previous bar, found by a patent office search rather than the web's.

## Against the best of its kind

The kind is fixing a played drum part: drum replacers (MDrumReplacer, Addictive Trigger, Trigger) and repair by hand (Audio Fill). They are the nearest things a musician reaches for when a hit is wrong (`benchmark.json`).

- **The picture**: exceeds. One time round the part: what is usual at each place, the part this time over it, and where it was stood in for, lit, with how loud. Trigger draws the waveform with a flag on each hit it found; a hit that was left out has no flag, and nothing on its glass says where one is missing.
- **Precision**: meets, with every setting a kit value.
- **Compare and recover**: meets, with undo, redo and A/B; under where the kit is, as both are forgotten when the editor closes.
- **Explains itself**: meets: every setting has a line in the foot, and the glass says in words what it has learned and what it is waiting for.
- **Fits the screen**: meets.
- **Character**: meets: the house look.
- **Presets**: under: five, each a use, where the replacers ship libraries of samples.

Also under: it can only play what was played before at the same place, so a hit the part has never had is never there to give; the take is the whole sound, so on a mixed loop what stands in is the whole moment from last time, other instruments and all; what it has learned and kept is forgotten when the song is started again; and the sound is held back about 46 ms, so it is for mixing, not for playing through live.
