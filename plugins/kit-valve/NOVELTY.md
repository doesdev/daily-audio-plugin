# What is new about Kit Valve

## What is new

Nothing, and it is not meant to be. Kit Valve is the one plugin kind
in this repo that does not claim to do something new to the world:
it is a piece of the kit given away on its own. Every Daily Audio
Plugin that models a valve runs it through `kit_dsp::Tube`
(`docs/tone.md`); this is that valve with nothing before it and
nothing after. The owner's decision of 3 December 2026 is that the
kit's pieces that make sense alone are always free, the valve first
among them. So the daily run's promise of novelty does not apply
here, and this file says so rather than dressing a valve stage up as
an invention.

What it has that the nearest free ones do not is small and worth
saying plainly: the curve drawn with the sound on it, so you can see
whether the sound reaches the bend; seven named levers where most
free saturators have one to three; and oversampling that follows the
sound.

## Nearest existing things

- [Klanghelm IVGI](https://klanghelm.com/contents/products/IVGI.php):
  free, and by wide agreement the best free saturator. Drive, an
  asymmetry control and a response control that tilts where it
  saturates, with VU meters. Kit Valve has more levers and a curve
  to look at; IVGI has years of ears behind its sound, which this
  does not.
- [Softube Saturation Knob](https://www.softube.com/saturation-knob):
  free, one knob and a three-way switch that keeps the highs or the
  lows out of it. Faster to use than Kit Valve; far less to set.
- [Voxengo Tube Amp](https://www.voxengo.com/product/tubeamp/):
  free, a single triode with drive, bias and a filter. The nearest
  in kind. Kit Valve adds the pentode and strapped stages, grid
  conduction, bloom, sag and feedback.
- Soundtoys Decapitator and FabFilter Saturn 2: paid, and what the
  kind is judged by. Five styles and Punish; many styles in bands
  with modulation. Kit Valve is one valve.

## Where I looked

Round-ups of free saturation plugins (Bedroom Producers Blog,
MusicRadar, RouteNote, Sage Audio, eMastered, MIDI Nation, searched
4 December 2026), KVR's forum on cheap saturators, and the makers'
own pages for the three free ones above. No search was made for
prior art in the valve model itself: that was done when the kit's
valve was built, and is in `docs/tone.md`.

## What would change this

Nothing would make it new. What would change whether it is worth
giving away is a person listening to it beside IVGI and finding it
has nothing of its own to say. Nobody has listened to it yet.

## Against the best of its kind

Against IVGI, Saturation Knob and Decapitator, by `docs/design.md`'s
seven:

- The picture: ahead of the free ones, which show meters or nothing.
  The curve with the swing on it says whether anything is happening.
  Saturn 2 shows more: bands, and the spectrum.
- Precision: every setting is a kit value: typed, stepped, fine with
  Shift.
- Compare and recover: undo, redo, A/B and Match from the kit. IVGI
  and Saturation Knob have none of the first three.
- Explaining itself: every setting says what it does at the foot.
- Fitting the screen: scales whole, three densities.
- Character: the house look. Worse than Decapitator at saying "this
  is a box you want to turn up": it looks like a tool.
- Presets: five of its own and the kit's valve characters. Fewer
  than Decapitator or Saturn ship.
