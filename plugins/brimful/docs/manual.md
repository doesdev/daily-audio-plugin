# Brimful

Brimful is a limiter for a loud mix, the last thing on the master. It cuts the sound into three bands, at 250 Hz and 3.5 kHz unless you move them, rides each band down towards a mark of its own, and then holds a ceiling that nothing passes, between the samples too. Each band is pushed into its ride as hard as you choose, so the low end, where the peaks of a loud mix are, can be worked hardest. Riding the bands apart moves the balance of the mix, and Brimful shows you how far, band by band, and gives as much of it back as you want with **Hold**. Under it all, how loud the master is against the loudness you aim for, and last of all, if you ask, dither to the word length of the file.

![The editor, with a made mix driven 9 dB into it](images/editor.png)

## Getting started

1. Put Brimful last on the master.
2. Brimful opens doing nothing to a sound under full scale: nothing is pushed, and the ceiling is at 0 dB. That is the Init preset. Set **Ceiling**, on the Ceiling tab, to where the master may reach (-1.0 dB is what streaming services ask for), or start from the preset **A loud mix, ridden**, which sets it there and pushes the bands as a loud mix wants.
3. Play, and turn the **Level** knob on the glass up. With its two rings linked, the drive goes up and the ceiling comes down by as much, so you hear how much harder it works at the same loudness. Unlink them (the round button) to drive harder and keep the ceiling where it is.
4. Watch each band. Where its solid column stands under the dim one, its gain has ridden it down; the dashed line is the mark it is ridden towards. Under the bands, what the ceiling takes after them.
5. If the top of the mix comes forward more than you like, turn up **Hold** on the Bands tab.
6. On the Finish tab, set **Target** to the loudness you aim for, and play the song through: the integrated loudness under the ceiling counts from when you press play. If you are making a file of 16 or 24 bits, set **Dither** to it, and turn your host's own dither off.

### The picture

The glass has a lane for each band, newest at the right, a strip under them for the ceiling, and under that a lane for how loud the master is.

- In each lane the dim column is the band as it came in, after the drive, and the solid column in front of it is the band as it went on into the ceiling. What shows of the dim column over the solid one is what the band's gain took.
- The dashed line is the band's mark: the ceiling, less the band's push. A band over its mark is ridden down towards it.
- Over each lane, on the left, where the band reaches and how hard it is pushed; on the right, where it now sits in the balance of the whole against where it sat coming in, over the last few seconds: "0.3 dB higher in the balance", or "in its place".
- The strip under the lanes hangs from the ceiling: how many dB the ceiling took at each moment, down to 6 dB at its foot, with the ceiling and how much it is taking now written over it. The thin line across it is the most it has taken since you opened the editor, which is also in words beside **Ceiling**: "1.9 dB off at most". Press the words to start again, or tab to them and press Enter or Space.
- The loudness lane: the thin line is how loud the master is now (over 400 ms), the solid line how loud it has been over the last three seconds (short term), and the dashed line is **Target**. Over it, on the left, the short term in LUFS; on the right, the integrated loudness of the whole pass, how far it is over or under the target, how far the loudness has moved (its range, in LU), the highest true peak, and how far that stands over the integrated loudness (PLR, the peak to loudness ratio), as much of that as fits. Drag the picture up or down to set the target.
- While you hold **Ride** or **Together**, what is taken off each band turns purple, and while you hold a band's time, what is taken off that band. While you hold a band's push or **Ceiling**, the marks turn purple. While you hold **Hold**, the words on the balance do; while you hold **Target**, the target's line and words; and while you hold **Dither** or **Shape**, the ceiling's words.

![Ride held at 90%: what it takes off each band is purple](images/ride.png)

![The same in the light theme](images/ride-light.png)

**4 s**, **10 s**, **30 s** and **All** at the foot of the glass are how long the picture is. All is everything since you opened the editor, and up to two minutes before. In the longer ones each column is the most of a few readings, so nothing brief is lost. The wheel over the picture goes closer to the moment you point at, or further out, and the word beside them, **1x**, looks closer at the levels: 2x, then 4x. The choice changes nothing in the sound and is kept for every plugin of ours with this picture.

In Settings, under **Look**, **Levels drawn** is whether the picture has what came in and what went out, one of them, or only what was taken, and **What was taken** puts away what hangs from the ceiling. **Loudness** puts the loudness lane away, and the bands have its room.

