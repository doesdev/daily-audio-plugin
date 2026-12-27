# What is new about Kit Chain

## What is new

Not a sound: it makes none of its own. The owner asked for it on 25 December 2026 as a piece of the kit given away on its own, so the daily run's promise of novelty does not apply, and most of what it does is what a plugin that holds others does. Three things were not found in anything else. The whole chain is one picture, with the sound at every joint of it by pitch at the same moment. A plugin that is moved while the music plays is stood in for by a copy that has already heard the last two seconds in the new place, so a room or a compressor does not start cold there. And it can say what would be missed: the last seconds are played again without each plugin in turn, and each is told by how far the sound is from the whole once both are as loud.

## Nearest existing things

- [Inter::State, by Ravine DSP](https://www.ravinedsp.com/features): paid. The nearest and in most ways the largest: three racks of eight, in series, side by side or by band, holding VST3 and AU. Its manual describes matching of each plugin that runs all the time by peak, RMS or LUFS, a scope and an analyser that lay what goes into a plugin over what comes out of it, eight scenes for each plugin that can be morphed between, eight macros and modulators. Its pictures are of one plugin, one rack or the whole at a time, not every joint at once. Nothing in it was found on what happens to the sound as a plugin is moved, or on what each is worth.
- [Blue Cat's PatchWork](https://www.bluecataudio.com/Doc/Product_PatchWork/): paid. Up to 64 plugins, VST, VST3 or AU, in series and in eight rows side by side, 40 mapped controls, an undo that can follow what is done inside a plugin. Levels in and out only.
- [dime, by time off audio](https://www.kvraudio.com/product/dime-tt-by-time-off-audio): paid. Parts the sound into hits and what is held, with up to four plugins on each. So that way of parting is not new here.
- [DDMF Metaplugin](https://www.soundonsound.com/reviews/ddmf-metaplugin-3): paid. Anything wired to anything, instruments too.
- [Waves StudioRack](https://bedroomproducersblog.com/2020/05/29/waves-studiorack/): free. Racks side by side, by band and by middle and sides, with macros.
- [Chainix, by Remi Blaze](https://www.kvraudio.com/product/chainix-by-remi-blaze): paid. Eight effects of its own and nobody else's, moved while playing under a fade of 20 ms. The fade is not new here; who is faded to is.
- [Blue Cat's tutorial on watching a chain](https://bluecataudio.com/Tutorials/Tutorial_EffectsChainMonitorWithMultiSeries): the picture of a whole chain, made by hand from an analyser put between every two plugins.
- [US 11,423,870](https://patents.google.com/patent/US11423870), InMusic Brands, listed there as lapsed for its fees: going from one preset to another in an effects unit without a gap, with the old one's tail still running beside the new. Read as a summary of its first claim. It does not say that the new one has heard anything before it is heard.
- Listening for what an effect changes by taking its input from its output is [old practice](https://www.soundonsound.com/techniques/reaper-which-plug-ins-make-difference), done by hand and one at a time.

## Where I looked

Thirteen web searches on 25 December 2026: plugins that hold a chain of others, splitting into hits and what follows, moving a plugin while it plays, matching each plugin in a chain, analysers for every slot, ranking what each effect is worth, and the last three again for patents. The makers' own pages of Inter::State and PatchWork were read, and Inter::State's manual by searching its text for these things; the KVR pages of dime and Chainix. The others are known from reviews and listings. None was run here beside it. No patent database was searched, only the web for patents.

## What would change this

A chain that draws every joint at once, or that warms a copy before it is moved to, or that plays itself again without each of its parts. Inter::State's manual was searched and not read through, so it is the first place to look.

## Against the best of its kind

Against Inter::State and PatchWork, by `docs/design.md`'s seven:

- The picture: ahead on the whole chain, which is the picture and is worked by hand. Under on one plugin: Inter::State lays the wave and the spectrum of in and out over one another and has settings for both, where this has 32 bars.
- Precision: every number is a kit value; a held plugin's settings are typed, stepped and undone as the chain's own are.
- Compare and recover: undo and A and B cover the whole layout, what is on and every step's Mix and trim. Under: what is turned in a held plugin's own editor is not in the undo, which PatchWork can do, and A and B do not keep the settings inside held plugins. No scenes.
- Explaining itself: the foot says what is under the pointer, a step that is not playing says why, and a chain can be asked what each part is worth.
- Fitting the screen: scales whole, three densities.
- Character: the house look, one tone.
- Presets: under. One of your own is the whole chain with everything each plugin saves, loaded as it plays and undone in one step, and the chain of any song you have saved comes back the same way. But none come with it, and a preset of one plugin and what is round it cannot be kept. Both leaders have both.

Where else it is under, said plainly: notes that a held plugin makes go to none of the others, and it is not an instrument itself, so a host will not put it where an instrument goes; no wiring of anything to anything, and a split cannot be put inside a split; one core, where one leader can use several for lanes side by side (`docs/decisions/0025-one-core-for-a-chain.md`); nothing that moves by itself; a plugin that crashes takes the host with it, as in every one of the others as far as their pages say. Twenty-four VST3s by two other makers have been tried in it, in the tests' own programs and not in a host, and no CLAP but ours.
