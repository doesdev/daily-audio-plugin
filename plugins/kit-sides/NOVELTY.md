# What is new about Kit Sides

## What is new

Nothing, and it is not meant to be. Kit Sides is a piece of the kit
given away on its own: the listen, balance and bass guard that every
Daily Audio Plugin working on the middle and the sides ends in
(`docs/mid-side.md`), with nothing before it. The owner's decision
of 3 December 2026 is that the kit's pieces that make sense alone
are always free. So the daily run's promise of novelty does not
apply here, and this file says so.

What it does a little differently from the nearest ones: its bass
guard takes the low end off the sides without turning them against
the middle (`docs/mid-side.md` has the sums), where a plain
high-pass on the sides smears where things sit; and its picture
shows each half as it came in and as it goes out.

## Nearest existing things

- [Voxengo MSED](https://voxengo.com/product/msed): free, and the
  standard. Encodes and decodes mid and side, sets gain and pan for
  each, mutes either, flips phase, swaps channels, and has a
  vectorscope with correlation and balance meters. It does more than
  Kit Sides: it can turn a half up, pan each half, and hand you the
  raw mid and side on two channels for other plugins to work on. Kit
  Sides has none of those.
- [iZotope Ozone Imager](https://www.izotope.com/products/ozone-imager):
  free. Widens or narrows with one control, a Stereoize mode that
  makes mono wide, and three vectorscopes. Kit Sides makes nothing
  wide that is not: it has no stereoizer.
- Goodhertz Midside: paid. Gain and tilt for each half, a mono-below
  control and a shuffler. Its mono-below is the nearest thing to
  Sides from.

## Where I looked

Voxengo's own pages for MSED and its feature list, iZotope's page
for Ozone Imager, round-ups of free stereo imaging plugins (Sage
Audio, RouteNote, Production Expert, Plugin Boutique), and a
Gearspace review of Goodhertz Midside, all on 4 December 2026.

## What would change this

Nothing would make it new. Whether it is worth having beside MSED
rests on two small things: a bass guard that does not turn the
picture, and a face that says what is being heard. If neither
matters to someone, MSED does more.

## Against the best of its kind

Against MSED and Ozone Imager, by `docs/design.md`'s seven:

- The picture: level with both on what it sets out to show, under on
  the rest. Each half as it came in and as it goes out is clearer
  than MSED's meters for the question "what is Balance doing". Its
  cloud of dots is in the Stereo sheet, not on the face, where both
  leaders put theirs.
- Precision: every setting is a kit value.
- Compare and recover: undo, redo and A/B from the kit, as MSED has.
- Explaining itself: every setting says what it does at the foot.
- Fitting the screen: scales whole, three densities.
- Character: the house look.
- Presets: four. There is little to preset.

Under MSED in what it can do: no gain up for a half, no pan for each
half, no phase flip, no channel swap, and no encode-only mode for
putting other plugins between an encoder and a decoder.