Point at the picture to read a moment of it: it stands still, a line marks the place, and the foot of the glass says how far back it is, how loud the band was as it came in and as it went on, and what was taken. Over the strip it is what came into Brimful, what went out and what the ceiling took, and over the loudness lane how loud it was. Take the pointer off it and it goes on from now. From the keyboard, tab to the picture and use the left and right arrows, with Shift for ten at a time, and up and down for the lane; Escape goes back to now.

With nothing playing, the lanes are empty and say so.

![At rest](images/resting.png)

![At rest in the light theme](images/resting-light.png)

### Setting things

Drag a number up or down to change it; hold Shift for fine moves; double-click it to type a value, or its line to go back to the default. Typing `x2`, `/2`, `++3` or `--3` works from what is there. While you hold a setting its range and default are shown under it. The settings are on tabs under the glass, and Hear is at the foot.

![The Ride tab, pointed at](images/controls.png)

## The settings

### Learn

Learn sets Brimful for the song it is on. It is the quickest way to start, and what it finds is yours to change.

1. Set **Ceiling** to where the sound may reach.
2. Choose the mark: **Open**, **Gentle**, **Even**, **Loud** or **Slammed**. **Aim** is the same as a number: how many decibels the peaks should stand over the loudest three seconds, from 4 to 14. Under the names are the LUFS that comes to at your ceiling.
3. Press **Learn** and play the loudest part of the song. What was heard is counted from there, and the loudest three seconds of it are what matters, so a quiet verse before it does no harm.
4. Press **Set it**. It takes the eight seconds round the loudest and plays them through itself each way it might be set, all as loud as each other, in the background while your song goes on: some seconds. Then it puts the settings, and says how loud it comes out, what it did and why.

![What Learn found for a made mix](images/learned.png)

It counts how much of what each way does to the sound can be heard, and how much of each drum hit's front is kept, and takes a way of its own only where that is better than the settings it opens with. Often those are best already, and it moves Input alone and says so. Where the mark would do more damage than that mark allows, it stops short and says by how much. It never does more than Brimful does as it opens.

**What it sets, and what it leaves.** It sets Input, **Ride**, **Round**, the three pushes, **Hold**, **Together**, **Gains**, **Link strikes**, **Link sides** and **Auto release**. It leaves the ceiling, how fast the bands move, where they meet, how the ceiling is held, the target and the dither. It sets them once: from then on they stay where they are until you move them or learn again, while the bands and the ceiling go on following the music moment by moment. One undo takes all of it back, and a setting you have locked stays as it was.

**From a record** takes the mark from a track you like. Press it, play the track through Brimful, press **Use it** when its loudest part has played, and Aim is set to how open that track is. How loud you play it makes no odds. Then put your own song back and press Learn.

Nobody but a measure has judged what it finds, so listen: **A B** keeps what you had on the other side.

![Learn listening, in the light theme](images/learning-light.png)

### Ride

**Ride** is how far a band over its mark is brought back towards it, from 0 to 100%. At 75%, the default and what the owner heard, a band 12 dB over its mark comes out 3 dB over, and the ceiling takes the rest. At 0 the bands are left alone and the ceiling does all the work, a plain limiter. Each band is ridden by one gain for both sides, so the picture between the speakers does not move.

**Round** is how much of the sound goes round the bands untouched, straight into the ceiling, from 0 to 100%: 15% by default. Less makes the bands do more of the work and leaves less for the ceiling; it also lets more of the top come forward. Since it goes in before the ceiling, the ceiling holds whatever it is set to.

**Rise** is how soon a band's gain follows it down, from 0.05 to 10 ms: 0.3 ms by default. Slower lets the first moments of a hit through to the ceiling, which is gentler on the bass and leaves the ceiling more to do.

**Fall** is how soon a band's gain comes back up once the band is under its mark again, from 10 to 1000 ms: 120 ms by default. Shorter is denser and can be heard moving on held bass notes.

**Mix** is how much of the ridden bands is heard against the sound as it was driven in, from 0 to 100%: 100% by default. It comes after the bands and before the ceiling, so at any mix the ceiling still holds, and so does the dither after it. At 0% Brimful is its ceiling alone on the driven sound. The small button beside it sets the Mix by band: cut the range into up to six bands of the Mix's own and give each its share, so the low end can be all ridden and the top left half as it came. A Mix by band adds 5 to 40 ms of latency, by how narrow its narrowest band is, and none while it is one band. Round is not the same thing: Round is part of the ride, and the balance Brimful tells is of the ride with its Round; Mix is of all of that against the sound untouched.

