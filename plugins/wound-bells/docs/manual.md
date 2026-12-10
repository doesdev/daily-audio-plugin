# Wound Bells

An instrument of struck coils, every key wound on one core. Each key
is a coil and a capacitor that rings when it is struck, as a bar or a
bell does. A coil's core fills as it rings, and the fuller the core,
the higher every coil on it rings. So a note struck hard starts sharp
and settles onto its pitch as it dies, a note struck softly rings
true, and a loud note pulls every other note still ringing up with
it, and lets them back down together. It is in VST3 and CLAP, for
Windows.

![The editor](images/editor.png)

## Getting started

Play a chord softly and let it ring, then strike a low note hard
under it: the chord lifts and settles with it. Play the same key
softly and then hard to hear one note bend itself. **Drive** is how
far it all goes; at nothing every key rings at its pitch however hard
it is struck.

It plays the 88 keys of a piano, A0 to C8. Keys outside them make no
sound. Eight notes ring at once; a ninth takes the quietest.

### The picture

Time runs across, the last few seconds, with now at the right. Up is
how far each ringing note stands off its own key: the dashed line is
on its key, then a semitone sharp, then an octave. Each note is a
line, heavier the louder it rings, and the notes ringing now are
named at the right; names that would sit on each other share a line.
A hard note starts high and comes down to the dashed line. When a
loud note is struck, every line that is ringing jumps up with it.

Under them is the core, as one bar, with how full it is and which
note it has bent furthest in words.

The bends are read from the sound itself, from each note's own coil
as it swings.

![Waiting to be played](images/waiting.png)

### Setting things

Drag a number to change it, hold Shift for fine, double-click it to
type one, or double-click its line for the default.

![The light theme](images/light.png)

![The dense layout](images/dense.png)

## The settings

**Body** is what each key is: a **Bar**, whose three partials are
those of a free bar, a **Bell**, with a bell's prime, tierce and
nominal, a **Drum**, with a membrane's first three modes, or
**Plain**, the key's own coil alone. Every partial is a coil of its
own on the same core, so a key's partials bend each other too.

**Ring** is how long a held note takes to fall 60 dB, played quietly.
Its higher partials ring shorter.

**Mallet** is how long the mallet stays on the key. Short is hard and
bright; long is soft and dark, and quieter on the highest keys, as a
soft mallet is on a real bar.

**Release** is how long a note takes to fall 60 dB once its key is
let go. The sustain pedal holds notes until it is lifted.

**Output** is the level of the whole instrument.

### The core

**Drive** is how hard a strike fills the core: the harder, the
sharper a loud note starts and the further it pulls the others. Soft
notes barely move whatever it is set to; a hard one at the default
starts about two semitones sharp on a middle key.

**Share** is how much of one core the keys are wound on. At all of
it, a loud note pulls every ringing note up with it. At nothing each
key has a core of its own and bends only itself.

![Drive held](images/held.png)

### The coil's window

![The coil's window](images/coil.png)

Coil, at the foot, opens the core: **Drive** again, with **Size** and
**Iron**, and a character to choose.

**Size** is the pitch at which a full strike fills a coil: keys under
it fill sooner. Wound Bells starts with it as high as it goes, so
every bass note fills the core alike and a low note pulls the others
about eight times as hard as a key near 1 kHz, and the treble less
again.

**Iron** is what the core is made of. Nickel, where Wound Bells
starts, holds straight and then gives way: a soft note rings true and
a hard one jumps. Steel bends early, rings shorter as it fills, and
holds back a little before it gives, so a soft strike rings a few
tens of cents flat before a harder one rises.

![On steel, a dip then a rise, in the light theme](images/steel.png)

A character is a kind of core to start from; it sets those three.
At rest puts them back. The small picture is one key's coil, A below
middle C, as it is set and as the core has it now. It is drawn far
wider than a struck coil rings, which would be no wider than a line,
so that how far it moves can be seen.

![The coil's window in the light theme](images/coil-light.png)

### Quality

**Oversampling** and **When rendering**, in Settings, set the rate the
coils run at. A coil bends the sound, and at a higher rate what it
adds does not fold back into hearing. Auto chooses the rate from the
settings alone, as the hardest note on any key would need it, so a
note that is ringing is never moved to another rate by what is
played. While playing, a partial that has rung down far under hearing
is let go to save work; a render at Best works every one out to the
end, and a render at As playing is what was heard.

**Bypass** is the power button.

## What it cannot do

Its notes go up, as a coil does when its core fills; only steel dips
a little first. Both sides of the stereo field get the same sound:
the keys are not spread across it yet. Each key has at most three
partials, and the strike is a mallet alone, with no noise of a hit
and no second body for it to ring into. Bends move about as fast as
a note settles: a strike lifts the others within a few hundredths of
a second, not at once.

## Troubleshooting

**Nothing bends.** Turn Drive up, or play harder: the core only
fills when a note rings loud enough.

**Everything bends too far.** Turn Drive down, or lower Share so each
key bends only itself.

**A high note is quiet.** Shorten Mallet: a long mallet takes little
of a high key's pitch.
