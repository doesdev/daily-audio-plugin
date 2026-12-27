# Kit Chain: what changed

## 0.4.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Kit Chain opens with.
- In the Mix's sheet you can hear one band alone, or only what Kit Chain changes, in a band or in the whole sound. A render is never touched by it.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.3.0 (2026-12-26)

- A preset is the whole chain. Save one and it has every plugin, how each was set, their order, how the sound is parted, and what is round each. Load it and the chain changes while the music plays; one undo brings back the one you had, as you had it. The list says which plugins are in each.
- What a song used comes back whole too. Press a Kit Chain under Songs and its plugins are there as they were, and Keep puts all of it among your own presets.
- Tidy no longer calls a chain "as it starts" when only the plugins in it had been touched, or two chains the same when only their plugins differed.
- A plugin put in after an undo always starts fresh. It could start with the settings of a plugin the undo had taken out.
- Presets saved before this version have no plugins in them, and leave the chain you have as it is.

## 0.2.1 (2026-12-26)

- Nothing you will hear or see: it is built with a newer compiler, and a few lines are written the way that one asks for.

## 0.2.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Kit Chain stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Kit Chain or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Kit Chain's presets.

## 0.1.1 (2026-12-25)

- Closed while it was still finding what would be missed, it could leave the plugins it held in memory until the host was shut. They always go with it now.

## 0.1.0 (2026-12-25)

- First release: put up to twelve plugins in one, ours or any CLAP you have installed, and move them, rest them or take them out while the music plays. The whole chain is one picture of your sound on its way through. Each plugin has a Mix, a trim and level matching of its own. Part the sound side by side, by pitch, into the middle and the sides, or into the hits and what follows, with different plugins on each. Ask what would be missed and it plays the last seconds again without each plugin in turn. Sixteen Hands let your host automate anything inside. Free.
