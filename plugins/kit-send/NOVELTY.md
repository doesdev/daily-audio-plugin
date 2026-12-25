# What is new about Kit Send

## What is new

Nothing, and it is not meant to be. Kit Send is a piece of the kit given away on its own. Every Daily Audio Plugin can send its sound to another as a sidechain; this is that and nothing else, for a track with none of the others on it. The owner asked for it on 25 December 2026. So the daily run's promise of novelty does not apply here, and this file says so rather than dressing a send up as an invention.

What it has that the nearest ones do not: there is no second plugin at the other end, since what takes the sound is any of the others with a sidechain; the ones taking it are drawn, by name, on the glass; and what is sent can be set for each part of the spectrum.

## Nearest existing things

- [Blue Cat's Connector](https://www.bluecataudio.com/Products/Product_Connector/): paid. Audio and MIDI between instances, applications and computers, with resampling and drift made up for, its latency told to the host, and a render that waits for the other end. A sender and a receiver, each an instance of it. It does more than Kit Send does.
- DDMF's SendIt, which comes with [Metaplugin](https://www.soundonsound.com/reviews/ddmf-metaplugin-3): paid. A sender on one track and a receiver on another, by channel number.
- [GrooveTransfer](https://www.kvraudio.com/product/groovetransfer-by-xeni-audio): a sender and a receiver paired through a shared list, up to 16 instances.
- Twisted Lemon's Sidekick: a compressor whose instances listen to each other by channel, with nothing routed. The nearest in idea: the listening is in the plugin that uses it. One plugin, not a line of them.
- A [request on FabFilter's forum](https://prod.fabfilter.com/forum/add-comment/8426) for just this, a send plugin that other plugins of the same maker can take as their side chain. It was not found to have shipped.

## Where I looked

A web search on 25 December 2026 for plugins that send audio between tracks with no host routing, and for plugins whose instances sidechain one another; Blue Cat's product page and manual; the KVR, JUCE and Steinberg forum threads those turned up. None of them was run here beside it. No patent search was made.

## What would change this

Nothing would make it new. What would change whether it is worth giving away is every host making a sidechain as easy to route as picking a name from a list.

## Against the best of its kind

Against Blue Cat's Connector and DDMF's SendIt, by `docs/design.md`'s seven:

- The picture: ahead. They show a list of connections and a level. This shows what of the track is going and who has it.
- Precision: every setting is a kit value: typed, stepped, fine with Shift.
- Compare and recover: undo, redo and A/B from the kit. The name and whose sound is taken are saved with the project and are not in the undo history.
- Explaining itself: every setting says what it does at the foot, and the glass says in words why nothing takes it.
- Fitting the screen: scales whole, three densities.
- Character: the house look; a send wants no more.
- Presets: five, each a part of a track something else is likely to be worked by.

Where it is under: between programs at different sample rates it sends nothing, where Connector resamples; a render does not wait for the sender, so it can be a block late as playing can; and it only goes to our own plugins.