**Linear phase**, in the sheet, is how the bands are told apart. Lit, as it starts, the sound that came in is never filtered and the bands have latency. Unlit, they add none: the phase of the whole sound turns round each border instead, and a border slopes at 24 dB an octave, so a narrow band does not reach the whole of its mix. With every band alike nothing is turned. In a host's list it is **Band split**: Linear phase, or No latency.

In a host's automation list the Mix by band is **Bands**, the count of bands; **Border 1**, **Border 2**, **Border 3**, **Border 4** and **Border 5**, counted from the bottom; and **Band 1 mix**, **Band 2 mix**, **Band 3 mix**, **Band 4 mix**, **Band 5 mix** and **Band 6 mix**. Borders and mixes past the count of bands are kept but not heard. When you let go of a border that changes the latency, your host is told and keeps the track in time; expect a short gap in the sound as it does.

![Mix held at 60%](images/mix.png)

![A plain ceiling: Ride at 0 and everything round the bands](images/plain.png)

### Bands

**Low**, **Middle** and **Top** are how much harder each band is pushed into its ride, from -5 to +10 dB. A band's mark is that far under the ceiling, so a band pushed 4 dB is ridden down from 4 dB under the ceiling. All three are at 0 by default, so nothing is ridden until a band reaches the ceiling itself. The preset **A loud mix, ridden** pushes the low band 4.1 dB, the middle -0.5 and the top 2.2, which is what the owner's loud mix wanted: a loud mix has most of its peaks in the low end, so that is the band to push.

**Low to** is where the low band meets the middle, from 60 to 1000 Hz: 250 Hz by default. **Middle to** is where the middle meets the top, from 1000 to 12,000 Hz: 3,500 Hz by default. Each border is a gentle one, 3 dB down at the border and 24 dB an octave past it, with no turn of phase: the three bands add up to the sound exactly, so with no band over its mark the sound comes through untouched, to the sample. A border moved while playing is crossed to over 20 ms.

**Hold** is how much of its place in the balance each band is given back, from 0 to 100%. Riding a band down lowers it against the rest: the band pushed hardest sits lower, and the others stand forward. At 0, the default, that is left as it is, which is what the owner heard as the top coming forward a little. At 100 each band is raised, slowly, over a few seconds, to sit where it came in on the whole, while it is still ridden moment by moment; the peaks it was ridden down for are then left more to the ceiling. Between, some of each. This is Earl Vickers's spectral balance compensation, published in 2010.

![The Bands tab, Hold held at 100%: each band in its place](images/hold.png)

### Timing

**Low time**, **Middle time** and **Top time** are how long each band's Rise and Fall are beside the two set on the Ride tab, from 25 to 400%: 100% by default, as long as they are set. At 200% a band takes twice as long over both, and at 50% half. A slow note bends when it is ridden faster than it swings, so the low end is the band to give longer, and the top can come back sooner than it.

**Together** is how far the bands go down with the one ridden hardest, from 0 to 100%. At 0, the default, each goes by itself. At 100 all three go down alike, moment by moment, so no moment changes its tone, and a kick takes the rest of the mix down with it as it would in a limiter of one band. Between, each goes that share of the way, in dB. Over a while the balance can still move, which the words over each band say: a hat that falls with the kick goes down with it, and one that falls between does not. Hold is for that, over seconds; Together is for the moment.

![The Timing tab, Together at 100%: the bands go down alike](images/timing.png)

![The same in the light theme](images/timing-light.png)

### Ceiling

**Ceiling** is the level nothing goes past, from -24 to 0 dB: 0 dB by default, full scale. It is also the outer ring of the Level knob. The ceiling looks ahead, and what turns a peak down is all the way down before the peak is there, so it never overshoots: it is held by how it is built, not by a clip after it. With true peak on it is held 0.01 dB under what you set, for what the reading between the samples can still miss.

**Ahead** is how far the ceiling looks ahead, from 0.5 to 10 ms: 2 ms by default. Shorter is more open and moves faster; longer is gentler. Under about 1.5 ms there is no room for two gains, and there is one. Changing it changes Brimful's latency, so your host may restart the plugin to take it.

