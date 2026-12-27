# Kit EQ: what changed

## 0.9.0 (2026-12-26)

- The window opens as large as you last left it, in any host.
- Right-click any setting, a pill or a switch as well as a number, for one menu: put it back, copy it, lock it against presets, link it, learn it to a controller, and what your host offers for it. Settings has a list of every controller you have bound.
- Arrows beside the preset step to the next and the one before. Presets can be starred and tagged, and the list narrowed to either. One you deleted or saved over can be put back, and any preset can be what a new Kit EQ opens with.
- A level over 0 dB says how far over it is, "+3.2 dB" for one, where it stopped at 0. The clip lamp can be put out with Enter or Space as well as by a click, and a screen reader is told whether it clipped.
- Type a note for a pitch (A4, Bb3+20), or a multiple or a sum of what is there: x2, /2, ++3, --3. A run of the mouse wheel is one step to undo, and Always fine works for the wheel and the arrow keys as well as a drag.
- Linked settings can keep the distance between them: choose Same distance where you link them.
- Linked settings no longer end up apart when two of them are moved within a second or two of each other, or when one is moved just before it is linked.
- Beside Out is how many samples have clipped, put back with the lamp by one click. Both are for what goes over full scale, and no longer for a sound held right at it. A level just under it reads 0, where it read -0.
- Under Alike, Leans says which side is louder and by how much, on the glass and in the Stereo sheet. Samples that clipped are red in the Stereo picture.
- The equaliser's picture shows what its bands do to your sound: a dash across each column is how loud that pitch was going in, over the column where the bands took some away and under its top where they added. Low notes are drawn far more finely, so 40 and 50 Hz are two notes and not one lump. **Before the equaliser**, in Settings under Look, puts the dashes away.
- Level matching goes by how loud the sound is to the ear, and not by its level alone. More bass no longer turns everything else down so far, and more treble is no longer let through too loud.
- Level matching leaves what rings on alone. Once the sound stopped it turned a tail down, by up to 24 dB, and the next phrase started too quiet.
- Hold Shift part way through a drag and it slows from where it is. The value used to jump.
- One drag or press that moves two settings or more is one step to undo, and A and B each undo only what was done to them. Undo on A could bring in a value that only B had had.

## 0.8.0 (2026-12-26)

- It is kept with each song. Whenever you save a project, how Kit EQ stands on each channel is kept by itself, under the song and the channel. In the presets, Songs finds it again from any other project, by any word of the song, the channel or a value: point at one to hear it, press it to load it, or Keep it among your own. Every plugin there reads out what the other DAP plugins on those channels were set to. On until you switch it off in Settings, under Songs, for Kit EQ or for every plugin.
- Tidy, among the songs, lists what could go and why, takes it out in a press and puts it back in another.
- Your presets, and what songs used, can also be in a VST3 host's own preset list: In the host, in Settings under Songs. Off until you ask. What you save with the host's own button is now among Kit EQ's presets.

## 0.7.0 (2026-12-25)

- It can send its sound to any other DAP plugin that listens to a sidechain, with nothing routed in the host. A new button at the top switches it on and has the level, the name the others see and a mix by band of what is sent. Off until you ask, and what you hear is not changed.
- Key can listen to another DAP plugin, picked by name beside it, in place of the track the host routes.

## 0.6.1 (2026-12-24)

- You can now hear what a render at Best will be before making it. When playing, in the phase panel and in Settings, starts at Light, which is Kit EQ as it has always played. Set it to As rendered and the bands run at twice the rate in a 44.1 or 48 kHz project, 53 samples late, or in linear phase every band that follows the level is linear.
- With When playing at As rendered, a render is what you heard, whichever way When rendering is set.
- When rendering is no longer dimmed in the phase panel while the bands run as filters: it counts there too.
- The phase panel is in two columns, so it no longer covers the button it opens from, and in a small window it scrolls where its top could be out of reach. Its titles can be read in the light theme.

## 0.6.0 (2026-12-07)

- A render at Best with the phase as filters, in a 44.1 or 48 kHz project, runs the bands at twice the rate: a band near the top is the curve drawn to 19 kHz and beyond, where it was up to an eighth of a dB off. The render is 53 samples late, which the host is told. As playing is as it was heard.

## 0.5.0 (2026-12-07)

- Listening to a band: a click on the headphones stays, and a hold lasts as long as it is held. While it lasts the foot offers what is heard: the sound round the band, or only what the band adds or takes away.
- A band's Level view: Over and Under are among the numbers, as Moves when, and the foot has room for what it says.

## 0.4.2 (2026-12-07)

- The pill that names the chosen band stands by its dot, where it was at the top of the picture, far from it.
- With the picture as large as the window the band's numbers stay, small, in a line under its row, to read and to drag.

## 0.4.1 (2026-12-06)

- The words at the foot of the sheet no longer show the top of a third line under the second when a long one is drawn small, as it is beside a busy row of buttons.

## 0.4.0 (2026-12-05)

- A band that follows the level says for itself whether it is linear too, with Linear at the foot of its Level view, in place of the choice of two or four, lowest first. A project saved with that choice comes back with none set linear.
- When rendering, in the phase panel: at Best a render has every band that follows the level linear, where the parts allow, and is no later.
- Each band's dot is drawn as the part of the sound it works on: a disc for both sides, half a disc for the left or the right, the lens for the middle and two crescents for the sides.
- Whether the column is put away is remembered.

## 0.3.0 (2026-12-05)

- The column beside the picture is used: Both, Mid and Side to choose what is heard, how alike the two sides are, a bar for the middle and one for the sides, and Output and Balance as numbers to drag. Output had been a setting with no place on the face.
- The column can be put away with the arrow above it, and the picture given the whole window with the mark at its corner, which moves to whichever corner has nothing drawn in it.
- The window is taller: 960 by 720.

## 0.2.0 (2026-12-05)

- Every band has a power button: off, it keeps its place and its numbers and is not heard. Alt and a click on its dot does the same, and each band has one in the list. A host sees it as the band's bypass.
- Every band can be listened to alone, with the headphones: the sound round its pitch after every band has changed it. It latches, moves with the band chosen, and is never saved or rendered.

## 0.1.0 (2026-12-05)

- First release: the kit's equaliser on its own, free. Up to 24 bands, each a bell, a shelf, a cut, a notch, a band pass, a tilt or an all pass, on both sides or the left, right, middle or sides alone. Drag a band's dot on the picture or its numbers on the sheet. A band can follow the level, of the sound or of a sidechain. As filters with no latency, or in linear phase at five lengths. Match holds the level so a curve is judged by its tone.
