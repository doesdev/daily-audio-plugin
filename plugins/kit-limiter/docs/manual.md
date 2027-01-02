# Kit Limiter

Kit Limiter makes a mix louder by riding it in three bands. It cuts the sound at 250 Hz and 3.5 kHz, unless you move the borders, and turns each band down on its own when it goes over a mark, so a kick does not pull the voice down with it. Pushing the bands by different amounts moves the balance of the mix, and Kit Limiter shows you how far and gives as much of it back as you want. It is the part of Brimful that brings a mix up, on its own, with a plain ceiling after it to catch what is left. It is free, and it stays free.

![The editor, with a made mix driven 9 dB into it](images/editor.png)

## Getting started

1. Put Kit Limiter near the end of the master, or on a bus of drums.
2. It opens doing next to nothing to a sound under full scale. Start from the preset **A loud mix, ridden**, which pushes the bands as a loud mix wants and sets the ceiling at -1 dB.
3. Turn the **Level** knob up. With its rings linked the drive goes up and the ceiling comes down by as much, so you hear how much harder it works at one loudness.
4. Watch the bands. Where a solid column stands under the dim one, that band has been ridden down.
5. If the top comes forward more than you like, turn up **Hold** on the Bands tab.

### The picture

The glass has a lane for each band, with now at the right, and the ceiling under them.

- The dim column is the band as it came in, after the drive. The solid one in front of it is the band as it went on. What shows of the dim one is what was taken.
- The dashed line is the band's mark: the ceiling, less the band's push.
- Over each lane, on the left, is where the band reaches and how hard it is pushed. On the right is where it now sits in the balance against where it came in, over the last few seconds.
- Under the lanes, what **Catch** took after the bands hangs from the ceiling's line, 6 dB to its foot. The thin line across it is the most it has taken since you opened the editor, which is also in words beside **Ceiling**: "1.9 dB off at most". Press the words to start again, or tab to them and press Enter or Space. With Catch off the line is dashed, and what goes on over the ceiling stands on it in yellow, with how far over the highest is.

**4 s**, **10 s**, **30 s** and **All** at the foot of the glass are how long the picture is. All is everything since you opened the editor, and up to two minutes before. In the longer ones each column is the most of a few readings, so nothing brief is lost. The wheel over the picture goes closer to the moment you point at, or further out, and the word beside them, **1x**, looks closer at the levels: 2x, then 4x. The choice changes nothing in the sound and is kept for every plugin of ours with this picture.

In Settings, under **Look**, **Levels drawn** is whether the picture has what came in and what went out, one of them, or only what was taken, and **What was taken** puts away what hangs from the ceiling.

Point at the picture to read a moment of it: it stands still, a line marks the place, and the foot of the glass says how far back it is, how loud the band was as it came in and as it went on, and what was taken. Over the ceiling it is what came into Kit Limiter, what went out and what was caught, or with Catch off how far over it was. Take the pointer off it and it goes on from now. From the keyboard, tab to the picture and use the left and right arrows, with Shift for ten at a time, and up and down for the lane; Escape goes back to now.

While you hold **Ride** or **Together**, what is taken turns purple, and a band's time turns that band's. A push or the ceiling turns the marks purple, and **Hold** the words on the balance. Drag the picture up or down for Ride.

![Ride held at 90%: what it takes off each band is purple](images/ride.png)

![At rest](images/resting.png)

### Setting things

Drag a number up or down to change it; hold Shift for fine moves; double-click it to type a value, or its line to go back to the default. Typing `x2`, `/2`, `++3` or `--3` works from what is there. While you hold a setting its range and default are shown under it, and the foot of the sheet says what the one under the pointer does. Beside the name is the preset that is loaded: press it for the others and to save your own. The arrows undo and redo, and **A B** flips between two sets of settings.

## The settings

### Learn

Learn sets Kit Limiter for the song it is on. It is the quickest way to start, and what it finds is yours to change.