**True peak** holds the ceiling between the samples as well as at them. It reads eight points between each two samples, where the standard asks for four. To do that it first takes off what lies above 92% of the way to the top of the sample rate, which is above 20.3 kHz at 44.1 kHz and 22 kHz at 48 kHz. At 88.2 kHz and over, at Light, it takes off what lies above 22 kHz, which saves the processor; past Light it takes off only what lies above 92% of the way to the top there too, as at 48 kHz. Off, the ceiling holds at the samples, and under the ceiling the sound comes through to the sample. It is on by default.

![The Ceiling tab, Ceiling held: the marks and the ceiling are purple](images/ceiling.png)

**Playing** and **Rendering** are how the ceiling is held: while you play, and in a file your host makes. Each is a line of four notches.

**Light** is the ceiling as a gain: when a drum goes over, everything is turned down with it for a few milliseconds. It costs little, and it is how a new Brimful starts.

**Fair**, **Fine** and **Pristine** hold the ceiling a gentler way. What goes over is first held by the least change that will hold it, worked out a fiftieth of a second at a time and put where the sound itself is loud enough to hide it. What rides on the drum stays where it was, the sides keep their detail, and the ceiling's gain is left with next to nothing to do. The three differ in how much work each moment is given: a tenth of it at Fair, a third at Fine, all of it at Pristine. More work keeps more of the strikes' edge and puts less that is new on the sides. All three are about 32 ms later than Light, which your host is told, and they cost more of the processor: on a mix that is over the ceiling all the time, about 2, 4 and 9 times what Light costs. On a current machine Pristine takes about a quarter of a processor core at 44.1 or 48 kHz and three fifths of one at 96 kHz; a slow machine may take all of one there, and break up. Fine takes about two fifths of that and Fair a quarter. So Pristine is for listening back and for the last decisions, and Fair and Fine are for a session with other things running.

Under each line is what it costs, and its one lever. At Light that is **Ahead**, above. Past Light it is **Spare tones**: how much less of the change is put under a voice or a held note, where a change is heard soonest, than under noise as loud, from 0 to 18 dB. At 18, where it starts, the least goes under what is most like a tone. At 0 loudness alone says where the change goes.

The round button between the two lines is the link, **File as heard**. On, as it starts, the Rendering line follows Playing and a file is exactly what you heard, to the last bit, at whichever notch you play. Off, or once you choose a notch on Rendering, a file is made its own way, whatever you play: Pristine for the file while you play at Light, say. The file is then not what you are hearing, and Brimful says so in yellow, under the Rendering line and in the ceiling's words on the picture, which say how both are held whatever tab is open. To hear the file first, play at its notch.

![The Ceiling tab, playing at Fine with the file as heard](images/held.png)

![The Ceiling tab with the file its own: Fair to play, Pristine to a file, said in yellow](images/apart.png)

![The same in the light theme: Light to play, Pristine to a file](images/apart-light.png)

![The Ceiling tab at the smallest size: the cost is left to the hint](images/held-dense.png)

Changing between Fair, Fine and Pristine while playing makes no break. Going to or from Light changes Brimful's latency, so your host may restart the plugin to take it.

### Gains

These say how the ceiling is held at Light. Past it there is next to nothing left for them to do.

**Gains** is what turns the peaks down. **One** gain does it all, and is still low between two peaks that are close. **Two**, where it opens, share it: a slow one takes what the bass by itself is over by, and what has been over for a tenth of a second, and a quick one only what sticks out of that. What plays under a strike is then turned down only while the strike lands, and a held bass is left cleaner. The ceiling holds just as surely.

**Link sides** is how far a peak on one side turns the other down with it. At 100%, where it opens, both are turned down alike. With two gains it is how the slow one holds the sides. **Link strikes** is the same for the quick one, for the few milliseconds a strike lasts: it opens at 50%. With both at 100% the ceiling does not move the picture between the speakers at all.

**Auto release**, off as it opens, lets the gain come back by itself: at once after a lone peak, and slowly, up to a fifth of a second, where the sound keeps it down. On a dense sound pushed hard it stays down most of the time, and you will need more push for the same loudness. Off, one gain comes back as fast as it fell, and the slow one of two in 10 ms, or 60 under a sound that is a bass and little else.

![The Gains tab, Link strikes held](images/gains.png)

### Finish

**Target** is the loudness you aim for, from -36 to -6 LUFS: -14 by default, which is what most streaming services turn music to. It changes nothing in the sound: it is the dashed line on the loudness lane, and what the integrated loudness is told against. The loudness is measured as a broadcaster measures it (ITU-R BS.1770 and EBU R 128), on what goes out before Match turns it down for a listen.

