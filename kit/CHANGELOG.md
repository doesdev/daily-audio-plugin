# The kit: what changed

What changed in the kit every plugin is built on, for whoever writes
one. An entry a day, newest first. What a person using a plugin sees
is in that plugin's own `CHANGELOG.md`.

## 2026-12-23

- The setup replaces, and removes, a VST3 that is a single file, as one copied in by hand can be. It had failed on one, since its own are folders.
- A VST3 with MIDI in is told the scale the song is in when the host sends one, a chord track's say (`block.transport.scale`): its root and its notes above it, holding until another is sent. No plugin in the line-up reads it yet, no host has been confirmed to send one, and a CLAP is never sent one.

## 2026-12-22

- A plugin can bring a project that an earlier release of it saved up to this one: `Plugin::reopened(settings, parts)`, for settings that follow something it keeps when a later release moves what they follow. It is asked before the sound, the VST3's controller or the host reads the project, so no host is told of an edit or marks the project changed. A plugin without it opens projects as before.
- A plugin's side can ask the editor's window for what only a window can do (`Hand::ask`): a file dragged out of the editor into the host as Explorer drags one (`Ask::Drag`), a file shown in its folder (`Ask::Show`), and the keyboard given back to the host (`Ask::Keyboard`). It hears how each went (`Side::answered`). The file is the side's to name and never the page's, and what was asked with no editor open is not done by one opened later.
- Everything a plugin's side says reaches its page at the next tick. It went one message a tick, so a side that said more than thirty a second, a line as it is sung and where a loop is say, left its page further behind for as long as it went on, by as much as eight seconds, and then lost the oldest.
- An instrument that takes audio in (`Role::Instrument` with `audio_in`) has it told to a VST3 host as a sidechain and not as its main input, so a host offers to route a track to it. No plugin in the line-up is one yet.
- A plugin's side is told when a project has been opened (`Side::opened`) and when one is about to be saved (`Side::saving`), both before the host's own call returns. Before, a side found a project at its next tick, so a host that opened one and rendered it at once could play its first blocks without what the side makes of it, and a save had only what the side happened to have put. What `process` sent back before the save is heard before it, and what it sent before another project opened is never taken for the new one's. A side that does neither is as it was.

## 2026-12-21

- A header with more in it than its window holds folds some away, a step at a time and no further than it needs: the density and theme switches first (both are in Settings), then the gaps close up, and last undo and redo (Ctrl+Z still works). A header that fits is as it was. Before, the last tool was pushed off the window.
- A page a product brings is scaled to its window: `attach({ size: [width, height] })` says what it was laid out for, and the editor zooms the whole view by as much as the tighter direction allows, never under half. The page then lays out in the room left over. Its own pointer sums need no change, since everything is scaled as one. The kit's own page scales itself as before.
- A page a product brings can offer the theme in a control of its own: `attach()` also returns `look`, with `options()`, `now()`, `pick(name)` and `on(fn)`. It is the choice Settings makes and every other editor follows it.
- A picture can be drawn every frame against the clock: `picture(ui, draw, { live: true, seconds })`. Its pen has `now` and `heard(meter)`, that meter's readings with the time each was heard, and `sweep` places them as lines running left at a steady speed with the newest at the head. For a line of what was heard that must move evenly whether or not anything is said. A picture without `live` is drawn as before, only when something changes.
- A plugin with more on its page than a roomy page holds can leave the roomier densities out: `mount(build, { densities: ['regular', 'dense'] })`. The switch steps through only those, Settings offers only those, and with one there is no switch and no row. What a person chose for every editor is not changed by it: a choice the plugin cannot show is shown as the nearest closer one, and the next editor is as roomy as they asked.
- The look is a stylesheet of its own, `kit/ui/look.css`: the type, the colours of both themes, a level's zones and the sizes density changes. `kit.css` keeps the elements. The kit's page links both, so nothing a person sees changes; a page a product brings links `look.css` and the fonts and has the same names to draw with. A plugin's `style.css` that sets the kit's names works as before.
- A product can bring a page of its own in place of the kit's: its files are the plugin's `ASSETS`, with its own `/index.html`, and the page joins the editor with `attach()` where a page of the kit's calls `mount`. It wears the theme and density a person chose and talks with the plugin's side (`tellSide`, `onSide`). Nothing of the kit's page is built for it. `docs/decisions/0016-a-page-a-product-brings.md` says why and what follows.

## 2026-12-20

- A picture can be asked to draw again: the element `picture` returns has a `refresh()`, for a picture of something of the product's own that is neither a setting, a meter nor what its side said.
- A product's own rows can sit on a task's sheet as well as in a drawer: `ownRows(...rows)`, and they look the same in both.
- A row of a product's own list can have more done to it than being picked: a sixth thing in its item, `[[name, run, key]]`, gives the row a button at its end that opens those as a list, and a key that does one from the row. When a row goes, the keyboard stays on a row.
- The rule for `process` is said more exactly: it never allocates and never waits. A lock may be tried there with `try_lock` and never waited on.
- A plugin's side can hold one thing in common with its audio half, for what is too big or too often changed to send between them, as a recording is: the side gives it as `Side::common`, and the plugin is handed it in `Plugin::join` straight after `new`, every time the host makes the plugin again. What the audio thread does with it is the plugin's to keep honest: `process` still never waits. No plugin uses it yet.
- A product can put a field beside a list of its own to find one by typing: `ownFind(label, { said, heard })`. The product hears every letter and narrows the list; down goes to the first found and Escape empties the field. Nothing uses it yet but the gallery.
- A list that opens from a pill or a right-click and is longer than the window now stays inside the window and scrolls, where it used to run off the top, and a picker's list opens on the one chosen.
- A product can show a list of its own things to pick one from: `ownList(items)`, each `[title, about, chosen, press, end]`, a row to a thing with the chosen one lifted, walked by the arrows, Home and End and picked by Enter or Space. With nothing in it, it says the words given as `empty`. Nothing uses it yet but the gallery.
- A drawer with more tabs than fit no longer cuts the last ones off: the strip slides, fades on the side where there are more, keeps the chosen tab in view, and moves by the arrows, Home and End.
- A tab of a product's drawer can hold rows of the product's own beside its settings, for what is neither a setting nor the host's: `{ name, handles, own }`, where `own(again)` returns rows made with `ownRow(title, about, ...controls)`, `ownOptions` (a choice as pills) and `ownValue` (words where a value would be), and `again()` draws the tab again where it stands. Nothing uses it yet but the gallery.
- A product can have a drawer of its own beside Settings: `drawer(ui, title, tabs)`, each tab a list of settings laid out one to a row by `rows(ui, handles)`: a line with a thumb and the value in words for a range, pills for a short choice, a list for a long one. A control among `values` can take `span` columns, and a `choice` can carry a `title`. A list opened from inside a drawer now lies over it, not under. A product's `wordmark` may be its own drawing of its name, given as elements, and `picker(label, { said, items })` is a pill for the header that says one of its own choices and opens the list of them. No daily plugin changes.
- A task can take the whole window and give it back: `openTask(name, parts)` lays a glass and a sheet of its own over the editor, under a header with Back and the task's name (`taskHeader`), and Back, Escape or `closeTask()` returns to the editor as it was left. `starts(name, run)` is a pill that starts something. No daily plugin uses it.
- For a product that is not one of the daily plugins: `header(ui, { wordmark: 'name' })` shows its own wordmark with "by DAP" under it in place of the mark, and `play()` and `record()` are round buttons for the header's `extra`. A `slider` among `values` now takes the room of two. No daily plugin changes.
- A new control, `slider(handle, { from, to })`: a line and a round thumb with a word at each end and no number, for a setting that leans between two things. A setting whose number matters stays a `value`. Nothing uses it yet but the gallery.
- A product can ship themes as its own: `const THEMES` on its `Plugin`, each the text of a theme file. They come first in Settings, a person's file cannot take their names, and the product's editor opens in the first until a person chooses another. `Spec` has `themes`, `Choices::installed` takes them, and the page is told the `default`. No plugin of ours ships one, so nothing looks different.
- Settings opens in a drawer from the right, under the header, in every plugin: the header and most of the picture stay in reach, and nothing behind it moves. It has tabs: Look, Feel, and the plugin's own. Under Look it says which of a person's theme files were left out and why, and where the themes folder is. A plugin's page needs no change; a scene that opened Settings now shows the drawer, on its Look tab.
- A person can write a theme of their own: a JSON file of colours by the job they do, in a `themes` folder beside the choices file, with a base of ours for whatever it does not name (`docs/themes.md`). It is offered in Settings under Theme, holds in every host, and an open editor takes one that was added or mended within a couple of seconds. A file that is not a theme, or whose words could not be read on its own ground, is left out. `kit_webui::themes` reads the folder; `Choices::tell` now gives every message there is to say, the themes first, and the page hears `themes`.
- A picture is drawn again when the plugin's own side says something, so one made of what the side sends is never left as it was while the meters stand still.
- A plugin that keeps time is told the right place in the song all the way through a block longer than the host promised: each piece of such a block was told the place the whole block began.
- The page names three more colours by the job they do: `--chosen` and `--g-chosen` for the picked option (with `--on-chosen` and `--on-g-chosen` for what is written on it), `--alert` in place of `--g-red`, and `--glow`. Nothing looks different: in both themes chosen is ink and glow is nothing. A page that used `--g-red` uses `--alert`. This is the first step towards themes (`docs/themes.md`).
- One library can hold more than one plugin, an instrument and an effect built on the same engine for one: `kit_vst3::export!(Voice, Line)` and the same for CLAP. In a VST3 each has its own audio class, and plugins given the same controller id share one controller class, which they may only do with the same settings and meters. A library of one is as it was.
- What a person chose for every editor (the theme, how much a page shows, how the meters behave) is kept in one small file of plain words, `choices.json` in the machine's own folder of ours, and no longer in the store. It still holds in every host and an open editor still follows another within a moment; a person can now read it and change it by hand. `kit_webui::choices::Choices::installed()` takes no name, and `kit-webui` no longer needs `kit-store-client`. The store stays in the tree, parked, and no release carries its library: `pack({ store: true })` in `scripts/setup.js` is the way back (`docs/decisions/0015`).
- A plugin's side can move a setting, which the host hears of as it
  would a move by hand (`Hand::set`), and can have a meter say words
  where it would say a number, a note's name for one (`Hand::name`).
  The kit's meter shows them with nothing written in the plugin's
  page.
