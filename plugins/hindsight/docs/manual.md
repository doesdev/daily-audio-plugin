# Hindsight

Hindsight goes on the master, after whatever squeezes the mix, with buses sent to its two side inputs as they left their own channels: the drums to the first, say, and the bass to the second. It finds each bus in the finished mix as it sits there, so it has both ends of the chain at once, the bus as it was sent and the bus as the chain left it. It shows what the chain did to each, moment by moment, and gives some of it back: **Back** gives a bus again what the chain took off it, **Edge** lifts the top of its hits and nothing else, **Level** trims it where it sits, and **Hear** plays it alone.

![The editor, with a made mix of drums, bass and a chord going through it](images/editor.png)

## Getting started

1. Put Hindsight last on the master, or after whatever of the master chain you want to see into.
2. Send the drum bus to its first side input, **Sidechain**, and the bass bus to its second, **Sidechain 2**. Send each as it leaves its own channel, after its own processing: what Hindsight measures is what happens to it from there on. How a host sends to a side input differs: in Cubase, open the routing of Hindsight's side inputs from its insert slot and choose a send for each. Or route nothing: put Kit Send last on each bus, or switch Send on in a DAP plugin already there, and pick it in the pill at the foot of that key's tab.
3. Play. After a second or two each lane shows its bus as it was sent, dim, and as it goes out, solid, and says what the chain does to it.
4. Turn **Back** up on the drums for their hits to come back toward how they were sent, or on the bass to fill in where it dips under the kick. Turn on **Match** at the top right to hear it at the same loudness.

The buses do not need naming. Each lane says what its bus reads as: one that **strikes**, like drums, or one that **holds**, like bass.

### The picture

The glass has a lane for each bus, the newest moment at the right and four seconds across. In each lane:

- the dim column is the bus as it was sent, at the level it would sit at in the mix had the chain not squeezed it;
- the solid column in front is the bus as it goes out. Where nothing is changed that is the bus as the chain left it, so what shows of the dim column above the solid one is what the chain took;
- while you hold **Back** the part it gives again turns purple, and while you hold **Level** the whole bus does;
- with **Edge** up, the hits it lifts stand on stalks, which turn purple while you hold Edge or Above.

Each lane is drawn from the loudest its bus has been in those four seconds down 24 dB, so a few dB the chain takes is plain to see.

Above each lane, in words, is what the bus reads as and whether it is in time, and on the right what the chain does to it: "the chain takes 2.0 dB more off its hits than off the rest" for a bus that strikes, "dips 2.0 dB under each of key 1's hits" for one that holds.

![Back at 70% on the drums, held: what it gives again is purple](images/back.png)

![The same in the light theme](images/back-light.png)

![Edge at 6 dB on the drums, held: the hits it lifts stand on stalks](images/edge.png)

![Back at 100% on the bass: its dip under each kick filled in](images/bass.png)

When a side input has nothing on it the lane says so. When a bus arrives behind the mix the lane says by how many samples, and that it is not made up for (see Troubleshooting).

![The drums 11 samples behind the mix, and nothing on the second side input](images/late.png)

![The same in the light theme](images/late-light.png)

With nothing playing, the glass shows a bus that strikes and one that holds, as a chain leaves them, so you can see what the settings will do, and says so.

![At rest, two buses shown](images/resting.png)

![At rest, in the light theme](images/resting-light.png)

### Setting things

Every number on the sheet is the control. Drag it up or down to change it; hold Shift for fine changes. Double-click the number to type one, with or without its unit. A pitch can be a note, `A4`. Typing `x2`, `/2`, `++3` or `--3` works from what is there. Double-click its line to put it back to its default. The wheel and the arrow keys step it.

![Pointing at Back: the foot says what it does](images/controls.png)

## The settings

The sheet has a tab for each bus and one for what goes out. Each bus's settings are the same, and each acts on that bus alone.

### Key 1 and Key 2

**Key 1 Back** and **Key 2 Back**, from 0 to 150%: how much of what the chain took off the bus, moment by moment, it is given again. At 100% the bus is as loud as it was sent, moment by moment: a compressor that took 4.5 dB off the front of each kick gives it back 4.3 dB. Past 100% it is given more, and the squeeze is turned the other way. It gives at most 12 dB. What is not squeezed is not touched: a bus the chain leaves alone is left alone at any Back.

