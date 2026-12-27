# Ironside: what changed

## 0.8.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Ironside opens with.
- In the Mix's sheet you can hear one band alone, or only what Ironside changes, in a band or in the whole sound. A render is never touched by it.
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

## 0.7.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Ironside stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Ironside or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Ironside's presets.

## 0.6.1 (2026-12-25)

- The sides stay centred while the bass moves their corner. They could be pushed off to one side of nought, which took headroom and could click where the sound was cut. The sound itself is the same.

## 0.6.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.
- The Sidechain sheet has a third choice, Sent: listen to another DAP plugin, picked by name, with nothing routed. Projects saved before open as they were.

## 0.5.2 (2026-12-06)

- The words at the foot of the sheet no longer show the top of a third line under the second when a long one is drawn small, as it is beside a busy row of buttons.

## 0.5.1 (2026-12-03)

- The window opens a fifth larger than before, 984 pixels wide where it was 820. It can still be dragged to any size.
- Icons sit in the middle of their buttons: the chain on the link button and the bars on the Mix by band button were a few pixels to the right, and a few others a pixel high or low.
- A setting linked to another instance catches up if the message that it moved was lost, which could happen on a busy machine.

## 0.5.0 (2026-12-02)

- The Sidechain switch has a round button set inside it that opens a Sidechain sheet. There you choose which part of the sidechain, or of the input, fills the core (its middle or its sides), and between which two pitches, by dragging the edges of a strip that shows how loud that sound is at each pitch. The sound itself is not filtered and nothing is made late.
- Hear it plays what is followed, by a click or for as long as it is held, so the rest can be set by ear. With Both, Mid and Side on the glass there is now Followed, which is the same switch.
- Four new settings for a host to automate: Part followed, Followed from, Followed to and Hear followed. Projects saved before open as they were.

## 0.4.3 (2026-12-01)

- The Stereo sheet has more to show when it is given the whole window (the small button beside Done): the picture drawn as Dots or as a Fan, Alike over the last ten seconds with any time under 0 filled in red, and how much of each pitch is on the sides, with Sides from as a line on it that you drag to where the bass is.
- A host that works in doubles (64-bit) is given its sound back in doubles. Bypassed, or wherever the plugin leaves the sound alone, it comes back exactly as it went in, where it was rounded on the way through.

## 0.4.2 (2026-12-01)

- Fixed: a low note through the core had a faint hiss under it, and the higher the rate the louder: with the core measured alone, 83 dB under a 30 Hz note at 192 kHz and 71 dB under at the rate a render at Best runs it. It is now 130 dB under or better.
- The choke on the sides is exact at a low corner and a high rate, where it was off by 117 dB under the sound.
- A mix by band costs about a third of what it did, and a change of band fades from the old to the new where it stepped across in thirty small steps.
- The picture in the Stereo sheet remembers a second of sound: what is playing now as before, and behind it, fainter the older, where the sound has just been. A moment that swings wide is seen to have.
- The Alike number is measured from every sample over the last third of a second, where it was a glance at the last few hundredths, so it holds still enough to read and can be quoted.

## 0.4.1 (2026-12-01)

- Rendered with When rendering at Best, Sides from keeps bass in the middle with no turn of phase at all: the middle is left exactly as it was. It adds latency to the render, which your host accounts for. Playing, nothing changes.
- With Mix set by band, the picture draws the bands' mean where it drew the plain Mix that was not being heard.

## 0.4.0 (2026-12-01)

- New: Mix by band. The small button beside Mix opens a sheet where the mix is set for each part of the spectrum: up to six bands, drawn by cutting one in two with a double click and dragging its borders. Only what Ironside changed is divided, so the sound that came in is never filtered.
- A mix by band adds latency, 5 to 40 ms as the bands need, shown in the sheet. With one band, which is the plain Mix, nothing changes and there is none.

## 0.3.0 (2026-12-01)

- New: a line under the Listen buttons shows how alike the left and the right are, from -1 to +1, and turns red below 0, where the sound would thin out on a single speaker.
- New: the round button before that line opens the Stereo sheet: a picture of left against right, the levels of the middle and the sides, and Mono.
- New: Sides from, in the Stereo sheet, takes the sides away below a frequency you set so the bass is in the middle alone. Off until you set it.

## 0.2.4 (2026-12-01)

- Fixed: the Transformer window opened in the sheet was cut off and given scrollbars when it needed more height than the sheet had, most easily seen with the rows set to dense. The sheet grows for it again, and nothing in it scrolls unless it is laid over the whole editor.
- Fixed: with the rows set to dense, the button that widens a panel sat partly under Done.

## 0.2.3 (2026-12-01)

- Nothing to hear. Two more tests hold it to this: the half it does not bend comes out untouched, and it puts nothing on a half that was silent.

## 0.2.2 (2026-11-30)

- With Source turned well up and the middle driven hard into the core, the middle no longer comes out louder than it went in: a full core holds back, as one fed from a resisting source does. Below the core's knee it sounds as it did.

## 0.2.1 (2026-11-30)

- Presets, linking and Settings open without moving anything, and a button by Done lays any of them over the whole editor.
- Cleaner between the middle and the sides: only what it adds goes through the oversampling filters now, so the sound itself keeps its level to the top of the band and both halves stay in step.
- Fixed: a level or a balance put back where it started stopped a hair short of it, which left a faint leak from one side to the other.

## 0.2.0 (2026-11-30)

- New: an Input level, and a knob for it and Output together, in the glass beside the meters. The inner ring is Input and the outer Output. Drag the knob and Input goes up while Output comes down by the same, so the core is filled further and the result is no louder. The link at its foot parts the two, and then each ring is dragged by itself.
- Output has moved from the row of numbers to the knob's outer ring. It is the same setting, and projects and automation keep it.

## 0.1.0 (2026-11-28)

- First release: the sides are wound on a transformer core the middle fills, so the middle's bass thins the sides' lows on each swing and a high note at the same level barely touches them.