1. Set **Ceiling** to where the sound may reach.
2. Choose the mark: **Open**, **Gentle**, **Even**, **Loud** or **Slammed**. **Aim** is the same as a number: how many decibels the peaks should stand over the loudest three seconds, from 4 to 14. Under the names are the LUFS that comes to at your ceiling.
3. Press **Learn** and play the loudest part of the song. What was heard is counted from there, and the loudest three seconds of it are what matters, so a quiet verse before it does no harm.
4. Press **Set it**. It takes the eight seconds round the loudest and plays them through itself each way it might be set, all as loud as each other, in the background while your song goes on: some seconds. Then it puts the settings, and says how loud it comes out, what it did and why.

![What Learn found for a made mix](images/learned.png)

It counts how much of what each way does to the sound can be heard, and how much of each drum hit's front is kept, and takes a way of its own only where that is better than the settings it opens with. Often those are best already, and it moves Input alone and says so. Where the mark would do more damage than that mark allows, it stops short and says by how much. It never does more than Kit Limiter does as it opens.

**What it sets, and what it leaves.** It sets Input, **Ride**, **Round**, the three pushes, **Hold**, **Together**, **Gains**, **Link strikes**, **Link sides** and **Auto release**. It leaves the ceiling, how fast the bands move, where they meet and **Catch**. It sets them once: from then on they stay where they are until you move them or learn again, while the bands and the catch go on following the music moment by moment. One undo takes all of it back, and a setting you have locked stays as it was.

**From a record** takes the mark from a track you like. Press it, play the track through Kit Limiter, press **Use it** when its loudest part has played, and Aim is set to how open that track is. How loud you play it makes no odds. Then put your own song back and press Learn.

Nobody but a measure has judged what it finds, so listen: **A B** keeps what you had on the other side.

![The same in the light theme](images/learned-light.png)

### Ride

**Ride** is how far a band over its mark is brought back towards it, from 0 to 100%. At 75%, the default, a band 12 dB over comes out 3 dB over. At 0 the bands are left alone. Each band has one gain for both sides, so the picture between the speakers does not move.

**Round** is how much of the sound goes round the bands untouched, from 0 to 100%: 15% by default.

**Rise** is how soon a band's gain follows it down, from 0.05 to 10 ms: 0.3 ms by default. Slower lets the front of a hit through.

**Fall** is how soon it comes back up once the band is under its mark, from 10 to 1000 ms: 120 ms by default. Shorter is denser, and can be heard moving on a held bass.

**Catch** is what holds the ceiling after the bands, which alone hold nothing for certain. **True peak**, where it opens, holds it between the samples too, and takes off what lies above 20.3 kHz at 44.1 kHz and 22 kHz at 48 kHz to do it. **Samples** holds it at the samples alone. Both look 2 ms ahead. **Off** holds nothing: choose it when Kit Ceiling, or another limiter, comes next, so that the sound is not held twice. The glass then says in yellow how far over the ceiling it goes on.

![Catch off: what goes on over the ceiling is in yellow](images/loose.png)

![The same in the light theme](images/loose-light.png)

On the **Gains** tab are four settings of what Catch does:

- **Gains** is what turns the peaks down. **One** gain does it all, and is still low between two peaks that are close. **Two**, where it opens, share it: a slow one takes what the bass by itself is over by, and what has been over for a tenth of a second, and a quick one only what sticks out of that. What plays under a strike is then turned down only while the strike lands, and a held bass is left cleaner.
- **Link sides** is how far a peak it takes on one side turns the other down with it. At 100%, where it opens, both are turned down alike. At 0% each side is turned down for its own peaks alone, which keeps more of a drum that is off to one side and lets the picture move. With two gains it is how the slow one holds the sides.
- **Link strikes** is the same for the quick one, for the few milliseconds a strike lasts. It opens at 50%. With both at 100% the picture between the speakers holds quite still. The bands always turn both sides alike.
- **Auto release**, off as it opens, lets what Catch took come back by itself: in a few milliseconds after a lone peak, and slowly, up to a fifth of a second, where the sound keeps it down. Off, one gain comes back as fast as it fell, and the slow one of two in 10 ms, or 60 under a sound that is a bass and little else.

![The Gains tab, with Auto release on](images/catch.png)

**Mix** is how much of the ridden bands is heard against the sound as it was driven in: 100% by default. It comes before Catch, which holds whatever it makes. The small button beside it sets it by band: up to six bands of its own, each with its share. That adds 5 to 40 ms of latency, and none while it is one band.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's list the Mix by band is **Bands**, the count; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Those past the count are kept and not heard.

