# What is new about Brimful

## What is new

Brimful is a limiter that shows what its bands do to the balance of the mix, and lets that be given back. Its three bands are ridden apart into one ceiling, as several limiters' bands are; what is new is that each band says, as it plays, where it now sits in the balance against where it came in, and **Hold** gives each band back as much of its place as is wanted, over a few seconds, while it is still ridden moment by moment. No limiter found shows the lean its bands leave, and none offers the slow making-good of it beside the fast riding.

Two smaller things are its own as built here. Its ceiling is held to a meter that reads 32 points between samples, with no limit on its length, on sounds built to defeat a ceiling; the leaders give their word on true peak and nobody found has measured them. And its shape was found on one person's own loudest mix, by ear and by a measure of distortion carried from loud bands into quiet ones (`docs/limiter.md`), against the chain he masters with: he heard it as technically superior to that chain.

The giving back is not new as a method: it is Earl Vickers's spectral balance compensation for multiband compressors (AES 129th Convention, 2010), whose patent has lapsed (below). It is new in a limiter, with a picture of what it gives back.

## Nearest existing things

- **DMG Limitless** (https://dmgaudio.com/dl/DMGAudio_Limitless_Manual.pdf): up to six bands, each with a fast and a slow limiter, and a Separation control for how far the bands go their own way: at 200% the band that needs most changes more and the rest less. That bounds how far the bands part moment by moment; it does not restore the long-term balance, and nothing shows what the bands did to it. Its picture is peak level across the spectrum, with the part taken shaded.
- **iZotope Ozone 12 Maximizer, IRC 5** (https://www.izotope.com/en/learn/inside-ozone-12): four bands with different timing in each, to pump less. No picture or control of the balance the bands leave.
- **Tone Projects Uni-L** (https://www.toneprojects.com/download/Tone_Projects_Uni-L_Manual.pdf): the other way round: three bands are read, and one gain on the whole sound is steered by them, so the tone cannot shift at all. Brimful at a Hold of 100 keeps the balance on the whole while still riding each band apart, which one gain cannot.
- **Tokyo Dawn Labs Limiter 6 GE** (https://docs.tokyodawn.net/limiter-6-ge-manual/): a peak limiter whose multiband mode balances three bands across each other so its brick wall still holds. On the owner's masters, after Kraftur.
- **Soundtheory Kraftur**: three bands bent apart and a last soft clip; Brimful's borders and pushes are its settings on the owner's mix. It bends the waveform where Brimful rides a gain.
- **Vickers, spectral balance compensation** (https://aes2.org/publications/elibrary-page/?id=15633; US 8,634,578, https://patents.google.com/patent/US8634578B2/en): a slow make-up gain per band of a multiband compressor that restores each band's long-term level. Hold is this. The patent's record shows it lapsed for an unpaid maintenance fee from 21 January 2026, and its divisional US 9,673,770 lapsed on 6 June 2025; the divisional between them was abandoned. This is not a lawyer's opinion.
- **Earlier multiband limiter patents**, such as US 4,843,626 (automatic limiting threshold compensation, filed 1987), keep the total output level whatever the balance; long expired, and a different thing.

## Where I looked

- The leaders' own manuals and pages, read for `docs/limiter.md` on 7 and 8 December 2026 and again for this: FabFilter Pro-L 2, iZotope Ozone 12, DMG Limitless, Newfangled Elevate, Tone Projects Uni-L, Weiss DS1-MK3, Tokyo Dawn Labs Limiter 6 GE and Soundtheory Kraftur.
- Reviews of Limitless in Mix, Sound On Sound and MusicRadar, for what its Separation does.
- Web searches for a multiband limiter that keeps or restores the long-term tonal balance, and for one that shows the tonal shift its bands cause.
- Google Patents and the USPTO's record, for spectral balance compensation and multiband limiting; the Vickers family's legal events, read on 9 December 2026.

Not read: Waves L3, PSP Xenon, Voxengo Elephant, Leapwing LimitOne, sonible smart:limit and others named in `docs/limiter.md` as gaps.

## What would change this

- A limiter that shows each band's place in the balance, or gives the balance back slowly while its bands still ride, would make Brimful's first claim not new. Any of the unread limiters above could be one; smart:limit's guidance by genre is the likeliest to come near.
- The Vickers patent being reinstated: a lapsed patent can be revived on petition. Hold would then come out until it is settled.
- The leaders measured holding their ceilings as finely, which would make the second claim a match and not a lead.

## Against the best of its kind

The best of its kind are Pro-L 2, Ozone's Maximizer and Limitless (`benchmark.json` has each point in full).

- **The picture.** Each band over 4, 10 or 30 seconds or all since it was opened, as it came in and as it went on, its mark, and where it sits in the balance, with the ceiling's work and the most of it under them, and any moment of it read by pointing. Pro-L 2 shows level and gain reduction over time for the whole; Limitless peak level across the spectrum. None shows the balance. Under them a loudness lane, chosen by the owner on the design canvas: now and over three seconds against the target, across the same length as the bands, with integrated, range, true peak and PLR in words. Pro-L 2 and Limitless draw loudness over time too; neither beside what each band is doing. Meets.
- **How the ceiling is held.** On the face, as the owner chose on the design canvas: a line of four notches for playing and one for a file, each with its cost under it, a link that makes the file what is heard, and yellow where it will not be. Limitless and Elevate play their best at a small cost and need no such choice. How the others treat a file that differs from what was heard was not read for this, so nothing is claimed against them. Under: Pristine is heavier than theirs are said to be, at a quarter of a core at 48 kHz, Fair and Fine have been heard and approved by one person, and the costs are multiples measured on one machine.
- **Precision.** Every setting is a kit value: typed, fine, a default a double click away. Meets.
- **Compare and recover.** Undo, redo, A/B and Match from the kit, and the linked level knob plays harder at the same loudness. Hear plays what was taken alone, or one band. Meets.
- **Explains itself.** Every setting says what it does at the foot, and each band says in words how it is pushed and where it sits. Meets.
- **Fits the screen.** Scales whole, three densities. Meets.
- **Character.** The house look; the balance in words is its own. Under: one person has heard it, on one mix.
- **Presets.** Seven of its own, by use, and an Init that does nothing to a sound under full scale. Under: the leaders ship many by genre.
- **Set from the song.** Learn finds the broad settings for a mark a person names, or one taken from a record that plays, by playing the loudest stretch through itself each way and counting the damage that is heard. sonible smart:limit learns in seconds too, towards a genre or a reference loaded as a file, neither of which is here. Under, and nobody has listened to what it finds.