- A plugin can have a side of its own off the audio thread
  (`Plugin::side`, `Side`): somewhere for a session or a worker to
  live for as long as the instance does, editor open or not. Its
  page talks to it in words of their own (`tellSide`, `onSide`),
  `process` sends to it without waiting (`Block::send_back`, a ring
  of `Plugin::BACK` bytes), and it can put the parts kept with the
  project. A plugin without one is as it was.
- A plugin that takes MIDI in is handed controllers, a channel's
  pressure and pitch bend in a VST3, with their channel and at their
  sample, as it always was in CLAP: until now only notes arrived
  there. A setting that learned a controller still follows it,
  whatever channel it comes on. Such a plugin shows a host 2,080
  more hidden parameters, which is how VST3 has it done. Pressure
  now goes out of a VST3 too.
- A plugin can keep more with a project than its settings: named
  parts of bytes, saved after the settings and read by `process`
  through something the plugin builds for it off the audio thread
  (`Plugin::build`, `Block::kept`, `Keep`). A plugin that keeps
  nothing saves exactly what it saved before.
- A project is read as far as it reads. One a host hands over cut
  short, a few bytes at a time, or with the last read called a
  failure, used to be refused whole in some cases and opened as new;
  now the settings that are whole are taken, and a spoiled part
  costs only itself. Saving writes on when a host's stream takes
  less than it was offered.
- A plugin that was something else before it was built on the kit
  can open the projects it saved then (`Plugin::adopt`).
- Every format loads and saves through one piece of code
  (`state::load`, `state::save`), so none can come to open a project
  the others do not. `Controller::new` takes the plugin's `adopt`.
- A plugin's suite can say a mean ceiling of its own for the budget
  check, `kit_test::suite!(Plugin, mean: 0.15)`, where the owner has
  given it more than a tenth of a core and a decision says why.
  Brimful has 15% (`docs/decisions/0013`). The slowest block is held
  to half its own length for every plugin as before.

## 2026-12-19

- A plugin is told more of where the host stands: the time
  signature, where the bar it is in began, and whether the host is
  recording, beside the tempo and the place it already had
  (`block.transport`). Each is there only when the host says so. A
  transport written out field by field in a test needs
  `..Transport::default()` at its end.
- The kit has a store: one file on the machine that every plugin can
  keep things in and read each other's from, through one library that
  all of them load (`kit-store`, and `kit-store-client` for a plugin's
  side of it). Nothing uses it yet and the setup does not install it,
  so nothing a person has changes today. `docs/decisions/0010` says
  why it is shaped as it is.
- For tests that need the store as a plugin finds it,
  `kit_store_client::testing::library()` gives the built library, and
  `home_in` the folder it lives in under a machine's own data.
- The setup now carries the store's library and puts it in place:
  with the first plugin installed, where a plugin looks for it, and
  out again with the last. It is replaced whole or left whole, never
  half, and a host that has it open keeps the one it has. What a
  person keeps in the store is never removed. Still nothing uses it,
  so nothing a person has changes.
- Several plugins opening the store at the same moment on a machine
  that has none yet all get in. One of two could be refused, found
  on Windows by two editors opened together, and would have gone
  without the store until it was opened again.
- The theme, the density and the other settings a person chooses for
  every editor now hold in every host, where they had held in one
  host at a time, and an editor that is already open follows when
  one is changed in another, within a moment. This is the first
  thing kept in the store, so it is there for plugins the setup
  installed; a plugin copied in by hand behaves as before. Whatever
  had been chosen is carried over by the first editor opened.
- A plugin can now work on a sound in its spectrum: `kit_dsp::Frames`
  takes two sounds apart a frame at a time, gives both spectra to the
  plugin to change, and puts them back, exactly as they were where
  nothing was changed. Its transforms are done in pieces, so a small
  buffer does not pay for a long one at once.
- `npm run new` starts a plugin at 0.1.0. It had been giving each the
  template's own version, which its changelog then did not agree with.

## 2026-12-18

- The pitch reading costs a fifth of what it did, and reads the same
  to the last bit: it works out 32 lags side by side where it did one
  after another. A plugin that follows pitch keeps clear of the half
  of a small buffer its slowest block may take, which Cleave had just
  gone over on a slow Windows machine. Nothing sounds different. A
  plugin already out has it from its next release.
- The check that no plugin is loud enough to blow a speaker now
  allows for the gain a plugin's own Input and Output ask for. Its
  bound was a peak of 16 whatever the settings, which a plugin with
  both levels up passed only if its sound happened to saturate, or
  if the check's random settings happened to fall kindly; one that
  did neither had put a limiter on its output to pass. Any other
  setting that makes the sound louder is held as before.
- `npm run check` stops at once on a Rust toolchain other than the
  one CI checks with, and says how to get it.

## 2026-12-16

- Nothing sounds different. The kit builds clean under the newer
  toolchain, whose clippy asks that fixed-size chunk walks be said
  with `as_chunks`: the recording readers say it so now, and the
  FFT's in-place passes keep `chunks_exact`, which says a walk of
  two or three slices in lockstep more plainly, with the allow and
  its reason written where the lint would fire. CI pins an older
  toolchain that does not know the lint's name, and an unknown name
  is an error under `-D warnings`, so `unknown_lints` is allowed
  beside it: the kit builds clean on both.

## 2026-12-13

- The least-change ceiling has three depths: Pristine, all of its
  work, as it was to the last bit, and Fine and Fair at a third and a
  tenth of it, for a plugin that lets it be played on a machine that
  cannot pay for all of it. Each holds the ceiling the same and is as
  late; the lighter ones keep less of what the full one keeps.

## 2026-12-12

- The valve oscillator can be starved: told how much current a cathode
  not yet at its heat can give, it swings lower and flatter at the
  top, and the valve's own current can be heard before the tank takes
  its harmonics out. Kindling is the first to use it; Quench and
  Tickler sound as they did, to the sample.
- The least-change ceiling can be told that a tone hides less than
  noise as loud, and then puts less of its change under a voice or a
  held note. No plugin tells it so yet, so nothing sounds different.

## 2026-12-11

- A plugin whose render takes a fuller path than playing can now let
  that path be played: When playing, in Settings, Light or As
  rendered. As rendered is late and heavy, and is for hearing what a
  render will be before making it. Brimful is the first with it.
- The least-change ceiling can spread its work so that it can be
  played, and costs about half what it did, to make or to play.
- Every transform in the kit is about a quarter quicker, with the
  same result to the last bit.
- A new way to hold a ceiling in a render: not by turning the whole
  sound down when one part of it is over, but by the least change
  that holds it, put where the sound itself hides it. What rides on
  a drum is no longer turned down with the drum, and the sides keep
  their detail.
- A new tool for the tests reads a master against what went in, in
  the words a listener uses: louder, darker, wider, the sides clear,
  pumpy, punchy, softened, and where in the song. Nothing a plugin
  does changes.

## 2026-12-10

- The ceiling can be given a release of its own: how fast its gain
  comes back after a strike, and how slowly after a loud stretch.
  Nothing sets one yet, so no plugin sounds any different.
- A coil can now be narrow enough to ring for seconds on its own when
  struck, as a bar or a bell does, where it stopped at the narrowest
  an equaliser needs. No plugin already out sets a band that narrow,
  so none of them sounds any different.
- Coils struck and left to ring on one core can now fill it for one
  another by how much each is ringing, which moves them all up
  without one note pumping another louder, as filling it by each
  other's swing did. Nothing already out uses it.
- A plugin can ask how hard a coil will be pushed at a pitch before
  any sound comes, so it can choose its oversampling from its
  settings alone. Nothing sounds any different.
- Nothing that ships names another maker's product any more: manuals,
  changelogs and release notes say what a plugin does in its own
  words, and the check holds every plugin to it.
- A plugin whose Mix sits before a last stage of its own, a limiter's
  ceiling, can now ship the kit's Mix and Mix by band: it says which
  setting puts that stage at rest, and the suite holds the Mix's own
  path to the sample as it does for every other plugin. The suite now
  works out what a Mix by band should add to the latency itself.
