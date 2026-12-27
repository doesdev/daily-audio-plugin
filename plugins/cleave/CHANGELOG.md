# Cleave: what changed

## 0.4.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Cleave opens with.
- In the Mix's sheet you can hear one band alone, or only what Cleave changes, in a band or in the whole sound. A render is never touched by it.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- Under Alike, Leans says which side is louder and by how much, on the glass and in the Stereo sheet. Samples that clipped are red in the Stereo picture.
- Iron on Steel folds less back into the sound at every oversampling setting, and on Auto it is given the rate it needs, which costs more of the processor. What folded could be as loud as 44 dB down.
- What the Sidechain listens to can be shaped with six bands of an equaliser, from Bands in its sheet: a lift, a dip or a cut as steep as 96 dB an octave, each on both sides, the left, the right, the middle or the sides. The sound you hear is not filtered. The strip shows what is followed as it is heard.
- With Oversampling on Auto, the low end stays put when the rate changes. Each change could push it off for up to half a second, most of all when driven hard, so a mix with a deep bass will sound a little different, and steadier.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.3.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Cleave stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Cleave or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Cleave's presets.

## 0.2.1 (2026-12-25)

- The valve no longer pushes its side off centre. With the Tube window set lopsided it left a steady offset there, too low to hear, that took headroom and could click where a clip was cut. As the plugin opens nothing changes.

## 0.2.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.
- The Sidechain sheet has a third choice, Sent: listen to another DAP plugin, picked by name, with nothing routed. Projects saved before open as they were.

## 0.1.0 (2026-12-13)

- First release: a note cut in two by its own harmonics. The even harmonics go through a valve to one side and the odd, with the note itself, through a transformer to the other, each keeping its own kind however hard it is pushed; in mono it is the note again, and a sidechain's melody can do the cutting.