What the chain takes is read from a bus that holds, which dips under whatever the chain squeezes. A bus that strikes was found on its own hits as the chain left them, so it cannot say by itself what was taken off them. So Back on the drums needs the bass, or another bus that holds, sent to the other side input; without one it gives the drums next to nothing, and their lane says so.

**Key 1 Edge** and **Key 2 Edge**, from 0 to 12 dB: how far the bus's hits are raised above the pitch Above, and nothing else of the bus or of the mix. 6 dB lifts the first few milliseconds of each hit about 6 dB over 9 kHz and leaves the hits under 400 Hz as they were. A bus that only holds has no hits for it to lift.

**Key 1 Above** and **Key 2 Above**, from 1 to 8 kHz: the pitch Edge lifts the hits above.

**Key 1 Level** and **Key 2 Level**, from -12 to +6 dB: the bus louder or quieter where it sits in the mix, after everything else. Nothing else in the mix moves with it.

**Key 1 from** and **Key 2 from**, the pill in the foot while that bus's tab is open: where the bus comes from, the host's routing or the sound another DAP plugin sends, picked by name. In a host's list these are **Sidechain source** and **Sidechain 2 source**, each Routed or Sent. A bus sent this way has to arrive on time for its lane to be right, so send it from a plugin with one band in its Send mix. At the foot of that list, **Wait for it in a render** and **Always wait for it** hold this plugin's own sound back until what is sent is there, and the track it is sent from as long, so the two are on time whichever your host runs first, and your host is told how long. Pick the second for an export in real time too: most hosts run one just as they play. In a host's list that is **Wait for a sent sidechain**: Never, In a render or Always.

**How loud it is taken**, in the list, turns what is taken up or down by as much as 24 dB, wherever it comes from. In a host's list that is **Sidechain level**, and **Sidechain 2 level** for the second bus. The list also has a pulse at the tempo and the notes played to it, for plugins that follow a beat. Neither is a bus to measure.

**Key 1 Hear** and **Key 2 Hear**, in the foot while that bus's tab is open:

- **All**, the mix as it goes out;
- **As found**, the bus alone as it was found in the mix, with what Back, Edge and Level do to it;
- **As sent**, the bus alone as it came in at the side input, in time with the rest;
- **The rest**, the mix as it goes out without the bus.

As found and as sent each play the bus alone, without Mix, Match or Output, so you hear exactly what was found or sent. If both buses ask to be heard alone, you hear both.

### Mix by band

Beside the word Mix is a small round button. It opens the Mix sheet, where the mix is set for each part of the spectrum instead of for the whole of it.

The sheet draws the spectrum from 20 Hz to 20 kHz. To begin with it is one band, which is the plain Mix. Double-click the band to cut it in two where you clicked; do it again for more, up to six. Each band is as tall as its mix: drag a band up or down to set it. Drag the border between two bands left or right to move it, and double-click a border to take it away. With the keyboard, the arrow keys set a band or move a border, Enter cuts a band in two and Delete takes a border away. **One band** puts it back to the plain Mix.

Only what Hindsight changes is divided into bands. The mix that came in is never filtered, so with every band at 0% you get it back exactly, and with every band at the same mix you get exactly the plain Mix.

**A mix by band adds latency** on top of Hindsight's own (below): 5, 10, 20 or 40 ms, following the bands you have drawn. The sheet says how much beside its name. Your host is told the new figure when you let go, and keeps the track in time; expect a short gap in the sound as it does.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list these are **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard.

![The Mix sheet with four bands](images/mix-bands.png)

### Out

**Mix** blends the mix as Hindsight changed it with the mix as it came in. At 100% you hear every change, at 0% the mix as it came.

**Output** sets the level after everything else, from -24 to +12 dB.

**In** and **Out** on the glass show the peak level before and after. If the level going out goes over full scale, the last segment lights and stays lit until you click it. Beside **Out** is how many samples have clipped, and the same click puts that back. Back gives the hits back what a limiter or a compressor took, so it raises the peaks that chain was there to hold: on one song, Back at 100% on the drums raised the mix's peak between 2.6 and 5.6 dB. Bring Output down, turn on Match, or put a limiter after Hindsight.

