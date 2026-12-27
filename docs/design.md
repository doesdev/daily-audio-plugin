# The look, and the bar it is held to

Every editor in this repo starts from `kit/ui`. This says what the
bar is, what the kit gives every plugin toward it, what the look is
and what each part of it means, and what it avoids.

## The bar

The cornerstone rule: **a plugin's editor must meet or exceed what the
best makers in its field ship.** That does not mean looking like
theirs. It means asking, for the kind of plugin this is, what makes
the best ones a pleasure to use and to look at, and being at least
that good at each.

Looking across the makers people pay for, the same things recur:

1. **A picture that is the plugin.** The best editors are built round
   one live picture of what the plugin is doing to the sound, and it
   is theirs alone: an equaliser shows its curve over the spectrum, a
   compressor shows what it is taking away. Nobody could mistake it
   for another plugin's.
2. **Precision.** Fine adjustment, a value you can type, a default one
   gesture away, numbers that say what they are in.
3. **Compare and recover.** A and B, undo and redo, inside the plugin.
4. **It explains itself.** What a control does is one glance away, not
   in a manual.
5. **It fits the screen it is on.** The window resizes and everything
   scales with it.
6. **A character.** One look at a screenshot says who made it.
7. **Presets** that show what the plugin is for.

Before a plugin's editor is written, its run names at least two of
the best plugins of its kind in `benchmark.json` and says, for each
of the seven, how this one compares. "Under, and here is why that is
acceptable today" is an answer. Silence is not, and the check fails on
it. `docs/benchmarks.md` is the rule in full: it applies to every
interaction in the kit as well, one entry each in
`kit/benchmarks.json`.

### What the kit gives every plugin

| | How |
|---|---|
| A picture | `picture(ui, draw)`: the glass to draw on, redrawn as settings and meters move or are taken hold of. What to draw is the plugin's job, and its main one. |
| Precision | Drag a number, Shift to go a tenth as fast, wheel and arrow keys by a step, double-click its line for the default, double-click the number (or Enter) to type one: `8k`, `1.2k Hz`, `-6`, a note for a pitch (`A4`), `x2` or `++3` for a multiple or a sum of what is there, the name of a choice. While it is held, the ends of its range and its default are shown. |
| Compare and recover | Undo and redo (the buttons, Ctrl+Z, Ctrl+Shift+Z) and an A/B switch that can copy one to the other, in every header. They are still there when the editor is opened again, and when the project is. Each step goes to the host as a proper gesture. |
| Explains itself | The foot of the sheet says what the control under the pointer is and does, from the spec's `about`. Write an `about` for every setting. |
| Fits the screen | The page is scaled by as much as the window allows and then laid out to fill it, whatever its shape: the glass and its picture take the room. Density (Roomy, Regular, Dense) trades the size of the numbers for room on the glass, and a plugin whose controls are too many for the roomier ones offers only those they fit in. |
| A character | The house look, below. |

### Where the kit is still under the bar

Be plain about these in `NOVELTY.md` until they are fixed:

- **No modulation**, which the leading synths have.

## The design, and what of it is built

The look was settled on a design canvas before any of it was built
(`docs/decisions/0007-direction-c.md`). The canvas holds more than the
kit has yet. Built: the glass and the sheet, the number as the
control, pills, a menu, a switch, the segmented level, the header's
tools, density, both themes, the fader and the metering fader,
settings in groups with a small chart for each, linked, opposed,
mirrored and span controls, the pad, the preset browser, the settings
panel, a value's menu, help, and the notice for empty and error
states. `npm run gallery` draws them all, in both themes, into
`docs/images/kit/`.

