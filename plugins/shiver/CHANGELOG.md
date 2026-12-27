# Shiver: what changed

## 0.5.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Shiver opens with.
- In the Mix's sheet you can hear one band alone, or only what Shiver changes, in a band or in the whole sound. A render is never touched by it.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- What the Sidechain listens to can be shaped with six bands of an equaliser, from Bands in its sheet: a lift, a dip or a cut as steep as 96 dB an octave, each on both sides, the left, the right, the middle or the sides. The sound you hear is not filtered. The strip shows what is followed as it is heard.
- With Oversampling on Auto, a change of rate passes unheard. Each could leave the low end very slightly off for a moment, some 50 dB down.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.4.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Shiver stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Shiver or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Shiver's presets.

## 0.3.1 (2026-12-25)

- The valve no longer pushes the sound off centre. Pushed hard it left a steady offset under the sound, too low to hear, that took headroom and could click where a clip was cut. The wire rings and howls as it did.

## 0.3.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.
- The Sidechain sheet has a third choice, Sent: listen to another DAP plugin, picked by name, with nothing routed. Projects saved before open as they were.
- A number too wide for its column is drawn smaller with its unit beside it. It could be cut off at the top with the unit under it.

## 0.2.3 (2026-12-10)

- The manual names no maker of amplifiers.

## 0.2.2 (2026-12-06)

- The words at the foot of the sheet no longer show the top of a third line under the second when a long one is drawn small, as it is beside a busy row of buttons.

## 0.2.1 (2026-12-03)

- The window opens a fifth larger than before, 984 pixels wide where it was 820. It can still be dragged to any size.
- Icons sit in the middle of their buttons: the chain on the link button and the bars on the Mix by band button were a few pixels to the right, and a few others a pixel high or low.
- A setting linked to another instance catches up if the message that it moved was lost, which could happen on a busy machine.

## 0.2.0 (2026-12-02)

- The Sidechain switch has a round button set inside it that opens a Sidechain sheet. There you choose which part of the sidechain, or of the input, shakes the wire (all of it, its middle or its sides), and between which two pitches, by dragging the edges of a strip that shows how loud that sound is at each pitch. The sound itself is not filtered and nothing is made late.
- Hear it plays what is followed, by a click or for as long as it is held, so the rest can be set by ear.
- Four new settings for a host to automate: Part followed, Followed from, Followed to and Hear followed. Projects saved before open as they were.

## 0.1.2 (2026-12-01)

- A host that works in doubles (64-bit) is given its sound back in doubles. Bypassed, or wherever the plugin leaves the sound alone, it comes back exactly as it went in, where it was rounded on the way through.

## 0.1.1 (2026-12-01)

- A quiet sound through the valve wired as a triode no longer has a hiss under it that stayed put as the sound fell: 155 dB under full level, so only 90 dB under a sound 66 dB down. It now goes down with the sound.
- The wire's ring is worked more finely, which matters most for a long Ring at a high rate.
- A mix by band costs about a third of what it did, and a change of band fades from the old to the new where it stepped across in thirty small steps.

## 0.1.0 (2026-12-01)

- First release: a valve whose grid wire is shaken by its own loudspeaker, so hits leave the notes after them shimmering, the wire rings like a small bell, and turned far enough the valve howls.
