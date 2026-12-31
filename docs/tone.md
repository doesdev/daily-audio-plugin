# The tube and the transformer

Two windows are the same in every plugin: Tube and Transformer. This says what each lever in them stands for, why it is a lever, and how far the evidence goes. It is the reasoning behind `kit/dsp/src/tube.rs` and `kit/dsp/src/transformer.rs`; change it when they change.

The aim is not to copy part numbers. It is to find the few causes that make one valve stage or one transformer sound unlike another, give each cause a lever, and offer a named setting of the levers (a character) for the kinds of part people know. A character is a place to start refining from.

## Tube

Four causes change what a valve stage adds: how it is wired, where it rests, what its grid does when driven, and how much it feeds back on itself. The supply and the top end shape the rest.

| Lever | Stands for | What is heard | At rest |
| --- | --- | --- | --- |
| Stage | Triode, a pentode strapped as one, or a pentode | Even harmonics from the first, or odd ones and a later knee | Pentode |
| Bias | Where on its curve the valve rests | How much second harmonic, which half clips first, starved or full | 0% |
| Grid | The grid starting to conduct | The top half flattening harder than the bottom | 0% |
| Bloom | Grid current charging the capacitor that feeds it | A loud sound pushes the rest down, and it comes back over 30 to 300 ms | 0% |
| Feedback | A cathode resistor left unbypassed | Cleaner and firmer up to the ceiling, then a harder knee | 0% |
| Sag | The supply drooping under load | A held loud sound eases back | 0% |
| Glow | More top into the curve, the same off after | What is added sits higher | 0% |

