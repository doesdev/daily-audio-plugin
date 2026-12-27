# What is new about Inrush

## What is new

Inrush is an instrument whose every key switches a transformer on, and what is heard is the iron itself. Each key drives its own winding at half its pitch; the core stretches as it is magnetised, either way (magnetostriction, why a mains transformer hums at twice the mains), so its hum lands on the key, and the stretch rings a stack of plates the cores are bolted to, some of them loose enough to rattle. A key switched on near the moment its voltage crosses nought leaves the flux a whole swing off centre, so the core is driven past full for the first moments of the note: the inrush. The note starts with a growl an octave under itself, buzzing where the core is full, and settles onto its hum as the flux drifts back to the middle over Settle. How hard a key is played sets how full its core runs; Inrush sets how near the worst moment each key switches on; Memory is how much a key's core keeps of where its last note was cut off, so the same key played twice can start with a roar or with hardly any, depending on which way it was left.

A sound of a person's own can be bolted to every key's core. A core switched on off centre jumps, and the jump strikes the sound at the key, so the inrush is the hammer: how hard it lands is how far off centre the flux starts, and with Memory up that depends on how the key was last let go. The hum is what is left as the sound dies.

## Nearest existing things

- **Transformer hum, recorded.** Odin's Box (Pianobook, free) is three Kontakt instruments "created from a transformer with an audible hum", sampled with two microphones and then manipulated (https://www.pianobook.co.uk/packs/odins-box/). Nothing is modelled: no core, no switching on, and a key does not change how full the iron runs. Sound libraries of electrical hum are the same.
- **Hum made in a patch.** Andy Farnell's "Designing Sound" makes an electrical hum from two oscillators near 100 Hz, beating and hard clipped, with sparks, as a sound effect with no keyboard (https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/8375/designing_sound.zip/practical16.html).
- **Electromagnetic fields played.** Eternal Research's Demon Box ($999, hardware) picks up the fields of motors, magnets and coils with 33 inductors and turns them into audio and control voltage (https://www.popsci.com/gear/the-eternal-research-demon-box-turns-the-hum-of-electronics-into-music/). It listens to devices; it models no core.
- **This line's own iron.** Lamina (2026-12-09) hears a core's magnetostriction as an effect: the bass going through a transformer sings at twice its pitch. Inrush takes the same voice and makes it the instrument, with what an effect cannot have: a winding switched on, the flux left off centre by the moment it was switched, the growl an octave under while it drifts back, and a core that remembers how it was left. Wound Bells (2026-12-10) is struck coils; nothing in it is switched on.
- **Inrush as engineering.** Inrush current is a fault every power engineer guards against; papers on its cause and its decay (the flux's offset, the winding's resistance, remanence) are many. None turned up that plays it.
- **Patents.** US 2,015,363 (1935) and US 3,255,293 (1966), electric musical instruments with magnetic parts, turned up by searching for tones made by magnetostriction or transformer cores; both lapsed by age, whatever they claim. Not a lawyer's reading.

## Where I looked

- The web, on 2026-12-11: synthesizers or instruments of transformer hum; magnetostriction as a sound source; inrush current as an attack or in sound design; transformer hum in procedural audio; patents on tone generation by magnetostriction or a transformer core.
- Read: Odin's Box's page, Farnell's Practicals 16 (electricity) and 21 (motors), the Demon Box piece, Rast Sound's Transformer (a resonator effect, nothing to do with iron), KVR's listings of Iron Transformer (Bram) and Flux-Audio's HYSTERESIS (both a core's hysteresis as an effect, no switching on, no voice of the iron).
- First taken up and dropped the same day: a transformer whose core heats with what goes through it and saturates sooner as it warms, over seconds. 13x's MELTDOWN (free) is "a free analog-style saturator with a temperature" that "rises in about four seconds and falls in about nine", with an IRON source among its five (https://13x.audio/meltdown). Then a coil tuned under a note whose core lifts it onto the note and holds it there (a jump resonance): the Infamous Duffer is "a duffing oscillator driven by the input" (https://ssj71.github.io/infamousPlugins/plugs.html), which has the same jump in it. Both are in the backlog under Dropped.
- Not looked at: KVR's whole instrument catalogue by hand, and Reaktor's user library, where a patch of this could hide.

## What would change this

An instrument, a patch or a sample library whose notes are a modelled core switched on, with the flux's offset at the start (an inrush) heard as the note's attack, or whose voice is a modelled core's magnetostriction played from a keyboard. A Reaktor or Max patch is where it would most likely be, and nothing searchable said so.

## Against the best of its kind

The best of the field, physically modelled instruments that make a note from a modelled object rather than an oscillator: Applied Acoustics Systems' Chromaphone 3 (paid) and RipplerX (free); `benchmark.json` has each.

- **The picture.** Every note's flux over the last four seconds: the centre it swings about and how far it swings, against the lines where the core is full. A note switched on at the worst moment starts with its swing hanging past the line, and is seen to drift back to the middle as it settles. None of the leaders draws what its object is doing over time like this. Under in that the plates themselves are not drawn, nor a sound ringing on them.
- **Precision, compare, explains, fits.** The kit's: typed values, fine drag, undo, A and B, every setting's line at the foot, resizing. A and B and the history are forgotten when the editor is closed (`docs/design.md`).
- **Character.** The house look, and a voice none of them has. With a sound of a person's own on the iron it is a struck instrument over a hum, with up to 24 overtones. Under: one object and one sound at a time, where the leaders have many models and layers, no filter or envelope past what the iron does, and nobody has listened to it.
- **Presets.** Eleven that show the inrush and the memory, five of them on a sound they bring. Under: the leaders ship hundreds.
- No modulation, which the kit has not got.