### Bands

**Low**, **Middle** and **Top** are how much harder each band is pushed into its ride, from -5 to +10 dB. A band's mark is that far under the ceiling. All are 0 by default. A loud mix has most of its peaks in the low end, so that is the band to push.

**Low to** is where the low band meets the middle, from 60 to 1000 Hz: 250 Hz by default. **Middle to** is where the middle meets the top, from 1000 to 12,000 Hz: 3,500 Hz by default. The three add up to the sound exactly, so with nothing over its mark and Catch off the sound goes through to the sample.

**Hold** is how much of its place in the balance each band is given back, from 0 to 100%. At 0, the default, the band ridden hardest sits lower and the others stand forward. At 100 each is raised, slowly, over a few seconds, to sit where it came in, while it is still ridden moment by moment. More is then left to the ceiling.

![Hold at 100%: each band in its place](images/hold.png)

![The Bands tab in the light theme](images/bands-light.png)

### Timing

**Low time**, **Middle time** and **Top time** are how long each band's Rise and Fall are beside the two set on the Ride tab, from 25 to 400%: 100% by default, as long as they are set. At 200% a band takes twice as long over both, and at 50% half. A slow note bends when it is ridden faster than it swings, so the low end is the band to give longer, and the top can come back sooner than it.

**Together** is how far the bands go down with the one ridden hardest, from 0 to 100%. At 0, the default, each goes by itself. At 100 all three go down alike, moment by moment, so no moment changes its tone, and a kick takes the rest of the mix down with it as it would in a limiter of one band. Between, each goes that share of the way, in dB. Over a while the balance can still move, which the words over each band say: a hat that falls with the kick goes down with it, and one that falls between does not. Hold is for that, over seconds; Together is for the moment.

![The Timing tab, Together at 100%: the bands go down alike](images/timing.png)

![The same in the light theme](images/timing-light.png)

### Hear and level

**Hear** plays **Out**, what goes on; **Taken**, only what was taken off; or **Low**, **Middle** or **Top**, one band alone as it went on. Only Out is held under the ceiling.

**Input**, **Ceiling** and **Link levels** are the knob on the glass. The inner ring is Input, how hard the sound is driven into the bands, from -24 to +24 dB. The outer ring is Ceiling, from -24 to 0 dB: what each band's mark is set against, and what Catch holds. **Link levels** is the round button at its foot: on, turning one up brings the other down by as much. The link is the editor's: automation of Input moves Input alone.

**Match** holds how loud it goes out to how loud it came in, so you hear what the limiting does and not its being louder. It only ever turns the sound down.

**Bypass** passes the sound through unchanged, as late as Kit Limiter is. It is the On button at the top right, and your host's own bypass.

### Settings

The two sliders at the top open the settings.

- **When rendering**: Best, or As playing. At a session rate of 88.2 kHz and over, the true peak catch is made cheaper while playing: it takes off what lies above 22 kHz, and reads between the samples less closely. A render at Best gets the full one. Below 88.2 kHz the two are the same.
- **When playing**: Light, or As rendered, which plays the full one, a little later, so you can hear a render before it is made.

### Latency

The bands are 20 ms late. Catch adds 2 ms by the samples and 6.7 ms by true peak at 48 kHz, so it opens 26.7 ms late. Your host is told, and keeps the track in time.

## Good to know

**With Kit Ceiling after it.** Set **Catch** to Off here, and the two ceilings to the same level. That and Kit Dither after it, at Brimful's settings, do what Brimful does. Brimful has all three on one face, and the loudness beside them.

**The bass sounds as if it is moving.** Lengthen **Fall**, or push the low band less and leave more to the ceiling.

**The cost.** About 2.6% of one core at 48 kHz with the true peak catch, and 1% without it.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kit Limiter, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kit Limiter from the list. Picking it there also works on its own: Kit Limiter is then switched on for you.

What you hear from Kit Limiter is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Kit Limiter makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kit Limiter". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Kit Limiter's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit Limiter start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit Limiter alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit Limiter's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit Limiter stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kit Limiter in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit Limiter starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit Limiter alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit Limiter's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit Limiter needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 3 dB is 3 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project.

![The editor at its densest, in the light theme](images/dense.png)

![The editor in the light theme](images/light.png)
