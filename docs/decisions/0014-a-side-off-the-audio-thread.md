# 0014: A plugin's own side off the audio thread

2026-12-20

A daily plugin is its settings, its `process` and a page. A larger
one has things that happen in none of those: a session that learns a
voice, a worker that makes a plan from what the audio heard, an edit
made on the page that is not a setting. Decision 0012 gave such a
plugin parts to keep with the project and left nothing able to put
one but opening a project. This is what puts them, and the two roads
it needs.

## Decided

1. **A side that lives with the instance.** `Plugin::side` makes one
   for an instance (`Side`). It is kept on the host's side beside
   the settings and the parts, outlives the editor being closed and
   the audio side being set up again, and goes with the instance. A
   plugin without one, which is every daily plugin so far, pays
   nothing: no thread, no ring.

2. **The page's own words.** The page says `tellSide(data)` and
   hears with `onSide(fn)`. A message of that kind is no part of the
   kit's own and no part of the settings: it goes to `Side::hear` as
   the JSON it was, and what the side says back (`Hand::say`) goes
   to the page as it was given. What the two mean by them is the
   plugin's own. What a side says while no editor is open waits, the
   newest few hundred.

3. **Back from the audio thread.** `Block::send_back(bytes)` writes
   a whole message into a ring the plugin sizes (`Plugin::BACK`),
   with no lock and nothing allocated. With no room the message is
   not sent, and that is counted and told to the side
   (`Hand::dropped`): the audio thread is never held up for it.
   `Side::heard` is handed each one, whole, in the order sent,
   within a few milliseconds.

4. **A hand.** Each call is handed what a side may do: the parts
   (`Hand::keep`), which it may put and so have saved and built for
   the audio thread; the settings as they stand; something to say to
   the page; and how much was dropped.

5. **One thread for an instance's side.** It empties the ring every
   five milliseconds and ticks the side about thirty times a second,
   editor or no editor. It is told to end and waited for when the
   instance goes, since it runs the plugin's code and the host may
   unload the plugin next.

6. **One call at a time.** A side's calls never overlap. The page's
   words are handed over on the host's own thread, so a side that
   takes long over anything holds up the host's windows: long work
   is the side's to do on threads of its own, which it joins.

7. **The editor reaches the side as it reaches the sound.** By way
   of the scope, which the two halves of a VST3 already share in one
   process (`kit/vst3/src/connect.rs`). Nothing goes through the
   host, and nothing new was written for either format's editor.

## What this gives up

- A setting a side moves (below) is told to the host from the audio
  thread's next block, as a controller's move is. A host that is not
  running audio hears when it next does.
- The ring is bytes with a length. A plugin that sends back a great
  deal, a stretch of audio for a worker, sizes it for that and
  counts what it loses.
- Two hundred wake-ups a second for each instance of a plugin with a
  side, to empty a ring the audio thread cannot signal from.

## Added the same day

Two things the first form left out, on the owner's word to close
them before the plugin that needs them is moved.

- **A side moves a setting** (`Hand::set`). It goes the way a
  learned controller's move already goes in both formats: the value
  is set where the audio thread reads it, and marked as a whole
  gesture, which each format tells its host of at the next block.
  So it is automated and undone like a move made by hand, and
  nothing new was written for either format.
- **A side has a meter say words** (`Hand::name`): "A3 +12c" where
  the meter would say a number, until it says otherwise or gives the
  meter its number back. It is the newest words that count, not a
  line of them, so it is kept as what each meter says now and told
  to the page when that changes and now and then for a page that
  opened late. The kit's own meter shows them with no code in the
  plugin's page.

## Added on 20 December

- **The two halves hold one thing in common** (`Side::common`, `Plugin::join`). The first product to be moved here records what is sung on the audio thread and reads it back on its side: seconds of readings, which a ring of bytes sized for a few notes is not for. In its own build both halves hold one recorder. Here the plugin is made again each time a host stops and starts it, and the side is made once, so the side makes the thing and each new plugin is handed it straight after `new`. It is an `Arc` of anything, taken back by each half as its own type, so the kit knows nothing of what it is. This does give a plugin a way to wait on the audio thread, which the ring could not, so the rule was said again more exactly, on the owner's word: `process` never allocates and never waits, and a lock may be tried there (`try_lock`) and never waited on. A tried lock cannot hold a block up, which is all the old wording was for, and it is what the product being moved already does: its audio thread tries for the recorder and plays the block without recording into it when it does not get it. The cost is the plugin's to weigh, since a block that misses the lock loses what it would have written. The kit's check that a block allocates nothing does not catch a wait, so this half of the rule is kept by reading.

## Added on 22 December

- **A side is told of an open and a save** (`Side::opened`, `Side::saving`), before the host's own call returns. The first product to be moved here keeps things only its side can place: a plan learned from what was sung, a loop, controllers. Its own build puts them in place inside the host's load and reads them inside the host's save. With only a tick, a render started straight after opening could miss them for a few blocks and a save could miss what was learned last. Both go through `state::take` and `state::save`, the one way in and out, so no format can leave them out. The side is held for the whole of an open: what the audio thread sent before it is heard first, as the last project's, and nothing reaches the side between the new parts and being told of them. The cost is that a host saving waits for a side's call that is running, which is one more reason for a side to be quick.

- **A side asks for what only a window can do** (`Hand::ask`, `Side::answered`): a file dragged out into the host, a file shown in its folder, the keyboard given back. The window is the kit's and the file is the plugin's, so neither can do it alone. The side names the file, so a page can never have one of a person's files handed about by its name. It is done at the window's next tick, since a drag runs a message loop of its own and must not start inside the webview's, and the side is not held while it runs. An ask lasts half a second: with no window open to do it, it is dropped, and an editor opened later does not find it.
- **Everything a side says reaches the page at the next tick.** It went one message a tick, which was enough for the sessions this was first made for and not for a side that says what is moving.

## Not done here

- No plugin has a side yet. The kit's tests have several.
- The editor's part of this ran here in the kit's tests and in a
  headless browser. No real editor has carried a plugin's own words.
