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
2. The window as one: scaling to the window, and the sizes a product asks for. Done as far as can be here: the page says what it was laid out for and asks the editor to zoom the whole view, which keeps a page the kit did not write from needing any of its pointer sums changed. The editor's part runs only on Windows and has not been seen to work.
3. From such a page into the kit, each with its own tests and benchmark: a picture drawn every frame against the clock from readings that carry their time (done: `picture` with `live`, and `sweep`); a list the page draws in place of the system's; a header that folds as it narrows, one step at a time (done for the kit's own tools).
4. From the kit onto such a page, as pieces that can be placed without the kit's layout: Settings, help, presets, undo and the two states.

Each is a change to the kit in its own commit. No daily plugin changes what a person sees until it chooses to take a piece.

## What this costs

Two ways to make a page, where there was one. The kit's builders stay the way a daily plugin is made, and a product brings its own page only when its editor is its own kind of thing. The suite cannot hold a page it did not build to the kit's design rules, so a product that brings one holds itself to them and says in its own notes where it does not.
