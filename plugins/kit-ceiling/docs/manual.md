# Kit Ceiling

Kit Ceiling is a level nothing goes past, between the samples either. That is all it does. It is the ceiling Brimful ends in, on its own, with the same four ways of holding it: a gain that looks ahead, or the least change to the sound that will hold it, at three depths. Put it last on a master, after whatever you make it loud with, or on a bus as a safety. It is free, and it stays free.

![The editor, with a made mix driven 9 dB into it](images/editor.png)

## Getting started

1. Put Kit Ceiling last, or last but for a dither.
2. Set **Ceiling** to where the sound may reach. -1.0 dB is what streaming services ask for. It opens at 0 dB, full scale, and does nothing to what stays under it but take off the very top, above 20 kHz, which is how it holds between the samples.
3. If the sound is not yet loud enough, turn up the **Level** knob. With its rings linked it drives harder and brings the ceiling down by as much, so you hear what it does at one loudness. Unlink them to drive harder and keep the ceiling where it is.
4. If you hear a voice or a held note roughen, turn on **Auto release**, or move **Playing** off Light.

### The picture

The glass is the last few seconds, newest at the right. The dim columns are the peaks as they come to the ceiling, after the drive, and the solid ones in front of them the same peaks as they go on. The dashed line is the ceiling. Under them **Taken** hangs from its line by as much as each moment went on lower than it came, down to 9 dB, with how much that is now, and at the right the highest true peak since play started. The thin line across it is the most that was taken since you opened the editor, which is also in words beside **Taken**: "6.0 dB at most". Press the words to start again, or tab to them and press Enter or Space. Over it all is where the ceiling is, what it holds by, and how it is held, playing and in a file.

**4 s**, **10 s**, **30 s** and **All** at the foot of the glass are how long the picture is. All is everything since you opened the editor, and up to two minutes before. In the longer ones each column is the most of a few readings, so nothing brief is lost. The wheel over the picture goes closer to the moment you point at, or further out, and the word beside them, **1x**, looks closer at the levels: 2x, then 4x. The choice changes nothing in the sound and is kept for every plugin of ours with this picture.

In Settings, under **Look**, **Levels drawn** is whether the picture has what came in and what went out, one of them, or only what was taken, and **What was taken** puts away what hangs from the ceiling.

Point at the picture to read a moment of it: it stands still, a line marks the place, and the foot of the glass says how far back it is, how high the peak was as it came and as it went on, and what was taken. Take the pointer off it and it goes on from now. From the keyboard, tab to the picture and use the left and right arrows, with Shift for ten at a time, and up and down for the lane; Escape goes back to now.

Drag the picture up or down to move the ceiling.

![The ceiling held: its line and its words are purple](images/ceiling.png)

![At rest](images/resting.png)

### Setting things

Drag a number up or down to change it; hold Shift for fine moves; double-click it to type a value, or its line to go back to the default. Typing `x2`, `/2`, `++3` or `--3` works from what is there. While you hold a setting its range and default are shown under it, and the foot of the sheet says what the one under the pointer does. Beside the name is the preset that is loaded: press it for the others and to save your own. The arrows undo and redo, and **A B** flips between two sets of settings.

## The settings

### Learn

Learn sets Kit Ceiling for the song it is on. It is the quickest way to start, and what it finds is yours to change.

1. Set **Ceiling** to where the sound may reach.
2. Choose the mark: **Open**, **Gentle**, **Even**, **Loud** or **Slammed**. **Aim** is the same as a number: how many decibels the peaks should stand over the loudest three seconds, from 4 to 14. Under the names are the LUFS that comes to at your ceiling.
3. Press **Learn** and play the loudest part of the song. What was heard is counted from there, and the loudest three seconds of it are what matters, so a quiet verse before it does no harm.
4. Press **Set it**. It takes the eight seconds round the loudest and plays them through itself each way it might be set, all as loud as each other, in the background while your song goes on: some seconds. Then it puts the settings, and says how loud it comes out, what it did and why.

![What Learn found for a made mix](images/learned.png)

It counts how much of what each way does to the sound can be heard, and how much of each drum hit's front is kept, and takes a way of its own only where that is better than the settings it opens with. Often those are best already, and it moves Input alone and says so. Where the mark would do more damage than that mark allows, it stops short and says by how much. It never does more than Kit Ceiling does as it opens.

