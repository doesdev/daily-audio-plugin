# Themes

A theme changes how a product on the kit looks without moving, resizing or renaming anything. The design it serves was settled with the owner on 20 December 2026: colour and glow are a theme's to set, the way an editor of code or a terminal takes one; type, windows, scaling and the elements are the same for everyone.

## The jobs

A theme names colours by the job they do, not by where they are drawn.

| Job | What it is | In `kit.css` |
|---|---|---|
| ground | behind the window | `--ground` |
| glass | the picture and the header | `--glass` |
| sheet | where the settings live | `--sheet` |
| ink | words and numbers | `--ink`, `--g-ink` on the glass |
| soft | labels and help | `--soft`, `--g-soft` |
| chosen | the picked option | `--chosen`, `--g-chosen`, and what is written on them, `--on-chosen`, `--on-g-chosen` |
| touch | what is being moved | `--touch`, `--g-touch` |
| live | what is listening or playing | not yet: nothing in the kit draws it |
| alert | a level over, a warning | `--alert` |
| glow | light round what is chosen | `--glow` |

Everything else the page draws with (tracks, edges, the glass's own lines) follows from the theme's `base`, dark or light, unless the theme names it.

In our own two themes chosen is ink and glow is nothing: purple stays what is being touched (`docs/design.md`). A product may ship a theme where that is not so, and a person may choose it.

## Where it stands

1. Done: every colour in `kit.css` has a name, and chosen, alert and glow are jobs. The kit's pictures are the same to the pixel in both themes.
2. Next: a theme as a plain JSON file, read from a folder, refused if its ink cannot be read on its sheet or its glass, and chosen by name for one product or for all (`kit_webui::choices` keeps the choice).
3. Then: the drawer, and every plugin's settings in it.

## A rule for whoever writes a page

No colour is written where it is used. A plugin's page takes the kit's names; a colour only that plugin has is declared once, by name, at the top of its stylesheet, so a theme can reach it later.