- Finding buses in a mix costs a fifth less of the processor, and
  gives the same sound to the last bit: Hindsight is that much
  lighter.

## 2026-12-09

- The loudness meter costs under a third of what it did, and far less
  again in small blocks, and reads the same to the bit: Kit Meters, and
  any plugin that meters its loudness, is that much lighter on the
  processor.
- Dither, for a plugin that ends a chain: Off or 24, 22, 20, 18 or 16
  bits, last of all, with the hiss Flat, Gentle or Strong. Strong
  moves the hiss out of where the ear hears best by a filter worked
  out for the session's rate, so at 96 kHz it goes above hearing
  where a shape made for 44.1 kHz would not. A ceiling set lower by
  the dither's headroom still holds with the dither in, between the
  samples too; digital silence stays silent; and a render made twice
  is the same to the bit. Every plugin says whether it takes it.
- A plugin that makes anything cheaper while playing now ships a When
  rendering setting, Best or As playing, starting at Best, and a
  render at Best takes the full path: the owner's standing rule. It
  is shown in the Settings panel beside the oversampling plugins' own,
  whose first two choices it shares, and a default kept for one
  reaches the other. Every plugin now says whether it has it or makes
  nothing cheaper, and the check holds it to that.
- A render no longer gets what is made cheaper for playing at high
  rates. `Reverb::whole` runs a room at the host's own rate however
  high, where playing halves it over 64 kHz: in a render at 88.2, 96
  and 192 kHz it falls in the time asked, as loud within a decibel,
  and starts sooner, with nothing over 24 kHz left out.
  `Ceiling::finest` keeps a ceiling's design of the plain rates at any
  rate, where playing over 64 kHz takes off everything over 22 kHz and
  reads between the samples with an eighth of the taps: it holds the
  same, and keeps a tone at 30 kHz that playing takes off.
- The check that plays every plugin at any rate a host may ask for
  plays the same 8,192 samples at each rate, where it played a
  quarter of a second: under a second of work where it was 3 to 6,
  most of it at 384 and 768 kHz. It ran beside the first rates the
  budget times, and on CI's Windows machine Hindsight read 10.5% of a
  core at 44.1 kHz in runs where it read 6% at 48, and failed two
  pull requests that had not touched it. It still stops a plugin that
  fails at a kilohertz, and one whose sums go wrong only at 768 kHz:
  the suite's own teeth now hold it to both.
- A transient split's reset no longer risks a dropout at a small
  buffer. Its reading of what is going on emptied about 400 kilobytes
  at once on a reset at 96 kHz; it now marks them empty and empties
  them over the next hop, before they are read, and sounds as a new
  one would, to the bit. Hindsight's reset, the slowest, went from 90
  to 124 microseconds on the daily machine to about 40, where the
  check allows 85; Second Wind's falls as well.
- Every plugin is held to a new check, `plays_at_any_rate_a_host_may_ask_for`:
  it is started and played at rates from 1 kHz to 768 kHz, and at
  rates with fractions, and must neither stop nor give anything but
  numbers. clap-validator does this in CI on Windows, and it stopped
  Brimful there after every check here had passed; now the daily run
  finds the same on Linux. All 28 plugins pass it.
- The ridden bands play at any rate a host asks for. Under about 2.2
  kHz a border kept above 1 kHz and under the top of the rate had no
  room between the two, and the plugin stopped; now the top of the
  rate wins.
- Moving a border of the ridden bands while playing no longer risks a
  dropout at a small buffer. Its new filter is worked out over the
  next few blocks, where one block did all of it, and was done again
  every block while the last move was still being crossed: at 96 kHz
  in blocks of 16 that block took more than its own length, and now
  the worst takes under a third. The border arrives a few blocks
  later, and the filter it arrives at is the same.
- The ceiling by true peak costs less: its two filters are summed folded,
  each tap once, and at double rates and over it takes off what lies
  above 22 kHz, where a reading an eighth as long holds it. Below 22
  kHz nothing it lets through has changed, and it holds as before. The
  ridden bands' filter at the second border is a quarter as long, and
  waits to be as late. A limiter on both now costs about as much at
  96 kHz as at 48.
- `RideShape::hold` gives each ridden band back its place in the
  balance over a few seconds, from none (the low end leans down, as the
  owner heard) to all of it; at nought the sound is as before, to the
  sample. `BandRide::lean` says where each band sits against the
  whole now against where it came in, `band_peaks` each band's highest
  coming in and going on, and `bands` each band as it went on, for a
  plugin to draw and to play alone.
- `kit_dsp::Ceiling`, a ceiling the sound never passes: it looks
  ahead, brings both sides down by one gain over the whole lookahead
  and back as fast, and by true peak holds on a meter 32 times finer
  than the standard one and on the standard one too, 0.01 dB under
  what was set. What lies above 92% of the way to the top of the rate
  is taken off first in that mode, since nothing that near the top
  can be read. Under the ceiling, by the sample, the sound comes back
  to the sample. 1.9% of a core by true peak.
- `kit_dsp::BandRide` cuts a sound into three bands with no turn of
  phase, which sum back to it to the sample, and rides each towards a
  mark of its own. Into the ceiling, on the owner's loudest minute,
  it is what he heard as better than his own chain.
- `Follower::retune` takes new speeds and keeps the level reached, so
  a speed moved while playing is not heard as a jump.

- A plugin can turn a fitted key's strikes off
  (`TransientSplit::strikes_of`): the key is then found whole and
  nothing of it strikes, and its own reading and its bands' openings
  are not kept, which is a third of what a key costs. Hindsight turns
  them on only for Edge.
- The fitted split's lag finder takes its lags four abreast, and its
  ladders run the sound and both keys abreast: the same numbers to the
  last bit, held so by tests against one at a time. With the strikes
  off as well, two keys cost 4.2% of a core where they cost 5.1, and
  a cold start is no longer twice the cost of a settled one. Nothing
  sounds different.
- `kit_dsp::Halved` brings a sound down to half the rate and back
  up, for work that costs by the sample and has nothing to say over
  20 kHz in a plugin run at 88.2 kHz or more. Hindsight finds its
  buses that way over 64 kHz, and costs at 96 kHz what it costs at
  48.
- Each key fitted to a mix has a quick gain of its own
  (`TransientSplit::squeeze_of`), the two worked out together over
  20 ms. A bass note under a kick shows by it how far it is pulled
  down; the one gain for all keys is the kick's while the kick
  sounds. It is applied to nothing.
- With fitted keys the split no longer takes a reading of the
  sound itself, which nothing was steered by: two keys cost 5.1% of
  a core where they cost 5.6. `reading()` then stays as it was.
  Nothing sounds different.

## 2026-12-08

- The split tells a plugin two more things about keys fitted to a
  mix: each key's own strikes as they sit in it
  (`TransientSplit::fitted_strikes`), and the one quick gain the
  keys carry (`squeeze`), which is what squeezed the mix as far as
  the keys show it. Nothing that was there sounds different.
  Hindsight, the first plugin on fitted keys, is built on the two.
- A key given as within the sound (`TransientKey::Within`) now
  strikes as a fitted key does: while it strikes anywhere, every
  band of it is the strike. On a dense recording with its own
  drums as the key it takes 30 dB of a hit's first 10 ms where it
  took 11, and 27 where the mix was pushed 12 to 18 dB into a
  limiter first; nothing else comes with it, as before. No plugin
  takes a key yet.
- A plugin can have more than one sidechain: `const KEYS: u32 = 2;`
  beside `KEY_IN` gives it a second, a bus of its own in both
  formats ("Sidechain 2"), read with `Block::key_of(1, ch)` or
  `Block::keyed_io_of(1, ch)`. It is for the drums and the bass of
  a mix sent to whatever works on the whole mix, each to be found
  in it (`TransientSplit::next_fitted`). A host that gives only
  the first leaves the second silent. Every plugin there is has
  one or none and is as it was. No real host has been tried with
  two.
- A fitted key that reaches the plugin ahead of the sound, or
  behind it, is found out (`TransientSplit::key_lag`). Hosts do not
  all line a side input up with the main one, and three samples
  out the hits of a fitted key were taken to 2 dB where in time
  they are taken to 11. The lag is looked for a hundredth of a
  second either way and found to the sample after about a second
  and a half of hits. A key that is ahead is kept back by as much,
  with nothing for a plugin to do. One that is behind is only said
  to be: making the sound wait is a plugin's to decide. A key that
  only holds notes does not say, and does not need to. Two keys
  fitted cost 5.3% to 5.4% of a core while it looks.
- The split's reset no longer clears what fitted keys need unless
  keys have been fitted since. Second Wind, which takes none, had
  been paying for it at every reset since the keys were added, and
  on the machine that builds the releases its reset ran 89
  microseconds against the 85 allowed. Nothing a plugin does has
  changed.
- The measure of what is heard has a fourth figure, for what the
  owner's ear caught and its first three missed
  (`Heard::carried_db`). He listened to his own mix clipped plainly
  and through the chain he uses: the plain clip is much the
  harsher, and its distortion carries across bands, the bass
  pushing distorting the voice. The measure had the plain clip the
  cleaner. The new figure is how much more of the bands that stand
  by is new when the sound is loud than when it is quiet: 18.2 dB
  for the plain clip and 5.2 for his chain. One verdict on one
  pair; it is fitted to nothing else. Nothing a plugin does has
  changed.