**What it sets, and what it leaves.** It sets Input, **Gains**, **Link strikes**, **Link sides** and **Auto release**. It leaves the ceiling, **Ahead**, **Release** and how the ceiling is held. It sets them once: from then on they stay where they are until you move them or learn again, while the gain goes on following the music moment by moment. One undo takes all of it back, and a setting you have locked stays as it was.

**From a record** takes the mark from a track you like. Press it, play the track through Kit Ceiling, press **Use it** when its loudest part has played, and Aim is set to how open that track is. How loud you play it makes no odds. Then put your own song back and press Learn.

Nobody but a measure has judged what it finds, so listen: **A B** keeps what you had on the other side.

![The same in the light theme](images/learned-light.png)

### The rest

**Ceiling** is the level nothing goes past, from -24 to 0 dB. It is also the outer ring of the Level knob. Both sides are turned down together unless you let them part, on the Gains tab.

**True peak** holds the ceiling between the samples too, where a converter or an MP3 draws the wave higher than any sample stands. It is on by default. It reads eight points between each two samples, where the standard asks for four. To do that it takes off what lies above 92% of the way to the top of the sample rate, which is above 20.3 kHz at 44.1 kHz and 22 kHz at 48 kHz. Off, the ceiling holds at the samples, and a sound under it goes through to the bit.

**Release** is how long the gain takes to come back after a peak, from None to 500 ms. With two gains it is the slow one's, and at **None**, where it opens, that one comes back in 10 ms by itself, and in 60 under a sound that is a bass and little else. Longer is steadier, and leaves the sound lower for as long. With one gain, None lets it come back as fast as it fell. That keeps the most level, but on a loud held bass the gain moves with every wave of it, which bends it: on a steady 50 Hz tone 3 dB over the ceiling, what is added to it stands 28 dB under it at None, 43 dB under at 100 ms and 54 dB under at 500 ms. Two gains leave it 51 dB under as they open. It is for Light. Past Light the ceiling has next to nothing left to let go.

![Release at 150 ms: what is taken is let go slowly](images/release.png)

**Auto release**, beside it and off as it opens, lets the gain come back by itself, and Release rests while it is on. A lone peak is let go at once, in a few milliseconds. Where the sound keeps the gain down it comes back slowly, up to a fifth of a second. A strike over a loud passage is let go at once as far as the passage, and slowly from there. On a dense sound pushed hard it stays down most of the time, and you will need more push for the same loudness. It too is for Light.

![Auto release on](images/auto.png)

**Gains** is what turns the peaks down. **One** gain does it all, and is still low between two peaks that are close. **Two**, where it opens, share it: a slow one takes what the bass by itself is over by, and what has been over for a tenth of a second, and a quick one only what sticks out of that. What plays under a strike is then turned down only while the strike lands, and a held bass is left alone. The ceiling holds just as surely. It is for Light.

**Link sides** is how far a peak on one side turns the other down with it. At 100%, where it opens, both sides are turned down alike. At 0% each is turned down for its own peaks alone, which keeps more of a drum that is off to one side and lets the picture lean away from it for as long as it is held. With two gains it is how the slow one holds the sides.

**Link strikes** is the same for the quick one: how far a strike on one side turns the other down with it, for the few milliseconds it lasts. It opens at 50%. At 100%, with Link sides there too, the picture between the speakers holds quite still; at 0% a strike is left the most room. The ceiling holds on both sides at any setting of either. Past Light each side is held for itself already, and there is little left for them to do.

![Link strikes let down to 20%](images/gains.png)

![The Gains tab in the light theme](images/gains-light.png)

### How it is held

**Playing** and **Rendering** are how the ceiling is held while you play and in a file your host makes, each a line of four notches.

**Light** is a gain: when a drum goes over, everything is turned down with it for a few milliseconds. It costs little, and it is where Kit Ceiling opens.

