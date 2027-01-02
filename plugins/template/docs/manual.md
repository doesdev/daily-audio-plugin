# Template

Template pushes a signal into a shaper, takes the top off what comes out, and mixes it back against the dry signal. It is the plugin every new one in this repo starts as, so it is small on purpose: three stages, five settings, a bypass, level matching and two meters.

![The editor at its defaults](images/editor.png)

## Getting started

Put Template on a track as an insert. At its defaults it adds a gentle soft drive and trims the level by 6 dB. Slide **Drive** up until you hear the edge you want, pick a **Shape**, then bring **Output** down to match the level you started with.

### The picture

The dark glass shows what Template is doing to the sound: dashed going in, solid coming out. While sound is running it is the sound itself, held still so you can read its shape; with nothing playing it is one cycle of a wave, to show the bend by. Under the name it says which bend is on. At the foot of the glass, **In** and **Out** are the levels before and after: each number is the peak, and the segments under it break at -24, -12, -6, -3 and 0 dB. The last segment lights if the level clips, and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back. Behind the wave, faint columns show the level that went out over the last four seconds, the newest at the right.

The wave is also a control: drag it up to drive harder and down to ease off, and double-click it to put Drive back.

![Fold at 30 dB, mixed in at 70%](images/fold.png)

### Setting things

The numbers are the controls. Drag a number, or the line under it, left and right. While you hold it, it turns purple, the ends of its range and a mark at its default appear, and the wave on the glass turns purple with it if it is one that shapes the wave.

![Drive being dragged](images/held.png)

Hold Shift for fine moves, use the mouse wheel or the arrow keys for single steps, and double-click a line to put it back to its default. Double-click a number to type one: `8k` and `8000 Hz` both work for Tone. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. **Output** rests in the middle of its range, so its line fills from its default, not from the left.

![Output being dragged, in the dark theme](images/held-dark.png)

The foot of the sheet says what the control under the pointer does.

![The controls, with the pointer over Drive](images/controls.png)

Right-click a number for its menu: type a value, return to the default, copy, paste, or lock it so a preset leaves it alone. With a number selected you can also just start typing digits, and Delete puts it back to its default.

At the far right of the top row is **On**. Press it to hear the sound without Template: it fades across in a hundredth of a second, so it does not click, and it is the same bypass your host's own button works.

To put a setting on a knob of your own, right-click its number and choose **Learn a controller**, then move the knob. The setting shows the controller's number beside its name from then on, and your project remembers it. **Forget** in the same menu frees it, and Escape stops it waiting.

Beside the name is the preset that is loaded. Press it to open the presets: point at one to hear it, press it to keep it, and **Save as new** keeps your own, as a file under `%APPDATA%\doesdev\Template\Presets` that you can copy to another machine. A dot beside the name means you have changed something since.

At the top right, the arrows undo and redo your changes (Ctrl+Z and Ctrl+Shift+Z), and **A B** flips between two sets of settings so you can hear which is better: B starts as a copy of A. The stacked bars step through three densities, Roomy, Regular and Dense, which trade the size of the numbers for room on the glass. The split disc switches between the dark and the light theme. The sun opens the settings (theme, density, how long a meter holds its peak, motion, fine drag), and the question mark turns help on: the foot of the sheet then also says each setting's range and where it rests. All of these are kept for every plugin of ours in the same host.

![Dense: smaller numbers, more glass](images/dense.png)

![The light theme](images/light.png)

Drag the window's corner to make the whole editor bigger or smaller. Every setting can be automated by the host, and the host saves them with the project. A and B and the undo history are saved with it too.

## The settings

### Shape

**Drive** is how hard the signal is pushed into the shaper, from 0 to 36 dB. More drive means more of the signal goes past the shaper's limit, so the sound gets denser and brighter.

**Shape** picks what happens to the part of the signal that goes past the limit:

| Shape | What it does | How it sounds |
|-------|--------------|---------------|
| Soft  | Bends smoothly toward the limit | Warm, like tape |
| Hard  | Stops flat at the limit | Bright and buzzy |
| Fold  | Turns back from the limit | Hollow and metallic |

### Colour

**Tone** is a low-pass filter after the shaper, from 200 Hz to 16 kHz. Shaping adds high harmonics; Tone decides how many of them you keep.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it: all of the effect in the low mids and none of it in the bass, say.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

The line across the bands is the mix as you will hear it. It does not step at a border, it crosses it, and the crossing is the same width in Hz wherever the border is: wide to look at in the bass and a hair in the treble.

Only what Template changed is divided into bands. The sound that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency**, and the sheet says how much beside its name: 5, 10, 20 or 40 ms. It follows the bands you have drawn. Wide bands high up need little, and a narrow band low down needs the most, because telling 90 Hz from 190 Hz takes a longer look at the sound than telling 2 kHz from 5 kHz. The sheet says when a move changes it. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does. For no latency, turn Linear phase off.

While Mix is set by band the Mix number on the main sheet is replaced by the bands themselves. Press them, or the button, to open the sheet again.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Output

**Mix** blends the shaped signal with the dry one. At 100% you hear only the shaped signal, at 0% only the dry.

**Output** sets the level after everything else, from -24 to +12 dB. Driving a signal makes it louder, so expect to turn this down as Drive goes up.

**In** and **Out** on the glass show the peak level before and after. If the level going out goes over full scale, the last segment lights and stays lit until you click it, and beside **Out** is how many samples have clipped, put back by the same click: bring Output down.

**Bypass** passes the sound through unchanged. It is the On button at the top right, and your host's own bypass for the plugin: the two are the same setting. Going in and out takes a hundredth of a second, so it can be automated without a click.

**Match** holds how loud it goes out to how loud it came in, so that when you change a setting you hear what it does to the tone and are not fooled by it simply being louder. It is the button with two bars beside On. It works on the level before Output, so Output is still yours to set on top, and it moves slowly, over a few tenths of a second, so it never pumps. It reaches at most 24 dB either way.

## Troubleshooting

**The sound is the same whatever I turn.** Check Mix: at 0% only the dry signal is heard.

**It got much louder.** That is Drive doing its job. Match the level with Output.

**It sounds dull.** Turn Tone up; at its lowest it leaves little above 200 Hz.

## Sending

Any DAP plugin that listens to a sidechain can listen to Template, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Template from the list. Picking it there also works on its own: Template is then switched on for you.

What you hear from Template is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Template makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Template". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Template's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Template start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Template alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Template's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Template stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Template in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Template starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Template alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Template's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Template needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Drum Bus, Undertow". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.