- A fitted bass no longer has the voice in it. The owner listened
  to the drums and bass found in his own song and heard some of
  the vocal in the bass. It was the quick gain: worked out from the
  whole sound at once, over 3 ms, it wobbled with the voice. It is
  now summed band by band, each band's keys with that band's sound
  only, and a band counts for as much as the keys have lately been
  of it. How far the bass as found goes with the raw vocal bus fell
  from 0.27 to 0.001 between 1 and 2 kHz, where the raw bass bus
  is 0.001, and nothing was lost: the drums are found to 14.9 dB
  where the truth is known, from 14.5. He also heard what was left
  of the two mostly in the sides. That is measured now
  (`what_fitted_keys_leave_between_the_sides`) and is not the fit's:
  the side of his print is made by his master chain and is in no
  bus (`docs/transients.md`, "Between the sides").
- The split takes keys that have been changed on their way into
  the mix (`TransientSplit::next_fitted`, up to `TRANSIENT_KEYS`
  of them, two). A drum bus sent to a side input is not the drums
  in the mix: it has been turned down, toned and squeezed since.
  Each key is now found in the mix as it sits there, the way an
  echo canceller finds a room, in the split's own bands, and
  `fitted(key)` gives it whole. Nobody says which key is the drums:
  each is found where it is, and one that is not in the sound is
  fitted to nothing. On the owner's raw drum and bass busses
  through two compressors and a bend of the tests' own, where the
  truth is known, the drums are found to 14.5 dB and the bass to
  15.1; on his own print of the limiter's input, to as well as the
  truth is known there (`docs/transients.md`, "A key fitted to the
  mix"). While a fitted key strikes anywhere, every band of it is
  the strike, since a kick's thump starts with its click and in
  the key there is nothing else: on the print the strikes hold 8.8
  dB of a hit's first 10 ms where no key gives 1.8 and a hint 2.4,
  and nothing else in the mix comes with them. 4.4% to 5.0% of a
  core with two keys as first built, 4.9% to 5.0% since. No plugin takes one yet, and the kit
  still gives a plugin one side input.
- The split's foretelling is now used only so far as it has been
  right, and can no longer run away. Measured on 23 real bands for
  the first time (MDB Drums, privately: none of it is kept here),
  one of them pushed 12 dB into a limiter had 22.6 dB more of
  everything but the drums in its strikes than there was of it: a
  note carried through striking that never stopped was foretold
  from its own foretelling. What is carried now fades after a
  twelfth of a second of striking. Each bin's foretelling is also
  judged by how much of the sound it has been accounting for, over
  what it would by chance, and nothing is learned from a frame far
  louder than what came before it: nothing is made of noise any
  more (0.6 dB was), nor of a noise or a note in its first tenth of
  a second (4.5 and 5.7 dB were). Held notes are foretold as
  before. On the 23 bands the strikes hold about a decibel less of
  the rest in a pushed mix, and the same as recorded. What the 23
  say of the split itself is in `docs/transients.md`,
  "Twenty-three bands": with no key it takes 2.8 dB of a hit's
  first 10 ms on a real band, and 5.2 dB given the drums as a hint.
  Second Wind is built on the split and gets a version for this.
  A new measure over a folder of recordings at once
  (`what_the_split_does_to_many_recordings`).
- A measure of how much of a change to a sound can be heard
  (`kit_test::heard`), for judging limiters and clippers: what is
  new in each of the ear's bands, moment by moment, over a
  threshold made from the sound itself, with level, delay and tone
  taken out first. It orders changes as the ear is known to and is
  fitted to no listening test yet. Nothing a plugin does has
  changed.
- Neither part of the split can now stand over the sound it was
  split from. A fault found on a finished mix of the owner's let
  the rest peak 6.7 dB over its own input at a Length of 60 ms,
  when a bass note the foretelling expected to go on stopped as a
  hit landed. Each part is now held within the highest the sound
  reaches within the split's lateness either side, and the two
  still sum to the sound exactly. The foretelling's mistake is
  bounded, not mended. No plugin uses the split yet. The
  played-sound measure now takes a key and hit markers of their
  own beside the two files (`key.f32`, `hits.f32`), which is how a
  tap from a real project is tried.
- The split takes a key: a second sound, from a plugin's side
  input, that says where the strikes are
  (`TransientSplit::next_keyed`, `TransientKey`;
  `docs/transients.md`, "A key"). As a hint it decides when the
  split strikes and takes a little more. As a thing that is within
  the sound, the drums of a mix say, its own strikes are taken out
  and nothing else can come with them: on a dense recording 11 dB
  of a drum hit with none of the rest, where the mix alone gives up
  3 dB and brings 18. The key has to be in the sound exactly as
  given; one tapped before a compressor is not, and is not yet
  fitted. No plugin takes a key yet.
- The split and the reference can be measured on a recording: the
  drums and the rest of it as two files, each followed through, as
  recorded and pushed 6, 12 and 18 dB into a limiter
  (`docs/transients.md`, "What it does to played sound, and to a
  pushed mix"). Nothing a plugin does has changed. What the first
  two recordings showed has: under recorded piano the foretelling
  is worth 11 dB of a drum hit, under a dense rock band nothing,
  and in a mix pushed hard it brings up to 7.5 dB more of the bed
  along with a hit than no foretelling would. A test on made
  sounds now holds the split to what it does in a pushed mix, so
  it gets no worse while that is mended. The plan in
  `docs/transients.md` is reordered round that.

## 2026-12-07

- The split now takes the notes already sounding out of a sound
  before it parts the strikes from the rest
  (`docs/transients.md`, "How the foretelling works"): what a note
  will be a few hundredths of a second on is foretold from what it
  has been, at no delay, and only what was not foretold is split. A
  click on a tone now leaves 104 dB of the tone behind where it left
  24; a kick is parted from a bass note in its own band, which it
  could not be at all; a chord under a run of hits is 42 dB down in
  the strikes where it was 22. On notes that hold still that is
  less left with a strike than the best published split leaves with
  the whole file in hand, 4 ms late. Where the notes move (vibrato,
  a glide) it is a few decibels better at most, and over noise half
  a decibel worse. The split costs 3% of a core where it cost 1.5%.
  No plugin uses it yet.
- The reading of transients can be told to forget sooner
  (`Transients::forgets`) and says how open each band is to a
  strike whatever share of it the strike is (`Transients::open`). A
  click's fading in the high bands no longer excuses its arrival in
  the low ones.
- The kit's tests have the best published split to measure its own
  against (`kit/dsp/src/transient_reference.rs`): Fierro and
  Välimäki's sines, transients and noise, with the whole sound in
  hand. On the same made sounds it parts a strike from a tone 20 to
  30 dB more cleanly than the kit's split by band does, which is
  now written down as what the next split is for
  (`docs/transients.md`). It is in the tests only: nothing a plugin
  does changes.
- The kit can split a sound into what strikes and the rest
  (`kit_dsp::TransientSplit`, `docs/transients.md`): two sounds, 1 to
  5 ms late as asked, that sum to the sound exactly. A steady note,
  vibrato and tremolo stay whole in the rest; a click on a tone, a
  hat under a bass note and a kick go to the strikes; nothing of a
  strike is heard ahead of it; each part keeps the sound where it
  was between the sides. It is coarse, and says where: a kick and a
  bass note in one band are not told apart. No plugin uses it yet.
- The reading of where the transients are finds more and misses
  less. A kick over a bass note is found, where before the bass hid
  it. Of 475 hits on a chord, each as much as 20 dB down, it finds
  309 where it found 241, and claims none that is not there. A click
  over a tone is read as the click and not as half the tone. Low strikes are read twice
  as soon, the bands under 327 Hz being wider. Against that, a tone
  sweeping faster than 5 octaves a second now reads as striking,
  where it took 20. It costs 0.50% of a core where it cost 0.38%.
- The kit can read where the transients are (`kit_dsp::Transients`,
  `docs/transients.md`): at every sample and with no delay, how
  strongly each of twenty bands of pitch is striking, and how much
  of the whole sound is. A steady note, vibrato, tremolo and a
  sweeping tone read nothing; noise is not a run of strikes; a hat
  is found under a bass note; the same sound reads the same 40 dB
  down and on one side or both. It is the first step toward
  splitting a sound into what strikes and what sustains, and what
  the limiter will steer by (`docs/limiter.md`, the plan the owner
  asked for). No plugin uses it yet and nothing sounds different.
- A coil's band can be taken off a second winding
  (`Inductor::tapped`, `Coils::tapped`). Its lift or cut then gives
  way as the core fills, where a plain band stays as tall and only
  moves. For a loudness contour that eases by itself as the sound
  gets louder: Small Hours.
- Quench's oscillator is now the kit's, `kit_dsp::ValveLoop`: a tank
  kept ringing by the valve, whose grid charges and leaks until it
  quenches and builds again. What goes into its tank beside the
  valve can now be a sound as well as a strike, and a sound at its
  pitch makes each build come sooner, as in a superregenerative
  receiver. Quench is the same to the sample.
- A band on a core can be switched off (`Coils::on`,
  `kit::coil_on`), and off it has no part in the sound or the core:
  the other bands are exactly what they would be without it. The
  owner's rule for every plugin with bands of its own.
- A core can be filled by a key that is never heard: `Winding` turns
  a sound into flux, a low sound far sooner than a high one, and
  `Coils::next_beside` puts it in the core every band is on.
  `kit::coil_key` is how hard it is pushed.
- A foot with so many ways into windows that its first words would
  not go in two lines now says them in fewer, whole, and never ends
  them in an ellipsis. The foot's words are also fitted again once
  the typeface has loaded, where before they could be left fitted
  to whatever stood in for it. Found on Windows, where the gallery's
  foot with all three windows cut them short.
- The coil has its window, beside the valve's and the transformer's:
  a character to choose, At rest, Done, the core's three levers and
  a picture of a band as set and as the core has it now, with how
  full the core is. Any plugin with the coil's settings has the way
  in on its foot. `coilBandDb` and `coilHardAt` are the page's sums
  for a band made by a coil.
- `Twice`: a pair of sounds taken to twice the rate together and
  brought back, for what works on both at once and bends nothing.
  Only what was done goes through the filter, so with nothing done
  the pair comes back whole to the last bit.
- Listening to a band can be to only what it adds or takes away:
  `Eq::hear_how(index, true)` is the whole sound less the sound
  without that band, every other band still in it; in linear phase
  it is the sound round the band. `Block::hearing_change` says which
  the editor wants. On the face the headphones stay on a click and
  last as long as they are held, and the foot offers the two.
- A band's Level view has Over and Under among its numbers, as Moves
  when, and Against the whole sound is written Whole sound.
- On the equaliser's picture the pill that names the chosen band
  stands by its dot (`eqPillAt`): over it, under it where there is
  no room above, and never off the picture.
- With the picture as large as the window the band's numbers stay
  in the sheet, small, under its row. `eitherSide` gives its two
  equalisers the mark that does it.
- `kit::eq_linear_bands` is gone: how many following bands were
  linear, lowest first. Each band says for itself (`kit::eq_linears`)
  and no plugin used the old choice any more.

## 2026-12-06

- The hint at the foot of the sheet keeps its lines 18 pixels apart
  at every size, so its box of 36 always holds two whole lines. Its
  lines were spaced by the size of the text, and a long hint drawn
  at its smallest, beside a busy row of buttons, showed the top of a
  third line under the second. Every plugin is a patch version on
  for it.

## 2026-12-05

- A band that follows the level can be told it may not be linear
  (`EqDynamic::linear`), so a plugin gives the long filters to the
  bands it chooses and not the lowest. `kit::eq_linears` is that
  setting for each band and `kit::eq_render` what a render gets; the
  equaliser's face shows Linear on a band's Level view and how many
  are in the phase panel.
- On the equaliser's picture a band's dot is drawn as the part of
  the sound it works on, as the part selector draws it.
- `kept` and `keep` on the page: something small a page wants to
  find as it was left.
- The equaliser's picture can be given the whole window:
  `equaliser(ui, { grow: true })` puts a mark over the picture that
  does it, with no ground of its own, standing in whichever corner
  has nothing drawn in it (`eqClear`). The sheet keeps its row, and
  the pill over the chosen band says its numbers.
- A band of the equaliser can be bypassed: there, with its numbers,
  and not heard. It is a seventeenth setting of the band, in an id
  the band had kept free, so nothing saved moves.
- A band can be listened to alone: `Eq::hear` plays the sound round
  its pitch after every band has changed it. The editor asks for it
  and it is never a setting, so it is not saved, automated or in a
  preset, stops by itself three seconds after an editor is shut, and
  is never in a render (`Scope::hear`, `Block::hearing`).
- The equaliser's face has both: a power button and headphones on
  its row, a power button for each band in the list, a ring where a
  bypassed band's dot was, and the glass dark but for what is heard.
- The coil has settings for a plugin: `kit::coil_drive`,
  `coil_size`, `coil_iron` and, for bands on one core, `coil_share`.
  It is a tool of the kit now, and every plugin's `benchmark.json`
  says whether it takes it. `Inductor` and `Coils` can be told the
  rate they run at and say how far up its curve the core stands, so
  they run through the oversampler like any bend.
- `kit_dsp::Coils<N>`: several inductor bands wound on one core.
  `share` is how much of it they share: at nought it is the bands in
  a row, sample for sample, and at one a loud low note under one
  band takes lift off every other for as long as it sounds.
  `Inductor::next_beside` and `felt` are what it is made of.
- The inductor's steel remembers, and its band can be a shelf.
  `CoilBand` has a `kind` (`CoilKind::Bell`, `LowShelf`,
  `HighShelf`). On steel the core lags the flux as the
  transformer's does: stiff inside its play and giving past it, so
  the ring leans down a little at a middle level before it moves
  up, and what the lag holds back is a loss. 0.34% of a core at
  48 kHz, from 0.28%.
- `kit_dsp::Inductor`: a bell made by a coil that fills, beside the
  transformer and with its levers (`CoilShape`: drive, size, iron).
  Quiet or undriven it is a plain bell; pushed, the lift gives way
  and moves up, the band widens and odd harmonics come, sooner for
  a band under the coil's size and sooner on steel than nickel.
  0.28% of a core at 48 kHz. It bends, so a plugin runs it through
  the oversampler. No settings for a plugin and no window yet: the
  first plugin built on it brings those (`docs/tone.md`).
- `eitherSide(ui, { around, own })` on the page: two equalisers
  either side of what a plugin does, opened from a row on the glass
  in the page's own place and put away with Done. It was Kit Room's
  own; Stillroom takes it too, and neither writes it.
- The equaliser has a face: `equaliser(ui)` on the page, built from
  the boards in `design/canvas/eq`. A plugin gets its picture (the
  sound as columns, the curve, a dot for each band to drag), a row
  to step through the bands, choose one from a list or add and take
  away, the part a band works on as one selector with a picture,
  four numbers that follow the band's shape, a second view for a
  band that follows the level, and a pill for the header that says
  what linear phase costs. `header` takes `extra` for that pill,
  `menu` takes `says` and `flag` takes `title`.
- `kit::eq_bands(set, first_id)` lists the settings of up to 24
  bands, sixteen each, for a plugin's `PARAMS`, in one of three
  sets (`EqSet::Main`, `Before`, `After`) so a plugin can have more
  than one equaliser; `kit::eq_moves` their meters, `kit::joined`
  two lists as one, and `kit::eq_phase`, `eq_length`,
  `eq_linear_bands` and `eq_ahead` the four settings of the whole.
  `kit_dsp::EqBand::read` reads a band back from them.
- The equaliser is a tool of the kit now: every plugin's
  `benchmark.json` says whether it takes it.
- The equaliser keeps its bands on the heap. It was 122,000 bytes
  wherever it was put, and a plugin with two of them, made on a
  host's thread and moved about in it, overflowed a Windows
  thread's stack: both validators crashed on Kit Room before it was
  ever released. It is under a thousand bytes now, and nothing
  about its sound or its cost changes.
- Every plugin is made and run on a stack of half a megabyte
  (`runs_on_a_small_stack` in the suite), so what crashed only on
  Windows fails everywhere.
- The test host for VST3 has room for a thousand settings changed in
  one block, where it had sixty-four.

## 2026-12-04

- `kit_dsp::Eq::linear_dynamic(rate, ms, slots)`: in linear phase,
  bands that follow the level can be linear too, each with a long
  filter of its own for what it adds as it moves; and since the
  sound is late, they can hear it ahead (`EqDynamic::ahead_ms`) and
  have moved before it arrives. Near the band set outright where
  its gain has got to: 0.14 dB at a range of 6, 0.59 at 12. About
  1% of a core a band at 85 ms.
- A high cut put high keeps its corner: one section more, fitted to
  what its sections together are out by there. At 96 dB an octave
  and 14 kHz at 44.1 kHz it was 1.45 dB out in its first 20 dB and
  is 0.34; from 8 to 18 kHz, half a dB at worst.
- The long filter (`Bands`) sums its largest pieces a little every
  block and not in three goes, by a transform that can be stopped
  and picked up anywhere. Linear phase in the equaliser now fits a
  16 sample buffer to 680 ms at 48 kHz and 340 ms at 96 kHz: the
  slowest 16 samples at 170 ms fell from 33% of their time to 12%,
  and at 96 kHz and 85 ms from 78% to 28%. A filter too long to
  hand over in one go is given a part at a time (`reshape_open`,
  `reshape_fill`, `reshape_close`). No latency the Mix by band
  offers has a piece large enough to be summed this way, so no
  plugin's sound or timing changes.
- `kit_dsp::Eq::linear(rate, ms)`: the equaliser in linear phase,
  `latency()` samples late. Its curve is the analog one (within
  0.001 dB from 150 Hz up with 85 ms), bands on the left, right,
  middle and sides in any mixture share the one latency, and a
  change is worked out a little a sample and crossed to, never
  stepped. 0.71% of a core at 40 ms with bands on both sides. Long
  lengths are not yet fit for 16 sample buffers. Bands that follow
  the level still run as filters, after it.
- `Bands::shape_now` puts a filter of the caller's own in use whole,
  for before the sound starts; the long filter can now be copied.
  No plugin's sound changes.
- `kit_dsp::Eq` has bands that follow the level. A bell, a shelf or
  a tilt given an `EqDynamic` moves its gain by up to a range as
  the sound passes a threshold where the band listens, over a reach
  in dB, with an attack and a release; it can move for what falls
  under the threshold instead, take the level against the whole
  sound's so that it treats a loud take and a quiet one alike,
  listen to a key (`next_keyed`) or to another pitch. Wherever its
  gain has moved to it is within 0.06 dB of the same band set there
  outright, with no latency; `moved_db` says how far. 0.36% of a
  core a band. A band without an `EqDynamic` is as it was.
- `kit_dsp::Eq` keeps its analog shape at the top. What every band
  on a part of the sound is still out by toward half the rate is
  put right by one more section after them, found by least squares
  and eased like a band. At 44.1 kHz the worst bell there is was
  1.19 dB out and is now 0.06 put anywhere to 10 kHz and 0.24 to
  16 kHz; a 12 dB shelf 0.50 and now 0.24; a 6 dB low cut 2.51 and
  now 0.30; a notch 5.90 and now 0.95. Eight bands together are
  within 0.10 dB. Bells above 350 Hz and high cuts are fitted at
  different points to leave only what that section can put right.
  It costs 0.05% of a core whenever a band is on.
  `eq_analog_db` is the curve a band was asked for. No plugin uses
  the equaliser yet, so none changes.
- `kit_dsp::Eq`: an equaliser. Up to 24 bands, each a bell, a low
  or high shelf (6 or 12 dB an octave), a low or high cut (6 to 96),
  a notch, a band pass, a tilt or an all pass, on both sides or on
  the left, right, middle or sides. Its curves are fitted to keep
  their analog shape to the top of hearing where the usual way
  squeezes them (a 10 kHz bell at 44.1 kHz is 0.8 dB off at worst
  where the usual one is 3.8), a cut undoes a lift exactly, a band
  can be set every sample and is eased so that it never clicks, and
  `response` is the curve to a hundredth of a dB of the sound. All
  in doubles; 0.04% of a core a bell. No plugin uses it yet and it
  has no face: `docs/eq.md` has what it measures, where it is under
  the leaders, and what comes next.
- `kit_dsp::Reverb` keeps its footing when it is thrown about. A
  room full of sound, set in one move from one extreme shape to
  another (a tenth of a second beside thirty, in the largest room,
  then the reverse), could put out a bang hundreds of times louder
  than anything that went in, or something that was not a number,
  and never recover. Kit Room found it: its five times are five
  settings a host may throw anywhere at once. Now no one filter of a
  line is asked for more than 60 dB either way, a line's filters
  forget what they held when they are set far from what they were,
  and a line that does lose its footing gives silence once rather
  than passing it round. A room set within reason, or moved by
  hand, sounds as it did.
- `kit_dsp::Stillness`: how still the pitch is, from 0 to 1, read
  from `kit_dsp::Pitch`: it grows while one note holds (vibrato
  inside Steady counts) and falls when the pitch moves. It was
  Stillroom's own and came to the kit when Stillwide wanted the same
  reading. Stillroom is the same to the sample on it. The page has
  the same sums as `stillness` in `kit.js`, held to the same numbers,
  for a picture drawn before any sound plays.
- `kit_dsp::Loudness`: loudness as a broadcaster measures it
  (BS.1770 and EBU R 128). Momentary, short term and integrated in
  LUFS, loudness range and true peak, of a left and a right, at any
  sample rate. It reads nine of the EBU's own test signals right.
  No plugin that shipped is changed by it; Kit Meters is built on
  it.

## 2026-12-03

- The reverb's loop is eight lines through a mix that scatters,
  where it was sixteen through a plain mix, and costs 0.9% of a core
  where it cost 1.5% (1.35% with ten decay points, from 2.2%). It is
  a different loop and will not sound the same to the sample: its
  times, density, colour and evenness measure the same or better,
  and it has not been heard yet.
- A reverb no longer stops a plugin run at 1 kHz, which
  clap-validator tries: the decay pitches had exactly the room they
  needed there and rounding left a hair less. Found on Windows CI
  before it was merged; now a test.
- Decay points can be as close as half an octave, where an octave
  was the closest. Ten half an octave apart are each met within a
  fiftieth.
- Between two decay points the fall keeps nearer a straight line:
  each point reaches a quarter further toward its neighbours. Rooms
  set at five points change between their points by up to 2% in time
  for a hall and 7% for a long dark room, at the points not at all.
- A reverb's decay can be drawn at up to ten pitches, each with a
  width of its own: `Decay::at(&[(hz, secs), ..])` and
  `Decay::of(&[Point { hz, secs, wide }])`. Ten an octave apart are
  each met within a fiftieth. `Room::decay` is a `Decay` now, and
  `Room::at`, added this morning, is gone into it: five times as
  before are `[..].into()`, and sound the same to the sample. Five
  points cost 1.5% of a core where they cost 1.4%; ten cost 2.2%.
- The reverb costs a third of what it did: 1.4% of a core at 48 kHz
  where it was 4.0%. Its sixteen lines are kept side by side in
  memory and a line whose length is a whole number of samples is
  read as one. Nothing about its sound is changed by that.
- A reverb's top no longer fades faster than asked when its lines
  wander. The wandering lines are read through an allpass, which
  loses nothing; read along a curve, as they were, a frozen room
  that wandered lost 3.8 dB in a minute and a long tail dulled. A
  plugin with long tails and the wander up will sound a little
  brighter late in the tail, as it was asked to.
- The five pitches a reverb's decay is set at can be moved:
  `Room::at`, `DECAY_AT` by default, anywhere from 20 Hz an octave or
  more apart. `Room` has a new field, so write `..Room::default()`.
- A reverb asked for a fall it cannot give no longer goes silent with
  NaN or grows without end. Its top falling in a twentieth of a
  second beside a longer middle, in a large room, made a line's
  filters not a number; it now falls as near as it can, and a line
  that could gain is turned down until it cannot. Found by
  clap-validator on Stillroom's first Windows run.
- Every plugin is held to a new check, `settings_at_their_ends_stay_finite`:
  every setting at one end or the other, the ends changed every
  block, as clap-validator's parameter fuzzing does, and every sample
  out must be a number. "Everything up" and "everything down" alone
  never put Stillroom's breaking mix of ends together.
- The reverb costs no more at 96 kHz than at 48. Above 64 kHz the
  room runs at half the host's rate (a quarter above 128 kHz),
  between the oversampler's half-band filters: its time at each
  pitch and its level are as they were, and it starts under a
  millisecond and a half later. At 96 kHz it had taken a tenth of a
  core, a plugin's whole budget, on its own.
- Resetting a reverb no longer clears its memory: the lines are
  marked empty, which takes microseconds where clearing a large room
  took a third of a millisecond at 96 kHz, a dropout at small
  buffers. After a reset the room rings exactly as a new one.
- The reverb's decay is set at five pitches where it was three: 63,
  250, 1,000, 4,000 and 16,000 Hz, with a smooth line between them.
  `Room::decay` is five times now and `split` is gone, since the
  pitches are fixed.
- The kit's blocks can be listened to. `cargo run -p kit-test
  --example kit-demo -- OUT_DIR` renders hits and a sung phrase in
  four rooms, and the phrase moved in pitch three ways.
- The kit can follow pitch. `kit_dsp::Pitch` reads what note a voice
  or an instrument is on about every 5 ms, as hertz and how sure it
  is, or nothing for silence and noise. It is the plain method with
  no settings, a base for a plugin to build on; `docs/kit.md` says
  what it leaves out and where that will come from.
- The kit has a reverb. `kit_dsp::Reverb` is a room's tail with its
  size, the seconds it takes to die away low, middle and high, lines
  that wander so no pitch rings on, and freeze. It gives the room
  alone, for a plugin to mix and to twist. `docs/reverb.md` has the
  reading it was built from, the measures it is held to and where it
  is under the best.
- The kit can move pitch. `kit_dsp::Shift` makes one voice or
  instrument higher or lower as it plays, up to an octave either
  way, and leaves its character where it was. It takes a ratio and
  nothing else, for a plugin to decide what the ratio should be.
- Every editor opens a fifth larger: 984 pixels wide where it was
  820. It was a little small on an ordinary screen, and the first
  thing done with one was to drag it larger. Nothing in it moves;
  the page is scaled to its window as before (`kit::opens_at`). The
  kit does not keep a window's size itself, so a host that does not
  remember it will open old projects at the new size too.
- Icons sit in the middle of their buttons. The chain on a link
  button was 2.7 pixels to the right, the Mix by band button's bars
  3.5 and the Stereo button's 2, pushed over by the browser's own
  padding; and six drawings (power, the tick, type, reset, paste and
  the Sidechain sheet's) were up to a pixel high or low in their
  box. A test now holds every icon to the middle of its box and of
  its button.
- A linked setting catches up if the first telling of a move is
  lost. A move was told to the others once, as it happened, and on a
  busy machine that one message can go missing, which left them
  where they were until the next move. It is now told twice more
  over the next two seconds, unless it has been moved again since.
  Found when the check on Windows failed once on exactly this.

## 2026-12-02

- A plugin with a sidechain can say what of it the effect follows:
  all of it, its middle or its sides, and between which two pitches.
  `kit_dsp::Follow` does it, with edges of 24 dB an octave that are
  not there at all at the ends of the range, and touches nothing but
  what the effect hears. Four shared settings go with `kit::key`:
  `kit::key_of` or `kit::key_half`, `kit::key_from`, `kit::key_to`
  and `kit::key_hear`, which plays what is followed.
- In the editor `follows(ui)` is the Sidechain switch with a round
  button set inside it that opens the Sidechain sheet: Input or
  Sidechain, the part, a strip from 20 Hz to 20 kHz with how loud
  what is followed is at each pitch and the two edges dragged on it,
  and Hear it, by a click or for as long as it is held. The inner
  button is filled while what is followed has been narrowed. With
  the listen pills on the glass goes one more, Followed, which is
  the same switch as Hear it.
- A plugin tells the editor what it follows with `Block::follow`.
  The scope keeps a third of a second of it (`Scope::follow`,
  `Scope::followed`) and the editor is sent how loud it is at each
  pitch with every third lot of sound (`Spread::levels`, `followed`
  in the message).
- The suite holds every plugin with `kit::key` to two more checks:
  what Hear plays is what `Follow` makes of the sidechain, sample
  for sample, and a note outside the edges, or in the half not
  chosen, moves nothing. A plugin with the switch and without the
  four settings fails them.
- `follow` is in `TOOLS`: every plugin's `benchmark.json` says
  `true` or why not.
- In the scenes, `set` puts a setting at a value, and `sound` takes
  `followed` to send a made-up drum as what is followed.

## 2026-12-01

- The Stereo sheet, given the whole window, shows three more things:
  a second way to draw the picture (Dots or Fan, `fanOf`), the Alike
  number over the last ten seconds with its time under nought filled
  in red (`alikeTrace`), and how much of each pitch is on the sides
  from 20 Hz to 20 kHz, with Sides from as a line on it that is
  dragged to where the bass is seen. As it sits the sheet is as it
  was.
- How much of each pitch is on the sides is worked out off the audio
  thread (`kit_webui::spread::Spread`) from a third of a second of
  what went out, which the scope now keeps (`kit::LONG`,
  `Scope::long`), and sent with every third lot of sound (`spread`
  in the message).
- A host that works in doubles is given its sound back in doubles,
  in VST3 and in CLAP (`Runner::run_fine`, `kit::Sample`). The
  plugin works in singles and what it did is added to the sound in
  doubles, so whatever it leaves alone comes back to the bit,
  bypassed or on. A plugin needs no change for it
  (`docs/quality.md`, "A host in doubles").
- In the scenes, `sound` takes how long it plays and where the guard
  is, and `widen` gives the open panel the whole window.
- The picture of left against right in the Stereo sheet remembers a
  second of sound: what is playing now as before, and what came
  before it as a haze behind, fainter the older. `stereoTrail` and
  `trailInk` in the page are how.
- How alike the two sides are is measured in the plugin, from every
  sample over a third of a second (`Scope::compare`, `Scope::alike`),
  and sent to the page with the sound, where it was worked out in the
  page from the last 43 ms it happened to be sent. The message also
  says how many samples have gone by (`at`), so the page knows which
  of the sound it is sent is new.
- The Mix sheet's standing line is short enough to be read whole at
  the default size: "Bands add latency. For none, keep to one."
- `npm run gallery -- NAME ...` takes only the scenes named.
- `Transformer` keeps its flux and everything worked from it in
  doubles. In singles a low note through a core had hiss under it:
  83 dB under a 30 Hz note at 192 kHz, and 71 dB under at the rate a
  render at Best runs a core. It is now 130 dB under or better, and
  costs the same.
- `Svf` keeps its memory in doubles. With a low corner at a high rate
  it was off by as much as 111 dB under the sound, and is now the
  filter to what a sample can hold.
- `Tube` reads its curve in doubles. A triode's hiss stayed where it
  was however quiet the sound, 90 dB under a note 66 dB down; it now
  goes down with the note.
- New in the suite, not a check: `how_far_under_a_low_note_it_hisses`
  prints a plugin's hiss under a 30 Hz note, playing and rendering
  (`docs/quality.md`, "Doubles", says what was measured and what the
  rule now is).
- `Bands` costs about a third of what it did: 0.5% of a core at
  48 kHz and 2.7% at 192 kHz for its longest filter, where it was
  1.5% and 7.7%. The filter is summed in pieces of two sizes, the
  larger ones a part at a time so no block pays for a long transform,
  and a real sound's transform is worked at half its length
  (`docs/multiband.md`, "What it costs").
- `Bands` works its transforms in doubles. The sum is the filter to
  what a sample can hold (7e-9), where it was right to 2e-6.
- `Bands` crosses from one filter to the next by running both and
  fading what comes out, sample by sample, where it moved the
  filter's taps a step a block. `start` is for before the sound or
  after `reset`.
- New: `mixOf(ui)` in the page, the Mix as one number for a plugin's
  own picture: the plain Mix, or by band the bands' mean.
- A hold on a control that nobody ends, as when an editor is shut in
  the middle of a drag, is let go after ten seconds of sound, so it
  cannot keep a plugin from its new latency for good.
- New: `MidSide::straighten(hz)`, the guard for bass on the sides
  with no turn of phase, for a render at its best. The sides lose
  what `SideCut` takes, to a third of a dB, and the middle only
  waits. It has latency, which `MidSide::delay` says. The suite
  check `rendering_at_its_best_the_guard_turns_no_phase` holds a
  plugin with the guard and a render at its best to it.
- New: `Bands::shaped`, the engine of the Mix by band with a filter
  of the caller's own, and `reshape` to cross to another.
- When a host sets a plugin up it is prepared for its settings as
  they stand, playing or rendering. It was prepared for its defaults
  and then again only if its latency key differed, which a setting
  that matters to a render alone does not change.
- New: Mix by band. `kit::band_count`, `band_border` and `band_mix`
  are its twelve settings, `kit_dsp::BandMix::read` reads them, and a
  plugin passes its dry and wet sound to `Bands::next` where it
  blended them, with whatever else it has through `Bands::wait`. On
  the page, `value(ui.p.mix, { ui })` gains a small button beside the
  name that opens the Mix sheet: bands drawn across the spectrum,
  each as tall as its mix, cut in two with a double click, borders
  dragged, the latency said beside the name. No change to a plugin's
  page. Every plugin with a Mix has it; `bands` joins `TOOLS`.
- The suite holds any plugin with it to four things: every band at
  nought is the dry sound, as late as the bands need and no later;
  every band alike is the plain Mix; a band at nought is left as it
  came and one at the whole of its mix is all effect; and it never
  allocates while the bands are moved.
- A panel's bar can say something in the room it has left
  (`.kit-bands-cost`): the sentence is cut short before the bar wraps.
- New: a plugin's latency can follow its settings. `Plugin::settle`
  is told the settings before every `prepare`, and
  `Plugin::latency_key` says when they would change the latency. When
  the key changes while the plugin runs and no control is held in the
  editor, the host is asked to start the plugin again (VST3:
  `restartComponent(kLatencyChanged)`; CLAP: `request_restart`), and
  it settles on the way. Until then it is as late as it last said. A
  project saved with another latency has it from the start.
- `kit_dsp::Bands` does its sum in pieces: a short head summed
  directly and the rest a block at a time by transform. With four
  bands and 20 ms it costs about 1% of a core at 48 kHz, 2.5% at
  96 kHz and 6% at 192 kHz, where it was 4.6%, 16.6% and 58%. Its
  length is fixed when it is made, 5, 10, 20 or 40 ms, and
  `BandMix::latency_ms` says which the bands need. Working a new
  filter out is spread over the next blocks, 0.1 ms a block at the
  most. With no latency it is the plain mix, eased.
- New: `kit_dsp::Bands` and `BandMix`, a mix set band by band
  (`docs/multiband.md`). Only the difference between wet and dry is
  filtered, by one linear-phase filter whatever the count of bands, 20
  ms late. Every band at nought is the dry sound to the sample, every
  band alike is the plain mix, and each band holds its mix to 0.2%.
  No plugin uses it yet: it costs 4.6% of a core at 48 kHz and far
  more above, and is to be made cheap first.
- New: `listen(handle, { ui })` now puts a line under the pills that
  shows how alike the left and the right are, from -1 to +1, red
  under nought, and before it a button that opens the Stereo sheet:
  a picture of left against right, the peaks of the middle and the
  sides, Mono (the pills' Mid by another name) and the guard below.
  Every plugin with the pills has it with no change to its page. It
  costs 35 px of glass: Undertow, Ironside and Cone Rider open 36 px
  taller for it.
- New: `kit::sides_from(id)`, a guard for bass on the sides, and
  `MidSide::guard` and `MidSide::weigh`, which do it: the guard, then
  the balance and the solo, as the last thing done to the halves. A
  plugin calls `weigh` where it multiplied by `next`'s gains. The
  suite check `the_guard_keeps_the_bass_in_the_middle` holds a plugin
  that offers the guard to it.
- New: a range can name its lowest value: `.floor("Off")`.
- The scope carries the sides of what goes out, so the page has both
  sides of what is heard (`signal.side`, `sidesOf`).
- No picture is taken, of a plugin or of the gallery, of a glass too
  full for what is on it: the scenes check fails with CROWDED, which
  is how the three plugins above were found to need the room.
- `stereo` joins `TOOLS`: every plugin has answered for it.
- Fixed: a panel in the sheet was cut off and given scrollbars
  wherever it needed more height than the sheet had, which is every
  tone window with the rows set to dense. The sheet is at least the
  height it had and grows for a panel that needs more, as it did
  before 2026-11-30; only a panel laid over the whole editor scrolls.
- Fixed: with the rows set to dense the button that widens a panel
  was smaller than its own mark and sat under Done. It is never
  under 30 px now, and a crowded bar wraps before anything in it is
  covered.
- A panel the sheet cannot hold without crushing the glass above it,
  which is Settings at most sizes, opens over the whole editor and is
  not offered the way back into the sheet.
- The page tests open every panel at four window shapes and two
  densities and fail on anything cut off, scrolling, or covered.
- Two more checks for a plugin that bends one half of a stereo
  sound: the other half comes out untouched, and nothing is put on a
  half that was silent. Undertow, Ironside and Cone Rider pass both.
- New: `kit_dsp::Correlation`, how alike the left and the right are,
  for a meter that is not in the editor yet.
- Every plugin takes its middle and sides apart with the kit's own
  `encode` and `decode`.

## 2026-11-30

- Fixed: a transformer driven deep into its core with Source high came
  out louder than the sound going in, up to twice as loud and turned
  over, and at the extremes of the input and output levels that went
  far past full scale. A full core now passes nothing more, however
  much what feeds it resists. Below its knee, which is where it is
  usually heard, nothing changes.
- New: a transformer's core can be leaned on from outside.
  `Transformer::next_leaning` takes, each sample, a magnetisation the
  core holds that the sound passing did not put there, either way:
  the sound is heard bending round where the core leans, with even
  harmonics turned over when it leans the other way, and moving the
  lean is not itself heard as a thump. Nothing changes for a plugin
  that does not use it, to the bit. It is a part a plugin is built
  from, not a setting a person sees, so there is nothing new on the
  list every plugin answers for.
- Presets, linking, Settings and the tube and transformer windows no
  longer move anything when they open: each keeps to the sheet's own
  room and scrolls there. A button by Done lays any of them over the
  whole editor for more room, with what is under it left exactly
  where it was. Which ones you keep wide is remembered while the
  editor is open, and Settings starts wide.
- The middle and the sides are kept alike to the sample
  (`docs/mid-side.md`). Only what a bend adds goes through the
  oversampler's filters now, and the sound itself is simply made
  late, so a half that is bent and one that is not keep the same
  level to the top of the band, and a bend that does nothing gives
  back the very samples it was given.
- Fixed: a gain put back to where it started stopped a hair short of
  it for good. Between a middle and its sides that was a faint leak
  from one side to the other with every setting at rest.
- New: `kit_dsp::SideCut` takes the low end off the sides without
  turning the picture, and `encode`, `decode` and `leak_db` are the
  one way in and out of the middle and the sides.
- The suite holds every plugin to two more things: at no mix it
  gives back what it was given, to 120 dB, and a half heard alone is
  that half alone.
- The pills over the input and output knob keep clear of the
  plugin's name: with the meters one over the other, their numbers
  are a size smaller and the column is that much shorter.
- A standing order: when the kit gains a tool, every plugin answers
  for it. Oversampling and the input and output knob are now on the
  list the check holds each plugin to.

## 2026-11-29

- Fixed: the picture is drawn again whenever its own box changes size,
  not only when the window does. The knob of two rings sizes itself
  once the page is laid out, which narrows the picture beside it, and
  until something else moved the picture was shown squeezed sideways,
  as it was in every resting screenshot of a plugin with the knob.
- New: input and output in one knob. The inner ring is how hard the
  sound goes in and the outer how loud it comes out. Linked, which is
  how it starts, the whole knob is one control and the two go
  opposite ways by the same amount; the link at its foot parts them,
  and then each ring is dragged by itself. It stands in the glass
  beside the In and Out meters, which sit one over the other there.
- New: `kit::input_level`, `kit::output_level` and `kit::level_link`
  for any plugin that bends the sound.

## 2026-11-28

- The DAP mark and the plugin's name sit in the same place on the
  dark theme as on the light: inside the corner of the glass, no
  longer breaking past its edge.
- New: a transformer's core can be read by a second winding.
  `Transformer::opening` says how much a small signal wound beside
  the sound gets through, from nought when the sound has filled the
  core to one when it is empty, and `iron_slope` is the curve's own
  slope that it comes from. The core keeps count even when it is set
  to leave the sound alone. `Transformer::reach` tells `Need` how far
  up the curve it is.
- Fixed: the transformer window's Size was told to a host as a hair
  under 60 Hz, so a new instance did not start where it said. It
  moves in whole hertz now, and every shared setting is held to
  coming back exactly at its default.
- Fixed: a setting that moves in tenths was told to a CLAP host as
  stepped, which in CLAP means whole numbers only, so a host could
  round it and clap-validator refused one whose ends are not whole.
  Only lists and ranges of whole numbers are stepped now. No released
  plugin had such a setting.
- New: `kit_dsp::Oversampled` runs a valve or a core at 2 to 16
  times the rate, late by the same count at every rate, and changes
  rate without a join being heard. `kit_dsp::Need` chooses the rate
  from the sound: none for a bass or anything gently driven, the
  most for a bright sound driven hard (`docs/quality.md`).
- New: `kit::oversampling` and `kit::render_quality`, two settings
  for any plugin that bends the sound, shown in the Settings panel
  with a row that keeps them as the default for that plugin or for
  every DAP plugin, in instances open now and those yet to be made.
- New: a plugin is told when its host is rendering to a file
  (`Plugin::rendering`), in VST3 and CLAP, and may be later then.
- Bypassing a plugin that is late now gives the sound as late as the
  plugin said, so a host making up for the lateness stays in step.
- `Tube` and `Transformer` can be told a new rate and keep what they
  remember; `Tube::reach` says how far up its curve a sample goes.
- Fixed: a linked setting moved in the moment after it was linked
  could be told to no one and the two left apart. A peer is sent
  where the setting is as soon as it shows it has joined.
- Fixed, on Windows: saying "here" to ports no one holds left a
  refusal for each in front of what peers had said, and reading
  stopped at the first. They are stepped over. This is what made the
  linking tests fail now and then in CI.
- The proof that a costly tail is caught no longer leans on what a
  denormal costs the machine it runs on, which on CI's is very
  little; a second proof shows a plugin never meets one at all.
- Fixed: dropouts at small buffers. In VST3 every meter that moved
  was told to the host every block, thousands of times a second at a
  buffer of 32; meters are now told thirty times a second at most.
- The suite budgets every plugin at buffers of 16 and 32, and fails
  one whose reset takes more than a quarter of the smallest.
- A link that is asked for is asked again until it takes, so a lost
  message no longer leaves a box unticked.
- Fixed: an instance that has gone quiet no longer costs more than
  one that is playing. The runner flushes denormals for each block,
  and the suite fails a plugin whose tail costs more than its sound.
  `docs/performance.md` has what was measured and what comes next.
- Linking lists each instance by the track it is on, as the host
  names it, in VST3 and CLAP.

## 2026-11-27

- Changelogs: one for the kit and one for each plugin, checked, and
  quoted in every release's notes.
- Linking: any setting moves with the same setting in other DAP
  instances, across different plugins, from a right-click. Bypass
  links from the power button, a tube or transformer window whole.
  Links are saved with the project.
- The name is Daily Audio Plugin, DAP for short, and it is every
  plugin's vendor. The mark heads every editor, with the plugin's name
  centred under it in purple.
- `const CATEGORY` says what kind of thing a plugin is, so a host
  files it there and not under "Other".
- Fixed: a VST3 host that fails a short read at the end of a saved
  state no longer loses the state, which reset every setting when a
  project was reopened.
- Fixed: a right-click with no menu of ours opens no browser menu.

## 2026-11-26

- The tube and transformer windows, the same in every plugin that
  models one, each with a lever for a cause that makes parts differ,
  and characters as named settings of them.
- A sidechain input in both formats, and one shared Sidechain switch.
- Mid and side tools: Both, Mid and Side to hear either alone, and a
  Balance.
- A Mix and level matching for every plugin they make sense for.
- Nothing moves when it is pointed at, hints are the kit's own and
  not the browser's, a meter falls at a chosen rate, and the page
  fills its window.
- Fixed: a setting with a wide range moves across all of it when
  dragged, not a step at a time.
- Fixed: release zips open in Windows' own zip handling.

## 2026-11-25

- The kit: VST3 and CLAP from one plugin, an editor in a web view,
  and a suite every plugin runs.
- The look: a dark glass over a sheet, numbers as the controls,
  purple for what is touched, light and dark.
- Bypass the host knows, presets as files, undo, A and B, MIDI learn,
  and the sound itself drawn in the editor.
- Every feature held to the best of its field, in a register the
  check reads.