**Stage** is the largest switch. A triode's current follows the three-halves power of how far it is above cutoff, so its curve is lopsided from the first and what it adds is mostly the second harmonic. A pentode's screen holds its current nearly independent of the anode, so its curve is even either side and what it adds is mostly the third ([r-type](http://www.r-type.org/articles/art-123e.htm), [Blencowe](https://www.valvewizard.co.uk/Common_Gain_Stage.pdf)). An EF86 is both: a pentode of high gain, or strapped as a triode with a mu of 38, which is how the U67 runs it ([Neumann](https://manualmachine.com/neumann/u67/812626-user-manual/)). A triode's top is also a little darker, from the Miller effect, which the screen spares a pentode: the model gives a triode one pole at 14 kHz, strapped one at 20 kHz, a pentode none.

A pentode at rest is a plain `tanh`, which is why it is the rest: a plugin that gains the window sounds as it did.

**Bias** only ever adds to what the plugin itself does with the resting point. Undertow rides it with the bass, and a test holds that the window's Bias moves where that ride is centred and takes nothing from it. Hardware that exposes bias shows how much it matters: the Culture Vulture's manual puts its cleanest setting at 0.25 mA, with less current thin and quick to break up and more of it fat ([Thermionic Culture](https://www.thermionicculture.com/images/stories/virtuemart/product/CultureVultureValveDistortionUnitManual9.pdf)).

**Bloom** is the memory the first version lacked. The times are design values, not measured from any one circuit.

**Feedback** is solved, not delayed by a sample: a delay would turn it into a treble boost. The bypass capacitor's low shelf is not modelled.

Not built: the screen sagging with the supply in a pentode, and noise, hum and microphony. Microphony is the likeliest physical cause of one maker's valve sounding more open than another's. Shiver (2026-12-01) made microphony a plugin of its own, a grid wire shaken by the plugin's own output that moves the valve's gain; it is not a lever of this window. Whether a quiet, fixed version of it belongs here, as part of what tells one maker's valve from another's, is still open.

### The offset

A curve that is not the same either way, or a sound that is not, comes off the plate standing away from nought, by an amount that moves with how loud it is. A real stage has a capacitor between it and the next that lets only the sound through. Until 25 December 2026 the model had none, and the offset went out with the sound: on a lopsided note at -6 dB, 0.011 of full level from Kit Valve as it opens and 0.055 from Stillglow, and 0.33 at worst, pushed 12 dB into a triode biased 60%, which is half the level of the note itself. It took headroom, it counted as loudness where a level is matched, and it clicked wherever the sound was cut.

`kit_dsp::Coupling` is that capacitor, and does one thing a real one cannot. A plain high-pass at 2 Hz turns 20 Hz by six degrees, which beside a dry sound, or a half that is not bent, is a difference that has nothing to do with the valve. So how much of the sound comes through the bend is followed, and that much of it is left out of what is taken off: only what the bend itself put there goes. Three ways were measured on the valve's output, as what each changes beyond the offset, in dB under the sound:

| Sound | Plain, 2 Hz | Less the sound as it came | Less as much of it as comes through |
| --- | --- | --- | --- |
| 20 Hz, quiet, at rest | -20 | -93 | -112 |
| 40 Hz, half level, a triode biased 60% | -26 | -40 | -52 |
| 40 Hz, pushed 12 dB past full, the same triode | -26 | -18 | -44 |
| 41 and 55 Hz together, pushed 12 dB past full, the same triode | -25 | -20 | -28 |

The third is what is built. What it leaves of the offset is 58 dB under the sound at worst in the six plugins (Shiver) and 75 to 140 under in the rest. It takes about a fifth of a second to settle, so for that long after a sudden change of level a little of the offset is there, as it is with a capacitor. What was standing in the sound already is not the valve's and comes through as any sound does.

Three bends that are not the valve have it too, since 25 December 2026, and what each is compared with is most of the work:

- **A coil's second winding** (`Inductor::tapped`). How much the core passes moves within each swing, so a lopsided note left an offset: 0.028 of full level from Small Hours as it opens, and 12 dB under the sound at worst. No winding passes a steady level. What is passed is compared with the lift before the winding, less what steel's losses left standing on it, which is known from the voltage that moves the flux. Now 68 dB under at worst.
- **A coil's shelf on steel** (`Inductor`, in Yoke EQ, Ballast and Bifilar). Steel's losses move with the swing, and leave the capacitor a shelf is taken off standing: up to 0.03 of full level pushed as far as it goes, 24 dB under the sound at worst. It is compared with the same shelf less those losses. Now 85 dB under at worst. A bell is never taken off the capacitor and needs nothing.
- **Ironside's choke**. A high-pass whose corner climbs on each swing of the bass no longer stops a steady level, and left 0.037 of full level on the sides, 7 dB under them. It is compared with the same choke with its corner where it has stood over the last half second. Now 55 dB under at worst, and with the corner still nothing is taken off at all. Keeping the flux in place of the current, which is what a real coil does and would leave no offset, was tried and changes the sides out of recognition: by more than their own level.

Not yet: a transformer with its Source and Grip all the way up leaves 0.001 of full level.

`Tube::plate` is the sample before the capacitor. `ValveLoop` takes that: its tank lets only the sound through already, and its notes are as they were.

### Characters

| Character | After | How well founded |
| --- | --- | --- |
| EF86 pentode, open | An EF86 as a pentode in a microphone or line amplifier, with some sheen | The wiring is; "open" is a reputation |
| EF86 pentode, tight | The same with more feedback and less bloom | The same |
| EF86 strapped | An EF86 as a triode with feedback, as in a U67 | Well: the circuit is documented |
| 12AX7 stage | A high gain triode stage with its cathode bypassed | Well |
| Starved plate | A triode run on too little current | Well: thin, gated, sputtering |
| Push-pull pair | Two valves in push-pull, where the second harmonic cancels | Well |

On makers: Telefunken EF86s are said to have a sheen and Valvos to be tight. Construction does differ (a solid plate against a short mesh, and how prone each is to ring), but no published measurement of one maker against another was found, and listeners' reports contradict each other. So the two EF86 characters are settings of causes that could plausibly differ (rest, feedback, bloom, where the harmonics sit), not models of two factories.

## Transformer

Everything follows from one fact: a core saturates on flux, and flux is voltage added up over time. A low note fills the core sooner than a high one at the same level, so what a transformer adds rises as the frequency falls. The model adds the sound up into flux, bends the flux, and turns only the bend back into sound, so what the core leaves alone comes out exactly as it went in.

| Lever | Stands for | What is heard | At rest |
| --- | --- | --- | --- |
| Drive | Level into the core | The lows thicken and then fold | 0% |
| Size | How much iron: the note at which a full level fills it | Where the thickening starts. Lower is bigger | 60 Hz |
| Iron | Nickel to steel | Clean then a sudden knee, or an earlier, softer bend and a grain on quiet sounds | Nickel |
| Source | The resistance of what feeds it | More of the bend, and less bass until the sound is loud | 0% |
| Grip | A standing current in a gapped core | Even harmonics, and some bass given up | 0% |
| Top | The windings' resonance brought down into hearing | Where the top turns over | 0% |
| Ring | How little the load damps it | A smooth roll, or a peak with an edge | 20% |

**Source** is the lever most transformer plugins lack and the one the best evidence is for. The lows are lost where the core's reactance falls to the source's resistance, and the distortion heard is the core's magnetising current times that resistance, so the same iron is clean from a low source and coloured from a high one ([Whitlock, for Jensen](https://www.jensen-transformers.com/wp-content/uploads/2014/09/Audio-Transformers-Chapter.pdf)). A core's inductance also rises with level before it saturates, which is why a loud low note gets through a high source that holds a quiet one back. Once the core is full it gives nothing more, so the source's share of the bend falls away with the core's slope: a saturated core is never louder than the sound fed to it.

**Iron**: steel distorts low notes even at low level, and does not get much worse until it saturates, which is at a higher level; a high-nickel core is clean until its knee ([Whitlock](https://www.audiotechnology.com/features/more-than-meets-the-eye)). Steel's lag is a simple play operator here, not the Jiles-Atherton model, which is the better one and costs a solver each sample ([Holters and Zölzer](https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2017/10/Holters_jamodel_DAFx16.pdf)).

**Grip**: direct current in a winding reduces inductance and adds even harmonics (Whitlock). Both are coupled inside the one lever. A plugin can also lean on the core from outside, either way, and move the lean as it plays (`Transformer::next_leaning`): a remanence written by the plugin's own rule rather than grown from a hysteresis loop. It adds to Grip and is not a lever of the window.

**Top and Ring**: in hardware this resonance, from leakage inductance and winding capacitance, sits from about 30 to over 100 kHz, and the load decides whether it peaks or rolls. Top brings it down as far as 8 kHz, which is further than any real part: it is a lever for the effect, not a measurement.

Every plugin that bends through a window runs the bend through the kit's oversampler (`docs/quality.md`).

### Characters

| Character | After | What is known | How well founded |
| --- | --- | --- | --- |
| Mic output, T14 kind | The Haufe T14/1, the output transformer of the C12 and ELA M 251 | 11.5 to 1, a primary near 2.95 kohm, fed from a valve's plate | Weakly: no core alloy, inductance or level limit was found. Its settings follow from the high source and the high ratio |
| Ouncer, O-12 kind | The UTC O-12, the 1176's input through revision F | One ounce, rated to +8 dBm, 30 Hz to 20 kHz | Fairly: the catalog figures say it fills at ordinary line level |
| Gapped output, LO1166 kind | The Marinair LO1166 after a Neve class A output stage | Gapped, about 80 mA standing in it, a low source, damped by a network | Fairly: steel is from a replica maker, the rest from measurements on forums |
| Clean nickel input | A high-nickel input transformer of the Jensen kind | 0.002% at 20 Hz and +4 dBu | Well |
| Big steel output | A large steel output transformer | None verified | Weakly |

One correction to what was asked for: the T14/1 turned up as a microphone's output transformer, not a console's. If the one meant is in other gear, the character should be looked at again.

Sources for the three parts: [T14/1 resistances](https://groupdiy.com/threads/haufe-t14-1-dc-resistance-comparision.60951/), [UTC catalog, 1963](http://bitsavers.trailing-edge.com/components/utc/1963_UTC_Catalog.pdf), [1176 revisions](https://www.mixonline.com/recording/1176-revision-history-372048), [LO1166 gap and current](https://groupdiy.com/threads/lo-1166-gapped-neve-output-iron.6628/). The nickel figure is from Jensen's JT-11-BMCF data sheet.

## Inductor

A third piece stands beside the two: a band of an equaliser made by a coil (`kit_dsp::Inductor`). An equaliser of coils and capacitors lifts or cuts round a pitch because a coil and a capacitor ring there, and a coil is wound on a core, which fills as a transformer's does. As the flux in it rises its inductance falls: the pitch the band rings at moves up, the band widens, and what passes is bent the same both ways, which is odd harmonics. Played quietly, or with no drive, it is a plain bell.

| Lever | Stands for | What is heard | At rest |
| --- | --- | --- | --- |
| Drive | How hard the coil is pushed | Nothing, then the lift giving way and moving up as the sound gets louder | 0 |
| Size | The pitch a full level fills the coil at | A band set under it fills sooner: the low bands lean first | 100 Hz |
| Iron | What it is wound on, nickel to steel | Nickel holds straight then goes at once; steel bends early and gently, gives up its lift sooner, and remembers | nickel |

The levers are the transformer's on purpose, so a plugin with both can be set with one habit of mind. It is kept out of the kit's clean equaliser on purpose too (`docs/eq.md`, "The inductor"): there the curve drawn is the sound, and a band that bends cannot promise that.

Steel remembers by the transformer's own lag: its magnetisation follows the flux only once the flux has moved far enough either way. Inside that play the core is stiff and past it gives, so a steel coil's inductance rises with level before it falls, and the band leans down a little before it moves up. A band is a bell or a shelf either way; a shelf pushed gives way round its corner, where the coil carries the sound.

### Notes it holds

A narrow lift on nickel does something a plain bell cannot. A loud note a little over its pitch fills the core, the band moves up towards the note, which fills the core more, and past a level that runs away: the band jumps onto the note. As the note dies the lift it now has keeps the core full, so it lets go only some way under where it caught. Between the two levels how far a note is lifted hangs on whether it was louder a moment ago. It is the jump of a spring that stiffens as it is stretched (Duffing's), and what is called ferroresonance where a mains transformer does it.

It was in the coil from the first and was found on 30 December 2026 by sweeping a note up in level and back. What sets it, measured:

| What | What it does |
| --- | --- |
| Drive, or level | Moves where it catches and where it lets go by the same: four times the push is 12 dB on both |
| Width and gain | How far apart the two are. 12 dB at a Q of 2 holds over about 1 dB, at 4 over 5, at 8 over 12, for a note swelling and dying at 25 dB a second |
| The note | Further above the band is caught louder, and held over more, up to about half an octave over |
| Iron | Steel's losses damp the ring as it fills. At 30% steel the two are 1 dB apart where nickel's are 3, and near all steel there is nothing |
| Sharing a core | A dB or so. A band before it in the row moves both levels by what it lifts the note |

A bass note with its overtones, noise 12 dB under it, a fifth beside it or a kick over it is still caught and still held, by the level of its own lowest tone: a saw's is about 4 dB under the saw's. `coilHold` in the kit's page works out the two levels, taking the flux to be as plain as the note, and is held to the coil run by the same table in two tests.

### Several on a core

Several bands can be wound on one core (`kit_dsp::Coils`), which no passive equaliser does: there each band has a coil of its own. Here each band's flux fills the core for all of them, by as much as `share` says, so a loud low note makes every other band harder to magnetise for as long as it sounds: their pitches move up and they widen in time with it. With nothing shared it is the bands in a row.

The way the bands of a real passive equaliser lean on one another is the circuit they share, through their impedances, and is not here.

Or they can share the circuit, as a passive equaliser's bands do (`kit_dsp::Arms`), each coil on a core of its own. There a coil that fills has less inductance, so its arm rings higher and takes a different part of the current the others have to share: every band moves, by the point they meet at and not by the iron. Which coil works hardest is not the one a person might guess: one that lifts stands between what feeds the point and the point, and one that cuts has only what is left at the point across it, so for the same sound at the same number of dB a lifted coil is worked about six times as hard as a cut one, and fills long before it.

Or the circuit can be any other. `kit_dsp::Circuit` takes what is joined to what and solves it whole, so a coil can be what cuts by itself, or stand in the sound's way with another below it that answers it, as in Slide Rule.

### A core that remembers

The coils of a `Circuit` are on another model of a core, `kit_dsp::Metal`. The first model has one play in it: under it nothing is lost, and past it everything is. A real core is a great many small regions that each let go at their own moment. This one is twelve plays side by side, spread so that three things every real core does come out of it, none of them put in by hand:

- **It bends at a whisper.** What a small swing loses goes as its cube (Rayleigh's law), and what it adds is a third harmonic in step with that. So the harmonic falls by a decibel for each decibel the sound does, where most things that bend fall by two.
- **It makes small loops inside large ones,** so a quiet high sound over a loud low one is treated by where the low one has taken it.
- **It is left magnetised** when a loud sound stops short, and the next quiet sound then has an even harmonic it would not have had. In a core with a gap, as all three of these have, that is far too faint to hear.

| Metal | What it is | What is held to published figures | What is chosen |
| --- | --- | --- | --- |
| Dust | Permalloy powder in a ring, 125 times air | How it fills under a steady current ([its maker's curve](https://www.mag-inc.com/Products/Powder-Cores/MPP-Cores/MPP-Material-Curves), to 4% down to half and 10% to a third); what it loses ([Legg's coefficient, 1.6 millionths a gauss](https://pccomponents.com/datasheets/ARN-POWCORE.pdf)); what holds it on ([0.3 oersted](https://coefs.charlotte.edu/mnoras/files/2013/03/Transformer-and-Inductor-Design-Handbook_Chapter_2.pdf)) | Nothing |
| Nickel | Four parts nickel to one of iron, rolled thin | Its permeability at rest and at most, what holds it on, how much it carries | A gap that leaves it 1,000 times air, and how sharply it fills |
| Steel | Silicon steel, stacked | The same | A gap that leaves it 500 times air, and how sharply it fills |

What does not fit: for dust, the maker also draws how much easier it gets to magnetise at a middle swing, and no core that obeys Rayleigh's law has that and the published loss at once. The loss was kept, since it is what is heard, and the other is several times what is drawn. All the figures are of metals sold since 2003; none is of a coil from the years these circuits are from. No coil has been measured here.

Which to choose for a plugin: dust where the coil should hardly be there, nickel where it should be clean and then not, steel where it should always be heard a little.

A band on a core can be off (`Coils::on`), and off means it is not there: no part in the sound, none in the core, and the others are sample for sample what they would be had it never been wound. That is the owner's rule of 7 December 2026 for every plugin with bands of its own, where it makes sense: a band that is switched off has no effect at all. A band set to do nothing is not the same thing, since its coil is still on the core and still fills it.

A band can be taken off a second winding on the core (`Inductor::tapped`, `Coils::tapped`): the owner's choice of 7 December 2026, for a loudness contour that gives way by itself. A plain band is the coil's own circuit, and as its core fills it moves up and widens but stays as tall. That was measured: an 8 dB shelf under 100 Hz lost half a dB under a loud note. A tapped band is the same circuit with what it adds to the sound picked up by another winding, and a winding is given only what the core passes to it: all of it with the core empty, and when it is full no more than a winding in air would get, which is the coil's floor (0.15). So what a tapped band adds falls as the core fills: the same shelf went from 7.7 dB to 3.1 dB under the same note, and on one core the lift at the top went with it. Quiet, tapped and plain are the same band to the sample. It is a plain reading of a real thing, mutual inductance falling with the core's permeability, and not a model of any circuit; the fall follows the wave, as everything on this core does.

A core can also be filled from beside by a winding that is not a band (`kit_dsp::Winding`, `Coils::next_beside`): a key sent through it fills the iron and is never heard. A coil's flux is its voltage summed over time, so a low key fills the core far sooner than a high one at the same level, by the pitch; `size` is the pitch a full level fills it at, as for a band, with the same eight times either way as the most and the least. It reaches every band whole, whatever they share with each other, since it is on the core itself.

A plugin takes the coil as four settings: `kit::coil_drive`, `coil_size`, `coil_iron`, and `coil_share` where its bands are on one core. Yoke is the first to. `kit::coil_on` is a band's switch and `kit::coil_key` how hard a key is pushed into the core.

Its window is the third beside the valve's and the transformer's, the way in at the same place on the foot: a character to choose, At rest, Done, a small picture and the core's three levers, Drive, Size and Iron. Share is not in it, nor moved by a character or by At rest: how much of one core a plugin's bands are on is that plugin's own, on its own sheet. The picture is the one thing of its own: a band as it is set, dotted, and as the core has it now, with a bar under them for how full the core is. The band is the plugin's (`ui.coilBand`), how full is its meter `core`, and it moves with the sound. The line is worked out from how full the core is, half the fullest it has lately been, and is not a measurement.

### Characters

Five to start from, none a copy of a part: a large steel choke (size 60 Hz, iron 90%), a small nickel coil (300 Hz, 5%), a toroid half and half (120 Hz, 40%), barely leaned on (drive 15%) and pushed until it gives (drive 90%). They are this kit's guesses at kinds of coil and were chosen by ear by nobody.

## How to check a change

- A low sine at rising level, at 20, 40 and 100 Hz: the third harmonic should come in an octave higher for each doubling of level.
- A quiet low sine through steel and through nickel.
- A square wave through Top with Ring up and down.
- A loud burst and then a quiet tone through Bloom: the quiet tone's second harmonic should fade over the release.
- A lopsided note through anything that bends: `kit_test::checks::the_bend_leaves_no_offset`.
- Nothing here has been compared with the hardware by ear or by measurement. Whoever owns a T14/1, an O-12 and an LO1166 is the test.
