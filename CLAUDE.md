# daily-audio-plugin

A new audio plugin every day on one shared kit. Read `README.md` for
the layout, `docs/kit.md` for how a plugin is written, `docs/design.md`
for how an editor looks, and
`docs/daily-run.md` before making one: it is the procedure, and it is
not optional.

## Commands

```sh
npm ci
npm run check                      # everything; CI runs exactly this
cargo test -p NAME                 # one plugin
npm run new -- NAME "Display Name"
npm run shots -- NAME
npm run docs -- NAME
npm run gallery                    # the kit's own pictures, both themes
```

## Rules

- Tests first. A plugin's `tests/sound.rs` fails before its sound is
  written.
- Never weaken a check in `kit/test` to pass a plugin.
- Never change an id that has shipped.
- `process` never allocates and never waits. A lock may be tried there (`try_lock`) and never waited on: a block that does not get it goes on without what it guards (`docs/decisions/0014-a-side-off-the-audio-thread.md`).
- Kit changes go in their own commit with their own tests.
- Look at every screenshot before committing it, in both themes.
- Every interaction and feature is compared with what the leaders of
  the field ship and meets or exceeds it, or says plainly where it is
  under and what is next (`docs/benchmarks.md`). Nothing goes in the
  kit without an entry in `kit/benchmarks.json`, no "meets" without
  a test, and every plugin has a `benchmark.json`. The check fails
  otherwise.
- Every plugin ships a Mix and level matching wherever they make
  sense, and says in its `benchmark.json` why not where they do not.
- A plugin that works on mid and side ships the kit's solo and
  balance; one that models a valve or a transformer uses the kit's,
  with its shared window (`docs/tone.md` is why its levers are what
  they are). None of these is written twice.
- The two halves are treated alike except where the difference is
  the effect: the same delay, to the sample, the same level, and no
  filter on one that is not matched on the other
  (`docs/mid-side.md`). The suite holds every plugin to it.
- A plugin that bends the sound runs the bend through the kit's
  oversampler and ships the kit's two quality settings
  (`docs/quality.md`). The delay it adds is told to the host, and
  whatever the bend is mixed with waits as long. It also ships the
  kit's input and output levels as the one knob of two rings, beside
  its meters (`docs/design.md`, "The one knob").
- When the kit gains a tool, the whole line-up is looked at again in
  the same piece of work: the tool goes in `TOOLS` in
  `scripts/benchmarks.js`, and every plugin either takes it or says
  why not (`docs/daily-run.md`, "When the kit grows").
- An editor is built round a picture only that plugin has, and says
  in `NOVELTY.md` where it is under the bar.
- An editor follows `docs/design.md`: mostly one tone with depth,
  purple only for what is being touched, any other colour only when it
  is news, and none of the habits listed under "What it avoids".
- Say what was not verified. Off Windows that is the WebView2 editor
  tests and both validators.
- What a plugin costs is measured, not assumed, and speed is never
  bought with quality (`docs/performance.md`).
- Anything a plugin makes cheaper while playing, at any cost to the
  sound however small, is whole in a render: the plugin ships the
  kit's When rendering setting (`kit::render_best`, Best by default)
  and takes the full path at Best. Every plugin says in its
  `benchmark.json` that it has it, or that it makes nothing cheaper
  (`docs/quality.md`, "Rendering").
- Every change is written down: a plugin's in its `CHANGELOG.md`
  under the version that ships it, the kit's in `kit/CHANGELOG.md`
  under the day. Say what a person will notice, not what was edited.
  A release quotes them. The check fails code that changed without a
  line.
- The brand is Daily Audio Plugin, DAP for short (`docs/brand.md`).
  Every plugin's vendor is `kit::VENDOR`.
- What ships names no other product. The products a plugin was
  measured against or took its bearings from are named where the
  comparison is kept (`benchmark.json`, `kit/benchmarks.json`, the
  rest of `NOVELTY.md`, `docs/`), and never in a manual, a changelog,
  an editor, a preset, a setting's words, or what a release's notes
  quote (a README's first paragraph, and "What is new" in
  `NOVELTY.md`). `scripts/names.js` has the names and the check.
- No em or en dashes in any doc.
- Prose in Markdown is not broken at a set length: a paragraph or a list item is one line, release notes and changelogs included. Lines break only where the meaning does (a new paragraph, item, row or line of code). Files written before this rule are unwrapped when they are next edited.

## Style

- Rust: `npm run format` (`cargo fmt`, a few crates at a time), clippy clean with `-D warnings`. Comments say why,
  in plain words. Test names are sentences about behaviour. Table
  driven tests where cases share a shape.
- JavaScript: StandardJS, no semicolons, lines to 80 characters,
  functional, arrow arguments always in parentheses, tests with `mvt`.
  No framework and no build step in `kit/ui`.
- Scripts are kebab-case with *nix-style flags.

## What runs where

The daily run happens on Linux. There the Rust side, the page (in a
headless browser), the screenshots and the manuals are all checked.
The editor in a real WebView2, pluginval and clap-validator only run
in CI, on Windows. A green check here is not the whole story until CI
agrees.