**Fair**, **Fine** and **Pristine** hold what goes over by the least change that will hold it, worked out a fiftieth of a second at a time and put where the sound itself is loud enough to hide it. What rides on the drum stays where it was, and the sides keep their detail. They differ in how much work each moment is given: a tenth of it, a third, and all of it. All three are about 32 ms later than Light, and on a sound that is over the ceiling all the time they cost about 3, 5 and 14 times as much. Pristine takes about a quarter of a processor core at 48 kHz on a current machine, and three fifths of one at 96 kHz, where a slow machine may break up while playing. A file made with it only takes longer.

![Playing at Fine, and the file as heard](images/fine.png)

Under each line is what it costs in short, and its lever:

- **Ahead**, at Light, is how far the ceiling looks ahead, from 0.5 to 10 ms: 2 ms by default. One gain falls over the whole of that before a peak. Of two, the slow one has two thirds of it and the quick one the last third. Shorter moves faster, longer is gentler. Under about 1.5 ms there is no room for two gains, and there is one. It is part of Kit Ceiling's latency.
- **Spare tones**, past Light, is how much less of the change is put under a voice or a held note than under noise as loud, from 0 to 18 dB: 18 by default. At 0 loudness alone says where the change goes.

The round button between the lines is **File as heard**. On, as it opens, a file is what you heard, to the last bit. Off, or once you choose a notch on Rendering, a file is made its own way whatever you play, and Kit Ceiling says so in yellow, since the file is then not what you are hearing. To hear it first, play at its notch.

![Light to play, Pristine to a file, said in yellow](images/apart.png)

![The same in the light theme](images/apart-light.png)

Between Fair, Fine and Pristine you can change as it plays. Going to or from Light changes the latency, so your host may restart the plugin.

### Hear and level

**Hear** plays **Out**, what goes on, or **Taken**, only what the ceiling took off, at the level it went.

**Input** and **Link levels** are the knob on the glass. The inner ring is Input, how hard the sound is driven into the ceiling, from -24 to +24 dB. **Link levels** is the round button at its foot: on, turning one ring up brings the other down by as much. The link is the editor's: automation of Input from your host moves Input alone.

**Match** holds how loud it goes out to how loud it came in, so more drive is heard for what it does and not for being louder. It only ever turns the sound down, so the ceiling holds.

**Bypass** passes the sound through unchanged, as late as Kit Ceiling is. It is the On button at the top right, and your host's own bypass.

There is no Mix. Sound mixed back in after a ceiling would go past it.

### Latency

At its defaults Kit Ceiling is 6.7 ms late at 48 kHz: 2 ms of looking ahead, and the reading between the samples. Past Light it is 38.7 ms late. Your host is told, and keeps the track in time.

## Good to know

**With a dither after it.** Kit Dither, or any dither, can move a sample a very little way past the ceiling: at most 0.005 dB at 16 bits. If that matters, set the ceiling 0.01 dB lower.

**With Kit Limiter before it.** Set Kit Limiter's **Catch** to Off and the two ceilings to the same level: its bands bring the mix up, and this holds it. The two and Kit Dither in a row at Brimful's settings do what Brimful does.

**A meter shows it over.** Check that nothing follows Kit Ceiling and that Hear is on Out. A meter that reads 32 points between samples finds nothing over, and nor does one built on the figures printed in the standard, which reads a little high: the ceiling is held to that reading too.

## Sending

Any DAP plugin that listens to a sidechain can listen to Kit Ceiling, with nothing routed in the host. Press the button at the top with a dot and two waves, and switch **Send** on there. In the other plugin's Sidechain sheet choose Sent, and pick Kit Ceiling from the list. Picking it there also works on its own: Kit Ceiling is then switched on for you.

What you hear from Kit Ceiling is not changed. **Send level** is how loud it is sent, from -24 to +24 dB. **Send mix** is what is sent: at 100% what Kit Ceiling makes, at 0% the sound that came in, and between them a blend. Double-click the strip to cut it into bands, up to six, and drag each up or down to give it a mix of its own. More than one band sends it 5 to 40 ms later, which the sheet says; one band adds nothing.

**Name** is what the others see it as. Left empty it goes by its track and its plugin, as in "Drum Bus, Kit Ceiling". Beside Send the sheet says who takes it.

