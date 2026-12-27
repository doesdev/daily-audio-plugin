# 0016: A product may bring its own page

21 December 2026

## What was decided

A product whose editor was made for what it does keeps that editor. The kit serves the product's own page, whole, in place of the kit's page, and the page joins the kit's editor with `attach`. The kit then takes from such a page whatever it does better, so every plugin gets it, and gives back the things that should be one across the line: type, scaling, themes, a person's choices, the window.

## How it came to this

Wispidi is to be built on the kit. Its page was first built again out of the kit's elements (the spike in its repository, `spikes/kit`). That page looked right and was tried in a host on 21 December, where it did not hold up: the page rebuilt parts of itself about thirty times a second while sound went by so nothing could be pressed, the voice's line was drawn only when a reading came and stuttered, and ten settings and several tools had no place on it. Each was fixed or could be, but the distance was the finding. Wispidi's page was made for a line drawn as it is sung and for things pressed and dragged while sound goes by. The kit's page was made for a daily plugin: a picture, a sheet of settings, and a reading a tick. Closing that distance by rebuilding one product's page on the other's elements would be paid for again with every product like it.

The owner's rule for the choice was that work already done counts for nothing either way. The kit built page is kept in that repository's history and nowhere else.

## What the join is

- The plugin lists its page's files as `Plugin::ASSETS`. One at `/index.html` replaces the kit's page, as any asset of a plugin's replaces the kit's of the same path.
- The page calls `attach()` from `/kit/kit.js`. That says the page is ready, puts the theme and density a person chose for every editor on the root as `data-theme` and `data-density`, follows them when another editor changes one, and returns `tellSide` and `onSide`.
- The plugin has a side (0014). The page's words go to it and its words come back, in whatever words the product already uses.

## What follows, in order

1. The look as one. The kit's type, colours, sizes and themes are split from the rules for the kit's own elements, so a page a product brings can take them without taking the elements. A theme's jobs (docs/themes.md) then colour both. The split is done (`kit/ui/look.css`); the first product's page drawn with those names is not.
2. The window as one: scaling to the window, and the sizes a product asks for. Done as far as can be here: the page says what it was laid out for and asks the editor to zoom the whole view, which keeps a page the kit did not write from needing any of its pointer sums changed. The editor's part runs only on Windows, where a test opens such a page in a WebView2 and sees it scaled, made larger and given the room of a wider window (`kit/webui/tests/brought.rs`).
3. From such a page into the kit, each with its own tests and benchmark: a picture drawn every frame against the clock from readings that carry their time (done: `picture` with `live`, and `sweep`); a list the page draws in place of the system's; a header that folds as it narrows, one step at a time (done for the kit's own tools).
4. From the kit onto such a page, as pieces that can be placed without the kit's layout: Settings, help, presets, undo and the two states. Done on 27 December 2026: "The kit's pieces", below.

## The kit's pieces

`attach({ pieces: (ui) => ... })` joins the page as `mount` does and builds nothing. What `mount` did round the building of a page is one thing of its own now (`join`), used by both, so a brought page has the same history, presets, past and keys as any and not a second making of them. `pieces` is given the same `ui`, and puts what it wants of the kit's where it likes.

- What the kit opens needs somewhere to be. A menu, a tip and a task are laid over `opts.home` (`#app` as it comes). The drawer opens under `opts.under`, the page's own head. A panel that lies over the sheet of the kit's own page is lent one here, along the foot of the page, for as long as it is open. Put in the drawer instead, as was tried first, the list of presets had two columns 200 pixels wide and every name was cut to a letter.
- The rules said of the whole page (every button, every box, the ground) moved out of `kit.css` to `page.css`, which only the kit's own page links. `kit.css` asks the same of the kit's own elements alone, at no weight, so a page's own things stay as it has them. The other way round is the page's to mind: a rule it has for every `button` reaches the kit's too.
- The tools are drawn for the dark glass, so a page with none puts them in a `bar`, a strip of it, which folds as the header does.
- A key the page has used (`preventDefault`) is not taken for undo or the whole screen.

Each is a change to the kit in its own commit. No daily plugin changes what a person sees until it chooses to take a piece.

## What this costs

Two ways to make a page, where there was one, though since the pieces both are joined by the same code. The kit's builders stay the way a daily plugin is made, and a product brings its own page only when its editor is its own kind of thing. The suite cannot hold a page it did not build to the kit's design rules, so a product that brings one holds itself to them and says in its own notes where it does not.