**Dither** is the last thing Brimful does, and only if you ask: Off, or 24, 22, 20, 18 or 16 bits. Set it to the word length of the file you are making. Each sample is rounded to that length with a little hiss added, so the quietest sound fades into the hiss instead of breaking into steps. With dither on, the ceiling is held lower by the most the dither can move a sample, a few thousandths of a dB, so the ceiling still holds with the dither in. Silence stays silent. For it to work, nothing may change the sound after Brimful: no fader, no other plugin, and your host's own dither off. Leave it Off for a file of 32 bits, or when another plugin comes after Brimful.

**Shape** is how the dither's hiss is spread: **Flat** evenly across the pitch range; **Gentle** and **Strong**, moved out of the middle of the range, where the ear hears best, to the top, where it hears least, worked out for the sample rate the session runs at. Strong, the default, makes the hiss about 16 dB quieter where it is heard at 44.1 kHz and about 25 dB at 96 kHz, and puts more of it above 15 kHz.

![The Finish tab, Target held: the target's line and words are purple](images/finish.png)

![The Finish tab in the light theme, dithered to 16 bits](images/finish-light.png)

**Restart** counts the loudness again from now: flip it either way. Starting to play counts again too, and stopping keeps what was read.

### Hear

**Hear** chooses what you hear: **Out**, what Brimful makes; **Taken**, only what the bands and the ceiling took off, at the level it went, so you can hear what the limiting does with the music gone; or **Low**, **Middle** or **Top**, one band alone as it went on into the ceiling. Only Out is held under the ceiling.

### Level

**Input** and **Link levels** are the knob on the glass, under "Level". The inner ring is Input: how hard the sound is driven into the bands and the ceiling, from -24 to +24 dB. The outer ring is Ceiling. Each fills from the top. **Link levels** is the round button at the foot of the knob, and starts on: with it on, the knob is one control, and turning it up drives harder and brings the ceiling down by the same, so you hear more limiting at the same loudness. Turn it off and each ring is its own. The link is the editor's: automation of Input from your host moves Input alone.

**Match** holds how loud it goes out to how loud it came in, so you hear what the limiting does and are not fooled by its being louder. It only ever turns the sound down, so the ceiling still holds, and it rests while you hear anything but Out.

**Bypass** passes the sound through unchanged, as late as Brimful is. It is the On button at the top right and your host's own bypass for the plugin.

### Latency

The bands take 20 ms, and the ceiling its lookahead, and with true peak on a further 5 ms or so at 44.1 and 48 kHz (about 1 ms at 96 kHz at Light, and about 2.3 ms past it). Past Light the ceiling takes about 32 ms more, and 21 ms more in a file made its own way while you play at Light, told to your host the same way. At the defaults at 48 kHz Brimful is 26.7 ms late, and tells your host so: the host plays the track that much earlier and keeps it in time.

## Troubleshooting

**The top of the mix comes forward.** The low band is pushed hardest, so it is ridden down most and the rest stands up. Turn up **Hold**, or push the low band less, or let more round the bands with **Round**.

**The bass sounds as if it is moving.** **Fall** is short for a held bass note: lengthen it. Or lower **Low** so the low band is ridden less, and leave more to the ceiling.

**A meter shows the output over the ceiling.** With true peak on, a meter that reads 32 points between samples finds nothing over. A meter built on the figures printed in the standard, which reads a little high, finds nothing over either: the ceiling is held to that reading too. If your meter still reads over, it reads more than the sound has; check with Hear on Out and nothing after Brimful.

**It costs more than most.** About 5% of a core at 48 kHz and at 96 kHz: the three bands, and the true peak reading. With true peak off the ceiling itself costs next to nothing. The loudness reading and dither add about a twentieth to that.

**The integrated loudness changed when I played again.** It counts from when play starts, so a second pass is counted on its own. To count across several passes, play them in one go, or read it before you play again.

## Sending

Any DAP plugin that listens to a sidechain can listen to Brimful, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Brimful from the list. Picking it there also works on its own: Brimful is then switched on for you.

What you hear from Brimful is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Brimful makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Brimful". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Brimful's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Brimful start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Brimful alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Brimful's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Brimful stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Brimful in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Brimful starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Brimful alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Brimful's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Brimful needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 3 dB is 3 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project.

![The editor at its densest, in the light theme](images/dense.png)

![The editor in the light theme](images/light.png)