The visual equaliser is built (`equaliser` in the kit's page) from
boards of its own, `design/canvas/eq`, which took the agreed board
further: up to 24 bands chosen on the glass, by two arrows or from a
list; the part a band works on as one selector with a picture; a
second view for a band that follows the level; and a pill on the
header for phase. Where the built one departs from its boards: a
pitch reads in Hz as every other number of the kit does, and the
switches in its foot are the kit's pills.

Drawn and agreed but not built: gain reduction
over time and the stereo fan, which the kit can now feed (the sound
itself reaches the page, with a spectrum) and which wait for the
first plugin that needs them; the keyboard, which needs notes from
the page; and the envelope with modulation in blue, which needs a
modulation system. Each is built from the canvas with its own tests,
and not redesigned on the way.

## Depth

Two things, one over the other. A **glass**, near black in both
themes, holds the picture. A **sheet** in the theme's own tone holds
the settings and lies over the lower edge of the glass, with a shadow
under it. That overlap is the depth: no bevels, no inner glows, no
borders round groups. In the dark theme the sheet is the lighter of
two dark greys and the glass takes a hairline edge, so the two still
stand apart.

## Colour

Mostly one tone: ink on the sheet, off-white on the glass, and one
softer tone of each for what matters less. Colour is spent on three
things only.

- **Purple means: this is what you are touching.** A setting's name,
  number and line turn purple while it is dragged or typed, and what
  it shapes in the picture turns with it. Let go and it is ink again.
  Nothing is purple at rest but a switch that is on.
  The one exception is the plugin's name under the DAP mark: it is
  the brand's own purple, by the owner's choice, and nothing else
  borrows it.
- **A level's colour is news.** Ink up to -24 dB, then green, yellow,
  orange and red, in segments with space between and no gradient. The
  number takes its segment's colour from yellow up.
- **Blue means a setting is being moved for you** (modulation). It is
  agreed on the canvas and reserved; the kit does not draw it yet.

The tokens are at the top of `kit/ui/kit.css`: the sheet's (`--ink`,
`--soft`, `--track`, `--touch`), the glass's (`--g-ink`, `--g-soft`,
`--g-line`, `--g-touch`) and a level's zones (`--z-green` and so on,
which differ on the light sheet so they hold their contrast).

## The controls

- **A value** (`value`): the number is the control. Its name, the
  number large with its unit small, and under it a 3 pixel line that
  shows where it sits in its range. A grip shows on the line under the
  pointer. A setting that rests inside its range, such as a trim or a
  pan, takes `bipolar` and fills from its default, with a mark there.
- **A choice of a few** (`choice`): pills, the chosen one filled in.
- **A choice of many** (`menu`): the choice written large over a line.
- **On or off** (`toggle`): a switch, and beside it what it is and
  which it is, in words.
- **A leaning between two things** (`slider`): a line and a round thumb, with a word at each end and no number. Used sparingly, for a setting that is felt and not read, where a number would only pretend to mean something. Anything whose number is worth reading stays a value.
- **A level** (`meter`): the number is the meter, with six segments under it breaking at -24, -12, -6, -3 and 0 dB. The top of the scale is stretched so the last 12 dB get half the bar. Over 0 dB the bar is full and the number says how far over, to a tenth. The last segment is the clip lamp and stays lit until clicked, or put out by a key. On the way out, how many samples have clipped is counted in red at the end of the name's line, and goes with the lamp.

Anything pressed is at least 44 pixels (38 at Regular, 32 at Dense).

### On pictures, meters and waves

These are where an editor most easily turns into every other editor.
One way of drawing, whatever is drawn: what went in is dashed or dim,
what comes out is solid ink, what is being touched is purple. Columns
and blocks have gaps. Nothing glows and nothing is filled with a
gradient. Each plugin picks the one picture that shows its idea, and
may invent another in the same hand.

## The drawer