**Bypass** passes the sound through unchanged. It is the On button at the top right, and your host's own bypass for the plugin: the two are the same setting. Going in and out takes a hundredth of a second, so it can be automated without a click.

**Match** holds how loud it goes out to how loud it came in, so that when you give a bus back you hear what it does to the balance and are not fooled by it simply being louder. It is the button with two bars beside On. It works on the level before Output, so Output is still yours to set on top, and it moves slowly, over a few tenths of a second, so it never pumps. It reaches at most 24 dB either way. It rests while a bus is heard alone or the mix is heard without one.

### When rendering, and When playing

**When rendering**, in Settings (the button with two sliders), is what an export to a file gets. **Best**, where it starts, finds the buses and gives back at your session's full rate whatever it is, whatever that costs, since nobody is waiting on a render in time. **As playing** renders just what you hear while playing, which at 96 kHz and up works at half the rate to save the processor. Below 96 kHz the two are the same.

**When playing**, beside it, is what you hear while playing. **Light**, where it starts, is Hindsight made cheap as above. **As rendered** plays what a render at Best gets, so you can hear it before you make it: it works at the full rate at 96 kHz and up. On the machine it was measured on that takes 5% to 6% of a core at 96 kHz, where Light takes 3%, and 11% to 14% at 192 kHz, where Light takes 9%. It is 1 ms sooner at 96 kHz, and your host is told. Below 96 kHz the two are the same. With it on, a render is what you heard, whichever way When rendering is set. Your host may leave a short gap in the sound when you change it.

**Keep as default**, under them, makes both where every new Hindsight starts.

### Latency

Finding a bus in the mix takes a look 5 ms ahead, and reading what the chain is taking off it 20 ms more, so Hindsight is about 24 ms late and tells your host so: the host plays the track that much earlier and keeps it in time. The mix that comes through is the mix exactly, as late as that, with only what Hindsight changes added to it. A mix by band adds its own on top.

## Troubleshooting

**A lane says nothing is on its side input.** Send a bus to it. In some hosts a plugin's second side input must be turned on before it can be sent to.

**A lane says its bus is behind the mix.** The bus reached Hindsight that many samples after the mix did: a host that delays its sends, or a plugin with latency on the master before Hindsight that the send went round. A bus that is behind is found only as far as a sample or two, so its hits are found late and Back and Edge reach them late. Send the bus from after the master's own plugins' latency is made up for, or move Hindsight up the master chain. A bus that arrives **ahead** of the mix is kept back by as much, and needs nothing.

**Back does nothing on the drums.** What the chain takes is read from a bus that holds. Send the bass, or anything that plays through the hits, to the other side input.

**A lane says next to nothing of its bus is found in the mix.** The bus as sent is not in the mix as it comes in: muted, sent from the wrong point, or taken out by something on the master. Hindsight then changes next to nothing.

**What is found takes a second or two.** Each bus is found over the first second or so it plays with the mix, and again whenever the host starts the plugin afresh. Until then the lanes say what they can.

**It costs more than most.** Finding two buses in a mix is about 4% of a core at 48 kHz, and about 5% at 96 kHz and up, where while playing it works at half your session's rate: a bus turned down is turned down to within 0.02 dB all the way to 20 kHz, and what it leaves beside the mix is 40 dB under it, where at the full rate it is 60. At 88.2 kHz it works at the full rate, which is nearly twice the work of 48 kHz: there, halving the rate would leave the top of hearing a little too loud. A render to a file has no hurry, and works at the full rate at every rate, as playing does with When playing at As rendered. Edge on a bus costs about a sixth more: the bus's hits are then worked out as well as the bus.

## Sending

Any DAP plugin that listens to a sidechain can listen to Hindsight, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Hindsight from the list. Picking it there also works on its own: Hindsight is then switched on for you.

What you hear from Hindsight is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Hindsight makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Hindsight". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Hindsight's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Hindsight start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Hindsight alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Hindsight's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Hindsight stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Hindsight in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Hindsight starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Hindsight alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Hindsight's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Hindsight needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 6 dB is 6 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project. Each instance is listed by the track it is on and then its plugin, as in "Master, Hindsight". Where a host does not tell a plugin its track, or two would read alike, they are numbered in the order they were added.

![The editor at its densest, in the light theme](images/dense.png)

![The editor in the light theme](images/light.png)
