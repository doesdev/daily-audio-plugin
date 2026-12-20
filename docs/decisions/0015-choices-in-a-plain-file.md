# 0015: What a person chose for every editor is kept in a plain file

20 December 2026. The owner's decision.

## What was decided

The theme, how much a page shows and how the meters behave are kept in `choices.json` under the machine's own application data (`%LOCALAPPDATA%\doesdev` on Windows), not in the store. The store (0010) stays in the tree, parked since 19 December, and no release carries its library.

## Why

The store was parked until something needs it, but its first client (0011) was already wired into every editor, so the next release would have installed a database library on every machine to hold a few words. The owner was on the fence about shipping it for that alone. A file costs nothing to ship, a person can read it and mend it by hand, and a choice lost is made again in one click.

We do need state every product of ours shares: the theme "for all" is the next thing to want it. This file is that for now. When something needs what a file cannot give (many writers of many things, all or none), the store is taken up again and `kit_webui::choices` is the one module that changes, since the page and the editor speak to it the same way as before.

## What it gives up

- Two editors that write in the same instant leave one of the two whole files. With the store both were kept.
- Who chose a thing is no longer recorded.
- The file is read four times a second while an editor is open, on the editor's own thread, where the store was asked for a counter.

## What was not checked

Not run in a host. No setup that carried the store was ever released (the last was built before the setup learned to carry it), so there is no machine to clean up.