What is deep and used beside the editor opens in a drawer from the right: Settings in every plugin. It sits under the header, so undo, compare, bypass and the tools stay in reach, and neither the glass nor the sheet moves for it. It has tabs where it holds more than a screen of one kind of thing (Settings: Look, Feel, then the plugin's own), and each row is a name, one line on what it does, and the choice. Done, the tool that opened it, or Escape puts it away.

A product may have a drawer of its own for its deeper settings (`drawer`), where there are more than a sheet of large numbers could hold: there they are one to a row (`rows`), a name, a line on what it does, and a line with a thumb, pills or a list. A tab may also hold rows of the product's own (`ownRow`), for what is neither a setting nor the host's: a pick the product keeps, how something of its own stands. They look as a setting's row does and come first, since a person should not have to know which kind a row is. Tabs that do not all fit slide under the strip's edge, which fades where there are more; they are never made smaller to fit. Where the product has a list of its own things to pick from (`ownList`), a row is a thing, and the chosen one is lifted the way a chosen pill is. A long list has a field over it to type in (`ownFind`). What else can be done to a row (delete it, rename it) is behind one small button at the row's end, never an icon for each thing on every line. The one exception is a star, where the list has favourites (`ui.favourites('takes')`, given to `ownList`): it shows on the row being looked at and on those that have one, and those come first the next time the list is drawn. A list whose things can be heard gives `hear` and `quiet`, and one is heard by pointing at it, as a preset is. `rename` has a row named where it stands, `tags` and `tag` put the line of tags over the list and let a person write them, `several` is what can be done to many at once, and `out` drags one off: give those that make sense for the things listed, and `kept`, an object made once, so that what is picked and narrowed to outlives the list being drawn again. The bar for those picked lies over the list's foot, so no row moves under a pointer as it comes.

A panel that belongs to one control (a preset list, a band's Mix) still opens in the sheet, where that control is. One that needs more height than the sheet has goes up over the foot of the glass, and nothing under it moves; one that would cover more than half of the picture is laid over the whole editor. Whatever is put away gives the keyboard back to what opened it. The drawer is for what belongs to the whole editor.

The owner chose this on the design canvas on 20 December 2026, over the settings panel that lay across the sheet: it reads better, and a product with more depth than a daily plugin (an Advanced with a hundred rows, a list of takes) needs it.

## A task that takes the window

Some work wants the whole window for a while and then gives it back: editing what was played, a calibration in steps. A task is still a glass over a sheet, with its own picture and its own settings, and a header that has Back, the task's name, and whatever the task puts beside that. What was there waits under it and is as it was left. Back, or Escape once nothing else is open, puts it away (`openTask`, `taskHeader`, `closeTask`). Work that is several such pages goes a tab apart in one task (`openTasks`): the tabs stand where the name would, each page waits as it was left, and what the task puts beside them, a transport say, is one and stays.

Three kinds of window, then, and which to use: the editor itself; the drawer, for what is deep and used beside the editor; a task, for work that needs all of it.

## Type

One family, Bricolage Grotesque, carried in the page so an editor
looks the same in every host and in the screenshots. Numbers are set
at 46 pixels (34, 26 by density), weight 500, tightly spaced; names
and notes at 13, in sentence case. No capitals for labels, no
monospace for numbers.

## Nothing moves but what is moved

Pointing at a control, turning help on, a longer hint, a wider number:
none of them may change where anything else is. Text is given a box
and made to fit it, drawn smaller within reason and cut short past
that; the box does not grow. `kit/ui/gallery.test.js` holds every
control to this at every density. A plugin's own additions to a page
are held to the same.

No tooltip is the browser's. Nothing carries a `title`; a tool's name
and what help says of it come from the kit's own tip.

## What it avoids

The habits of generated interfaces. None is in the kit, and a
plugin's page should not bring one back:

- labels in capitals, or letter-spaced;
- a monospace face for numbers;
- every group in the same rounded card, whatever it is;
- a knob as an arc or a ring of lights, with the one exception set
  out under "The one knob" below; a meter as one bar fading from
  green to red;
- a glow, or a gradient under a curve, as decoration;
- a near-black ground with one bright accent, or a cream ground with
  a serif and a clay accent;
- a label above a thing that already has a name;
- colour to make a page lively rather than to say something;
- emoji or arrows in labels.

## Making a plugin's editor its own

Spend the effort on the picture. The controls should look like the
house's; the picture should look like nothing else. A control the kit
does not have is drawn on the canvas first if it is not there, built
from the same tokens, and goes in the kit if a second plugin would
want it. A plugin's `ui/style.css` may set any token; changing
`--touch` away from purple needs a reason a person would accept.

## Checking it

Every scene is shot in the dark theme unless it says `"theme":
"light"`. Each plugin shows its editor in both. Look at both before
committing: contrast that works in one is the commonest thing to
break in the other. Then put the picture beside a screenshot of the
best plugin of its kind and ask which you would rather use.

## The one knob

The house control is a number with a line under it, and that is what
a setting gets. There is one knob in the kit, `levels`, and it is
there because of what it holds, not because knobs look like audio:
two levels that belong to each other, how hard the sound goes in and
how loud it comes out, which a person working a valve or a core moves
as one. Two rings round one centre say that in a way two numbers side
by side cannot. Input is the inner ring and output the outer; each
fills from the top, so while they are linked they mirror each other,
and the link sits in the gap the rings leave at the foot.

It stands in the glass beside the two meters it sets, which sit one
over the other there: "Level" over the knob on a line with "In" over
the meters, and the link's foot level with the lower meter's bar. The
owner chose it and its place on the design canvas on 2026-11-29. It
is the kit's own and is not to be taken as leave for a second knob.