What is sent lines up with the song by itself. It can arrive a little late, by Kit Ceiling's own latency or by a block where the host runs the other plugin first, and the other plugin's sheet says by how much. Its sheet can have it wait for the sound, in a render or always, so that the two are on time. A host that rests a silent track, or renders one track alone, sends nothing from it.

In a host's list the bands are **Send bands**, **Send border 1**, **Send border 2**, **Send border 3**, **Send border 4** and **Send border 5**, and **Send band 1 mix**, **Send band 2 mix**, **Send band 3 mix**, **Send band 4 mix**, **Send band 5 mix** and **Send band 6 mix**. Presets leave all of this as it is.

## What every DAP plugin has

**Every instance**, in Settings under **Instances** and in the header where there is room, lists the DAP plugins that are open, up to 256, in the order of your tracks. Each row has a small live picture of what goes in and what comes out, its level and its main settings, and its bypass. Type a few letters to find one, and choose it to have all of its settings in front of you. The pin at the end of a row keeps it among those you are working on, **Pinned** shows those alone, and a set of them can be kept under a name.

**A and B** and what you can undo are saved with your project, so B and the steps back are there the next time you open it. The button beside them, or a right-click on them, copies one to the other. A preset holds only what you hear when you save it.

**Full screen** is F11, or its row in Settings under **Look**. Escape brings the window back.

**Controllers**, in Settings, lists what each controller moves. **Keep these** has every new Kit Ceiling start with them, **Use those** brings what you kept to this one, and **None** has new ones start with nothing. A button on a controller can turn a switch over, or take a list on to its next, with each press.

**Theme is for**, in Settings under **Look**, is whether the theme you choose is for every DAP plugin or for Kit Ceiling alone. **Make a theme** has a colour for each job, seen as you pick it, and a theme's file dropped on the editor is kept and put on.

**When rendering, everywhere**, **While playing, everywhere** and **Delay, everywhere**, in Settings under Kit Ceiling's own name, hold for every DAP plugin at once, whatever each is set to. Choose **As each is set** and each has its own again.

## Songs

Each time you save a project, how Kit Ceiling stands on each of its channels is kept by itself. In another project, open the presets and choose **Songs**: they are listed by song, then channel, the song saved last first. Type any word of the song, the channel or a value to find one. Point at one to hear it, press it to load it, and one undo takes you back. **Keep** puts it among your own presets, called after its channel and its song.

**Every plugin** also shows what the other DAP plugins on those channels were set to, in words. Load theirs from the presets of the plugin itself.

There is one for each Kit Ceiling in a song, as it was at the last save. If you save the project under another name, that is another song, and the first keeps what it had. A copy that you took off a channel stays in the list until it is taken out.

**Tidy** says what could go, each with why and how many: those as Kit Ceiling starts with nothing moved, the same as a newer one, not in their song's last save, or not saved for a year, and those of your own presets that say what another says. It covers every DAP plugin. **Take out** takes them out and **Put back** brings the last lot back. What a song used is gone for good thirty days after it is taken out.

In Settings, under **Songs**, all of this can be switched off for every DAP plugin or for Kit Ceiling alone. **In the host** also puts your presets, or those and what songs used, in the preset list of a host that plays VST3s. They are copies: save over one there and it is yours, and is not changed again. What you save with the host's own button is listed among Kit Ceiling's presets either way.

This all stays on your computer, in the folder `%APPDATA%\doesdev\Songs`. Kit Ceiling needs to know the name of the song, which not every host tells a plugin. Where it cannot be told, nothing is kept.

## Linking

Any setting can move with the same setting in other DAP instances, whichever plugins they are. Right-click a setting and choose **Link with other instances**: every DAP instance open is listed with a box. Tick the ones to link; one that has no such setting is dimmed. **All** ticks every one that can be, and **None** unlinks. From then on, moving the setting in any of them moves it in all, in its own units: 3 dB is 3 dB everywhere, and a value past another's range stops at its end. **Same value**, where the panel starts, keeps them at one value. **Same distance** lets each stand where it is and moves them together, and one that meets the end of its range goes back to its distance when there is room.

Right-click the power button to link Bypass, so several come on and off together. A linked setting has a small link mark by its name. Links are saved with your project.

![The editor at its densest, in the light theme](images/dense.png)

![The editor in the light theme](images/light.png)
